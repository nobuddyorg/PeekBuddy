//! The reconcile worker (#46): one background thread that walks a root when
//! something asks for it.
//!
//! Triggers are an overflow, a ring-full gap, a restored watch, an engine
//! start and a USN journal gap; never a timer. While a root is being walked,
//! further triggers for it are coalesced into one follow-up run. The thread
//! runs in `THREAD_MODE_BACKGROUND_BEGIN`, checks a stop flag once per
//! directory and sleeps on a condition variable when idle (no wakeups).
//!
//! The rows go to the store through [`StoreRows`]; the snapshot is committed
//! only after those rows are durable.

use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use peekbuddy_core::event::{Event, GapReason, RootIdx, VolIdx};
use peekbuddy_core::name::WideStr;
use peekbuddy_core::reconcile::walk::{Config, Summary, run};
use peekbuddy_core::reconcile::{Depth, LiveLog, RowOut, Snapshot};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::pipeline::{Producer, Push};
use peekbuddy_win::reconcile::{BackgroundMode, DirLister};

use crate::live_filters::{FiltersInUse, LiveFilters};

/// How long a walk waits for its rows while the store commits nothing. While
/// it does commit there is no limit: a walk that gave up on a slow disk would
/// write all of its rows once more.
const STALLED: Duration = Duration::from_secs(30);
/// The pause before a root whose walk failed is walked again. It doubles with
/// every one that fails in a row: on a snapshot or a segment that is damaged
/// for good, each repeat lists the whole tree for nothing. The other roots do
/// not wait for it.
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_mins(5);
/// Walks in a row that may fail because the log cannot be read, half a
/// minute in all. The one after them does without what cannot be read: a
/// damaged segment does not heal, and the watch would show its gap for ever.
const UNREAD_WALKS: u32 = 5;

/// A root whose last walk failed.
#[derive(Debug, Clone, Copy)]
struct Trouble {
    /// It is not walked before.
    until: Instant,
    /// The pause after the next walk that fails.
    pause: Duration,
    /// Walks since the last good one that could not read the log.
    unread: u32,
}

impl Trouble {
    fn new() -> Self {
        Self {
            until: Instant::now(),
            pause: FIRST_PAUSE,
            unread: 0,
        }
    }

    fn rest(&mut self) {
        self.until = Instant::now() + self.pause;
        self.pause = (self.pause * 2).min(LONGEST_PAUSE);
    }
}

type Troubles = HashMap<RootIdx, Trouble>;

/// Told when a walk starts and ends, so the lifecycle machine can follow.
pub trait Observer: Send + Sync + 'static {
    /// A walk of `root` started.
    fn started(&self, root: RootIdx);
    /// A walk of `root` ended. `again`: it was cancelled or it failed, so it
    /// has to be repeated.
    fn finished(&self, root: RootIdx, again: bool);
}

/// An observer that does nothing.
#[derive(Debug, Clone, Copy)]
pub struct NoObserver;

impl Observer for NoObserver {
    fn started(&self, _: RootIdx) {}
    fn finished(&self, _: RootIdx, _: bool) {}
}

/// One root the worker can walk.
#[derive(Debug, Clone)]
pub struct RootSpec {
    /// The root's index.
    pub root: RootIdx,
    /// Its volume.
    pub vol: VolIdx,
    /// The `\\?\` path of the directory.
    pub path: Vec<u16>,
    /// How much of the tree a walk covers (#651).
    pub depth: Depth,
}

/// Rows into the writer queue, durable on [`RowOut::flush`].
pub struct StoreRows {
    producer: Producer,
    batch: Option<Batch>,
    lost_before: u64,
    /// The filters of the settings: a row they hide in views is flagged, as
    /// a live one is (#614). A walk's rows are never dropped.
    filters: Option<FiltersInUse>,
}

impl std::fmt::Debug for StoreRows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoreRows").finish_non_exhaustive()
    }
}

impl StoreRows {
    /// Rows through `producer`.
    #[must_use]
    pub fn new(producer: Producer) -> Self {
        let lost_before = producer.lost_batches();
        Self {
            producer,
            batch: None,
            lost_before,
            filters: None,
        }
    }

    /// Flags the rows `filters` hide in views.
    #[must_use]
    pub fn with_filters(mut self, filters: &Arc<LiveFilters>) -> Self {
        self.filters = Some(FiltersInUse::new(filters));
        self
    }

    fn send(&mut self) {
        if let Some(batch) = self.batch.take() {
            let (Push::Queued(spare) | Push::Overflow(spare) | Push::Closed(spare)) =
                self.producer.push(batch);
            self.batch = Some(spare);
        }
    }
}

impl RowOut for StoreRows {
    fn row(&mut self, event: &Event, name: &[u16]) {
        let mut flagged = *event;
        if let Some(filters) = &mut self.filters
            && !name.is_empty()
        {
            let _ = filters.mark(&mut flagged, WideStr::new(name));
        }
        let event = &flagged;
        let mut batch = self
            .batch
            .take()
            .unwrap_or_else(|| self.producer.new_batch());
        if batch.push(*event, name).is_err() {
            self.batch = Some(batch);
            self.send();
            batch = self
                .batch
                .take()
                .unwrap_or_else(|| self.producer.new_batch());
            let _ = batch.push(*event, name);
        }
        self.batch = Some(batch);
    }

    fn flush(&mut self, stop: &AtomicBool) -> bool {
        if self.batch.as_ref().is_some_and(|b| !b.is_empty()) {
            self.send();
        }
        match self.producer.flush_while_moving(STALLED, stop) {
            Ok(flushed) => {
                // Batches lost since the last walk may have held rows of this
                // one: the snapshot must not move past rows that are gone.
                let intact = flushed.lost_batches == self.lost_before;
                self.lost_before = flushed.lost_batches;
                intact
            }
            Err(_) => false,
        }
    }
}

/// What the worker did, for diagnostics and tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    /// Walks finished (including cancelled ones).
    pub runs: u64,
    /// Triggers folded into a walk that was already queued or running.
    pub coalesced: u64,
    /// The summary of the last walk.
    pub last: Option<Summary>,
}

struct State {
    queue: VecDeque<(RootIdx, Option<GapReason>)>,
    running: Option<RootIdx>,
    /// A trigger arrived for the running root: walk it once more.
    again: Option<(RootIdx, Option<GapReason>)>,
    stop: bool,
    stats: Stats,
}

struct Shared {
    state: Mutex<State>,
    /// The roots it can walk; a watch armed while the engine runs adds one.
    roots: Mutex<Vec<RootSpec>>,
    wake: Condvar,
    idle: Condvar,
    cancel: AtomicBool,
}

fn lock(state: &Mutex<State>) -> std::sync::MutexGuard<'_, State> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The worker thread.
#[derive(Debug)]
pub struct Reconciler {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shared").finish_non_exhaustive()
    }
}

impl Reconciler {
    /// Starts the worker for `roots`. The snapshot and the row sink move into
    /// the thread.
    ///
    /// # Errors
    ///
    /// The OS error when the thread cannot be spawned.
    pub fn start<N, R>(
        snapshot: N,
        rows: R,
        roots: Vec<RootSpec>,
        clock: fn() -> (u64, u64),
        observer: Arc<dyn Observer>,
    ) -> io::Result<Self>
    where
        N: Snapshot + Send + 'static,
        R: RowOut + Send + 'static,
    {
        Self::start_with_live(snapshot, rows, roots, clock, observer, None)
    }

    /// Like [`Reconciler::start`], with the live log a walk reads to find the
    /// entries that were created and deleted inside a gap (#290).
    ///
    /// # Errors
    ///
    /// The OS error when the thread cannot be spawned.
    pub fn start_with_live<N, R>(
        snapshot: N,
        rows: R,
        roots: Vec<RootSpec>,
        clock: fn() -> (u64, u64),
        observer: Arc<dyn Observer>,
        live: Option<Arc<dyn LiveLog + Send + Sync>>,
    ) -> io::Result<Self>
    where
        N: Snapshot + Send + 'static,
        R: RowOut + Send + 'static,
    {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                queue: VecDeque::new(),
                running: None,
                again: None,
                stop: false,
                stats: Stats::default(),
            }),
            roots: Mutex::new(roots),
            wake: Condvar::new(),
            idle: Condvar::new(),
            cancel: AtomicBool::new(false),
        });
        let inner = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name(String::from("peekbuddy-reconcile"))
            .spawn(move || {
                work(
                    &inner,
                    snapshot,
                    rows,
                    clock,
                    observer.as_ref(),
                    live.as_deref(),
                );
            })?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    /// Asks for a walk of `root`. A root that is already queued is not
    /// queued twice; one that is running gets exactly one follow-up.
    pub fn trigger(&self, root: RootIdx, reason: Option<GapReason>) {
        let mut state = lock(&self.shared.state);
        if state.stop {
            return;
        }
        if state.running == Some(root) {
            if state.again.is_some_and(|(r, _)| r == root) {
                state.stats.coalesced += 1;
            } else {
                state.again = Some((root, reason));
            }
        } else if state.queue.iter().any(|(r, _)| *r == root) {
            state.stats.coalesced += 1;
        } else {
            state.queue.push_back((root, reason));
        }
        drop(state);
        self.shared.wake.notify_one();
    }

    /// Adds a root it can walk (a watch armed while the engine runs); a
    /// root it knows already is replaced.
    pub fn add_root(&self, spec: RootSpec) {
        let mut roots = self
            .shared
            .roots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        roots.retain(|known| known.root != spec.root);
        roots.push(spec);
    }

    /// Stops the walk in progress at the next directory; the next queued
    /// trigger runs normally.
    pub fn cancel_current(&self) {
        self.shared.cancel.store(true, Ordering::Release);
    }

    /// The counters.
    #[must_use]
    pub fn stats(&self) -> Stats {
        lock(&self.shared.state).stats
    }

    /// Waits until nothing is queued or running, at most `timeout`.
    #[must_use]
    pub fn wait_idle(&self, timeout: Duration) -> bool {
        let mut state = lock(&self.shared.state);
        let deadline = Instant::now() + timeout;
        while !(state.queue.is_empty() && state.running.is_none() && state.again.is_none()) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            state = self
                .shared
                .idle
                .wait_timeout(state, left)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
        true
    }

    /// Cancels the walk in progress, drops what is queued and joins the
    /// thread.
    pub fn stop(&mut self) {
        {
            let mut state = lock(&self.shared.state);
            state.stop = true;
            state.queue.clear();
            state.again = None;
        }
        self.shared.cancel.store(true, Ordering::Release);
        self.shared.wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Reconciler {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Waits for the next root to walk: the first one queued that does not rest
/// after a walk that failed. `None` when the worker stops.
fn next_root(shared: &Shared, troubles: &Troubles) -> Option<(RootIdx, Option<GapReason>)> {
    let mut state = lock(&shared.state);
    loop {
        if state.stop {
            return None;
        }
        let now = Instant::now();
        let left = |root: RootIdx| {
            troubles
                .get(&root)
                .map_or(Duration::ZERO, |trouble: &Trouble| {
                    trouble.until.saturating_duration_since(now)
                })
        };
        let ready = state
            .queue
            .iter()
            .position(|(root, _)| left(*root).is_zero());
        if let Some(next) = ready.and_then(|at| state.queue.remove(at)) {
            state.running = Some(next.0);
            shared.cancel.store(false, Ordering::Release);
            return Some(next);
        }
        // No timer unless a root rests.
        state = match state.queue.iter().map(|(root, _)| left(*root)).min() {
            Some(rest) => {
                shared
                    .wake
                    .wait_timeout(state, rest)
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .0
            }
            None => shared
                .wake
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        };
    }
}

/// The root that was running is not any more; it is queued again as `next`,
/// or when it was asked for meanwhile.
fn done_with(shared: &Shared, next: Option<(RootIdx, Option<GapReason>)>) {
    let mut state = lock(&shared.state);
    state.running = None;
    let again = state.again.take();
    if let Some(next) = next.or(again).filter(|_| !state.stop) {
        state.queue.push_back(next);
    }
    drop(state);
    shared.idle.notify_all();
}

/// Takes the outcome of a walk into account; returns why it has to run again,
/// unless it was only cancelled.
fn judge(
    troubles: &mut Troubles,
    root: RootIdx,
    result: Option<&Result<Summary, String>>,
) -> Option<String> {
    let failed = match result {
        Some(Err(error)) => format!("the snapshot failed: {error}"),
        Some(Ok(summary)) if summary.cancelled => return None,
        Some(Ok(summary)) if summary.not_durable => String::from(if summary.log_unread {
            "the log could not be read"
        } else {
            "its rows did not reach the disk"
        }),
        _ => {
            troubles.remove(&root);
            return None;
        }
    };
    let trouble = troubles.entry(root).or_insert_with(Trouble::new);
    if matches!(result, Some(Ok(summary)) if summary.log_unread) {
        trouble.unread += 1;
    }
    trouble.rest();
    Some(failed)
}

fn work<N: Snapshot, R: RowOut>(
    shared: &Shared,
    mut snapshot: N,
    mut rows: R,
    clock: fn() -> (u64, u64),
    observer: &dyn Observer,
    live: Option<&(dyn LiveLog + Send + Sync)>,
) {
    let _background = BackgroundMode::enter();
    // Roots whose snapshot was matched to their folder in this run.
    let mut claimed: std::collections::HashSet<RootIdx> = std::collections::HashSet::new();
    let mut troubles = Troubles::new();
    while let Some((root, reason)) = next_root(shared, &troubles) {
        // A repeated walk writes its rows once more, which would only put a
        // store that is behind further behind: let it catch up first.
        if let Some(trouble) = troubles.get_mut(&root)
            && !rows.flush(&shared.cancel)
        {
            trouble.until = Instant::now() + FIRST_PAUSE;
            done_with(shared, Some((root, reason)));
            continue;
        }
        observer.started(root);
        let spec = shared
            .roots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .find(|spec| spec.root == root)
            .cloned();
        let result = spec.map(|spec| {
            if claimed.insert(spec.root) && snapshot.claim_root(spec.root.0, &spec.path).is_err() {
                claimed.remove(&spec.root);
            }
            let mut source = DirLister::new(&spec.path);
            let cfg = Config {
                root: spec.root,
                vol: spec.vol,
                depth: spec.depth,
                reason,
                cancel: &shared.cancel,
                clock,
                live: live.map(|log| log as &dyn LiveLog),
                live_required: troubles
                    .get(&root)
                    .is_none_or(|trouble| trouble.unread < UNREAD_WALKS),
            };
            run(&cfg, &mut source, &mut snapshot, &mut rows).map_err(|error| error.to_string())
        });
        let failed = judge(&mut troubles, root, result.as_ref());
        if let Some(why) = &failed {
            crate::instrument::log(&format!(
                "reconcile: a walk of root {} runs again, {why}",
                root.0
            ));
        }
        let summary = result.and_then(Result::ok);
        {
            let mut state = lock(&shared.state);
            state.stats.runs += 1;
            state.stats.last = summary;
        }
        observer.finished(
            root,
            failed.is_some() || summary.is_some_and(|summary| summary.cancelled),
        );
        done_with(shared, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared(queue: &[u16]) -> Shared {
        Shared {
            state: Mutex::new(State {
                queue: queue.iter().map(|root| (RootIdx(*root), None)).collect(),
                running: None,
                again: None,
                stop: false,
                stats: Stats::default(),
            }),
            roots: Mutex::new(Vec::new()),
            wake: Condvar::new(),
            idle: Condvar::new(),
            cancel: AtomicBool::new(false),
        }
    }

    /// One pause held up the gaps of every watch, for up to 15 minutes.
    #[test]
    fn a_root_that_rests_does_not_hold_up_the_others() {
        let shared = shared(&[0, 1]);
        let mut troubles = Troubles::new();
        let full = Err(String::from("full"));
        for _ in 0..5 {
            assert!(judge(&mut troubles, RootIdx(0), Some(&full)).is_some());
        }
        let began = Instant::now();
        let next = next_root(&shared, &troubles);
        assert_eq!(next.map(|(root, _)| root), Some(RootIdx(1)));
        assert!(began.elapsed() < Duration::from_secs(1));
        done_with(&shared, None);
        // Alone in the queue it is waited for.
        if let Some(trouble) = troubles.get_mut(&RootIdx(0)) {
            trouble.until = Instant::now() + Duration::from_millis(200);
        }
        let next = next_root(&shared, &troubles);
        assert_eq!(next.map(|(root, _)| root), Some(RootIdx(0)));
        assert!(began.elapsed() >= Duration::from_millis(200));
    }

    #[test]
    fn the_failures_of_a_root_are_its_own_and_end_with_a_good_walk() {
        let mut troubles = Troubles::new();
        let good = Ok(Summary::default());
        let unread = Ok(Summary {
            not_durable: true,
            log_unread: true,
            ..Summary::default()
        });
        let count = |troubles: &Troubles, root| troubles.get(&root).map(|trouble| trouble.unread);
        let cancelled = Ok(Summary {
            cancelled: true,
            ..Summary::default()
        });
        for walks in 1..=UNREAD_WALKS {
            assert!(judge(&mut troubles, RootIdx(0), Some(&unread)).is_some());
            assert!(judge(&mut troubles, RootIdx(1), Some(&good)).is_none());
            assert!(judge(&mut troubles, RootIdx(0), Some(&cancelled)).is_none());
            assert_eq!(count(&troubles, RootIdx(0)), Some(walks));
        }
        judge(&mut troubles, RootIdx(1), Some(&unread));
        assert_eq!(count(&troubles, RootIdx(1)), Some(1));
        // The walk that did without the log is over, so the count is too.
        let without = Ok(Summary {
            log_unread: true,
            ..Summary::default()
        });
        assert!(judge(&mut troubles, RootIdx(0), Some(&without)).is_none());
        assert!(!troubles.contains_key(&RootIdx(0)));
    }

    #[test]
    fn the_pause_doubles_up_to_its_limit() {
        let mut trouble = Trouble::new();
        trouble.rest();
        assert_eq!(trouble.pause, FIRST_PAUSE * 2);
        for _ in 0..40 {
            trouble.rest();
        }
        assert_eq!(trouble.pause, LONGEST_PAUSE);
    }

    #[test]
    fn a_root_that_was_asked_for_meanwhile_is_queued_once() {
        let shared = shared(&[]);
        lock(&shared.state).again = Some((RootIdx(3), None));
        done_with(&shared, Some((RootIdx(3), Some(GapReason::RingFull))));
        let state = lock(&shared.state);
        assert_eq!(state.queue.len(), 1);
        assert_eq!((state.running, state.again), (None, None));
    }
}
