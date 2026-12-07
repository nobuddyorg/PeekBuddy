//! `peekbuddy.exe`: one exe with two roles (ADR 0001).
//!
//! Without arguments it runs the engine; with `--viewer` it runs the viewer.
//! The exe uses the GUI subsystem: it attaches to the console it was started
//! from to print a refused command line (exit code 2), `--help` and
//! `--version`.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

#[cfg(not(windows))]
use std::path::PathBuf;
use std::process::ExitCode;

use std::sync::Arc;

use peekbuddy_core::perf::MilestoneTable;
use peekbuddy_engine::Provider;
use peekbuddy_engine::diagnostics::Facts;

mod cli;
#[cfg(feature = "profile-tracy")]
mod tracy;

/// mimalloc instead of the system allocator (#268). Off by default: the system
/// allocator stays unless the comparison of the `allocator` workflow says
/// otherwise. The Tracy allocation profile (`profile-tracy-alloc`) sets its own
/// global allocator and wins when both features are on (`--all-features`).
#[cfg(all(feature = "mimalloc", not(feature = "profile-tracy-alloc")))]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// With both features the Tracy allocator is the global one and mimalloc is
/// not used; the import keeps the unused-dependency lint quiet.
#[cfg(all(feature = "mimalloc", feature = "profile-tracy-alloc"))]
use mimalloc as _;

use cli::{Invocation, Role};

/// Mutex of the viewer role; the engine's is in `peekbuddy_engine`.
#[cfg(windows)]
const VIEWER_MUTEX: &str = r"Local\PeekBuddy.{5e7d2b90-3a14-4c68-8f0b-d1a9c6e4f723}";

/// The event a second viewer launch raises to bring the first one forward.
#[cfg(windows)]
const VIEWER_EVENT: &str = r"Local\PeekBuddy.Viewer.Show.{5e7d2b90-3a14-4c68-8f0b-d1a9c6e4f723}";

/// Records `ProcessStart` for `role` (F7: measured from process creation).
#[cfg(windows)]
fn process_start(role: &Role, table: &MilestoneTable) {
    use peekbuddy_core::perf::{Milestone, Role as PerfRole};
    use peekbuddy_win::perf::{record, since_process_create_us};

    let role = match role {
        Role::Engine
        | Role::Diagnostics
        | Role::Ping
        | Role::Help
        | Role::Version
        | Role::Control(_)
        | Role::Export(_) => PerfRole::Engine,
        Role::Viewer => PerfRole::Viewer,
    };
    record(
        table,
        Milestone::ProcessStart,
        role,
        since_process_create_us(),
    );
}

#[cfg(not(windows))]
fn process_start(_role: &Role, _table: &MilestoneTable) {}

/// Runs the viewer unless another viewer already runs in this session; that
/// one is asked to come to the front instead.
///
/// With `--data-dir` (tests, the perf harness) the viewer belongs to the
/// isolated engine of that directory: its pipe, mutex and event carry the
/// same hash, so it never meets a real viewer.
#[cfg(windows)]
fn run_viewer(invocation: &Invocation, table: &Arc<MilestoneTable>) -> std::io::Result<()> {
    use peekbuddy_engine::{datadir, ipc_server};
    use peekbuddy_win::single_instance::SingleInstance;

    let exe = std::env::current_exe()?;
    let (root, pipe_name, engine_args, suffix, title) = match invocation.engine.data_dir.as_deref()
    {
        Some(dir) => {
            let hash = peekbuddy_win::pipe::stable_hash(&dir.to_string_lossy().to_lowercase());
            (
                dir.to_path_buf(),
                ipc_server::pipe_name(Some(dir))?,
                vec!["--headless".into(), "--data-dir".into(), dir.into()],
                format!(".{hash:016x}"),
                peekbuddy_viewer::isolated_title(hash),
            )
        }
        None => (
            datadir::locate(&exe)?.0,
            ipc_server::pipe_name(None)?,
            Vec::new(),
            String::new(),
            String::from("PeekBuddy"),
        ),
    };
    let show_event = format!("{VIEWER_EVENT}{suffix}");
    let tab = invocation
        .viewer_tab
        .as_deref()
        .and_then(peekbuddy_viewer::watches::Tab::from_name);
    let Some(_instance) = SingleInstance::acquire(&format!("{VIEWER_MUTEX}{suffix}"))? else {
        // A viewer is open: let it take the foreground, then leave. Failing
        // to reach it is not worth an error; the user clicked twice.
        peekbuddy_win::chrome::allow_any_foreground();
        let event = if tab == Some(peekbuddy_viewer::watches::Tab::Settings) {
            peekbuddy_viewer::settings_event(&show_event)
        } else {
            show_event
        };
        let _ = peekbuddy_win::signal::Signal::open(&event).and_then(|event| event.raise());
        return Ok(());
    };
    peekbuddy_viewer::run(peekbuddy_viewer::Options {
        segments: root.join("segments"),
        data_dir: root,
        pipe_name,
        exe,
        engine_args,
        show_event,
        tab,
        title,
        table: Arc::clone(table),
        probe: invocation.viewer_probe.clone(),
        about: about(),
    })
}

#[cfg(not(windows))]
fn run_viewer(invocation: &Invocation, table: &Arc<MilestoneTable>) -> std::io::Result<()> {
    peekbuddy_viewer::run(peekbuddy_viewer::Options {
        data_dir: PathBuf::new(),
        segments: PathBuf::new(),
        pipe_name: String::new(),
        exe: PathBuf::new(),
        engine_args: Vec::new(),
        show_event: String::new(),
        tab: None,
        title: String::new(),
        table: Arc::clone(table),
        probe: invocation.viewer_probe.clone(),
        about: about(),
    })
}

/// What the About section of the viewer shows.
fn about() -> peekbuddy_viewer::settings_ui::About {
    let facts = facts();
    peekbuddy_viewer::settings_ui::About {
        version: facts.version,
        git_sha: facts.git_sha,
        target: String::from(if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        }),
        adapter: None,
    }
}

/// What the build script recorded: version, git SHA, compiler, key
/// dependency versions.
fn facts() -> Facts {
    Facts {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        git_sha: option_env!("PEEKBUDDY_GIT_SHA")
            .unwrap_or("unknown")
            .to_owned(),
        rustc: option_env!("PEEKBUDDY_RUSTC")
            .unwrap_or("unknown")
            .to_owned(),
        dependencies: Facts::parse_dependencies(option_env!("PEEKBUDDY_DEPS").unwrap_or("")),
    }
}

/// Prints the diagnostics text to standard output.
#[cfg(windows)]
fn run_diagnostics(full: bool, data_dir: Option<&std::path::Path>) -> std::io::Result<()> {
    use std::io::Write as _;

    peekbuddy_win::console::attach_output();
    let text = peekbuddy_engine::diag_collect::collect(facts(), full, data_dir).render();
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}

#[cfg(not(windows))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature of the Windows function"
)]
fn run_diagnostics(_full: bool, _data_dir: Option<&std::path::Path>) -> std::io::Result<()> {
    Ok(())
}

/// Connects to the engine pipe: the exit code is 0 or the Windows error.
#[cfg(windows)]
fn run_ping(options: &peekbuddy_engine::Options) -> std::io::Result<()> {
    let name = peekbuddy_engine::ipc_server::pipe_name(options.data_dir.as_deref())?;
    peekbuddy_engine::ipc_server::ping(&name, &std::env::current_exe()?)
}

#[cfg(not(windows))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature of the Windows function"
)]
fn run_ping(_options: &peekbuddy_engine::Options) -> std::io::Result<()> {
    Ok(())
}

/// Sends an engine command and prints the engine's answer (#649). A command
/// the engine refuses is an `InvalidInput` error, exit code 2.
#[cfg(windows)]
fn run_control(control: &cli::Control, options: &peekbuddy_engine::Options) -> std::io::Result<()> {
    use peekbuddy_core::ipc::{Command, Message};

    let message = match control {
        cli::Control::Mark(name) => Message::Command(Command::MarkNow { name: name.clone() }),
        cli::Control::Pause(None) => Message::Command(Command::PauseAll),
        cli::Control::Resume(None) => Message::Command(Command::ResumeAll),
        cli::Control::Pause(Some(id)) => Message::Command(Command::SetWatchPaused {
            id: id.clone(),
            paused: true,
        }),
        cli::Control::Resume(Some(id)) => Message::Command(Command::SetWatchPaused {
            id: id.clone(),
            paused: false,
        }),
        cli::Control::Quit => Message::Shutdown,
    };
    let name = peekbuddy_engine::ipc_server::pipe_name(options.data_dir.as_deref())?;
    let (ok, answer) =
        peekbuddy_engine::ipc_server::command_of(&name, &std::env::current_exe()?, &message)?;
    print(&format!("{answer}\n"))?;
    if ok {
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            answer,
        ))
    }
}

#[cfg(not(windows))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature of the Windows function"
)]
fn run_control(
    _control: &cli::Control,
    _options: &peekbuddy_engine::Options,
) -> std::io::Result<()> {
    Ok(())
}

/// Writes the rows of a filter to a file without a window or an engine
/// (#649): the same rows and bytes as the viewer's export of that filter. A
/// filter that does not parse is an `InvalidInput` error, exit code 2.
fn run_export(args: &cli::ExportArgs, data_dir: Option<&std::path::Path>) -> std::io::Result<()> {
    use peekbuddy_core::export::{Format, Options};
    use peekbuddy_core::query::CancelFlag;
    use peekbuddy_store::export::{Job, Outcome, Progress, export_file};
    use peekbuddy_store::read::Reader;
    use peekbuddy_viewer::filterspec::FilterSpec;

    let invalid = |text: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, text);
    let root = match data_dir {
        Some(dir) => dir.to_path_buf(),
        None => data_root()?,
    };
    let spec = FilterSpec::parse(&args.filter).map_err(|error| invalid(error.to_string()))?;
    let now = filetime_now();
    let filter = spec
        .to_filter(now, utc_offset(now))
        .map_err(|error| invalid(error.to_string()))?;
    let job = Job {
        filter,
        format: if args.csv {
            Format::Csv
        } else {
            Format::JsonLines
        },
        options: Options {
            bom: args.bom,
            excel_safe: args.excel_safe,
        },
    };
    let outcome = export_file(
        &Reader::new(&root.join("segments")),
        &job,
        &args.out,
        &utc_offset,
        &CancelFlag::new(),
        &Progress::default(),
    )
    .map_err(|error| std::io::Error::other(error.to_string()))?;
    let rows = match outcome {
        Outcome::Done { rows } => rows,
        Outcome::Cancelled => 0,
    };
    print(&format!("exported {rows} rows to {}\n", args.out.display()))
}

/// The data directory of the installed or portable PeekBuddy next to this
/// exe.
#[cfg(windows)]
fn data_root() -> std::io::Result<std::path::PathBuf> {
    let exe = std::env::current_exe()?;
    peekbuddy_engine::datadir::locate(&exe).map(|(root, _)| root)
}

#[cfg(not(windows))]
fn data_root() -> std::io::Result<PathBuf> {
    Err(std::io::Error::other("no data directory off Windows"))
}

/// The UTC offset in effect at a FILETIME instant.
#[cfg(windows)]
fn utc_offset(filetime: u64) -> i32 {
    peekbuddy_win::localtime::utc_offset_seconds(filetime)
}

#[cfg(not(windows))]
const fn utc_offset(_filetime: u64) -> i32 {
    0
}

/// Now, in FILETIME ticks.
fn filetime_now() -> u64 {
    /// 100 ns ticks between 1601-01-01 and 1970-01-01.
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    UNIX_EPOCH_TICKS + u64::try_from(since.as_nanos() / 100).unwrap_or(0)
}

/// Exit code: the command line was refused.
const REFUSED: u8 = 2;
/// Exit code: the viewer probe never saw a window (set in the viewer).
const NO_WINDOW: u8 = 3;
/// Exit code: `--ipc-ping` found no engine (#627).
const NO_ENGINE: u8 = 4;

/// The exit code for a failed run of `role`: 4 when `--ipc-ping` finds no
/// engine pipe, else the Windows error code clamped to a byte (so
/// `--ipc-ping` can say "access denied", 5), else 1. A Windows code that
/// would read as one of PeekBuddy's own codes (2 to 4) is 1.
fn failure_code(role: &Role, error: &std::io::Error) -> u8 {
    let client = matches!(role, Role::Ping | Role::Control(_));
    if client && error.kind() == std::io::ErrorKind::NotFound {
        return NO_ENGINE;
    }
    // A command the engine refused, or a filter `--export` cannot use.
    if matches!(role, Role::Control(_) | Role::Export(_))
        && error.kind() == std::io::ErrorKind::InvalidInput
    {
        return REFUSED;
    }
    error
        .raw_os_error()
        .and_then(|code| u8::try_from(code).ok())
        .filter(|code| *code != 0 && ![REFUSED, NO_WINDOW, NO_ENGINE].contains(code))
        .unwrap_or(1)
}

/// `peekbuddy 1.2.0 (abc1234)`.
fn version_line() -> String {
    let facts = facts();
    format!("peekbuddy {} ({})\n", facts.version, facts.git_sha)
}

/// Prints `text` to the console the exe was started from (or to its
/// redirected output).
fn print(text: &str) -> std::io::Result<()> {
    use std::io::Write as _;

    #[cfg(windows)]
    peekbuddy_win::console::attach_output();
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}

/// Runs the invoked role to completion; in profiling builds inside one Tracy
/// zone.
fn run(
    invocation: &Invocation,
    table: &Arc<MilestoneTable>,
    provider: Provider,
) -> std::io::Result<()> {
    #[cfg(feature = "profile-tracy")]
    let _zone = tracy::start(&invocation.role);
    match &invocation.role {
        Role::Engine => {
            let ran = peekbuddy_engine::run(&invocation.engine, table, provider).map(drop);
            // Past the drops of the engine's state; what is left is the
            // process exit (#568).
            #[cfg(windows)]
            peekbuddy_engine::instrument::log("engine: run returned");
            ran
        }
        Role::Viewer => run_viewer(invocation, table),
        Role::Diagnostics => {
            run_diagnostics(invocation.full, invocation.engine.data_dir.as_deref())
        }
        Role::Ping => run_ping(&invocation.engine),
        Role::Control(control) => run_control(control, &invocation.engine),
        Role::Export(args) => run_export(args, invocation.engine.data_dir.as_deref()),
        Role::Help => print(cli::USAGE),
        Role::Version => print(&version_line()),
    }
}

fn main() -> ExitCode {
    let table = Arc::new(MilestoneTable::new());
    // Registered first, so the very first milestone reaches ETW listeners.
    let provider = peekbuddy_engine::register_provider();
    let invocation = match cli::parse(std::env::args().skip(1)) {
        Ok(invocation) => invocation,
        Err(error) => {
            // A typo in a shortcut or a script says what is wrong (#627).
            let _ = print(&format!("peekbuddy: {error}\n\n{}", cli::USAGE));
            return ExitCode::from(REFUSED);
        }
    };
    process_start(&invocation.role, &table);
    match run(&invocation, &table, provider) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => ExitCode::from(failure_code(&invocation.role, &error)),
    }
}

// Off Windows the viewer role returns at once. On Windows it opens a window,
// which winit only allows on the main thread: `tests/viewer.rs` runs the real
// exe instead.
#[cfg(all(test, not(windows)))]
mod tests {
    use peekbuddy_core::perf::MilestoneTable;

    use super::{Invocation, Role, run};

    #[test]
    fn the_viewer_role_runs_to_completion() {
        let invocation = Invocation {
            role: Role::Viewer,
            engine: peekbuddy_engine::Options::default(),
            full: false,
            viewer_probe: None,
            viewer_tab: None,
        };
        run(
            &invocation,
            &std::sync::Arc::new(MilestoneTable::new()),
            peekbuddy_engine::register_provider(),
        )
        .unwrap();
        #[cfg(feature = "profile-tracy")]
        assert!(tracy_client::Client::is_running());
    }
}

#[cfg(test)]
mod exit_codes {
    use super::{NO_ENGINE, Role, failure_code};

    /// #627: a script tells "no engine" from a refused command line, and a
    /// Windows code never reads as one of PeekBuddy's own.
    #[test]
    fn every_failure_has_a_code_of_its_own() {
        let not_found = std::io::Error::from_raw_os_error(2);
        assert_eq!(failure_code(&Role::Ping, &not_found), NO_ENGINE);
        assert_eq!(failure_code(&Role::Engine, &not_found), 1);
        let denied = std::io::Error::from_raw_os_error(5);
        assert_eq!(failure_code(&Role::Ping, &denied), 5);
        assert_eq!(
            failure_code(&Role::Viewer, &std::io::Error::from_raw_os_error(3)),
            1
        );
        assert_eq!(failure_code(&Role::Engine, &std::io::Error::other("x")), 1);
        assert_eq!(
            failure_code(&Role::Engine, &std::io::Error::from_raw_os_error(1450)),
            1
        );
    }
}
