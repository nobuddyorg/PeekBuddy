//! A batch that was spilled is stored, or counted lost: through damaged and
//! unreadable files, failing commits, quits and kills. A kill is the state of
//! the disk while a commit waits.
#![expect(clippy::unwrap_used, reason = "tests unwrap")]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::pipeline::{Config, Pipeline, Push};
use peekbuddy_store::spill::Spill;
use peekbuddy_store::writer::{RootInfo, VolInfo, Writer};
use rusqlite::Connection;

/// Events per batch: too many for two batches to be folded into one.
const EVENTS: u64 = 250;
const WAIT: Duration = Duration::from_secs(30);

/// Batch number `index`.
fn batch(index: u64) -> Batch {
    let mut batch = Batch::standard();
    for ts in index * EVENTS + 1..=(index + 1) * EVENTS {
        let event = Event {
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
        };
        let name: Vec<u16> = format!("d\\f{ts}.txt").encode_utf16().collect();
        batch.push(event, &name).unwrap();
    }
    batch
}

fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + WAIT;
    while !done() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

struct Dirs(PathBuf);

impl Dirs {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("pb-spill-loss-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("spill")).unwrap();
        Self(root)
    }

    fn db(&self) -> PathBuf {
        self.0.join("segment.db")
    }

    fn spill(&self) -> PathBuf {
        self.0.join("spill")
    }

    /// The spill files, oldest first.
    fn files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.spill())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        files
    }

    fn first_file(&self) -> PathBuf {
        self.files().into_iter().next().unwrap()
    }

    /// What a kill at this instant leaves on the disk. A commit has to wait.
    fn killed(&self, name: &str) -> Self {
        let copy = Self::new(name);
        for file in ["segment.db", "segment.db-wal"] {
            std::fs::copy(self.0.join(file), copy.0.join(file)).unwrap();
        }
        for file in self.files() {
            std::fs::copy(&file, copy.spill().join(file.file_name().unwrap())).unwrap();
        }
        copy
    }

    /// A file of `records` batches, as an earlier run left it; returns where
    /// each record ends.
    fn leftover(&self, records: u64) -> Vec<u64> {
        let mut spill = Spill::open(&self.spill(), 0, 0).unwrap();
        (0..records)
            .map(|index| {
                spill.append(&batch(index)).unwrap();
                std::fs::metadata(self.first_file()).unwrap().len()
            })
            .collect()
    }

    /// The batches in the log, in order; each has to be whole.
    fn stored(&self) -> Vec<u64> {
        let conn = Connection::open(self.db()).unwrap();
        let mut statement = conn.prepare("SELECT ts FROM event ORDER BY id").unwrap();
        let ts: Vec<u64> = statement
            .query_map([], |row| row.get::<_, i64>(0))
            .unwrap()
            .map(|ts| ts.unwrap().cast_unsigned())
            .collect();
        ts.chunks(usize::try_from(EVENTS).unwrap())
            .map(|rows| {
                let first = *rows.first().unwrap();
                assert!(rows.iter().copied().eq(first..first + EVENTS), "{rows:?}");
                (first - 1) / EVENTS
            })
            .collect()
    }

    /// Runs until everything spilled is replayed; returns what is stored and
    /// how much this run counted lost.
    fn next_run(&self) -> (Vec<u64>, u64) {
        let pipeline = Pipeline::start(writer(&self.db()), Config::new(self.spill())).unwrap();
        wait_for("the replay", || self.files().is_empty());
        let producer = pipeline.producer();
        drop(pipeline.close());
        (self.stored(), producer.lost_batches())
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn writer(db: &Path) -> Writer {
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
            path: r"\\?\C:\watched".encode_utf16().collect(),
            recursive: true,
        })
        .unwrap();
    writer
}

/// Lets a number of commit attempts through, and makes them fail.
#[derive(Clone, Default)]
struct Gate {
    allowed: Arc<AtomicU32>,
    entered: Arc<AtomicU32>,
    failing: Arc<AtomicBool>,
}

impl Gate {
    /// A pipeline with a small ring whose commits wait at this gate.
    fn start(&self, dirs: &Dirs) -> Pipeline {
        let gate = self.clone();
        let mut config = Config::new(dirs.spill());
        config.ring_batches = 4;
        config.hooks.before_attempt = Some(Arc::new(move |writer| {
            let mine = gate.entered.fetch_add(1, Ordering::AcqRel) + 1;
            while gate.allowed.load(Ordering::Acquire) < mine {
                std::thread::sleep(Duration::from_millis(1));
            }
            writer
                .set_query_only(gate.failing.load(Ordering::Acquire))
                .unwrap();
        }));
        Pipeline::start(writer(&dirs.db()), config).unwrap()
    }

    fn allow(&self, attempts: u32) {
        self.allowed.store(attempts, Ordering::Release);
    }

    fn open(&self) {
        self.allow(u32::MAX);
    }

    fn entered(&self) -> u32 {
        self.entered.load(Ordering::Acquire)
    }

    fn wait_at(&self, attempt: u32) {
        wait_for("the writer at the gate", || self.entered() >= attempt);
    }
}

/// Pushes batches from `next` on until `count` more are in a spill file;
/// returns the number of the next one.
fn spill(pipeline: &Pipeline, mut next: u64, count: u64) -> u64 {
    let producer = pipeline.producer();
    let before = pipeline.stats().spilled_batches;
    let mut spilled = 0;
    while spilled < count {
        spilled += u64::from(matches!(producer.push(batch(next)), Push::Overflow(_)));
        next += 1;
    }
    wait_for("the spill file", || {
        pipeline.stats().spilled_batches >= before + count
    });
    next
}

fn flip(path: &Path, at: u64) {
    let mut bytes = std::fs::read(path).unwrap();
    *bytes.get_mut(usize::try_from(at).unwrap()).unwrap() ^= 0xFF;
    std::fs::write(path, bytes).unwrap();
}

/// The file could be neither read nor removed. The next run appended to it,
/// behind a position that said "everything in it is done".
#[test]
fn a_file_that_was_given_up_takes_no_new_records() {
    let dirs = Dirs::new("given-up");
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    pipeline.producer().push(batch(0));
    gate.wait_at(1);
    let next = spill(&pipeline, 1, 5);
    let (home, away) = (dirs.first_file(), dirs.0.join("away"));
    std::fs::rename(&home, &away).unwrap();
    gate.open();
    let flushed = pipeline.flush(WAIT).unwrap();
    assert!(flushed.lost_batches > 0, "{flushed:?}");
    drop(pipeline.close());
    let had = dirs.stored();
    std::fs::rename(&away, &home).unwrap();

    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    pipeline.producer().push(batch(next));
    gate.wait_at(1);
    let end = spill(&pipeline, next + 1, 6);
    let closer = {
        let gate = gate.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            gate.open();
        })
    };
    drop(pipeline.close());
    closer.join().unwrap();
    let expected: Vec<u64> = had.into_iter().chain(next..end).collect();
    assert_eq!(dirs.next_run(), (expected, 0));
}

/// Records 4 to 6 were read in one group with the damage behind them, and the
/// file was removed before any of it was committed.
#[test]
fn a_kill_after_damage_keeps_the_records_before_it_and_the_loss() {
    let dirs = Dirs::new("damage-kill");
    let ends = dirs.leftover(10);
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    gate.wait_at(1);
    flip(&dirs.first_file(), *ends.get(6).unwrap() + 40);
    gate.allow(1);
    gate.wait_at(2);
    let killed = dirs.killed("damage-killed");
    // The records are committed now, the loss is not.
    gate.allow(2);
    gate.wait_at(3);
    let killed_later = dirs.killed("damage-killed-later");
    gate.open();
    drop(pipeline.close());
    for dirs in [killed, killed_later] {
        assert_eq!(dirs.next_run(), ((0..7).collect(), 1));
        // Once: the next run knows about it.
        assert_eq!(dirs.next_run(), ((0..7).collect(), 0));
    }
}

/// A scanner held the file for longer than the writer waits, and let it go
/// before the loss was committed.
#[test]
fn a_file_that_can_be_read_again_after_a_kill_loses_nothing() {
    let dirs = Dirs::new("readable-again");
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    pipeline.producer().push(batch(0));
    gate.wait_at(1);
    let next = spill(&pipeline, 1, 5);
    let (home, away) = (dirs.first_file(), dirs.0.join("away"));
    std::fs::rename(&home, &away).unwrap();
    // The groups of the ring, then the loss.
    let mut attempt = 1;
    while dirs.stored().len() < 5 {
        gate.allow(attempt);
        attempt += 1;
        gate.wait_at(attempt);
    }
    pipeline.producer().push(batch(next));
    wait_for("the spill file", || pipeline.stats().spilled_batches == 6);
    std::fs::rename(&away, &home).unwrap();
    let killed = dirs.killed("readable-again-killed");
    gate.open();
    drop(pipeline.close());
    assert_eq!(killed.next_run(), ((0..=next).collect(), 0));
}

/// Generations go by without a commit, when appends fail: the position of a
/// file that is given up has to be that of the file.
#[test]
fn a_file_that_was_counted_lost_does_not_come_back_behind_newer_rows() {
    let dirs = Dirs::new("comes-back");
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    pipeline.producer().push(batch(0));
    gate.wait_at(1);
    let mut next = spill(&pipeline, 1, 2);
    // The file is written to its end and a new one is begun.
    gate.open();
    pipeline.flush(WAIT).unwrap();
    let at = gate.entered();
    gate.allow(at);
    pipeline.producer().push(batch(next));
    gate.wait_at(at + 1);
    next = spill(&pipeline, next + 1, 5);
    let killed = dirs.killed("comes-back-killed");
    gate.open();
    drop(pipeline.close());

    // At the next start it cannot be read, at the one after it can.
    let (home, away) = (killed.first_file(), killed.0.join("away"));
    std::fs::rename(&home, &away).unwrap();
    std::fs::create_dir(&home).unwrap();
    let pipeline = Pipeline::start(writer(&killed.db()), Config::new(killed.spill())).unwrap();
    wait_for("the loss", || pipeline.stats().lost_batches > 0);
    for index in next..next + 3 {
        pipeline.producer().push(batch(index));
    }
    pipeline.flush(WAIT).unwrap();
    drop(pipeline.close());
    let had = killed.stored();
    std::fs::remove_dir(&home).unwrap();
    std::fs::rename(&away, &home).unwrap();
    assert_eq!(killed.next_run(), (had, 0));
}

#[test]
fn damage_that_only_the_next_start_finds_is_counted() {
    for (name, at) in [("middle", 60), ("header", 1)] {
        let dirs = Dirs::new(&format!("at-start-{name}"));
        dirs.leftover(10);
        flip(&dirs.first_file(), at);
        assert_eq!(dirs.next_run(), (Vec::new(), 1), "{name}");
    }
}

/// A flush counts batches: the lost ones stood for older ones whose commit
/// was still to come.
#[test]
fn a_flush_waits_for_older_batches_when_newer_ones_cannot_be_spilled() {
    let dirs = Dirs::new("early-flush");
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    std::fs::remove_dir(dirs.spill()).unwrap();
    let producer = pipeline.producer();
    producer.push(batch(0));
    gate.wait_at(1);
    let waiting = {
        let producer = producer.clone();
        std::thread::spawn(move || producer.flush(Duration::from_secs(1)))
    };
    std::thread::sleep(Duration::from_millis(100));
    for index in 1..12 {
        producer.push(batch(index));
    }
    wait_for("the loss", || pipeline.stats().lost_batches > 0);
    assert!(waiting.join().unwrap().is_err(), "nothing is committed yet");
    gate.open();
    let flushed = pipeline.flush(WAIT).unwrap();
    assert_eq!(flushed.rows / EVENTS + flushed.lost_batches, 12);
    drop(pipeline.close());
}

/// The group before the damage went behind the newer records.
#[test]
fn the_order_holds_after_damage_and_a_quit_while_commits_fail() {
    let dirs = Dirs::new("failing-quit");
    let ends = dirs.leftover(10);
    let gate = Gate::default();
    let pipeline = gate.start(&dirs);
    gate.wait_at(1);
    flip(&dirs.first_file(), *ends.get(6).unwrap() + 40);
    gate.allow(1);
    gate.wait_at(2);
    for index in 10..15 {
        pipeline.producer().push(batch(index));
    }
    wait_for("the spill file", || pipeline.stats().spilled_batches == 5);
    gate.failing.store(true, Ordering::Release);
    gate.open();
    drop(pipeline.close());
    assert_eq!(dirs.next_run(), ((0..7).chain(10..15).collect(), 1));
}

/// The loss was offered to the writer again and again, and the engine never
/// quit.
#[test]
fn a_quit_ends_while_the_commit_of_a_loss_fails() {
    let dirs = Dirs::new("loss-quit");
    dirs.leftover(3);
    flip(&dirs.first_file(), 60);
    let gate = Gate::default();
    gate.failing.store(true, Ordering::Release);
    gate.open();
    let pipeline = gate.start(&dirs);
    wait_for("the failing state", || pipeline.stats().failing);
    let (done, closed) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        drop(pipeline.close());
        let _ = done.send(());
    });
    assert!(closed.recv_timeout(WAIT).is_ok(), "the quit hangs");
    assert_eq!(dirs.next_run(), (Vec::new(), 1));
}

/// Rows of a root the store does not know can never be stored: they are
/// counted once, and not read again at every start.
#[test]
fn spilled_rows_of_an_unknown_root_are_counted_once() {
    let dirs = Dirs::new("unknown-root");
    let ends = dirs.leftover(3);
    let mut bytes = std::fs::read(dirs.first_file()).unwrap();
    bytes.truncate(usize::try_from(*ends.first().unwrap()).unwrap());
    std::fs::write(dirs.first_file(), bytes).unwrap();
    let kept = std::fs::read(dirs.first_file()).unwrap();
    let home = dirs.first_file();
    let unknown = Writer::open(&dirs.db()).unwrap();
    let pipeline = Pipeline::start(unknown, Config::new(dirs.spill())).unwrap();
    wait_for("the loss", || pipeline.stats().lost_batches == 1);
    wait_for("the end of the replay", || dirs.files().is_empty());
    drop(pipeline.close());
    // As if the file could not be removed.
    std::fs::write(home, kept).unwrap();
    assert_eq!(dirs.next_run(), (Vec::new(), 0));
}
