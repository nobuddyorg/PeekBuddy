//! The writer thread, the ring in front of it and the spill path (#52).
//!
//! Capture pushes whole [`Batch`]es into a bounded ring and never touches the
//! disk. One thread owns the [`Writer`] and applies the group-commit
//! [`Policy`]. When the ring is full (the writer is stalled), pushes go to an
//! in-memory overflow list instead and a second thread appends them to the
//! spill file; from then on everything goes there until the writer has caught
//! up and replayed it, which keeps the id order. If even the spill cannot be
//! written (disk full) the batch is dropped and counted in
//! [`Stats::lost_batches`], and so is what a damaged spill file, or one that
//! stays unreadable, still held; the engine's capture sink reads the counter at
//! the end of every completion and, once the writer commits again
//! ([`Producer::is_failing`]), raises a `RingFull` gap on every watch, whose
//! reconcile finds what the batches held, so a loss is always detected (F2,
//! #622). Nothing here runs a timer: the writer waits with a
//! timeout only while events are pending, otherwise for ever.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use peekbuddy_core::event::RootIdx;

use crate::batch::Batch;
use crate::policy::{Pending, Policy};
use crate::retention::Caps;
use crate::spill::Spill;
use crate::writer::{
    Commit, Cursor, PAGE_BYTES, RootInfo, WAL_CHECKPOINT_BYTES, WriteError, Writer,
};

/// Quick retries of a commit before the writer reports itself failing.
const COMMIT_ATTEMPTS: u32 = 3;
/// Empty batches kept for reuse. A batch holds its buffers whatever it carries
/// (about 60 KB), so a burst that filled the ring must not leave that memory
/// behind: beyond this many the batches are freed.
const SPARE_BATCHES: usize = 64;
/// Pause between retries once the writer is failing (a full disk, say).
const FAILING_PAUSE: Duration = Duration::from_millis(100);

/// Reads of the spill file that may fail in a row, [`FAILING_PAUSE`] apart (5 s
/// in all), before the rest of it is given up and counted lost. Until then
/// nothing new is committed, so it cannot go on for ever.
const READ_ATTEMPTS: u32 = 50;

/// What the thread tells its observers after each commit.
#[derive(Debug, Clone, Copy)]
pub struct CommitInfo {
    /// What was written.
    pub commit: Commit,
    /// Batches in the commit.
    pub batches: usize,
    /// Batches waiting in the ring right after the commit.
    pub ring_depth: usize,
    /// Highest ring depth seen so far.
    pub ring_high_water: usize,
    /// Rows replayed from the spill in this commit.
    pub from_spill: bool,
    /// How long the write took, in microseconds (the attempts of a failing
    /// commit included).
    pub write_us: u64,
    /// Microseconds from the stamp of the first event of the commit to the end
    /// of its write: what a row waited in capture, ring and writer.
    pub age_us: u64,
}

/// Microseconds from `stamp` (a wall-clock stamp in FILETIME ticks) to now;
/// 0 when there is none or the clock went back.
fn age_us(stamp: Option<u64>) -> u64 {
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    let Some(stamp) = stamp else {
        return 0;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos() / 100).unwrap_or(0))
        + UNIX_EPOCH_TICKS;
    now.saturating_sub(stamp) / 10
}

/// A callback run before each commit attempt.
pub type BeforeCommit = Arc<dyn Fn() + Send + Sync>;

/// A callback that may touch the writer before a commit attempt.
pub type WriterHook = Arc<dyn Fn(&Writer) + Send + Sync>;

/// A callback told about each successful commit.
pub type CommitObserver = Arc<dyn Fn(&CommitInfo) + Send + Sync>;

/// A change in how well the store is doing, told once per change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// A reader holds a snapshot that keeps the WAL from being reset
    /// ([`Stats::wal_blocked`]). Ingest continues.
    WalBlocked,
    /// The reader let go.
    WalReleased,
    /// The writer cannot commit (a full disk, a read-only file) and keeps
    /// retrying ([`Stats::failing`]). Pushes overflow to the spill file.
    Failing,
    /// A commit worked again.
    Recovered,
}

/// A callback told about each change of [`Health`], from the writer thread.
/// It must not block.
pub type HealthObserver = Arc<dyn Fn(Health) + Send + Sync>;

/// Callbacks the pipeline calls from its threads.
#[derive(Clone, Default)]
pub struct Hooks {
    /// Called when the store becomes unwell or well again.
    pub on_health: Option<HealthObserver>,
    /// Called before each commit attempt (tests stall the writer here).
    pub before_commit: Option<BeforeCommit>,
    /// Called after each successful commit.
    pub on_commit: Option<CommitObserver>,
    /// Called with the writer before each commit attempt: fault injection
    /// changes the connection here (a page limit that stands for a full disk).
    pub before_attempt: Option<WriterHook>,
}

impl std::fmt::Debug for Hooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hooks").finish_non_exhaustive()
    }
}

/// How the pipeline is sized.
#[derive(Debug, Clone)]
pub struct Config {
    /// Commit policy.
    pub policy: Policy,
    /// Batches the ring holds before overflow goes to the spill file.
    pub ring_batches: usize,
    /// Directory of the spill file (`spill/` in the data dir).
    pub spill_dir: PathBuf,
    /// Callbacks.
    pub hooks: Hooks,
    /// WAL size that triggers a passive checkpoint. A log twice that size
    /// after a checkpoint means a reader holds it ([`Stats::wal_blocked`]).
    pub wal_checkpoint_bytes: u64,
}

impl Config {
    /// The defaults with `spill_dir`.
    #[must_use]
    pub fn new(spill_dir: PathBuf) -> Self {
        Self {
            policy: Policy::default(),
            // 65,536 events at 256 per batch, about 15 MB when full: a
            // full batch holds about 57 KB, and 700 of them (the 170k events
            // of the spike's burst deficit, 17k events/s for 10 s) were the
            // whole 40 MB burst budget on their own. On a hosted runner whose
            // disk the churn saturated the engine peaked at 54-56 MB with
            // those 700 full (#497). A longer deficit goes to the spill file,
            // in order and without loss.
            ring_batches: 256,
            spill_dir,
            hooks: Hooks::default(),
            wal_checkpoint_bytes: WAL_CHECKPOINT_BYTES,
        }
    }
}

/// The outcome of [`Producer::push`].
#[derive(Debug)]
pub enum Push {
    /// Queued for the writer. An empty batch to refill comes back.
    Queued(Batch),
    /// The ring was full or a spill is active: the batch goes through the
    /// spill file. An empty batch to refill comes back.
    Overflow(Batch),
    /// The pipeline is closed; the batch comes back untouched.
    Closed(Batch),
}

/// Counters of the pipeline.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    /// Rows committed.
    pub rows: u64,
    /// Commits.
    pub commits: u64,
    /// Batches that went through the spill file.
    pub spilled_batches: u64,
    /// Batches dropped because they could not be written anywhere, or not be
    /// read back from the spill file.
    pub lost_batches: u64,
    /// Bytes cut from the spill file of a previous run at start because its
    /// last record was not whole (a crash in the middle of an append). They
    /// were never replayed.
    pub torn_tail_bytes: u64,
    /// Highest ring depth.
    pub ring_high_water: usize,
    /// Commits that failed, attempts included.
    pub commit_failures: u64,
    /// A reader holds a snapshot that keeps the WAL from being reset: the
    /// log is at least twice the checkpoint size after a checkpoint. Ingest
    /// continues and the log grows; the state clears when the reader lets go.
    pub wal_blocked: bool,
    /// Checkpoints the writer ran, and the longest one in microseconds: the
    /// writer commits nothing while it runs one.
    pub checkpoints: u64,
    /// See [`Stats::checkpoints`].
    pub checkpoint_max_us: u64,
    /// The writer cannot commit right now and keeps retrying (a full disk,
    /// a read-only file). Pushes overflow to the spill file meanwhile; the
    /// state clears itself with the first commit that works.
    pub failing: bool,
}

#[derive(Default)]
struct State {
    queue: VecDeque<Batch>,
    overflow: VecDeque<Batch>,
    free: Vec<Batch>,
    cursors: Vec<Cursor>,
    /// Roots to register before the next write (a watch armed while the
    /// engine runs).
    roots: Vec<RootInfo>,
    /// Retention caps to apply at the next commit boundary, with the time
    /// (FILETIME ticks) they are measured from (#625).
    caps: Option<(Caps, u64)>,
    /// The newest cursor of each root: the one handed to [`Producer::set_cursor`]
    /// last, or the one the database had at start.
    saved: Vec<Cursor>,
    spilling: bool,
    spiller_busy: bool,
    closed: bool,
    pushed: u64,
    done: u64,
    /// Batches that could not be spilled: how many, and how many were pushed
    /// before them.
    unspilled: VecDeque<(u64, u64)>,
    high_water: usize,
}

impl State {
    /// `count` more batches, the oldest, are committed or lost. Ones that
    /// could not be spilled count once everything older is done: a flush
    /// counts, and would not wait for the older ones otherwise.
    fn finish(&mut self, count: u64) {
        self.done += count;
        while let Some((lost, _)) = self
            .unspilled
            .pop_front_if(|(_, before)| *before <= self.done)
        {
            self.done += lost;
        }
    }
}

struct Shared {
    state: Mutex<State>,
    /// Wakes the writer: a batch, a cursor, a close.
    writer_wake: Condvar,
    /// Wakes the spiller: an overflow batch, a close.
    spiller_wake: Condvar,
    /// Signalled when `done` advances.
    progress: Condvar,
    /// Signalled when the overflow list or the ring got room.
    room: Condvar,
    spill: Mutex<Spill>,
    capacity: usize,
    rows: AtomicU64,
    commits: AtomicU64,
    spilled: AtomicU64,
    lost: AtomicU64,
    failures: AtomicU64,
    failing: AtomicBool,
    wal_blocked: AtomicBool,
    checkpoints: AtomicU64,
    checkpoint_max_us: AtomicU64,
    torn_tail_bytes: u64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Capture's handle: cheap to clone, never blocks on disk.
#[derive(Clone)]
pub struct Producer {
    shared: Arc<Shared>,
}

impl std::fmt::Debug for Producer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Producer").finish_non_exhaustive()
    }
}

impl Producer {
    /// An empty batch, recycled when one is available.
    #[must_use]
    pub fn new_batch(&self) -> Batch {
        lock(&self.shared.state)
            .free
            .pop()
            .unwrap_or_else(Batch::standard)
    }

    /// Hands a filled batch to the writer. Does not wait for the disk, except
    /// when the ring and as many more batches again are waiting for the spill
    /// file: then the memory of the overflow list would grow with every
    /// batch, so capture waits here until the spiller has made room. The
    /// notification buffer of the watch fills meanwhile and the overflow it
    /// causes is a gap like any other, which the reconcile closes.
    pub fn push(&self, batch: Batch) -> Push {
        let mut state = lock(&self.shared.state);
        while !state.closed
            && (state.spilling || state.queue.len() >= self.shared.capacity)
            && state.overflow.len() >= self.shared.capacity
        {
            state = self
                .shared
                .room
                .wait_timeout(state, Duration::from_millis(50))
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
        if state.closed {
            return Push::Closed(batch);
        }
        // Capture pushes a batch per completion, often a few events in
        // storage for 256: a batch that fits behind the last one not yet
        // taken goes into it, in order, so the ring holds events and not
        // empty storage (#497). It counts as part of that batch.
        let spilling = state.spilling;
        let tail = if spilling {
            state.overflow.back_mut()
        } else {
            state.queue.back_mut()
        };
        if tail.is_some_and(|tail| tail.absorb(&batch)) {
            drop(state);
            let mut spare = batch;
            spare.clear();
            return if spilling {
                Push::Overflow(spare)
            } else {
                Push::Queued(spare)
            };
        }
        state.pushed += 1;
        let spare = state.free.pop().unwrap_or_else(Batch::standard);
        if !state.spilling && state.queue.len() < self.shared.capacity {
            state.queue.push_back(batch);
            let depth = state.queue.len();
            state.high_water = state.high_water.max(depth);
            drop(state);
            self.shared.writer_wake.notify_one();
            return Push::Queued(spare);
        }
        state.spilling = true;
        state.overflow.push_back(batch);
        drop(state);
        self.shared.spiller_wake.notify_one();
        Push::Overflow(spare)
    }

    /// Waits until everything pushed so far (by anyone) is committed or
    /// counted lost, at most `deadline`: the same wait as
    /// [`Pipeline::flush`], for producers that do not own the pipeline.
    ///
    /// # Errors
    ///
    /// [`FlushTimeout`] when the deadline passed first.
    pub fn flush(&self, deadline: Duration) -> Result<Flushed, FlushTimeout> {
        flush_shared(&self.shared, deadline)
    }

    /// Batches lost since the pipeline started.
    #[must_use]
    pub fn lost_batches(&self) -> u64 {
        self.shared.lost.load(Ordering::Relaxed)
    }

    /// Whether the writer cannot commit right now ([`Stats::failing`]).
    #[must_use]
    pub fn is_failing(&self) -> bool {
        self.shared.failing.load(Ordering::Relaxed)
    }

    /// Queues a capture cursor to be written with the next commit.
    pub fn set_cursor(&self, cursor: Cursor) {
        let mut state = lock(&self.shared.state);
        state.cursors.retain(|queued| queued.root != cursor.root);
        state.cursors.push(cursor);
        if let Some(saved) = state.saved.iter_mut().find(|s| s.root == cursor.root) {
            *saved = cursor;
        } else {
            state.saved.push(cursor);
        }
        drop(state);
        self.shared.writer_wake.notify_one();
    }

    /// Registers a root with the running writer. The writer registers it
    /// before it writes anything it takes from the ring or the spill file
    /// afterwards, so a batch pushed after this call never meets an unknown
    /// root (which would cost the whole group). Does not wait for the disk.
    /// A root that cannot be registered (a full disk) is tried again with
    /// every write; until then its rows are lost, and counted so.
    pub fn register_root(&self, info: RootInfo) {
        let mut state = lock(&self.shared.state);
        state.roots.retain(|queued| queued.idx != info.idx);
        state.roots.push(info);
        drop(state);
        self.shared.writer_wake.notify_one();
    }

    /// Replaces the retention caps of the running writer (#625). The writer
    /// applies them between two commits, deletes what they no longer allow
    /// and writes the purge rows; `now` (FILETIME ticks) is what segment ages
    /// are measured from. Does not wait for the disk.
    pub fn set_caps(&self, caps: Caps, now: u64) {
        lock(&self.shared.state).caps = Some((caps, now));
        self.shared.writer_wake.notify_one();
    }

    /// Waits until everything pushed before the call is committed, however
    /// long that takes, as long as the writer gets on: gives up when it has
    /// committed nothing for `stalled`, or when `stop` is set.
    ///
    /// # Errors
    ///
    /// [`FlushTimeout`].
    pub fn flush_while_moving(
        &self,
        stalled: Duration,
        stop: &AtomicBool,
    ) -> Result<Flushed, FlushTimeout> {
        flush_moving(&self.shared, stalled, stop)
    }

    /// The cursor of `root` to resume from (#260): the last one handed to
    /// [`Producer::set_cursor`], which the writer commits behind the rows
    /// pushed before it, or else the one the database held when the pipeline
    /// started. `None` when the root never had one.
    #[must_use]
    pub fn saved_cursor(&self, root: RootIdx) -> Option<Cursor> {
        lock(&self.shared.state)
            .saved
            .iter()
            .find(|saved| saved.root == root)
            .copied()
    }
}

fn flush_shared(shared: &Shared, deadline: Duration) -> Result<Flushed, FlushTimeout> {
    let until = Instant::now() + deadline;
    let mut state = lock(&shared.state);
    let target = state.pushed;
    while state.done < target {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(FlushTimeout);
        }
        state = shared
            .progress
            .wait_timeout(state, left)
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0;
    }
    drop(state);
    Ok(Flushed {
        rows: shared.rows.load(Ordering::Relaxed),
        lost_batches: shared.lost.load(Ordering::Relaxed),
    })
}

/// [`Producer::flush_while_moving`].
fn flush_moving(
    shared: &Shared,
    stalled: Duration,
    stop: &AtomicBool,
) -> Result<Flushed, FlushTimeout> {
    let mut state = lock(&shared.state);
    let target = state.pushed;
    // The replay of an earlier run's spill commits without counting batches.
    let position = |state: &State| (state.done, shared.commits.load(Ordering::Relaxed));
    let mut last = position(&state);
    let mut since = Instant::now();
    while state.done < target {
        if stop.load(Ordering::Acquire) {
            return Err(FlushTimeout);
        }
        let now = position(&state);
        if now != last {
            last = now;
            since = Instant::now();
        } else if since.elapsed() >= stalled {
            return Err(FlushTimeout);
        }
        state = shared
            .progress
            .wait_timeout(state, STOP_CHECK.min(stalled))
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0;
    }
    drop(state);
    Ok(Flushed {
        rows: shared.rows.load(Ordering::Relaxed),
        lost_batches: shared.lost.load(Ordering::Relaxed),
    })
}

/// How often [`Producer::flush_while_moving`] looks at its stop flag.
const STOP_CHECK: Duration = Duration::from_millis(100);

/// What a flush reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flushed {
    /// Rows committed in total so far.
    pub rows: u64,
    /// Batches lost since the pipeline started.
    pub lost_batches: u64,
}

/// A flush that did not finish in time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlushTimeout;

/// The running pipeline.
pub struct Pipeline {
    shared: Arc<Shared>,
    writer: Option<JoinHandle<Writer>>,
    spiller: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for Pipeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pipeline").finish_non_exhaustive()
    }
}

fn now_ns(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

impl Pipeline {
    /// Starts the threads around `writer`. A spill file left by a previous
    /// run is replayed before new batches are accepted into the ring.
    ///
    /// # Errors
    ///
    /// The I/O error from opening the spill directory or spawning a thread.
    pub fn start(writer: Writer, config: Config) -> std::io::Result<Self> {
        let (generation, consumed) = writer.spill_position();
        // A cursor that cannot be read must not look like a first run, which
        // resumes without a gap.
        let saved = writer.cursors().map_err(std::io::Error::other)?;
        let spill = Spill::open(&config.spill_dir, generation, consumed)?;
        let torn_tail_bytes = spill.torn_bytes();
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                spilling: spill.has_pending() || spill.given_up().is_some(),
                saved,
                ..State::default()
            }),
            writer_wake: Condvar::new(),
            spiller_wake: Condvar::new(),
            progress: Condvar::new(),
            room: Condvar::new(),
            spill: Mutex::new(spill),
            capacity: config.ring_batches.max(1),
            rows: AtomicU64::new(0),
            commits: AtomicU64::new(0),
            spilled: AtomicU64::new(0),
            lost: AtomicU64::new(0),
            failures: AtomicU64::new(0),
            failing: AtomicBool::new(false),
            wal_blocked: AtomicBool::new(false),
            checkpoints: AtomicU64::new(0),
            checkpoint_max_us: AtomicU64::new(0),
            torn_tail_bytes,
        });
        let (for_writer, for_spiller) = (Arc::clone(&shared), Arc::clone(&shared));
        let spiller = std::thread::Builder::new()
            .name(String::from("spill"))
            .spawn(move || spill_loop(&for_spiller))?;
        let writer = std::thread::Builder::new()
            .name(String::from("writer"))
            .spawn(move || {
                write_loop(
                    writer,
                    &for_writer,
                    &config.policy,
                    &config.hooks,
                    config.wal_checkpoint_bytes,
                )
            })?;
        Ok(Self {
            shared,
            writer: Some(writer),
            spiller: Some(spiller),
        })
    }

    /// A producer handle for capture.
    #[must_use]
    pub fn producer(&self) -> Producer {
        Producer {
            shared: Arc::clone(&self.shared),
        }
    }

    /// Counters.
    #[must_use]
    pub fn stats(&self) -> Stats {
        Stats {
            rows: self.shared.rows.load(Ordering::Relaxed),
            commits: self.shared.commits.load(Ordering::Relaxed),
            spilled_batches: self.shared.spilled.load(Ordering::Relaxed),
            lost_batches: self.shared.lost.load(Ordering::Relaxed),
            ring_high_water: lock(&self.shared.state).high_water,
            commit_failures: self.shared.failures.load(Ordering::Relaxed),
            failing: self.shared.failing.load(Ordering::Relaxed),
            wal_blocked: self.shared.wal_blocked.load(Ordering::Relaxed),
            checkpoints: self.shared.checkpoints.load(Ordering::Relaxed),
            checkpoint_max_us: self.shared.checkpoint_max_us.load(Ordering::Relaxed),
            torn_tail_bytes: self.shared.torn_tail_bytes,
        }
    }

    /// Waits until everything pushed so far is committed (or counted lost),
    /// at most `deadline`. The engine calls it on quit and `WM_ENDSESSION`
    /// (5 s, F19) before the final checkpoint.
    ///
    /// # Errors
    ///
    /// [`FlushTimeout`] when the deadline passed first; the data that was not
    /// written stays in the ring or the spill file.
    pub fn flush(&self, deadline: Duration) -> Result<Flushed, FlushTimeout> {
        flush_shared(&self.shared, deadline)
    }

    /// Stops accepting batches, lets the writer commit what is queued, saves
    /// overflow to the spill file and returns the writer for the final
    /// checkpoint.
    #[must_use]
    pub fn close(mut self) -> Option<Writer> {
        lock(&self.shared.state).closed = true;
        self.shared.room.notify_all();
        self.shared.writer_wake.notify_all();
        self.shared.spiller_wake.notify_all();
        let writer = self.writer.take().and_then(|thread| thread.join().ok());
        if let Some(thread) = self.spiller.take() {
            let _ = thread.join();
        }
        writer
    }
}

/// Moves overflow batches to the spill file.
fn spill_loop(shared: &Shared) {
    loop {
        let mut state = lock(&shared.state);
        while state.overflow.is_empty() && !state.closed {
            state = shared
                .spiller_wake
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        // Several records per sync: under a burst the sync is what limits
        // the spill, and the writer replays meanwhile.
        let take = state.overflow.len().min(SPILL_GROUP);
        let mut group: Vec<Batch> = state.overflow.drain(..take).collect();
        if group.is_empty() {
            return;
        }
        let before = state.pushed - (state.overflow.len() + take) as u64;
        state.spiller_busy = true;
        drop(state);
        shared.room.notify_all();

        let written = lock(&shared.spill).append_group(&group);
        let count = group.len() as u64;
        match written {
            Ok(()) => {
                shared.spilled.fetch_add(count, Ordering::Relaxed);
            }
            Err(_) => {
                shared.lost.fetch_add(count, Ordering::Relaxed);
            }
        }
        for batch in &mut group {
            batch.clear();
        }
        let mut state = lock(&shared.state);
        state.spiller_busy = false;
        if written.is_err() {
            // A lost batch counts as done, so a flush cannot hang on it.
            state.unspilled.push_back((count, before));
            state.finish(0);
            shared.progress.notify_all();
        }
        for batch in group {
            if state.free.len() < shared.capacity.min(SPARE_BATCHES) {
                state.free.push(batch);
            }
        }
        shared.writer_wake.notify_one();
    }
}

/// The most overflow batches the spiller writes with one sync.
const SPILL_GROUP: usize = 64;

enum Work {
    /// Batches and cursors to commit; `from_spill` marks a replayed record and
    /// `counted` whether it was pushed (and counted) by this run.
    Group {
        batches: Vec<Batch>,
        /// Batches that were folded into these.
        folded: u64,
        cursors: Vec<Cursor>,
        from_spill: bool,
        counted: bool,
        /// Generation and end offset of a replayed record.
        spill_end: Option<(u32, u64)>,
        replayed: Option<Replayed>,
    },
    CursorsOnly(Vec<Cursor>),
    /// Roots are waiting to be registered and nothing else is.
    Roots,
    /// The writer has been idle since the last commit: checkpoint once.
    Checkpoint,
    Stop,
}

/// Where a replayed group came from.
#[derive(Debug, Clone, Copy)]
struct Replayed {
    /// The offset of its first record.
    from: u64,
    /// There are no records: the rest of the file is given up, and so many
    /// records of this run with it.
    given_up: Option<u64>,
}

/// How long after the last commit an idle writer runs its one checkpoint.
const IDLE_CHECKPOINT: Duration = Duration::from_secs(1);

enum Step {
    Work(Work),
    /// The spill state changed; look at the queue again.
    Again,
    /// The file could not be read: try again after a pause.
    Later,
    /// Nothing to replay now (closing with records left for the next start).
    Skip,
}

/// Replays the next spill records, up to `max_events` events in one commit
/// (the live path groups the same way; a commit per record made a backlog
/// of small records take minutes), or finishes the file when it is empty.
fn replay_step(
    shared: &Shared,
    replay: &mut Batch,
    pending: &mut Pending,
    clock: Instant,
    (closed, max_events): (bool, usize),
) -> Step {
    let mut spill = lock(&shared.spill);
    if closed && (spill.has_pending() || spill.given_up().is_some()) {
        // Quitting: the rest stays in the file for the next start, and so
        // does a loss, which may not be possible to commit.
        return Step::Skip;
    }
    let generation = spill.generation();
    let counted = spill.is_own();
    let from = spill.position();
    let mut batches: Vec<Batch> = Vec::new();
    let mut events = 0;
    let mut spill_end = 0;
    let mut unreadable = false;
    while events < max_events {
        let end = match spill.next(replay) {
            Ok(Some(end)) => end,
            Ok(None) => break,
            Err(_) => {
                unreadable = true;
                break;
            }
        };
        let mut batch = Batch::standard();
        std::mem::swap(&mut batch, replay);
        events += batch.len();
        pending.add(now_ns(clock), batch.len());
        batches.push(batch);
        spill_end = end;
    }
    if batches.is_empty() && unreadable && spill.read_failures() >= READ_ATTEMPTS {
        spill.give_up();
    }
    // What was read before the damage is committed first: until the loss is
    // committed too, the file stays and a crash does not hide it.
    let given_up = spill.given_up().filter(|_| batches.is_empty());
    if !batches.is_empty() || given_up.is_some() {
        drop(spill);
        let cursors = std::mem::take(&mut lock(&shared.state).cursors);
        return Step::Work(Work::Group {
            batches,
            folded: 0,
            cursors,
            from_spill: true,
            counted,
            spill_end: Some(given_up.map_or((generation, spill_end), |file| file.position)),
            replayed: Some(Replayed {
                from,
                given_up: given_up.map(|file| file.own),
            }),
        });
    }
    if unreadable || spill.has_pending() {
        // The records are still there: read them again in a moment.
        return Step::Later;
    }
    // Everything written so far is replayed (or counted lost).
    // The file is done only when the spiller has nothing more for it; the
    // lock on the file is held, so it cannot start a record meanwhile.
    let mut state = lock(&shared.state);
    if !state.overflow.is_empty() || state.spiller_busy {
        drop(state);
        return Step::Skip;
    }
    spill.finish();
    if state.queue.is_empty() {
        state.spilling = false;
    }
    drop(state);
    drop(spill);
    Step::Again
}

/// A batch of at most this many events is folded into the one before it in
/// the group. Larger ones are kept: to copy them costs more than their
/// storage, and they come fast enough to be committed soon.
const FOLD_EVENTS: usize = 16;

/// Takes `batch` into the group of the next commit, and returns its storage
/// when its events went into the last batch of the group. A trickle of changes
/// has a batch of one event each, in storage for 256 (57 KB): the group waits
/// for dozens of them.
fn take_into(group: &mut Vec<Batch>, batch: Batch) -> Option<Batch> {
    if batch.len() <= FOLD_EVENTS && group.last_mut().is_some_and(|last| last.absorb(&batch)) {
        let mut spare = batch;
        spare.clear();
        return Some(spare);
    }
    group.push(batch);
    None
}

/// Waits for the next unit of work and, for a queue batch, collects the group
/// the policy says belongs to one commit.
fn next_work(
    shared: &Shared,
    policy: &Policy,
    pending: &mut Pending,
    clock: Instant,
    replay: &mut Batch,
    dirty_since: Option<Instant>,
) -> Work {
    let mut group: Vec<Batch> = Vec::new();
    let mut folded = 0;
    let mut state = lock(&shared.state);
    loop {
        if let Some(batch) = state.queue.pop_front() {
            pending.add(now_ns(clock), batch.len());
            group.push(batch);
            // Linger from the first event, take whatever is queued.
            loop {
                if pending.due(now_ns(clock), policy) {
                    break;
                }
                if let Some(batch) = state.queue.pop_front() {
                    pending.add(now_ns(clock), batch.len());
                    if let Some(spare) = take_into(&mut group, batch) {
                        folded += 1;
                        if state.free.len() < shared.capacity.min(SPARE_BATCHES) {
                            state.free.push(spare);
                        }
                    }
                    continue;
                }
                if state.closed {
                    break;
                }
                let Some(wait) = pending.wait_ns(now_ns(clock), policy) else {
                    break;
                };
                state = shared
                    .writer_wake
                    .wait_timeout(state, Duration::from_nanos(wait))
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .0;
            }
            let cursors = std::mem::take(&mut state.cursors);
            return Work::Group {
                batches: group,
                folded,
                cursors,
                from_spill: false,
                counted: true,
                spill_end: None,
                replayed: None,
            };
        }
        // Nothing queued. Older data in the spill file comes next, while the
        // spiller may still be adding newer records behind it: the file is
        // finished only when the spiller has nothing in flight.
        if state.spilling {
            let closed = state.closed;
            drop(state);
            match replay_step(shared, replay, pending, clock, (closed, policy.max_events)) {
                Step::Work(work) => return work,
                Step::Again => {
                    state = lock(&shared.state);
                    continue;
                }
                Step::Later => {
                    std::thread::sleep(FAILING_PAUSE);
                    state = lock(&shared.state);
                    continue;
                }
                Step::Skip => {
                    state = lock(&shared.state);
                    // The spiller may have finished between the look at it
                    // and this lock, and its wake-up went nowhere.
                    if !state.closed && state.overflow.is_empty() && !state.spiller_busy {
                        continue;
                    }
                }
            }
        }
        if !state.cursors.is_empty() {
            return Work::CursorsOnly(std::mem::take(&mut state.cursors));
        }
        if !state.roots.is_empty() || state.caps.is_some() {
            return Work::Roots;
        }
        if state.closed && state.overflow.is_empty() && !state.spiller_busy {
            return Work::Stop;
        }
        // Idle. With nothing committed since the last checkpoint there is no
        // deadline and no timer at all: wait for a push. Right after a
        // commit one one-shot wait ends the burst with a checkpoint.
        if let Some(since) = dirty_since {
            let left = IDLE_CHECKPOINT.saturating_sub(since.elapsed());
            if left.is_zero() {
                return Work::Checkpoint;
            }
            state = shared
                .writer_wake
                .wait_timeout(state, left)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        } else {
            state = shared
                .writer_wake
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

fn write_loop(
    mut writer: Writer,
    shared: &Shared,
    policy: &Policy,
    hooks: &Hooks,
    wal_checkpoint_bytes: u64,
) -> Writer {
    let clock = Instant::now();
    let mut pending = Pending::new();
    let mut replay = Batch::standard();
    let mut dirty_since: Option<Instant> = None;
    let mut unregistered: Vec<RootInfo> = Vec::new();
    loop {
        let work = next_work(
            shared,
            policy,
            &mut pending,
            clock,
            &mut replay,
            dirty_since,
        );
        // After the work was taken: a root registered before any of its
        // batches was pushed is in the list by now.
        register_roots(&mut writer, shared, &mut unregistered);
        apply_caps(&mut writer, shared);
        match work {
            Work::Stop => return writer,
            Work::Roots => {}
            Work::Checkpoint => {
                let _ = timed_checkpoint(&mut writer, shared);
                dirty_since = None;
            }
            Work::CursorsOnly(cursors) => {
                let _ = writer.write(&[], &cursors);
            }
            Work::Group {
                mut batches,
                folded,
                cursors,
                from_spill,
                counted,
                spill_end,
                replayed,
            } => {
                pending.clear();
                let target = GroupTarget {
                    cursors: &cursors,
                    folded,
                    from_spill,
                    counted,
                    spill_end,
                    replayed,
                };
                commit_group(&mut writer, shared, hooks, &mut batches, &target);
                dirty_since.get_or_insert_with(Instant::now);
                // Between batches under sustained churn: size-triggered.
                if writer.wal_log_bytes() >= wal_checkpoint_bytes {
                    // A checkpoint that cannot catch up with a log past twice
                    // the threshold: a reader holds a snapshot. The file keeps
                    // its size after the log is reset, so the log the
                    // checkpoint reports decides, not the file.
                    if let Ok((log, done)) = timed_checkpoint(&mut writer, shared) {
                        let log_bytes = u64::try_from(log).unwrap_or(0) * PAGE_BYTES;
                        let blocked =
                            done < log && log_bytes >= wal_checkpoint_bytes.saturating_mul(2);
                        if shared.wal_blocked.swap(blocked, Ordering::Relaxed) != blocked {
                            tell(
                                hooks,
                                if blocked {
                                    Health::WalBlocked
                                } else {
                                    Health::WalReleased
                                },
                            );
                        }
                    }
                    dirty_since = None;
                }
            }
        }
    }
}

/// Applies the caps queued by [`Producer::set_caps`] and writes the purge
/// rows they caused.
fn apply_caps(writer: &mut Writer, shared: &Shared) {
    let Some((caps, now)) = lock(&shared.state).caps.take() else {
        return;
    };
    writer.set_caps(caps, now);
    // A failure leaves the rows waiting for the next commit.
    let _ = writer.flush_system_rows();
}

/// Registers the roots queued by [`Producer::register_root`], and those that
/// `failed` before.
fn register_roots(writer: &mut Writer, shared: &Shared, failed: &mut Vec<RootInfo>) {
    for info in std::mem::take(&mut lock(&shared.state).roots) {
        failed.retain(|earlier| earlier.idx != info.idx);
        failed.push(info);
    }
    // One that fails is unknown to the writer: its rows are dropped with their
    // group and counted lost, which the engine reports as a gap.
    failed.retain(|info| writer.register_root(info).is_err());
}

/// A passive checkpoint, counted and timed: the writer commits nothing while
/// it runs.
fn timed_checkpoint(writer: &mut Writer, shared: &Shared) -> Result<(i64, i64), WriteError> {
    let began = Instant::now();
    let result = writer.checkpoint_passive();
    shared.checkpoints.fetch_add(1, Ordering::Relaxed);
    shared.checkpoint_max_us.fetch_max(
        u64::try_from(began.elapsed().as_micros()).unwrap_or(u64::MAX),
        Ordering::Relaxed,
    );
    result
}

fn tell(hooks: &Hooks, health: Health) {
    if let Some(observer) = &hooks.on_health {
        observer(health);
    }
}

/// What a commit carries besides the batches.
#[derive(Clone, Copy)]
struct GroupTarget<'a> {
    cursors: &'a [Cursor],
    /// Batches that were pushed and are part of another one of the group.
    folded: u64,
    from_spill: bool,
    counted: bool,
    spill_end: Option<(u32, u64)>,
    replayed: Option<Replayed>,
}

impl GroupTarget<'_> {
    /// Records of this run that are given up with this commit.
    fn given_up_own(&self) -> u64 {
        self.replayed
            .and_then(|replayed| replayed.given_up)
            .unwrap_or(0)
    }

    /// Counts what went with a file that was given up. A loss of a previous
    /// run alone counts too: it has to become a gap. A lost batch counts as
    /// done, so a flush cannot hang on it, but only now: a flush counts, and
    /// the batches of the group are older.
    fn count_given_up(&self, shared: &Shared, state: &mut State) {
        if let Some(own) = self.replayed.and_then(|replayed| replayed.given_up) {
            shared.lost.fetch_add(own.max(1), Ordering::Relaxed);
            state.finish(own);
        }
    }
}

/// A group the writer could not commit before shutdown: appended to the spill
/// file, or left in it when it came from there, so the next start replays it.
/// Counted lost only when the spill file cannot take it either.
fn give_to_spill(shared: &Shared, group: &mut Vec<Batch>, target: &GroupTarget<'_>) {
    let count = group.len() as u64;
    let mut spill = lock(&shared.spill);
    if let Some(replayed) = target.replayed {
        // Read, not committed: the next start finds the records, or the
        // damage, again.
        spill.rewind(replayed.from, count);
    } else {
        for batch in group.iter() {
            if spill.append(batch).is_err() {
                shared.lost.fetch_add(1, Ordering::Relaxed);
            } else {
                shared.spilled.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    drop(spill);
    let mut state = lock(&shared.state);
    if target.counted {
        state.finish(count + target.folded + target.given_up_own());
    }
    group.clear();
    drop(state);
    shared.progress.notify_all();
}

/// Writes one group, retrying while the store cannot take it, then recycles
/// its batches.
fn commit_group(
    writer: &mut Writer,
    shared: &Shared,
    hooks: &Hooks,
    group: &mut Vec<Batch>,
    target: &GroupTarget<'_>,
) {
    let GroupTarget {
        mut cursors,
        folded,
        from_spill,
        counted,
        spill_end,
        ..
    } = *target;
    let mut outcome: Option<Commit> = None;
    let mut dropped = 0;
    let mut attempt: u32 = 0;
    let write_started = Instant::now();
    // The group is drained after the commit: note the first stamp now (the
    // queue is in order, so the first event is the oldest).
    let first_ts = group
        .first()
        .and_then(|batch| batch.iter().next())
        .map(|(event, _)| event.ts);
    loop {
        attempt += 1;
        if let Some(before) = &hooks.before_commit {
            before();
        }
        if let Some(before) = &hooks.before_attempt {
            before(writer);
        }
        match writer.write_with_spill(group, cursors, spill_end) {
            Ok(commit) => {
                outcome = Some(commit);
                break;
            }
            Err(WriteError::UnknownRoot(_)) => {
                // These rows can never be stored. The position behind them
                // has to be, or they would be read again at the next start.
                dropped = group.len() as u64;
                group.clear();
                cursors = &[];
                if spill_end.is_none() {
                    break;
                }
            }
            Err(_) => {
                shared.failures.fetch_add(1, Ordering::Relaxed);
                if attempt < COMMIT_ATTEMPTS {
                    std::thread::sleep(Duration::from_millis(50));
                    continue;
                }
                // The disk is full or the file unwritable: keep the group and
                // retry. Pushes fill the ring and then overflow to the spill
                // file, in order; nothing is dropped. On shutdown the group
                // goes to the spill file too, to be replayed at the next start.
                if !shared.failing.swap(true, Ordering::Relaxed) {
                    tell(hooks, Health::Failing);
                }
                if lock(&shared.state).closed {
                    give_to_spill(shared, group, target);
                    shared.failing.store(false, Ordering::Relaxed);
                    return;
                }
                std::thread::sleep(FAILING_PAUSE);
            }
        }
    }
    if shared.failing.swap(false, Ordering::Relaxed) {
        tell(hooks, Health::Recovered);
    }
    if let Some(position) = spill_end {
        lock(&shared.spill).committed(position);
    }
    let count = group.len() as u64 + dropped + folded;
    let mut state = lock(&shared.state);
    match outcome {
        Some(commit) if dropped == 0 => {
            shared.rows.fetch_add(commit.rows, Ordering::Relaxed);
            shared.commits.fetch_add(1, Ordering::Relaxed);
            if let Some(observer) = &hooks.on_commit {
                observer(&CommitInfo {
                    commit,
                    batches: group.len(),
                    ring_depth: state.queue.len(),
                    ring_high_water: state.high_water,
                    from_spill,
                    write_us: u64::try_from(write_started.elapsed().as_micros())
                        .unwrap_or(u64::MAX),
                    age_us: age_us(first_ts),
                });
            }
        }
        _ => {
            shared.lost.fetch_add(count, Ordering::Relaxed);
        }
    }
    if counted {
        state.finish(count);
    }
    target.count_given_up(shared, &mut state);
    for mut batch in group.drain(..) {
        batch.clear();
        if state.free.len() < shared.capacity.min(SPARE_BATCHES) {
            state.free.push(batch);
        }
    }
    drop(state);
    shared.progress.notify_all();
}
