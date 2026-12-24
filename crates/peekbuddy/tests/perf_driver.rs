//! The scenarios of `cargo xtask perf` that need the engine's log and its
//! pipe: **ingest** (the real exe under a churn profile, #25), **handles**
//! (pause and resume cycles over the pipe, #27, #269), **endurance** (a
//! steady load for a long time: what grows), **many-dirs** (a start over a
//! large tree), **viewer-live** (the viewer on a log that grows) and
//! **high-rate** (as many changes as the budget names). `cargo xtask perf`
//! runs them in release mode with `PEEKBUDDY_PERF_EXE` (the exe to measure),
//! `PEEKBUDDY_PERF_OUT` (the JSON file to write) and `PEEKBUDDY_PERF_PROFILE`
//! (the churn profile); without these they are ignored tests that do nothing.
//!
//! The numbers come from outside the engine, with the clocks of the churn
//! generator: the ledger says when an operation ended, the log says what was
//! durable and when a poller first saw it.
#![cfg(windows)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] fns may unwrap"
)]

#[path = "support/engine.rs"]
mod engine;
#[path = "support/judge.rs"]
mod judge;
#[path = "support/spill_files.rs"]
mod spill_files;
#[expect(
    dead_code,
    reason = "the store fixture of the benches, of which only `build` is used here"
)]
#[path = "../../../benches/benches/support/store.rs"]
mod store;

use std::collections::HashMap;
use std::os::windows::io::AsHandle as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use peekbuddy_churn::exec::windows::{WinClock, WinTarget};
use peekbuddy_churn::exec::{Config, run};
use peekbuddy_churn::ops::RawKind;
use peekbuddy_churn::plan::Shape;
use peekbuddy_churn::profile::{Verdict, profile};
use peekbuddy_core::ipc::{Command as IpcCommand, Message, PROTOCOL_VERSION};
use peekbuddy_core::query::{CancelFlag, Direction, Filter, PageRequest};
use peekbuddy_store::read::Reader;
use peekbuddy_testkit::TestDir;
use peekbuddy_win::job::Job;
use peekbuddy_win::metrics;
use peekbuddy_win::pipe::PipeClient;
use peekbuddy_win::timer::HighResTimer;
use serde_json::json;

use engine::{Kill, quit, quit_within, wait_for_window, wait_until_settled};
use judge::{Run, judge, raw_kind, relative};

/// 100 ns ticks from 1601-01-01 to 1970-01-01.
const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;

fn now_ticks() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(0));
    UNIX_EPOCH_TICKS + nanos / 100
}

/// Where the JSON goes; `None` when the harness is not driving this run.
fn out() -> Option<PathBuf> {
    std::env::var_os("PEEKBUDDY_PERF_OUT").map(PathBuf::from)
}

/// The engine in a job object that dies with the test.
struct Engine {
    child: Kill,
    _job: Job,
}

fn start(data: &Path) -> Engine {
    let child = engine::spawn(data);
    let job = Job::new().unwrap();
    job.assign(child.0.as_handle()).unwrap();
    Engine { child, _job: job }
}

fn watched(dir: &TestDir) -> (PathBuf, PathBuf) {
    let data = dir.path().join("data");
    let root = dir.path().join("tree");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(&root).unwrap();
    let plain = root
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_owned();
    std::fs::write(
        data.join("settings.toml"),
        format!(
            "version = 1\n[general]\nfirst_run = false\n[[watch]]\nid = \"w0\"\npath = '{plain}'\n"
        ),
    )
    .unwrap();
    (data, root)
}

/// The `p`-th percentile (0 to 100) of `sorted`, in the unit of the values.
fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "an index into a slice, rounded from a fraction of its length"
    )]
    let at = (((sorted.len() - 1) as f64) * p / 100.0).round() as usize;
    sorted[at.min(sorted.len() - 1)]
}

/// The first time each `(path, kind)` row was seen in the log, in order.
/// `(tick of the first probe that saw it, tick the engine stamped it with)`.
type Sightings = HashMap<(String, RawKind), Vec<(u64, u64)>>;

/// When the newest row id of the log grew: `(tick, newest id)`.
type Probes = Vec<(u64, i64)>;

/// Asks the log for its newest row every few milliseconds and notes when the
/// id grows. Reading a page of rows costs hundreds of milliseconds under load
/// (a commit puts about 1,000 rows in it), and a poller that read pages would
/// date every row of a page with the end of that read: the probe reads one row
/// and says when the log had grown to an id, the rows are read afterwards.
fn probe_log(
    data: PathBuf,
    stop: Arc<AtomicBool>,
    enabled: bool,
) -> std::thread::JoinHandle<Probes> {
    std::thread::spawn(move || {
        if !enabled {
            return Probes::new();
        }
        let reader = Reader::new(&data.join("segments"));
        let cancel = CancelFlag::new();
        let mut probes = Probes::new();
        let mut newest = 0_i64;
        // A plain sleep of 2 ms lasts a timer tick (15.6 ms) on Windows.
        let timer = HighResTimer::new().ok();
        loop {
            let stopping = stop.load(Ordering::Acquire);
            if data.join("segments").join("catalog.db").exists()
                && let Ok(page) = reader.page(
                    &PageRequest {
                        generation: 0,
                        filter: Filter::default(),
                        cursor: None,
                        direction: Direction::Older,
                        limit: 1,
                    },
                    &cancel,
                )
                && let Some(id) = page.newest_id()
                && id > newest
            {
                newest = id;
                probes.push((now_ticks(), id));
            }
            if stopping {
                return probes;
            }
            match &timer {
                Some(timer) => {
                    let _ = timer.sleep(20_000);
                }
                None => std::thread::sleep(Duration::from_millis(2)),
            }
        }
    })
}

/// Reads the whole log and dates each row of the root with the first probe
/// that saw the log reach its id.
fn sightings_of(data: &Path, root: &[u16], probes: &Probes) -> Sightings {
    let reader = Reader::new(&data.join("segments"));
    let cancel = CancelFlag::new();
    let mut seen = Sightings::new();
    let mut cursor: Option<i64> = None;
    loop {
        let Ok(page) = reader.page(
            &PageRequest {
                generation: 0,
                filter: Filter::default(),
                cursor,
                direction: Direction::Newer,
                limit: 5_000,
            },
            &cancel,
        ) else {
            return seen;
        };
        for row in &page.rows {
            let at = probes.partition_point(|(_, id)| *id < row.id);
            if let (Some((tick, _)), Some(rel), Some(kind)) = (
                probes.get(at),
                relative(&row.path, root),
                raw_kind(row.raw_mask),
            ) {
                seen.entry((String::from_utf16_lossy(&rel).to_lowercase(), kind))
                    .or_default()
                    .push((*tick, row.ts));
            }
        }
        if let Some(newest) = page.newest_id() {
            cursor = Some(newest);
        }
        if !page.more {
            return seen;
        }
    }
}

/// The store's closing line (#497), `store: ring high water 12 batches, 0
/// spilled, interner 3 entries, 1 KiB of names`, as report fields.
fn store_fields(engine_log: &str) -> serde_json::Value {
    let numbers: Vec<u64> = engine_log
        .lines()
        .filter_map(|line| line.split("store: ring high water ").nth(1))
        .next_back()
        .unwrap_or_default()
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse().ok())
        .collect();
    json!({
        "ringHighWater": numbers.first(),
        "spilledBatches": numbers.get(1),
        "internerEntries": numbers.get(2),
        "internerNameKib": numbers.get(3),
    })
}

/// Peak private bytes of the process, sampled until `stop`.
fn sample_memory(
    pid: u32,
    stop: Arc<AtomicBool>,
    peak: Arc<AtomicU64>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let Ok(process) = metrics::open_process(pid) else {
            return;
        };
        while !stop.load(Ordering::Acquire) {
            if let Ok(memory) = metrics::memory(process.as_handle()) {
                peak.fetch_max(memory.private_bytes, Ordering::Relaxed);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    })
}

/// The latency of every operation whose row was seen, in milliseconds and
/// sorted: from the end of the operation to a probe that saw its row, and in
/// two stages: to the stamp the engine gave the row, and from that stamp to
/// the row being in the log.
struct Latencies {
    total: Vec<f64>,
    to_stamp: Vec<f64>,
    to_durable: Vec<f64>,
}

fn latencies_of(outcome: &peekbuddy_churn::exec::Outcome, sightings: &Sightings) -> Latencies {
    let mut latencies: Vec<f64> = Vec::new();
    // The same latency in two stages: the end of the operation to the stamp
    // the engine gave the row, and that stamp to the row being in the log.
    let mut to_stamp: Vec<f64> = Vec::new();
    let mut to_durable: Vec<f64> = Vec::new();
    for record in outcome.records.iter().filter(|record| record.result == 0) {
        for expected in record.expected_records().unwrap_or_default() {
            let key = (
                String::from_utf16_lossy(&expected.path).to_lowercase(),
                expected.kind,
            );
            // A burst of writes to one file is one `Modified` row for several
            // operations (the engine coalesces them): the row of the first
            // write says nothing about the others, so only the kinds that are
            // one row per operation are timed.
            if expected.kind == RawKind::Modified {
                continue;
            }
            if let Some(times) = sightings.get(&key)
                && let Some((at, stamp)) = times.iter().find(|(at, _)| *at >= record.t_start)
            {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a latency in ticks, far below 2^52"
                )]
                {
                    latencies.push(at.saturating_sub(record.t_end) as f64 / 10_000.0);
                    to_stamp.push(stamp.saturating_sub(record.t_end) as f64 / 10_000.0);
                    to_durable.push(at.saturating_sub(*stamp) as f64 / 10_000.0);
                }
            }
        }
    }
    to_stamp.sort_by(f64::total_cmp);
    to_durable.sort_by(f64::total_cmp);
    latencies.sort_by(f64::total_cmp);
    Latencies {
        total: latencies,
        to_stamp,
        to_durable,
    }
}

/// The slowest re-arm of the engine log, whose line `capture: slowest re-arm
/// 312 us, 4 reconciles` is written as the capture stops.
fn rearm_max_ms(engine_log: &str) -> Option<f64> {
    engine_log
        .lines()
        .filter_map(|line| line.split("capture: slowest re-arm ").nth(1))
        .filter_map(|rest| rest.split(' ').next()?.parse::<f64>().ok())
        .next_back()
        .map(|us| us / 1_000.0)
}

/// Waits until the log stood still for `quiet` and the spill file is replayed;
/// returns for how long it stood still. A slow disk can hold a commit for
/// longer than the quiet time, and an engine that quits leaves its backlog in
/// the file for the next start: those rows are late, not lost (#784).
fn wait_until_replayed(data: &Path, quiet: Duration) -> Duration {
    let limit = Duration::from_mins(10);
    let (mut last, mut since) = (engine::newest_id(data), Instant::now());
    while spill_files::is_spilled(data) || since.elapsed() < quiet {
        assert!(
            since.elapsed() < limit,
            "the spill file is there, but nothing was replayed for 10 minutes"
        );
        std::thread::sleep(Duration::from_millis(50));
        let now = engine::newest_id(data);
        if now != last {
            last = now;
            since = Instant::now();
        }
    }
    since.elapsed()
}

/// A log whose engine left rows in the spill file cannot be judged: they are
/// written at the next start.
fn assert_nothing_spilled(data: &Path) {
    assert!(
        !spill_files::is_spilled(data),
        "rows were left in the spill file: the log cannot be judged"
    );
}

#[test]
#[ignore = "run by `cargo xtask perf --scenario ingest`"]
fn ingest() {
    let Some(out) = out() else {
        return;
    };
    let name =
        std::env::var("PEEKBUDDY_PERF_PROFILE").unwrap_or_else(|_| String::from("latency-10k"));
    let dir = TestDir::new("perf-ingest").unwrap();
    let (data, root) = watched(&dir);
    let mut engine = start(&data);
    let window = wait_for_window(&data, &mut engine.child.0);
    wait_until_settled(&data, Duration::from_secs(3));

    let root_units: Vec<u16> = root
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .encode_utf16()
        .collect();
    let stop = Arc::new(AtomicBool::new(false));
    let peak = Arc::new(AtomicU64::new(0));
    let sampler = sample_memory(engine.child.0.id(), Arc::clone(&stop), Arc::clone(&peak));
    // `PEEKBUDDY_PERF_PROBE=0` leaves the log alone while the churn runs, to
    // tell the writer's own throughput from the poller's contention (#497).
    let probing = std::env::var("PEEKBUDDY_PERF_PROBE").map_or(true, |value| value != "0");
    let poller = probe_log(data.clone(), Arc::clone(&stop), probing);

    let started = Instant::now();
    let config = Config {
        profile: profile(&name).unwrap(),
        seed: 5,
        threads: std::env::var("PEEKBUDDY_PERF_THREADS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(4),
        shape: Shape::default(),
    };
    let outcome = run(&config, |_| (WinTarget::new(&root), WinClock::new()));
    let churn_seconds = started.elapsed().as_secs_f64();
    let settling = Instant::now();
    wait_until_replayed(&data, Duration::from_secs(5));
    wait_until_settled(&data, Duration::from_secs(5));
    let settle_seconds = settling.elapsed().as_secs_f64();
    stop.store(true, Ordering::Release);
    let probes = poller.join().unwrap();
    sampler.join().unwrap();
    let closing = Instant::now();
    quit_within(window, &mut engine.child.0, Duration::from_mins(15));
    let shutdown_seconds = closing.elapsed().as_secs_f64();
    assert_nothing_spilled(&data);
    let sightings = sightings_of(&data, &root_units, &probes);
    // The commits of 100 ms and more the engine wrote to its log: what a
    // latency of that size is made of.
    let engine_log =
        std::fs::read_to_string(data.join("logs").join("engine.log")).unwrap_or_default();
    let slow_commits: Vec<String> = engine_log
        .lines()
        .filter(|line| line.contains("slow commit"))
        .map(str::to_owned)
        .collect();
    let rearm_max_ms = rearm_max_ms(&engine_log);

    let verdict = judge(
        &Run {
            data: data.clone(),
            root: root.clone(),
        },
        &outcome,
    );

    // Change to durable: from the end of an operation to the first sighting of
    // its row in the log at or after the start of the operation.
    let Latencies {
        total: latencies,
        to_stamp,
        to_durable,
    } = latencies_of(&outcome, &sightings);

    #[expect(
        clippy::cast_precision_loss,
        reason = "counts and bytes in a report, far below 2^52"
    )]
    let document = json!({
        "scenario": "ingest",
        "profile": name,
        "exercised": outcome.verdict == Verdict::Exercised,
        "ledgerEvents": outcome.events,
        "achievedPerSecond": outcome.achieved_per_s,
        "churnSeconds": churn_seconds,
        "settleSeconds": settle_seconds,
        "probing": probing,
        "shutdownSeconds": shutdown_seconds,
        "undetected": verdict.report.undetected.len(),
        "gapRows": verdict.gaps,
        "unfinishedGaps": verdict.unfinished_gaps,
        "peakPrivateMb": peak.load(Ordering::Relaxed) as f64 / 1_048_576.0,
        "latencyP50Ms": percentile(&latencies, 50.0),
        "latencyP99Ms": percentile(&latencies, 99.0),
        "latencySamples": latencies.len(),
        "toStampP50Ms": percentile(&to_stamp, 50.0),
        "toStampP99Ms": percentile(&to_stamp, 99.0),
        "toDurableP50Ms": percentile(&to_durable, 50.0),
        "toDurableP99Ms": percentile(&to_durable, 99.0),
        "rearmMaxMs": rearm_max_ms,
        "store": store_fields(&engine_log),
        "slowCommits": slow_commits.len(),
        "slowCommitSamples": slow_commits.iter().take(10).collect::<Vec<_>>(),
        "summary": verdict.summary.lines().next().unwrap_or_default(),
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

#[test]
#[ignore = "run by `cargo xtask perf --scenario handles`"]
fn handles() {
    let Some(out) = out() else {
        return;
    };
    let dir = TestDir::new("perf-handles").unwrap();
    let (data, root) = watched(&dir);
    let mut engine = start(&data);
    let window = wait_for_window(&data, &mut engine.child.0);
    wait_until_settled(&data, Duration::from_secs(3));
    let process = metrics::open_process(engine.child.0.id()).unwrap();
    let pipe = peekbuddy_engine::ipc_server::pipe_name(Some(&data)).unwrap();

    let mut after: Vec<u32> = Vec::new();
    for cycle in 0..3 {
        {
            let mut client =
                PipeClient::connect(&pipe, Some(&engine::exe()), Duration::from_secs(10)).unwrap();
            client
                .send(&Message::Hello {
                    protocol_version: PROTOCOL_VERSION,
                    build: String::from("perf"),
                })
                .unwrap();
            let _ = client.receive().unwrap();
            for command in [IpcCommand::PauseAll, IpcCommand::ResumeAll] {
                client.send(&Message::Command(command)).unwrap();
                let _ = client.receive().unwrap();
            }
        }
        // Ingest between the cycles, so a watch that was re-armed is used.
        for index in 0..20 {
            std::fs::write(root.join(format!("cycle{cycle}-{index}.txt")), b"x").unwrap();
        }
        wait_until_settled(&data, Duration::from_secs(3));
        after.push(metrics::handle_count(process.as_handle()).unwrap());
    }
    quit(window, &mut engine.child.0);

    let (first, last) = (after[0], after[2]);
    let document = json!({
        "scenario": "handles",
        "handlesAfterCycle": after,
        "delta": i64::from(last) - i64::from(first),
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

/// Distinct file names of the endurance run. A fixed set: every cache of the
/// engine that is bounded by names is full after the first minutes, so what
/// still grows is a leak.
const ENDURE_FILES: usize = 2_000;
/// Directories they are in.
const ENDURE_DIRS: usize = 20;
/// Between two operations: about 200 a second.
const ENDURE_PACE: Duration = Duration::from_millis(5);
/// Between two samples.
const ENDURE_SAMPLE: Duration = Duration::from_secs(2);
/// Between two rounds of a burst and a pause and resume.
const ENDURE_ROUND: Duration = Duration::from_secs(30);
/// Operations of one burst.
const ENDURE_BURST: usize = 2_000;
/// The caches are full after about 150 seconds (owner PC, 2026-12-03); what
/// comes before is not judged.
const ENDURE_WARM: f64 = 180.0;

/// One sample of the endurance run.
struct Endured {
    seconds: f64,
    private: u64,
    handles: u32,
    /// 100 ns ticks used so far.
    cpu: u64,
    ops: u64,
}

/// Operation `index` on the tree: create or rewrite, append, rename there and
/// back, delete, over [`ENDURE_FILES`] names in a scattered order.
fn endure_op(root: &Path, index: usize) {
    let file = index.wrapping_mul(7_919) % ENDURE_FILES;
    let path = root
        .join(format!("d{}", file % ENDURE_DIRS))
        .join(format!("file{file}.txt"));
    // A file that is not there (deleted before, or not created yet) is fine:
    // the mix is what counts.
    match index % 8 {
        0..=3 => {
            let _ = std::fs::write(&path, b"endurance");
        }
        4 | 5 => {
            use std::io::Write as _;
            if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&path) {
                let _ = file.write_all(b"+");
            }
        }
        6 => {
            let other = path.with_extension("tmp");
            let _ = std::fs::rename(&path, &other);
            let _ = std::fs::rename(&other, &path);
        }
        _ => {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// The lowest value of a window of samples: a burst or a commit in flight
/// raises a sample, nothing but a leak raises all of them.
fn lowest(samples: &[Endured], value: impl Fn(&Endured) -> f64) -> f64 {
    samples.iter().map(value).fold(f64::INFINITY, f64::min)
}

/// CPU milliseconds per 1,000 operations in a window.
#[expect(
    clippy::cast_precision_loss,
    reason = "ticks and operations of a run, far below 2^52"
)]
fn cpu_per_1000(samples: &[Endured]) -> f64 {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return 0.0;
    };
    let ops = last.ops.saturating_sub(first.ops).max(1) as f64;
    last.cpu.saturating_sub(first.cpu) as f64 / 10_000.0 / ops * 1_000.0
}

/// The engine under a steady load for `PEEKBUDDY_PERF_SECONDS` (default 600):
/// about 200 file operations a second over a fixed set of names, and every 30
/// seconds a burst and a pause and resume over the pipe. After the warm-up,
/// what memory, handles and CPU per operation do between the first and the
/// last quarter is the result.
#[test]
#[ignore = "run by `cargo xtask perf --scenario endurance`"]
#[expect(
    clippy::cast_precision_loss,
    reason = "bytes and counts of a run, far below 2^52"
)]
fn endurance() {
    let Some(out) = out() else {
        return;
    };
    let seconds: u64 = std::env::var("PEEKBUDDY_PERF_SECONDS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(600);
    let dir = TestDir::new("perf-endurance").unwrap();
    let (data, root) = watched(&dir);
    for index in 0..ENDURE_DIRS {
        std::fs::create_dir_all(root.join(format!("d{index}"))).unwrap();
    }
    let mut engine = start(&data);
    let window = wait_for_window(&data, &mut engine.child.0);
    wait_until_settled(&data, Duration::from_secs(3));
    let process = metrics::open_process(engine.child.0.id()).unwrap();
    let pipe = peekbuddy_engine::ipc_server::pipe_name(Some(&data)).unwrap();

    let began = Instant::now();
    let total = Duration::from_secs(seconds);
    let mut samples: Vec<Endured> = Vec::new();
    let (mut ops, mut rounds) = (0_usize, 0_u32);
    let mut next_sample = Duration::ZERO;
    let mut next_round = ENDURE_ROUND;
    while began.elapsed() < total {
        endure_op(&root, ops);
        ops += 1;
        std::thread::sleep(ENDURE_PACE);
        let now = began.elapsed();
        if now >= next_sample {
            next_sample = now + ENDURE_SAMPLE;
            let cpu = metrics::cpu_times(process.as_handle()).unwrap();
            samples.push(Endured {
                seconds: now.as_secs_f64(),
                private: metrics::memory(process.as_handle()).unwrap().private_bytes,
                handles: metrics::handle_count(process.as_handle()).unwrap(),
                cpu: cpu.user + cpu.kernel,
                ops: ops as u64,
            });
        }
        if now >= next_round {
            next_round = now + ENDURE_ROUND;
            rounds += 1;
            let mut client =
                PipeClient::connect(&pipe, Some(&engine::exe()), Duration::from_secs(10)).unwrap();
            client
                .send(&Message::Hello {
                    protocol_version: PROTOCOL_VERSION,
                    build: String::from("perf"),
                })
                .unwrap();
            let _ = client.receive().unwrap();
            for command in [IpcCommand::PauseAll, IpcCommand::ResumeAll] {
                client.send(&Message::Command(command)).unwrap();
                let _ = client.receive().unwrap();
            }
            drop(client);
            for _ in 0..ENDURE_BURST {
                endure_op(&root, ops);
                ops += 1;
            }
        }
    }
    wait_until_settled(&data, Duration::from_secs(3));
    let rows = engine::newest_id(&data);
    quit(window, &mut engine.child.0);

    // The first and the last quarter after the warm-up.
    let warm = ENDURE_WARM.max(seconds as f64 / 5.0);
    let from = samples.partition_point(|sample| sample.seconds < warm);
    let quarter = (samples.len() - from) / 4;
    assert!(
        quarter >= 20,
        "{} samples after the warm-up are too few to judge; run longer",
        samples.len() - from
    );
    let early = &samples[from..from + quarter];
    let late = &samples[samples.len() - quarter..];
    let mb = |sample: &Endured| sample.private as f64 / 1_048_576.0;
    let handles = |sample: &Endured| f64::from(sample.handles);
    let peak = samples.iter().map(mb).fold(0.0, f64::max);
    let curve: Vec<_> = samples
        .iter()
        .step_by((samples.len() / 60).max(1))
        .map(|sample| json!([sample.seconds.round(), mb(sample), sample.handles]))
        .collect();
    let document = json!({
        "scenario": "endurance",
        "seconds": seconds,
        "operations": ops,
        "rounds": rounds,
        "rows": rows,
        "privateMbEarly": lowest(early, mb),
        "privateMbLate": lowest(late, mb),
        "privateMbPeak": peak,
        "handlesEarly": lowest(early, handles),
        "handlesLate": lowest(late, handles),
        "cpuMsPer1000Early": cpu_per_1000(early),
        "cpuMsPer1000Late": cpu_per_1000(late),
        "curve": curve,
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

/// Watches of the many-dirs run.
const MANY_ROOTS: usize = 10;

/// Builds `dirs` directories with a file each below [`MANY_ROOTS`] roots and
/// returns the settings that watch them.
fn many_tree(root: &Path, dirs: usize) -> String {
    let mut settings = String::new();
    for index in 0..MANY_ROOTS {
        use std::fmt::Write as _;

        let path = root.join(format!("w{index}"));
        std::fs::create_dir_all(&path).unwrap();
        let path = std::fs::canonicalize(&path).unwrap();
        let plain = path.to_string_lossy();
        let plain = plain.trim_start_matches(r"\\?\");
        writeln!(
            settings,
            "[[watch]]\nid = \"w{index}\"\npath = '{plain}'\nbuffer_kib = 1024"
        )
        .unwrap();
    }
    std::thread::scope(|scope| {
        for index in 0..MANY_ROOTS {
            scope.spawn(move || {
                for number in (index..dirs).step_by(MANY_ROOTS) {
                    // A hundred to a folder, as deep as a real tree needs.
                    let dir = root
                        .join(format!("w{index}"))
                        .join(format!("a{}", number / 100_000))
                        .join(format!("b{}", number / 1_000))
                        .join(format!("c{number}"));
                    std::fs::create_dir_all(&dir).unwrap();
                    std::fs::write(dir.join("f.txt"), b"x").unwrap();
                }
            });
        }
    });
    settings
}

/// Whether every root of the many-dirs run has finished its walk since
/// `before`: a row of the log says so. The walk runs at background priority,
/// and on a busy disk it stands still for longer than any pause that could
/// mean the end.
fn walks_done(data: &Path, before: i64) -> bool {
    use peekbuddy_core::event::Kind;

    let done = engine::all_rows(data)
        .iter()
        .filter(|row| {
            row.id > before
                && matches!(
                    row.kind,
                    Kind::BaselineEstablished | Kind::ReconcileFinished
                )
                // 1: the walk was given up and runs again.
                && (row.kind == Kind::BaselineEstablished || row.raw_mask == 0)
        })
        .count();
    done >= MANY_ROOTS
}

/// One start of the engine over the tree, until it has nothing to do.
#[expect(
    clippy::cast_precision_loss,
    reason = "bytes and ticks of a run, far below 2^52"
)]
fn many_start(data: &Path, probe: &Path) -> serde_json::Value {
    let before = engine::newest_id(data);
    let began = Instant::now();
    let mut engine = start(data);
    let window = wait_for_window(data, &mut engine.child.0);
    let up = began.elapsed();
    let process = metrics::open_process(engine.child.0.id()).unwrap();
    let ticks = |cpu: metrics::CpuTimes| cpu.user + cpu.kernel;
    // Nothing to do: every root is walked, and less than 20 ms of CPU in five
    // seconds.
    let (mut peak, mut quiet_since) = (0_u64, Instant::now());
    let mut last = ticks(metrics::cpu_times(process.as_handle()).unwrap());
    let mut busy = began.elapsed();
    while quiet_since.elapsed() < Duration::from_secs(5) || !walks_done(data, before) {
        std::thread::sleep(Duration::from_millis(250));
        peak = peak.max(metrics::memory(process.as_handle()).unwrap().private_bytes);
        let now = ticks(metrics::cpu_times(process.as_handle()).unwrap());
        if now.saturating_sub(last) > 200_000 {
            quiet_since = Instant::now();
            busy = began.elapsed();
            last = now;
        }
        assert!(
            began.elapsed() < Duration::from_mins(30),
            "the engine was still busy after half an hour"
        );
    }
    let cpu = metrics::cpu_times(process.as_handle()).unwrap();
    let idle = metrics::memory(process.as_handle()).unwrap().private_bytes;
    let handles = metrics::handle_count(process.as_handle()).unwrap();
    // It sees a change in the last directory of the tree.
    let before = engine::newest_id(data);
    std::fs::write(probe, b"changed").unwrap();
    let changed = Instant::now();
    while engine::newest_id(data) == before {
        assert!(
            changed.elapsed() < Duration::from_secs(30),
            "a change in the tree was not logged"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    quit(window, &mut engine.child.0);
    let mb = |bytes: u64| bytes as f64 / 1_048_576.0;
    let ms = |ticks: u64| ticks as f64 / 10_000.0;
    json!({
        "windowSeconds": up.as_secs_f64(),
        "busySeconds": busy.as_secs_f64(),
        "userMs": ms(cpu.user),
        "kernelMs": ms(cpu.kernel),
        "peakMb": mb(peak),
        "idleMb": mb(idle),
        "handles": handles,
    })
}

/// The engine over `PEEKBUDDY_PERF_DIRS` watched directories (default
/// 20,000; the budget names 100,000) with a file each: the first start, which
/// records the tree, and the second, which compares it.
#[test]
#[ignore = "run by `cargo xtask perf --scenario many-dirs`"]
fn many_dirs() {
    let Some(out) = out() else {
        return;
    };
    let dirs: usize = std::env::var("PEEKBUDDY_PERF_DIRS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(20_000);
    let dir = TestDir::new("perf-many-dirs").unwrap();
    let data = dir.path().join("data");
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(&data).unwrap();
    let watches = many_tree(&tree, dirs);
    std::fs::write(
        data.join("settings.toml"),
        format!("version = 1\n[general]\nfirst_run = false\n{watches}"),
    )
    .unwrap();
    let last = dirs - 1;
    let probe = tree
        .join(format!("w{}", last % MANY_ROOTS))
        .join(format!("a{}", last / 100_000))
        .join(format!("b{}", last / 1_000))
        .join(format!("c{last}"))
        .join("f.txt");
    let first = many_start(&data, &probe);
    let second = many_start(&data, &probe);
    let document = json!({
        "scenario": "manyDirs",
        "dirs": dirs,
        "roots": MANY_ROOTS,
        "buffersMb": MANY_ROOTS,
        "first": first,
        "second": second,
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

/// Operations on the tree at `rate` a second until `stop`; none for 0.
fn churn_at(
    rate: u64,
    root: PathBuf,
    stop: Arc<AtomicBool>,
    ops: Arc<AtomicU64>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let pace = 1_000_000_000_u64
            .checked_div(rate)
            .map(Duration::from_nanos);
        let mut index = 0;
        while !stop.load(Ordering::Acquire) {
            let Some(pace) = pace else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            endure_op(&root, index);
            index += 1;
            ops.store(index as u64, Ordering::Relaxed);
            std::thread::sleep(pace);
        }
    })
}

/// The viewer in a real window on `data` for `seconds`, writing its probe to
/// `report`.
fn viewer_probe(data: &Path, report: &Path, seconds: u64) -> std::process::Child {
    std::process::Command::new(engine::exe())
        .args(["--viewer", "--viewer-probe", &seconds.to_string()])
        .arg("--perf-probe-out")
        .arg(report)
        .arg("--data-dir")
        .arg(data)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap()
}

/// The viewer in a real window on the log of an engine that records about 200
/// file operations a second, for `PEEKBUDDY_PERF_SECONDS` (default 60): what
/// the viewer and the engine use meanwhile. The profile is the rate; 0 is a
/// log at rest.
#[test]
#[ignore = "run by `cargo xtask perf --scenario viewer-live`"]
#[expect(
    clippy::cast_precision_loss,
    reason = "bytes and ticks of a run, far below 2^52"
)]
fn viewer_live() {
    let Some(out) = out() else {
        return;
    };
    let seconds: u64 = std::env::var("PEEKBUDDY_PERF_SECONDS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(60);
    let rate: u64 = std::env::var("PEEKBUDDY_PERF_PROFILE")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(200);
    let dir = TestDir::new("perf-viewer-live").unwrap();
    let (data, root) = watched(&dir);
    for index in 0..ENDURE_DIRS {
        std::fs::create_dir_all(root.join(format!("d{index}"))).unwrap();
    }
    let mut engine = start(&data);
    let window = wait_for_window(&data, &mut engine.child.0);
    wait_until_settled(&data, Duration::from_secs(3));
    let stop = Arc::new(AtomicBool::new(false));
    let ops = Arc::new(AtomicU64::new(0));
    let churn = churn_at(rate, root, Arc::clone(&stop), Arc::clone(&ops));

    let report = dir.path().join("viewer-live.json");
    let mut viewer = viewer_probe(&data, &report, seconds);
    let job = Job::new().unwrap();
    job.assign(viewer.as_handle()).unwrap();
    let process = metrics::open_process(engine.child.0.id()).unwrap();
    let ticks = |cpu: metrics::CpuTimes| cpu.user + cpu.kernel;
    let began = Instant::now();
    let mut samples: Vec<(f64, u64, u64, u64)> = Vec::new();
    let status = loop {
        if let Some(status) = viewer.try_wait().unwrap() {
            break status;
        }
        if let (Ok(memory), Ok(cpu), Ok(engine_cpu)) = (
            metrics::memory(viewer.as_handle()),
            metrics::cpu_times(viewer.as_handle()),
            metrics::cpu_times(process.as_handle()),
        ) {
            samples.push((
                began.elapsed().as_secs_f64(),
                memory.private_bytes,
                ticks(cpu),
                ticks(engine_cpu),
            ));
        }
        assert!(
            began.elapsed() < Duration::from_secs(seconds + 120),
            "the viewer did not exit in time"
        );
        std::thread::sleep(Duration::from_millis(500));
    };
    stop.store(true, Ordering::Release);
    churn.join().unwrap();
    assert!(status.success(), "the viewer probe failed: {status:?}");
    wait_until_settled(&data, Duration::from_secs(3));
    let rows = engine::newest_id(&data);
    quit(window, &mut engine.child.0);

    // The last two thirds of the viewer's life: it has opened and drawn.
    let from = samples.len() / 3;
    assert!(samples.len() > 30, "{} samples", samples.len());
    let (first, last) = (samples[from], samples[samples.len() - 1]);
    let wall = last.0 - first.0;
    let percent = |from: u64, to: u64| to.saturating_sub(from) as f64 / 10_000_000.0 / wall * 100.0;
    let mb = |bytes: u64| bytes as f64 / 1_048_576.0;
    let quarter = (samples.len() - from) / 4;
    // The median: a viewer that closes has given back most of it.
    let middle_mb = |part: &[(f64, u64, u64, u64)]| {
        let mut bytes: Vec<u64> = part.iter().map(|sample| sample.1).collect();
        bytes.sort_unstable();
        mb(bytes[bytes.len() / 2])
    };
    let probe: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
    let document = json!({
        "scenario": "viewerLive",
        "seconds": seconds,
        "rate": rate,
        "operations": ops.load(Ordering::Relaxed),
        "rows": rows,
        "viewerCpuPercent": percent(first.2, last.2),
        "engineCpuPercent": percent(first.3, last.3),
        "viewerPrivateMbEarly": middle_mb(&samples[from..from + quarter]),
        "viewerPrivateMbLate": middle_mb(&samples[samples.len() - quarter..]),
        "viewerPrivateMbPeak": mb(samples.iter().map(|sample| sample.1).max().unwrap_or(0)),
        "probe": probe,
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

/// Files of the high-rate run, kept open, and the threads that change them.
const RATE_FILES: usize = 400;
const RATE_THREADS: usize = 4;

/// Changes the times of open files at `rate` a second (0: as fast as they go)
/// for `seconds`, and returns how many changes were made. Nothing is opened
/// meanwhile, so no scanner and no create stand between the generator and the
/// rate: what the engine keeps up with is measured, not the generator.
fn change_times(root: &Path, rate: u64, seconds: u64) -> u64 {
    let made = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for thread in 0..RATE_THREADS {
            let made = &made;
            scope.spawn(move || {
                let files: Vec<std::fs::File> = (thread..RATE_FILES)
                    .step_by(RATE_THREADS)
                    .map(|index| {
                        std::fs::OpenOptions::new()
                            .write(true)
                            .open(
                                root.join(format!("d{}", index % 20))
                                    .join(format!("r{index}")),
                            )
                            .unwrap()
                    })
                    .collect();
                let began = Instant::now();
                let mut count = 0_u64;
                while began.elapsed() < Duration::from_secs(seconds) {
                    // Ten at a time, then up to the rate.
                    for _ in 0..10 {
                        let at = usize::try_from(count).unwrap() % files.len();
                        // A new time each: one that is the same changes nothing.
                        let time = UNIX_EPOCH + Duration::from_millis(1_700_000_000_000 + count);
                        files[at].set_modified(time).unwrap();
                        count += 1;
                    }
                    let due = (count * 1_000_000_000 * RATE_THREADS as u64)
                        .checked_div(rate)
                        .map_or(Duration::ZERO, Duration::from_nanos);
                    if let Some(wait) = due.checked_sub(began.elapsed()) {
                        std::thread::sleep(wait);
                    }
                }
                made.fetch_add(count, Ordering::Relaxed);
            });
        }
    });
    made.into_inner()
}

/// The notifications of a second watcher for each file, and its gaps.
#[derive(Default)]
struct Told {
    files: HashMap<String, u64>,
    gaps: u64,
}

/// Counts what Windows tells, next to the engine and over a handle and a
/// buffer of its own.
struct Counter(Arc<std::sync::Mutex<Told>>);

impl peekbuddy_core::capture::EventSink for Counter {
    fn push(&mut self, event: &peekbuddy_core::event::Event, name: &[u16]) -> bool {
        let mut told = self.0.lock().unwrap();
        if event.kind.is_gap() {
            told.gaps += 1;
        } else {
            *told
                .files
                .entry(String::from_utf16_lossy(name))
                .or_default() += 1;
        }
        true
    }
}

/// Nothing is asked of the states of the second watcher.
struct Quiet;

impl peekbuddy_win::rdcw::LifecycleSink for Quiet {
    fn state(
        &mut self,
        _root: peekbuddy_core::event::RootIdx,
        _state: peekbuddy_core::event::WatchState,
        _detail: peekbuddy_win::rdcw::Detail,
    ) {
    }

    fn reconcile(
        &mut self,
        _root: peekbuddy_core::event::RootIdx,
        _reason: peekbuddy_core::event::GapReason,
    ) {
    }
}

fn second_watcher(root: &Path, told: &Arc<std::sync::Mutex<Told>>) -> peekbuddy_win::rdcw::Watcher {
    use std::os::windows::ffi::OsStrExt as _;

    let watcher = peekbuddy_win::rdcw::Watcher::start(Counter(Arc::clone(told)), Quiet).unwrap();
    watcher
        .add_root(peekbuddy_win::rdcw::RootSpec {
            root: peekbuddy_core::event::RootIdx(0),
            vol: peekbuddy_core::event::VolIdx(0),
            path: root.as_os_str().encode_wide().collect(),
            recursive: true,
            last_access: false,
            buffer_bytes: 1 << 20,
            exclude: Vec::new(),
            reject: Vec::new(),
            dir_names_only: false,
        })
        .unwrap();
    watcher
}

/// The engine under changes at a rate (the profile, 20,000 a second by
/// default; 0 for as many as the machine makes) for `PEEKBUDDY_PERF_SECONDS`
/// (default 20): how many rows it has, how many gaps, and when it is done. A
/// few changes in a hundred thousand are told to no watcher at all, so the
/// rows are compared with what a second watcher was told, file by file.
#[test]
#[ignore = "run by `cargo xtask perf --scenario high-rate`"]
#[expect(
    clippy::cast_precision_loss,
    reason = "bytes and counts of a run, far below 2^52"
)]
fn high_rate() {
    let Some(out) = out() else {
        return;
    };
    let number = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let rate = number("PEEKBUDDY_PERF_PROFILE", 20_000);
    let seconds = number("PEEKBUDDY_PERF_SECONDS", 20);
    let dir = TestDir::new("perf-high-rate").unwrap();
    let (data, root) = watched(&dir);
    for index in 0..RATE_FILES {
        let dir = root.join(format!("d{}", index % 20));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("r{index}")), b"x").unwrap();
    }
    let mut engine = start(&data);
    let window = wait_for_window(&data, &mut engine.child.0);
    wait_until_settled(&data, Duration::from_secs(3));
    let before = engine::newest_id(&data);
    let process = metrics::open_process(engine.child.0.id()).unwrap();
    let (stop, peak) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicU64::new(0)),
    );
    let sampler = sample_memory(engine.child.0.id(), Arc::clone(&stop), Arc::clone(&peak));
    let ticks = |cpu: metrics::CpuTimes| cpu.user + cpu.kernel;
    let cpu = ticks(metrics::cpu_times(process.as_handle()).unwrap());
    let told = Arc::new(std::sync::Mutex::new(Told::default()));
    let second = second_watcher(&root, &told);
    let began = Instant::now();
    let changes = change_times(&root, rate, seconds);
    let took = began.elapsed().as_secs_f64();
    let still = wait_until_replayed(&data, Duration::from_secs(3));
    let drained = began.elapsed().as_secs_f64() - took - still.as_secs_f64();
    let cpu = ticks(metrics::cpu_times(process.as_handle()).unwrap()) - cpu;
    wait_until_settled(&data, Duration::from_secs(3));
    stop.store(true, Ordering::Release);
    sampler.join().unwrap();
    let _ = second.stop();
    quit(window, &mut engine.child.0);
    assert_nothing_spilled(&data);
    let rows = engine::all_rows(&data);
    let gaps = rows.iter().filter(|row| row.kind.is_gap()).count();
    let mut logged: HashMap<String, u64> = HashMap::new();
    for row in rows.iter().filter(|row| row.id > before) {
        let path = String::from_utf16_lossy(&row.path);
        let file: Vec<&str> = path.rsplitn(3, '\\').take(2).collect();
        *logged
            .entry(format!("{}\\{}", file.get(1).unwrap_or(&""), file[0]))
            .or_default() += 1;
    }
    let told = told.lock().unwrap();
    let missing: u64 = told
        .files
        .iter()
        .map(|(file, count)| count.saturating_sub(logged.get(file).copied().unwrap_or(0)))
        .sum();
    let document = json!({
        "scenario": "highRate",
        "rate": rate,
        "seconds": took,
        "changes": changes,
        "changesPerSecond": changes as f64 / took,
        "rows": logged.values().sum::<u64>(),
        "told": told.files.values().sum::<u64>(),
        "missing": missing,
        "gaps": gaps,
        "secondWatcherGaps": told.gaps,
        "drainSeconds": drained.max(0.0),
        "cpuMs": cpu as f64 / 10_000.0,
        "peakMb": peak.load(Ordering::Relaxed) as f64 / 1_048_576.0,
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}

/// The viewer on a log of `PEEKBUDDY_PERF_ROWS` rows (default 1,000,000),
/// scrolled with the wheel for `PEEKBUDDY_PERF_SECONDS` (default 20) in a
/// real window: the time between frames on the GPU of this machine (F9, #84).
#[test]
#[ignore = "run by `cargo xtask perf --scenario viewer-frames`"]
fn viewer_frames() {
    let Some(out) = out() else {
        return;
    };
    let number = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let rows = number("PEEKBUDDY_PERF_ROWS", 1_000_000);
    let seconds = number("PEEKBUDDY_PERF_SECONDS", 20);
    let dir = TestDir::new("perf-viewer-frames").unwrap();
    let data = dir.path().to_path_buf();
    let segments = data.join("segments");
    std::fs::create_dir_all(&segments).unwrap();
    // Paths of this many units, 0 for the short ones (#662).
    let units = usize::try_from(number("PEEKBUDDY_PATH_UNITS", 0)).unwrap();
    store::build(&segments, rows, units, 1);

    let report = data.join("viewer-frames.json");
    let mut child = std::process::Command::new(engine::exe())
        .args(["--viewer", "--viewer-probe", &seconds.to_string()])
        .args(["--viewer-probe-scroll", "--perf-probe-out"])
        .arg(&report)
        .arg("--data-dir")
        .arg(&data)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let job = Job::new().unwrap();
    job.assign(child.as_handle()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(seconds + 300);
    let (mut last, mut peak) = (0, 0);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if let Ok(memory) = metrics::memory(child.as_handle()) {
            last = memory.private_bytes;
            peak = peak.max(last);
        }
        assert!(Instant::now() < deadline, "the viewer did not exit in time");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(status.success(), "the viewer probe failed: {status:?}");

    let probe: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
    let document = json!({
        "scenario": "viewerFrames",
        "rows": rows,
        "pathUnits": units,
        "privateBytesLast": last,
        "privateBytesPeak": peak,
        "probe": probe,
    });
    std::fs::write(out, serde_json::to_string_pretty(&document).unwrap()).unwrap();
}
