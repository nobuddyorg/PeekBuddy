//! Fault injection in the store layer (#57): a full disk and an unwritable
//! file at the Nth write, with the pipeline around the writer. Nothing may be
//! lost or corrupted, the failing state must be visible, and the store must
//! recover on its own once writes work again.
#![expect(clippy::unwrap_used, reason = "tests unwrap")]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::pipeline::{Config, Health, Hooks, Pipeline, Producer, Push};
use peekbuddy_store::spill::Spill;
use peekbuddy_store::writer::{RootInfo, VolInfo, Writer};
use rusqlite::Connection;

fn event(ts: u64) -> Event {
    Event {
        ts,
        qpc: ts,
        src_ts: 0,
        source: Source::Rdcw,
        kind: Kind::Created,
        raw_mask: 1,
        source_info: 0,
        is_dir: false,
        size: 1,
        attrs: 0x20,
        reparse_tag: 0,
        file_id: u128::from(ts),
        parent_file_id: 5,
        usn: 0,
        vol: VolIdx(0),
        root: RootIdx(0),
        name: NameRef::EMPTY,
        name_kind: NameKind::Long,
        flags: Flags::NONE,
    }
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

struct Dirs(PathBuf);

impl Dirs {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("pb-faults-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn db(&self) -> PathBuf {
        self.0.join("segment.db")
    }

    fn spill(&self) -> PathBuf {
        self.0.join("spill")
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn open_writer(db: &Path) -> Writer {
    let mut writer = Writer::open(db).unwrap();
    writer
        .register_root(&RootInfo {
            idx: RootIdx(0),
            vol: VolInfo {
                guid: String::from("vol-1"),
                serial: 1,
                letter: Some(String::from("C:")),
                journal_id: None,
            },
            path: units(r"\\?\C:\watched"),
            recursive: true,
        })
        .unwrap();
    writer
}

fn push(producer: &Producer, first: u64, count: u64) -> bool {
    let mut batch = producer.new_batch();
    for ts in first..first + count {
        // A long name: every batch needs new pages, so a frozen database size
        // fails the commit at once instead of after the free pages are used.
        batch
            .push(
                event(ts),
                &units(&format!("d\\f{ts}-{}.txt", "x".repeat(200))),
            )
            .unwrap();
    }
    matches!(producer.push(batch), Push::Overflow(_))
}

fn stored_ts(db: &Path) -> Vec<u64> {
    let conn = Connection::open(db).unwrap();
    let mut statement = conn.prepare("SELECT ts FROM event ORDER BY id").unwrap();
    statement
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .map(|ts| u64::try_from(ts.unwrap()).unwrap())
        .collect()
}

fn integrity_ok(db: &Path) -> bool {
    let conn = Connection::open(db).unwrap();
    let result: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    result == "ok"
}

fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(30);
    while !condition() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What the injected fault does to the writer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// The database may not grow: `SQLITE_FULL`.
    Full,
    /// Every write is refused: `SQLITE_READONLY`.
    ReadOnly,
}

/// A pipeline whose writer hits `fault` while the returned flag is set.
fn faulty_pipeline(
    dirs: &Dirs,
    fault: Fault,
    faulting: &Arc<AtomicBool>,
    health: &Arc<Mutex<Vec<Health>>>,
) -> Pipeline {
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 4;
    let (flag, pages) = (Arc::clone(faulting), Arc::new(AtomicU32::new(0)));
    let told = Arc::clone(health);
    config.hooks = Hooks {
        on_health: Some(Arc::new(move |change| told.lock().unwrap().push(change))),
        before_attempt: Some(Arc::new(move |writer: &Writer| {
            match (fault, flag.load(Ordering::Relaxed)) {
                (Fault::Full, true) => {
                    // Freeze the database at the size it has now.
                    let now = pages.load(Ordering::Relaxed);
                    let pages_now = if now == 0 {
                        let now = writer.page_count().unwrap();
                        pages.store(now, Ordering::Relaxed);
                        now
                    } else {
                        now
                    };
                    writer.limit_pages(Some(pages_now)).unwrap();
                }
                (Fault::Full, false) => {
                    pages.store(0, Ordering::Relaxed);
                    writer.limit_pages(None).unwrap();
                }
                (Fault::ReadOnly, on) => writer.set_query_only(on).unwrap(),
            }
        })),
        ..Hooks::default()
    };
    Pipeline::start(open_writer(&dirs.db()), config).unwrap()
}

/// Pushes until the writer reports it is failing, then keeps pushing so the
/// ring fills and the overflow spills. Returns the next unused `ts`.
fn push_through_the_fault(pipeline: &Pipeline, start: u64) -> u64 {
    let producer = pipeline.producer();
    let mut next = start;
    wait_for("the writer to fail", || {
        push(&producer, next, 20);
        next += 20;
        pipeline.stats().failing
    });
    for _ in 0..40 {
        push(&producer, next, 20);
        next += 20;
    }
    next
}

#[test]
fn a_full_disk_loses_nothing_and_recovers_by_itself() {
    let dirs = Dirs::new("full");
    let faulting = Arc::new(AtomicBool::new(false));
    let health = Arc::new(Mutex::new(Vec::new()));
    let pipeline = faulty_pipeline(&dirs, Fault::Full, &faulting, &health);
    let producer = pipeline.producer();
    // Healthy first: the database has pages to freeze at.
    push(&producer, 1, 50);
    pipeline.flush(Duration::from_secs(30)).unwrap();

    faulting.store(true, Ordering::Relaxed);
    let next = push_through_the_fault(&pipeline, 51);
    let stats = pipeline.stats();
    assert!(stats.failing, "the failing state is visible");
    assert!(stats.commit_failures > 0);
    assert_eq!(stats.lost_batches, 0, "nothing is dropped");
    // The spill thread counts a batch after it wrote it, which may be a moment
    // after the pushes returned.
    wait_for("the spill file to take over", || {
        pipeline.stats().spilled_batches > 0
    });

    // Space is freed: the writer recovers, everything arrives once, in order.
    faulting.store(false, Ordering::Relaxed);
    pipeline.flush(Duration::from_secs(60)).unwrap();
    assert!(!pipeline.stats().failing);
    assert_eq!(pipeline.stats().lost_batches, 0);
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..next).collect::<Vec<u64>>());
    assert!(integrity_ok(&dirs.db()));
    // The change was told once each way, not once per retry.
    assert_eq!(
        *health.lock().unwrap(),
        [Health::Failing, Health::Recovered]
    );
}

#[test]
fn an_unwritable_file_is_the_same_story() {
    let dirs = Dirs::new("readonly");
    let faulting = Arc::new(AtomicBool::new(false));
    let health = Arc::new(Mutex::new(Vec::new()));
    let pipeline = faulty_pipeline(&dirs, Fault::ReadOnly, &faulting, &health);
    let producer = pipeline.producer();
    push(&producer, 1, 30);
    pipeline.flush(Duration::from_secs(30)).unwrap();

    faulting.store(true, Ordering::Relaxed);
    let next = push_through_the_fault(&pipeline, 31);
    assert!(pipeline.stats().failing);
    assert_eq!(pipeline.stats().lost_batches, 0);

    faulting.store(false, Ordering::Relaxed);
    pipeline.flush(Duration::from_secs(60)).unwrap();
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..next).collect::<Vec<u64>>());
    assert!(integrity_ok(&dirs.db()));
    assert_eq!(
        *health.lock().unwrap(),
        [Health::Failing, Health::Recovered]
    );
}

#[test]
fn closing_while_the_disk_is_full_keeps_the_data_for_the_next_start() {
    let dirs = Dirs::new("close");
    let faulting = Arc::new(AtomicBool::new(false));
    let health = Arc::new(Mutex::new(Vec::new()));
    let pipeline = faulty_pipeline(&dirs, Fault::Full, &faulting, &health);
    push(&pipeline.producer(), 1, 50);
    pipeline.flush(Duration::from_secs(30)).unwrap();

    faulting.store(true, Ordering::Relaxed);
    let next = push_through_the_fault(&pipeline, 51);
    // Shut down with the disk still full: the data goes to the spill file.
    let stats_before = pipeline.stats();
    assert_eq!(stats_before.lost_batches, 0);
    let writer = pipeline.close();
    assert!(writer.is_some(), "the writer thread ended in a panic");
    drop(writer);
    assert!(u64::try_from(stored_ts(&dirs.db()).len()).unwrap() < next - 1);

    // The next start, with space, replays it.
    let restarted = Pipeline::start(open_writer(&dirs.db()), Config::new(dirs.spill())).unwrap();
    // The old spill is replayed before anything new; a flush covers what was
    // pushed in this run, so push one more row and wait for it.
    push(&restarted.producer(), next, 1);
    restarted.flush(Duration::from_secs(60)).unwrap();
    drop(restarted.close());
    // Every row arrives exactly once. The ids may not follow capture order
    // around the shutdown: the group the writer held went to the end of the
    // spill file, behind the newer batches that overflowed earlier. The `ts`
    // column keeps the true order.
    let mut got = stored_ts(&dirs.db());
    got.sort_unstable();
    assert_eq!(got, (1..=next).collect::<Vec<u64>>());
    assert!(integrity_ok(&dirs.db()));
}

fn write_rows(writer: &mut Writer, first: u64, count: u64) {
    let mut batch = Batch::with_capacity(usize::try_from(count).unwrap() + 1, 1 << 20);
    for ts in first..first + count {
        batch
            .push(event(ts), &units(&format!("d\\f{ts}.txt")))
            .unwrap();
    }
    writer.write(&[batch], &[]).unwrap();
}

#[test]
fn a_reader_holding_a_snapshot_stops_the_wal_resetting_until_it_lets_go() {
    let dirs = Dirs::new("wal");
    let mut writer = open_writer(&dirs.db());
    let mut next = 1;
    for _ in 0..40 {
        write_rows(&mut writer, next, 200);
        next += 200;
    }
    let grown = writer.wal_bytes();
    assert!(grown > 100_000, "the WAL holds the commits: {grown}");

    // A reader opens a snapshot and sits on it, as a stuck viewer would.
    let reader = Connection::open(dirs.db()).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let seen: i64 = reader
        .query_row("SELECT count(*) FROM event", [], |row| row.get(0))
        .unwrap();
    assert_eq!(seen, 8_000);

    // The writer keeps ingesting; checkpoints cannot reset the log, so it grows.
    writer.checkpoint_passive().unwrap();
    for _ in 0..40 {
        write_rows(&mut writer, next, 200);
        next += 200;
    }
    let while_held = writer.wal_bytes();
    assert!(
        while_held > grown,
        "ingest continues and the WAL grows: {while_held} <= {grown}"
    );

    // The reader lets go: the next checkpoint and commit reuse the log from
    // its start, so it stops growing.
    reader.execute_batch("COMMIT").unwrap();
    writer.checkpoint_passive().unwrap();
    for _ in 0..40 {
        write_rows(&mut writer, next, 200);
        next += 200;
        writer.checkpoint_passive().unwrap();
    }
    let after = writer.wal_bytes();
    assert!(
        after <= while_held,
        "the WAL is reused: {after} > {while_held}"
    );
    assert!(integrity_ok(&dirs.db()));
}

#[test]
fn a_stuck_reader_is_reported_while_ingest_goes_on_and_clears_when_it_lets_go() {
    let dirs = Dirs::new("stuck");
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 8;
    // A small threshold so the test does not write 64 MiB.
    config.wal_checkpoint_bytes = 256 * 1024;
    let health = Arc::new(Mutex::new(Vec::new()));
    let told = Arc::clone(&health);
    config.hooks = Hooks {
        on_health: Some(Arc::new(move |change| told.lock().unwrap().push(change))),
        ..Hooks::default()
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    push(&producer, 1, 50);
    pipeline.flush(Duration::from_secs(30)).unwrap();

    // A viewer that opened a snapshot and never closed it.
    let reader = Connection::open(dirs.db()).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let seen: i64 = reader
        .query_row("SELECT count(*) FROM event", [], |row| row.get(0))
        .unwrap();
    assert_eq!(seen, 50);

    let mut next = 51;
    let until = Instant::now() + Duration::from_secs(30);
    while !pipeline.stats().wal_blocked {
        push(&producer, next, 20);
        next += 20;
        // Wait for the commit: a producer that outruns the writer sends the
        // rest to the spill file, where it waits for the ring to empty, and
        // the log would not grow.
        pipeline.flush(Duration::from_secs(30)).unwrap();
        assert!(
            Instant::now() < until,
            "the stuck reader was not reported: {:?}, wal {} bytes, {} pushed",
            pipeline.stats(),
            std::fs::metadata(dirs.db().with_extension("db-wal")).map_or(0, |m| m.len()),
            next
        );
    }
    // Ingest went on: more rows are committed than the reader sees.
    pipeline.flush(Duration::from_secs(60)).unwrap();
    assert!(pipeline.stats().rows > 50);
    assert_eq!(pipeline.stats().lost_batches, 0);

    // The reader lets go: the next checkpoints reset the log and clear it.
    reader.execute_batch("COMMIT").unwrap();
    wait_for("the report to clear", || {
        push(&producer, next, 20);
        next += 20;
        pipeline.flush(Duration::from_secs(30)).unwrap();
        !pipeline.stats().wal_blocked
    });
    pipeline.flush(Duration::from_secs(60)).unwrap();
    drop(pipeline.close());
    assert!(integrity_ok(&dirs.db()));
    // Told once when it started and once when it ended; ingest never stopped.
    assert_eq!(
        *health.lock().unwrap(),
        [Health::WalBlocked, Health::WalReleased]
    );
}

/// The file keeps its size after a checkpoint (`journal_size_limit`), so a
/// writer that compared the file with the threshold would checkpoint after
/// every commit once the file had grown that far, and stall for each: it is
/// the live log that counts.
#[test]
fn a_checkpoint_follows_the_size_of_the_log_not_of_the_file() {
    let dirs = Dirs::new("log-size");
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 8;
    config.wal_checkpoint_bytes = 2 * 1024 * 1024;
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    let mut next = 1;
    for _ in 0..400 {
        push(&producer, next, 20);
        next += 20;
        pipeline.flush(Duration::from_secs(30)).unwrap();
    }
    let stats = pipeline.stats();
    assert!(stats.checkpoints > 0, "the log never reached the threshold");
    assert!(
        stats.checkpoints * 4 < stats.commits,
        "{} checkpoints for {} commits",
        stats.checkpoints,
        stats.commits
    );
    drop(pipeline.close());
}

#[test]
fn a_reader_that_holds_the_log_only_shows_once_the_file_is_far_past_the_threshold() {
    let dirs = Dirs::new("not-yet");
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 8;
    config.wal_checkpoint_bytes = 256 * 1024;
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    push(&producer, 1, 50);
    pipeline.flush(Duration::from_secs(30)).unwrap();
    let reader = Connection::open(dirs.db()).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let _: i64 = reader
        .query_row("SELECT count(*) FROM event", [], |row| row.get(0))
        .unwrap();

    // Grow the log just past the checkpoint size: the checkpoint cannot catch
    // up because the reader holds it, but the file is not twice the size yet.
    let wal = dirs.db().with_extension("db-wal");
    let size = || std::fs::metadata(&wal).map_or(0, |m| m.len());
    let mut next = 51;
    while size() < 256 * 1024 {
        push(&producer, next, 20);
        next += 20;
        pipeline.flush(Duration::from_secs(30)).unwrap();
    }
    assert!(size() < 512 * 1024, "the log grew past twice the size");
    assert!(!pipeline.stats().wal_blocked, "reported too early");
    reader.execute_batch("COMMIT").unwrap();
    drop(pipeline.close());
}

/// The first spill file.
fn spill_bin(dirs: &Dirs) -> PathBuf {
    dirs.spill().join("spill-0000000001.bin")
}

/// A batch of `count` events with long names, so a few of them fill a record.
fn sbatch(first: u64, count: u64) -> Batch {
    let mut b = Batch::standard();
    for ts in first..first + count {
        b.push(
            event(ts),
            &units(&format!("d\\f{ts}-{}.txt", "x".repeat(40))),
        )
        .unwrap();
    }
    b
}

/// A leftover spill file, as a previous run left it.
fn leftover(dirs: &Dirs, records: u64) {
    let mut spill = Spill::open(&dirs.spill(), 0, 0).unwrap();
    for i in 0..records {
        spill.append(&sbatch(i * 10 + 1, 10)).unwrap();
    }
}

/// A pipeline with a small ring whose commits wait while the first flag is
/// set; the second says that one does.
fn gated(dirs: &Dirs) -> (Pipeline, Arc<AtomicBool>, Arc<AtomicBool>) {
    let (blocked, entered) = (
        Arc::new(AtomicBool::new(true)),
        Arc::new(AtomicBool::new(false)),
    );
    let (b, e) = (Arc::clone(&blocked), Arc::clone(&entered));
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 4;
    config.hooks.before_commit = Some(Arc::new(move || {
        e.store(true, Ordering::Release);
        while b.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }));
    (
        Pipeline::start(open_writer(&dirs.db()), config).unwrap(),
        blocked,
        entered,
    )
}

/// The engine starts, the loss is counted so that it becomes a gap, and what
/// is pushed from then on is stored.
#[test]
fn a_leftover_that_stays_unreadable_is_a_loss_not_the_end_of_the_start() {
    let dirs = Dirs::new("leftover-unreadable");
    // A directory of that name cannot be read, removed or replaced.
    std::fs::create_dir_all(spill_bin(&dirs)).unwrap();
    let pipeline = Pipeline::start(open_writer(&dirs.db()), Config::new(dirs.spill())).unwrap();
    wait_for("the loss", || pipeline.stats().lost_batches == 1);
    pipeline.producer().push(sbatch(1, 10));
    let flushed = pipeline.flush(Duration::from_secs(10)).unwrap();
    assert_eq!((flushed.rows, flushed.lost_batches), (10, 1));
    drop(pipeline.close());
}

/// The group was read from the file, so nothing was left in it to replay, and
/// the file was removed as finished though no commit had worked.
#[test]
fn a_leftover_that_was_read_but_not_committed_survives_a_quit() {
    let dirs = Dirs::new("leftover-quit");
    leftover(&dirs, 5);
    let faulting = Arc::new(AtomicBool::new(true));
    let health = Arc::new(Mutex::new(Vec::new()));
    let pipeline = faulty_pipeline(&dirs, Fault::ReadOnly, &faulting, &health);
    wait_for("failing", || pipeline.stats().failing);
    let producer = pipeline.producer();
    drop(pipeline.close());
    let exists = spill_bin(&dirs).exists();
    let lost = producer.lost_batches();
    let again = Pipeline::start(open_writer(&dirs.db()), Config::new(dirs.spill())).unwrap();
    wait_for("the replay", || again.stats().rows >= 50);
    drop(again.close());
    assert_eq!((exists, lost, stored_ts(&dirs.db()).len()), (true, 0, 50));
}

/// A name that is too long for a standard batch travels in one of its own
/// (#622); the replay took its record for damage.
#[test]
fn a_very_long_name_in_the_spill_file_does_not_take_the_rest_with_it() {
    let dirs = Dirs::new("long-name");
    let mut spill = Spill::open(&dirs.spill(), 0, 0).unwrap();
    let mut own = Batch::with_capacity(1, 20_001);
    own.push(event(1), &vec![u16::from(b'a'); 20_000]).unwrap();
    spill.append(&own).unwrap();
    for i in 0..5 {
        spill.append(&sbatch(i * 10 + 2, 10)).unwrap();
    }
    drop(spill);
    let p = Pipeline::start(open_writer(&dirs.db()), Config::new(dirs.spill())).unwrap();
    wait_for("the replay", || p.stats().rows >= 51);
    let stats = p.stats();
    drop(p.close());
    assert_eq!(
        (stored_ts(&dirs.db()).len(), stats.torn_tail_bytes),
        (51, 0)
    );
}

/// The file could be neither read nor removed, and can be at the next start.
/// Its rows were counted lost and a reconcile stored what it found: they must
/// not follow the newer ones.
#[test]
fn rows_that_were_given_up_do_not_come_back_after_newer_ones() {
    let dirs = Dirs::new("given-up");
    let (pipeline, blocked, entered) = gated(&dirs);
    let producer = pipeline.producer();
    producer.push(sbatch(1, 250));
    wait_for("entered", || entered.load(Ordering::Acquire));
    let mut next = 251;
    while pipeline.stats().spilled_batches < 5 {
        producer.push(sbatch(next, 250));
        next += 250;
    }
    wait_for("spilled", || !producer.is_failing());
    std::thread::sleep(Duration::from_millis(200));
    std::fs::rename(spill_bin(&dirs), dirs.0.join("away")).unwrap();
    blocked.store(false, Ordering::Release);
    let f = pipeline.flush(Duration::from_secs(30)).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    producer.push(sbatch(next, 10));
    pipeline.flush(Duration::from_secs(30)).unwrap();
    drop(pipeline.close());
    std::fs::rename(dirs.0.join("away"), spill_bin(&dirs)).unwrap();
    let again = Pipeline::start(open_writer(&dirs.db()), Config::new(dirs.spill())).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    drop(again.close());
    let ts = stored_ts(&dirs.db());
    assert!(
        ts.is_sorted(),
        "lost {} but {} rows stored, out of order",
        f.lost_batches,
        ts.len()
    );
}

/// The producer keeps the spiller busy, so the file is never finished: what
/// comes after the loss has to go to a new one.
#[test]
fn ingest_goes_on_under_load_after_the_spill_file_was_unreadable() {
    let dirs = Dirs::new("under-load");
    let (pipeline, blocked, entered) = gated(&dirs);
    let producer = pipeline.producer();
    producer.push(sbatch(1, 250));
    wait_for("entered", || entered.load(Ordering::Acquire));
    let mut next = 251;
    while pipeline.stats().spilled_batches < 10 {
        producer.push(sbatch(next, 250));
        next += 250;
    }
    std::fs::rename(spill_bin(&dirs), dirs.0.join("away")).unwrap();
    blocked.store(false, Ordering::Release);
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(45) && pipeline.stats().rows < 5_000 {
        producer.push(sbatch(next, 250));
        next += 250;
    }
    let stats = pipeline.stats();
    assert!(
        stats.rows >= 5_000 && stats.lost_batches > 0,
        "ingest did not go on: {stats:?}"
    );
}

/// A flush counts batches: one that was lost must not stand for an older one
/// whose commit is still to come.
#[test]
fn a_flush_does_not_return_early_for_a_newer_batch_that_was_lost() {
    let dirs = Dirs::new("early-flush");
    let allowed = Arc::new(AtomicU32::new(0));
    let entered = Arc::new(AtomicU32::new(0));
    let (a, e) = (Arc::clone(&allowed), Arc::clone(&entered));
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 4;
    config.hooks.before_commit = Some(Arc::new(move || {
        let mine = e.fetch_add(1, Ordering::AcqRel) + 1;
        while a.load(Ordering::Acquire) < mine {
            std::thread::sleep(Duration::from_millis(2));
        }
    }));
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    producer.push(sbatch(1, 250));
    wait_for("entered", || entered.load(Ordering::Acquire) == 1);
    let mut next = 251;
    for spilled in 1..=6 {
        while pipeline.stats().spilled_batches < spilled {
            producer.push(sbatch(next, 250));
            next += 250;
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    // Damage the second record.
    let mut bytes = std::fs::read(spill_bin(&dirs)).unwrap();
    let first = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    bytes[8 + 8 + first + 30] ^= 0xFF;
    std::fs::write(spill_bin(&dirs), &bytes).unwrap();
    let target_rows = next - 1;
    let flusher = {
        let producer = producer.clone();
        std::thread::spawn(move || producer.flush(Duration::from_secs(3)))
    };
    std::thread::sleep(Duration::from_millis(100));
    let before = pipeline.stats().spilled_batches;
    while pipeline.stats().spilled_batches < before + 3 {
        producer.push(sbatch(next, 250));
        next += 250;
        std::thread::sleep(Duration::from_millis(20));
    }
    // The first group and the ring are committed; the first record is not.
    allowed.store(2, Ordering::Release);
    let outcome = flusher.join().unwrap();
    let rows = pipeline.stats().rows;
    allowed.store(u32::MAX, Ordering::Release);
    drop(pipeline.close());
    assert!(
        outcome.is_err(),
        "flushed {outcome:?}, {rows} rows of {target_rows} while a whole record waits for its commit"
    );
}

/// A disk that is slow but gets on is waited for, however long it takes.
#[test]
fn a_flush_goes_on_while_the_writer_does_and_ends_when_it_stalls_or_is_told_to() {
    let dirs = Dirs::new("moving-flush");
    let (slow, stuck) = (
        Arc::new(AtomicBool::new(true)),
        Arc::new(AtomicBool::new(false)),
    );
    let mut config = Config::new(dirs.spill());
    let (s, k) = (Arc::clone(&slow), Arc::clone(&stuck));
    config.hooks.before_commit = Some(Arc::new(move || {
        if s.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(150));
        }
        while k.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }));
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // A commit takes 1,000 events, so this is ten commits or more.
    for batch in 0..40 {
        producer.push(sbatch(batch * 250 + 1, 250));
    }
    let stalled = Duration::from_millis(600);
    let never = AtomicBool::new(false);
    let began = Instant::now();
    let flushed = producer.flush_while_moving(stalled, &never).unwrap();
    assert_eq!((flushed.rows, flushed.lost_batches), (10_000, 0));
    assert!(
        began.elapsed() > stalled,
        "the test has to outlast the limit"
    );

    slow.store(false, Ordering::Release);
    stuck.store(true, Ordering::Release);
    producer.push(sbatch(10_001, 1));
    assert!(producer.flush_while_moving(stalled, &never).is_err());
    let began = Instant::now();
    let long = Duration::from_secs(60);
    assert!(
        producer
            .flush_while_moving(long, &AtomicBool::new(true))
            .is_err()
    );
    assert!(began.elapsed() < Duration::from_secs(5));
    stuck.store(false, Ordering::Release);
    assert_eq!(
        producer.flush_while_moving(long, &never).unwrap().rows,
        10_001
    );
}

/// A watch that is added while the disk is full: its root was unknown to the
/// writer for ever, and every row of it was lost.
#[test]
fn a_root_that_could_not_be_registered_is_tried_again() {
    let dirs = Dirs::new("register-again");
    let writer = open_writer(&dirs.db());
    writer.set_query_only(true).unwrap();
    let mut config = Config::new(dirs.spill());
    // The disk has room again by the next commit.
    config.hooks.before_attempt = Some(Arc::new(|writer: &Writer| {
        writer.set_query_only(false).unwrap();
    }));
    let pipeline = Pipeline::start(writer, config).unwrap();
    let producer = pipeline.producer();
    producer.register_root(RootInfo {
        idx: RootIdx(7),
        vol: VolInfo {
            guid: String::from("vol-7"),
            serial: 7,
            letter: None,
            journal_id: None,
        },
        path: units(r"\\?\C:\late"),
        recursive: true,
    });
    producer.push(sbatch(1, 1));
    pipeline.flush(Duration::from_secs(10)).unwrap();
    let mut batch = Batch::standard();
    let mut late = event(2);
    late.root = RootIdx(7);
    batch.push(late, &units("late.txt")).unwrap();
    producer.push(batch);
    let flushed = pipeline.flush(Duration::from_secs(10)).unwrap();
    assert_eq!((flushed.rows, flushed.lost_batches), (2, 0));
}
