//! The engine pipe against the real exe (#61): who may connect, what a second
//! launch does, and what happens when the name is taken.
#![cfg(windows)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] fns may unwrap"
)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use peekbuddy_engine::Names;
use peekbuddy_testkit::TestDir;
use peekbuddy_win::window::WindowHandle;

#[path = "support/viewer.rs"]
mod viewer;

use viewer::close_viewer;

const EXE: &str = env!("CARGO_BIN_EXE_peekbuddy");

struct Engine(Child);

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(data: &Path) -> (Engine, WindowHandle) {
    let mut child = Command::new(EXE)
        .args(["--headless", "--data-dir"])
        .arg(data)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let class = Names::new(Some(data)).window_class;
    // An instrumented engine on a loaded hosted runner needs more than 20 s (#196).
    let deadline = Instant::now() + Duration::from_secs(60);
    let window = loop {
        if let Some(window) = WindowHandle::find(&class) {
            break window;
        }
        assert!(
            child.try_wait().unwrap().is_none(),
            "the engine exited before its window appeared"
        );
        assert!(Instant::now() < deadline, "no engine window");
        std::thread::sleep(Duration::from_millis(20));
    };
    (Engine(child), window)
}

fn ping_command(data: &Path) -> String {
    format!("\"{EXE}\" --ipc-ping --data-dir \"{}\"", data.display())
}

fn ping_as_this_user(data: &Path) -> i32 {
    Command::new(EXE)
        .args(["--ipc-ping", "--data-dir"])
        .arg(data)
        .status()
        .unwrap()
        .code()
        .unwrap()
}

#[test]
fn a_client_of_the_same_user_reaches_the_engine() {
    let dir = TestDir::new("ipc-same").unwrap();
    let (mut engine, window) = start(dir.path());
    assert_eq!(ping_as_this_user(dir.path()), 0);
    // An unelevated child of the same user is also welcome: the viewer is one.
    assert_eq!(
        peekbuddy_win::process::run_restricted(&ping_command(dir.path())).unwrap(),
        0
    );
    window.post_close().unwrap();
    assert!(engine.0.wait().unwrap().success());
}

#[test]
fn a_low_integrity_process_is_refused() {
    let dir = TestDir::new("ipc-low").unwrap();
    let (_engine, _window) = start(dir.path());
    // ERROR_ACCESS_DENIED
    assert_eq!(
        peekbuddy_win::process::run_low_integrity(&ping_command(dir.path())).unwrap(),
        5
    );
}

/// Creates a local user, pings as that user, deletes the user. Needs an
/// elevated token (hosted runners have one); skipped otherwise.
#[test]
fn a_second_local_user_is_refused() {
    if !peekbuddy_win::token::is_admin().unwrap() {
        return;
    }
    let user = format!("pbipc{}", std::process::id() % 100_000);
    // Same shape as the runner probe (#34): a fixed prefix and hex digits.
    let password = format!("Pb!{:010x}", std::process::id().wrapping_mul(2_654_435_761));
    let net = |args: &[&str]| {
        let output = Command::new("net.exe").args(args).output().unwrap();
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).into_owned()
                + &String::from_utf8_lossy(&output.stderr),
        )
    };
    let (added, detail) = net(&["user", &user, &password, "/add"]);
    assert!(added, "net user /add failed: {detail}");
    let dir = TestDir::new("ipc-user").unwrap();
    let (_engine, _window) = start(dir.path());
    // The other account has to be able to run the exe: a copy in the public
    // folder, which every local user may read and execute.
    let copy = PathBuf::from(r"C:\Users\Public").join(format!("pbipc-{}.exe", std::process::id()));
    std::fs::copy(EXE, &copy).unwrap();
    let command = format!(
        "\"{}\" --ipc-ping --data-dir \"{}\"",
        copy.display(),
        dir.path().display()
    );
    let result = peekbuddy_win::process::run_as_user(&user, &password, &command);
    let _ = std::fs::remove_file(&copy);
    let _ = net(&["user", &user, "/delete"]);
    // ERROR_ACCESS_DENIED from the pipe; an account that cannot even start
    // the exe (profile or policy) is reported as an error, not as success.
    assert_eq!(result.unwrap(), 5);
}

#[test]
fn a_second_launch_exits_zero_and_shows_the_viewer_through_the_pipe() {
    let dir = TestDir::new("ipc-forward").unwrap();
    let (mut engine, window) = start(dir.path());
    let started = Instant::now();
    let status = Command::new(EXE)
        .args(["--headless", "--data-dir"])
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    // Two seconds is the bar; a busy runner sets a wider limit, as in the
    // second-engine test (#383).
    let limit = std::env::var("PEEKBUDDY_SECOND_LAUNCH_LIMIT_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
        .map_or(Duration::from_secs(2), Duration::from_millis);
    assert!(started.elapsed() < limit, "took {:?}", started.elapsed());
    assert!(engine.0.try_wait().unwrap().is_none());

    // The engine started a viewer for this directory (#65): it opens a
    // window, titled after the directory, and closes when asked.
    close_viewer(dir.path());

    window.post_close().unwrap();
    assert!(engine.0.wait().unwrap().success());
}

#[test]
fn a_taken_pipe_name_stops_the_engine_with_a_logged_reason() {
    let dir = TestDir::new("ipc-squat").unwrap();
    let data = dir.path().join("data");
    // Someone else owns the name first.
    let name = peekbuddy_engine::ipc_server::pipe_name(Some(&data)).unwrap();
    let silent: std::sync::Arc<peekbuddy_win::pipe::Handler> = std::sync::Arc::new(
        |_: &peekbuddy_core::ipc::Message, _: &mut peekbuddy_win::pipe::Reply| {},
    );
    let squatter = peekbuddy_win::pipe::PipeServer::start(&name, &silent).unwrap();
    let status = Command::new(EXE)
        .args(["--headless", "--data-dir"])
        .arg(&data)
        .status()
        .unwrap();
    assert!(!status.success(), "the engine ran next to a squatter");
    let log = std::fs::read_to_string(data.join("logs").join("ipc-error.log")).unwrap();
    assert!(log.contains("could not create"), "{log}");
    drop(squatter);
}

#[test]
fn shutting_down_tells_a_connected_client() {
    use peekbuddy_core::ipc::Message;
    use peekbuddy_win::pipe::PipeClient;

    let dir = TestDir::new("ipc-stop").unwrap();
    let (mut engine, window) = start(dir.path());
    let name = peekbuddy_engine::ipc_server::pipe_name(Some(dir.path())).unwrap();
    let mut client =
        PipeClient::connect(&name, Some(Path::new(EXE)), Duration::from_secs(5)).unwrap();
    client
        .send(&Message::Hello {
            protocol_version: peekbuddy_core::ipc::PROTOCOL_VERSION,
            build: String::from("test"),
        })
        .unwrap();
    assert!(matches!(
        client.receive().unwrap(),
        Some(Message::Hello { .. })
    ));
    window.post_close().unwrap();
    assert_eq!(client.receive().unwrap(), Some(Message::EngineStopping));
    assert!(engine.0.wait().unwrap().success());
}

#[test]
fn a_wrong_protocol_version_is_answered_with_a_mismatch() {
    use peekbuddy_core::ipc::Message;
    use peekbuddy_win::pipe::PipeClient;

    let dir = TestDir::new("ipc-version").unwrap();
    let (_engine, _window) = start(dir.path());
    let name = peekbuddy_engine::ipc_server::pipe_name(Some(dir.path())).unwrap();
    let mut client = PipeClient::connect(&name, None, Duration::from_secs(5)).unwrap();
    client
        .send(&Message::Hello {
            protocol_version: 999,
            build: String::new(),
        })
        .unwrap();
    assert_eq!(
        client.receive().unwrap(),
        Some(Message::VersionMismatch {
            engine_version: peekbuddy_core::ipc::PROTOCOL_VERSION
        })
    );
}

#[test]
fn watches_are_added_listed_refused_and_removed_through_the_pipe() {
    use peekbuddy_core::ipc::{Command as Cmd, Message, PROTOCOL_VERSION};
    use peekbuddy_win::pipe::PipeClient;

    let dir = TestDir::new("ipc-watches").unwrap();
    let target = TestDir::new("ipc-watches-target").unwrap();
    let (mut engine, window) = start(dir.path());
    let name = peekbuddy_engine::ipc_server::pipe_name(Some(dir.path())).unwrap();
    let mut client =
        PipeClient::connect(&name, Some(Path::new(EXE)), Duration::from_secs(5)).unwrap();
    let mut ask = |message: Message| {
        client.send(&message).unwrap();
        client.receive().unwrap().unwrap()
    };
    assert!(matches!(
        ask(Message::Hello {
            protocol_version: PROTOCOL_VERSION,
            build: String::from("test"),
        }),
        Message::Hello { .. }
    ));
    assert_eq!(ask(Message::ListWatches), Message::WatchList(Vec::new()));

    // The data directory and what is inside it are refused (F16).
    for path in [
        dir.path().to_path_buf(),
        dir.path().join("segments"),
        dir.path().join("exports"),
    ] {
        let answer = ask(Message::Command(Cmd::AddWatch {
            path: path.display().to_string(),
            recursive: true,
            confirmed: true,
        }));
        let Message::CommandResult { ok, message } = answer else {
            unreachable!("a command is answered with a result");
        };
        assert!(!ok, "{}: {message}", path.display());
        assert!(message.contains("data folder"), "{message}");
    }
    assert_eq!(ask(Message::ListWatches), Message::WatchList(Vec::new()));

    // A whole drive needs the confirmation; nothing changes without it.
    let drive = String::from(r"Z:\");
    let Message::CommandResult { ok, message } = ask(Message::Command(Cmd::AddWatch {
        path: drive,
        recursive: true,
        confirmed: false,
    })) else {
        unreachable!("a command is answered with a result");
    };
    assert!(!ok);
    assert!(message.starts_with("confirm: "), "{message}");
    assert_eq!(ask(Message::ListWatches), Message::WatchList(Vec::new()));

    // A real folder is saved, listed and armed at once, although the engine
    // started without watches (#553).
    let Message::CommandResult { ok, message } = ask(Message::Command(Cmd::AddWatch {
        path: target.path().display().to_string(),
        recursive: true,
        confirmed: false,
    })) else {
        unreachable!("a command is answered with a result");
    };
    assert!(ok, "{message}");
    let Message::WatchList(watches) = ask(Message::ListWatches) else {
        unreachable!("the list is answered with a list");
    };
    assert_eq!(watches.len(), 1);
    assert!(watches[0].armed, "{watches:?}");
    assert!(message.contains("starts capturing now"), "{message}");
    assert!(watches[0].path.starts_with(r"\\?\"), "{}", watches[0].path);
    let saved = std::fs::read_to_string(dir.path().join("settings.toml")).unwrap();
    assert!(saved.contains(&watches[0].id), "{saved}");

    // Removing it takes it out of the list and the file.
    let id = watches[0].id.clone();
    let Message::CommandResult { ok, message } =
        ask(Message::Command(Cmd::RemoveWatch { id: id.clone() }))
    else {
        unreachable!("a command is answered with a result");
    };
    assert!(ok, "{message}");
    assert_eq!(ask(Message::ListWatches), Message::WatchList(Vec::new()));
    let saved = std::fs::read_to_string(dir.path().join("settings.toml")).unwrap();
    assert!(!saved.contains(&id), "{saved}");

    window.post_close().unwrap();
    assert!(engine.0.wait().unwrap().success());
}

/// The kinds and names of every row of the log in `data`, oldest first.
fn rows_of(data: &Path) -> Vec<(peekbuddy_core::event::Kind, String)> {
    use peekbuddy_core::query::{CancelFlag, Direction, Filter, PageRequest};

    let reader = peekbuddy_store::read::Reader::new(&data.join("segments"));
    let mut rows = Vec::new();
    let mut cursor = None;
    loop {
        let page = reader
            .page(
                &PageRequest {
                    generation: 1,
                    filter: Filter::default(),
                    cursor,
                    direction: Direction::Newer,
                    limit: 500,
                },
                &CancelFlag::new(),
            )
            .unwrap();
        let mut batch: Vec<_> = page
            .rows
            .iter()
            .map(|row| (row.kind, String::from_utf16_lossy(&row.name)))
            .collect();
        batch.reverse();
        cursor = page.rows.first().map(|row| row.id).or(page.resume);
        rows.extend(batch);
        if !page.more {
            return rows;
        }
    }
}

/// #649: `--mark` writes a marker row through the pipe, `--quit` ends the
/// engine cleanly (exit code 0), and `--export` writes the same bytes as the
/// viewer's export of the same filter.
#[test]
fn mark_quit_and_export_work_from_the_command_line() {
    use peekbuddy_core::event::Kind;

    let dir = TestDir::new("ipc-cli-verbs").unwrap();
    let data = dir.path().join("data");
    let (mut engine, _window) = start(&data);
    let marked = Command::new(EXE)
        .args(["--mark", "before install", "--data-dir"])
        .arg(&data)
        .output()
        .unwrap();
    assert!(marked.status.success(), "{marked:?}");
    assert!(
        String::from_utf8_lossy(&marked.stdout).contains("before install"),
        "{marked:?}"
    );
    let refused = Command::new(EXE)
        .args(["--pause", "no-such-watch", "--data-dir"])
        .arg(&data)
        .status()
        .unwrap();
    assert_eq!(refused.code(), Some(2), "a refused command exits with 2");
    let quit = Command::new(EXE)
        .args(["--quit", "--data-dir"])
        .arg(&data)
        .status()
        .unwrap();
    assert!(quit.success(), "{quit:?}");
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = engine.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "the engine did not quit");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(status.success(), "{status:?}");
    let rows = rows_of(&data);
    assert!(
        rows.iter()
            .any(|(kind, name)| *kind == Kind::Marker && name == "before install"),
        "{rows:?}"
    );
    // A clean end: the engine wrote no crash marker, so nothing reports an
    // abnormal exit (the engine writes no stop row of its own).
    assert!(
        !rows
            .iter()
            .any(|(kind, _)| *kind == Kind::EngineAbnormalExit),
        "{rows:?}"
    );
    // No engine runs now: --mark says so with exit code 4.
    let gone = Command::new(EXE)
        .args(["--mark", "--data-dir"])
        .arg(&data)
        .status()
        .unwrap();
    assert_eq!(gone.code(), Some(4));

    // The export needs no engine, and writes what the viewer would.
    let out = dir.path().join("cli.csv");
    let exported = Command::new(EXE)
        .args(["--export", "csv", "--out"])
        .arg(&out)
        .arg("--data-dir")
        .arg(&data)
        .output()
        .unwrap();
    assert!(exported.status.success(), "{exported:?}");
    let viewer = dir.path().join("viewer.csv");
    // FILETIME now; the default filter has no time span, so any instant does.
    let now = 134_000_000_000_000_000;
    let offset = peekbuddy_win::localtime::utc_offset_seconds;
    let job = peekbuddy_store::export::Job {
        filter: peekbuddy_viewer::filterspec::FilterSpec::default()
            .to_filter(now, offset(now))
            .unwrap(),
        format: peekbuddy_core::export::Format::Csv,
        options: peekbuddy_viewer::exporter::default_options(),
    };
    peekbuddy_store::export::export_file(
        &peekbuddy_store::read::Reader::new(&data.join("segments")),
        &job,
        &viewer,
        &offset,
        &peekbuddy_core::query::CancelFlag::new(),
        &peekbuddy_store::export::Progress::default(),
    )
    .unwrap();
    let (cli, gui) = (
        std::fs::read(&out).unwrap(),
        std::fs::read(&viewer).unwrap(),
    );
    assert!(cli.len() > 30, "{} bytes", cli.len());
    assert_eq!(cli, gui, "the CLI export differs from the viewer's");
}
