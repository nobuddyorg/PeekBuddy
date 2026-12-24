//! Zero undetected loss, end to end (#50, PR tier): the real engine watches a
//! tree, the churn generator (#25) works on it, and the comparator checks that
//! every operation is either a logged row or covered by a gap followed by a
//! finished reconcile. Runs in the `fs-serial` test group on real NTFS.
#![cfg(windows)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] fns may unwrap"
)]

use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use peekbuddy_core::event::Kind;

use peekbuddy_churn::exec::windows::{WinClock, WinTarget};
use peekbuddy_churn::exec::{Config, run};
use peekbuddy_churn::plan::Shape;
use peekbuddy_churn::profile::profile;
use peekbuddy_testkit::TestDir;
use peekbuddy_win::suspend::suspend_process;
#[path = "support/engine.rs"]
mod engine;
#[path = "support/judge.rs"]
mod judge;
#[path = "support/spill.rs"]
mod spill;
#[path = "support/spill_files.rs"]
mod spill_files;
#[path = "support/tree.rs"]
mod tree;

use engine::{all_rows, quit, spawn, wait_for_window, wait_until_settled};
use judge::{Run, judge};
use spill::drain_spill;
use tree::tree_diff;

/// Appends `label` and the seconds since `since` to the file named by
/// `PEEKBUDDY_ZERO_LOSS_PHASES` (the nightly uploads it), so a run that is
/// killed by its time limit still shows which phase took the time.
fn phase(since: Instant, label: &str) {
    let Some(path) = std::env::var_os("PEEKBUDDY_ZERO_LOSS_PHASES") else {
        return;
    };
    if let Some(dir) = Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{:>8.1}s {label}", since.elapsed().as_secs_f64());
    }
}

/// Waits until the baseline walk of the watched root is done. It runs at
/// background priority, so under load it can still be listing the tree when
/// a test starts its churn: the churn would then be part of the baseline.
fn wait_for_baseline(data: &Path) {
    let deadline = Instant::now() + Duration::from_secs(180);
    while !all_rows(data).iter().any(|row| {
        // `raw_mask` 1: the walk was given up and runs again.
        row.kind == Kind::BaselineEstablished
            || row.kind == Kind::ReconcileFinished && row.raw_mask == 0
    }) {
        assert!(Instant::now() < deadline, "no baseline in 180 s");
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Starts the engine on a tree, runs the churn, lets the log settle and stops
/// the engine; returns what the comparator needs.
fn churn_under_the_engine(
    dir: &TestDir,
    profile_name: &str,
    seed: u64,
    threads: u32,
    buffer_kib: Option<u32>,
    freeze: bool,
) -> (Run, peekbuddy_churn::exec::Outcome) {
    churn_with(dir, profile_name, seed, threads, buffer_kib, freeze, false)
}

/// A client of the engine on `data`, past its `Hello`.
fn pipe_to(data: &Path) -> peekbuddy_win::pipe::PipeClient {
    use peekbuddy_core::ipc::{Message, PROTOCOL_VERSION};
    use peekbuddy_win::pipe::PipeClient;

    let name = peekbuddy_engine::ipc_server::pipe_name(Some(data)).unwrap();
    let mut client = PipeClient::connect(
        &name,
        Some(engine::exe().as_path()),
        Duration::from_secs(10),
    )
    .unwrap();
    client
        .send(&Message::Hello {
            protocol_version: PROTOCOL_VERSION,
            build: String::from("test"),
        })
        .unwrap();
    assert!(matches!(
        client.receive().unwrap(),
        Some(Message::Hello { .. })
    ));
    client
}

/// Asks the running engine on `data` to watch `root`, as the viewer does.
fn add_watch_through_the_pipe(data: &Path, root: &Path) {
    use peekbuddy_core::ipc::{Command, Message};

    let mut client = pipe_to(data);
    client
        .send(&Message::Command(Command::AddWatch {
            path: root.display().to_string(),
            recursive: true,
            confirmed: false,
        }))
        .unwrap();
    let Some(Message::CommandResult { ok, message }) = client.receive().unwrap() else {
        unreachable!("a command is answered with a result");
    };
    assert!(ok && message.contains("starts capturing now"), "{message}");
}

/// [`churn_under_the_engine`]; with `added_live` the engine starts without
/// watches and the tree is added through the pipe while it runs (#553).
fn churn_with(
    dir: &TestDir,
    profile_name: &str,
    seed: u64,
    threads: u32,
    buffer_kib: Option<u32>,
    freeze: bool,
    added_live: bool,
) -> (Run, peekbuddy_churn::exec::Outcome) {
    let data = dir.path().join("data");
    let root = dir.path().join("tree");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(&root).unwrap();
    let plain = root
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_owned();
    let buffer = buffer_kib.map_or_else(String::new, |kib| format!("buffer_kib = {kib}\n"));
    let watch = if added_live {
        String::new()
    } else {
        format!("[[watch]]\nid = \"w0\"\npath = '{plain}'\n{buffer}")
    };
    std::fs::write(
        data.join("settings.toml"),
        format!("version = 1\n[general]\nfirst_run = false\n{watch}"),
    )
    .unwrap();

    let began = Instant::now();
    let mut engine = spawn(&data);
    let window = wait_for_window(&data, &mut engine.0);
    if added_live {
        add_watch_through_the_pipe(&data, &root);
    }
    // Let the watch arm and the baseline reconcile finish before the churn.
    wait_for_baseline(&data);
    wait_until_settled(&data, Duration::from_secs(3));

    let config = Config {
        profile: profile(profile_name).unwrap(),
        seed,
        threads,
        shape: Shape::default(),
    };
    // A frozen engine reads nothing while the churn runs, so the 64 KiB buffer
    // overflows however fast the machine is.
    let frozen = freeze.then(|| suspend_process(engine.0.id()).unwrap());
    phase(began, &format!("{profile_name}: churn starts"));
    let outcome = run(&config, |_| (WinTarget::new(&root), WinClock::new()));
    phase(began, &format!("{profile_name}: churn done"));
    drop(frozen);
    wait_until_settled(&data, Duration::from_secs(5));
    phase(began, &format!("{profile_name}: log settled"));
    quit(window, &mut engine.0);
    phase(began, &format!("{profile_name}: engine quit"));
    drain_spill(&data);
    phase(began, &format!("{profile_name}: spill drained"));
    (Run { data, root }, outcome)
}

#[test]
fn every_churn_operation_is_logged_or_covered_by_a_gap() {
    let dir = TestDir::new("zero-loss").unwrap();
    let (run, outcome) = churn_under_the_engine(&dir, "edge-mix", 7, 2, None, false);
    assert_eq!(outcome.failures(), 0, "the churn itself failed");
    let verdict = judge(&run, &outcome);
    assert_eq!(verdict.report.malformed, Vec::<u64>::new());
    assert_eq!(
        verdict.report.undetected,
        Vec::<u64>::new(),
        "undetected loss: {}",
        verdict.summary
    );
    assert_eq!(verdict.unfinished_gaps, 0, "{}", verdict.summary);
    assert!(
        verdict.report.matched + verdict.report.covered_by_gap > 0,
        "{}",
        verdict.summary
    );
}

/// The same comparison for a tree added through the pipe while the engine
/// runs (#553): armed live, baselined, and then every operation is a row or
/// covered by a gap.
#[test]
fn a_root_added_while_running_loses_nothing_undetected() {
    let dir = TestDir::new("zero-loss-added").unwrap();
    let (run, outcome) = churn_with(&dir, "edge-mix", 13, 2, None, false, true);
    assert_eq!(outcome.failures(), 0, "the churn itself failed");
    let verdict = judge(&run, &outcome);
    assert_eq!(verdict.report.malformed, Vec::<u64>::new());
    assert_eq!(
        verdict.report.undetected,
        Vec::<u64>::new(),
        "undetected loss: {}",
        verdict.summary
    );
    assert_eq!(verdict.unfinished_gaps, 0, "{}", verdict.summary);
    assert!(verdict.report.matched > 0, "{}", verdict.summary);
    assert_eq!(
        tree_diff(&run, 20),
        Vec::<String>::new(),
        "the replayed log differs from the disk: {}",
        verdict.summary
    );
}

/// Creates and deletes files directly in `root` until `stop`, 500 at least;
/// the operations as the comparator's records.
fn churn_in_the_folder(
    root: &Path,
    stop: &std::sync::atomic::AtomicBool,
) -> Vec<peekbuddy_churn::ledger::Record> {
    use peekbuddy_churn::exec::Clock as _;
    use peekbuddy_churn::ledger::Record;
    use peekbuddy_churn::ops::{Op, OpKind};

    let mut clock = WinClock::new();
    let mut records = Vec::new();
    let mut seq = 0;
    for n in 0.. {
        if n >= 500 && stop.load(std::sync::atomic::Ordering::Acquire) {
            break;
        }
        let name = format!("f{n}.txt");
        let path = root.join(&name);
        for kind in [OpKind::CreateFile, OpKind::Delete] {
            let op = Op {
                kind,
                paths: vec![name.encode_utf16().collect()],
                removed_below: Vec::new(),
            };
            let start = clock.now();
            if kind == OpKind::CreateFile {
                std::fs::File::create(&path).unwrap();
            } else {
                std::fs::remove_file(&path).unwrap();
            }
            records.push(Record::new(seq, 0, &op, start, clock.now(), 0));
            seq += 1;
        }
        std::thread::sleep(Duration::from_micros(300));
    }
    records
}

/// #651: a live watch goes back and forth between its tree and the folder
/// only while files come and go in the folder. Both ways of watching cover
/// them, so each is a row: no gap excuses a change of the options.
#[test]
fn changing_the_options_of_a_live_watch_loses_nothing() {
    use peekbuddy_core::event::WatchState;
    use peekbuddy_core::ipc::{Command, Message};
    use peekbuddy_core::settings::edit::WatchOptions;
    use std::sync::atomic::{AtomicBool, Ordering};

    let dir = TestDir::new("zero-loss-options").unwrap();
    let data = dir.path().join("data");
    let root = dir.path().join("tree");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(root.join("sub")).unwrap();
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
    let mut engine = spawn(&data);
    let window = wait_for_window(&data, &mut engine.0);
    wait_for_baseline(&data);
    wait_until_settled(&data, Duration::from_secs(3));

    let stop = AtomicBool::new(false);
    let records = std::thread::scope(|scope| {
        let churn = scope.spawn(|| churn_in_the_folder(&root, &stop));
        let mut client = pipe_to(&data);
        for change in 0..10 {
            std::thread::sleep(Duration::from_millis(200));
            client
                .send(&Message::Command(Command::SetWatchOptions {
                    id: String::from("w0"),
                    options: WatchOptions {
                        recursive: change % 2 == 1,
                        ..WatchOptions::default()
                    },
                }))
                .unwrap();
            let Some(Message::CommandResult { ok, message }) = client.receive().unwrap() else {
                unreachable!("a command is answered with a result");
            };
            assert!(ok && message.contains("applies now"), "{message}");
        }
        std::thread::sleep(Duration::from_millis(200));
        stop.store(true, Ordering::Release);
        churn.join().unwrap()
    });
    wait_until_settled(&data, Duration::from_secs(5));
    quit(window, &mut engine.0);
    drain_spill(&data);

    let run = Run { data, root };
    let verdict = judge::judge_records(&run, &records);
    assert_eq!(verdict.report.malformed, Vec::<u64>::new());
    assert_eq!(
        verdict.report.undetected,
        Vec::<u64>::new(),
        "undetected loss: {}",
        verdict.summary
    );
    assert_eq!(verdict.gaps, 0, "{}", verdict.summary);
    let armings = all_rows(&run.data)
        .iter()
        .filter(|row| row.kind == Kind::WatchStateChanged(WatchState::Arming))
        .count();
    // Quick changes can meet a watch that is still arming: no second row.
    assert!(armings >= 5, "{armings} of 10 changes have a row");
}

/// A 64 KiB buffer and a burst of 50,000 operations: the watch overflows. Each
/// overflow must be a gap row followed by a finished reconcile, and nothing may
/// be lost outside a gap.
#[test]
fn a_forced_overflow_is_a_gap_followed_by_a_reconcile() {
    let dir = TestDir::new("zero-loss-overflow").unwrap();
    let (run, outcome) = churn_under_the_engine(&dir, "burst-50k", 11, 4, Some(64), true);
    assert_eq!(outcome.failures(), 0, "the churn itself failed");
    let verdict = judge(&run, &outcome);
    assert_eq!(verdict.report.malformed, Vec::<u64>::new());
    assert!(
        verdict.gaps >= 1,
        "the burst did not overflow the buffer: {}",
        verdict.summary
    );
    assert_eq!(verdict.unfinished_gaps, 0, "{}", verdict.summary);
    assert_eq!(
        verdict.report.undetected,
        Vec::<u64>::new(),
        "undetected loss: {}",
        verdict.summary
    );
    // After the gap and its reconcile the log, replayed, is the tree on disk.
    assert_eq!(
        tree_diff(&run, 20),
        Vec::<String>::new(),
        "the replayed log differs from the disk: {}",
        verdict.summary
    );
}

// ---------------------------------------------------------------------------
// The nightly tier (#277, #17): the same checks at a scale the PR tier cannot
// afford. `#[ignore]`d; the nightly job runs them with `--run-ignored only`
// and `PEEKBUDDY_ZERO_LOSS_REPORT` naming the file for their JSON results.
// ---------------------------------------------------------------------------

/// Appends one JSON line with the numbers of a nightly run to the file
/// `PEEKBUDDY_ZERO_LOSS_REPORT` names (nothing when it is not set).
fn report(name: &str, ops: usize, verdict: &judge::Verdict, tree_differences: usize) {
    use std::io::Write as _;

    let Some(path) = std::env::var_os("PEEKBUDDY_ZERO_LOSS_REPORT") else {
        return;
    };
    let line = format!(
        "{{\"name\":\"{name}\",\"ops\":{ops},\"live\":{},\"reconciled\":{},\"gapRows\":{},\"undetected\":{},\"treeDifferences\":{tree_differences}}}",
        verdict.report.matched,
        verdict.report.covered_by_gap,
        verdict.gaps,
        verdict.report.undetected.len(),
    );
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

/// When the walks and gaps of the log were, and when the operations on the
/// first paths of `diff` ran, in milliseconds from the first operation: where
/// a path that the replay and the disk disagree about falls among the
/// listings of the walks.
fn timeline(run: &Run, outcome: &peekbuddy_churn::exec::Outcome, diff: &[String]) -> Vec<String> {
    let Some(zero) = outcome.records.iter().map(|record| record.t_start).min() else {
        return Vec::new();
    };
    let at = |ticks: u64| i128::from(ticks) / 10_000 - i128::from(zero) / 10_000;
    let mut lines: Vec<String> = all_rows(&run.data)
        .iter()
        .filter(|row| {
            row.kind.is_gap()
                || matches!(
                    row.kind,
                    Kind::ReconcileStarted | Kind::ReconcileFinished | Kind::BaselineEstablished
                )
        })
        .map(|row| format!("row {} {:?} +{} ms", row.id, row.kind, at(row.ts)))
        .collect();
    for path in diff.iter().filter_map(|line| line.get(2..)).take(2) {
        let name = path.to_lowercase();
        lines.extend(
            outcome
                .records
                .iter()
                .filter(|record| {
                    record
                        .paths
                        .iter()
                        .any(|p| p.to_lowercase().ends_with(&name))
                })
                .map(|record| {
                    format!(
                        "op {} {:?} result {} +{} ms",
                        record.seq,
                        record.op,
                        record.result,
                        at(record.t_end)
                    )
                }),
        );
    }
    lines
}

/// Asserts the things every nightly run owes and reports the numbers.
fn nightly_verdict(name: &str, run: &Run, outcome: &peekbuddy_churn::exec::Outcome) {
    verdict_with(name, run, outcome, false);
}

/// `kill`: a run that lost the engine. The snapshot of the reconcile is kept
/// by the walks only (docs/explanation/reconcile.md), so a path the live
/// stream logged and the gap then deleted is not reported as deleted: the log
/// may hold such paths, but must hold every path that is on the disk.
fn verdict_with(name: &str, run: &Run, outcome: &peekbuddy_churn::exec::Outcome, kill: bool) {
    let verdict = judge(run, outcome);
    let mut diff = tree_diff(run, if kill { usize::MAX } else { 20 });
    if kill {
        diff.retain(|line| line.starts_with("+ "));
        diff.truncate(20);
    }
    report(name, outcome.records.len(), &verdict, diff.len());
    assert_eq!(verdict.report.malformed, Vec::<u64>::new(), "{name}");
    assert_eq!(
        verdict.report.undetected,
        Vec::<u64>::new(),
        "{name}: undetected loss: {}",
        verdict.summary
    );
    assert_eq!(verdict.unfinished_gaps, 0, "{name}: {}", verdict.summary);
    assert_eq!(
        diff,
        Vec::<String>::new(),
        "{name}: the replayed log differs from the disk: {}; {}; rows of the first paths {:?};          timeline {:?}",
        verdict.summary,
        engine::reconcile_state(&run.data),
        diff.iter()
            .filter_map(|line| line.get(2..))
            .take(3)
            .map(|path| (path, tree::history(run, path)))
            .collect::<Vec<_>>(),
        timeline(run, outcome, &diff)
    );
}

/// A million raw events from eight writers, as a burst: the buffer overflows,
/// the reconcile closes the gaps, nothing is lost outside them.
#[test]
#[ignore = "nightly zero-loss tier (#277)"]
fn a_million_events_from_eight_writers_lose_nothing_undetected() {
    let dir = TestDir::new("zero-loss-million").unwrap();
    // The hosted arm runner needs more than 75 minutes for the full burst:
    // its job asks for the half-size profile.
    let profile =
        std::env::var("PEEKBUDDY_ZERO_LOSS_PROFILE").unwrap_or_else(|_| "burst-100k".to_owned());
    let (run, outcome) = churn_under_the_engine(&dir, &profile, 31, 8, None, false);
    assert_eq!(outcome.failures(), 0, "the churn itself failed");
    nightly_verdict(&format!("burst-eight-writers-{profile}"), &run, &outcome);
}

/// The same kind of burst against a small buffer and a frozen engine: forced
/// overflows, five times over.
#[test]
#[ignore = "nightly zero-loss tier (#277)"]
fn a_forced_overflow_burst_is_closed_every_time() {
    for round in 0..5_u64 {
        let dir = TestDir::new(&format!("zero-loss-forced-{round}")).unwrap();
        let (run, outcome) =
            churn_under_the_engine(&dir, "burst-50k", 40 + round, 4, Some(64), true);
        assert_eq!(outcome.failures(), 0, "the churn itself failed");
        let verdict = judge(&run, &outcome);
        assert!(
            verdict.gaps >= 1,
            "round {round}: no overflow: {}",
            verdict.summary
        );
        nightly_verdict(&format!("forced-overflow-{round}"), &run, &outcome);
    }
}

/// The same burst against a small buffer and an engine that keeps reading: the
/// overflows come in the middle of the run, so rows of the live stream sit
/// before and after every gap, and entries created and deleted around a walk
/// must still be closed (#290).
#[test]
#[ignore = "nightly zero-loss tier (#277)"]
fn an_overflow_in_the_middle_of_a_burst_is_closed_every_time() {
    for round in 0..3_u64 {
        let dir = TestDir::new(&format!("zero-loss-partial-{round}")).unwrap();
        let (run, outcome) =
            churn_under_the_engine(&dir, "burst-50k", 50 + round, 8, Some(64), false);
        assert_eq!(outcome.failures(), 0, "the churn itself failed");
        nightly_verdict(&format!("partial-overflow-{round}"), &run, &outcome);
    }
}

/// A data directory with one watch on a new tree; returns (data, root).
fn watched_tree(dir: &TestDir) -> (std::path::PathBuf, std::path::PathBuf) {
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

/// The engine is killed with `TerminateProcess` in the middle of a burst and
/// started again; the reconcile of the restart closes what the kill cost.
#[test]
#[ignore = "nightly zero-loss tier (#277)"]
fn a_kill_in_the_middle_of_a_burst_is_closed_by_the_restart() {
    let dir = TestDir::new("zero-loss-kill").unwrap();
    let (data, root) = watched_tree(&dir);
    let mut engine = spawn(&data);
    let _window = wait_for_window(&data, &mut engine.0);
    wait_until_settled(&data, Duration::from_secs(3));

    let churn_root = root.clone();
    let churn = std::thread::spawn(move || {
        let config = Config {
            profile: profile("burst-50k").unwrap(),
            seed: 77,
            threads: 4,
            shape: Shape::default(),
        };
        run(&config, |_| (WinTarget::new(&churn_root), WinClock::new()))
    });
    std::thread::sleep(Duration::from_millis(1_500));
    engine.0.kill().unwrap();
    engine.0.wait().unwrap();

    let mut engine = spawn(&data);
    let window = wait_for_window(&data, &mut engine.0);
    let outcome = churn.join().unwrap();
    assert_eq!(outcome.failures(), 0, "the churn itself failed");
    wait_until_settled(&data, Duration::from_secs(8));
    quit(window, &mut engine.0);
    drain_spill(&data);
    verdict_with("kill-in-a-burst", &Run { data, root }, &outcome, true);
}

/// The watched root is deleted and made again: the watch is lost, then
/// restored, and the replayed log is the tree on disk.
#[test]
#[ignore = "nightly zero-loss tier (#277)"]
fn a_watched_root_deleted_and_recreated_is_logged_again() {
    use peekbuddy_core::event::{Kind, WatchState};

    let dir = TestDir::new("zero-loss-root").unwrap();
    let (data, root) = watched_tree(&dir);
    std::fs::create_dir_all(root.join("old")).unwrap();
    std::fs::write(root.join("old").join("a.txt"), b"x").unwrap();
    let mut engine = spawn(&data);
    let window = wait_for_window(&data, &mut engine.0);
    wait_until_settled(&data, Duration::from_secs(3));

    std::fs::remove_dir_all(&root).unwrap();
    std::thread::sleep(Duration::from_secs(2));
    std::fs::create_dir_all(root.join("new")).unwrap();
    std::thread::sleep(Duration::from_secs(3));
    for index in 0..50 {
        std::fs::write(root.join("new").join(format!("f{index}.txt")), b"x").unwrap();
    }
    wait_until_settled(&data, Duration::from_secs(5));
    quit(window, &mut engine.0);

    let states: Vec<WatchState> = all_rows(&data)
        .iter()
        .filter_map(|row| match row.kind {
            Kind::WatchStateChanged(state) => Some(state),
            _ => None,
        })
        .collect();
    assert!(states.contains(&WatchState::Lost), "{states:?}");
    assert!(states.contains(&WatchState::Restored), "{states:?}");
    let diff = tree_diff(&Run { data, root }, 20);
    assert_eq!(
        diff,
        Vec::<String>::new(),
        "the replayed log differs from the disk"
    );
}
