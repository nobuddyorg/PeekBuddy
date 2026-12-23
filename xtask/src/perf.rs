//! `cargo xtask perf`: end-to-end measurements of the real exe (#27).
//!
//! Every launch runs inside a job object that kills the whole process tree
//! when the job closes, in an isolated data directory. Numbers come from the
//! exe's own `--perf-probe` document (#24, #161), so the harness never sees
//! a different clock than the engine. Scenarios that need parts of the engine
//! that do not exist yet are reported as "not exercised" with the issue that
//! delivers them, never silently skipped.
//!
//! Gating follows F11: deterministic rows are strict; timing rows are
//! compared base against head in the same job (`--ab <base-exe>`: warn at
//! +15 %, fail at +50 %); resource rows are reported.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::budgets::{self, Budget};

/// `schemaVersion` of `perf-results.json`.
const SCHEMA_VERSION: u32 = 1;
/// Warn when head is this much slower than base.
const AB_WARN: f64 = 0.15;
/// Fail when head is this much slower than base.
const AB_FAIL: f64 = 0.50;
/// How many more sets of runs a failed startup A/B takes before it is judged
/// for good, on all of them together: the medians of ten runs of one exe
/// differed by up to 64 % on a hosted runner.
const AB_MORE_SETS: usize = 2;

const USAGE: &str = "usage: cargo xtask perf [--scenario startup|idle|memory|ingest|handles|viewer-memory|viewer-frames|endurance|many-dirs|viewer-live|high-rate|pr|all] \
[--exe path] [--runs n] [--warmup n] [--idle-secs n] [--profile name]... [--ab <base-exe>] \
[--expect-fail <row id>] [--out file]";

/// The churn profiles of the ingest scenario, in the order they run.
const INGEST_PROFILES: [&str; 3] = ["burst-100k", "sustained-20k", "latency-10k"];

/// What to measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scenario {
    Startup,
    Idle,
    Memory,
    /// The real exe under the churn profiles (#25, #269).
    Ingest,
    /// Pause and resume cycles over the pipe (#269).
    Handles,
    /// The viewer with a 1M-row and a 10M-row log (#347): minutes to build
    /// the stores, so only the nightly asks for it, never `all`.
    ViewerMemory,
    /// The viewer scrolled in a real window over a 1M-row log: frame times
    /// on this machine's GPU (#84). Minutes, so never part of `all`.
    ViewerFrames,
    /// The engine under a steady load for a long time: what grows. Never part
    /// of `all`; `PEEKBUDDY_PERF_SECONDS` says how long.
    Endurance,
    /// Two starts over `PEEKBUDDY_PERF_DIRS` watched directories. Minutes to
    /// build the tree, so never part of `all`.
    ManyDirs,
    /// The viewer in a real window on a log that grows and on one at rest: a
    /// GPU of this machine, and minutes, so never part of `all`.
    ViewerLive,
    /// The engine under 20,000 changes a second to open files.
    HighRate,
    /// What every pull request runs: startup and idle, in minutes (#27).
    Pr,
    All,
}

impl Scenario {
    fn includes_startup(self) -> bool {
        matches!(self, Self::Startup | Self::Pr | Self::All)
    }

    fn includes_idle(self) -> bool {
        matches!(self, Self::Idle | Self::Memory | Self::Pr | Self::All)
    }

    fn includes_ingest(self) -> bool {
        matches!(self, Self::Ingest | Self::All)
    }

    fn includes_handles(self) -> bool {
        matches!(self, Self::Handles | Self::All)
    }

    fn includes_viewer_memory(self) -> bool {
        matches!(self, Self::ViewerMemory)
    }

    fn includes_viewer_frames(self) -> bool {
        matches!(self, Self::ViewerFrames)
    }

    fn includes_endurance(self) -> bool {
        matches!(self, Self::Endurance)
    }

    fn includes_many_dirs(self) -> bool {
        matches!(self, Self::ManyDirs)
    }

    fn includes_viewer_live(self) -> bool {
        matches!(self, Self::ViewerLive)
    }

    fn includes_high_rate(self) -> bool {
        matches!(self, Self::HighRate)
    }
}

/// Parsed command line.
#[derive(Debug, Clone, PartialEq)]
struct Options {
    scenario: Scenario,
    exe: PathBuf,
    runs: usize,
    warmup: usize,
    idle_secs: u64,
    ab_base: Option<PathBuf>,
    /// Ingest profiles; the three named ones when empty.
    profiles: Vec<String>,
    /// The row that must fail: the self-check of the harness (#269) runs a
    /// build with a deliberate regression and passes only when this row fails.
    expect_fail: Option<String>,
    out: PathBuf,
}

/// The idle window unless `--idle-secs` says otherwise. Windows itself wakes a
/// process now and then: the traces of the nightly idle hours show it start
/// thread pool threads in the engine 91, 300 and 600 s after the start, for 2
/// to 6 switches each time. In a window of a minute one such event is over
/// the limit of 2 per minute; this one has room for two and still ends before
/// the event at 300 s.
const IDLE_SECS: u64 = 240;

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        scenario: Scenario::All,
        exe: PathBuf::from("target/release/peekbuddy.exe"),
        runs: 10,
        warmup: 3,
        idle_secs: IDLE_SECS,
        ab_base: None,
        profiles: Vec::new(),
        expect_fail: None,
        out: PathBuf::from("target/perf/perf-results.json"),
    };
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value\n{USAGE}"))
        };
        match flag.as_str() {
            "--scenario" => {
                options.scenario = match value("--scenario")?.as_str() {
                    "startup" => Scenario::Startup,
                    "idle" => Scenario::Idle,
                    "memory" => Scenario::Memory,
                    "ingest" => Scenario::Ingest,
                    "handles" => Scenario::Handles,
                    "viewer-memory" => Scenario::ViewerMemory,
                    "viewer-frames" => Scenario::ViewerFrames,
                    "endurance" => Scenario::Endurance,
                    "many-dirs" => Scenario::ManyDirs,
                    "viewer-live" => Scenario::ViewerLive,
                    "high-rate" => Scenario::HighRate,
                    "pr" => Scenario::Pr,
                    "all" => Scenario::All,
                    other => return Err(format!("unknown scenario {other}\n{USAGE}")),
                };
            }
            "--exe" => options.exe = PathBuf::from(value("--exe")?),
            "--runs" => options.runs = number(&value("--runs")?)?,
            "--warmup" => options.warmup = number(&value("--warmup")?)?,
            "--idle-secs" => options.idle_secs = number(&value("--idle-secs")?)?,
            "--ab" => options.ab_base = Some(PathBuf::from(value("--ab")?)),
            "--profile" => options.profiles.push(value("--profile")?),
            "--expect-fail" => options.expect_fail = Some(value("--expect-fail")?),
            "--out" => options.out = PathBuf::from(value("--out")?),
            other => return Err(format!("unknown option {other}\n{USAGE}")),
        }
    }
    if options.runs == 0 {
        return Err(format!("--runs must be at least 1\n{USAGE}"));
    }
    Ok(options)
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{text} is not a number\n{USAGE}"))
}

/// The numbers of one startup run, from the probe at "engine ready".
#[derive(Debug, Clone, Copy, PartialEq)]
struct Startup {
    ready_ms: f64,
    cpu_ms: f64,
    /// CPU cycles, which the A/B compares: the CPU time counts whole clock
    /// ticks of 15.6 ms, and a start takes four of them, so two runs of one
    /// exe differ by +50 % and more. `None` from an exe that does not report them.
    cycles: Option<f64>,
    disk_read_mb: f64,
    /// `WatcherArmed` milestones: [`WATCHES`] when the workload ran.
    armed: u64,
}

/// The numbers of one idle run, from the probe's two samples.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Idle {
    seconds: f64,
    cpu_percent: f64,
    wakes_per_min: Option<f64>,
    private_mb: f64,
    working_set_mb: f64,
    handles: f64,
}

fn field(value: &Value, path: &[&str]) -> Result<f64, String> {
    let mut current = value;
    for key in path {
        current = current
            .get(*key)
            .ok_or_else(|| format!("probe document has no {}", path.join(".")))?;
    }
    current
        .as_f64()
        .ok_or_else(|| format!("probe field {} is not a number", path.join(".")))
}

fn ready_us(probe: &Value) -> Result<f64, String> {
    probe
        .get("milestones")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row["name"] == "EngineReady"))
        .and_then(|row| row["firstUs"].as_f64())
        .ok_or_else(|| String::from("probe document has no EngineReady milestone"))
}

fn startup_from(probe: &Value) -> Result<Startup, String> {
    let start = ["samples", "start"];
    let ticks = field(probe, &[start[0], start[1], "kernelTicks"])?
        + field(probe, &[start[0], start[1], "userTicks"])?;
    Ok(Startup {
        ready_ms: ready_us(probe)? / 1_000.0,
        cpu_ms: ticks / 10_000.0,
        cycles: field(probe, &[start[0], start[1], "cycles"])
            .ok()
            .filter(|cycles| *cycles > 0.0),
        disk_read_mb: field(probe, &[start[0], start[1], "readBytes"])? / 1_000_000.0,
        armed: armed(probe),
    })
}

/// How many watchers the probe saw armed (the count of `WatcherArmed`).
fn armed(probe: &Value) -> u64 {
    probe
        .get("milestones")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row["name"] == "WatcherArmed"))
        .and_then(|row| row["count"].as_u64())
        .unwrap_or(0)
}

/// Refuses a run that did not arm the whole workload: its numbers would be
/// those of a smaller engine (#671).
fn check_armed(scenario: &str, armed: u64) -> Result<(), String> {
    if armed == WATCHES as u64 {
        Ok(())
    } else {
        Err(format!(
            "the {scenario} run armed {armed} of {WATCHES} watches: the numbers would not be \
             those of the budgeted workload"
        ))
    }
}

/// What an outside observer saw while the engine idled: seconds observed, CPU
/// ticks (100 ns) used and context switches, when the OS reports them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Observed {
    seconds: f64,
    cpu_ticks: f64,
    switches: Option<f64>,
}

/// Idle numbers: CPU and wakeups from the outside observation (the probe
/// reading its own counters would add its own wakeups), memory and handles
/// from the probe's closing sample.
fn idle_from(probe: &Value, seen: Observed) -> Result<Idle, String> {
    let sample = |name: &str| field(probe, &["samples", "end", name]);
    let seconds = seen.seconds;
    Ok(Idle {
        seconds,
        // 100 ns ticks over wall-clock seconds.
        cpu_percent: if seconds > 0.0 {
            seen.cpu_ticks / 10_000_000.0 / seconds * 100.0
        } else {
            0.0
        },
        wakes_per_min: seen
            .switches
            .filter(|_| seconds > 0.0)
            .map(|switches| switches / (seconds / 60.0)),
        private_mb: sample("privateBytes")? / 1_048_576.0,
        working_set_mb: sample("workingSet")? / 1_048_576.0,
        handles: sample("handles")?,
    })
}

/// Minimum, median and maximum of a series.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stats {
    min: f64,
    median: f64,
    max: f64,
}

fn stats(values: &[f64]) -> Option<Stats> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    let median = if sorted.len() % 2 == 1 {
        *sorted.get(middle)?
    } else {
        (sorted.get(middle.checked_sub(1)?)? + sorted.get(middle)?) / 2.0
    };
    Some(Stats {
        min: *sorted.first()?,
        median,
        max: *sorted.last()?,
    })
}

/// How a row came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Warn,
    Fail,
    /// Reported only: the row is not gated by this scenario.
    Report,
    /// The scenario cannot run yet; the reason is in the row.
    NotExercised,
}

impl Verdict {
    const fn name(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warn => "warn",
            Self::Fail => "fail",
            Self::Report => "report",
            Self::NotExercised => "not exercised",
        }
    }
}

/// One line of the result table.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    id: &'static str,
    value: Option<f64>,
    unit: String,
    limit: Option<f64>,
    verdict: Verdict,
    note: String,
}

fn budget<'a>(budgets: &'a [Budget], id: &str) -> Option<&'a Budget> {
    budgets.iter().find(|budget| budget.id == id)
}

/// Judges `value` against the budget row `id`. Deterministic rows are strict;
/// every other gate only reports an absolute number, because wall-clock
/// limits on shared runners are meaningless (F11): they are decided by A/B.
fn judge(budgets: &[Budget], id: &'static str, value: f64, note: &str) -> Row {
    let Some(row) = budget(budgets, id) else {
        return Row {
            id,
            value: Some(value),
            unit: String::new(),
            limit: None,
            verdict: Verdict::Fail,
            note: format!("no perf/budgets.toml row for {id}"),
        };
    };
    let within = row.limit.is_none_or(|limit| match row.bound.as_str() {
        "min" => value >= limit,
        _ => value <= limit,
    });
    let strict = row.gate == "pr-strict" || row.gate == "nightly-strict";
    let verdict = match (strict, within) {
        (true, true) => Verdict::Pass,
        (true, false) => Verdict::Fail,
        (false, _) => Verdict::Report,
    };
    let mut note = note.to_owned();
    if !strict && !within {
        let _ = write!(
            note,
            " (above the limit, which only strict rows enforce; timing rows are gated by A/B)"
        );
    }
    Row {
        id,
        value: Some(value),
        unit: row.unit.clone(),
        limit: row.limit,
        verdict,
        note,
    }
}

fn not_exercised(id: &'static str, why: &str) -> Row {
    Row {
        id,
        value: None,
        unit: String::new(),
        limit: None,
        verdict: Verdict::NotExercised,
        note: why.to_owned(),
    }
}

/// Compares head against base medians: warn at +15 %, fail at +50 %.
fn ab_verdict(base: f64, head: f64) -> Verdict {
    if base <= 0.0 {
        return Verdict::Report;
    }
    let change = head / base - 1.0;
    if change >= AB_FAIL {
        Verdict::Fail
    } else if change >= AB_WARN {
        Verdict::Warn
    } else {
        Verdict::Pass
    }
}

/// The A/B of the startup runs.
#[derive(Debug, Clone, PartialEq)]
struct StartupAb {
    ready: Verdict,
    cpu: Verdict,
    /// What the notes of the two rows say about the base.
    ready_note: String,
    cpu_note: String,
}

/// Compares the medians of the runs of head and base: the time to ready, and
/// the CPU cycles. A base of before the probe reported cycles is compared by
/// its time to ready only, and its CPU row says so.
fn startup_ab(head: &[Startup], base: &[Startup]) -> Result<StartupAb, String> {
    let ready = |runs: &[Startup]| {
        stats(&runs.iter().map(|run| run.ready_ms).collect::<Vec<_>>())
            .map(|stats| stats.median)
            .ok_or_else(|| String::from("the A/B has no runs"))
    };
    let cycles = |runs: &[Startup]| {
        let all: Option<Vec<f64>> = runs.iter().map(|run| run.cycles).collect();
        all.and_then(|cycles| stats(&cycles))
            .map(|stats| stats.median)
    };
    let (base_ready, head_ready) = (ready(base)?, ready(head)?);
    let head_cycles =
        cycles(head).ok_or_else(|| String::from("a run of the exe reported no CPU cycles"))?;
    let (cpu, cpu_note) = cycles(base).map_or_else(
        || {
            (
                Verdict::Report,
                String::from("; not compared: the base reports no CPU cycles"),
            )
        },
        |base_cycles| {
            (
                ab_verdict(base_cycles, head_cycles),
                format!(
                    "; A/B {:.1} M cycles, base {:.1} M",
                    head_cycles / 1_000_000.0,
                    base_cycles / 1_000_000.0
                ),
            )
        },
    );
    Ok(StartupAb {
        ready: ab_verdict(base_ready, head_ready),
        cpu,
        ready_note: format!("; A/B base {base_ready:.2} ms"),
        cpu_note,
    })
}

fn markdown(rows: &[Row]) -> String {
    let mut out = String::from(
        "| Budget row | Value | Limit | Verdict | Note |\n| --- | --- | --- | --- | --- |\n",
    );
    for row in rows {
        let value = row.value.map_or_else(
            || String::from("-"),
            |value| format!("{value:.2} {}", row.unit),
        );
        let limit = row.limit.map_or_else(
            || String::from("-"),
            |limit| format!("{limit} {}", row.unit),
        );
        let _ = writeln!(
            out,
            "| `{}` | {value} | {limit} | {} | {} |",
            row.id,
            row.verdict.name(),
            row.note
        );
    }
    out
}

fn rows_json(rows: &[Row]) -> Value {
    Value::Array(
        rows.iter()
            .map(|row| {
                serde_json::json!({
                    "id": row.id,
                    "value": row.value,
                    "unit": row.unit,
                    "limit": row.limit,
                    "verdict": row.verdict.name(),
                    "note": row.note,
                })
            })
            .collect(),
    )
}

/// What an outside observer saw of the engine while it idled.
#[derive(Debug, Clone)]
struct External {
    /// Seconds from the start of the engine to the first observation.
    opened: f64,
    /// Seconds between the two observations.
    seconds: f64,
    /// CPU time (user + kernel) used in between, 100 ns ticks.
    cpu_ticks: u64,
    /// The context switches in between of each thread alive at the second
    /// observation, when reported. A difference of two sums would
    /// take the count of a thread that ended off the others, enough to hide a
    /// timer.
    threads: Option<Vec<u32>>,
}

impl External {
    fn switches(&self) -> Option<u64> {
        self.threads
            .as_ref()
            .map(|threads| threads.iter().map(|count| u64::from(*count)).sum())
    }
}

/// How long the engine runs before the idle window opens, on top of
/// `--idle-secs`. "Ready" comes before the walks that record the watched
/// trees are done, and those run at background priority: 1.2 to 2.0 s on most
/// hosted runners, 4.2 to 12.4 s on the busy ones of three nights in December
/// 2026, whose hour then counted 266 to 922 switches of the start.
const fn settle_secs(idle_secs: u64) -> u64 {
    if idle_secs >= 600 { 120 } else { 30 }
}

/// How long before the idle window the last walk of the start must be over:
/// the writer commits what it found, and checkpoints a second later.
const START_MARGIN_SECS: f64 = 5.0;

/// Refuses an idle run whose start was not over [`START_MARGIN_SECS`] before
/// the window opened.
/// Walks after that are the engine's own and count as wakes.
fn check_started(probe: &Value, window_opened: f64) -> Result<(), String> {
    let (walks, last_us) = probe
        .get("milestones")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row["name"] == "ReconcileEnd"))
        .map_or((0, 0.0), |row| {
            (
                row["count"].as_u64().unwrap_or(0),
                row["lastUs"].as_f64().unwrap_or(0.0),
            )
        });
    let last = last_us / 1_000_000.0;
    let wanted = WATCHES as u64;
    if walks < wanted || (walks == wanted && last + START_MARGIN_SECS > window_opened) {
        return Err(format!(
            "the engine was still starting when the idle window opened after \
             {window_opened:.1} s: {walks} of {wanted} walks done, the last after {last:.1} s"
        ));
    }
    Ok(())
}

/// The watches the startup and idle scenarios run with: the "10 roots" of
/// the budget table (#671).
const WATCHES: usize = 10;
/// The notification buffer of each watch, in KiB: the engine's default,
/// written out so that what is subtracted is what was asked for.
const BUFFER_KIB: usize = 1024;
/// Folders in each watched tree.
const TREE_FOLDERS: usize = 10;
/// Files in each of those folders.
const TREE_FILES: usize = 10;

/// The workload column of the startup and idle rows: what `launch::seed`
/// writes. A test holds `perf/budgets.toml` to it, and the notes name it.
fn workload() -> String {
    format!(
        "{WATCHES} roots of {} entries each, one preset, one rule",
        TREE_FOLDERS * (TREE_FILES + 1)
    )
}

/// The notification buffers of the watches in MB (1,048,576 bytes), which
/// `engine.private_bytes.idle` excludes. The reader's spare buffer is not
/// counted, so it stays in the number.
fn buffers_mb() -> f64 {
    as_f64((WATCHES * BUFFER_KIB) as u64) / 1_024.0
}

/// The `settings.toml` of the startup and idle scenarios: [`WATCHES`]
/// recursive watches over `tree\w0`, `tree\w1`, ..., one embedded preset and
/// one rule, with the first-run screens done.
#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "the scenarios launch the exe on Windows only")
)]
fn workload_settings(tree: &Path) -> String {
    let mut text = String::from(
        "version = 1\n\n[general]\nfirst_run = false\n\n[filters]\npresets = [\"build-dirs\"]\n",
    );
    for index in 0..WATCHES {
        let path = tree.join(format!("w{index}"));
        let quoted = toml::Value::String(path.display().to_string()).to_string();
        let _ = write!(
            text,
            "\n[[watch]]\nid = \"w{index}\"\npath = {quoted}\nbuffer_kib = {BUFFER_KIB}\n"
        );
    }
    text.push_str("\n[[rule]]\nname = \"New logs\"\nglob = \"*.log\"\nkinds = [\"created\"]\n");
    text
}

/// Launching needs job objects and `NtQuerySystemInformation`: Windows only.
#[cfg(not(windows))]
mod launch {
    use serde_json::Value;

    use super::External;

    pub fn probe(_exe: &std::path::Path, _seconds: u64, _tag: &str) -> Result<Value, String> {
        Err(String::from("cargo xtask perf runs on Windows only"))
    }

    pub fn idle(
        _exe: &std::path::Path,
        _seconds: u64,
        _settle: u64,
    ) -> Result<(Value, External), String> {
        Err(String::from("cargo xtask perf runs on Windows only"))
    }

    pub fn driver(_exe: &std::path::Path, _test: &str, _profile: &str) -> Result<Value, String> {
        Err(String::from("cargo xtask perf runs on Windows only"))
    }
}

#[cfg(windows)]
mod launch {
    use std::os::windows::io::AsHandle as _;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use peekbuddy_win::job::Job;
    use peekbuddy_win::metrics::process_list::switches_since;
    use peekbuddy_win::metrics::{self, ContextSwitches};
    use serde_json::Value;

    use super::{External, TREE_FILES, TREE_FOLDERS, WATCHES};

    fn scratch(tag: &str) -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join(format!("pbperf-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        Ok(dir)
    }

    /// Writes the workload into `dir`: the watched trees under `tree` and
    /// `data\settings.toml` that watches them (#671).
    fn seed(dir: &Path) -> Result<(), String> {
        let io = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
        let tree = dir.join("tree");
        for watch in 0..WATCHES {
            for folder in 0..TREE_FOLDERS {
                let folder = tree.join(format!("w{watch}")).join(format!("d{folder}"));
                std::fs::create_dir_all(&folder).map_err(|error| io(&folder, error))?;
                for file in 0..TREE_FILES {
                    let file = folder.join(format!("f{file}.txt"));
                    std::fs::write(&file, b"peekbuddy").map_err(|error| io(&file, error))?;
                }
            }
        }
        // The long form of the path, without `\\?\`: the temp folder can be a
        // short 8.3 name, and the settings store a watch as written.
        let canonical = std::fs::canonicalize(&tree).map_err(|error| io(&tree, error))?;
        let shown = canonical.display().to_string();
        let tree = PathBuf::from(shown.strip_prefix(r"\\?\").unwrap_or(&shown));
        let data = dir.join("data");
        std::fs::create_dir_all(&data).map_err(|error| io(&data, error))?;
        let settings = data.join("settings.toml");
        std::fs::write(&settings, super::workload_settings(&tree))
            .map_err(|error| io(&settings, error))
    }

    /// Runs `exe --perf-probe seconds` in a job with its own data directory
    /// and returns the probe document. Nothing survives this function: the
    /// job kills the tree and the directory is removed.
    pub fn probe(exe: &Path, seconds: u64, tag: &str) -> Result<Value, String> {
        let dir = scratch(tag)?;
        let out = dir.join("probe.json");
        let result = seed(&dir).and_then(|()| launch(exe, seconds, &dir, &out, &mut |_| Ok(())));
        let _ = std::fs::remove_dir_all(&dir);
        result
    }

    /// Like [`probe`], and samples the engine from this process after
    /// `settle` seconds, which come on top of `seconds`, and again shortly before its exit timer fires, so the
    /// probe's own sampling and the teardown are not in the numbers.
    pub fn idle(exe: &Path, seconds: u64, settle: u64) -> Result<(Value, External), String> {
        let dir = scratch("idle")?;
        let out = dir.join("probe.json");
        let mut seen = None;
        let result = seed(&dir).and_then(|()| {
            launch(exe, seconds + settle, &dir, &out, &mut |pid| {
                let started = Instant::now();
                let tail = Duration::from_secs((seconds / 4).min(5));
                let process = metrics::open_process(pid).map_err(|error| error.to_string())?;
                let mut switches = ContextSwitches::new();
                std::thread::sleep(Duration::from_secs(settle));
                let first = (
                    Instant::now(),
                    metrics::cpu_times(process.as_handle()).map_err(|error| error.to_string())?,
                    switches.threads(pid),
                );
                std::thread::sleep(Duration::from_secs(seconds).saturating_sub(tail));
                let last = (
                    Instant::now(),
                    metrics::cpu_times(process.as_handle()).map_err(|error| error.to_string())?,
                    switches.threads(pid),
                );
                seen = Some(External {
                    opened: first.0.duration_since(started).as_secs_f64(),
                    seconds: last.0.duration_since(first.0).as_secs_f64(),
                    cpu_ticks: (last.1.user + last.1.kernel)
                        .saturating_sub(first.1.user + first.1.kernel),
                    threads: first.2.zip(last.2).map(|(a, b)| {
                        let since = switches_since(&a, &b);
                        since.iter().map(|thread| thread.switches).collect()
                    }),
                });
                Ok(())
            })
        });
        let _ = std::fs::remove_dir_all(&dir);
        let document = result?;
        let external = seen.ok_or_else(|| String::from("the engine was never observed"))?;
        Ok((document, external))
    }

    /// Runs one scenario of the driver test (`crates/peekbuddy/tests/perf_driver.rs`)
    /// against `exe` and returns the JSON it wrote. The driver runs in release
    /// mode, like the exe; it starts the engine itself, in its own job.
    pub fn driver(exe: &Path, test: &str, profile: &str) -> Result<Value, String> {
        let dir = scratch(test)?;
        let out = dir.join("driver.json");
        let absolute =
            std::fs::canonicalize(exe).map_err(|error| format!("{}: {error}", exe.display()))?;
        // A prebuilt driver (the `peekbuddy-perf-harness` artifact, #84) needs
        // no Rust toolchain; without one the test is built and run by cargo.
        let mut command = if let Some(driver) = std::env::var_os("PEEKBUDDY_PERF_DRIVER") {
            let mut command = Command::new(driver);
            command.args(["--ignored", "--exact", test]);
            command
        } else {
            let mut command = Command::new("cargo");
            command.args([
                "test",
                "--release",
                "--locked",
                "-p",
                "peekbuddy",
                "--test",
                "perf_driver",
                "--",
                "--ignored",
                "--exact",
                test,
            ]);
            command
        };
        let output = command
            .env("PEEKBUDDY_PERF_EXE", &absolute)
            .env("PEEKBUDDY_PERF_OUT", &out)
            .env("PEEKBUDDY_PERF_PROFILE", profile)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("cargo test: {error}"))?;
        let result = if output.status.success() {
            std::fs::read_to_string(&out)
                .map_err(|error| format!("driver output {}: {error}", out.display()))
                .and_then(|text| {
                    serde_json::from_str(&text).map_err(|error| format!("driver output: {error}"))
                })
        } else {
            let shown = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stderr),
                String::from_utf8_lossy(&output.stdout)
            );
            let tail: String = shown
                .chars()
                .rev()
                .take(3000)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            Err(format!(
                "the {test} driver failed ({}):\n{tail}",
                output.status
            ))
        };
        let _ = std::fs::remove_dir_all(&dir);
        result
    }

    fn launch(
        exe: &Path,
        seconds: u64,
        dir: &Path,
        out: &Path,
        observe: &mut dyn FnMut(u32) -> Result<(), String>,
    ) -> Result<Value, String> {
        let job = Job::new().map_err(|error| format!("job object: {error}"))?;
        let mut child = Command::new(exe)
            .args(["--perf-probe", &seconds.to_string(), "--perf-probe-out"])
            .arg(out)
            .arg("--data-dir")
            .arg(dir.join("data"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("{}: {error}", exe.display()))?;
        job.assign(child.as_handle())
            .map_err(|error| format!("assign to job: {error}"))?;
        observe(child.id())?;
        let deadline = Instant::now() + Duration::from_secs(seconds + 60);
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
                break status;
            }
            if Instant::now() > deadline {
                return Err(format!("{} did not exit in time", exe.display()));
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        if !status.success() {
            return Err(format!("{} exited with {status}", exe.display()));
        }
        let text = std::fs::read_to_string(out)
            .map_err(|error| format!("probe output {}: {error}", out.display()))?;
        serde_json::from_str(&text).map_err(|error| format!("probe output: {error}"))
    }
}

#[cfg(windows)]
fn runner_info() -> Value {
    use peekbuddy_win::osinfo;

    serde_json::json!({
        "label": std::env::var("PEEKBUDDY_RUNNER_LABEL")
            .or_else(|_| std::env::var("RUNNER_NAME"))
            .unwrap_or_else(|_| String::from("local")),
        "image": std::env::var("ImageVersion").ok(),
        "os": osinfo::os_build(),
        "ubr": osinfo::update_build_revision(),
        "vcpu": std::thread::available_parallelism().map(usize::from).ok(),
        "arch": if cfg!(target_arch = "aarch64") { "aarch64" } else { "x86_64" },
        "defenderRealtime": osinfo::defender_realtime_enabled(),
    })
}

/// Head runs, and base runs when there is a base exe. The two alternate, so
/// that a runner that is slow for a while (a cold file cache, a neighbour)
/// slows both the same way: with all head runs first, the same exe compared
/// with itself differed by 60 % on a hosted runner.
fn startup_runs(
    options: &Options,
    base: Option<&Path>,
    runs: usize,
) -> Result<(Vec<Startup>, Vec<Startup>), String> {
    let (mut head, mut base_runs) = (Vec::new(), Vec::new());
    for index in 0..options.warmup + runs {
        let probe = launch::probe(&options.exe, 0, &format!("h{index}"))?;
        let base_probe = base
            .map(|exe| launch::probe(exe, 0, &format!("b{index}")))
            .transpose()?;
        if index >= options.warmup {
            head.push(startup_from(&probe)?);
            if let Some(base_probe) = base_probe {
                base_runs.push(startup_from(&base_probe)?);
            }
        }
    }
    Ok((head, base_runs))
}

type Detail = serde_json::Map<String, Value>;

/// Converts tick and byte counts to `f64` for the report; a count above 2^52
/// loses its last digits, which is irrelevant for 100 ns ticks and bytes.
#[expect(
    clippy::cast_precision_loss,
    reason = "report numbers, not exact counts"
)]
const fn as_f64(count: u64) -> f64 {
    count as f64
}

fn measure_startup(
    options: &Options,
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let base_exe = options.ab_base.as_deref();
    let (mut head, mut base) = startup_runs(options, base_exe, options.runs)?;
    let mut ab = base_exe.map(|_| startup_ab(&head, &base)).transpose()?;
    if ab
        .as_ref()
        .is_some_and(|ab| ab.ready == Verdict::Fail || ab.cpu == Verdict::Fail)
    {
        let more = startup_runs(options, base_exe, options.runs * AB_MORE_SETS)?;
        head.extend(more.0);
        base.extend(more.1);
        ab = Some(startup_ab(&head, &base)?);
    }
    for run in &head {
        check_armed("startup", run.armed)?;
    }
    let ready = stats(&head.iter().map(|run| run.ready_ms).collect::<Vec<_>>());
    let cpu = stats(&head.iter().map(|run| run.cpu_ms).collect::<Vec<_>>());
    let disk = stats(&head.iter().map(|run| run.disk_read_mb).collect::<Vec<_>>());
    let note = format!(
        "median of {} warm runs of {}; ready = tray up and every watcher armed",
        head.len(),
        workload()
    );
    let mut ready_row = judge(
        budgets,
        "engine.ready.warm",
        ready.map_or(0.0, |s| s.median),
        &note,
    );
    let mut cpu_row = judge(
        budgets,
        "engine.startup.cpu",
        cpu.map_or(0.0, |s| s.median),
        &note,
    );
    if let Some(ab) = ab {
        ready_row.verdict = ab.ready;
        ready_row.note.push_str(&ab.ready_note);
        cpu_row.verdict = ab.cpu;
        cpu_row.note.push_str(&ab.cpu_note);
    }
    let cycles = |runs: &[Startup]| runs.iter().map(|run| run.cycles).collect::<Vec<_>>();
    let ready_all = |runs: &[Startup]| runs.iter().map(|run| run.ready_ms).collect::<Vec<_>>();
    rows.push(ready_row);
    rows.push(cpu_row);
    rows.push(judge(
        budgets,
        "engine.startup.disk_read",
        disk.map_or(0.0, |s| s.median),
        &note,
    ));
    detail.insert(
        String::from("startup"),
        serde_json::json!({
            "runs": head.len(),
            "watchersArmed": head.iter().map(|run| run.armed).collect::<Vec<_>>(),
            "readyMs": ready.map(|s| [s.min, s.median, s.max]),
            "cpuMs": cpu.map(|s| [s.min, s.median, s.max]),
            "diskReadMb": disk.map(|s| [s.min, s.median, s.max]),
            "cycles": cycles(&head),
            "baseCycles": cycles(&base),
            "readyMsRuns": ready_all(&head),
            "baseReadyMsRuns": ready_all(&base),
        }),
    );
    Ok(())
}

fn measure_idle(
    options: &Options,
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let (probe, external) = launch::idle(
        &options.exe,
        options.idle_secs,
        settle_secs(options.idle_secs),
    )?;
    let idle = idle_from(
        &probe,
        Observed {
            seconds: external.seconds,
            cpu_ticks: as_f64(external.cpu_ticks),
            switches: external.switches().map(as_f64),
        },
    )?;
    let watchers = armed(&probe);
    check_armed("idle", watchers)?;
    check_started(&probe, external.opened)?;
    let note = format!("{:.0} s idle, {}", idle.seconds, workload());
    rows.push(judge(budgets, "engine.idle.cpu", idle.cpu_percent, &note));
    match idle.wakes_per_min {
        Some(wakes) => rows.push(judge(budgets, "engine.idle.wakes", wakes, &note)),
        None => rows.push(not_exercised(
            "engine.idle.wakes",
            "the OS did not report context switches",
        )),
    }
    rows.push(judge(
        budgets,
        "engine.private_bytes.idle",
        idle.private_mb - buffers_mb(),
        &format!(
            "{note}; {:.2} MB less {:.0} MB of notification buffers",
            idle.private_mb,
            buffers_mb()
        ),
    ));
    detail.insert(
        String::from("idle"),
        serde_json::json!({
            "seconds": idle.seconds,
            "openedAfterSeconds": external.opened,
            "milestones": probe.get("milestones"),
            "watchersArmed": watchers,
            "threadSwitches": external.threads,
            "cpuPercent": idle.cpu_percent,
            "wakesPerMin": idle.wakes_per_min,
            "privateMb": idle.private_mb,
            "buffersMb": buffers_mb(),
            "workingSetMb": idle.working_set_mb,
            "handles": idle.handles,
        }),
    );
    Ok(())
}

/// A number of a driver document.
fn number_of(doc: &Value, key: &str) -> Result<f64, String> {
    doc.get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("the driver document has no number `{key}`"))
}

/// The rows one ingest document gives, and the undetected losses it counts
/// (an unfinished gap counts as one: a gap that never reconciled covers
/// nothing).
fn ingest_rows(budgets: &[Budget], doc: &Value, rows: &mut Vec<Row>) -> Result<f64, String> {
    let profile = doc
        .get("profile")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let exercised = doc
        .get("exercised")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let note = format!(
        "{profile}: {} ledger events in {:.1} s",
        number_of(doc, "ledgerEvents")?,
        number_of(doc, "churnSeconds")?
    );
    let rate = number_of(doc, "achievedPerSecond")?;
    match profile {
        // No rate row: no available machine drives 100k events/s, so the
        // burst profile gives the memory peak only (#497).
        "burst-100k" => rows.push(judge(
            budgets,
            "engine.private_bytes.burst",
            number_of(doc, "peakPrivateMb")?,
            &note,
        )),
        "sustained-20k" => {
            if exercised {
                rows.push(judge(budgets, "ingest.sustained", rate, &note));
            } else {
                rows.push(not_exercised(
                    "ingest.sustained",
                    &format!("the generator reached {rate} events/s, below the target ({note})"),
                ));
            }
        }
        "latency-10k" => {
            let samples = number_of(doc, "latencySamples")?;
            let note = format!("{note}; {samples} rows seen by a 5 ms poller of the log");
            rows.push(judge(
                budgets,
                "event.latency.p50",
                number_of(doc, "latencyP50Ms")?,
                &note,
            ));
            rows.push(judge(
                budgets,
                "event.latency.p99",
                number_of(doc, "latencyP99Ms")?,
                &note,
            ));
            // The fastest profile the hosted runners drive, so the nightly's
            // memory peak under load (#497).
            rows.push(judge(
                budgets,
                "engine.private_bytes.burst",
                number_of(doc, "peakPrivateMb")?,
                &note,
            ));
        }
        // The small profile of the harness self-check: no budget, only the
        // loss count below.
        "edge-mix" => {}
        other => return Err(format!("no rows are defined for the profile {other}")),
    }
    Ok(number_of(doc, "undetected")? + number_of(doc, "unfinishedGaps")?)
}

fn measure_ingest(
    options: &Options,
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let profiles: Vec<String> = if options.profiles.is_empty() {
        INGEST_PROFILES
            .iter()
            .map(|name| (*name).to_owned())
            .collect()
    } else {
        options.profiles.clone()
    };
    let mut lost = 0.0;
    let mut documents = Vec::new();
    for profile in &profiles {
        let doc = launch::driver(&options.exe, "ingest", profile)?;
        lost += ingest_rows(budgets, &doc, rows)?;
        documents.push(doc);
    }
    rows.push(judge(
        budgets,
        "ingest.undetected_loss",
        lost,
        &format!(
            "{} profiles, every operation logged or covered by a reconciled gap",
            profiles.len()
        ),
    ));
    // The slowest re-arm of the latency run, from the engine's log. Only a
    // run that reached its rate says anything about it.
    let rearm = documents
        .iter()
        .find(|doc| doc.get("profile").and_then(Value::as_str) == Some("latency-10k"))
        .and_then(|doc| doc.get("rearmMaxMs").and_then(Value::as_f64));
    match rearm {
        Some(ms) => rows.push(judge(
            budgets,
            "capture.rearm_latency",
            ms,
            "slowest dequeue to re-arm of the latency-10k run, from the engine's log",
        )),
        None => rows.push(not_exercised(
            "capture.rearm_latency",
            "no latency-10k run, or the engine wrote no re-arm line",
        )),
    }
    detail.insert(String::from("ingest"), Value::Array(documents));
    Ok(())
}

fn measure_handles(
    options: &Options,
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let doc = launch::driver(&options.exe, "handles", "")?;
    let delta = number_of(&doc, "delta")?;
    let after = doc
        .get("handlesAfterCycle")
        .map_or_else(String::new, Value::to_string);
    rows.push(judge(
        budgets,
        "engine.handles.stable",
        delta,
        &format!("pause and resume over the pipe, three cycles; handles after each: {after}"),
    ));
    detail.insert(String::from("handles"), doc);
    Ok(())
}

/// The log sizes of the private bytes run: the growth between them is the
/// budget.
const MEMORY_ROWS: [u64; 2] = [1_000_000, 10_000_000];

/// Day files of the log that is compared with the one of a single day: the
/// most the fixture makes.
const MEMORY_DAYS: u64 = 336;

/// Runs the `viewer_memory` bench (`benches/benches/viewer_memory.rs`) with
/// a store of `rows` rows in `days` day files under `dir` and returns the
/// JSON it wrote.
fn viewer_memory_run(rows: u64, days: u64, dir: &Path) -> Result<Value, String> {
    let out = dir.join(format!("viewer-memory-{rows}-{days}.json"));
    let output = std::process::Command::new("cargo")
        .args([
            "bench",
            "--locked",
            "-p",
            "benches",
            "--bench",
            "viewer_memory",
        ])
        .env("PEEKBUDDY_QUERY_ROWS", rows.to_string())
        .env("PEEKBUDDY_DAYS", days.to_string())
        .env(
            "PEEKBUDDY_QUERY_DIR",
            dir.join(format!("store-{rows}-{days}")),
        )
        .env("PEEKBUDDY_PERF_OUT", &out)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|error| format!("cargo bench: {error}"))?;
    if !output.status.success() {
        let shown = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        );
        let tail: String = shown
            .chars()
            .rev()
            .take(3000)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(format!(
            "the viewer_memory run with {rows} rows failed ({}):\n{tail}",
            output.status
        ));
    }
    let text = std::fs::read_to_string(&out)
        .map_err(|error| format!("viewer_memory output {}: {error}", out.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("viewer_memory output: {error}"))
}

/// The row of the growth of the viewer's private bytes from the small to
/// the large log, or from one day file to many. A bound that holds by construction (the screen and the
/// caches have fixed limits), so it fails the nightly outright.
fn viewer_memory_row(
    budgets: &[Budget],
    id: &'static str,
    small: &Value,
    large: &Value,
) -> Result<Row, String> {
    // With the view full in both: after the sweeps a slow machine holds a few
    // hundred rows and a fast one all, and the difference of that is not the
    // log's.
    let held = |doc: &Value| number_of(doc, "heldRowsFull");
    let (few, many) = (held(small)?, held(large)?);
    if few < 1.0 || (few - many).abs() > 0.5 {
        return Err(format!(
            "the view held {few:.0} rows of the small log and {many:.0} of the large one: their \
             memory cannot be compared"
        ));
    }
    let full = |doc: &Value| number_of(doc, "privateBytesFull").map(|bytes| bytes / 1_048_576.0);
    let (small_mb, large_mb) = (full(small)?, full(large)?);
    let after = |doc: &Value| number_of(doc, "privateBytesAfter").map(|bytes| bytes / 1_048_576.0);
    let note = format!(
        "{small_mb:.1} MB with {:.0} rows, {large_mb:.1} MB with {:.0} rows, {many:.0} rows of \
         {:.0}-unit paths held; after the sweeps {:.1} MB with {:.0} and {:.1} MB with {:.0} held; \
         {:.1} MB for {:.0} changes",
        number_of(small, "rows")?,
        number_of(large, "rows")?,
        number_of(large, "pathUnits")?,
        after(small)?,
        number_of(small, "heldRows")?,
        after(large)?,
        number_of(large, "heldRows")?,
        number_of(large, "changesBytes")? / 1_048_576.0,
        number_of(large, "changesLines")?,
    );
    Ok(judge(budgets, id, large_mb - small_mb, &note))
}

/// The rows of a high-rate run. What a second watcher was told and the engine
/// has no row for is lost without a trace, unless the engine has a gap for it;
/// a run that made less than half of the changes measured the generator.
fn high_rate_rows(budgets: &[Budget], doc: &Value) -> Result<Vec<Row>, String> {
    let number = |key: &str| number_of(doc, key);
    let (made, rows, gaps) = (
        number("changesPerSecond")?,
        number("rows")?,
        number("gaps")?,
    );
    let (missing, drain) = (number("missing")?, number("drainSeconds")?);
    let load = format!(
        "{:.0} changes, {made:.0} a second; {rows:.0} rows, {gaps:.0} gaps, {:.0} told to a \
         second watcher; done {drain:.1} s later",
        number("changes")?,
        number("told")?
    );
    if rows < 1.0 {
        return Err(format!("the high-rate run logged nothing: {load}"));
    }
    let mut out = vec![judge(
        budgets,
        "ingest.high_rate.undetected_loss",
        if gaps > 0.0 { 0.0 } else { missing },
        &load,
    )];
    if made < number("rate")? / 2.0 {
        let why = format!("the generator did not reach half of the rate: {load}");
        for id in ["ingest.high_rate.sustained", "ingest.high_rate.cpu"] {
            out.push(not_exercised(id, &why));
        }
    } else {
        // A rate that left a gap, or rows to catch up on for long, is not one
        // the engine sustains.
        let sustained = if gaps > 0.0 || drain > 5.0 { 0.0 } else { made };
        out.push(judge(
            budgets,
            "ingest.high_rate.sustained",
            sustained,
            &load,
        ));
        out.push(judge(
            budgets,
            "ingest.high_rate.cpu",
            number("cpuMs")? * 1_000.0 / rows,
            &load,
        ));
    }
    out.push(judge(
        budgets,
        "ingest.high_rate.private_bytes",
        number("peakMb")?,
        &load,
    ));
    Ok(out)
}

/// The rows of the viewer on a log that grows and on one at rest, and what
/// the engine used to record the first. A run that logged nothing is refused.
fn viewer_live_rows(budgets: &[Budget], live: &Value, rest: &Value) -> Result<Vec<Row>, String> {
    let (ops, rows) = (number_of(live, "operations")?, number_of(live, "rows")?);
    if ops < 1.0 || rows < ops / 2.0 {
        return Err(format!(
            "the live run logged {rows:.0} rows for {ops:.0} operations: the log did not grow"
        ));
    }
    let late = number_of(live, "viewerPrivateMbLate")?;
    let load = format!(
        "{ops:.0} operations in {:.0} s",
        number_of(live, "seconds")?
    );
    Ok(vec![
        judge(
            budgets,
            "viewer.live.cpu",
            number_of(live, "viewerCpuPercent")?,
            &load,
        ),
        judge(
            budgets,
            "viewer.live.private_bytes",
            late,
            &format!(
                "{load}; {:.1} MB before",
                number_of(live, "viewerPrivateMbEarly")?
            ),
        ),
        judge(
            budgets,
            "viewer.rest.cpu",
            number_of(rest, "viewerCpuPercent")?,
            "the same log, nothing happens",
        ),
        judge(
            budgets,
            "engine.live.cpu",
            number_of(live, "engineCpuPercent")?,
            &load,
        ),
    ])
}

/// The rows of a many-dirs run: what the engine holds once it is idle, less
/// the notification buffers of its roots, after the first start and after a
/// later one, and the CPU time the later start takes for one entry.
fn many_dirs_rows(budgets: &[Budget], doc: &Value) -> Result<Vec<Row>, String> {
    let part = |start: &str, key: &str| -> Result<f64, String> {
        number_of(doc.get(start).unwrap_or(&Value::Null), key)
            .map_err(|error| format!("{start}: {error}"))
    };
    let (dirs, buffers) = (number_of(doc, "dirs")?, number_of(doc, "buffersMb")?);
    let held = |start: &str| Ok::<_, String>(part(start, "idleMb")? - buffers);
    let said = |start: &str| -> Result<String, String> {
        Ok(format!(
            "{dirs:.0} directories; busy for {:.1} s, {:.0} ms user and {:.0} ms kernel, peak \
             {:.1} MB",
            part(start, "busySeconds")?,
            part(start, "userMs")?,
            part(start, "kernelMs")?,
            part(start, "peakMb")?
        ))
    };
    // A directory and its file are two entries.
    let cpu = (part("second", "userMs")? + part("second", "kernelMs")?) * 1_000.0 / (2.0 * dirs);
    Ok(vec![
        judge(
            budgets,
            "engine.many_dirs.first_start",
            held("first")?,
            &said("first")?,
        ),
        judge(
            budgets,
            "engine.many_dirs.later_start",
            held("second")?,
            &said("second")?,
        ),
        judge(
            budgets,
            "engine.many_dirs.cpu",
            cpu,
            &format!("of the second start, {}", said("second")?),
        ),
    ])
}

/// The rows of an endurance run: what grew between the first and the last
/// quarter after the warm-up. A run that logged less than half a row for each
/// operation measured an engine that did not work, and is refused.
fn endurance_rows(budgets: &[Budget], doc: &Value) -> Result<Vec<Row>, String> {
    let number = |key: &str| number_of(doc, key);
    let (seconds, ops, rows) = (number("seconds")?, number("operations")?, number("rows")?);
    if rows < ops / 2.0 {
        return Err(format!(
            "the endurance run logged {rows:.0} rows for {ops:.0} operations: the engine did not \
             see the load"
        ));
    }
    let between = |early: &str, late: &str| Ok::<_, String>((number(early)?, number(late)?));
    let (mb, mb_late) = between("privateMbEarly", "privateMbLate")?;
    let (handles, handles_late) = between("handlesEarly", "handlesLate")?;
    let (cpu, cpu_late) = between("cpuMsPer1000Early", "cpuMsPer1000Late")?;
    let load = format!("{ops:.0} operations in {seconds:.0} s");
    let growth = if cpu > 0.0 {
        (cpu_late / cpu - 1.0) * 100.0
    } else {
        0.0
    };
    Ok(vec![
        judge(
            budgets,
            "engine.endurance.private_bytes",
            mb_late - mb,
            &format!("{mb:.2} to {mb_late:.2} MB, {load}"),
        ),
        judge(
            budgets,
            "engine.endurance.handles",
            handles_late - handles,
            &format!("{handles:.0} to {handles_late:.0}, {load}"),
        ),
        judge(
            budgets,
            "engine.endurance.cpu",
            growth,
            &format!("{cpu:.0} to {cpu_late:.0} ms for 1,000 operations, {load}"),
        ),
    ])
}

fn measure_viewer_memory(
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("pbperf-{}-viewer-memory", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let result = (|| {
        let [small, large] = MEMORY_ROWS;
        let days = viewer_memory_run(small, MEMORY_DAYS, &dir)?;
        let small = viewer_memory_run(small, 1, &dir)?;
        let large = viewer_memory_run(large, 1, &dir)?;
        let judged = [
            viewer_memory_row(budgets, "viewer.private_bytes.growth", &small, &large)?,
            viewer_memory_row(budgets, "viewer.private_bytes.day_files", &small, &days)?,
        ];
        let doc = serde_json::json!({ "small": small, "large": large, "days": days });
        Ok::<_, String>((judged, doc))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    let (judged, doc) = result?;
    rows.extend(judged);
    detail.insert(String::from("viewerMemory"), doc);
    Ok(())
}

/// The frame-time rows (F9) from the viewer scroll probe: the gaps between
/// frames while the log of a million rows is wheeled up and down.
fn measure_viewer_frames(
    options: &Options,
    budgets: &[Budget],
    rows: &mut Vec<Row>,
    detail: &mut Detail,
) -> Result<(), String> {
    let doc = launch::driver(&options.exe, "viewer_frames", "")?;
    let scroll = doc
        .pointer("/probe/scroll")
        .ok_or_else(|| String::from("the viewer probe wrote no scroll section"))?;
    let frames = number_of(scroll, "frames")?;
    if frames < 100.0 {
        return Err(format!(
            "only {frames} frames were painted while scrolling; the window did not run"
        ));
    }
    let backend = doc
        .pointer("/probe/backend")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let note = format!(
        "{frames} frames in {} s over {} rows, backend {backend}",
        number_of(scroll, "seconds")?,
        number_of(&doc, "rows")?
    );
    // The frame time of the budget is the app's own work per frame; the gap
    // between frames also holds the wait for the display (vsync).
    let note = format!(
        "{note}; gap between frames p95 {:.1} ms (display-paced)",
        number_of(scroll, "frame_us_p95")? / 1000.0
    );
    for (id, key) in [
        ("viewer.frame.p95", "ui_us_p95"),
        ("viewer.frame.p99", "ui_us_p99"),
        ("viewer.frame.max", "ui_us_max"),
    ] {
        rows.push(judge(budgets, id, number_of(scroll, key)? / 1000.0, &note));
    }
    detail.insert(String::from("viewerFrames"), doc);
    Ok(())
}

fn measure(options: &Options) -> Result<(Vec<Row>, Value), String> {
    let budgets = budgets::load()?;
    let mut rows = Vec::new();
    let mut detail = Detail::new();
    if options.scenario.includes_startup() {
        measure_startup(options, &budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_idle() {
        measure_idle(options, &budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_handles() {
        measure_handles(options, &budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_ingest() {
        measure_ingest(options, &budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_viewer_memory() {
        measure_viewer_memory(&budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_viewer_frames() {
        measure_viewer_frames(options, &budgets, &mut rows, &mut detail)?;
    }
    if options.scenario.includes_endurance() {
        let doc = launch::driver(&options.exe, "endurance", "")?;
        rows.extend(endurance_rows(&budgets, &doc)?);
        detail.insert(String::from("endurance"), doc);
    }
    if options.scenario.includes_many_dirs() {
        let doc = launch::driver(&options.exe, "many_dirs", "")?;
        rows.extend(many_dirs_rows(&budgets, &doc)?);
        detail.insert(String::from("manyDirs"), doc);
    }
    if options.scenario.includes_viewer_live() {
        let live = launch::driver(&options.exe, "viewer_live", "200")?;
        let rest = launch::driver(&options.exe, "viewer_live", "0")?;
        rows.extend(viewer_live_rows(&budgets, &live, &rest)?);
        detail.insert(
            String::from("viewerLive"),
            serde_json::json!({ "live": live, "rest": rest }),
        );
    }
    if options.scenario.includes_high_rate() {
        let doc = launch::driver(&options.exe, "high_rate", "20000")?;
        rows.extend(high_rate_rows(&budgets, &doc)?);
        detail.insert(String::from("highRate"), doc);
    }
    Ok((rows, Value::Object(detail)))
}

#[cfg(not(windows))]
fn runner_info() -> Value {
    Value::Null
}

/// `cargo xtask perf`.
pub fn run(args: &[String]) -> Result<String, String> {
    let options = parse_args(args)?;
    // The viewer run builds its own bench binary; no exe is involved.
    if !options.scenario.includes_viewer_memory() && !options.exe.is_file() {
        return Err(format!(
            "{} does not exist; build it with cargo build --release first",
            options.exe.display()
        ));
    }
    let (rows, detail) = measure(&options)?;
    let document = serde_json::json!({
        "schemaVersion": SCHEMA_VERSION,
        "runner": runner_info(),
        "exe": options.exe.display().to_string(),
        "detail": detail,
        "rows": rows_json(&rows),
    });
    if let Some(parent) = options.out.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(
        &options.out,
        serde_json::to_string_pretty(&document).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("{}: {error}", options.out.display()))?;
    let table = markdown(&rows);
    if let Some(summary) = std::env::var_os("GITHUB_STEP_SUMMARY") {
        let _ = std::fs::OpenOptions::new()
            .append(true)
            .open(summary)
            .and_then(|mut file| {
                std::io::Write::write_all(&mut file, format!("### perf\n\n{table}\n").as_bytes())
            });
    }
    let failed: Vec<_> = rows
        .iter()
        .filter(|row| row.verdict == Verdict::Fail)
        .map(|row| row.id)
        .collect();
    if let Some(wanted) = &options.expect_fail {
        // The self-check: a build with a deliberate regression must fail
        // exactly the row that guards against it.
        return if failed.contains(&wanted.as_str()) {
            Ok(format!(
                "{table}\nperf: the row {wanted} failed, as it must for this build"
            ))
        } else {
            Err(format!(
                "{table}\nperf: the row {wanted} did not fail; the harness missed the regression (failed rows: {})",
                failed.join(", ")
            ))
        };
    }
    if failed.is_empty() {
        Ok(format!(
            "{table}\nperf: ok (results in {})",
            options.out.display()
        ))
    } else {
        Err(format!("{table}\nperf: failed rows: {}", failed.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        AB_FAIL, Observed, Scenario, Verdict, ab_verdict, idle_from, judge, markdown,
        not_exercised, parse_args, startup_from, stats,
    };
    use crate::budgets::Budget;

    fn probe() -> serde_json::Value {
        let sample = |at: u64, ticks: u64, switches: Option<u64>, reads: u64| {
            json!({
                "atUs": at, "privateBytes": 10_485_760, "workingSet": 20_971_520,
                "peakWorkingSet": 25_000_000, "pageFaults": 100,
                "kernelTicks": ticks, "userTicks": ticks, "cycles": ticks * 300, "handles": 90,
                "gdiObjects": 0, "userObjects": 0, "contextSwitches": switches,
                "readBytes": reads, "writeBytes": 0, "readOps": 0, "writeOps": 0
            })
        };
        json!({
            "milestones": [
                {"name": "ProcessStart", "firstUs": 200, "lastUs": 200, "count": 1},
                {"name": "WatcherArmed", "firstUs": 20_000, "lastUs": 24_000, "count": 10},
                {"name": "EngineReady", "firstUs": 25_000, "lastUs": 25_000, "count": 1}
            ],
            "samples": {
                "start": sample(30_000, 400_000, Some(100), 500_000),
                "end": sample(60_030_000, 1_000_000, Some(160), 700_000)
            }
        })
    }

    fn budgets() -> Vec<Budget> {
        let row = |id: &str, gate: &str, limit: f64| Budget {
            id: id.to_owned(),
            metric: String::new(),
            unit: String::from("per min"),
            bound: String::from(if id == "ingest.sustained" {
                "min"
            } else {
                "max"
            }),
            limit: Some(limit),
            class: String::new(),
            gate: gate.to_owned(),
            scenario: String::new(),
            status: String::from("provisional"),
            source: String::new(),
            workload: String::new(),
            how: String::new(),
            arch: Vec::new(),
            owner_pc: None,
        };
        vec![
            row("engine.idle.wakes", "pr-strict", 2.0),
            row("engine.ready.warm", "pr-ab", 100.0),
            row("ingest.sustained", "pr-ab", 20_000.0),
            row("ingest.undetected_loss", "pr-strict", 0.0),
            row("engine.private_bytes.burst", "nightly-trend", 40.0),
            row("event.latency.p50", "pr-ab", 10.0),
            row("event.latency.p99", "pr-ab", 50.0),
            row("engine.handles.stable", "pr-strict", 0.0),
        ]
    }

    #[test]
    fn startup_numbers_come_from_the_ready_sample() {
        let startup = startup_from(&probe()).unwrap();
        assert!((startup.ready_ms - 25.0).abs() < 1e-9);
        // (400000 + 400000) ticks of 100 ns = 80 ms.
        assert!((startup.cpu_ms - 80.0).abs() < 1e-9);
        assert!((startup.disk_read_mb - 0.5).abs() < 1e-9);
        assert_eq!(startup.armed, 10);
        assert!(startup_from(&json!({})).is_err());
    }

    /// #671: a run that armed fewer watches than the workload is refused, so
    /// a zero-watch engine can never pass for the budgeted one again.
    #[test]
    fn a_run_without_the_whole_workload_is_refused() {
        assert!(super::check_armed("idle", super::WATCHES as u64).is_ok());
        let refused = super::check_armed("idle", 0).unwrap_err();
        assert!(refused.contains("armed 0 of 10"), "{refused}");
        assert_eq!(super::armed(&json!({"milestones": []})), 0);
    }

    #[test]
    fn the_workload_settings_hold_ten_watches_a_preset_and_a_rule() {
        // A backslash and a quote must survive the TOML quoting.
        let tree = r#"C:\perf "x"\tree"#;
        let text = super::workload_settings(std::path::Path::new(tree));
        let doc: toml::Table = toml::from_str(&text).unwrap();
        let watches = doc["watch"].as_array().unwrap();
        assert_eq!(watches.len(), super::WATCHES);
        let path = watches[3]["path"].as_str().unwrap();
        assert!(path.starts_with(tree) && path.ends_with("w3"), "{path}");
        assert_eq!(watches[3]["id"].as_str(), Some("w3"));
        // What the idle row subtracts is what the watches ask for.
        let kib: i64 = watches
            .iter()
            .map(|watch| watch["buffer_kib"].as_integer().unwrap())
            .sum();
        assert_eq!(kib, 10_240);
        assert!((super::buffers_mb() - 10.0).abs() < 1e-9);
        assert_eq!(doc["rule"].as_array().unwrap().len(), 1);
        assert_eq!(doc["filters"]["presets"][0].as_str(), Some("build-dirs"));
        assert_eq!(doc["general"]["first_run"].as_bool(), Some(false));
    }

    /// The workload column of every startup and idle row says what the
    /// harness runs.
    #[test]
    fn the_budget_table_describes_the_workload_the_harness_runs() {
        let budgets = crate::budgets::parse(include_str!("../../perf/budgets.toml")).unwrap();
        let rows: Vec<_> = budgets
            .budget
            .iter()
            .filter(|row| row.scenario == "startup" || row.scenario == "idle")
            .collect();
        assert_eq!(rows.len(), 6);
        for row in rows {
            assert!(
                row.workload.starts_with(&super::workload()),
                "{}: {}",
                row.id,
                row.workload
            );
        }
    }

    #[test]
    fn idle_numbers_come_from_the_outside_observation() {
        let seen = Observed {
            seconds: 60.0,
            // 0.12 s of CPU in 100 ns ticks.
            cpu_ticks: 1_200_000.0,
            switches: Some(30.0),
        };
        let idle = idle_from(&probe(), seen).unwrap();
        assert!((idle.seconds - 60.0).abs() < 1e-9);
        // 0.12 s over 60 s = 0.2 %.
        assert!((idle.cpu_percent - 0.2).abs() < 1e-9);
        // 30 switches in 60 s = 30 per minute.
        assert!((idle.wakes_per_min.unwrap() - 30.0).abs() < 1e-9);
        // Memory and handles are the probe's closing sample.
        assert!((idle.private_mb - 10.0).abs() < 1e-9);
        assert!((idle.handles - 90.0).abs() < 1e-9);
    }

    #[test]
    fn an_idle_window_that_opened_during_the_start_is_refused() {
        let walks = |count: u64, last_us: u64| {
            json!({"milestones": [
                {"name": "WatcherArmed", "firstUs": 1, "lastUs": 2, "count": 10},
                {"name": "ReconcileEnd", "firstUs": 1, "lastUs": last_us, "count": count}
            ]})
        };
        assert!(super::check_started(&walks(10, 12_350_000), 30.0).is_ok());
        assert!(super::check_started(&walks(10, 25_000_000), 30.0).is_ok());
        let late = super::check_started(&walks(10, 25_100_000), 30.0).unwrap_err();
        assert!(
            late.contains("10 of 10 walks done, the last after 25.1 s"),
            "{late}"
        );
        assert!(super::check_started(&walks(9, 1_000_000), 30.0).is_err());
        assert!(super::check_started(&json!({}), 30.0).is_err());
        // A walk more than the start needs is the engine's own: it is counted.
        assert!(super::check_started(&walks(11, 50_000_000), 30.0).is_ok());
    }

    #[test]
    fn the_settle_time_grows_with_the_run() {
        assert_eq!(super::settle_secs(60), 30);
        assert_eq!(super::settle_secs(599), 30);
        assert_eq!(super::settle_secs(600), 120);
        assert_eq!(super::settle_secs(3_600), 120);
    }

    #[test]
    fn missing_context_switches_leave_wakes_unmeasured() {
        let seen = Observed {
            seconds: 60.0,
            cpu_ticks: 0.0,
            switches: None,
        };
        assert_eq!(idle_from(&probe(), seen).unwrap().wakes_per_min, None);
    }

    #[test]
    fn stats_of_odd_even_and_empty_series() {
        let odd = stats(&[3.0, 1.0, 2.0]).unwrap();
        assert_eq!((odd.min, odd.median, odd.max), (1.0, 2.0, 3.0));
        let even = stats(&[4.0, 1.0, 3.0, 2.0]).unwrap();
        assert_eq!(even.median, 2.5);
        assert_eq!(stats(&[]), None);
    }

    #[test]
    fn only_deterministic_rows_are_gated_on_absolute_numbers() {
        let rows = budgets();
        assert_eq!(
            judge(&rows, "engine.idle.wakes", 1.5, "").verdict,
            Verdict::Pass
        );
        assert_eq!(
            judge(&rows, "engine.idle.wakes", 3.0, "").verdict,
            Verdict::Fail
        );
        // A timing row above its limit is reported, not failed (F11).
        let timing = judge(&rows, "engine.ready.warm", 500.0, "");
        assert_eq!(timing.verdict, Verdict::Report);
        assert!(timing.note.contains("A/B"), "{}", timing.note);
        // A row missing from budgets.toml is an error, not a pass.
        assert_eq!(judge(&rows, "engine.nope", 1.0, "").verdict, Verdict::Fail);
    }

    #[test]
    fn ab_warns_at_fifteen_and_fails_at_fifty_percent() {
        assert_eq!(ab_verdict(100.0, 110.0), Verdict::Pass);
        assert_eq!(ab_verdict(100.0, 116.0), Verdict::Warn);
        assert_eq!(ab_verdict(100.0, 100.0 * (1.0 + AB_FAIL)), Verdict::Fail);
        assert_eq!(ab_verdict(100.0, 60.0), Verdict::Pass);
        assert_eq!(ab_verdict(0.0, 5.0), Verdict::Report);
    }

    /// Four clock ticks against six are +50 %, and are what the same exe gives
    /// on two sets of runs: the cycles decide.
    #[test]
    fn the_startup_ab_compares_cycles_not_clock_ticks() {
        let run = |ready_ms: f64, cpu_ms: f64, cycles: Option<f64>| super::Startup {
            ready_ms,
            cpu_ms,
            cycles,
            disk_read_mb: 0.0,
            armed: 10,
        };
        let base = [run(100.0, 62.5, Some(200e6)); 3];
        let same = super::startup_ab(&[run(110.0, 93.75, Some(210e6)); 3], &base).unwrap();
        assert_eq!((same.ready, same.cpu), (Verdict::Pass, Verdict::Pass));
        assert_eq!(same.cpu_note, "; A/B 210.0 M cycles, base 200.0 M");
        let slow = super::startup_ab(&[run(150.0, 62.5, Some(300e6)); 3], &base).unwrap();
        assert_eq!((slow.ready, slow.cpu), (Verdict::Fail, Verdict::Fail));
        // An older base has no cycles: its CPU row is not judged.
        let old = [run(60.0, 62.5, None); 3];
        let ab = super::startup_ab(&base, &old).unwrap();
        assert_eq!((ab.ready, ab.cpu), (Verdict::Fail, Verdict::Report));
        assert!(ab.cpu_note.contains("not compared"));
        assert!(super::startup_ab(&old, &base).is_err());
        assert!(super::startup_ab(&[], &base).is_err());
    }

    #[test]
    fn the_table_names_unexercised_rows_instead_of_hiding_them() {
        let text = markdown(&[
            judge(&budgets(), "engine.idle.wakes", 1.0, "ok"),
            not_exercised("ingest", "no capture backend yet (#45)"),
        ]);
        assert!(text.contains("| `engine.idle.wakes` | 1.00 per min | 2 per min | pass | ok |"));
        assert!(
            text.contains("| `ingest` | - | - | not exercised | no capture backend yet (#45) |")
        );
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_command_line_is_parsed_and_checked() {
        let options = parse_args(&args(&[
            "--scenario",
            "idle",
            "--runs",
            "5",
            "--idle-secs",
            "10",
        ]))
        .unwrap();
        assert_eq!(options.scenario, Scenario::Idle);
        assert_eq!((options.runs, options.idle_secs), (5, 10));
        assert!(parse_args(&args(&["--scenario", "nope"])).is_err());
        assert!(parse_args(&args(&["--runs", "0"])).is_err());
        assert!(parse_args(&args(&["--runs"])).is_err());
        assert!(parse_args(&args(&["--frobnicate"])).is_err());
    }

    fn ingest_doc(profile: &str, exercised: bool, undetected: u64, gaps: u64) -> serde_json::Value {
        json!({
            "scenario": "ingest", "profile": profile, "exercised": exercised,
            "ledgerEvents": 1_000_000, "achievedPerSecond": 120_000, "churnSeconds": 8.5,
            "undetected": undetected, "unfinishedGaps": gaps, "peakPrivateMb": 31.5,
            "latencyP50Ms": 4.0, "latencyP99Ms": 60.0, "latencySamples": 300_000
        })
    }

    #[test]
    fn a_burst_document_gives_the_memory_row_and_counts_losses() {
        let mut rows = Vec::new();
        let lost = super::ingest_rows(&budgets(), &ingest_doc("burst-100k", true, 0, 0), &mut rows)
            .unwrap();
        assert!((lost - 0.0).abs() < f64::EPSILON);
        let ids: Vec<&str> = rows.iter().map(|row| row.id).collect();
        assert_eq!(ids, ["engine.private_bytes.burst"]);
        assert_eq!(rows[0].value, Some(31.5));
    }

    #[test]
    fn a_sustained_run_that_reached_its_rate_is_judged() {
        let mut rows = Vec::new();
        super::ingest_rows(
            &budgets(),
            &ingest_doc("sustained-20k", true, 0, 0),
            &mut rows,
        )
        .unwrap();
        // 120,000 events/s against a minimum of 20,000: within, and only
        // reported (the gate is the A/B).
        assert_eq!(rows[0].id, "ingest.sustained");
        assert_eq!(rows[0].verdict, Verdict::Report);
        assert_eq!(rows[0].value, Some(120_000.0));
    }

    #[test]
    fn a_generator_that_was_too_slow_says_not_exercised() {
        let mut rows = Vec::new();
        super::ingest_rows(
            &budgets(),
            &ingest_doc("sustained-20k", false, 0, 0),
            &mut rows,
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "ingest.sustained");
        assert_eq!(rows[0].verdict, Verdict::NotExercised);
    }

    #[test]
    fn a_latency_document_gives_both_percentiles_and_the_memory_peak() {
        let mut rows = Vec::new();
        super::ingest_rows(
            &budgets(),
            &ingest_doc("latency-10k", true, 0, 0),
            &mut rows,
        )
        .unwrap();
        let ids: Vec<&str> = rows.iter().map(|row| row.id).collect();
        assert_eq!(
            ids,
            [
                "event.latency.p50",
                "event.latency.p99",
                "engine.private_bytes.burst"
            ]
        );
    }

    #[test]
    fn losses_and_unfinished_gaps_are_both_losses() {
        let mut rows = Vec::new();
        let lost = super::ingest_rows(&budgets(), &ingest_doc("burst-100k", true, 3, 2), &mut rows)
            .unwrap();
        assert!((lost - 5.0).abs() < f64::EPSILON);
        // Strict: the row the sum is judged by fails at the first loss.
        let row = judge(&budgets(), "ingest.undetected_loss", lost, "n");
        assert_eq!(row.verdict, Verdict::Fail);
    }

    #[test]
    fn an_unknown_profile_has_no_rows() {
        let mut rows = Vec::new();
        assert!(
            super::ingest_rows(&budgets(), &ingest_doc("nope", true, 0, 0), &mut rows).is_err()
        );
    }

    #[test]
    fn the_growth_between_the_two_logs_is_judged_strictly() {
        const GROWTH: &str = "viewer.private_bytes.growth";
        let rows = vec![{
            let mut row = budgets().remove(0);
            "viewer.private_bytes.growth".clone_into(&mut row.id);
            row.gate = String::from("nightly-strict");
            row.limit = Some(5.0);
            row
        }];
        let doc = |rows: u64, after: u64| json!({ "rows": rows, "privateBytesAfter": after, "heldRows": 900, "privateBytesFull": after, "heldRowsFull": 12800, "pathUnits": 150, "changesBytes": 1, "changesLines": 1 });
        let mb = 1_048_576;
        let small = doc(1_000_000, 100 * mb);
        let within =
            super::viewer_memory_row(&rows, GROWTH, &small, &doc(10_000_000, 104 * mb)).unwrap();
        assert_eq!(within.verdict, Verdict::Pass);
        assert!((within.value.unwrap() - 4.0).abs() < 1e-9);
        let over =
            super::viewer_memory_row(&rows, GROWTH, &small, &doc(10_000_000, 106 * mb)).unwrap();
        assert_eq!(over.verdict, Verdict::Fail);
        // A smaller second log is no growth.
        let less =
            super::viewer_memory_row(&rows, GROWTH, &small, &doc(10_000_000, 90 * mb)).unwrap();
        assert_eq!(less.verdict, Verdict::Pass);
        // A document without the number is an error, not a pass.
        assert!(super::viewer_memory_row(&rows, GROWTH, &small, &json!({})).is_err());
        // Two states that do not compare are an error too.
        let mut fewer = doc(10_000_000, 101 * mb);
        fewer["heldRowsFull"] = json!(937);
        let refused = super::viewer_memory_row(&rows, GROWTH, &small, &fewer).unwrap_err();
        assert!(refused.contains("cannot be compared"), "{refused}");
        // What was held after the sweeps does not count.
        let mut swept = doc(10_000_000, 101 * mb);
        swept["privateBytesAfter"] = json!(500 * mb);
        let full = super::viewer_memory_row(&rows, GROWTH, &small, &swept).unwrap();
        assert!((full.value.unwrap() - 1.0).abs() < 1e-9);
    }

    /// What grows fails, what levels off passes, and an engine that logged
    /// nothing is refused.
    #[test]
    fn an_endurance_run_is_judged_by_what_grew() {
        use Verdict::{Fail, Pass, Report};

        let budgets = crate::budgets::parse(include_str!("../../perf/budgets.toml"))
            .unwrap()
            .budget;
        let doc = |late_mb: f64, late_handles: u64, rows: u64| {
            json!({
                "seconds": 3_000, "operations": 1_000, "rows": rows,
                "privateMbEarly": 9.0, "privateMbLate": late_mb,
                "handlesEarly": 237, "handlesLate": late_handles,
                "cpuMsPer1000Early": 800.0, "cpuMsPer1000Late": 880.0,
            })
        };
        let verdicts = |doc: &serde_json::Value| -> Vec<Verdict> {
            super::endurance_rows(&budgets, doc)
                .unwrap()
                .iter()
                .map(|row| row.verdict)
                .collect()
        };
        assert_eq!(verdicts(&doc(9.1, 237, 1_000)), [Pass, Pass, Report]);
        assert_eq!(verdicts(&doc(10.5, 237, 1_000)), [Fail, Pass, Report]);
        assert_eq!(verdicts(&doc(9.1, 241, 1_000)), [Pass, Fail, Report]);
        // Less is no growth.
        assert_eq!(verdicts(&doc(8.0, 230, 1_000)), [Pass, Pass, Report]);
        let cpu = &super::endurance_rows(&budgets, &doc(9.1, 237, 1_000)).unwrap()[2];
        assert!((cpu.value.unwrap() - 10.0).abs() < 1e-9);
        let idle = super::endurance_rows(&budgets, &doc(9.1, 237, 499));
        assert!(idle.unwrap_err().contains("did not see the load"));
        assert!(super::endurance_rows(&budgets, &json!({})).is_err());
        let options = parse_args(&args(&["--scenario", "endurance"])).unwrap();
        assert!(options.scenario.includes_endurance() && !Scenario::All.includes_endurance());
    }

    #[test]
    fn a_high_rate_run_is_judged_by_what_a_second_watcher_was_told() {
        use Verdict::{Fail, NotExercised, Pass, Report};

        let budgets = crate::budgets::parse(include_str!("../../perf/budgets.toml"))
            .unwrap()
            .budget;
        let doc = |made: f64, missing: u64, gaps: u64, drain: f64| {
            json!({
                "rate": 20_000, "changes": 300_000, "changesPerSecond": made,
                "rows": 300_000, "told": 300_000, "missing": missing, "gaps": gaps,
                "drainSeconds": drain, "cpuMs": 12_000.0, "peakMb": 16.2,
            })
        };
        let judged = |doc: &serde_json::Value| super::high_rate_rows(&budgets, doc).unwrap();
        let verdicts = |doc: &serde_json::Value| -> Vec<Verdict> {
            judged(doc).iter().map(|row| row.verdict).collect()
        };
        let good = doc(19_950.0, 0, 0, 0.3);
        assert_eq!(verdicts(&good), [Pass, Report, Report, Report]);
        let values: Vec<f64> = judged(&good).iter().map(|row| row.value.unwrap()).collect();
        assert_eq!(values, [0.0, 19_950.0, 40.0, 16.2]);
        // One row that only the other watcher knows of; with a gap it is known.
        assert_eq!(verdicts(&doc(19_950.0, 1, 0, 0.3))[0], Fail);
        let gap = judged(&doc(19_950.0, 1, 1, 0.3));
        assert_eq!(gap[0].verdict, Pass);
        assert!(gap[1].value.unwrap() < 1.0);
        // Rows that come long after the changes are not a sustained rate.
        assert!(judged(&doc(19_950.0, 0, 0, 5.1))[1].value.unwrap() < 1.0);
        // A slow generator says nothing about the rate.
        assert_eq!(
            verdicts(&doc(9_999.0, 0, 0, 0.3)),
            [Pass, NotExercised, NotExercised, Report]
        );
        let mut nothing = good;
        nothing["rows"] = json!(0);
        assert!(super::high_rate_rows(&budgets, &nothing).is_err());
        let options = parse_args(&args(&["--scenario", "high-rate"])).unwrap();
        assert!(options.scenario.includes_high_rate() && !Scenario::All.includes_high_rate());
    }

    #[test]
    fn a_live_run_has_to_have_grown_its_log() {
        let budgets = crate::budgets::parse(include_str!("../../perf/budgets.toml"))
            .unwrap()
            .budget;
        let doc = |ops: u64, rows: u64, cpu: f64| {
            json!({
                "operations": ops, "rows": rows, "seconds": 60,
                "viewerCpuPercent": cpu, "engineCpuPercent": 6.0,
                "viewerPrivateMbEarly": 52.0, "viewerPrivateMbLate": 58.0,
            })
        };
        let rest = doc(0, 2, 1.0);
        let rows = super::viewer_live_rows(&budgets, &doc(9_000, 10_000, 8.0), &rest).unwrap();
        let values: Vec<f64> = rows.iter().map(|row| row.value.unwrap()).collect();
        assert_eq!(values, [8.0, 58.0, 1.0, 6.0]);
        assert!(
            rows.iter()
                .all(|row| row.verdict == Verdict::Report && row.limit.is_some())
        );
        for (ops, logged) in [(0, 0), (9_000, 4_000)] {
            let refused = super::viewer_live_rows(&budgets, &doc(ops, logged, 8.0), &rest);
            assert!(refused.unwrap_err().contains("did not grow"));
        }
        let options = parse_args(&args(&["--scenario", "viewer-live"])).unwrap();
        assert!(options.scenario.includes_viewer_live() && !Scenario::All.includes_viewer_live());
    }

    #[test]
    fn a_many_dirs_run_is_judged_without_its_buffers() {
        let budgets = crate::budgets::parse(include_str!("../../perf/budgets.toml"))
            .unwrap()
            .budget;
        let start = |idle: f64| {
            json!({
                "idleMb": idle, "peakMb": 30.0, "busySeconds": 12.5,
                "userMs": 4_000.0, "kernelMs": 8_000.0,
            })
        };
        let doc = |first: f64, second: f64| {
            json!({
                "dirs": 100_000, "buffersMb": 10,
                "first": start(first), "second": start(second),
            })
        };
        let rows = super::many_dirs_rows(&budgets, &doc(26.5, 18.4)).unwrap();
        let verdicts: Vec<_> = rows.iter().map(|row| row.verdict).collect();
        assert_eq!(verdicts, [Verdict::Pass, Verdict::Pass, Verdict::Report]);
        let value = |at: usize| rows[at].value.unwrap();
        assert!((value(0) - 16.5).abs() < 1e-9 && (value(1) - 8.4).abs() < 1e-9);
        // 12 s for 200,000 entries.
        assert!((value(2) - 60.0).abs() < 1e-9);
        let more = super::many_dirs_rows(&budgets, &doc(60.0, 60.0)).unwrap();
        assert_eq!(more[0].verdict, Verdict::Fail);
        assert_eq!(more[1].verdict, Verdict::Fail);
        assert!(super::many_dirs_rows(&budgets, &json!({"dirs": 1, "buffersMb": 10})).is_err());
        let options = parse_args(&args(&["--scenario", "many-dirs"])).unwrap();
        assert!(options.scenario.includes_many_dirs() && !Scenario::All.includes_many_dirs());
    }

    #[test]
    fn the_new_scenarios_and_flags_parse() {
        let options = parse_args(&args(&[
            "--scenario",
            "ingest",
            "--profile",
            "burst-100k",
            "--profile",
            "latency-10k",
            "--expect-fail",
            "ingest.undetected_loss",
        ]))
        .unwrap();
        assert_eq!(options.scenario, Scenario::Ingest);
        assert_eq!(options.profiles, ["burst-100k", "latency-10k"]);
        assert_eq!(
            options.expect_fail.as_deref(),
            Some("ingest.undetected_loss")
        );
        assert!(Scenario::All.includes_ingest() && Scenario::All.includes_handles());
        assert!(!Scenario::Idle.includes_ingest() && !Scenario::Startup.includes_handles());
        assert_eq!(
            parse_args(&args(&["--scenario", "handles"]))
                .unwrap()
                .scenario,
            Scenario::Handles
        );
    }
}
