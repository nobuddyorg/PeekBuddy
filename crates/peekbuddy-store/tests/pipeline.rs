//! The writer pipeline against a real database file: ordering, stalls,
//! spill and replay, restarts, lost batches, flush and cursors (#52).
#![expect(clippy::unwrap_used, reason = "tests unwrap")]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::pipeline::{Config, Hooks, Pipeline, Push};
use peekbuddy_store::policy::Policy;
use peekbuddy_store::writer::{Cursor, RootInfo, VolInfo, Writer};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestRunner};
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

struct Dirs {
    root: PathBuf,
}

impl Dirs {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("pb-pipeline-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }
    fn db(&self) -> PathBuf {
        self.root.join("segment.db")
    }
    fn spill(&self) -> PathBuf {
        self.root.join("spill")
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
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

/// Fills one batch with consecutive `ts` values.
fn fill(batch: &mut Batch, first: u64, count: u64) {
    for ts in first..first + count {
        batch
            .push(event(ts), &units(&format!("d\\f{ts}.txt")))
            .unwrap();
    }
}

fn push_events(producer: &peekbuddy_store::pipeline::Producer, first: u64, count: u64) -> bool {
    let mut batch = producer.new_batch();
    fill(&mut batch, first, count);
    matches!(producer.push(batch), Push::Overflow(_))
}

/// Pushes one batch filled to its capacity, which the batch before it cannot
/// absorb. Returns whether it overflowed and how many events it held.
fn push_full(producer: &peekbuddy_store::pipeline::Producer, first: u64) -> (bool, u64) {
    let mut batch = producer.new_batch();
    let mut ts = first;
    while batch
        .push(event(ts), &units(&format!("d\\f{ts}.txt")))
        .is_ok()
    {
        ts += 1;
    }
    (
        matches!(producer.push(batch), Push::Overflow(_)),
        ts - first,
    )
}

/// The `ts` of every stored event, in id order.
fn stored_ts(db: &Path) -> Vec<u64> {
    let conn = Connection::open(db).unwrap();
    let mut statement = conn.prepare("SELECT ts FROM event ORDER BY id").unwrap();
    statement
        .query_map([], |row| row.get::<_, i64>(0))
        .unwrap()
        .map(|ts| u64::try_from(ts.unwrap()).unwrap())
        .collect()
}

fn ids_are_contiguous(db: &Path) -> bool {
    let conn = Connection::open(db).unwrap();
    let (count, min, max): (i64, i64, i64) = conn
        .query_row(
            "SELECT count(*), coalesce(min(id), 0), coalesce(max(id), 0) FROM event",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    count == 0 || (min == 1 && max == count)
}

fn config(dirs: &Dirs) -> Config {
    let mut config = Config::new(dirs.spill());
    config.ring_batches = 4;
    config
}

#[test]
fn rows_arrive_in_exactly_the_pushed_order() {
    let dirs = Dirs::new("order");
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    let producer = pipeline.producer();
    for first in (1..=2_000).step_by(50) {
        push_events(&producer, first, 50);
    }
    let flushed = pipeline.flush(Duration::from_secs(20)).unwrap();
    assert_eq!(flushed.rows, 2_000);
    assert_eq!(flushed.lost_batches, 0);
    let _writer = pipeline.close().unwrap();
    assert_eq!(stored_ts(&dirs.db()), (1..=2_000).collect::<Vec<_>>());
    assert!(ids_are_contiguous(&dirs.db()));
}

#[test]
fn a_stalled_writer_spills_and_the_replay_keeps_the_order() {
    let dirs = Dirs::new("stall");
    let gate = Arc::new(Mutex::new(()));
    let blocked = Arc::new(AtomicBool::new(true));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let (gate, blocked) = (Arc::clone(&gate), Arc::clone(&blocked));
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    drop(gate.lock().unwrap());
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // The first batch is taken by the stalled writer; the ring holds 4; the
    // rest overflows to the spill file.
    // Batches of 250 events: four of them reach the 1000-event cap, so the
    // stalled writer holds a full group and cannot absorb the rest.
    let mut spilled = false;
    for index in 0..30u64 {
        spilled |= push_events(&producer, index * 250 + 1, 250);
    }
    assert!(
        spilled,
        "nothing overflowed although the writer was stalled"
    );
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(30)).unwrap();
    assert_eq!(flushed.rows, 7_500);
    let stats = pipeline.stats();
    assert!(stats.spilled_batches > 0, "{stats:?}");
    assert_eq!(stats.lost_batches, 0);
    let _writer = pipeline.close().unwrap();
    assert_eq!(stored_ts(&dirs.db()), (1..=7_500).collect::<Vec<_>>());
    assert!(ids_are_contiguous(&dirs.db()));
    assert!(
        !spill_file(&dirs).exists(),
        "the spill file was not removed"
    );
}

/// A watch armed while the engine runs (#553): its root is registered with
/// the running writer, and batches pushed afterwards are written, the ones
/// that went through the spill file of a stalled writer too.
#[test]
fn a_root_registered_while_running_takes_rows_from_the_ring_and_the_spill() {
    let dirs = Dirs::new("live-root");
    let blocked = Arc::new(AtomicBool::new(true));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // The writer holds a group of root 0 and stalls.
    push_events(&producer, 1, 250);
    producer.register_root(RootInfo {
        idx: RootIdx(1),
        vol: VolInfo {
            guid: String::from("vol-1"),
            serial: 1,
            letter: Some(String::from("C:")),
            journal_id: None,
        },
        path: units(r"\\?\C:\added"),
        recursive: true,
    });
    // Batches that mix both roots, more than the ring holds.
    let mut spilled = false;
    for index in 1..20u64 {
        let mut batch = producer.new_batch();
        for ts in index * 250 + 1..=index * 250 + 250 {
            let mut row = event(ts);
            row.root = RootIdx(u16::from(ts % 2 == 0));
            batch.push(row, &units(&format!("f{ts}.txt"))).unwrap();
        }
        spilled |= matches!(producer.push(batch), Push::Overflow(_));
    }
    assert!(
        spilled,
        "nothing overflowed although the writer was stalled"
    );
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(30)).unwrap();
    assert_eq!(flushed.lost_batches, 0);
    assert_eq!(flushed.rows, 5_000);
    let _writer = pipeline.close().unwrap();
    assert_eq!(stored_ts(&dirs.db()), (1..=5_000).collect::<Vec<_>>());
    let conn = Connection::open(dirs.db()).unwrap();
    let roots: i64 = conn
        .query_row("SELECT count(*) FROM root", [], |row| row.get(0))
        .unwrap();
    assert_eq!(roots, 2);
}

/// An idle writer registers a root at once, before any row of it arrives.
#[test]
fn an_idle_writer_registers_a_root_without_a_row() {
    let dirs = Dirs::new("idle-root");
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    pipeline.producer().register_root(RootInfo {
        idx: RootIdx(3),
        vol: VolInfo {
            guid: String::from("vol-2"),
            serial: 2,
            letter: None,
            journal_id: None,
        },
        path: units(r"\\?\D:\later"),
        recursive: false,
    });
    let conn = Connection::open(dirs.db()).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let roots: i64 = conn
            .query_row("SELECT count(*) FROM root", [], |row| row.get(0))
            .unwrap();
        if roots == 2 {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "not registered");
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(conn);
    let _writer = pipeline.close().unwrap();
}

#[test]
fn a_spill_left_by_a_previous_run_is_replayed_first() {
    let dirs = Dirs::new("restart");
    // Run 1: stall, overflow, then close without letting the writer replay.
    let blocked = Arc::new(AtomicBool::new(true));
    let mut config1 = config(&dirs);
    config1.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config1).unwrap();
    let producer = pipeline.producer();
    for index in 0..20u64 {
        push_events(&producer, index * 250 + 1, 250);
    }
    // Release the stall only after close() has been asked for.
    let release = Arc::clone(&blocked);
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        release.store(false, Ordering::Release);
    });
    drop(pipeline.close());
    closer.join().unwrap();
    let committed_before = stored_ts(&dirs.db()).len();
    assert!(
        committed_before < 5_000,
        "everything was committed before the restart"
    );
    assert!(spill_file(&dirs).exists());

    // Run 2: the old spill is replayed before new events, ids continue.
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    let producer = pipeline.producer();
    push_events(&producer, 100_000, 10);
    pipeline.flush(Duration::from_secs(30)).unwrap();
    let _writer = pipeline.close().unwrap();
    // Queued batches were committed on close and spilled ones replayed on
    // the next start: nothing is missing and the order is the pushed order.
    let mut expected: Vec<u64> = (1..=5_000).collect();
    expected.extend(100_000..100_010);
    assert_eq!(stored_ts(&dirs.db()), expected);
    assert!(ids_are_contiguous(&dirs.db()));
}

/// The spill file, or where the first one will be.
fn spill_file(dirs: &Dirs) -> PathBuf {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dirs.spill())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
        .into_iter()
        .next()
        .unwrap_or_else(|| dirs.spill().join("spill-0000000001.bin"))
}

/// Pushes batches of 250 events until `count` of them went to the spill file,
/// while the writer is blocked. Returns the last `ts` pushed.
fn spill_batches(pipeline: &Pipeline, first: u64, count: u64) -> u64 {
    let producer = pipeline.producer();
    let before = pipeline.stats().spilled_batches;
    let mut next = first;
    let mut overflowed = 0;
    while overflowed < count {
        overflowed += u64::from(push_events(&producer, next, 250));
        next += 250;
    }
    wait_until("the batches to be in the spill file", || {
        pipeline.stats().spilled_batches >= before + count
    });
    next - 1
}

#[test]
fn a_spill_file_that_cannot_be_read_for_a_moment_loses_nothing() {
    let dirs = Dirs::new("read-error");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    push_events(&pipeline.producer(), 1, 250);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    let last = spill_batches(&pipeline, 251, 10);
    // The file is out of reach when the replay opens it, and back later.
    let (file, away) = (spill_file(&dirs), dirs.root.join("away.bin"));
    std::fs::rename(&file, &away).unwrap();
    blocked.store(false, Ordering::Release);
    std::thread::sleep(Duration::from_millis(500));
    std::fs::rename(&away, &file).unwrap();
    let flushed = pipeline.flush(Duration::from_secs(20)).unwrap();
    assert_eq!(flushed.lost_batches, 0);
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..=last).collect::<Vec<_>>());
    assert!(!file.exists(), "the spill file was not removed");
}

#[test]
fn a_spill_file_that_stays_unreadable_is_counted_lost_and_ingest_goes_on() {
    let dirs = Dirs::new("read-error-for-good");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    push_events(&pipeline.producer(), 1, 250);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    let last = spill_batches(&pipeline, 251, 10);
    let away = dirs.root.join("away.bin");
    std::fs::rename(spill_file(&dirs), &away).unwrap();
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(30)).unwrap();
    assert!(flushed.lost_batches > 0, "a loss went unnoticed");
    assert_eq!(flushed.rows + flushed.lost_batches * 250, last);
    push_events(&pipeline.producer(), last + 1, 10);
    let after = pipeline.flush(Duration::from_secs(20)).unwrap();
    assert_eq!(after.rows, flushed.rows + 10);
    drop(pipeline.close());
}

#[test]
fn a_spill_record_damaged_while_running_is_counted_lost_not_silent() {
    let dirs = Dirs::new("damaged");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    push_events(&pipeline.producer(), 1, 250);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    let last = spill_batches(&pipeline, 251, 10);
    let file = spill_file(&dirs);
    let mut bytes = std::fs::read(&file).unwrap();
    let middle = bytes.len() / 2;
    *bytes.get_mut(middle).unwrap() ^= 0xFF;
    std::fs::write(&file, &bytes).unwrap();
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(20)).unwrap();
    assert!(flushed.lost_batches > 0, "a loss went unnoticed");
    assert_eq!(flushed.rows + flushed.lost_batches * 250, last);
    drop(pipeline.close());
}

#[test]
fn a_new_spill_after_the_one_of_a_previous_run_is_counted_when_flushed() {
    let dirs = Dirs::new("second-spill");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    push_events(&pipeline.producer(), 1, 250);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    let first = spill_batches(&pipeline, 251, 20);
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        blocked.store(false, Ordering::Release);
    });
    drop(pipeline.close());
    closer.join().unwrap();
    let file = spill_file(&dirs);
    assert!(file.exists());

    // Run 2 replays the old file, removes it, and spills into a new one.
    let stalled = Arc::new(AtomicBool::new(false));
    let pipeline = start_with_gate(&dirs, &stalled);
    wait_until("the old file to be replayed", || !file.exists());
    stalled.store(true, Ordering::Release);
    let last = spill_batches(&pipeline, first + 1, 3);
    stalled.store(false, Ordering::Release);
    pipeline.flush(Duration::from_secs(20)).unwrap();
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..=last).collect::<Vec<_>>());
}

#[test]
fn a_batch_that_cannot_be_spilled_is_counted_lost_not_silent() {
    let dirs = Dirs::new("lost");
    let blocked = Arc::new(AtomicBool::new(true));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    // The spill directory disappears: appending to it fails, like a full disk.
    std::fs::remove_dir_all(dirs.spill()).unwrap();
    let producer = pipeline.producer();
    for index in 0..20u64 {
        push_events(&producer, index * 250 + 1, 250);
    }
    std::thread::sleep(Duration::from_millis(200));
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(20)).unwrap();
    assert!(flushed.lost_batches > 0, "a loss went unnoticed");
    let stats = pipeline.stats();
    assert_eq!(stats.rows + stats.lost_batches * 250, 5_000, "{stats:?}");
    drop(pipeline.close());
}

#[test]
fn cursors_are_committed_with_the_rows_they_cover() {
    let dirs = Dirs::new("cursor");
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    let producer = pipeline.producer();
    push_events(&producer, 1, 10);
    producer.set_cursor(Cursor {
        root: RootIdx(0),
        usn: Some(777),
        journal_id: None,
    });
    pipeline.flush(Duration::from_secs(10)).unwrap();
    // A cursor alone (no rows) is written too, at the next opportunity.
    producer.set_cursor(Cursor {
        root: RootIdx(0),
        usn: Some(888),
        journal_id: None,
    });
    std::thread::sleep(Duration::from_millis(300));
    drop(pipeline.close());
    let conn = Connection::open(dirs.db()).unwrap();
    let (usn, last): (i64, i64) = conn
        .query_row("SELECT usn, last_event_id FROM cursor", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(usn, 888);
    assert_eq!(last, 10);
    let ahead: i64 = conn
        .query_row(
            "SELECT count(*) FROM cursor WHERE last_event_id > (SELECT max(id) FROM event)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(ahead, 0);
}

#[test]
fn the_commit_observer_sees_every_commit_and_the_group_commit_batches_them() {
    let dirs = Dirs::new("observer");
    let commits = Arc::new(AtomicU64::new(0));
    let rows = Arc::new(AtomicU64::new(0));
    let mut config = config(&dirs);
    config.policy = Policy {
        linger: Duration::from_millis(20),
        ..Policy::default()
    };
    config.hooks = Hooks {
        on_health: None,
        before_commit: None,
        on_commit: Some({
            let (commits, rows) = (Arc::clone(&commits), Arc::clone(&rows));
            Arc::new(move |info| {
                commits.fetch_add(1, Ordering::Relaxed);
                rows.fetch_add(info.commit.rows, Ordering::Relaxed);
            })
        }),
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // Many small batches within one linger become few commits.
    for index in 0..40u64 {
        push_events(&producer, index * 5 + 1, 5);
    }
    pipeline.flush(Duration::from_secs(10)).unwrap();
    assert_eq!(rows.load(Ordering::Relaxed), 200);
    assert!(commits.load(Ordering::Relaxed) < 40, "no batching happened");
    drop(pipeline.close());
}

/// Batches of one event that come while the writer waits for more are folded
/// into one (each has storage for 256), in order, and a flush counts them all.
#[test]
fn small_batches_that_come_one_by_one_are_folded_together() {
    let dirs = Dirs::new("folded");
    let (batches, rows) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let mut config = config(&dirs);
    config.policy = Policy {
        linger: Duration::from_millis(90),
        ..Policy::default()
    };
    config.hooks = Hooks {
        on_health: None,
        before_commit: None,
        on_commit: Some({
            let (batches, rows) = (Arc::clone(&batches), Arc::clone(&rows));
            Arc::new(move |info| {
                batches.fetch_add(info.batches as u64, Ordering::Relaxed);
                rows.fetch_add(info.commit.rows, Ordering::Relaxed);
            })
        }),
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    for index in 0..60u64 {
        push_events(&producer, index + 1, 1);
        // The writer takes each before the next: none is absorbed in the ring.
        std::thread::sleep(Duration::from_millis(3));
    }
    // One with more events than are copied keeps its own storage.
    push_events(&producer, 61, 17);
    pipeline.flush(Duration::from_secs(10)).unwrap();
    assert_eq!(rows.load(Ordering::Relaxed), 77);
    let batches = batches.load(Ordering::Relaxed);
    assert!(batches <= 12, "{batches} batches for 61 pushes");
    let writer = pipeline.close().unwrap();
    assert_eq!(writer.next_id(), 78);
    drop(writer);
    // In order, each row once.
    let conn = Connection::open(dirs.db()).unwrap();
    let times: Vec<i64> = conn
        .prepare("SELECT ts FROM event ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(times, (1..=77).collect::<Vec<i64>>());
}

#[test]
fn closing_refuses_new_batches_and_returns_the_writer() {
    let dirs = Dirs::new("close");
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    let producer = pipeline.producer();
    push_events(&producer, 1, 5);
    let writer = pipeline.close().unwrap();
    assert_eq!(writer.next_id(), 6);
    let mut batch = producer.new_batch();
    fill(&mut batch, 9, 1);
    assert!(matches!(producer.push(batch), Push::Closed(_)));
    writer.checkpoint_truncate().unwrap();
}

#[derive(Debug, Clone)]
enum Op {
    Push(u8),
    Stall,
    Resume,
    Flush,
    Restart,
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    proptest::collection::vec(
        prop_oneof![
            4 => (1u8..30).prop_map(Op::Push),
            1 => Just(Op::Stall),
            1 => Just(Op::Resume),
            1 => Just(Op::Flush),
            1 => Just(Op::Restart),
        ],
        1..24,
    )
}

fn start_with_gate(dirs: &Dirs, stalled: &Arc<AtomicBool>) -> Pipeline {
    let mut config = config(dirs);
    config.policy = Policy {
        linger: Duration::from_millis(2),
        ..Policy::default()
    };
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let stalled = Arc::clone(stalled);
            Arc::new(move || {
                while stalled.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    Pipeline::start(open_writer(&dirs.db()), config).unwrap()
}

/// A pipeline whose writer blocks inside the first commit until released.
fn blocked_pipeline(dirs: &Dirs, writer: Writer) -> (Pipeline, Arc<AtomicBool>, Arc<AtomicBool>) {
    let blocked = Arc::new(AtomicBool::new(true));
    let entered = Arc::new(AtomicBool::new(false));
    let mut config = config(dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let (blocked, entered) = (Arc::clone(&blocked), Arc::clone(&entered));
            Arc::new(move || {
                entered.store(true, Ordering::Release);
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    (Pipeline::start(writer, config).unwrap(), blocked, entered)
}

fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while !condition() {
        assert!(std::time::Instant::now() < until, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn the_ring_holds_exactly_its_capacity_and_the_next_batch_overflows() {
    let dirs = Dirs::new("capacity");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    let producer = pipeline.producer();
    // The writer takes the first batch and stops inside the commit.
    assert!(!push_events(&producer, 1, 5));
    wait_until("the writer to take a batch", || {
        entered.load(Ordering::Acquire)
    });
    // The ring has room for four more (`config` sets `ring_batches` to 4).
    // Full batches, so that none goes into the one before it.
    let mut next = 10;
    let overflowed: Vec<bool> = (0..5)
        .map(|_| {
            let (overflowed, count) = push_full(&producer, next);
            next += count;
            overflowed
        })
        .collect();
    assert_eq!(overflowed, [false, false, false, false, true]);
    blocked.store(false, Ordering::Release);
    pipeline.flush(Duration::from_secs(20)).unwrap();
    drop(pipeline.close());
}

#[test]
fn a_cursor_queued_for_one_root_does_not_replace_another_roots() {
    let dirs = Dirs::new("two-cursors");
    let mut writer = open_writer(&dirs.db());
    writer
        .register_root(&RootInfo {
            idx: RootIdx(1),
            vol: VolInfo {
                guid: String::from("vol-1"),
                serial: 1,
                letter: Some(String::from("C:")),
                journal_id: None,
            },
            path: units(r"\\?\C:\other"),
            recursive: true,
        })
        .unwrap();
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, writer);
    let producer = pipeline.producer();
    push_events(&producer, 1, 5);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    // Queued while the writer is stopped: the latest per root is kept.
    for (root, usn) in [(0, 10), (1, 20), (0, 30)] {
        producer.set_cursor(Cursor {
            root: RootIdx(root),
            usn: Some(usn),
            journal_id: None,
        });
    }
    // The position to resume from is the newest one, before it is written.
    let saved = |root| producer.saved_cursor(RootIdx(root)).and_then(|c| c.usn);
    assert_eq!((saved(0), saved(1), saved(2)), (Some(30), Some(20), None));
    push_events(&producer, 10, 5);
    blocked.store(false, Ordering::Release);
    pipeline.flush(Duration::from_secs(20)).unwrap();
    drop(pipeline.close());
    let conn = Connection::open(dirs.db()).unwrap();
    let mut statement = conn
        .prepare("SELECT usn FROM cursor ORDER BY root_id")
        .unwrap();
    let usns: Vec<i64> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(usns, [30, 20]);
}

#[test]
fn the_debug_output_names_the_types() {
    let dirs = Dirs::new("debug");
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config(&dirs)).unwrap();
    assert!(format!("{pipeline:?}").contains("Pipeline"));
    assert!(format!("{:?}", pipeline.producer()).contains("Producer"));
    assert!(format!("{:?}", Hooks::default()).contains("Hooks"));
    drop(pipeline.close());
}

#[test]
fn the_producer_reports_the_batches_that_were_lost() {
    let dirs = Dirs::new("producer-lost");
    let (pipeline, blocked, entered) = blocked_pipeline(&dirs, open_writer(&dirs.db()));
    // The spill directory disappears: appending to it fails, like a full disk.
    std::fs::remove_dir_all(dirs.spill()).unwrap();
    let producer = pipeline.producer();
    push_events(&producer, 1, 5);
    wait_until("the writer to stop", || entered.load(Ordering::Acquire));
    let mut next = 10;
    for _ in 0..12 {
        next += push_full(&producer, next).1;
    }
    wait_until("lost batches to be counted", || {
        producer.lost_batches() >= 2
    });
    assert_eq!(producer.lost_batches(), pipeline.stats().lost_batches);
    blocked.store(false, Ordering::Release);
    drop(pipeline.close());
}

/// Cases for the heavy property tests. `PROPTEST_CASES` (256 in CI) is far too
/// many for a test that writes database files, and the `proptest!` macro lets
/// it override any explicit count, so these tests run a `TestRunner` of their
/// own: four cases by default, `PEEKBUDDY_HEAVY_CASES` for the nightly job.
fn heavy_cases() -> u32 {
    std::env::var("PEEKBUDDY_HEAVY_CASES")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(4)
}

#[test]
fn any_interleaving_gives_every_pushed_row_exactly_once_in_order() {
    let mut runner = TestRunner::new(ProptestConfig {
        cases: heavy_cases(),
        ..ProptestConfig::default()
    });
    runner
        .run(&ops(), |ops| {
            let dirs = Dirs::new(&format!("prop{}", rand_tag()));
            let stalled = Arc::new(AtomicBool::new(false));
            let mut pipeline = start_with_gate(&dirs, &stalled);
            let mut next_ts = 1u64;
            let mut pushed: Vec<u64> = Vec::new();
            for op in ops {
                match op {
                    Op::Push(count) => {
                        let producer = pipeline.producer();
                        let count = u64::from(count);
                        push_events(&producer, next_ts, count);
                        pushed.extend(next_ts..next_ts + count);
                        next_ts += count;
                    }
                    Op::Stall => stalled.store(true, Ordering::Release),
                    Op::Resume => stalled.store(false, Ordering::Release),
                    Op::Flush => {
                        stalled.store(false, Ordering::Release);
                        pipeline.flush(Duration::from_secs(30)).unwrap();
                    }
                    Op::Restart => {
                        // A restart after a flush: nothing in flight is lost.
                        stalled.store(false, Ordering::Release);
                        pipeline.flush(Duration::from_secs(30)).unwrap();
                        drop(pipeline.close());
                        pipeline = start_with_gate(&dirs, &stalled);
                    }
                }
            }
            stalled.store(false, Ordering::Release);
            pipeline.flush(Duration::from_secs(30)).unwrap();
            drop(pipeline.close());
            prop_assert_eq!(stored_ts(&dirs.db()), pushed);
            prop_assert!(ids_are_contiguous(&dirs.db()));
            Ok(())
        })
        .unwrap();
}

fn rand_tag() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[test]
fn a_spill_of_small_records_is_replayed_in_a_few_commits() {
    let dirs = Dirs::new("replay-groups");
    let blocked = Arc::new(AtomicBool::new(true));
    let commits = Arc::new(AtomicU64::new(0));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        }),
        on_commit: Some({
            let commits = Arc::clone(&commits);
            Arc::new(move |_| {
                commits.fetch_add(1, Ordering::Relaxed);
            })
        }),
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // Full batches until one overflows: the held writer has a group, the
    // ring is full and pushes go to the spill file.
    let mut next = 1;
    loop {
        let (overflowed, count) = push_full(&producer, next);
        next += count;
        if overflowed {
            break;
        }
    }
    // Then a hundred records of five events, each spilled before the next
    // is pushed, so that none goes into the one before it.
    for _ in 0..100 {
        let before = pipeline.stats().spilled_batches;
        push_events(&producer, next, 5);
        next += 5;
        wait_until("the record to be spilled", || {
            pipeline.stats().spilled_batches > before
        });
    }
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(30)).unwrap();
    assert_eq!(flushed.rows, next - 1);
    // The spilled records (at least a hundred) are replayed 1000 events to a
    // commit, not one commit per record.
    let spilled = pipeline.stats().spilled_batches;
    let taken = commits.load(Ordering::Relaxed);
    assert!(taken < 30, "{taken} commits for {spilled} spilled records");
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..next).collect::<Vec<_>>());
}

#[test]
fn a_spill_is_replayed_while_the_burst_goes_on() {
    let dirs = Dirs::new("replay-during-burst");
    let blocked = Arc::new(AtomicBool::new(true));
    let commits = Arc::new(AtomicU64::new(0));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        }),
        on_commit: Some({
            let commits = Arc::clone(&commits);
            Arc::new(move |_| {
                commits.fetch_add(1, Ordering::Relaxed);
            })
        }),
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    let mut pushed = 0_u64;
    while pipeline.stats().spilled_batches < 100 {
        push_events(&producer, pushed * 5 + 1, 5);
        pushed += 1;
    }
    blocked.store(false, Ordering::Release);
    // The producer never pauses: the spiller always has something in flight.
    // The writer must commit the older records anyway.
    let started = std::time::Instant::now();
    while commits.load(Ordering::Relaxed) < 5 {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the writer waited for the burst to end"
        );
        push_events(&producer, pushed * 5 + 1, 5);
        pushed += 1;
    }
    let flushed = pipeline.flush(Duration::from_secs(60)).unwrap();
    assert_eq!(flushed.rows, pushed * 5);
    drop(pipeline.close());
    assert_eq!(stored_ts(&dirs.db()), (1..=pushed * 5).collect::<Vec<_>>());
}

/// Batches of a few events each (one per completion, #497) go into the last
/// batch not yet taken: a stalled writer's ring holds their events, not
/// empty storage, and the order is kept.
#[test]
fn small_batches_share_the_ring_instead_of_spilling() {
    let dirs = Dirs::new("small-batches");
    let blocked = Arc::new(AtomicBool::new(true));
    let mut config = config(&dirs);
    config.hooks = Hooks {
        on_health: None,
        before_commit: Some({
            let blocked = Arc::clone(&blocked);
            Arc::new(move || {
                while blocked.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        }),
        on_commit: None,
        before_attempt: None,
    };
    let pipeline = Pipeline::start(open_writer(&dirs.db()), config).unwrap();
    let producer = pipeline.producer();
    // 2,000 batches of one event: without sharing, all but the ring's four
    // would go through the spill file.
    for ts in 1..=2_000 {
        push_events(&producer, ts, 1);
    }
    blocked.store(false, Ordering::Release);
    let flushed = pipeline.flush(Duration::from_secs(30)).unwrap();
    assert_eq!(flushed.rows, 2_000);
    assert_eq!(flushed.lost_batches, 0);
    let stats = pipeline.stats();
    assert!(stats.spilled_batches <= 8, "{stats:?}");
    let _writer = pipeline.close().unwrap();
    assert_eq!(stored_ts(&dirs.db()), (1..=2_000).collect::<Vec<_>>());
    assert!(ids_are_contiguous(&dirs.db()));
}
