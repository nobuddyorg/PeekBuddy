//! Integration tests of the engine process skeleton (#59). They start the real
//! `peekbuddy.exe`, so they run on Windows only.
#![cfg(windows)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers outside #[test] fns may unwrap"
)]

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use peekbuddy_engine::Names;
use peekbuddy_testkit::TestDir;
use peekbuddy_win::window::WindowHandle;

#[path = "support/viewer.rs"]
mod viewer;

use viewer::close_viewer;

const EXE: &str = env!("CARGO_BIN_EXE_peekbuddy");

fn spawn(data: &Path, extra: &[&str]) -> Child {
    Command::new(EXE)
        .args(["--headless", "--data-dir"])
        .arg(data)
        .args(extra)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn wait_for_window(data: &Path, child: &mut Child) -> WindowHandle {
    let class = Names::new(Some(data)).window_class;
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(window) = WindowHandle::find(&class) {
            return window;
        }
        assert!(
            child.try_wait().unwrap().is_none(),
            "the engine exited before its window appeared"
        );
        assert!(Instant::now() < deadline, "no engine window after 20 s");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The exit status, or `None` when the process runs on after `within`.
fn exit_within(child: &mut Child, within: Duration) -> Option<std::process::ExitStatus> {
    let deadline = Instant::now() + within;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn wait_for_exit(child: &mut Child, within: Duration) -> std::process::ExitStatus {
    let status = exit_within(child, within);
    assert!(
        status.is_some(),
        "the process did not exit within {within:?}"
    );
    status.unwrap()
}

/// Stops an engine through the hidden window and checks the exit code.
fn quit(window: WindowHandle, child: &mut Child) {
    window.post_close().unwrap();
    let status = wait_for_exit(child, Duration::from_secs(10));
    assert!(status.success(), "{status:?}");
}

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_second_engine_exits_zero_within_a_second_and_leaves_the_first_running() {
    let dir = TestDir::new("engine-second").unwrap();
    let spawned = Instant::now();
    let mut first = Kill(spawn(dir.path(), &[]));
    let window = wait_for_window(dir.path(), &mut first.0);
    // Where the time goes on a slow runner (#548): shown when the test fails.
    let window_after = spawned.elapsed();

    // One second is the specified bar. The coverage job runs instrumented
    // code, which is several times slower, and sets a wider limit (#338).
    let limit = std::env::var("PEEKBUDDY_SECOND_ENGINE_LIMIT_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
        .map_or(Duration::from_secs(1), Duration::from_millis);
    let started = Instant::now();
    let mut second = spawn(dir.path(), &[]);
    let exited = exit_within(&mut second, limit);
    if exited.is_none() {
        let _ = second.kill();
    }
    assert!(
        exited.is_some(),
        "the second engine did not exit within {limit:?}; the first engine's window          took {window_after:?} to appear"
    );
    let status = exited.unwrap();
    assert!(status.success(), "{status:?}");
    assert!(
        started.elapsed() < limit,
        "took {:?}; the first engine's window took {window_after:?}",
        started.elapsed()
    );

    assert!(
        first.0.try_wait().unwrap().is_none(),
        "the first engine died"
    );
    assert_eq!(
        WindowHandle::find(&Names::new(Some(dir.path())).window_class),
        Some(window)
    );
    // A second launch shows the viewer (through the pipe): the engine started
    // one for this directory, which has to be closed before the test ends.
    close_viewer(dir.path());
    // The arm64 runner sometimes sees this engine run on past 10 s after the
    // close (advisory job); its log says where the shutdown stood.
    window.post_close().unwrap();
    let status = exit_within(&mut first.0, Duration::from_secs(10));
    assert!(
        status.is_some_and(|status| status.success()),
        "the first engine did not exit cleanly within 10 s ({status:?}); engine.log: {}",
        std::fs::read_to_string(dir.path().join("logs").join("engine.log")).unwrap_or_default()
    );
}

#[test]
fn a_refused_command_line_exits_with_two() {
    // #627: the reason and the usage are printed too.
    let output = Command::new(EXE).arg("--no-such-flag").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("unknown argument --no-such-flag"), "{text}");
    assert!(text.contains("Usage: peekbuddy"), "{text}");
    let output = Command::new(EXE)
        .args(["--data-dir", "x"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("--data-dir is only accepted"),
        "{output:?}"
    );
}

/// #627: `--help` and `--version` print and exit 0; `--ipc-ping` without an
/// engine has a code of its own, not the 2 of a refused command line.
#[test]
fn help_version_and_a_missing_engine_answer_with_their_own_codes() {
    let help = Command::new(EXE).arg("--help").output().unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: peekbuddy"));
    let version = Command::new(EXE).arg("--version").output().unwrap();
    assert_eq!(version.status.code(), Some(0));
    let text = String::from_utf8_lossy(&version.stdout);
    assert!(
        text.starts_with(&format!("peekbuddy {} (", env!("CARGO_PKG_VERSION"))),
        "{text}"
    );
    let dir = TestDir::new("engine-no-ping").unwrap();
    let ping = Command::new(EXE)
        .args(["--ipc-ping", "--data-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert_eq!(ping.status.code(), Some(4), "{ping:?}");
}

#[test]
fn the_exe_carries_exactly_one_correct_manifest() {
    let manifests = peekbuddy_win::resources::manifests(Path::new(EXE)).unwrap();
    assert_eq!(manifests.len(), 1, "{manifests:?}");
    let xml = &manifests[0];
    for needle in [
        ">permonitorv2,permonitor<",
        "<longPathAware",
        "UTF-8",
        r#"level="asInvoker""#,
        // Windows 10 and 11 (ADR 0013).
        "8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a",
        "Microsoft.Windows.Common-Controls",
    ] {
        assert!(xml.contains(needle), "{needle} missing in {xml}");
    }
    assert!(xml.contains(">true</longPathAware>"), "{xml}");
}

#[test]
fn the_headless_engine_loads_no_gpu_or_ui_stack() {
    let dir = TestDir::new("engine-modules").unwrap();
    let mut engine = Kill(spawn(dir.path(), &[]));
    let window = wait_for_window(dir.path(), &mut engine.0);
    let modules = peekbuddy_win::process::module_names(engine.0.id()).unwrap();
    assert!(
        modules.iter().any(|name| name == "peekbuddy.exe"),
        "{modules:?}"
    );
    // The viewer's renderer lives in the same exe; its libraries are
    // delay-loaded (build.rs), so the engine never maps them.
    for banned in [
        "opengl32.dll",
        "glu32.dll",
        "d3d12.dll",
        "dxgi.dll",
        "dxcore.dll",
        "d3dcompiler_47.dll",
    ] {
        assert!(
            !modules.iter().any(|name| name == banned),
            "the engine loaded {banned}: {modules:?}"
        );
    }
    quit(window, &mut engine.0);
}

#[test]
fn the_data_dir_is_created_and_not_content_indexed() {
    let dir = TestDir::new("engine-data").unwrap();
    let data = dir.path().join("data");
    let mut engine = Kill(spawn(&data, &[]));
    let window = wait_for_window(&data, &mut engine.0);
    for folder in [data.clone(), data.join("segments"), data.join("logs")] {
        assert!(
            peekbuddy_win::attrs::is_not_content_indexed(&folder).unwrap(),
            "{folder:?}"
        );
    }
    quit(window, &mut engine.0);
}

#[test]
fn the_session_end_messages_are_answered_at_once() {
    let dir = TestDir::new("engine-endsession").unwrap();
    let mut engine = Kill(spawn(dir.path(), &[]));
    let window = wait_for_window(dir.path(), &mut engine.0);
    let started = Instant::now();
    assert!(window.query_end_session(2_000).unwrap());
    window.end_session(2_000).unwrap();
    assert!(started.elapsed() < Duration::from_secs(2));
    // The shutdown ran once; closing afterwards is still a clean exit.
    quit(window, &mut engine.0);
}

#[test]
fn a_panic_leaves_a_crash_log_and_marker_and_the_next_start_takes_the_marker() {
    // Needs the exe built with `--features test-panic`; without it the flag
    // is refused, which is itself checked.
    let dir = TestDir::new("engine-crash").unwrap();
    let data = dir.path().join("data");
    let mut crashing = spawn(&data, &["--test-panic"]);
    let status = wait_for_exit(&mut crashing, Duration::from_secs(20));
    if cfg!(feature = "test-panic") {
        assert!(!status.success(), "{status:?}");
        // The capture host writes `engine.log` beside it, with or without
        // watches (#553); the panic leaves exactly one crash log.
        let logs: Vec<_> = std::fs::read_dir(data.join("logs"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name != "engine.log")
            .collect();
        assert_eq!(logs.len(), 1, "{logs:?}");
        assert!(
            logs[0].starts_with("crash-") && logs[0].ends_with("Z.log"),
            "{logs:?}"
        );
        let report = std::fs::read_to_string(data.join("logs").join(&logs[0])).unwrap();
        assert!(report.contains("test panic requested"), "{report}");
        let marker = data.join(peekbuddy_engine::crash::MARKER_FILE);
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), logs[0]);

        let mut next = Kill(spawn(&data, &[]));
        let window = wait_for_window(&data, &mut next.0);
        assert!(!marker.exists(), "the next start did not take the marker");
        quit(window, &mut next.0);
    } else {
        assert_eq!(status.code(), Some(2));
    }
}

#[test]
fn a_first_start_writes_the_default_settings_and_a_corrupt_file_survives() {
    let dir = TestDir::new("engine-settings").unwrap();
    let data = dir.path().join("data");

    let mut first = Kill(spawn(&data, &[]));
    let window = wait_for_window(&data, &mut first.0);
    let text = std::fs::read_to_string(data.join("settings.toml")).unwrap();
    assert!(text.contains("version = 1"), "{text}");
    assert!(text.contains("first_run = true"), "{text}");
    // #615: a new install has the documented retention caps.
    assert!(text.contains("max_age_days = 30"), "{text}");
    assert!(text.contains("max_total_mb = 2048"), "{text}");
    quit(window, &mut first.0);

    // A corrupt file: the engine still starts and leaves it byte for byte.
    let bad = b"version = 1\n[general\nnot toml at all";
    std::fs::write(data.join("settings.toml"), bad).unwrap();
    let mut second = Kill(spawn(&data, &[]));
    let window = wait_for_window(&data, &mut second.0);
    assert_eq!(std::fs::read(data.join("settings.toml")).unwrap(), bad);
    quit(window, &mut second.0);
    // #618: the reason, with its position, is in the engine log.
    let log = std::fs::read_to_string(data.join("logs").join("engine.log")).unwrap();
    assert!(log.contains("settings: settings.toml is invalid"), "{log}");
    assert!(
        log.lines()
            .any(|line| line.contains("settings: ") && line.contains("2:")),
        "{log}"
    );

    // --diagnostics says what is wrong without touching the file.
    let output = Command::new(EXE)
        .arg("--diagnostics")
        .env("LOCALAPPDATA", dir.path().join("local"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(std::fs::read(data.join("settings.toml")).unwrap(), bad);
}

fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Whether the shell of this session takes an icon from a plain window of
/// this test process; the icon is removed again.
fn shell_accepts_icons() -> bool {
    use peekbuddy_win::tray::{Icon, Tray};
    use peekbuddy_win::window::HiddenWindow;

    let class = format!("PeekBuddy.Test.Probe.{}", std::process::id());
    let Ok(window) = HiddenWindow::create(&class, |_, _| {}) else {
        return false;
    };
    let tray = Tray::new(window.handle());
    let Ok(icon) = Icon::from_bgra(16, &[0xFF; 16 * 16 * 4]) else {
        return false;
    };
    let accepted = tray.add(&icon, "PeekBuddy probe").is_ok();
    tray.remove();
    accepted
}

#[test]
fn the_tray_icon_comes_back_with_the_taskbar_and_goes_away_on_quit() {
    use peekbuddy_engine::tray_model::Command;
    use peekbuddy_win::tray::{Tray, taskbar_created_message};

    if !peekbuddy_win::tray::taskbar_exists() || !shell_accepts_icons() {
        // A session without explorer, or one whose shell rejects every icon
        // (the hosted arm64 runner: `NIM_ADD` fails with E_FAIL for any
        // process, #196), has no tray to test.
        return;
    }
    let dir = TestDir::new("engine-tray").unwrap();
    let mut engine = Kill(spawn(dir.path(), &["--tray"]));
    let window = wait_for_window(dir.path(), &mut engine.0);
    let tray = Tray::new(window);
    wait_until("the tray icon", || tray.is_present());

    // Explorer restarting broadcasts TaskbarCreated: the icon is added again.
    tray.remove();
    if !tray.is_present() {
        window
            .send_timeout(taskbar_created_message(), 0, 0, 5_000)
            .unwrap();
        wait_until("the icon to be re-added", || tray.is_present());
    }

    // The same dispatch the real menu uses: Quit leaves no ghost icon.
    window
        .send_timeout(0x0111, Command::Quit.id() as usize, 0, 5_000)
        .unwrap();
    let status = wait_for_exit(&mut engine.0, Duration::from_secs(10));
    assert!(status.success(), "{status:?}");
    assert!(!tray.is_present(), "a ghost icon is left behind");
}

/// An autostarted engine runs the tray role only: it never starts a viewer
/// (#63). The Run value launches the exe without arguments; this checks that
/// the engine role has no child process of its own.
#[test]
fn an_engine_with_a_tray_starts_no_viewer_process() {
    let dir = TestDir::new("engine-no-viewer").unwrap();
    let mut engine = Kill(spawn(dir.path(), &["--tray"]));
    let window = wait_for_window(dir.path(), &mut engine.0);
    std::thread::sleep(Duration::from_millis(500));
    // A parent id outlives its process and ids are reused: a process left
    // by an earlier test whose parent had the engine's id names it too, so
    // only processes created after the engine count.
    let query = format!(
        "$engine = Get-Process -Id {0}; Get-CimInstance Win32_Process -Filter 'ParentProcessId={0}' | \
         Where-Object {{ $_.CreationDate -ge $engine.StartTime }} | ForEach-Object {{ $_.Name }}",
        engine.0.id()
    );
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &query])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let children = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    assert!(children.is_empty(), "the engine started {children}");
    quit(window, &mut engine.0);
}

/// #623: an engine that cannot open its store exits with an error and says
/// why in `engine.log`; a headless one shows no message box, so this run
/// ends on its own.
#[test]
fn an_engine_that_cannot_start_says_why_in_its_log() {
    let dir = TestDir::new("engine-no-start").unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(data.join("segments").join("catalog.db")).unwrap();
    std::fs::write(
        data.join("settings.toml"),
        "version = 1\n[general]\nfirst_run = false\n",
    )
    .unwrap();
    let mut child = spawn(&data, &[]);
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "the engine did not exit");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(!status.success(), "{status:?}");
    let log = std::fs::read_to_string(data.join("logs").join("engine.log")).unwrap();
    assert!(log.contains("engine: could not start:"), "{log}");
}

/// #628: `--diagnostics` asks the running engine for its watches; the paths
/// appear only with `--full`. No placeholder is left.
#[test]
fn diagnostics_list_the_watches_of_the_running_engine() {
    let dir = TestDir::new("engine-diag").unwrap();
    let data = dir.path().join("data");
    let watched = dir.path().join("watched");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&watched).unwrap();
    std::fs::write(
        data.join("settings.toml"),
        format!(
            "version = 1\n[general]\nfirst_run = false\n[store]\nmax_age_days = 7\n[[watch]]\nid = \"w\"\npath = '{}'\n",
            watched.display()
        ),
    )
    .unwrap();
    let mut engine = Kill(spawn(&data, &[]));
    let window = wait_for_window(&data, &mut engine.0);
    let diagnostics = |full: bool| {
        let mut command = Command::new(EXE);
        command.arg("--diagnostics");
        if full {
            command.arg("--full");
        }
        let output = command.arg("--data-dir").arg(&data).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let mut text = diagnostics(false);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !text.contains("watches: 1 (live)") && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        text = diagnostics(false);
    }
    assert!(text.contains("watches: 1 (live)"), "{text}");
    assert!(!text.contains(&watched.display().to_string()), "{text}");
    assert!(!text.contains("yet (#"), "a placeholder is left: {text}");
    assert!(
        text.contains("retention: 7 days, no size cap, no row cap"),
        "{text}"
    );
    assert!(text.contains("store: "), "{text}");
    assert!(text.contains("logs: 0 crash log(s)"), "{text}");
    let full = diagnostics(true);
    assert!(full.contains(&watched.display().to_string()), "{full}");
    quit(window, &mut engine.0);
}
