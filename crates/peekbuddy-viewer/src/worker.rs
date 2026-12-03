//! The query worker (#66): every database read of the viewer happens here.
//!
//! The UI thread never touches SQLite. It sends [`Job`]s and reads
//! [`Reply`]s; the worker wakes it (`request_repaint`) only when it has
//! something to show, so an idle viewer paints nothing.
//!
//! # Generations
//!
//! A new filter, a new seek target or a new window bumps the *generation*.
//! Every job and every reply carries the generation it belongs to; the UI
//! drops replies of an older one. Page jobs also carry a [`CancelFlag`], which
//! the UI sets for the jobs it no longer wants, so a long scan stops at its
//! next step instead of running to the end.
//!
//! # Scans
//!
//! A page of a filtered view may take a scan that the reader cuts into steps
//! of a few milliseconds ([`peekbuddy_core::query::SCAN_BUDGET`]). The worker
//! asks again from the `resume` cursor until the page is full or the scan
//! ends, checking the cancel flag between steps and reporting progress at
//! most [`PROGRESS_EVERY`].
//!
//! # The live tail
//!
//! The engine does not push committed rows to the viewer yet, so the worker
//! follows the log itself: while a tail is watched it asks for the rows newer
//! than the newest it has delivered, every [`FAST`] while rows keep coming
//! and backing off to [`SLOW`] when nothing happens. A quiet log costs one
//! small keyset query per second and no repaint.
//!
//! A filtered tail also reads the extent before it polls: when the poll
//! scans to the head without a match, every row up to that newest id was
//! looked at, so the cursor moves there and the next poll scans only rows
//! that came since (#656). A tail scan sends no progress and gives way to
//! any job that waits, so a new filter is never queued behind it.
//!
//! The view says what it needs of the tail ([`TailMode`], #664). Rows are
//! formatted and the UI woken only while the Log tab is shown and follows
//! the newest rows. Scrolled away, the worker reads the ids only and sends
//! their count at most every [`COUNT_EVERY`]; while another tab is shown it
//! keeps the count to itself and wakes nobody. The count goes out as soon
//! as the view asks for rows or counts again.
//!
//! # The hidden count
//!
//! Counting the rows a filter hides reads every segment, so it never stands
//! in the way of a page (#658): it runs only while no other job waits, and a
//! job that arrives stops it within a few thousand SQLite steps. It goes on
//! from where it stopped once the inbox is empty again. A scan reads its
//! pages over one [`crate::source::PageSession`], so the store's files are
//! opened once per job and closed with it (#663).

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use peekbuddy_core::query::{CancelFlag, Direction, Filter, PAGE_SIZE, PageRequest, Row};

use crate::rows::{GridRow, OffsetFn};
use crate::source::{HiddenCount, PageSource, Stop};
use crate::timeline::{Extent, Fetch, Fetched};

/// How often the tail polls while rows keep arriving.
pub const FAST: Duration = Duration::from_millis(250);
/// How often it polls when nothing happens.
pub const SLOW: Duration = Duration::from_secs(1);
/// How often a tail that only counts tells the UI (#664).
pub const COUNT_EVERY: Duration = Duration::from_secs(1);

/// What the view needs of the tail (#664).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TailMode {
    /// The Log tab follows the newest rows: rows, and a wake for each batch.
    #[default]
    Rows,
    /// The Log tab is shown away from the newest rows: their count, at most
    /// every [`COUNT_EVERY`].
    Count,
    /// Another tab is shown: the count is kept until the mode changes, and
    /// nobody is woken.
    Hidden,
}
/// The most often progress of a scan is reported.
pub const PROGRESS_EVERY: Duration = Duration::from_millis(100);

/// Work for the worker.
#[derive(Debug)]
pub enum Job {
    /// One page.
    Page {
        /// The generation it belongs to.
        generation: u64,
        /// What to fetch.
        fetch: Fetch,
        /// The filter.
        filter: Filter,
        /// Set to stop a scan.
        cancel: CancelFlag,
    },
    /// The extent of the log.
    Extent {
        /// The generation it belongs to.
        generation: u64,
    },
    /// How many rows the filter hides.
    Hidden {
        /// The generation it belongs to.
        generation: u64,
        /// The filter.
        filter: Filter,
        /// Set to stop the count.
        cancel: CancelFlag,
    },
    /// Follow the log from `cursor` on (`None`: from the start of an empty
    /// log). Replaces any tail watched before.
    WatchTail {
        /// The generation it belongs to.
        generation: u64,
        /// The filter.
        filter: Filter,
        /// The newest id delivered so far.
        cursor: Option<i64>,
    },
    /// Stop following.
    StopTail,
    /// What the view needs of the tail from now on.
    TailMode(TailMode),
}

/// What the worker found.
#[derive(Debug)]
pub enum Reply {
    /// The answer to a [`Job::Page`].
    Page {
        /// The generation of the job.
        generation: u64,
        /// What was asked.
        fetch: Fetch,
        /// The rows, or why not.
        result: Result<Fetched<GridRow>, String>,
    },
    /// The answer to a [`Job::Extent`].
    Extent {
        /// The generation of the job.
        generation: u64,
        /// The extent, or why not.
        result: Result<Option<Extent>, String>,
    },
    /// The answer to a [`Job::Hidden`]; `None` when cancelled.
    Hidden {
        /// The generation of the job.
        generation: u64,
        /// The count.
        count: Option<u64>,
    },
    /// How far a scan has come.
    Progress {
        /// The generation of the job.
        generation: u64,
        /// Rows looked at so far.
        scanned: u64,
    },
    /// Rows the tail found.
    Tail {
        /// The generation of the watch.
        generation: u64,
        /// The rows, newest first.
        fetched: Fetched<GridRow>,
    },
    /// Rows the tail counted without formatting them (#664).
    TailCount {
        /// The generation of the watch.
        generation: u64,
        /// How many.
        count: u64,
        /// The oldest of their ids.
        first: i64,
        /// The newest of their ids.
        newest: i64,
    },
}

/// The UI's end of the worker.
#[derive(Debug)]
pub struct Worker {
    jobs: Sender<Job>,
    /// Jobs sent and not yet taken: a hidden count stops while it is not 0.
    waiting: Arc<AtomicUsize>,
    replies: Receiver<Reply>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    /// Starts the worker. `wake` runs after every reply.
    ///
    /// # Errors
    ///
    /// The error from spawning the thread.
    pub fn start(
        source: Arc<dyn PageSource>,
        offset: Arc<OffsetFn>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> io::Result<Self> {
        let (jobs, inbox) = mpsc::channel();
        let (outbox, replies) = mpsc::channel();
        let waiting = Arc::new(AtomicUsize::new(0));
        let taken = Arc::clone(&waiting);
        let thread = std::thread::Builder::new()
            .name(String::from("query-worker"))
            .spawn(move || {
                Runner {
                    source,
                    offset,
                    wake,
                    outbox,
                    tail: None,
                    mode: TailMode::Rows,
                    counted: None,
                    counted_at: None,
                    interval: FAST,
                    waiting: taken,
                    hidden: None,
                }
                .run(&inbox);
            })?;
        Ok(Self {
            jobs,
            waiting,
            replies,
            thread: Some(thread),
        })
    }

    /// Queues a job.
    pub fn send(&self, job: Job) {
        // Counted before it is sent, so a running count sees it in time.
        self.waiting.fetch_add(1, Ordering::AcqRel);
        // A worker that is gone cannot answer; the view shows its status.
        if self.jobs.send(job).is_err() {
            self.waiting.fetch_sub(1, Ordering::AcqRel);
        }
    }

    /// The next reply, if one is waiting.
    #[must_use]
    pub fn poll(&self) -> Option<Reply> {
        self.replies.try_recv().ok()
    }

    /// Ends the thread and waits for it.
    pub fn shutdown(mut self) {
        let thread = self.thread.take();
        drop(self);
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

struct Watch {
    generation: u64,
    filter: Filter,
    /// The newest id looked at: delivered, or scanned without a match.
    cursor: Option<i64>,
}

/// Rows the tail counted and has not told the UI yet.
#[derive(Debug, Clone, Copy)]
struct Counted {
    generation: u64,
    count: u64,
    first: i64,
    newest: i64,
}

/// A hidden count that has not finished.
struct HiddenJob {
    generation: u64,
    filter: Filter,
    cancel: CancelFlag,
    progress: HiddenCount,
}

struct Runner {
    source: Arc<dyn PageSource>,
    offset: Arc<OffsetFn>,
    wake: Arc<dyn Fn() + Send + Sync>,
    outbox: Sender<Reply>,
    tail: Option<Watch>,
    mode: TailMode,
    /// Rows counted and not told yet.
    counted: Option<Counted>,
    /// When a count was last told.
    counted_at: Option<Instant>,
    interval: Duration,
    waiting: Arc<AtomicUsize>,
    hidden: Option<HiddenJob>,
}

impl Runner {
    fn reply(&self, reply: Reply) {
        if self.outbox.send(reply).is_ok() {
            (self.wake)();
        }
    }

    fn run(mut self, inbox: &Receiver<Job>) {
        loop {
            let next = if self.hidden.is_some() {
                // The count runs only while nothing else waits.
                match inbox.try_recv() {
                    Ok(job) => Ok(job),
                    Err(TryRecvError::Empty) => {
                        self.count_hidden();
                        continue;
                    }
                    Err(TryRecvError::Disconnected) => return,
                }
            } else if self.tail.is_some() {
                inbox.recv_timeout(self.interval)
            } else {
                inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match next {
                Ok(job) => {
                    self.waiting.fetch_sub(1, Ordering::AcqRel);
                    self.job(job);
                }
                Err(RecvTimeoutError::Timeout) => self.poll_tail(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn job(&mut self, job: Job) {
        match job {
            Job::Page {
                generation,
                fetch,
                filter,
                cancel,
            } => {
                if cancel.is_cancelled() {
                    return;
                }
                let make = |row: Row| GridRow::new(row, &*self.offset);
                if let Some(result) = self.page(generation, fetch, &filter, &cancel, false, &make) {
                    self.reply(Reply::Page {
                        generation,
                        fetch,
                        result,
                    });
                }
            }
            Job::Extent { generation } => {
                let result = self.source.extent();
                self.reply(Reply::Extent { generation, result });
            }
            Job::Hidden {
                generation,
                filter,
                cancel,
            } => {
                // Replaces a count of an older filter; it runs once the
                // inbox is empty.
                self.hidden = Some(HiddenJob {
                    generation,
                    filter,
                    cancel,
                    progress: HiddenCount::default(),
                });
            }
            Job::WatchTail {
                generation,
                filter,
                cursor,
            } => {
                // The new watch counts again from its own cursor.
                self.counted = None;
                self.interval = FAST;
                self.tail = Some(Watch {
                    generation,
                    filter,
                    cursor,
                });
            }
            Job::StopTail => {
                self.tail = None;
                self.counted = None;
            }
            Job::TailMode(mode) => {
                self.mode = mode;
                if mode != TailMode::Hidden {
                    self.tell_count();
                }
            }
        }
    }

    /// Counts on until the count is done, cancelled, or another job waits.
    fn count_hidden(&mut self) {
        let Some(mut job) = self.hidden.take() else {
            return;
        };
        if job.cancel.is_cancelled() {
            return;
        }
        let (cancel, waiting) = (job.cancel.clone(), Arc::clone(&self.waiting));
        let stop: Stop =
            Arc::new(move || cancel.is_cancelled() || waiting.load(Ordering::Acquire) > 0);
        match self.source.hidden(&job.filter, &mut job.progress, stop) {
            Ok(true) => self.reply(Reply::Hidden {
                generation: job.generation,
                count: Some(job.progress.total()),
            }),
            // Stopped: on again after the jobs that wait, unless cancelled.
            Ok(false) => {
                if !job.cancel.is_cancelled() {
                    self.hidden = Some(job);
                }
            }
            Err(_) => self.reply(Reply::Hidden {
                generation: job.generation,
                count: None,
            }),
        }
    }

    /// Reads one page, in steps, over one session. `None` when the job was
    /// cancelled, or for a `tail` poll, when another job waits: the poll is
    /// asked again later, and a tail poll sends no progress.
    fn page<T>(
        &self,
        generation: u64,
        fetch: Fetch,
        filter: &Filter,
        cancel: &CancelFlag,
        tail: bool,
        make: &dyn Fn(Row) -> T,
    ) -> Option<Result<Fetched<T>, String>> {
        let (mut cursor, direction) = match fetch {
            Fetch::Older { cursor } => (Some(cursor), Direction::Older),
            Fetch::Newer { cursor } => (Some(cursor), Direction::Newer),
            Fetch::Seek { cursor, .. } => (cursor, Direction::Older),
        };
        let mut rows: Vec<T> = Vec::new();
        let mut scanned = 0_u64;
        let mut reported = Instant::now();
        let mut session = self.source.session();
        loop {
            let request = PageRequest {
                generation,
                filter: filter.clone(),
                cursor,
                direction,
                limit: PAGE_SIZE.saturating_sub(rows.len()).max(1),
            };
            #[cfg(feature = "tracy")]
            let fetch_started = Instant::now();
            let page = match session.page(&request, cancel) {
                Ok(page) => page,
                Err(error) => return Some(Err(error)),
            };
            #[cfg(feature = "tracy")]
            if let Some(client) = tracy_client::Client::running() {
                client.plot(
                    tracy_client::plot_name!("page fetch ms"),
                    fetch_started.elapsed().as_secs_f64() * 1000.0,
                );
            }
            if page.cancelled || cancel.is_cancelled() {
                return None;
            }
            scanned = scanned.saturating_add(page.scanned);
            let block = page.rows.into_iter().map(make);
            match direction {
                // Older blocks follow what is held.
                Direction::Older => rows.extend(block),
                // Newer blocks come in front of it.
                Direction::Newer => {
                    let mut joined: Vec<T> = block.collect();
                    joined.append(&mut rows);
                    rows = joined;
                }
            }
            match page.resume {
                Some(next) if rows.len() < PAGE_SIZE => {
                    cursor = Some(next);
                    if tail {
                        if self.waiting.load(Ordering::Acquire) > 0 {
                            return None;
                        }
                    } else if reported.elapsed() >= PROGRESS_EVERY {
                        reported = Instant::now();
                        self.reply(Reply::Progress {
                            generation,
                            scanned,
                        });
                    }
                }
                _ => {
                    return Some(Ok(Fetched {
                        rows,
                        more: page.more,
                    }));
                }
            }
        }
    }

    fn poll_tail(&mut self) {
        if self.mode == TailMode::Rows {
            // Rows counted before come first, so the view knows of them.
            self.tell_count();
            let offset = Arc::clone(&self.offset);
            let make = move |row: Row| GridRow::new(row, &*offset);
            if let Some((generation, fetched)) = self.tail_fetch(&make, |row| row.id) {
                self.reply(Reply::Tail {
                    generation,
                    fetched,
                });
            }
            return;
        }
        if let Some((generation, fetched)) = self.tail_fetch(&|row: Row| row.id, |id| *id) {
            let (Some(&newest), Some(&first)) = (fetched.rows.first(), fetched.rows.last()) else {
                return;
            };
            let count = u64::try_from(fetched.rows.len()).unwrap_or(u64::MAX);
            let counted = self.counted.get_or_insert(Counted {
                generation,
                count: 0,
                first,
                newest,
            });
            counted.count = counted.count.saturating_add(count);
            counted.first = counted.first.min(first);
            counted.newest = counted.newest.max(newest);
        }
        let due = self.counted_at.is_none_or(|at| at.elapsed() >= COUNT_EVERY);
        if self.mode == TailMode::Count && due {
            self.tell_count();
        }
    }

    /// Sends the rows counted so far, if any.
    fn tell_count(&mut self) {
        if let Some(counted) = self.counted.take() {
            self.counted_at = Some(Instant::now());
            self.reply(Reply::TailCount {
                generation: counted.generation,
                count: counted.count,
                first: counted.first,
                newest: counted.newest,
            });
        }
    }

    /// Waits longer for the next poll, as this one found nothing: from a
    /// floor, as a zero interval doubled is still zero, and a worker that
    /// polls without a pause pegs a core (#653).
    fn back_off(&mut self) {
        self.interval = (self.interval.max(FAST) * 2).min(SLOW);
    }

    /// One poll of the tail: the rows newer than the cursor, made with
    /// `make`, newest first; `None` when there are none (or a job waits).
    /// `id` gives a made row's id.
    fn tail_fetch<T>(
        &mut self,
        make: &dyn Fn(Row) -> T,
        id: impl Fn(&T) -> i64,
    ) -> Option<(u64, Fetched<T>)> {
        let watch = self.tail.as_ref()?;
        let (generation, cursor) = (watch.generation, watch.cursor);
        let filter = watch.filter.clone();
        // Nothing stops a tail scan from outside: it gives way to any job
        // that waits instead, a new filter or `StopTail` among them.
        let cancel = CancelFlag::new();
        // Every row up to this id is looked at by a poll that scans to the
        // head, whether it matches or not (#656). Unfiltered, every row
        // matches and the delivered rows move the cursor.
        let head = if filter.is_empty() {
            None
        } else {
            self.source.newest_id().ok().flatten()
        };
        if let (Some(head), Some(seen)) = (head, cursor)
            && head <= seen
        {
            // Nothing is newer, and a page would open the store's files again
            // to say so: a log at rest is polled once a second.
            self.back_off();
            return None;
        }
        let fetch = cursor.map_or(
            Fetch::Seek {
                index: 0,
                cursor: None,
            },
            |cursor| Fetch::Newer { cursor },
        );
        let fetched = match self.page(generation, fetch, &filter, &cancel, true, make) {
            Some(Ok(fetched)) => fetched,
            // A job waits: asked again after it.
            None => return None,
            // A read that failed is tried again at the slow pace.
            Some(Err(_)) => {
                self.interval = SLOW;
                return None;
            }
        };
        // The poll covered everything up to the head: a seek starts there,
        // and newer rows that all fit end there.
        let covered = cursor.is_none() || !fetched.more;
        if covered && let (Some(head), Some(watch)) = (head, &mut self.tail) {
            watch.cursor = Some(watch.cursor.map_or(head, |seen| seen.max(head)));
        }
        if fetched.rows.is_empty() {
            self.back_off();
            return None;
        }
        let newest = fetched.rows.first().map(&id);
        // Only a batch of newer rows that did not fit is drained at once.
        // `more` of the first poll (no cursor yet, the newest page) means
        // older rows exist, which the tail never fetches.
        let catching_up = fetched.more && cursor.is_some();
        if let Some(watch) = &mut self.tail {
            watch.cursor = newest.max(watch.cursor);
        }
        self.interval = if catching_up { Duration::ZERO } else { FAST };
        Some((generation, fetched))
    }
}

#[cfg(test)]
#[expect(clippy::panic, reason = "a test panics on an unexpected reply")]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Duration, Instant};

    use peekbuddy_core::event::Kind;
    use peekbuddy_core::filter::KindSet;
    use peekbuddy_core::query::{CancelFlag, Filter, PAGE_SIZE};

    use super::{Job, Reply, TailMode, Worker};
    use crate::source::fake::FakeLog;
    use crate::timeline::Fetch;

    fn start(log: &Arc<FakeLog>) -> (Worker, Arc<AtomicU32>) {
        let wakes = Arc::new(AtomicU32::new(0));
        let counter = Arc::clone(&wakes);
        let worker = Worker::start(
            Arc::clone(log) as Arc<dyn crate::source::PageSource>,
            Arc::new(|_| 0),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        )
        .unwrap();
        (worker, wakes)
    }

    fn next(worker: &Worker) -> Reply {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(reply) = worker.poll() {
                return reply;
            }
            assert!(Instant::now() < deadline, "no reply within 10 s");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn page(worker: &Worker, generation: u64, fetch: Fetch) {
        worker.send(Job::Page {
            generation,
            fetch,
            filter: Filter::default(),
            cancel: CancelFlag::new(),
        });
    }

    fn ids(reply: Reply) -> Vec<i64> {
        match reply {
            Reply::Page { result, .. } => result.unwrap().rows.iter().map(|r| r.id).collect(),
            Reply::Tail { fetched, .. } => fetched.rows.iter().map(|r| r.id).collect(),
            other => panic!("{other:?}"),
        }
    }

    /// #658: a page asked for while the hidden count runs is answered at
    /// once; the count stops for it and finishes afterwards.
    #[test]
    fn a_page_sent_during_a_hidden_count_is_answered_at_once() {
        let log = FakeLog::new(1_000);
        log.set_hidden(5);
        log.slow_hidden(Duration::from_millis(800));
        let (worker, _) = start(&log);
        worker.send(Job::Hidden {
            generation: 1,
            filter: Filter::default_view(),
            cancel: CancelFlag::new(),
        });
        let deadline = Instant::now() + Duration::from_secs(10);
        while !log.order().contains(&"hidden") {
            assert!(Instant::now() < deadline, "the count never started");
            std::thread::sleep(Duration::from_millis(1));
        }
        let asked = Instant::now();
        page(
            &worker,
            1,
            Fetch::Seek {
                index: 0,
                cursor: None,
            },
        );
        let reply = next(&worker);
        let waited = asked.elapsed();
        assert!(matches!(reply, Reply::Page { .. }), "{reply:?}");
        assert!(waited < Duration::from_millis(400), "{waited:?}");
        match next(&worker) {
            Reply::Hidden { count, .. } => assert_eq!(count, Some(5)),
            other => panic!("{other:?}"),
        }
        worker.shutdown();
    }

    /// A count of a filter that was replaced is not answered.
    #[test]
    fn a_cancelled_hidden_count_is_dropped() {
        let log = FakeLog::new(10);
        log.slow_hidden(Duration::from_millis(300));
        let (worker, _) = start(&log);
        let cancel = CancelFlag::new();
        worker.send(Job::Hidden {
            generation: 1,
            filter: Filter::default_view(),
            cancel: cancel.clone(),
        });
        cancel.cancel();
        worker.send(Job::Extent { generation: 2 });
        assert!(matches!(next(&worker), Reply::Extent { generation: 2, .. }));
        std::thread::sleep(Duration::from_millis(400));
        assert!(worker.poll().is_none());
        worker.shutdown();
    }

    /// A filter that no row of the fake log passes.
    fn created_only() -> Filter {
        Filter {
            kinds: Some(KindSet::of(&[Kind::Created])),
            ..Filter::default()
        }
    }

    /// #656: a filtered tail that finds nothing moves its cursor to the head
    /// it scanned to; the polls after the first scan only new rows, send
    /// nothing and wake nobody.
    #[test]
    fn a_filtered_tail_without_matches_scans_only_new_rows() {
        let log = FakeLog::new(10_000);
        log.match_only(|_| false);
        let (worker, wakes) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: created_only(),
            cursor: None,
        });
        let deadline = Instant::now() + Duration::from_secs(10);
        while log.heads() < 4 {
            assert!(Instant::now() < deadline, "four polls did not happen");
            std::thread::sleep(Duration::from_millis(5));
        }
        // The first poll scanned all of it, the others asked only for the
        // newest id.
        assert_eq!(log.scans(), [10_000]);
        log.grow(5);
        while log.scans().len() < 2 {
            assert!(Instant::now() < deadline, "the new rows were not scanned");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(log.scans(), [10_000, 5]);
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
        assert!(worker.poll().is_none());
        worker.shutdown();
    }

    /// #656: a tail scan gives way to a job that arrives while it runs.
    #[test]
    fn a_job_is_answered_while_a_tail_scan_runs() {
        let log = FakeLog::new(10_000);
        log.match_only(|_| false);
        log.step(1_000);
        log.slow_pages(Duration::from_millis(50));
        let (worker, _) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: created_only(),
            cursor: None,
        });
        let deadline = Instant::now() + Duration::from_secs(10);
        while log.calls() < 2 {
            assert!(Instant::now() < deadline, "the scan did not start");
            std::thread::sleep(Duration::from_millis(1));
        }
        let asked = Instant::now();
        worker.send(Job::Extent { generation: 2 });
        let reply = next(&worker);
        let waited = asked.elapsed();
        assert!(
            matches!(reply, Reply::Extent { generation: 2, .. }),
            "{reply:?}"
        );
        assert!(waited < Duration::from_millis(200), "{waited:?}");
        worker.shutdown();
    }

    #[test]
    fn no_query_runs_on_the_calling_thread() {
        let log = FakeLog::new(1_000);
        let (worker, wakes) = start(&log);
        let me = std::thread::current().id();
        page(
            &worker,
            1,
            Fetch::Seek {
                index: 0,
                cursor: None,
            },
        );
        worker.send(Job::Extent { generation: 1 });
        worker.send(Job::Hidden {
            generation: 1,
            filter: Filter::default_view(),
            cancel: CancelFlag::new(),
        });
        for _ in 0..3 {
            next(&worker);
        }
        let threads = log.threads();
        assert_ne!(threads.len(), 0);
        assert!(threads.iter().all(|thread| *thread != me), "{threads:?}");
        assert_eq!(wakes.load(Ordering::SeqCst), 3, "each reply woke the UI");
        worker.shutdown();
    }

    #[test]
    fn a_page_comes_back_in_display_order_with_its_fetch_and_generation() {
        let log = FakeLog::new(1_000);
        let (worker, _) = start(&log);
        let fetch = Fetch::Seek {
            index: 0,
            cursor: None,
        };
        page(&worker, 7, fetch);
        match next(&worker) {
            Reply::Page {
                generation,
                fetch: got,
                result,
            } => {
                assert_eq!((generation, got), (7, fetch));
                let fetched = result.unwrap();
                assert_eq!(fetched.rows.len(), PAGE_SIZE);
                assert_eq!(fetched.rows.first().map(|r| r.id), Some(1_000));
                assert_eq!(fetched.rows.last().map(|r| r.id), Some(801));
                assert!(fetched.more);
                // The text is ready: nothing is formatted on the UI thread.
                assert_eq!(fetched.rows[0].file_name(), "f1000.txt");
            }
            other => panic!("{other:?}"),
        }
        worker.send(Job::Extent { generation: 7 });
        match next(&worker) {
            Reply::Extent { result, .. } => {
                let extent = result.unwrap().unwrap();
                assert_eq!((extent.newest, extent.oldest), (1_000, 1));
            }
            other => panic!("{other:?}"),
        }
        worker.shutdown();
    }

    #[test]
    fn a_scan_in_steps_fills_the_page_and_keeps_the_order() {
        let log = FakeLog::new(1_000);
        log.step(30);
        let (worker, _) = start(&log);
        // Older: blocks of 30 follow one another.
        page(&worker, 1, Fetch::Older { cursor: 500 });
        let older = ids(next(&worker));
        assert_eq!(older.len(), PAGE_SIZE);
        assert_eq!(older.first(), Some(&499));
        assert!(older.windows(2).all(|pair| pair[0] - pair[1] == 1));
        // Newer: blocks of 30 come in front, nearest the cursor last.
        page(&worker, 1, Fetch::Newer { cursor: 100 });
        let newer = ids(next(&worker));
        assert_eq!(newer.len(), PAGE_SIZE);
        assert_eq!(newer.first(), Some(&300));
        assert_eq!(newer.last(), Some(&101));
        assert!(newer.windows(2).all(|pair| pair[0] - pair[1] == 1));
        assert!(log.calls() >= 2 * (PAGE_SIZE / 30), "{}", log.calls());
        worker.shutdown();
    }

    #[test]
    fn a_cancelled_job_is_not_run_and_not_answered() {
        let log = FakeLog::new(1_000);
        let (worker, _) = start(&log);
        let cancel = CancelFlag::new();
        cancel.cancel();
        worker.send(Job::Page {
            generation: 1,
            fetch: Fetch::Older { cursor: 500 },
            filter: Filter::default(),
            cancel,
        });
        // A later job proves the worker went on, and that nothing came before.
        worker.send(Job::Extent { generation: 2 });
        assert!(matches!(next(&worker), Reply::Extent { generation: 2, .. }));
        assert_eq!(log.calls(), 0);
        worker.shutdown();
    }

    #[test]
    fn the_tail_delivers_new_rows_and_wakes_the_ui_only_for_them() {
        let log = FakeLog::new(100);
        let (worker, wakes) = start(&log);
        worker.send(Job::WatchTail {
            generation: 3,
            filter: Filter::default(),
            cursor: Some(100),
        });
        // Nothing new: no reply, no wakeup, however long it polls.
        std::thread::sleep(Duration::from_millis(600));
        assert!(worker.poll().is_none());
        assert_eq!(wakes.load(Ordering::SeqCst), 0);

        log.grow(5);
        match next(&worker) {
            Reply::Tail {
                generation,
                fetched,
            } => {
                assert_eq!(generation, 3);
                let got: Vec<i64> = fetched.rows.iter().map(|r| r.id).collect();
                assert_eq!(got, vec![105, 104, 103, 102, 101]);
                assert!(!fetched.more);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        // The next poll starts after the rows it delivered.
        log.grow(2);
        assert_eq!(ids(next(&worker)), vec![107, 106]);
        worker.send(Job::StopTail);
        log.grow(1);
        std::thread::sleep(Duration::from_millis(700));
        assert!(worker.poll().is_none(), "a stopped tail does not poll");
        worker.shutdown();
    }

    /// #664: scrolled away, the tail sends a count, not rows.
    #[test]
    fn a_counting_tail_sends_how_many_and_formats_no_row() {
        let log = FakeLog::new(100);
        let (worker, wakes) = start(&log);
        worker.send(Job::TailMode(TailMode::Count));
        worker.send(Job::WatchTail {
            generation: 3,
            filter: Filter::default(),
            cursor: Some(100),
        });
        log.grow(5);
        match next(&worker) {
            Reply::TailCount {
                generation: 3,
                count: 5,
                first: 101,
                newest: 105,
            } => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(wakes.load(Ordering::SeqCst), 1);
        // Within a second, more rows are only added up.
        log.grow(2);
        std::thread::sleep(Duration::from_millis(600));
        assert!(worker.poll().is_none(), "at most one count a second");
        match next(&worker) {
            Reply::TailCount {
                count: 2,
                first: 106,
                newest: 107,
                ..
            } => {}
            other => panic!("{other:?}"),
        }
        worker.shutdown();
    }

    /// #664: while another tab is shown nobody is woken; the count goes out
    /// when rows are wanted again, before the rows that come after it.
    #[test]
    fn a_hidden_tail_wakes_nobody_and_tells_the_count_later() {
        let log = FakeLog::new(100);
        let (worker, wakes) = start(&log);
        worker.send(Job::TailMode(TailMode::Hidden));
        worker.send(Job::WatchTail {
            generation: 3,
            filter: Filter::default(),
            cursor: Some(100),
        });
        log.grow(5);
        std::thread::sleep(Duration::from_millis(800));
        log.grow(3);
        std::thread::sleep(Duration::from_millis(800));
        assert!(worker.poll().is_none());
        assert_eq!(
            wakes.load(Ordering::SeqCst),
            0,
            "no repaint for a hidden tab"
        );
        worker.send(Job::TailMode(TailMode::Rows));
        match next(&worker) {
            Reply::TailCount {
                count: 8,
                first: 101,
                newest: 108,
                ..
            } => {}
            other => panic!("{other:?}"),
        }
        log.grow(1);
        assert_eq!(ids(next(&worker)), vec![109]);
        worker.shutdown();
    }

    #[test]
    fn a_tail_that_was_reset_starts_again_from_the_given_cursor() {
        let log = FakeLog::new(100);
        let (worker, _) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: Filter::default(),
            cursor: Some(100),
        });
        log.grow(3);
        assert_eq!(ids(next(&worker)), vec![103, 102, 101]);
        // The UI refused the batch (a hole) and asks again from 100.
        worker.send(Job::WatchTail {
            generation: 1,
            filter: Filter::default(),
            cursor: Some(100),
        });
        assert_eq!(ids(next(&worker)), vec![103, 102, 101]);
        worker.shutdown();
    }

    #[test]
    fn an_empty_log_is_followed_from_its_start() {
        let log = FakeLog::new(0);
        let (worker, _) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: Filter::default(),
            cursor: None,
        });
        std::thread::sleep(Duration::from_millis(300));
        assert!(worker.poll().is_none());
        log.grow(2);
        assert_eq!(ids(next(&worker)), vec![2, 1]);
        worker.shutdown();
    }

    #[test]
    fn a_burst_is_drained_without_waiting_for_the_next_tick() {
        let log = FakeLog::new(10);
        let (worker, _) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: Filter::default(),
            cursor: Some(10),
        });
        log.grow(i64::try_from(3 * PAGE_SIZE).unwrap());
        let started = Instant::now();
        let mut total = 0;
        while total < 3 * PAGE_SIZE {
            total += ids(next(&worker)).len();
        }
        // Three full pages at the idle pace would take 750 ms.
        assert!(
            started.elapsed() < Duration::from_millis(700),
            "{:?}",
            started.elapsed()
        );
        worker.shutdown();
    }

    /// #653: a tail started without a cursor on a log with more than a page
    /// of rows used to poll without a pause, millions of page calls a second.
    #[test]
    fn a_tail_without_a_cursor_on_a_long_log_settles_down() {
        let log = FakeLog::new(1_000);
        let (worker, _) = start(&log);
        worker.send(Job::WatchTail {
            generation: 1,
            filter: Filter::default(),
            cursor: None,
        });
        std::thread::sleep(Duration::from_secs(1));
        let calls = log.calls();
        assert!(calls < 10, "{calls} page calls in one second");
        worker.shutdown();
    }
}
