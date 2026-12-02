//! The eframe application (#65). Windows only: the window and the renderer
//! come from eframe, the frame and the state it shows from [`crate::shell`]
//! and [`crate::link`], which build and test on every host.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui;
use peekbuddy_core::ipc::Command;
use peekbuddy_core::perf::{Milestone, Role as PerfRole};
use peekbuddy_core::settings::{self, Context, Loaded, Settings};
use peekbuddy_win::chrome;
use peekbuddy_win::perf::{record, since_process_create_us};
use peekbuddy_win::signal::Signal;
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

use crate::changes::{ChangesAction, ChangesPanel};
use crate::filterspec::FilterSpec;
use crate::geometry::{self, PxRect};
use crate::gpu::{self, Adapter};
use crate::link::{Link, LinkEvent, LinkState, Timing};
use crate::link_win::PipeConnector;
use crate::onboarding::{Onboarding, OnboardingAction};
use crate::order::Order;
use crate::saves::Saves;
use crate::settings_ui::{SettingsAction, SettingsScreen};
use crate::shell::{Shell, ShellAction};
use crate::shellpath;
use crate::source::StoreSource;
use crate::stats::StatsPanel;
use crate::view::{LogView, ViewEvent};
use crate::watches::{Tab, WatchAction, WatchPanel};
use crate::{Options, Probe, theme};

/// How often the watch list is asked for while the Watches tab is open.
const WATCH_REFRESH: Duration = Duration::from_secs(2);

/// How long after the engine went away the restart starts a new one: the
/// old process needs a moment to release its mutex. A second try follows if
/// the engine does not come back.
const RESTART_DELAY: Duration = Duration::from_millis(1500);

/// Which screen asked for a watch command, so the answer goes back to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Tab,
    Onboarding,
}

/// Today in the user's time zone, for the warning before retention removes a
/// day with markers in it.
fn today() -> peekbuddy_store::segment::DayKey {
    let (year, month, day) = peekbuddy_win::localtime::local_day(crate::view::filetime_now());
    peekbuddy_store::segment::DayKey { year, month, day }
}

/// The size of the files in `dir`, not looking further down.
fn directory_size(dir: &Path) -> u64 {
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.metadata().ok())
            .filter(std::fs::Metadata::is_file)
            .map(|metadata| metadata.len())
            .sum()
    })
}

/// Opens `dir` in Explorer.
fn open_folder(dir: &Path) {
    let parameters = format!("\"{}\"", dir.display());
    std::thread::spawn(move || {
        let _ = peekbuddy_win::shell::explorer(&parameters);
    });
}

/// The log view of this run: the filter of the last run (text that no longer
/// parses is dropped), the columns and the details pane as they were left.
fn log_view(
    options: &Options,
    settings: &Settings,
    waker: &Arc<dyn Fn() + Send + Sync>,
) -> std::io::Result<LogView> {
    let spec = FilterSpec::parse(&settings.viewer.filter).unwrap_or_default();
    let roots = settings
        .watches
        .iter()
        .map(|watch| watch.path.clone())
        .collect();
    let mut view = LogView::new(
        Arc::new(StoreSource::new(&options.segments)),
        Arc::new(peekbuddy_win::localtime::utc_offset_seconds),
        Arc::clone(waker),
        spec,
        roots,
        &settings.view.columns,
    )?;
    view.set_details(!settings.viewer.details_hidden);
    view.set_compact(settings.viewer.compact);
    view.set_saved_filters(settings.viewer.saved_filters.clone());
    view.set_export_options(peekbuddy_core::export::Options {
        bom: settings.viewer.export_bom,
        excel_safe: settings.viewer.export_excel_safe,
    });
    view.set_order(if settings.viewer.oldest_first {
        Order::Ascending
    } else {
        Order::Descending
    });
    view.set_column_widths(&settings.viewer.column_widths);
    view.set_coalesce_ms(settings.view.coalesce_ms);
    view.set_export_dirs(options.segments.clone(), options.data_dir.join("exports"));
    view.set_hasher(Arc::new(peekbuddy_win::hash::sha256_file));
    Ok(view)
}

/// The settings screen, and the first-run screens when nothing is watched
/// yet and the user was never onboarded. A measuring run (the probe) goes
/// straight to the log.
fn first_screens(
    options: &Options,
    settings: &Settings,
    broken: bool,
) -> (SettingsScreen, Option<Onboarding>) {
    let screen = SettingsScreen::new(
        options.data_dir.display().to_string(),
        options.about.clone(),
    );
    // A file that does not load is not a fresh install (#619): its defaults
    // say nothing about whether the user was onboarded.
    let onboarding = (!broken
        && settings.watches.is_empty()
        && settings.general.first_run
        && options.probe.is_none())
    .then(Onboarding::default);
    (screen, onboarding)
}

/// What leaving the first-run screens, by finishing or skipping, writes into
/// the settings: the screens never come back (`first_run`), and autostart is
/// whatever the user chose, which is off unless they ticked it.
fn finish_onboarding(settings: &mut Settings, autostart: bool, presets: Vec<String>) {
    settings.general.first_run = false;
    settings.general.autostart = autostart;
    settings.filters.presets = presets;
}

/// The name in messages. The window title itself is `Options::title`;
/// Windows draws it, so it cannot carry the wordmark colours (#88).
const TITLE: &str = "PeekBuddy";

/// Lines of wheel per frame while the probe scrolls (the viewer-memory bench
/// uses the same): a page every frame or two.
const SCROLL_LINES: f32 = 40.0;
/// How long the probe scrolls one way before it turns round.
const SCROLL_SWEEP: Duration = Duration::from_millis(1500);

/// What the probe measures; filled by the probe thread and the app, written
/// when the window closes.
#[derive(Debug, Default)]
struct ProbeReport {
    first_frame_us: Option<u64>,
    idle_seconds: u64,
    idle_frames: Option<u64>,
    /// CPU time the process used in the idle window, in ms (#653): a worker
    /// that polls without a pause shows here and not in the frames.
    idle_cpu_ms: Option<u64>,
    adapter: Option<Adapter>,
    /// Who asked for the frames painted in the idle window, with counts
    /// (`file:line reason`): when a frame is painted that should not be, this
    /// says which call to look at.
    causes: BTreeMap<String, u32>,
    /// Seconds the log was scrolled (`--viewer-probe-scroll`), 0 when idle.
    scroll_seconds: u64,
    /// Microseconds between the starts of consecutive frames while scrolling.
    scroll_gaps_us: Vec<u64>,
    /// Microseconds the app spent in `ui` for each of those frames.
    scroll_work_us: Vec<u64>,
}

/// The `percent`-th percentile (nearest rank) of sorted `values`.
fn percentile(sorted: &[u64], percent: usize) -> Option<u64> {
    let rank = (sorted.len() * percent).div_ceil(100).max(1);
    sorted.get(rank - 1).copied()
}

fn json_string(text: &str) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl ProbeReport {
    fn to_json(&self, frames: u64) -> String {
        let number = |value: Option<u64>| value.map_or(String::from("null"), |v| v.to_string());
        let causes = format!(
            "{{{}}}",
            self.causes
                .iter()
                .map(|(cause, count)| format!("{}:{count}", json_string(cause)))
                .collect::<Vec<_>>()
                .join(",")
        );
        let (name, backend, device) = self.adapter.as_ref().map_or(
            (
                String::from("null"),
                String::from("null"),
                String::from("null"),
            ),
            |a| {
                (
                    json_string(&a.name),
                    json_string(&a.backend),
                    json_string(&a.device_type),
                )
            },
        );
        let mut gaps = self.scroll_gaps_us.clone();
        gaps.sort_unstable();
        let mut work = self.scroll_work_us.clone();
        work.sort_unstable();
        let scroll = format!(
            "{{\"seconds\":{},\"frames\":{},\"frame_us_p50\":{},\"frame_us_p95\":{},\
             \"frame_us_p99\":{},\"frame_us_max\":{},\"ui_us_p50\":{},\"ui_us_p95\":{},\
             \"ui_us_p99\":{},\"ui_us_max\":{}}}",
            self.scroll_seconds,
            gaps.len(),
            number(percentile(&gaps, 50)),
            number(percentile(&gaps, 95)),
            number(percentile(&gaps, 99)),
            number(gaps.last().copied()),
            number(percentile(&work, 50)),
            number(percentile(&work, 95)),
            number(percentile(&work, 99)),
            number(work.last().copied()),
        );
        format!(
            "{{\"role\":\"viewer\",\"frames\":{frames},\"first_frame_us\":{},\
             \"idle_seconds\":{},\"idle_frames\":{},\"idle_cpu_ms\":{},\"adapter\":{name},\
             \"backend\":{backend},\"device_type\":{device},\"causes\":{causes},\
             \"scroll\":{scroll}}}\n",
            number(self.first_frame_us),
            self.idle_seconds,
            self.idle_frames
                .map_or(String::from("null"), |frames| frames.to_string()),
            number(self.idle_cpu_ms),
        )
    }
}

/// What the viewer found in `settings.toml` (#619).
#[derive(Debug)]
enum SettingsFile {
    /// The file loads.
    Valid(Box<Settings>),
    /// There is no file yet.
    Missing,
    /// The file does not load (invalid, newer than this build, unreadable):
    /// the first problem, with its position where known. The viewer never
    /// writes over such a file.
    Broken(String),
}

impl SettingsFile {
    fn read(data_dir: &Path) -> Self {
        let text = match std::fs::read(data_dir.join("settings.toml")) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => return Self::Broken(String::from("the file is not valid UTF-8")),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Self::Missing,
            Err(error) => return Self::Broken(format!("the file could not be read: {error}")),
        };
        let context = Context {
            data_dir: data_dir.to_string_lossy().into_owned(),
            export_dir: None,
        };
        match settings::load(&text, &context) {
            Loaded::Ok { settings, .. } => Self::Valid(settings),
            Loaded::TooNew { version, .. } => {
                Self::Broken(format!("version {version} is newer than this build reads"))
            }
            Loaded::Invalid(problems) => Self::Broken(
                problems
                    .first()
                    .map_or_else(|| String::from("the file is invalid"), ToString::to_string),
            ),
        }
    }

    /// The problem, when the file does not load.
    fn problem(&self) -> Option<String> {
        match self {
            Self::Broken(problem) => Some(problem.clone()),
            Self::Valid(_) | Self::Missing => None,
        }
    }

    /// The settings a save starts from: the file, or the defaults when there
    /// is none. A file that does not load is never the base of a write: the
    /// watches and rules in it would be lost.
    fn base_for_save(self) -> Result<Settings, String> {
        match self {
            Self::Valid(settings) => Ok(*settings),
            Self::Missing => Ok(Settings::default()),
            Self::Broken(problem) => Err(format!(
                "settings.toml has a problem and is not changed until it is fixed: {problem}"
            )),
        }
    }
}

/// The settings of the data directory; `None` when the file is missing or
/// does not load (browsing still works with the defaults).
/// Saves that write `settings.toml` in `data_dir` and log to its viewer log.
fn saves_for(data_dir: &Path) -> Saves {
    let (file, log_dir) = (data_dir.join("settings.toml"), data_dir.to_path_buf());
    Saves::new(
        Arc::new(move |text: &str| {
            peekbuddy_win::atomic::write_atomic(&file, text.as_bytes())
                .map_err(|error| error.to_string())
        }),
        Arc::new(move |line: &str| append_log(&log_dir, line)),
    )
}

fn load_settings(data_dir: &Path) -> Option<Settings> {
    match SettingsFile::read(data_dir) {
        SettingsFile::Valid(settings) => Some(*settings),
        SettingsFile::Missing | SettingsFile::Broken(_) => None,
    }
}

fn window_handle(frame: &eframe::Frame) -> Option<isize> {
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

fn append_log(data_dir: &Path, line: &str) {
    use std::io::Write as _;

    let logs = data_dir.join("logs");
    let path = logs.join("viewer.log");
    // A log that never grows past 64 KiB: start over when it is full.
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 64 * 1024) {
        let _ = std::fs::remove_file(&path);
    }
    if std::fs::create_dir_all(&logs).is_err() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

struct ViewerApp {
    options: Options,
    shell: Shell,
    link: Link,
    view: LogView,
    tab: Tab,
    panel: WatchPanel,
    changes: ChangesPanel,
    stats: StatsPanel,
    /// Tags of the marker commands, whose answer belongs on the Changes tab.
    marker_tags: std::collections::HashSet<u64>,
    settings_screen: SettingsScreen,
    /// The first-run screens, while they are shown.
    onboarding: Option<Onboarding>,
    /// The tag of the settings save the engine has not answered yet.
    settings_tag: Option<u64>,
    /// The saves of the grid and the window in flight (#660).
    saves: Saves,
    /// A theme to switch to on the next frame (after a save).
    theme_pending: Option<settings::Theme>,
    /// The diagnostics text, while the exe collects it.
    diagnostics: Option<Receiver<String>>,
    /// Which screen opened the folder picker.
    picker_origin: Origin,
    /// Tags of the commands whose answer belongs on a watch screen.
    watch_tags: HashMap<u64, Origin>,
    next_refresh: Instant,
    /// When to start the engine again after a requested restart.
    restart_due: Option<Instant>,
    /// The folder picker's thread, while its dialog is open.
    picker: Option<Receiver<std::io::Result<Vec<String>>>>,
    /// The "Save as" dialog of an export, while it is open (#650).
    save_target: Option<(
        peekbuddy_core::export::Format,
        Receiver<std::io::Result<Option<String>>>,
    )>,
    /// Wakes the UI from another thread.
    waker: Arc<dyn Fn() + Send + Sync>,
    settings: Settings,
    /// Set by the thread that waits for a second launch.
    show_requested: Arc<AtomicBool>,
    /// A second launch asked for the Settings tab (#629).
    settings_requested: Arc<AtomicBool>,
    frames: Arc<AtomicU64>,
    /// True while the probe counts idle frames.
    idle_window: Arc<AtomicBool>,
    /// True while the probe scrolls the log and times the frames.
    scroll_window: Arc<AtomicBool>,
    /// When the scroll window began, and when the last frame of it started.
    scroll_clock: Option<(Instant, Instant)>,
    /// When the `ui` of the frame being timed began.
    ui_began: Option<Instant>,
    hwnd: Option<isize>,
    placed: bool,
    /// The last rectangle the window had while neither maximized nor
    /// minimized: what is remembered when it closes.
    normal: Option<PxRect>,
    title_dark: Option<bool>,
    first_frame_done: bool,
    report: Arc<Mutex<ProbeReport>>,
}

impl ViewerApp {
    fn place_window(&mut self, hwnd: isize) {
        let areas: Vec<PxRect> = chrome::work_areas()
            .into_iter()
            .map(|r| PxRect {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            })
            .collect();
        let Some(placement) = geometry::restore(&self.settings.viewer, &areas) else {
            return;
        };
        let rect = chrome::Rect {
            left: placement.rect.left,
            top: placement.rect.top,
            right: placement.rect.right,
            bottom: placement.rect.bottom,
        };
        if let Err(error) = chrome::place(hwnd, rect, placement.maximized) {
            append_log(
                &self.options.data_dir,
                &format!("could not place the window: {error}"),
            );
        }
    }

    fn sync_title_bar(&mut self, ctx: &egui::Context, hwnd: isize) {
        let dark = ctx.theme() == egui::Theme::Dark;
        if self.title_dark == Some(dark) {
            return;
        }
        self.title_dark = Some(dark);
        // `Unsupported` (Windows 10 before 19041) is not an error.
        if let Err(error) = chrome::set_dark_title_bar(hwnd, dark) {
            append_log(&self.options.data_dir, &format!("title bar: {error}"));
        }
    }

    fn track_window(&mut self, hwnd: isize) {
        if !chrome::is_maximized(hwnd)
            && !chrome::is_minimized(hwnd)
            && let Some(r) = chrome::window_rect(hwnd)
        {
            self.normal = Some(PxRect {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            });
        }
    }

    fn handle(&mut self, event: LinkEvent) {
        match event {
            LinkEvent::State(state) => {
                match &state {
                    LinkState::Connected { .. } => {
                        self.panel.restarting = false;
                        self.restart_due = None;
                        self.link.request_watches();
                    }
                    LinkState::Gone => {
                        if self.panel.restarting {
                            self.restart_due = Some(Instant::now() + RESTART_DELAY);
                        }
                        self.panel.set_offline(&self.settings.watches);
                    }
                    _ => {}
                }
                self.shell.link = state;
            }
            LinkEvent::Result { tag, ok, message } => {
                if self.saves.answered(tag, ok, &message) {
                    // A save of the grid or the window (#660).
                } else if self.marker_tags.remove(&tag) {
                    // Said on every tab: Ctrl+M works from all of them (#646).
                    self.shell.notice = Some((ok, format!("Mark now: {message}")));
                    self.changes.on_result(ok, &message);
                } else if let Some(origin) = self.watch_tags.remove(&tag) {
                    match origin {
                        Origin::Tab => self.panel.on_result(ok, &message),
                        Origin::Onboarding => {
                            if let Some(onboarding) = &mut self.onboarding {
                                onboarding.adder.on_result(ok, &message);
                            }
                        }
                    }
                    // Removing a watch can change the rules that name it
                    // (#617): the panel and the settings form read them back.
                    if ok
                        && let Some(saved) = load_settings(&self.options.data_dir)
                        && saved.rules != self.settings.rules
                    {
                        self.panel.rules.clone_from(&saved.rules);
                        self.settings.rules.clone_from(&saved.rules);
                        self.settings_screen.load(&self.settings);
                    }
                    self.link.request_watches();
                } else if self.settings_tag == Some(tag) {
                    self.settings_tag = None;
                    let saved = load_settings(&self.options.data_dir);
                    self.settings_screen.on_result(ok, &message, saved.as_ref());
                    if let (true, Some(saved)) = (ok, saved) {
                        self.theme_pending = Some(saved.general.theme);
                        self.view.set_coalesce_ms(saved.view.coalesce_ms);
                        self.panel.rules.clone_from(&saved.rules);
                        // Markers near their deletion follow the new cap (#643).
                        self.changes.set_max_age_days(saved.store.max_age_days);
                        self.settings = saved;
                    }
                }
            }
            LinkEvent::Watches(list) => {
                // The Log's Watch filter offers a folder added a moment ago
                // (#643).
                self.view
                    .set_roots(list.iter().map(|watch| watch.path.clone()).collect());
                self.panel.set_watches(list);
            }
            LinkEvent::Pushed(_) => {}
        }
    }

    /// Carries out what the user asked for on a watch screen.
    fn watch_action(&mut self, action: WatchAction, origin: Origin) {
        let command = match action {
            WatchAction::Add {
                path,
                recursive,
                confirmed,
            } => Command::AddWatch {
                path,
                recursive,
                confirmed,
            },
            WatchAction::SetOptions { id, options } => Command::SetWatchOptions { id, options },
            WatchAction::Remove(id) => Command::RemoveWatch { id },
            WatchAction::SetPaused { id, paused } => Command::SetWatchPaused { id, paused },
            WatchAction::Browse => {
                self.browse(origin);
                return;
            }
            WatchAction::RestartEngine => {
                self.panel.restarting = true;
                self.link.stop_engine();
                return;
            }
        };
        let tag = self.link.send(command);
        self.watch_tags.insert(tag, origin);
    }

    /// Ctrl+M: mark the moment, from any screen but the first-run ones.
    fn mark_shortcut(&self, ui: &egui::Ui) -> bool {
        self.onboarding.is_none()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::M))
    }

    /// Carries out what the user asked for on the Changes tab.
    fn changes_action(&mut self, action: ChangesAction) {
        let command = match action {
            // The engine names it with the time.
            ChangesAction::MarkNow => Command::MarkNow {
                name: String::new(),
            },
            ChangesAction::Rename { event_id, name } => Command::RenameMarker { event_id, name },
            ChangesAction::ShowRows { dir, name } => {
                self.view.show_path(&dir, &name);
                self.tab = Tab::Log;
                return;
            }
        };
        let tag = self.link.send(command);
        self.marker_tags.insert(tag);
    }

    /// Opens the folder picker on a thread of its own.
    fn browse(&mut self, origin: Origin) {
        if self.picker.is_some() {
            return;
        }
        self.picker_origin = origin;
        let owner = self.hwnd.unwrap_or(0);
        let (sender, receiver) = std::sync::mpsc::channel();
        let waker = self.waker.clone();
        let started = std::thread::Builder::new()
            .name(String::from("folder-picker"))
            .spawn(move || {
                let _ = sender.send(peekbuddy_win::picker::pick_folders(
                    owner,
                    "Choose the folders to watch",
                ));
                waker();
            });
        if started.is_ok() {
            self.picker = Some(receiver);
        }
    }

    /// Takes the picker's answer, if it is there: each folder goes to the
    /// engine, which decides; cancelling changes nothing.
    fn picked(&mut self) {
        let Some(receiver) = &self.picker else {
            return;
        };
        let folders = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Ok(Vec::new()),
        };
        self.picker = None;
        match folders {
            Ok(folders) => {
                let origin = self.picker_origin;
                for folder in folders {
                    let action = match (origin, &mut self.onboarding) {
                        (Origin::Onboarding, Some(onboarding)) => onboarding.adder.picked(folder),
                        _ => self.panel.picked(folder),
                    };
                    self.watch_action(action, origin);
                }
            }
            Err(error) => append_log(
                &self.options.data_dir,
                &format!("the folder picker failed: {error}"),
            ),
        }
    }

    /// Saves a change of the settings: through the engine when it runs (it
    /// validates and owns the file), else after the same validation here.
    fn save_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        let file = SettingsFile::read(&self.options.data_dir);
        self.shell.settings_problem = file.problem();
        let mut current = match file.base_for_save() {
            Ok(current) => current,
            Err(why) => {
                self.settings_screen.on_result(false, &why, None);
                return;
            }
        };
        change(&mut current);
        let Ok(text) = settings::to_toml(&current) else {
            return;
        };
        if self.shell.link.is_connected() {
            let tag = self.link.send(Command::ApplySettings { toml: text });
            self.settings_tag = Some(tag);
            return;
        }
        let context = Context {
            data_dir: self.options.data_dir.to_string_lossy().into_owned(),
            export_dir: None,
        };
        match settings::load(&text, &context) {
            Loaded::Ok { .. } => {
                let path = self.options.data_dir.join("settings.toml");
                match peekbuddy_win::atomic::write_atomic(&path, text.as_bytes()) {
                    Ok(()) => {
                        self.settings_screen.on_result(
                            true,
                            "the engine is not running; it reads the file when it starts",
                            Some(&current),
                        );
                        self.theme_pending = Some(current.general.theme);
                        self.view.set_coalesce_ms(current.view.coalesce_ms);
                        self.panel.rules.clone_from(&current.rules);
                        self.settings = current;
                    }
                    Err(error) => self.settings_screen.on_result(
                        false,
                        &format!("could not write settings.toml: {error}"),
                        None,
                    ),
                }
            }
            Loaded::TooNew { version, .. } => self.settings_screen.on_result(
                false,
                &format!("version {version} is newer than this build reads"),
                None,
            ),
            Loaded::Invalid(problems) => {
                let text = problems
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                self.settings_screen.on_result(false, &text, None);
            }
        }
    }

    /// Starts on the tab of `--tab` (#629); the Settings tab gets its form
    /// filled.
    fn start_on(&mut self, tab: Option<Tab>) {
        match tab {
            Some(Tab::Settings) => self.go_to_settings(),
            Some(tab) if self.onboarding.is_none() => self.tab = tab,
            _ => {}
        }
    }

    /// Switches to the Settings tab with its form filled (#629).
    fn go_to_settings(&mut self) {
        if self.onboarding.is_none() && self.tab != Tab::Settings {
            self.tab = Tab::Settings;
            self.open_settings();
        }
    }

    /// Fills the settings screen when its tab opens.
    fn open_settings(&mut self) {
        let file = SettingsFile::read(&self.options.data_dir);
        self.shell.settings_problem = file.problem();
        let settings = file.base_for_save().unwrap_or_default();
        // A form with unsaved changes stays as it is (#640).
        self.settings_screen.open(&settings);
        self.settings_screen
            .set_usage(directory_size(&self.options.segments));
    }

    fn settings_action(&mut self, action: SettingsAction) {
        match action {
            SettingsAction::Apply(edit) => self.save_settings(|settings| edit.apply_to(settings)),
            SettingsAction::OpenDataFolder => open_folder(&self.options.data_dir),
            SettingsAction::ShowDiagnostics => self.collect_diagnostics(),
            SettingsAction::ShowOnboarding => {
                self.onboarding = Some(Onboarding::reopened(
                    self.settings.general.autostart,
                    &self.settings.filters.presets,
                ));
            }
        }
    }

    fn onboarding_action(&mut self, action: OnboardingAction) {
        match action {
            OnboardingAction::Watch(action) => self.watch_action(action, Origin::Onboarding),
            OnboardingAction::Finish { autostart, presets } => {
                self.save_settings(|settings| finish_onboarding(settings, autostart, presets));
                self.onboarding = None;
                self.tab = Tab::Log;
            }
        }
    }

    /// Runs `peekbuddy --diagnostics` (the text support asks for) on a thread
    /// and hands the text to the preview.
    fn collect_diagnostics(&mut self) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let exe = self.options.exe.clone();
        let mut args = vec![std::ffi::OsString::from("--diagnostics")];
        if let Some(position) = self
            .options
            .engine_args
            .iter()
            .position(|arg| arg == "--data-dir")
        {
            args.extend(
                self.options
                    .engine_args
                    .iter()
                    .skip(position)
                    .take(2)
                    .cloned(),
            );
        }
        let waker = self.waker.clone();
        let started = std::thread::Builder::new()
            .name(String::from("diagnostics"))
            .spawn(move || {
                let text = std::process::Command::new(exe)
                    .args(args)
                    .output()
                    .map_or_else(
                        |error| format!("could not run the diagnostics: {error}"),
                        |output| String::from_utf8_lossy(&output.stdout).into_owned(),
                    );
                let _ = sender.send(text);
                waker();
            });
        if started.is_ok() {
            self.diagnostics = Some(receiver);
        } else {
            self.settings_screen
                .set_diagnostics(Some(String::from("could not start the diagnostics")));
        }
    }

    /// Takes the diagnostics text when it is ready.
    fn diagnostics_ready(&mut self) {
        let Some(receiver) = &self.diagnostics else {
            return;
        };
        match receiver.try_recv() {
            Ok(text) => {
                self.diagnostics = None;
                self.settings_screen.set_diagnostics(Some(text));
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.diagnostics = None;
                self.settings_screen.set_diagnostics(None);
            }
        }
    }

    /// Starts the engine again once a requested restart is due.
    fn restart_step(&mut self) {
        let Some(due) = self.restart_due else {
            return;
        };
        if Instant::now() >= due && matches!(self.shell.link, LinkState::Gone) {
            self.start_engine();
            self.restart_due = Some(Instant::now() + 2 * RESTART_DELAY);
        }
    }

    fn start_engine(&self) {
        // A failure shows as the banner staying where it is.
        let _ = std::process::Command::new(&self.options.exe)
            .args(&self.options.engine_args)
            .spawn();
        self.link.reconnect();
    }

    /// Changes `settings.toml` with `change` and saves it: through the engine
    /// when it runs (it owns the file), else directly. `what` names the change
    /// in the log when it fails. Nothing waits here (#660): the answer comes
    /// with the link events, and a file is written on a thread of its own.
    fn update_settings(&mut self, what: &str, change: impl FnOnce(&mut Settings)) {
        let data_dir = &self.options.data_dir;
        let Some(mut current) = self.saves.base(|| load_settings(data_dir)) else {
            return;
        };
        let before = current.clone();
        change(&mut current);
        if current == before {
            return;
        }
        let Ok(text) = settings::to_toml(&current) else {
            return;
        };
        if self.shell.link.is_connected() {
            let tag = self
                .link
                .send(Command::ApplySettings { toml: text.clone() });
            self.saves.sent(tag, current, text, what, Instant::now());
        } else {
            self.saves.write(current, text, what);
        }
    }

    /// Carries out what the grid asked for.
    fn view_event(&mut self, event: ViewEvent) {
        match event {
            ViewEvent::ColumnsChanged(names) => {
                self.update_settings("the columns", |settings| settings.view.columns = names);
            }
            ViewEvent::DetailsToggled(open) => {
                self.update_settings("the details pane", |settings| {
                    settings.viewer.details_hidden = !open;
                });
            }
            ViewEvent::CompactToggled(on) => {
                self.update_settings("the compact view", |settings| {
                    settings.viewer.compact = on;
                });
            }
            ViewEvent::OrderChanged(order) => {
                self.update_settings("the sort order", |settings| {
                    settings.viewer.oldest_first = order == Order::Ascending;
                });
            }
            ViewEvent::ColumnWidthsChanged(widths) => {
                self.update_settings("the column widths", |settings| {
                    settings.viewer.column_widths = widths;
                });
            }
            ViewEvent::Open { path, select } => open_in_explorer(path, select),
            ViewEvent::SavedFiltersChanged(saved) => {
                self.update_settings("the saved filters", |settings| {
                    settings.viewer.saved_filters = saved;
                });
            }
            ViewEvent::ExportOptionsChanged(options) => {
                self.update_settings("the export options", |settings| {
                    settings.viewer.export_bom = options.bom;
                    settings.viewer.export_excel_safe = options.excel_safe;
                });
            }
            ViewEvent::SaveAs {
                format,
                folder,
                file_name,
            } => self.save_as(format, &folder, file_name),
        }
    }

    /// Asks where to save an export, on a thread of its own (#650).
    fn save_as(
        &mut self,
        format: peekbuddy_core::export::Format,
        folder: &Path,
        file_name: String,
    ) {
        if self.save_target.is_some() {
            return;
        }
        let owner = self.hwnd.unwrap_or(0);
        let folder = folder.to_string_lossy().into_owned();
        let extension = crate::exporter::extension(format);
        let (sender, receiver) = std::sync::mpsc::channel();
        let waker = self.waker.clone();
        let started = std::thread::Builder::new()
            .name(String::from("save-as"))
            .spawn(move || {
                // The exports folder may not exist yet; the dialog opens there.
                let _ = std::fs::create_dir_all(&folder);
                let _ = sender.send(peekbuddy_win::picker::pick_save_file(
                    owner,
                    "Save the export as",
                    &folder,
                    &file_name,
                    extension,
                ));
                waker();
            });
        if started.is_ok() {
            self.save_target = Some((format, receiver));
        }
    }

    /// Takes the "Save as" answer, if it is there.
    fn saved_as(&mut self) {
        let Some((format, receiver)) = &self.save_target else {
            return;
        };
        let format = *format;
        let answer = match receiver.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Ok(None),
        };
        self.save_target = None;
        match answer {
            Ok(Some(path)) => self.view.export_to(std::path::PathBuf::from(path), format),
            Ok(None) => {}
            Err(error) => append_log(
                &self.options.data_dir,
                &format!("the save dialog failed: {error}"),
            ),
        }
    }

    /// Remembers the window.
    fn save_window(&mut self) {
        let rect = self.normal;
        let maximized = self.hwnd.is_some_and(chrome::is_maximized);
        let filter = self.view.filter_text();
        self.update_settings("the window", |settings| {
            if let Some(rect) = rect {
                settings.viewer = geometry::remember(settings.viewer.clone(), rect, maximized);
            }
            settings.viewer.filter = filter;
        });
    }

    /// Records who asked for this frame (the probe's idle window).
    fn note_causes(&self, ctx: &egui::Context) {
        let mut report = self.report.lock().unwrap_or_else(PoisonError::into_inner);
        for cause in ctx.repaint_causes() {
            if report.causes.len() < 32 {
                let key = format!("{}:{} {}", cause.file, cause.line, cause.reason);
                *report.causes.entry(key).or_insert(0) += 1;
            }
        }
        // egui repaints at once when it has input events: say which.
        ctx.input(|input| {
            for event in &input.events {
                let text = format!("{event:?}");
                let name = text.split(['(', ' ', '{']).next().unwrap_or_default();
                if report.causes.len() < 32 {
                    *report.causes.entry(format!("event {name}")).or_insert(0) += 1;
                }
            }
        });
    }

    /// What the probe notes when a frame begins: who asked for it while the
    /// window is idle, and the timing of it while the log is scrolled.
    fn probe_frame_start(&mut self, ctx: &egui::Context) {
        if self.idle_window.load(Ordering::Relaxed) {
            self.note_causes(ctx);
        }
        self.time_scroll_frame(ctx);
    }

    /// While the probe scrolls: records the time since the previous frame
    /// and asks for the next one at once, so the gaps are what the renderer
    /// and the presentation need, not what the app waits for.
    fn time_scroll_frame(&mut self, ctx: &egui::Context) {
        if !self.scroll_window.load(Ordering::Relaxed) {
            self.scroll_clock = None;
            return;
        }
        let now = Instant::now();
        self.ui_began = Some(now);
        let (began, last) = self.scroll_clock.unwrap_or((now, now));
        self.scroll_clock = Some((began, now));
        if last != now {
            let gap = u64::try_from(now.duration_since(last).as_micros()).unwrap_or(u64::MAX);
            self.report
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .scroll_gaps_us
                .push(gap);
        }
        ctx.request_repaint();
    }

    /// The end of a timed frame: what the app itself spent in `ui`, which is
    /// the frame time of the budget; the gaps between frames also hold the
    /// wait for the display.
    fn note_ui_work(&mut self) {
        if let Some(began) = self.ui_began.take() {
            let work = u64::try_from(began.elapsed().as_micros()).unwrap_or(u64::MAX);
            self.report
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .scroll_work_us
                .push(work);
        }
    }

    fn write_report(&self) {
        let Some(probe) = &self.options.probe else {
            return;
        };
        let json = self
            .report
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .to_json(self.frames.load(Ordering::Relaxed));
        if let Some(path) = &probe.out {
            let _ = std::fs::write(path, json);
        } else {
            use std::io::Write as _;
            let _ = std::io::stdout().write_all(json.as_bytes());
        }
    }
}

impl eframe::App for ViewerApp {
    /// While the probe scrolls: the pointer over the middle of the window and
    /// a wheel of [`SCROLL_LINES`] lines a frame, down and back up in
    /// [`SCROLL_SWEEP`] long sweeps, as a user's hand would.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if !self.scroll_window.load(Ordering::Relaxed) {
            return;
        }
        let began = self
            .scroll_clock
            .map_or_else(Instant::now, |(began, _)| began);
        let sweep = (began.elapsed().as_millis() / SCROLL_SWEEP.as_millis()) % 2;
        let lines = if sweep == 0 {
            -SCROLL_LINES
        } else {
            SCROLL_LINES
        };
        if let Some(rect) = raw_input.screen_rect {
            raw_input
                .events
                .push(egui::Event::PointerMoved(rect.center()));
        }
        raw_input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.hwnd.is_none() {
            self.hwnd = window_handle(frame);
        }
        if let Some(hwnd) = self.hwnd {
            if !self.placed {
                self.placed = true;
                self.place_window(hwnd);
            }
            self.sync_title_bar(ctx, hwnd);
            self.track_window(hwnd);
        }
        while let Some(event) = self.link.poll() {
            self.handle(event);
        }
        // A save the engine leaves unanswered is written when it is due.
        let now = Instant::now();
        if let Some(due) = self.saves.tick(now) {
            ctx.request_repaint_after(due.saturating_duration_since(now));
        }
        self.view.set_shown(self.tab == Tab::Log);
        self.view.logic();
        self.picked();
        self.saved_as();
        self.diagnostics_ready();
        self.restart_step();
        if let Some(theme) = self.theme_pending.take() {
            ctx.set_theme(theme::preference(theme));
        }
        if self.settings_requested.swap(false, Ordering::AcqRel) {
            self.go_to_settings();
            self.show_requested.store(true, Ordering::Release);
        }
        if self.show_requested.swap(false, Ordering::AcqRel) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.frames.fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "tracy")]
        if let Some(client) = tracy_client::Client::running() {
            client.frame_mark();
        }
        self.probe_frame_start(ui.ctx());
        let mut view_events = Vec::new();
        let mut watch_actions = Vec::new();
        let mut changes_actions = Vec::new();
        let mut settings_actions = Vec::new();
        let mut onboarding_actions = Vec::new();
        let before = self.tab;
        let action = self.shell.show(ui, |ui| {
            if let Some(onboarding) = &mut self.onboarding {
                onboarding_actions = onboarding.show(ui, &self.panel.watches);
                return;
            }
            crate::watches::tabs(
                ui,
                &mut self.tab,
                self.panel.watches.len(),
                self.panel.attention(),
            );
            match self.tab {
                Tab::Log => view_events = self.view.show(ui),
                Tab::Watches => watch_actions = self.panel.show(ui),
                Tab::Changes => changes_actions = self.changes.show(ui),
                Tab::Stats => self.stats.show(ui),
                Tab::Settings => settings_actions = self.settings_screen.show(ui),
            }
        });
        if before != Tab::Settings && self.tab == Tab::Settings {
            self.open_settings();
        }
        if self.tab == Tab::Watches && self.shell.link.is_connected() {
            let now = Instant::now();
            if now >= self.next_refresh {
                self.next_refresh = now + WATCH_REFRESH;
                self.link.request_watches();
            }
            ui.ctx().request_repaint_after(WATCH_REFRESH);
        }
        if self.mark_shortcut(ui) {
            changes_actions.push(ChangesAction::MarkNow);
        }
        for action in changes_actions {
            self.changes_action(action);
        }
        for action in watch_actions {
            self.watch_action(action, Origin::Tab);
        }
        for action in settings_actions {
            self.settings_action(action);
        }
        for action in onboarding_actions {
            self.onboarding_action(action);
        }
        for event in view_events {
            self.view_event(event);
        }
        match action {
            Some(ShellAction::StartEngine) => self.start_engine(),
            Some(ShellAction::Reconnect) => self.link.reconnect(),
            Some(ShellAction::OpenDataFolder) => open_folder(&self.options.data_dir),
            None => {}
        }
        // F7: ready is the first presented frame that already shows the
        // first page of rows (or knows there are none), not the first frame.
        if !self.first_frame_done && self.view.first_page_ready() {
            self.first_frame_done = true;
            let since = since_process_create_us();
            record(
                &self.options.table,
                Milestone::ViewerFirstFrame,
                PerfRole::Viewer,
                since,
            );
            let adapter = gpu::adapter(frame);
            if let Some(adapter) = &adapter {
                self.settings_screen.set_adapter(format!(
                    "{} / {} / {}",
                    adapter.name, adapter.backend, adapter.device_type
                ));
                let warning = if adapter.is_software() {
                    " (software rendering: WARP)"
                } else {
                    ""
                };
                append_log(
                    &self.options.data_dir,
                    &format!(
                        "viewer: adapter {} / {} / {}{warning}",
                        adapter.name, adapter.backend, adapter.device_type
                    ),
                );
            }
            let mut report = self.report.lock().unwrap_or_else(PoisonError::into_inner);
            report.first_frame_us = Some(since);
            report.adapter = adapter;
        }
        self.note_ui_work();
    }

    fn on_exit(&mut self, #[cfg(target_arch = "x86_64")] _gl: Option<&eframe::glow::Context>) {
        // A running export is cancelled and its partial file removed.
        self.view.cancel_export();
        self.save_window();
        // The window's place reaches the file before the process ends.
        let link = &self.link;
        self.saves.flush(|tag, left| link.wait_result(tag, left));
        self.write_report();
    }
}

/// Shows a path in Explorer on a thread of its own (a slow share must not
/// stall the window): the item selected, or its folder. A deleted item opens
/// the nearest folder that still exists. Only attributes are looked at; the
/// item is never opened.
fn open_in_explorer(path: String, select: bool) {
    std::thread::spawn(move || {
        let exists = |candidate: &Path| std::fs::symlink_metadata(candidate).is_ok();
        let item = shellpath::plain(&path);
        let parameters = if select && exists(Path::new(&item)) {
            format!("/select,\"{item}\"")
        } else {
            let folder = if select {
                item.clone()
            } else {
                shellpath::parent(&item).map_or_else(|| item.clone(), str::to_owned)
            };
            match shellpath::nearest_existing(&folder, exists) {
                Some(found) => format!("\"{}\"", found.display()),
                None => return,
            }
        };
        let _ = peekbuddy_win::shell::explorer(&parameters);
    });
}

/// What the probe thread does: wait for the first frame, let the window
/// settle, count the frames painted while nothing happens, then close.
fn spawn_probe(
    ctx: egui::Context,
    probe: &Probe,
    (frames, idle_window, scroll_window): (Arc<AtomicU64>, Arc<AtomicBool>, Arc<AtomicBool>),
    report: Arc<Mutex<ProbeReport>>,
) {
    let seconds = probe.seconds;
    let scroll = probe.scroll;
    std::thread::spawn(move || {
        let give_up = Instant::now() + Duration::from_secs(seconds + 60);
        while frames.load(Ordering::Relaxed) == 0 {
            if Instant::now() > give_up {
                // No window ever painted (no desktop): fail instead of hang.
                std::process::exit(3);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // The first frames run layout, AccessKit start-up and the first
        // page of whatever there is; the idle window starts after them. A
        // log of a million rows needs longer before its first page is in.
        std::thread::sleep(Duration::from_millis(if scroll { 5000 } else { 1500 }));
        if scroll {
            scroll_window.store(true, Ordering::Relaxed);
            // An idle window sleeps: the first frame of the scroll is asked
            // for, every later one by the frame before it.
            ctx.request_repaint();
            std::thread::sleep(Duration::from_secs(seconds));
            scroll_window.store(false, Ordering::Relaxed);
            report
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .scroll_seconds = seconds;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let before = frames.load(Ordering::Relaxed);
        let cpu_before = peekbuddy_win::perf::process_cpu_us();
        idle_window.store(true, Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs(seconds));
        idle_window.store(false, Ordering::Relaxed);
        let after = frames.load(Ordering::Relaxed);
        let cpu_after = peekbuddy_win::perf::process_cpu_us();
        {
            let mut report = report.lock().unwrap_or_else(PoisonError::into_inner);
            report.idle_seconds = seconds;
            report.idle_frames = Some(after.saturating_sub(before));
            report.idle_cpu_ms = Some(cpu_after.saturating_sub(cpu_before) / 1_000);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    });
}

/// Listens for second launches: one that asks for the window, and one that
/// asks for its Settings tab (#629). Returns their flags.
fn listen_for_launches(
    ctx: &egui::Context,
    show_signal: Signal,
    show_event: &str,
) -> std::io::Result<(Arc<AtomicBool>, Arc<AtomicBool>)> {
    let show = Arc::new(AtomicBool::new(false));
    spawn_show_listener(ctx.clone(), show_signal, Arc::clone(&show))?;
    let settings = Arc::new(AtomicBool::new(false));
    spawn_show_listener(
        ctx.clone(),
        Signal::open(&crate::settings_event(show_event))?,
        Arc::clone(&settings),
    )?;
    Ok((show, settings))
}

/// Waits for a second launch of the viewer and asks the window to come to
/// the front. Blocks in the kernel: an idle viewer has no wakeups from it.
fn spawn_show_listener(
    ctx: egui::Context,
    signal: Signal,
    requested: Arc<AtomicBool>,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name(String::from("show-viewer"))
        .spawn(move || {
            while let Ok(true) = signal.wait(None) {
                requested.store(true, Ordering::Release);
                ctx.request_repaint();
            }
        })
        .map(drop)
}

fn viewport(title: &str) -> egui::ViewportBuilder {
    // The real size and place are restored in `logic`, in pixels, because a
    // logical size here would be converted with the wrong monitor's scale.
    egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([1100.0, 700.0])
        .with_min_inner_size([640.0, 400.0])
        .with_icon(icon())
}

/// The window and taskbar icon: `assets/icon/peek.svg` of nobuddy.org, 64 px
/// as raw RGBA.
fn icon() -> egui::IconData {
    const SIZE: u32 = 64;
    egui::IconData {
        rgba: include_bytes!("../../../assets/icon/window-64.rgba").to_vec(),
        width: SIZE,
        height: SIZE,
    }
}

/// Runs the viewer window until it closes.
///
/// # Errors
///
/// The renderer or the window could not start: the user has been told in a
/// message box and the error is in `logs\viewer.log`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the viewer owns its options for as long as it runs, as the callers pass them"
)]
pub fn run(options: Options) -> std::io::Result<()> {
    let file = SettingsFile::read(&options.data_dir);
    let settings_problem = file.problem();
    let settings = file.base_for_save().unwrap_or_default();
    let data_dir = options.data_dir.clone();
    let mut failures = Vec::new();
    // The renderers in order of preference (ADR 0005): on x64 glow, then
    // wgpu when this machine has no OpenGL 2.0 driver (Remote Desktop without
    // GPU acceleration, a bare VM). A renderer that fails before the app is
    // created has not touched anything, so the next one gets a clean start.
    for &renderer in gpu::renderers() {
        let created = Arc::new(AtomicBool::new(false));
        let result = eframe::run_native(
            TITLE,
            gpu::native_options(renderer, viewport(&options.title)),
            creator(
                options.clone(),
                (settings.clone(), settings_problem.clone()),
                Signal::open(&options.show_event)?,
                Arc::clone(&created),
            ),
        );
        match result {
            Ok(()) => return Ok(()),
            Err(error) if !created.load(Ordering::Acquire) => {
                let line = format!("{renderer} could not start: {error}");
                append_log(&data_dir, &format!("viewer: {line}"));
                failures.push(line);
            }
            Err(error) => return fail(&data_dir, &error.to_string()),
        }
    }
    fail(&data_dir, &failures.join("\n"))
}

/// Closes the window when the volume of the exe or of the data folder is
/// going away (#85): a portable copy on a USB drive lets go of the drive, so
/// "Safely Remove Hardware" works once the engine has quit too.
fn close_with_own_volumes(ctx: egui::Context, data_dir: &Path) {
    peekbuddy_win::pnp::stop_with_own_volumes(
        data_dir,
        Arc::new(move || {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            ctx.request_repaint();
        }),
    );
}

/// The renderer or the window could not start: tells the user in a message
/// box and puts the error in the log.
fn fail(data_dir: &Path, error: &str) -> std::io::Result<()> {
    let text = format!("PeekBuddy could not open its window:\n\n{error}");
    append_log(data_dir, &format!("viewer failed to start: {error}"));
    chrome::error_box(TITLE, &text);
    Err(std::io::Error::other(error.to_owned()))
}

/// Builds the app once the renderer is up. `created` says that it ran, so a
/// failure before it can be retried with another renderer.
/// The Changes and Stats tabs over the segments of `options`.
fn panels(
    options: &Options,
    settings: &Settings,
    waker: &Arc<dyn Fn() + Send + Sync>,
) -> (ChangesPanel, StatsPanel) {
    let mut changes = ChangesPanel::new(
        options.segments.clone(),
        Arc::clone(waker),
        Arc::new(peekbuddy_win::localtime::utc_offset_seconds),
        (today, crate::view::filetime_now),
    );
    changes.set_max_age_days(settings.store.max_age_days);
    let stats = StatsPanel::new(
        options.segments.clone(),
        Arc::clone(waker),
        Arc::new(peekbuddy_win::localtime::utc_offset_seconds),
        crate::view::filetime_now,
    );
    (changes, stats)
}

fn creator(
    options: Options,
    (settings, settings_problem): (Settings, Option<String>),
    show_signal: Signal,
    created: Arc<AtomicBool>,
) -> eframe::AppCreator<'static> {
    Box::new(move |cc| {
        created.store(true, Ordering::Release);
        theme::install(&cc.egui_ctx);
        cc.egui_ctx
            .set_theme(theme::preference(settings.general.theme));
        let frames = Arc::new(AtomicU64::new(0));
        let idle_window = Arc::new(AtomicBool::new(false));
        let scroll_window = Arc::new(AtomicBool::new(false));
        let report = Arc::new(Mutex::new(ProbeReport {
            idle_seconds: 0,
            ..ProbeReport::default()
        }));
        let (show_requested, settings_requested) =
            listen_for_launches(&cc.egui_ctx, show_signal, &options.show_event)?;
        close_with_own_volumes(cc.egui_ctx.clone(), &options.data_dir);
        if let Some(probe) = &options.probe {
            spawn_probe(
                cc.egui_ctx.clone(),
                probe,
                (
                    Arc::clone(&frames),
                    Arc::clone(&idle_window),
                    Arc::clone(&scroll_window),
                ),
                Arc::clone(&report),
            );
        }
        let waker: Arc<dyn Fn() + Send + Sync> = {
            let ctx = cc.egui_ctx.clone();
            Arc::new(move || ctx.request_repaint())
        };
        let app_waker = Arc::clone(&waker);
        let view = log_view(&options, &settings, &waker)?;
        let (settings_screen, onboarding) =
            first_screens(&options, &settings, settings_problem.is_some());
        let (changes, stats) = panels(&options, &settings, &app_waker);
        let link = Link::start(
            PipeConnector {
                name: options.pipe_name.clone(),
                exe: options.exe.clone(),
            },
            Timing::default(),
            waker,
            format!("peekbuddy {}", env!("CARGO_PKG_VERSION")),
        )?;
        let mut app = ViewerApp {
            saves: saves_for(&options.data_dir),
            options,
            shell: Shell {
                settings_problem,
                ..Shell::default()
            },
            link,
            view,
            tab: Tab::default(),
            panel: WatchPanel::with_rules(settings.rules.clone()),
            changes,
            stats,
            marker_tags: std::collections::HashSet::new(),
            settings_screen,
            onboarding,
            settings_tag: None,
            theme_pending: None,
            diagnostics: None,
            picker_origin: Origin::Tab,
            watch_tags: HashMap::new(),
            next_refresh: Instant::now(),
            restart_due: None,
            picker: None,
            save_target: None,
            waker: Arc::clone(&app_waker),
            settings,
            show_requested,
            settings_requested,
            frames,
            idle_window,
            scroll_window,
            scroll_clock: None,
            ui_began: None,
            hwnd: None,
            placed: false,
            normal: None,
            title_dark: None,
            first_frame_done: false,
            report,
        };
        app.start_on(app.options.tab);
        Ok(Box::new(app))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use std::sync::Arc;

    use peekbuddy_core::autostart::{Autostart, MemoryRegistry, Status};
    use peekbuddy_core::perf::MilestoneTable;
    use peekbuddy_core::settings::{self, Context, Loaded, Settings, Watch};

    use super::{ProbeReport, SettingsFile, finish_onboarding, first_screens, json_string};
    use crate::gpu::Adapter;
    use crate::onboarding::Onboarding;
    use crate::settings_ui::About;
    use crate::{Options, Probe};

    #[test]
    fn a_probe_report_is_one_json_line() {
        let report = ProbeReport {
            first_frame_us: Some(123_456),
            idle_seconds: 10,
            idle_frames: Some(0),
            idle_cpu_ms: Some(12),
            adapter: Some(Adapter {
                name: String::from("Microsoft \"Basic\" Render Driver"),
                backend: String::from("Dx12"),
                device_type: String::from("Cpu"),
            }),
            causes: BTreeMap::from([(String::from("a.rs:1 \"x\""), 2)]),
            scroll_seconds: 0,
            scroll_gaps_us: Vec::new(),
            scroll_work_us: Vec::new(),
        };
        let json = report.to_json(7);
        assert!(json.ends_with("}\n"));
        assert!(json.contains("\"frames\":7"), "{json}");
        assert!(json.contains("\"first_frame_us\":123456"), "{json}");
        assert!(json.contains("\"idle_frames\":0"), "{json}");
        assert!(json.contains("\"idle_cpu_ms\":12"), "{json}");
        assert!(json.contains("\"backend\":\"Dx12\""), "{json}");
        assert!(json.contains("\\\"Basic\\\""), "{json}");
        assert!(
            json.contains("\"causes\":{\"a.rs:1 \\\"x\\\"\":2}"),
            "{json}"
        );
        assert_eq!(json.lines().count(), 1);
    }

    #[test]
    fn the_scroll_report_has_the_percentiles_of_the_frame_gaps() {
        let report = ProbeReport {
            scroll_seconds: 20,
            scroll_gaps_us: (1..=100).rev().collect(),
            scroll_work_us: (1..=100).map(|us| us * 10).collect(),
            ..ProbeReport::default()
        };
        let json = report.to_json(0);
        assert!(
            json.contains(
                "\"scroll\":{\"seconds\":20,\"frames\":100,\"frame_us_p50\":50,\"frame_us_p95\":95,\"frame_us_p99\":99,\"frame_us_max\":100,\"ui_us_p50\":500,\"ui_us_p95\":950,\"ui_us_p99\":990,\"ui_us_max\":1000}"
            ),
            "{json}"
        );
        let none = ProbeReport::default().to_json(0);
        assert!(
            none.contains("\"frames\":0,\"frame_us_p50\":null"),
            "{none}"
        );
        assert_eq!(super::percentile(&[7], 99), Some(7));
        assert_eq!(super::percentile(&[], 50), None);
    }

    #[test]
    fn an_empty_report_has_nulls_and_escapes_control_characters() {
        let json = ProbeReport::default().to_json(0);
        assert!(json.contains("\"idle_frames\":null"), "{json}");
        assert!(json.contains("\"adapter\":null"), "{json}");
        assert!(json.contains("\"causes\":{}"), "{json}");
        assert_eq!(json_string("a\tb\\"), "\"a\\u0009b\\\\\"");
    }

    fn options(probe: Option<Probe>) -> Options {
        Options {
            data_dir: std::path::PathBuf::from(r"C:\data"),
            segments: std::path::PathBuf::from(r"C:\data\segments"),
            pipe_name: String::from("pipe"),
            exe: std::path::PathBuf::from(r"C:\x\peekbuddy.exe"),
            engine_args: Vec::new(),
            show_event: String::from("show"),
            tab: None,
            title: String::from("PeekBuddy"),
            table: Arc::new(MilestoneTable::new()),
            probe,
            about: About::default(),
        }
    }

    fn watch() -> Watch {
        Watch {
            id: String::from("docs-1"),
            path: String::from(r"C:\docs"),
            ..Watch::default()
        }
    }

    #[test]
    fn the_first_run_screens_open_only_on_a_fresh_install() {
        let fresh = Settings::default();
        assert!(fresh.watches.is_empty() && fresh.general.first_run);
        assert!(first_screens(&options(None), &fresh, false).1.is_some());

        // Someone who is set up already, with or without the flag, never sees them.
        let mut watching = Settings::default();
        watching.watches.push(watch());
        assert!(first_screens(&options(None), &watching, false).1.is_none());
        let mut done = Settings::default();
        done.general.first_run = false;
        assert!(first_screens(&options(None), &done, false).1.is_none());

        // A measuring run goes straight to the log.
        let probe = Probe {
            seconds: 1,
            scroll: false,
            out: None,
        };
        assert!(
            first_screens(&options(Some(probe)), &fresh, false)
                .1
                .is_none()
        );

        // #619: the defaults that stand in for a file that does not load are
        // not a fresh install.
        assert!(first_screens(&options(None), &fresh, true).1.is_none());
    }

    /// #619: with no engine running, a save never starts from the defaults
    /// that stand in for a file that does not load, so the file is kept.
    #[test]
    fn a_settings_file_that_does_not_load_is_never_the_base_of_a_save() {
        let dir = std::env::temp_dir().join(format!("pb-viewer-broken-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        let broken = "version = 1\n[[watch]]\nid = \"docs\"\npath = 'C:/docs'\nautostrat = true\n";
        std::fs::write(&path, broken).unwrap();
        let file = SettingsFile::read(&dir);
        let problem = file.problem().unwrap();
        assert!(problem.contains("autostrat"), "{problem}");
        let refused = file.base_for_save().unwrap_err();
        assert!(refused.contains("has a problem"), "{refused}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);

        std::fs::remove_file(&path).unwrap();
        assert!(matches!(SettingsFile::read(&dir), SettingsFile::Missing));
        assert_eq!(
            SettingsFile::read(&dir).base_for_save().unwrap(),
            Settings::default()
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn finishing_or_skipping_once_means_the_screens_never_come_back() {
        let context = Context {
            data_dir: String::from(r"C:\data"),
            export_dir: None,
        };
        let mut settings = Settings::default();
        finish_onboarding(&mut settings, false, Vec::new());
        // The next start reads what was saved.
        let saved = settings::to_toml(&settings).unwrap();
        let loaded = settings::load(&saved, &context);
        assert!(matches!(loaded, Loaded::Ok { .. }), "{saved}");
        let Loaded::Ok { settings: read, .. } = loaded else {
            return;
        };
        assert!(!read.general.first_run);
        assert!(first_screens(&options(None), &read, false).1.is_none());
        // Even when the user removes every watch later.
        assert_eq!(read.watches.len(), 0);
    }

    #[test]
    fn no_run_value_exists_after_the_onboarding_with_the_default_choices() {
        let exe = r"C:\x\peekbuddy.exe";
        // The screens' defaults: nothing ticked.
        let defaults = Onboarding::default();
        assert!(!defaults.autostart);
        let mut settings = Settings::default();
        finish_onboarding(&mut settings, defaults.autostart, Vec::new());
        assert!(!settings.general.autostart);

        // The engine applies the saved intent to the registry at start and
        // when settings change; with the defaults it writes nothing.
        let mut auto = Autostart::new(MemoryRegistry::default(), exe);
        assert_eq!(auto.on_start(settings.general.autostart), Ok(Status::Off));
        assert_eq!(auto.registry().run, None);
        assert_eq!(auto.registry().approved, None);
        assert_eq!(auto.registry().writes, 0);

        // The control: the same path with the box ticked does write it.
        let mut ticked = Settings::default();
        finish_onboarding(&mut ticked, true, Vec::new());
        let mut auto = Autostart::new(MemoryRegistry::default(), exe);
        assert_eq!(auto.on_start(ticked.general.autostart), Ok(Status::On));
        assert_eq!(
            auto.registry().run.as_deref(),
            Some(r#""C:\x\peekbuddy.exe""#)
        );
    }
}
