//! The tray on screen (#60): connects the pure model to the Win32 icon.

use std::path::PathBuf;
use std::sync::Arc;

use peekbuddy_win::tray::{Entry, Icon, Menu, Tray, taskbar_uses_light_theme};
use peekbuddy_win::window::{WindowEvent, WindowHandle};

use crate::marker_ctl::MarkerCtl;
use crate::pause_ctl::PauseCtl;
use crate::tray_model::{
    Actions, Command, FIRST_RUN_TEXT, FIRST_RUN_TITLE, Health, ICON_SIZES, IconId, MenuItem, Theme,
    TrayState, WatchEntry, WatchHealth, assess, dispatch, icon_id, menu, render_icon, tooltip,
};

/// Real effects of the tray commands.
struct RealActions {
    window: WindowHandle,
    exe: PathBuf,
    viewer_args: Vec<std::ffi::OsString>,
    data_root: PathBuf,
    pause: Arc<PauseCtl>,
    markers: Arc<MarkerCtl>,
    /// The settings position of each watch the menu lists: removed watches
    /// are not listed, so a menu index is not always a position.
    positions: Vec<usize>,
}

/// Explorer does not take `\\?\` paths.
fn plain(path: &std::path::Path) -> PathBuf {
    let text = path.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\UNC\").map_or_else(
        || text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned(),
        |rest| format!(r"\\{rest}"),
    ))
}

impl Actions for RealActions {
    fn open_viewer(&mut self) {
        // The viewer's own mutex keeps a second one from opening; focusing
        // the running one goes through the pipe (#61).
        crate::instrument::spawn_viewer(&self.exe, &self.viewer_args);
    }

    fn open_settings(&mut self) {
        let mut args = self.viewer_args.clone();
        args.extend([
            std::ffi::OsString::from("--tab"),
            std::ffi::OsString::from("settings"),
        ]);
        crate::instrument::spawn_viewer(&self.exe, &args);
    }

    fn open_data_folder(&mut self) {
        let _ = std::process::Command::new("explorer.exe")
            .arg(plain(&self.data_root))
            .spawn();
    }

    fn quit(&mut self) {
        let _ = self.window.post_close();
    }

    fn mark_now(&mut self) {
        // A full batch is the only failure; the next click tries again.
        let _ = self.markers.mark("");
    }

    fn watch_paused(&mut self, index: usize, paused: bool) {
        // A failed save is not fatal: the pause took effect; the viewer's
        // command path reports the reason to the user.
        if let Some(&position) = self.positions.get(index) {
            let _ = self.pause.set_watch_at(position, paused);
        }
    }

    fn all_paused(&mut self, paused: bool) {
        if paused {
            self.pause.pause_all();
        } else {
            self.pause.resume_all();
        }
    }

    fn all_paused_for(&mut self, seconds: u32) {
        self.pause.pause_all_for(seconds);
    }

    fn own_paused(&self, index: usize) -> Option<bool> {
        let position = *self.positions.get(index)?;
        Some(
            self.pause
                .pause()
                .watch_paused(peekbuddy_core::event::RootIdx(
                    u16::try_from(position).ok()?,
                )),
        )
    }
}

fn to_entry(item: &MenuItem) -> Entry {
    match item {
        MenuItem::Item {
            id,
            label,
            default,
            checked,
            enabled,
        } => Entry::Item {
            id: *id,
            label: label.clone(),
            default: *default,
            checked: *checked,
            enabled: *enabled,
        },
        MenuItem::Separator => Entry::Separator,
        MenuItem::Submenu {
            label,
            items,
            enabled,
        } => Entry::Submenu {
            label: label.clone(),
            items: items.iter().map(to_entry).collect(),
            enabled: *enabled,
        },
    }
}

/// The engine window a refresh is posted to (#621); replaced by every engine
/// start, so the engines a test process runs one after another each get
/// theirs.
static REFRESH_TARGET: std::sync::Mutex<Option<WindowHandle>> = std::sync::Mutex::new(None);
/// Whether the store reported that it cannot commit.
static STORE_FAILING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes `window` the one [`request_refresh`] posts to.
pub fn bind_refresh(window: WindowHandle) {
    *REFRESH_TARGET
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(window);
}

/// Asks the tray to look at the engine's health again, from any thread: a
/// posted command, no timer (F6).
pub fn request_refresh() {
    let target = *REFRESH_TARGET
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(window) = target {
        let _ = window.post_command(Command::Refresh.id());
    }
}

/// The store says whether it can commit; the tray follows.
pub fn store_health(failing: bool) {
    STORE_FAILING.store(failing, std::sync::atomic::Ordering::Relaxed);
    request_refresh();
}

/// Where the shutdown path finds the controller.
pub type SharedTray = std::rc::Rc<std::cell::RefCell<Option<TrayController>>>;

/// The tray icon of the engine.
pub struct TrayController {
    tray: Tray,
    actions: RealActions,
    /// What the tray shows.
    pub state: TrayState,
    theme: Theme,
    shown: Option<(IconId, Theme)>,
    icon: Option<Icon>,
    present: bool,
    /// How often the icon was added again after the taskbar was recreated.
    pub re_adds: u32,
    /// What is wrong with the settings, for as long as the engine runs.
    settings_problem: Option<String>,
    /// The previous run ended abnormally: shown until the menu was opened.
    crash_note: Option<String>,
}

impl TrayController {
    /// Creates the controller for the engine window.
    #[must_use]
    pub fn new(
        window: WindowHandle,
        exe: PathBuf,
        viewer_args: Vec<std::ffi::OsString>,
        data_root: PathBuf,
        pause: Arc<PauseCtl>,
        markers: Arc<MarkerCtl>,
        state: TrayState,
    ) -> Self {
        Self {
            tray: Tray::new(window),
            actions: RealActions {
                window,
                exe,
                viewer_args,
                data_root,
                pause,
                markers,
                positions: (0..state.watches.len()).collect(),
            },
            state,
            theme: current_theme(),
            shown: None,
            icon: None,
            present: false,
            re_adds: 0,
            settings_problem: None,
            crash_note: None,
        }
    }

    /// What the tray says about the settings and the last run (#621).
    #[must_use]
    pub fn with_notes(mut self, settings_problem: Option<String>, crashed: bool) -> Self {
        self.settings_problem = settings_problem;
        self.crash_note = crashed.then(|| {
            String::from("The last run ended abnormally: the logs folder has its crash log")
        });
        self
    }

    /// Looks at the watches, the store and the settings again and shows
    /// what it finds; a problem that starts gets one balloon (#621).
    pub fn reassess(&mut self) {
        self.reload_watches();
        let watches: Vec<WatchHealth> = self
            .actions
            .pause
            .list()
            .into_iter()
            .map(|watch| WatchHealth {
                label: label_for(&watch.path),
                state: watch.state,
                armed: watch.armed,
            })
            .collect();
        let (mut health, mut problem) = assess(
            &watches,
            STORE_FAILING.load(std::sync::atomic::Ordering::Relaxed),
            self.settings_problem.as_deref(),
        );
        if problem.is_none()
            && let Some(note) = &self.crash_note
        {
            health = Health::Problem;
            problem = Some(note.clone());
        }
        let starts = health == Health::Problem && self.state.health != Health::Problem;
        self.state.health = health;
        self.state.paused_until = self.actions.pause.paused_until().map(local_clock);
        self.state.problem.clone_from(&problem);
        self.refresh();
        if starts
            && self.present
            && let Some(problem) = &problem
        {
            let _ = self.tray.balloon("PeekBuddy", problem);
        }
    }

    fn icon_for(&mut self) -> std::io::Result<()> {
        let wanted = (icon_id(&self.state), self.theme);
        if self.shown != Some(wanted) || self.icon.is_none() {
            // The 16 px frame is the system small icon at 100 % scaling; the
            // shell scales the larger ones in for high DPI.
            let size = ICON_SIZES.get(2).copied().unwrap_or(24);
            let icon = Icon::from_bgra(size, &render_icon(wanted.0, wanted.1, size))?;
            self.icon = Some(icon);
            self.shown = Some(wanted);
        }
        Ok(())
    }

    /// Adds the icon. A failure is not fatal (no explorer yet at logon, a
    /// taskbar-less session): the engine keeps capturing and `TaskbarCreated`
    /// retries. Returns whether the icon is shown.
    pub fn show(&mut self) -> bool {
        self.present = match self.try_add() {
            Ok(()) => true,
            Err(error) => {
                crate::instrument::log(&format!("tray: the icon could not be added: {error}"));
                false
            }
        };
        self.present
    }

    fn try_add(&mut self) -> std::io::Result<()> {
        self.icon_for().map_err(|error| {
            std::io::Error::new(error.kind(), format!("making the icon failed ({error})"))
        })?;
        match &self.icon {
            Some(icon) => self.tray.add(icon, &tooltip(&self.state)),
            None => Err(std::io::Error::other("no icon")),
        }
    }

    /// Shows the one-time hint about Windows 11's overflow flyout.
    pub fn first_run_balloon(&self) {
        if self.present {
            let _ = self.tray.balloon(FIRST_RUN_TITLE, FIRST_RUN_TEXT);
        }
    }

    /// Removes the icon (the last shutdown step but one).
    pub fn remove(&mut self) {
        self.tray.remove();
        self.present = false;
    }

    /// Whether the icon is currently shown.
    #[must_use]
    pub const fn is_present(&self) -> bool {
        self.present
    }

    fn refresh(&mut self) {
        if !self.present {
            return;
        }
        if self.icon_for().is_ok()
            && let Some(icon) = &self.icon
        {
            let _ = self.tray.update(icon, &tooltip(&self.state));
        }
    }

    fn run(&mut self, command: Command) {
        if command == Command::Refresh {
            self.reassess();
            return;
        }
        if dispatch(&mut self.state, command, &mut self.actions) {
            self.refresh();
        }
    }

    /// Takes the watch list from the pause control: a watch added while the
    /// engine runs is listed, a removed one is not (#553).
    fn reload_watches(&mut self) {
        let watches = self.actions.pause.tray_watches();
        self.actions.positions = watches.iter().map(|(position, ..)| *position).collect();
        self.state.watches = watches
            .iter()
            .map(|(_, path, paused)| WatchEntry {
                label: label_for(path),
                paused: *paused,
            })
            .collect();
    }

    fn show_menu(&mut self, window: WindowHandle) {
        self.reassess();
        let entries: Vec<Entry> = menu(&self.state).iter().map(to_entry).collect();
        let Ok(popup) = Menu::build(&entries) else {
            return;
        };
        if let Some(command) = popup
            .track(window, Some(Command::OpenViewer.id()))
            .and_then(Command::from_id)
        {
            self.run(command);
        }
        // The crash note was seen: it does not keep the icon red.
        if self.crash_note.take().is_some() {
            self.reassess();
        }
    }

    /// Handles a window event that concerns the tray. Returns whether it did.
    pub fn handle(&mut self, event: WindowEvent, window: WindowHandle) -> bool {
        match event {
            WindowEvent::TraySelect => self.run(Command::OpenViewer),
            WindowEvent::TrayMenu => self.show_menu(window),
            WindowEvent::Command(id) => {
                if let Some(command) = Command::from_id(id) {
                    self.run(command);
                }
            }
            WindowEvent::TaskbarCreated => {
                self.present = self.try_add().is_ok();
                if self.present {
                    self.re_adds += 1;
                }
            }
            WindowEvent::ThemeChanged => {
                self.theme = current_theme();
                self.refresh();
            }
            _ => return false,
        }
        true
    }
}

/// FILETIME ticks as the local `HH:MM` of the tooltip.
fn local_clock(filetime: u64) -> String {
    let offset = i64::from(peekbuddy_win::localtime::utc_offset_seconds(filetime));
    let local = i64::try_from(filetime / 10_000_000).unwrap_or(0) + offset;
    let minutes = u64::try_from(local.rem_euclid(86_400) / 60).unwrap_or(0);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn current_theme() -> Theme {
    if taskbar_uses_light_theme() {
        Theme::Light
    } else {
        Theme::Dark
    }
}

/// The last two path components of a watch root, for the menu.
#[must_use]
pub fn label_for(path: &str) -> String {
    let bare = path
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| path.strip_prefix(r"\\?\"))
        .unwrap_or(path);
    let parts: Vec<&str> = bare.split('\\').filter(|part| !part.is_empty()).collect();
    let tail = parts.len().saturating_sub(2);
    parts
        .get(tail..)
        .map_or_else(|| path.to_owned(), |parts| parts.join("\\"))
}

#[cfg(test)]
mod tests {
    use super::{label_for, plain};
    use std::path::Path;

    #[test]
    fn labels_are_the_last_two_components() {
        assert_eq!(label_for(r"\\?\C:\Users\Me\Documents"), r"Me\Documents");
        assert_eq!(label_for(r"\\?\C:\"), r"C:");
        assert_eq!(label_for(r"\\?\UNC\server\share"), r"server\share");
    }

    #[test]
    fn explorer_gets_plain_paths() {
        assert_eq!(
            plain(Path::new(r"\\?\C:\Users\Me")),
            Path::new(r"C:\Users\Me")
        );
        assert_eq!(
            plain(Path::new(r"\\?\UNC\srv\share\x")),
            Path::new(r"\\srv\share\x")
        );
        assert_eq!(plain(Path::new(r"C:\plain")), Path::new(r"C:\plain"));
    }
}
