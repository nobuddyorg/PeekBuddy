//! Command line of `peekbuddy.exe`.
//!
//! Role dispatch happens before any heavy initialisation. The engine role
//! never initialises eframe, winit, wgpu or glow (F1); the viewer is only
//! reached through `--viewer`.

use std::path::PathBuf;

use peekbuddy_engine::{Options, ProbeOptions};
use peekbuddy_viewer::Probe as ViewerProbe;

/// The role this process runs.
#[derive(Debug, PartialEq, Eq)]
pub enum Role {
    /// The tray-resident engine (default).
    Engine,
    /// The on-demand viewer window (`--viewer`).
    Viewer,
    /// Print the diagnostics text and exit (`--diagnostics`).
    Diagnostics,
    /// Connect to the running engine's pipe and say hello (`--ipc-ping`);
    /// exits with the Windows error code on failure.
    Ping,
    /// Print the usage and exit (`--help`, `-h`, `/?`).
    Help,
    /// Print the version and commit and exit (`--version`).
    Version,
}

/// What `--help` prints, and what follows the reason of a refused command
/// line (#627).
pub const USAGE: &str = "\
Usage: peekbuddy [--viewer | --diagnostics [--full] | --ipc-ping | --help | --version]

  (no arguments)   run PeekBuddy: the engine with its tray icon
  --viewer         open the PeekBuddy window
  --diagnostics    print what support needs to know; --full adds paths
  --ipc-ping       check that the engine answers on its pipe
  --help, -h, /?   print this text
  --version        print the version and the commit

Exit codes: 0 done, 1 failed (see logs\\engine.log or logs\\viewer.log),
2 command line refused, 3 viewer probe saw no window, 4 no engine is
running (--ipc-ping), 5 access denied (--ipc-ping), other: a Windows error
code. See docs/reference/cli.md.
";

/// A parsed command line.
#[derive(Debug, PartialEq, Eq)]
pub struct Invocation {
    /// Which role to run.
    pub role: Role,
    /// Engine options; default for the other roles.
    pub engine: Options,
    /// `--full`: show watched paths and user folders in the diagnostics.
    pub full: bool,
    /// `--viewer-probe`: open the viewer, leave it idle, report, close.
    pub viewer_probe: Option<ViewerProbe>,
    /// `--tab <name>`: the viewer tab to show (#629).
    pub viewer_tab: Option<String>,
}

impl Invocation {
    /// A role that takes no options.
    fn only(role: Role) -> Self {
        Self {
            role,
            engine: Options::default(),
            full: false,
            viewer_probe: None,
            viewer_tab: None,
        }
    }
}

/// Why the command line was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// An argument nobody knows.
    Unknown(String),
    /// A flag without its value.
    MissingValue(&'static str),
    /// A value that is not a whole number of seconds.
    BadSeconds(String),
    /// `--data-dir` is for tests and the perf harness: it needs `--headless`,
    /// `--perf-probe`, `--ipc-ping`, `--viewer` or `--diagnostics`.
    DataDirNeedsHeadless,
    /// `--perf-probe-out` without `--perf-probe`, or `--full` without
    /// `--diagnostics`.
    OrphanFlag(&'static str),
    /// Flags of one role together with another role.
    RoleFlagsMixed,
    /// `--tab` with a name that is no tab.
    UnknownTab(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(arg) => write!(f, "unknown argument {arg}"),
            Self::MissingValue(flag) => write!(f, "{flag} needs a value"),
            Self::BadSeconds(value) => write!(f, "{value} is not a number of seconds"),
            Self::DataDirNeedsHeadless => write!(
                f,
                "--data-dir is only accepted with --headless, --perf-probe, --ipc-ping, --viewer \
                 or --diagnostics"
            ),
            Self::OrphanFlag(flag) => write!(f, "{flag} needs its command"),
            Self::UnknownTab(name) => write!(
                f,
                "--tab {name} is no tab: log, watches, changes, stats or settings"
            ),
            Self::RoleFlagsMixed => write!(
                f,
                "--viewer, --diagnostics and the engine flags exclude each other"
            ),
        }
    }
}

/// `--perf-probe-out` goes to the probe that was asked for, and
/// `--viewer-probe-scroll` turns the viewer probe into a scroll probe.
fn attach_probe_flags(
    options: &mut Options,
    viewer_probe: &mut Option<ViewerProbe>,
    out: Option<PathBuf>,
    scroll: bool,
) -> Result<(), Error> {
    if let Some(out) = out {
        if let Some(probe) = options.probe.as_mut() {
            probe.out = Some(out);
        } else if let Some(probe) = viewer_probe.as_mut() {
            probe.out = Some(out);
        } else {
            return Err(Error::OrphanFlag("--perf-probe-out"));
        }
    }
    if scroll {
        viewer_probe
            .as_mut()
            .ok_or(Error::OrphanFlag("--viewer-probe-scroll"))?
            .scroll = true;
    }
    Ok(())
}

/// The role of the flags, and whether the engine flags go with it.
fn role_of(
    (viewer, diagnostics, ping): (bool, bool, bool),
    options: &Options,
) -> Result<Role, Error> {
    let role = match (viewer, diagnostics, ping) {
        (true, false, false) => Role::Viewer,
        (false, true, false) => Role::Diagnostics,
        (false, false, true) => Role::Ping,
        (false, false, false) => Role::Engine,
        _ => return Err(Error::RoleFlagsMixed),
    };
    // `--data-dir` selects the engine a ping, the viewer or the diagnostics
    // talk to (an isolated one); no other engine flag goes with those roles.
    let isolated = Options {
        data_dir: options.data_dir.clone(),
        ..Options::default()
    };
    if role != Role::Engine && *options != isolated {
        return Err(Error::RoleFlagsMixed);
    }
    Ok(role)
}

/// Parses the arguments after the program name.
///
/// # Errors
///
/// Returns the first problem found.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Invocation, Error> {
    let mut viewer = false;
    let mut diagnostics = false;
    let mut ping = false;
    let mut full = false;
    let mut probe_out = None;
    let mut viewer_probe = None;
    let mut scroll = false;
    let mut viewer_tab = None;
    let mut options = Options::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            // Asking for help or the version wins over anything else.
            "--help" | "-h" | "/?" => return Ok(Invocation::only(Role::Help)),
            "--version" => return Ok(Invocation::only(Role::Version)),
            "--viewer" => viewer = true,
            "--headless" => options.headless = true,
            "--tray" => options.tray = true,
            "--diagnostics" => diagnostics = true,
            "--ipc-ping" => ping = true,
            "--full" => full = true,
            "--data-dir" => {
                let value = args.next().ok_or(Error::MissingValue("--data-dir"))?;
                options.data_dir = Some(PathBuf::from(value));
            }
            "--perf-probe" => {
                let value = args.next().ok_or(Error::MissingValue("--perf-probe"))?;
                let seconds = value.parse().map_err(|_| Error::BadSeconds(value))?;
                options.probe = Some(ProbeOptions { seconds, out: None });
            }
            "--viewer-probe" => {
                let value = args.next().ok_or(Error::MissingValue("--viewer-probe"))?;
                let seconds = value.parse().map_err(|_| Error::BadSeconds(value))?;
                viewer_probe = Some(ViewerProbe {
                    seconds,
                    scroll: false,
                    out: None,
                });
            }
            "--viewer-probe-scroll" => scroll = true,
            "--tab" => {
                let value = args.next().ok_or(Error::MissingValue("--tab"))?;
                if peekbuddy_viewer::watches::Tab::from_name(&value).is_none() {
                    return Err(Error::UnknownTab(value));
                }
                viewer_tab = Some(value);
            }
            "--perf-probe-out" => {
                let value = args.next().ok_or(Error::MissingValue("--perf-probe-out"))?;
                probe_out = Some(PathBuf::from(value));
            }
            #[cfg(feature = "test-panic")]
            "--test-panic" => options.panic_after_ready = true,
            #[cfg(feature = "test-panic")]
            "--synthetic-events" => {
                let value = args
                    .next()
                    .ok_or(Error::MissingValue("--synthetic-events"))?;
                options.synthetic_events = value.parse().map_err(|_| Error::BadSeconds(value))?;
            }
            _ => return Err(Error::Unknown(arg)),
        }
    }
    attach_probe_flags(&mut options, &mut viewer_probe, probe_out, scroll)?;
    if viewer_probe.is_some() && !viewer {
        return Err(Error::OrphanFlag("--viewer-probe"));
    }
    if viewer_tab.is_some() && !viewer {
        return Err(Error::OrphanFlag("--tab"));
    }
    if options.tray && !options.headless {
        return Err(Error::OrphanFlag("--tray"));
    }
    if full && !diagnostics {
        return Err(Error::OrphanFlag("--full"));
    }
    if options.data_dir.is_some()
        && !options.headless
        && options.probe.is_none()
        && !ping
        && !viewer
        && !diagnostics
    {
        return Err(Error::DataDirNeedsHeadless);
    }
    let role = role_of((viewer, diagnostics, ping), &options)?;
    Ok(Invocation {
        role,
        engine: options,
        full,
        viewer_probe,
        viewer_tab,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{Error, Role, parse};

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn engine_is_the_default_role() {
        let invocation = parse(args(&[])).unwrap();
        assert_eq!(invocation.role, Role::Engine);
        assert!(!invocation.engine.headless);
    }

    /// #627: help and the version answer whatever else is on the line.
    #[test]
    fn help_and_version_are_roles_of_their_own() {
        for help in ["--help", "-h", "/?"] {
            assert_eq!(parse(args(&[help])).unwrap().role, Role::Help);
        }
        assert_eq!(
            parse(args(&["--viewer", "--help"])).unwrap().role,
            Role::Help
        );
        assert_eq!(parse(args(&["--version"])).unwrap().role, Role::Version);
        assert!(super::USAGE.contains("--ipc-ping"));
    }

    #[test]
    fn viewer_flag_selects_the_viewer() {
        assert_eq!(parse(args(&["--viewer"])).unwrap().role, Role::Viewer);
    }

    #[test]
    fn headless_with_a_data_dir_is_accepted() {
        let invocation = parse(args(&["--headless", "--data-dir", r"C:\t\pb"])).unwrap();
        assert!(invocation.engine.headless);
        assert_eq!(invocation.engine.data_dir, Some(PathBuf::from(r"C:\t\pb")));
    }

    #[test]
    fn data_dir_alone_is_refused() {
        assert_eq!(
            parse(args(&["--data-dir", r"C:\t"])),
            Err(Error::DataDirNeedsHeadless)
        );
    }

    #[test]
    fn data_dir_without_a_value_is_refused() {
        assert_eq!(
            parse(args(&["--headless", "--data-dir"])),
            Err(Error::MissingValue("--data-dir"))
        );
    }

    #[test]
    fn unknown_and_mixed_flags_are_refused() {
        assert_eq!(
            parse(args(&["--frobnicate"])),
            Err(Error::Unknown(String::from("--frobnicate")))
        );
        assert_eq!(
            parse(args(&["--viewer", "--headless"])),
            Err(Error::RoleFlagsMixed)
        );
    }

    #[test]
    fn the_probe_takes_seconds_and_an_optional_file() {
        let invocation = parse(args(&["--perf-probe", "5"])).unwrap();
        let probe = invocation.engine.probe.unwrap();
        assert_eq!((probe.seconds, probe.out), (5, None));

        let invocation = parse(args(&[
            "--perf-probe",
            "0",
            "--perf-probe-out",
            r"C:\t\p.json",
        ]))
        .unwrap();
        let probe = invocation.engine.probe.unwrap();
        assert_eq!(probe.out, Some(PathBuf::from(r"C:\t\p.json")));
    }

    #[test]
    fn the_probe_accepts_a_data_dir_without_headless() {
        let invocation = parse(args(&["--perf-probe", "0", "--data-dir", r"C:	"])).unwrap();
        assert_eq!(invocation.role, Role::Engine);
    }

    #[test]
    fn bad_probe_arguments_are_refused() {
        assert_eq!(
            parse(args(&["--perf-probe", "soon"])),
            Err(Error::BadSeconds(String::from("soon")))
        );
        assert_eq!(
            parse(args(&["--perf-probe"])),
            Err(Error::MissingValue("--perf-probe"))
        );
        assert_eq!(
            parse(args(&["--perf-probe-out", "x"])),
            Err(Error::OrphanFlag("--perf-probe-out"))
        );
    }

    #[test]
    fn tray_is_an_addition_to_headless() {
        let invocation = parse(args(&["--headless", "--tray"])).unwrap();
        assert!(invocation.engine.tray);
        assert_eq!(parse(args(&["--tray"])), Err(Error::OrphanFlag("--tray")));
    }

    #[test]
    fn ping_takes_only_a_data_dir() {
        assert_eq!(parse(args(&["--ipc-ping"])).unwrap().role, Role::Ping);
        let pinged = parse(args(&["--ipc-ping", "--data-dir", r"C:	"])).unwrap();
        assert_eq!(pinged.engine.data_dir, Some(PathBuf::from(r"C:	")));
        assert_eq!(
            parse(args(&["--ipc-ping", "--headless"])),
            Err(Error::RoleFlagsMixed)
        );
        assert_eq!(
            parse(args(&["--ipc-ping", "--viewer"])),
            Err(Error::RoleFlagsMixed)
        );
    }

    #[test]
    fn the_viewer_takes_a_data_dir_and_a_probe() {
        let invocation = parse(args(&[
            "--viewer",
            "--data-dir",
            r"C:\t\pb",
            "--viewer-probe",
            "10",
            "--perf-probe-out",
            r"C:\t\v.json",
        ]))
        .unwrap();
        assert_eq!(invocation.role, Role::Viewer);
        assert_eq!(invocation.engine.data_dir, Some(PathBuf::from(r"C:\t\pb")));
        let probe = invocation.viewer_probe.unwrap();
        assert_eq!(probe.seconds, 10);
        assert_eq!(probe.out, Some(PathBuf::from(r"C:\t\v.json")));
        assert!(!probe.scroll);
        assert_eq!(parse(args(&["--viewer"])).unwrap().viewer_probe, None);
    }

    #[test]
    fn the_scroll_probe_needs_a_viewer_probe() {
        let invocation = parse(args(&[
            "--viewer",
            "--viewer-probe",
            "20",
            "--viewer-probe-scroll",
        ]))
        .unwrap();
        let probe = invocation.viewer_probe.unwrap();
        assert_eq!(probe.seconds, 20);
        assert!(probe.scroll);
        assert_eq!(
            parse(args(&["--viewer", "--viewer-probe-scroll"])),
            Err(Error::OrphanFlag("--viewer-probe-scroll"))
        );
    }

    #[test]
    fn viewer_flags_belong_to_the_viewer_alone() {
        assert_eq!(
            parse(args(&["--viewer-probe", "5"])),
            Err(Error::OrphanFlag("--viewer-probe"))
        );
        assert_eq!(
            parse(args(&["--viewer", "--viewer-probe", "soon"])),
            Err(Error::BadSeconds(String::from("soon")))
        );
        assert_eq!(
            parse(args(&["--viewer", "--viewer-probe"])),
            Err(Error::MissingValue("--viewer-probe"))
        );
        assert_eq!(
            parse(args(&["--viewer", "--perf-probe", "5"])),
            Err(Error::RoleFlagsMixed)
        );
        assert_eq!(
            parse(args(&["--viewer", "--perf-probe-out", "x"])),
            Err(Error::OrphanFlag("--perf-probe-out"))
        );
    }

    #[test]
    fn diagnostics_is_its_own_role_and_full_belongs_to_it() {
        let invocation = parse(args(&["--diagnostics", "--full"])).unwrap();
        assert_eq!(invocation.role, Role::Diagnostics);
        assert!(invocation.full);
        assert_eq!(parse(args(&["--full"])), Err(Error::OrphanFlag("--full")));
        assert_eq!(
            parse(args(&["--diagnostics", "--headless"])),
            Err(Error::RoleFlagsMixed)
        );
        assert_eq!(
            parse(args(&["--diagnostics", "--viewer"])),
            Err(Error::RoleFlagsMixed)
        );
    }

    /// #629: `--tab` names a viewer tab and needs `--viewer`.
    #[test]
    fn the_viewer_takes_a_tab() {
        let invocation = parse(args(&["--viewer", "--tab", "settings"])).unwrap();
        assert_eq!(invocation.viewer_tab.as_deref(), Some("settings"));
        assert_eq!(
            parse(args(&["--viewer", "--tab", "nope"])),
            Err(Error::UnknownTab(String::from("nope")))
        );
        assert_eq!(
            parse(args(&["--tab", "log"])),
            Err(Error::OrphanFlag("--tab"))
        );
    }
}
