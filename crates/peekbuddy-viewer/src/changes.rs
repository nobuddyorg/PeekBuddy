//! Markers and "what changed since" (#82).
//!
//! The panel lists the markers, makes new ones, renames them and answers
//! "what did that installer just do?": the net change of every raw row after
//! a marker (or after some minutes ago), folded per file by
//! [`peekbuddy_core::changes`]. Created and deleted inside the range
//! (transient) is only counted. Every row says how many raw rows it folds
//! and can show them in the log (F3: the diff is a derived view). A diff
//! across an unreconciled gap says it is incomplete and where.
//!
//! The work runs on a thread of its own and reports progress; the panel only
//! draws what the thread left. It knows nothing about eframe, so it runs under
//! `egui_kittest` on any host.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use peekbuddy_core::changes::{Net, NetKind};
use peekbuddy_core::query::CancelFlag;
use peekbuddy_store::markers::{self, Marker};
use peekbuddy_store::read::Reader;
use peekbuddy_store::read::changes::{ChangeSet, MAX_LINES, Progress};
use peekbuddy_store::segment::DayKey;

use crate::rows::{OffsetFn, format_time};

/// Lines "Copy list" takes.
pub const COPY_LIMIT: usize = 100_000;

/// FILETIME ticks per minute.
const MINUTE: u64 = 600_000_000;

/// How far back "the last ..." reaches, in minutes.
pub const RANGES: [(&str, u64); 3] = [("15 minutes", 15), ("hour", 60), ("24 hours", 1_440)];

/// Today's calendar day and the time now (FILETIME ticks), as the panel asks
/// for them.
pub type Clocks = (fn() -> DayKey, fn() -> u64);

/// What the user asked for; the app sends or shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangesAction {
    /// Write a marker row now.
    MarkNow,
    /// Rename a marker.
    Rename {
        /// The id of the marker's event row.
        event_id: u64,
        /// The new name.
        name: String,
    },
    /// Show the raw rows of one path in the log.
    ShowRows {
        /// The folder of the path.
        dir: String,
        /// The file name.
        name: String,
    },
}

/// What the diff is measured from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Since {
    /// The marker with this event id, by name.
    Marker(i64, String),
    /// Some minutes ago.
    Minutes(u64),
}

impl Since {
    /// The sentence in the result header.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Marker(_, name) => format!("since marker \u{201c}{name}\u{201d}"),
            Self::Minutes(60) => String::from("in the last hour"),
            Self::Minutes(minutes) if minutes % 60 == 0 => {
                format!("in the last {} hours", minutes / 60)
            }
            Self::Minutes(minutes) => format!("in the last {minutes} minutes"),
        }
    }
}

/// One row of the result as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// One ASCII glyph, so the kind is not told by colour alone.
    pub glyph: &'static str,
    /// The kind in words.
    pub label: &'static str,
    /// The path now.
    pub path: String,
    /// The path before, for a rename.
    pub from: Option<String>,
    /// Whether a renamed file also changed.
    pub modified: bool,
    /// Raw rows folded into this line.
    pub raw_events: u32,
}

impl Line {
    /// The row as a line of TSV: kind, path, from, raw events.
    #[must_use]
    pub fn tsv(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}",
            self.label,
            tsv_field(&self.path),
            tsv_field(self.from.as_deref().unwrap_or("")),
            self.raw_events
        )
    }
}

const fn words(kind: NetKind) -> (&'static str, &'static str) {
    match kind {
        NetKind::Created => ("+", "Created"),
        NetKind::Deleted => ("-", "Deleted"),
        NetKind::Modified => ("~", "Modified"),
        NetKind::Renamed => (">", "Renamed"),
    }
}

/// A field of Copy list: a tab, a line end or another control character in
/// a name would break the line, so it is written as `\u{0009}` (#646).
fn tsv_field(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.chars().any(char::is_control) {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        if c.is_control() {
            let _ = write!(out, "\\u{{{:04X}}}", u32::from(c));
        } else {
            out.push(c);
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Paths looked up while scrolling that are kept (#661).
const NAMES_KEPT: usize = 20_000;

/// What a path that is not resolved yet is drawn as.
const PENDING: &str = "...";

/// The path of `key`: resolved with the set, resolved since (`names`), or
/// still pending.
fn path_of<'a>(set: &'a ChangeSet, names: &'a HashMap<u64, String>, key: u64) -> &'a str {
    let known = set.path(key);
    if known.is_empty() {
        names.get(&key).map_or(PENDING, String::as_str)
    } else {
        known
    }
}

/// One row of the fold as a line.
fn line_of(set: &ChangeSet, names: &HashMap<u64, String>, row: &Net<u64>) -> Line {
    let (glyph, label) = words(row.kind);
    Line {
        glyph,
        label,
        path: path_of(set, names, row.key).to_owned(),
        from: row.from.map(|from| path_of(set, names, from).to_owned()),
        modified: row.modified,
        raw_events: row.raw_events,
    }
}

/// The rows of `set` as lines, in the order of the fold; paths that were not
/// resolved with the set are drawn as `...`.
#[must_use]
pub fn lines(set: &ChangeSet) -> Vec<Line> {
    let none = HashMap::new();
    set.summary
        .rows
        .iter()
        .map(|row| line_of(set, &none, row))
        .collect()
}

/// The totals line: `3 created, 1 deleted, 12 modified, 2 renamed`, with the
/// transient files as a visible count.
#[must_use]
pub fn totals(set: &ChangeSet) -> String {
    let counts = set.summary.counts;
    // Grouped like the counts of the Log (#646).
    let [created, deleted, modified, renamed] = [
        counts.created,
        counts.deleted,
        counts.modified,
        counts.renamed,
    ]
    .map(crate::view::group_digits);
    let mut text =
        format!("{created} created, {deleted} deleted, {modified} modified, {renamed} renamed");
    if set.summary.transient > 0 {
        let _ = write!(
            text,
            "; {} created and removed again (transient, hidden)",
            crate::view::group_digits(u64::from(set.summary.transient))
        );
    }
    text
}

/// What is said when the list is shorter than the counts (#661); `None` when
/// every line is listed.
#[must_use]
pub fn left_out(set: &ChangeSet) -> Option<String> {
    let more = set.left_out();
    (more > 0).then(|| {
        format!(
            "The list has the first {} files of each kind; {} more are counted, not listed.",
            crate::view::group_digits(u64::try_from(MAX_LINES).unwrap_or(u64::MAX)),
            crate::view::group_digits(more)
        )
    })
}

/// What the gaps in the range say, one line each; empty when there are none.
#[must_use]
pub fn gap_lines(set: &ChangeSet) -> Vec<String> {
    set.summary
        .gaps
        .iter()
        .map(|gap| {
            let root = set.roots.get(&gap.root).map_or("a watch", String::as_str);
            let root = root.strip_prefix(r"\\?\").unwrap_or(root);
            if gap.reconciled {
                format!("{root}: changes were missed, a scan of the folder found them")
            } else {
                format!("{root}: changes were missed and no scan covered them")
            }
        })
        .collect()
}

/// What the worker thread leaves for the panel.
#[derive(Default)]
struct Shared {
    markers: Vec<Marker>,
    loading: bool,
    error: Option<String>,
    progress: Option<Progress>,
    running: bool,
    /// Which request the state belongs to; a newer one replaces it.
    generation: u64,
    result: Option<Diff>,
    /// Paths resolved after the diff came back (see `EAGER` in the store).
    /// Shared with the frame, which takes it without a copy (#661).
    names: Arc<HashMap<u64, String>>,
    /// A thread is resolving paths.
    resolving: bool,
    /// Copy list (#661).
    copy: CopyState,
}

/// Where Copy list is.
#[derive(Default)]
enum CopyState {
    /// Not asked for.
    #[default]
    Idle,
    /// A thread builds the text.
    Running,
    /// The text, for the clipboard at the next frame.
    Ready(String),
}

/// A finished diff with what the frame shows of it every time, computed
/// once on the diff's thread (#661).
#[derive(Clone)]
struct Diff {
    since: Since,
    set: Arc<ChangeSet>,
    totals: String,
    gaps: Vec<String>,
}

/// The panel.
pub struct ChangesPanel {
    segments: PathBuf,
    waker: Arc<dyn Fn() + Send + Sync>,
    offset: Arc<OffsetFn>,
    today: fn() -> DayKey,
    now: fn() -> u64,
    max_age_days: Option<u32>,
    shared: Arc<Mutex<Shared>>,
    cancel: CancelFlag,
    renaming: Option<(i64, String)>,
    asked: bool,
    status: Option<(bool, String)>,
}

impl ChangesPanel {
    /// A panel over the segments in `segments`.
    #[must_use]
    pub fn new(
        segments: PathBuf,
        waker: Arc<dyn Fn() + Send + Sync>,
        offset: Arc<OffsetFn>,
        clocks: Clocks,
    ) -> Self {
        Self {
            segments,
            waker,
            offset,
            today: clocks.0,
            now: clocks.1,
            max_age_days: None,
            shared: Arc::new(Mutex::new(Shared::default())),
            cancel: CancelFlag::new(),
            renaming: None,
            asked: false,
            status: None,
        }
    }

    /// The age limit of retention, for the warning before a marker goes.
    pub fn set_max_age_days(&mut self, days: Option<u32>) {
        self.max_age_days = days;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the markers again, on a thread.
    pub fn refresh(&self) {
        {
            let mut shared = self.lock();
            if shared.loading {
                return;
            }
            shared.loading = true;
        }
        let (dir, shared, waker) = (
            self.segments.clone(),
            Arc::clone(&self.shared),
            Arc::clone(&self.waker),
        );
        std::thread::spawn(move || {
            let found = markers::list(&dir);
            {
                let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
                shared.loading = false;
                match found {
                    Ok(mut list) => {
                        list.reverse();
                        shared.markers = list;
                        shared.error = None;
                    }
                    Err(error) => shared.error = Some(format!("markers: {error}")),
                }
            }
            waker();
        });
    }

    /// Reads the markers again once the engine has had time to commit the
    /// row it was just asked for.
    pub fn refresh_soon(&self) {
        let (dir, shared, waker) = (
            self.segments.clone(),
            Arc::clone(&self.shared),
            Arc::clone(&self.waker),
        );
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(900));
            if let Ok(mut list) = markers::list(&dir) {
                list.reverse();
                shared
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .markers = list;
            }
            waker();
        });
    }

    /// Starts the diff, stopping one that still runs.
    pub fn compute(&mut self, since: Since) {
        self.cancel.cancel();
        self.cancel = CancelFlag::new();
        let generation = {
            let mut shared = self.lock();
            shared.running = true;
            shared.progress = None;
            shared.error = None;
            shared.generation += 1;
            shared.generation
        };
        let (dir, shared, waker, cancel, now) = (
            self.segments.clone(),
            Arc::clone(&self.shared),
            Arc::clone(&self.waker),
            self.cancel.clone(),
            self.now,
        );
        std::thread::spawn(move || {
            let reader = Reader::new(&dir);
            let from = match &since {
                Since::Marker(id, _) => Ok(*id),
                Since::Minutes(minutes) => reader.id_before(now().saturating_sub(minutes * MINUTE)),
            };
            let outcome = from.and_then(|id| {
                reader.changes_since(id, &cancel, &mut |progress| {
                    let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
                    shared.progress = Some(progress);
                    drop(shared);
                    waker();
                })
            });
            let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
            // A newer request replaced this one: leave its state alone. A
            // stopped one keeps what it found, marked as partial.
            if shared.generation == generation {
                shared.running = false;
                match outcome {
                    Ok(set) => {
                        shared.names = Arc::default();
                        shared.copy = CopyState::Idle;
                        shared.result = Some(Diff {
                            totals: totals(&set),
                            gaps: gap_lines(&set),
                            since,
                            set: Arc::new(set),
                        });
                    }
                    Err(error) => shared.error = Some(format!("changes: {error}")),
                }
            }
            drop(shared);
            waker();
        });
    }

    /// The engine's answer to a marker command: shown under the buttons, and
    /// the list is read again when a marker was made or renamed.
    pub fn on_result(&mut self, ok: bool, message: &str) {
        self.status = Some((ok, message.to_owned()));
        if ok {
            self.refresh_soon();
        }
    }

    /// Stops the diff that runs.
    pub fn stop(&self) {
        self.cancel.cancel();
    }

    /// The finished diff, if any.
    #[must_use]
    pub fn result(&self) -> Option<(Since, Arc<ChangeSet>)> {
        self.lock()
            .result
            .as_ref()
            .map(|diff| (diff.since.clone(), Arc::clone(&diff.set)))
    }

    /// Lets go of the finished diff and the paths resolved for it: a long
    /// one holds a lot of memory (#661).
    pub fn clear(&self) {
        let mut shared = self.lock();
        shared.result = None;
        shared.names = Arc::default();
        shared.copy = CopyState::Idle;
    }

    /// Resolves the paths of `keys` on a thread, unless one is running.
    fn resolve(&self, set: &Arc<ChangeSet>, keys: Vec<u64>) {
        {
            let mut shared = self.lock();
            if shared.resolving || keys.is_empty() {
                return;
            }
            shared.resolving = true;
        }
        let (dir, shared, waker, set) = (
            self.segments.clone(),
            Arc::clone(&self.shared),
            Arc::clone(&self.waker),
            Arc::clone(set),
        );
        std::thread::spawn(move || {
            let found = Reader::new(&dir).resolve(&set, &keys);
            let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
            shared.resolving = false;
            // Only if the diff on screen is still this one.
            if shared
                .result
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(&current.set, &set))
            {
                if shared.names.len() >= NAMES_KEPT {
                    // What is on screen is looked up again; the rest was
                    // scrolled past (#661).
                    shared.names = Arc::default();
                }
                // In place, unless a frame holds the map right now.
                Arc::make_mut(&mut shared.names).extend(found);
            }
            drop(shared);
            waker();
        });
    }

    /// Draws the panel and returns what the user asked for.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<ChangesAction> {
        if !self.asked {
            self.asked = true;
            self.refresh();
        }
        let mut actions = Vec::new();
        ui.horizontal(|ui| {
            let mark = ui.button("Mark now");
            mark.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    "Mark now: name this moment in the log",
                )
            });
            if mark.on_hover_text("Name this moment (Ctrl+M)").clicked() {
                actions.push(ChangesAction::MarkNow);
            }
            if ui.button("Refresh markers").clicked() {
                self.refresh();
            }
        });
        if let Some((ok, text)) = &self.status {
            let color = if *ok {
                ui.visuals().text_color()
            } else {
                ui.visuals().error_fg_color
            };
            ui.colored_label(color, text);
        }
        let (markers, error) = {
            let shared = self.lock();
            (shared.markers.clone(), shared.error.clone())
        };
        if let Some(error) = error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        self.marker_list(ui, &markers, &mut actions);
        ui.horizontal(|ui| {
            ui.label("Changes in the last:");
            for (label, minutes) in RANGES {
                let button = ui.button(label);
                button.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        format!("What changed in the last {label}"),
                    )
                });
                if button.clicked() {
                    self.compute(Since::Minutes(minutes));
                }
            }
        });
        ui.separator();
        self.result_view(ui, &mut actions);
        actions
    }

    fn marker_list(
        &mut self,
        ui: &mut egui::Ui,
        markers: &[Marker],
        actions: &mut Vec<ChangesAction>,
    ) {
        if markers.is_empty() {
            ui.label("No markers yet. Mark a moment, do something, then ask what changed.");
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("markers")
            .max_height(150.0)
            .show(ui, |ui| {
                for marker in markers {
                    ui.horizontal(|ui| {
                        self.marker_row(ui, marker, actions);
                    });
                }
            });
    }

    fn marker_row(&mut self, ui: &mut egui::Ui, marker: &Marker, actions: &mut Vec<ChangesAction>) {
        let editing = self
            .renaming
            .as_ref()
            .is_some_and(|(id, _)| *id == marker.event_id);
        if editing {
            let mut done = None;
            if let Some((_, text)) = self.renaming.as_mut() {
                let edit = ui.add(egui::TextEdit::singleline(text).desired_width(220.0));
                edit.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::TextInput, true, "New marker name")
                });
                edit.request_focus();
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    done = Some(true);
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = Some(false);
                }
            }
            if ui.button("Save name").clicked() {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() {
                done = Some(false);
            }
            match done {
                Some(true) => {
                    if let Some((id, name)) = self.renaming.take() {
                        actions.push(ChangesAction::Rename {
                            event_id: u64::try_from(id).unwrap_or(0),
                            name,
                        });
                    }
                }
                Some(false) => self.renaming = None,
                None => {}
            }
            return;
        }
        ui.label(egui::RichText::new(&marker.name).strong());
        ui.label(format_time(
            u64::try_from(marker.created_ts).unwrap_or(0),
            (self.offset)(u64::try_from(marker.created_ts).unwrap_or(0)),
        ));
        if markers::expires_soon(&marker.segment, (self.today)(), self.max_age_days) {
            ui.colored_label(ui.visuals().warn_fg_color, "! goes with its day file soon")
                .on_hover_text(
                    "Markers are deleted with the day file they are in, by the retention \
                     limits. Export what you need before then.",
                );
        }
        let since = ui.button("Changes since");
        since.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                format!("What changed since marker {}", marker.name),
            )
        });
        if since.clicked() {
            self.compute(Since::Marker(marker.event_id, marker.name.clone()));
        }
        if marker.open_segment {
            let rename = ui.button("Rename");
            rename.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    format!("Rename marker {}", marker.name),
                )
            });
            if rename.clicked() {
                self.renaming = Some((marker.event_id, marker.name.clone()));
            }
        }
    }

    fn result_view(&mut self, ui: &mut egui::Ui, actions: &mut Vec<ChangesAction>) {
        let (running, progress, result, names, copying, copied) = {
            let mut shared = self.lock();
            (
                shared.running,
                shared.progress,
                shared.result.clone(),
                Arc::clone(&shared.names),
                matches!(shared.copy, CopyState::Running),
                match std::mem::take(&mut shared.copy) {
                    CopyState::Ready(text) => Some(text),
                    other => {
                        shared.copy = other;
                        None
                    }
                },
            )
        };
        if let Some(text) = copied {
            ui.ctx().copy_text(text);
        }
        if running {
            ui.horizontal(|ui| {
                ui.spinner();
                let text = progress.map_or_else(
                    || String::from("Reading the log..."),
                    |p| {
                        format!(
                            "Reading the log... {} rows, day file {} of {}",
                            p.scanned,
                            (p.segments_done + 1).min(p.segments),
                            p.segments
                        )
                    },
                );
                ui.label(text);
                if ui.button("Stop").clicked() {
                    self.stop();
                }
            });
        }
        let Some(diff) = result else {
            if !running {
                ui.label("Pick a marker, or a time span, to see what changed.");
            }
            return;
        };
        Self::heading(ui, &diff);
        ui.horizontal(|ui| {
            self.copy_button(ui, &diff.set, copying);
            if ui
                .button("Clear")
                .on_hover_text("Close this list and free its memory")
                .clicked()
            {
                self.clear();
            }
        });
        self.list(ui, &diff.set, &names, actions);
    }

    fn heading(ui: &mut egui::Ui, diff: &Diff) {
        let set = &diff.set;
        ui.strong(format!("What changed {}", diff.since.describe()));
        if set.cancelled {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "! Stopped early: this list is partial.",
            );
        }
        if set.summary.incomplete() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "! Incomplete: the log has holes in this range.",
            );
        }
        for line in &diff.gaps {
            ui.label(line);
        }
        ui.label(&diff.totals);
        if let Some(text) = left_out(set) {
            ui.label(text);
        }
        if set.summary.transient > 0 {
            ui.small("Files that only existed inside the range are counted, not listed.");
        }
    }

    /// The Copy list button. The paths are resolved and the text built on a
    /// thread (#661); the next frame puts it on the clipboard.
    fn copy_button(&self, ui: &mut egui::Ui, set: &Arc<ChangeSet>, copying: bool) {
        if set.summary.rows.len() > COPY_LIMIT {
            ui.small(format!(
                "The list is long: Copy list takes the first {COPY_LIMIT}."
            ));
        }
        let label = if copying { "Copying..." } else { "Copy list" };
        if ui.add_enabled(!copying, egui::Button::new(label)).clicked() {
            self.copy(set);
        }
    }

    /// Builds the text of Copy list on a thread.
    fn copy(&self, set: &Arc<ChangeSet>) {
        let names = {
            let mut shared = self.lock();
            if matches!(shared.copy, CopyState::Running) {
                return;
            }
            shared.copy = CopyState::Running;
            Arc::clone(&shared.names)
        };
        let (dir, shared, waker, set) = (
            self.segments.clone(),
            Arc::clone(&self.shared),
            Arc::clone(&self.waker),
            Arc::clone(set),
        );
        std::thread::spawn(move || {
            let text = copy_text(&set, &names, |keys| Reader::new(&dir).resolve(&set, keys));
            let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
            let current = shared
                .result
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(&current.set, &set));
            shared.copy = if current {
                CopyState::Ready(text)
            } else {
                CopyState::Idle
            };
            drop(shared);
            waker();
        });
    }

    /// The virtualized list of lines.
    fn list(
        &self,
        ui: &mut egui::Ui,
        set: &Arc<ChangeSet>,
        names: &HashMap<u64, String>,
        actions: &mut Vec<ChangesAction>,
    ) {
        let total = set.summary.rows.len();
        let height = ui.text_style_height(&egui::TextStyle::Body) + 6.0;
        egui::ScrollArea::vertical()
            .id_salt("changes")
            .auto_shrink([false, false])
            .show_rows(ui, height, total, |ui, range| {
                // Paths the set did not resolve are fetched for what is on
                // screen only.
                let missing: Vec<u64> = set
                    .summary
                    .rows
                    .iter()
                    .skip(range.start)
                    .take(range.len())
                    .flat_map(|row| std::iter::once(row.key).chain(row.from))
                    .filter(|key| path_of(set, names, *key) == PENDING)
                    .collect();
                self.resolve(set, missing);
                let visible: Vec<Line> = set
                    .summary
                    .rows
                    .iter()
                    .skip(range.start)
                    .take(range.len())
                    .map(|row| line_of(set, names, row))
                    .collect();
                for line in &visible {
                    ui.horizontal(|ui| {
                        ui.monospace(line.glyph);
                        ui.label(line.label);
                        // The link first, from the right; the path gets what
                        // is left and is cut, never the link (#642).
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let raw = ui.link(format!(
                                "raw events: {}",
                                crate::view::group_digits(u64::from(line.raw_events))
                            ));
                            raw.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Link,
                                    true,
                                    format!(
                                        "Show the {} raw rows of {}",
                                        line.raw_events, line.path
                                    ),
                                )
                            });
                            if raw.clicked() {
                                let (dir, name) = split_path(&line.path);
                                actions.push(ChangesAction::ShowRows { dir, name });
                            }
                            if line.modified {
                                ui.label("(also changed)");
                            }
                            let shown = match &line.from {
                                Some(from) => format!("{from}  ->  {}", line.path),
                                None => line.path.clone(),
                            };
                            let shown = crate::rows::shown_text(&shown);
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    crate::watches::path_label(ui, &shown);
                                },
                            );
                        });
                    });
                }
            });
    }
}

/// The text of Copy list: the first [`COPY_LIMIT`] lines as TSV, the paths
/// that are not known yet resolved with `resolve`.
fn copy_text(
    set: &ChangeSet,
    names: &HashMap<u64, String>,
    resolve: impl FnOnce(&[u64]) -> HashMap<u64, String>,
) -> String {
    let first: Vec<&Net<u64>> = set.summary.rows.iter().take(COPY_LIMIT).collect();
    let keys: Vec<u64> = first
        .iter()
        .flat_map(|row| std::iter::once(row.key).chain(row.from))
        .filter(|key| path_of(set, names, *key) == PENDING)
        .collect();
    let found = resolve(&keys);
    let mut text = String::from("change\tpath\tfrom\traw events\n");
    for row in first {
        let path = |key: u64| {
            found
                .get(&key)
                .map_or_else(|| path_of(set, names, key), String::as_str)
                .to_owned()
        };
        let (glyph, label) = words(row.kind);
        let line = Line {
            glyph,
            label,
            path: path(row.key),
            from: row.from.map(path),
            modified: row.modified,
            raw_events: row.raw_events,
        };
        text.push_str(&line.tsv());
        text.push('\n');
    }
    text
}

/// The folder and the file name of a path.
#[must_use]
pub fn split_path(path: &str) -> (String, String) {
    path.rsplit_once('\\').map_or_else(
        || (String::new(), path.to_owned()),
        |(dir, name)| (dir.to_owned(), name.to_owned()),
    )
}

#[cfg(test)]
mod tests;
