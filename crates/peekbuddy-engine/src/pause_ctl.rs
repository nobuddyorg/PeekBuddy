//! Pause and resume as the engine runs them (#63).
//!
//! [`PauseCtl`] ties the pure switchboard ([`Pause`]) to the settings and the
//! store: a command flips the switches, every effective change becomes a row,
//! and a per-watch pause is written to `settings.toml` (`enabled = false`) so
//! it survives a restart. A global pause is not persisted: a restart resumes.
//!
//! The tray, the viewer's pipe commands and the capture thread share it. The
//! capture thread only reads the lock-free [`Pause`]; the lock here is for the
//! control path.
//!
//! It also owns the list of watches the viewer edits (#68). A root's position
//! in the settings is its index. An added watch is saved and armed at once
//! through the engine's [`ArmFn`] (#553); when that is not possible (no
//! capture host, too many positions) it starts capturing with the next
//! engine start (`armed = false` until then). A removed watch keeps its
//! position, disappears from the list and from the file and, when it is
//! armed, is paused at once; the position is reused by nothing until a
//! restart.

use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use peekbuddy_core::event::{Event, RootIdx, VolIdx, WatchState};
use peekbuddy_core::ipc::WatchInfo;
use peekbuddy_core::pause::{Pause, Transition};
use peekbuddy_core::settings::edit::{self, Added, Refusal, Removed, WatchOptions};
use peekbuddy_core::settings::{Context, Loaded, Settings, Watch, to_toml};
use peekbuddy_store::pipeline::Producer;

use crate::capture_host::Signaller;

/// Where state rows go.
pub trait RowSink: Send {
    /// Stores one row (a state change has no name).
    fn row(&mut self, event: Event);
}

/// Rows into the writer queue.
#[derive(Debug)]
pub struct ProducerRows(pub Producer);

impl RowSink for ProducerRows {
    fn row(&mut self, event: Event) {
        let mut batch = self.0.new_batch();
        if batch.push(event, &[]).is_ok() {
            let _ = self.0.push(batch);
        }
    }
}

/// Reads the two clocks for a row: wall time (FILETIME ticks) and the
/// monotonic count.
pub type Clock = fn() -> (u64, u64);

/// Wall time (FILETIME ticks) and a monotonic count, now.
#[must_use]
pub fn now_ticks() -> (u64, u64) {
    use std::sync::OnceLock;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    /// 100 ns ticks from 1601-01-01 to 1970-01-01.
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos() / 100).unwrap_or(u64::MAX));
    let mono = u64::try_from(EPOCH.get_or_init(Instant::now).elapsed().as_nanos()).unwrap_or(0);
    (UNIX_EPOCH_TICKS.saturating_add(wall), mono)
}

/// Arms the watch of the settings at a position while the engine runs;
/// `true` when the capture host took it.
pub type ArmFn = Box<dyn Fn(RootIdx, &Watch) -> bool + Send + Sync>;

/// Changes how the watches run while the engine runs (#651).
pub struct OptionsFns {
    /// Watches the root with its subfolders or without; `true` when the
    /// capture host took it.
    pub rearm: ArmFn,
    /// Uses the excludes of these settings from now on.
    pub refilter: Box<dyn Fn(&Settings) + Send + Sync>,
}

/// What a refused write says when `settings.toml` changed on disk while the
/// engine ran (#624).
pub const HAND_EDITED: &str = "settings.toml was changed outside PeekBuddy while it runs and is \
                               not written over; restart PeekBuddy to use the edited file";

struct Inner {
    settings: Settings,
    /// How many watches the capture host armed at start: positions below
    /// this are root indexes.
    started: usize,
    /// Later positions that were armed while the engine runs; the others
    /// wait for a restart.
    armed_later: BTreeSet<usize>,
    /// Watches the user removed; hidden and not written, and paused when
    /// they are armed.
    removed: BTreeSet<usize>,
    settings_path: PathBuf,
    /// Why the file is never written (one from a newer build, or one the
    /// engine could not use, #618); `None` when it is written.
    locked: Option<String>,
    /// The bytes of the file as the engine last read or wrote it; `None`
    /// when there was no file. A file that differs was edited by hand while
    /// the engine ran, and is not written over (#624).
    on_disk: Option<Vec<u8>>,
    rows: Box<dyn RowSink>,
    clock: Clock,
    /// The rules the engine compiled at start: rules saved later take
    /// effect at the next start (#616).
    running_rules: Vec<peekbuddy_core::rules::Rule>,
    /// The filters the engine compiled at start: like the rules, filters
    /// saved later take effect at the next start (#625).
    running_filters: peekbuddy_core::settings::Filters,
    /// When a timed pause of every watch ends, in FILETIME ticks (#648).
    paused_until: Option<u64>,
}

/// FILETIME ticks per second.
const TICKS_PER_SECOND: u64 = 10_000_000;

/// Pause control for the watches of the settings.
pub struct PauseCtl {
    pause: Arc<Pause>,
    inner: Mutex<Inner>,
    /// The capture host's signal handle, once it exists; the watch list
    /// reads the lifecycle states through it.
    signals: OnceLock<Arc<OnceLock<Signaller>>>,
    /// Arms an added watch, once the engine has said how.
    arm: OnceLock<ArmFn>,
    /// Applies changed options of a watch, once the engine has said how.
    options: OnceLock<OptionsFns>,
    /// Hands saved retention caps to the running store (#625).
    caps: OnceLock<CapsFn>,
}

/// Hands new retention caps to the running store.
pub type CapsFn = Box<dyn Fn(&peekbuddy_core::settings::Store) + Send + Sync>;

/// What a saved settings text changed: what the running engine applied and
/// what waits for its next start (#625).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Applied {
    /// The retention caps changed and the store applies them now.
    pub caps_now: bool,
    /// The saved rules differ from the ones the engine runs.
    pub rules_at_restart: bool,
    /// The saved filters differ from the ones the engine runs.
    pub filters_at_restart: bool,
}

impl std::fmt::Debug for PauseCtl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PauseCtl")
            .field("global", &self.pause.global())
            .finish_non_exhaustive()
    }
}

fn root_of(index: usize) -> RootIdx {
    RootIdx(u16::try_from(index).unwrap_or(u16::MAX))
}

impl PauseCtl {
    /// Control over the watches of `settings`. Watches with `enabled = false`
    /// start paused (their rows were written when they were paused).
    #[must_use]
    pub fn new(
        settings: Settings,
        settings_path: PathBuf,
        locked: Option<String>,
        rows: Box<dyn RowSink>,
        clock: Clock,
    ) -> Arc<Self> {
        let pause = Arc::new(Pause::new());
        for (index, watch) in settings.watches.iter().enumerate() {
            if !watch.enabled {
                pause.set_watch(root_of(index), true);
            }
        }
        Arc::new(Self {
            pause,
            signals: OnceLock::new(),
            arm: OnceLock::new(),
            caps: OnceLock::new(),
            options: OnceLock::new(),
            inner: Mutex::new(Inner {
                on_disk: std::fs::read(&settings_path).ok(),
                started: settings.watches.len(),
                running_rules: settings.rules.clone(),
                running_filters: settings.filters.clone(),
                paused_until: None,
                armed_later: BTreeSet::new(),
                removed: BTreeSet::new(),
                settings,
                settings_path,
                locked,
                rows,
                clock,
            }),
        })
    }

    /// The switches capture reads.
    #[must_use]
    pub fn pause(&self) -> Arc<Pause> {
        Arc::clone(&self.pause)
    }

    /// Logs the watches that start paused, one row each (F19: a watch is
    /// never silently dead).
    pub fn announce_start(&self) {
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        let transitions: Vec<Transition> = (0..inner.settings.watches.len())
            .map(root_of)
            .filter(|&root| self.pause.watch_paused(root))
            .map(|root| Transition {
                root,
                state: WatchState::SuspendedByUser,
                missed: 0,
                lower_bound: false,
            })
            .collect();
        inner.emit(&transitions);
    }

    /// Pauses every watch until it is resumed.
    pub fn pause_all(&self) {
        self.set_all(true, None);
    }

    /// Pauses every watch for `seconds`; [`PauseCtl::resume_if_due`] resumes
    /// them once the time is up (#648). A pause that runs already gets the
    /// new end.
    pub fn pause_all_for(&self, seconds: u32) {
        self.set_all(true, Some(seconds));
    }

    /// Resumes every watch that is not paused on its own.
    pub fn resume_all(&self) {
        self.set_all(false, None);
    }

    /// When a timed pause ends, in FILETIME ticks; `None` without one.
    #[must_use]
    pub fn paused_until(&self) -> Option<u64> {
        self.inner.lock().ok().and_then(|inner| inner.paused_until)
    }

    /// Resumes every watch when a timed pause is over, with the usual `Live`
    /// rows and their missed counts. Returns whether it did.
    pub fn resume_if_due(&self) -> bool {
        let due = self.inner.lock().is_ok_and(|inner| {
            let (now, _) = (inner.clock)();
            inner.paused_until.is_some_and(|until| now >= until)
        });
        if due {
            self.resume_all();
        }
        due
    }

    fn set_all(&self, paused: bool, seconds: Option<u32>) {
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        inner.paused_until = seconds.map(|seconds| {
            let (now, _) = (inner.clock)();
            now.saturating_add(u64::from(seconds.max(1)).saturating_mul(TICKS_PER_SECOND))
        });
        let roots: Vec<RootIdx> = (0..inner.settings.watches.len()).map(root_of).collect();
        let transitions = self.pause.set_global(paused, &roots);
        inner.emit(&transitions);
    }

    /// Pauses or resumes the watch `id` and persists the choice.
    ///
    /// # Errors
    ///
    /// A message for an unknown id, or when `settings.toml` cannot be written
    /// (the pause itself still took effect).
    pub fn set_watch(&self, id: &str, paused: bool) -> Result<(), String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| String::from("pause control is unavailable"))?;
        let index = inner
            .position_of(id)
            .ok_or_else(|| format!("no watch with id `{id}`"))?;
        let transition = self.pause.set_watch(root_of(index), paused);
        inner.emit(transition.as_slice());
        if let Some(watch) = inner.settings.watches.get_mut(index) {
            watch.enabled = !paused;
        }
        inner.persist()
    }

    /// Pauses or resumes the watch at `index` (the tray's numbering).
    ///
    /// # Errors
    ///
    /// As [`PauseCtl::set_watch`].
    pub fn set_watch_at(&self, index: usize, paused: bool) -> Result<(), String> {
        let id = {
            let inner = self
                .inner
                .lock()
                .map_err(|_| String::from("pause control is unavailable"))?;
            inner
                .settings
                .watches
                .get(index)
                .filter(|_| !inner.removed.contains(&index))
                .map(|watch| watch.id.clone())
                .ok_or_else(|| format!("no watch at position {index}"))?
        };
        self.set_watch(&id, paused)
    }
}

/// Why an edit of the watch list did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// The request was refused; the viewer shows the reason.
    Refused(Refusal),
    /// The request was fine but `settings.toml` could not be written.
    Failed(String),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "{refusal}"),
            Self::Failed(message) => write!(f, "{message}"),
        }
    }
}

impl PauseCtl {
    /// Adds a watch on `path`, with its subfolders when `recursive`: validated,
    /// written to
    /// `settings.toml`, listed and armed. The second value says whether it
    /// was armed now; if not, it starts capturing with the next engine start.
    /// A global pause in force pauses it too, with its row.
    ///
    /// # Errors
    ///
    /// [`EditError::Refused`] with the reason (data or export directory,
    /// duplicate, a whole drive that is not `confirmed`, a bad path), or
    /// [`EditError::Failed`] when the file cannot be written; then nothing
    /// changes.
    pub fn add_watch(
        &self,
        path: &str,
        recursive: bool,
        confirmed: bool,
        context: &Context,
    ) -> Result<(Added, bool), EditError> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| EditError::Failed(String::from("watch control is unavailable")))?;
        inner.writable()?;
        let mut view = inner.live_settings();
        let added = edit::add_watch(&mut view, path, recursive, confirmed, context)
            .map_err(EditError::Refused)?;
        inner.write(&view).map_err(EditError::Failed)?;
        let index = inner.settings.watches.len();
        inner.settings.watches.push(added.watch.clone());
        let root = root_of(index);
        // Past the pause switches a watch could not be paused on its own.
        let armed = index < peekbuddy_core::pause::MAX_WATCHES
            && self.arm.get().is_some_and(|arm| arm(root, &added.watch));
        if armed {
            inner.armed_later.insert(index);
            if self.pause.global() {
                inner.emit(&[Transition {
                    root,
                    state: WatchState::SuspendedByUser,
                    missed: 0,
                    lower_bound: false,
                }]);
            }
        }
        Ok((added, armed))
    }

    /// Tells the control how to arm a watch added while the engine runs.
    pub fn bind_arming(&self, arm: ArmFn) {
        let _ = self.arm.set(arm);
    }

    /// Tells the control how to apply changed options of a watch.
    pub fn bind_options(&self, options: OptionsFns) {
        let _ = self.options.set(options);
    }

    /// Changes how the watch `id` watches its folder: validated, written to
    /// `settings.toml`, and applied to the running capture (#651). The
    /// answer says whether the running engine uses the new options; if not,
    /// they take effect with its next start.
    ///
    /// # Errors
    ///
    /// As [`PauseCtl::add_watch`]; nothing changes then.
    pub fn set_watch_options(&self, id: &str, options: &WatchOptions) -> Result<bool, EditError> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| EditError::Failed(String::from("watch control is unavailable")))?;
        inner.writable()?;
        let index = inner
            .position_of(id)
            .ok_or_else(|| EditError::Refused(Refusal::Unknown(id.to_owned())))?;
        let mut view = inner.live_settings();
        let before = edit::set_watch_options(&mut view, id, options).map_err(EditError::Refused)?;
        if before == *options {
            return Ok(true);
        }
        inner.write(&view).map_err(EditError::Failed)?;
        let Some(watch) = inner.settings.watches.get_mut(index) else {
            return Ok(false);
        };
        watch.recursive = options.recursive;
        watch.exclude_globs.clone_from(&options.exclude_globs);
        watch.presets.clone_from(&options.presets);
        let watch = watch.clone();
        let Some(apply) = self.options.get().filter(|_| inner.is_armed(index)) else {
            return Ok(false);
        };
        if before.exclude_globs != options.exclude_globs || before.presets != options.presets {
            (apply.refilter)(&inner.filter_settings());
        }
        Ok(before.recursive == options.recursive || (apply.rearm)(root_of(index), &watch))
    }

    /// Removes the watch `id`. Rows already recorded stay in the log; an
    /// armed watch stops recording at once (a state row says so) and is gone
    /// from the file.
    ///
    /// # Errors
    ///
    /// As [`PauseCtl::add_watch`].
    pub fn remove_watch(&self, id: &str) -> Result<Removed, EditError> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| EditError::Failed(String::from("watch control is unavailable")))?;
        inner.writable()?;
        let index = inner
            .position_of(id)
            .ok_or_else(|| EditError::Refused(Refusal::Unknown(id.to_owned())))?;
        let mut view = inner.live_settings();
        let removed = edit::remove_watch(&mut view, id).map_err(EditError::Refused)?;
        inner.write(&view).map_err(EditError::Failed)?;
        // The rules lost the watch too (#617): later writes keep that.
        inner.settings.rules = view.rules;
        // A watch armed while the engine runs goes the way of one armed at
        // start.
        if inner.is_armed(index) {
            let transition = self.pause.set_watch(root_of(index), true);
            inner.emit(transition.as_slice());
            // After the row: the host closes the watch's handles (#553).
            if let Some(signaller) = self.signals.get().and_then(|bound| bound.get()) {
                signaller.disarm(root_of(index));
            }
        }
        // The position stays taken until the next start, armed or not: a
        // watch armed after it keeps its root index.
        inner.removed.insert(index);
        Ok(removed)
    }

    /// Takes new settings from the viewer's settings screen or its window
    /// position: everything except the watches, which change only through
    /// [`PauseCtl::add_watch`], [`PauseCtl::remove_watch`] and the pause
    /// commands (they have positions the running capture depends on). The
    /// file is written from this control's own state, so a later pause never
    /// writes the old values back.
    ///
    /// The rules are saved too (#616). They are compiled when the engine
    /// starts, so the answer is whether the saved rules differ from the
    /// running ones: then they take effect at the next start.
    ///
    /// # Errors
    ///
    /// The reason when the file is from a newer version or cannot be written,
    /// or when a rule names a watch the engine does not have; nothing
    /// changes then.
    pub fn apply_settings(&self, new: &Settings) -> Result<Applied, String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| String::from("settings control is unavailable"))?;
        if let Some(reason) = &inner.locked {
            return Err(reason.clone());
        }
        let mut merged = inner.live_settings();
        // The viewer's text has the watches the viewer last read; a rule must
        // name one the engine has, or the next start refuses the file.
        for rule in &new.rules {
            if let Some(id) = rule
                .watches
                .iter()
                .find(|id| !merged.watches.iter().any(|watch| &watch.id == *id))
            {
                return Err(format!(
                    "rule \"{}\" names the watch {id}, which does not exist",
                    rule.name
                ));
            }
        }
        merged.version = new.version;
        merged.general = new.general.clone();
        merged.store = new.store.clone();
        merged.view = new.view.clone();
        merged.viewer = new.viewer.clone();
        merged.filters = new.filters.clone();
        merged.rules.clone_from(&new.rules);
        inner.write(&merged)?;
        let applied = Applied {
            caps_now: merged.store != inner.settings.store,
            rules_at_restart: merged.rules != inner.running_rules,
            filters_at_restart: merged.filters != inner.running_filters,
        };
        inner.settings.version = merged.version;
        inner.settings.general = merged.general;
        inner.settings.store = merged.store;
        inner.settings.view = merged.view;
        inner.settings.viewer = merged.viewer;
        inner.settings.filters = merged.filters;
        inner.settings.rules = merged.rules;
        if applied.caps_now
            && let Some(sink) = self.caps.get()
        {
            sink(&inner.settings.store);
        }
        Ok(applied)
    }

    /// Where saved retention caps go: the engine hands them to the running
    /// store, which applies them at once (#625).
    pub fn on_caps(&self, sink: CapsFn) {
        let _ = self.caps.set(sink);
    }

    /// Notes that the tray's hint was shown, so it appears once per data
    /// folder (#620). Through this control, so its later writes keep the
    /// note and its record of the file stays the file the engine wrote
    /// (#624); a file the engine does not write is left alone. `first_run`
    /// is the viewer's: its welcome screens clear it.
    ///
    /// # Errors
    ///
    /// Why the file could not be written.
    pub fn mark_tray_hint_shown(&self) -> Result<(), String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| String::from("settings control is unavailable"))?;
        if inner.locked.is_some() || inner.settings.general.tray_hint_shown {
            return Ok(());
        }
        inner.settings.general.tray_hint_shown = true;
        inner.persist()
    }

    /// The watches for the tray menu, in settings order without the removed
    /// ones: settings position, path, and whether it is paused on its own or
    /// by a global pause.
    #[must_use]
    pub fn tray_watches(&self) -> Vec<(usize, String, bool)> {
        let Ok(inner) = self.inner.lock() else {
            return Vec::new();
        };
        inner
            .settings
            .watches
            .iter()
            .enumerate()
            .filter(|(index, _)| !inner.removed.contains(index))
            .map(|(index, watch)| {
                let paused = if inner.is_armed(index) {
                    self.pause.is_paused(root_of(index))
                } else {
                    !watch.enabled
                };
                (index, watch.path.clone(), paused)
            })
            .collect()
    }

    /// Tells the control where the lifecycle states of the armed roots can
    /// be read once the capture host runs.
    pub fn bind_signals(&self, signals: &Arc<OnceLock<Signaller>>) {
        let _ = self.signals.set(Arc::clone(signals));
    }

    /// The watches for the viewer's list, with the states of the running
    /// capture host.
    #[must_use]
    pub fn list(&self) -> Vec<WatchInfo> {
        let states: HashMap<u16, WatchState> = self
            .signals
            .get()
            .and_then(|bind| bind.get())
            .into_iter()
            .flat_map(Signaller::states)
            .map(|(root, state)| (root.0, state.watch_state()))
            .collect();
        self.list_with(|root| states.get(&root.0).copied())
    }

    /// [`PauseCtl::list`] with the lifecycle state of an armed root given by
    /// `state_of`. A pause overrides it, because pausing keeps the watch
    /// armed (ADR 0016).
    #[must_use]
    pub fn list_with(&self, state_of: impl Fn(RootIdx) -> Option<WatchState>) -> Vec<WatchInfo> {
        let Ok(inner) = self.inner.lock() else {
            return Vec::new();
        };
        inner
            .settings
            .watches
            .iter()
            .enumerate()
            .filter(|(index, _)| !inner.removed.contains(index))
            .map(|(index, watch)| {
                let root = root_of(index);
                let armed = inner.is_armed(index);
                let state = if !armed {
                    WatchState::Arming
                } else if self.pause.is_paused(root) {
                    WatchState::SuspendedByUser
                } else {
                    state_of(root).unwrap_or(WatchState::Arming)
                };
                WatchInfo {
                    id: watch.id.clone(),
                    path: watch.path.clone(),
                    options: WatchOptions::of(watch),
                    state,
                    armed,
                    missed_while_paused: if armed { self.pause.missed(root) } else { 0 },
                }
            })
            .collect()
    }
}

impl Inner {
    /// Whether the capture host watches the position `index`.
    fn is_armed(&self, index: usize) -> bool {
        index < self.started || self.armed_later.contains(&index)
    }

    /// The position of the live watch `id`.
    fn position_of(&self, id: &str) -> Option<usize> {
        self.settings
            .watches
            .iter()
            .enumerate()
            .position(|(index, watch)| watch.id == id && !self.removed.contains(&index))
    }

    /// The settings without the watches the user removed.
    fn live_settings(&self) -> Settings {
        let mut live = self.settings.clone();
        live.watches = self
            .settings
            .watches
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.removed.contains(index))
            .map(|(_, watch)| watch.clone())
            .collect();
        live
    }

    /// What the filters of the running capture are compiled from: the
    /// global ones of the start (later ones wait for the next, #625) and the
    /// watches at their positions, the removed ones too.
    fn filter_settings(&self) -> Settings {
        Settings {
            filters: self.running_filters.clone(),
            watches: self.settings.watches.clone(),
            ..Settings::default()
        }
    }

    fn writable(&self) -> Result<(), EditError> {
        self.locked
            .as_ref()
            .map_or(Ok(()), |reason| Err(EditError::Failed(reason.clone())))
    }

    /// Writes `settings`, after the check the next start makes: a file the
    /// engine would refuse is never written (#617).
    fn write(&mut self, settings: &Settings) -> Result<(), String> {
        let text = to_toml(settings)?;
        let context = Context {
            data_dir: self
                .settings_path
                .parent()
                .map_or_else(String::new, |dir| dir.to_string_lossy().into_owned()),
            export_dir: None,
        };
        if let Loaded::Invalid(problems) = peekbuddy_core::settings::load(&text, &context) {
            return Err(format!(
                "settings.toml was not written, the next start would refuse it: {}",
                problems
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        // A hand edit made while the engine runs is kept: it takes effect at
        // the next start, which a write from memory would undo (#624).
        let now = std::fs::read(&self.settings_path).ok();
        if now != self.on_disk {
            return Err(String::from(HAND_EDITED));
        }
        peekbuddy_win::atomic::write_atomic(&self.settings_path, text.as_bytes())
            .map_err(|error| format!("could not write settings.toml: {error}"))?;
        self.on_disk = Some(text.into_bytes());
        Ok(())
    }

    fn emit(&mut self, transitions: &[Transition]) {
        let (ts, qpc) = (self.clock)();
        for transition in transitions {
            self.rows.row(transition.to_event(VolIdx(0), ts, qpc));
        }
    }

    fn persist(&mut self) -> Result<(), String> {
        if let Some(reason) = &self.locked {
            return Err(format!(
                "{reason}; the pause lasts until the engine restarts"
            ));
        }
        let live = self.live_settings();
        self.write(&live)
    }
}

#[cfg(test)]
mod tests;
