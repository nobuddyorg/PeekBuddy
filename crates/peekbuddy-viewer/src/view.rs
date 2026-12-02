//! The event grid (#66): a virtualized table over a log of millions of rows,
//! with live tail and follow mode.
//!
//! [`LogView`] ties the pieces together and draws them:
//!
//! * [`crate::timeline`] decides which pages the visible rows need;
//! * [`crate::worker`] reads them on its own thread and follows the log;
//! * [`crate::follow`] and [`crate::selection`] are the two small state
//!   machines;
//! * `egui_table` lays out the rows. It draws only the visible ones, so the
//!   cost of a frame does not depend on the size of the log.
//!
//! The **compact** toggle folds renames, saves and bursts behind their newest
//! row ([`crate::compact`]); folded rows keep their place in the scrollbar
//! but have no height.
//!
//! A page that has not arrived is drawn as an ellipsis row; the UI thread
//! never waits for the database.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io;
use std::ops::Range;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::colwidth::Widths;
use egui_table::{
    AutoSizeMode, CellInfo, Column, HeaderCellInfo, HeaderRow, PrefetchInfo, Table, TableDelegate,
    TableState,
};
use peekbuddy_core::event::Flags;
use peekbuddy_core::query::{CancelFlag, Filter};

use crate::compact::{Fold, Folds, LiveFolds};
use crate::debounce::{DELAY, Debounce};
use crate::filterspec::{
    Chip, Field, FilterSpec, PatternKind, Span, SpecError, format_local_time, parse_local_time,
    today_start,
};
use crate::follow::Follow;
use crate::order::Order;
use crate::rows::{GridRow, OffsetFn, RowClass};
use crate::selection::{Selection, Step};
use crate::source::PageSource;
use crate::timeline::{Extent, Fetch, MAX_ROWS, PAGE, Tail, Timeline};
use crate::worker::{Job, Reply, TailMode, Worker};

/// Height of a row in points. Fixed, so the scroll maths is O(1).
pub const ROW_HEIGHT: f32 = 22.0;
/// Height of the header row.
pub const HEADER_HEIGHT: f32 = 26.0;

/// A column of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Col {
    /// When the event was recorded, local time.
    Time,
    /// What happened.
    Kind,
    /// Where, middle-elided.
    Path,
    /// Where it was before a rename.
    OldPath,
    /// How big, when known.
    Size,
    /// Which mechanism saw it.
    Source,
}

impl Col {
    /// Every column, in the order the chooser lists them.
    pub const ALL: [Self; 6] = [
        Self::Time,
        Self::Kind,
        Self::Path,
        Self::OldPath,
        Self::Size,
        Self::Source,
    ];

    /// The name in `settings.toml` (`[view] columns`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::Kind => "kind",
            Self::Path => "path",
            Self::OldPath => "old_path",
            Self::Size => "size",
            Self::Source => "source",
        }
    }

    /// The column for a settings name; the reserved names (`process`,
    /// `volume`, `raw`) are not columns of this build.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|col| col.name() == name)
    }

    /// The header text.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Time => "Time",
            Self::Kind => "Kind",
            Self::Path => "Path",
            Self::OldPath => "Old path",
            Self::Size => "Size",
            Self::Source => "Source",
        }
    }

    /// What the header says when the pointer rests on it.
    #[must_use]
    pub const fn tip(self) -> &'static str {
        match self {
            Self::Time => {
                "Local time the event was recorded; hover a row for UTC. Rows are in the order \
                 they were stored. Rows found by a reconcile scan carry the time they were \
                 detected, so times can step back."
            }
            Self::Kind => "What happened. A symbol and a word, never a colour alone.",
            Self::Path => "The full path; hover a row to read it all.",
            Self::OldPath => "The path before a rename.",
            Self::Size => "Size after the change, when Windows reported it.",
            Self::Source => {
                "RDCW and USN are live changes; RECONCILE rows were found by a scan after a gap."
            }
        }
    }

    /// How wide a column may grow when the table has room to spare: the
    /// paths take it, the short columns stay near their natural width.
    const fn max_width(self) -> f32 {
        match self {
            Self::Path | Self::OldPath => 2400.0,
            Self::Time | Self::Kind | Self::Size | Self::Source => self.width() * 1.25,
        }
    }

    /// The id `egui_table` keeps the width of this column under.
    fn id(self) -> egui::Id {
        egui::Id::unique(("viewer_column", self.name()))
    }

    const fn width(self) -> f32 {
        match self {
            Self::Time => 180.0,
            Self::Kind => 170.0,
            Self::Path => 520.0,
            Self::OldPath => 320.0,
            Self::Size => 90.0,
            Self::Source => 100.0,
        }
    }
}

/// The visible columns for the names in `settings.toml`; never none.
#[must_use]
pub fn columns_from(names: &[String]) -> Vec<Col> {
    let mut out: Vec<Col> = Vec::new();
    for col in names.iter().filter_map(|name| Col::from_name(name)) {
        if !out.contains(&col) {
            out.push(col);
        }
    }
    if out.is_empty() {
        out = vec![Col::Time, Col::Kind, Col::Path];
    }
    out
}

/// Where the grid stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// The extent of the log is being read.
    Loading,
    /// Rows can be shown (maybe none).
    Ready,
    /// Reading failed; browsing is not possible.
    Failed(String),
}

/// What the user did in the grid that the app has to carry out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewEvent {
    /// The visible columns changed; these are the new names for
    /// `[view] columns`.
    ColumnsChanged(Vec<String>),
    /// The details pane was opened or closed (`true`: open).
    DetailsToggled(bool),
    /// The compact view was switched (`true`: on).
    CompactToggled(bool),
    /// The time column was clicked: the rows are now in this order, for
    /// `[viewer] oldest_first`.
    OrderChanged(Order),
    /// The user resized columns and let go: these are the widths by column
    /// name for `[viewer] column_widths`.
    ColumnWidthsChanged(BTreeMap<String, u32>),
    /// Show a path in Explorer: select the item (`select`), or open the
    /// folder it is in. The app does it off the UI thread.
    Open {
        /// The path as stored.
        path: String,
        /// Select the item instead of opening its folder.
        select: bool,
    },
    /// A filter was saved or removed: the saved filters by name, for
    /// `[viewer.saved_filters]` (#647).
    SavedFiltersChanged(BTreeMap<String, String>),
    /// The CSV options of an export changed, for `[viewer] export_bom` and
    /// `export_excel_safe` (#650).
    ExportOptionsChanged(peekbuddy_core::export::Options),
    /// "Save as": the app asks where, starting in `folder` with `file_name`,
    /// and hands the answer to [`LogView::export_to`] (#650).
    SaveAs {
        /// The format to write.
        format: peekbuddy_core::export::Format,
        /// The folder the dialog opens in: the exports folder.
        folder: std::path::PathBuf,
        /// The name the dialog suggests.
        file_name: String,
    },
}

/// What a row's context menu asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum RowAction {
    CopyPath(String),
    CopyRows,
    FilterFolder(String),
    FilterFile(String),
    FilterKind(Chip),
    Open { path: String, select: bool },
}

/// The current time as FILETIME ticks (100 ns since 1601, UTC).
#[must_use]
pub fn filetime_now() -> u64 {
    const UNIX_TO_FILETIME: u64 = 11_644_473_600;
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            (since.as_secs() + UNIX_TO_FILETIME) * 10_000_000
                + u64::from(since.subsec_nanos() / 100)
        })
}

/// A number with thin grouping: `1 234 567`.
#[must_use]
pub fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    out
}

/// The SHA-256 part of the details pane (#85): a button, or the state of
/// `hashing` when it is this row's. `true` when the user asks for a hash.
fn hash_section(ui: &mut egui::Ui, hashing: Option<&crate::hasher::Hashing>) -> bool {
    use crate::hasher::State;

    ui.separator();
    let ask = |ui: &mut egui::Ui, text: &str| {
        ui.button(text)
            .on_hover_text(
                "Reads the file as it is now, not as it was at the time of this row. \
                 A file whose data is in the cloud is not read.",
            )
            .clicked()
    };
    let Some(hashing) = hashing else {
        return ask(ui, "SHA-256 of the file now");
    };
    match hashing.state() {
        State::Running => {
            ui.label(format!(
                "Reading the file: {} bytes so far",
                group_digits(hashing.read())
            ));
            if ui.button("Cancel hash").clicked() {
                hashing.cancel();
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
            false
        }
        State::Done(digest) => {
            ui.label(egui::RichText::new("SHA-256 of the file now").strong());
            ui.add(egui::Label::new(egui::RichText::new(&digest).monospace()).selectable(true));
            if ui.button("Copy hash").clicked() {
                ui.ctx().copy_text(digest);
            }
            false
        }
        State::Cancelled => {
            ui.label("Hash cancelled.");
            ask(ui, "SHA-256 of the file now")
        }
        State::Placeholder => {
            ui.label(
                "Not hashed: the file's data is in the cloud, and reading it would \
                 download it.",
            );
            false
        }
        State::Failed(error) => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("The file could not be read: {error}"),
            );
            ask(ui, "Try again")
        }
    }
}

/// The grid and everything it needs.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of the view: watching, reloading, first page, advanced row open, focus request"
)]
pub struct LogView {
    worker: Worker,
    filter: Filter,
    generation: u64,
    cancel: CancelFlag,
    timeline: Timeline<GridRow>,
    follow: Follow,
    /// The Log tab is shown (#664).
    shown: bool,
    /// What the worker was last told the tail is for.
    tail_mode: TailMode,
    selection: Selection,
    columns: Vec<Col>,
    phase: Phase,
    watching: bool,
    visible: Range<u64>,
    /// Rows scanned so far by a filtered read, while one runs.
    scanned: u64,
    pub(crate) scroll_to: Option<(u64, egui::Align)>,
    status: Status,
    /// `[view] coalesce_ms`: the window of a compact group (#645).
    coalesce_ms: u32,
    /// Where the grid was drawn last, for the "new events" pill (#631).
    grid_rect: Option<egui::Rect>,
    /// What the last copy left out, for the selection size it was made
    /// for (#636).
    copy_note: Option<(u64, String)>,
    first_page: bool,
    /// The details pane is open.
    details: bool,
    /// Where exports read from and go to: the segments and the exports folder.
    export_dirs: Option<(std::path::PathBuf, std::path::PathBuf)>,
    /// Why the last export could not start (#646).
    export_failed: Option<String>,
    /// The saved filters by name, as text (#647).
    saved_filters: BTreeMap<String, String>,
    /// The name being typed for "Save current as...".
    saving: Option<String>,
    /// The CSV options of an export (#650).
    export_options: peekbuddy_core::export::Options,
    /// What the user should know about the target of the export: one in a
    /// watched folder shows up in the log.
    export_note: Option<String>,
    /// The export that runs or has just ended.
    export: Option<crate::exporter::Export>,
    /// How a file is hashed on demand (#85); `None` where nothing can read
    /// files (off Windows).
    hasher: Option<Arc<crate::hasher::HashFn>>,
    /// The hash of a row's file that runs or has ended.
    hashing: Option<crate::hasher::Hashing>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// Set by a row's context menu, handled after the table.
    action: Option<RowAction>,
    /// What the filter bar shows and the user is editing.
    spec: FilterSpec,
    /// Why the spec cannot be applied; the previous results stay.
    spec_error: Option<SpecError>,
    debounce: Debounce,
    offset: Arc<OffsetFn>,
    /// The clock relative time spans are applied with; tests set their own.
    clock: fn() -> u64,
    /// The watch roots to choose from.
    roots: Vec<String>,
    /// A new filter waits for its extent: the old island is shown but not
    /// extended (its cursors belong to the old filter).
    reloading: bool,
    /// How many rows the view hides, when counted.
    hidden: Option<u64>,
    /// The hidden count is to be asked for once the first page is on its
    /// way: it reads the whole log and must not go first (#658).
    hidden_due: bool,
    /// A row menu asked for from the keyboard (#632): the menu key or
    /// Shift+F10 on the cursor row.
    key_menu: Option<KeyMenu>,
    /// The cursor moved by key: the row's accessibility node takes the
    /// focus, so a screen reader announces the row (#633).
    focus_row: bool,
    /// The advanced row of the bar is open.
    more: bool,
    /// The text form being edited, and what is wrong with it.
    text: String,
    text_error: Option<String>,
    /// The From and To fields of a custom range, as typed (local time).
    range_from: String,
    range_to: String,
    range_error: Option<String>,
    focus_search: bool,
    /// The compact view is on: groups are folded inside the held rows.
    compact: bool,
    /// The heads of the groups the user opened.
    expanded: BTreeSet<i64>,
    /// Bumped when `expanded` changes.
    expanded_gen: u64,
    folds: Folds,
    /// The deriver of the held rows, fed as rows arrive (#659).
    live_folds: Option<LiveFolds>,
    /// What `folds` was made from: timeline revision, mode, `expanded_gen`.
    folds_key: Option<(u64, bool, u64)>,
    /// Which end of the log the grid starts at (F5).
    order: Order,
    /// Rows came in while following oldest first and the grid is about to
    /// scroll to them: the next frame must not take the old position for
    /// "the user scrolled away".
    pin_follow: bool,
    /// The order changed and the new view has not started yet: it starts at
    /// the newest rows whatever the old position was.
    reorder: bool,
    /// A key moved the cursor and the folds around it may not be known yet
    /// (End jumps before the far rows are held): once they are, a cursor on
    /// a folded row moves to a row that is shown.
    settle_cursor: bool,
    /// The widths the user chose for the columns (#347).
    widths: Widths,
}

/// The status line, rebuilt only when what it says changes.
#[derive(Default)]
struct Status {
    key: (u64, bool, u64, u64, u64, bool),
    text: String,
}

/// Space between the "new events" pill and the edge of the grid it sits on.
const PILL_GAP: f32 = 6.0;

/// How many indexes of `range` lie in the held island `top..top + len`.
fn held_in(range: &std::ops::RangeInclusive<u64>, top: u64, len: usize) -> u64 {
    let end = top.saturating_add(u64::try_from(len).unwrap_or(u64::MAX));
    let low = (*range.start()).max(top);
    let high = range.end().saturating_add(1).min(end);
    high.saturating_sub(low)
}

impl std::fmt::Debug for LogView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LogView")
            .field("phase", &self.phase)
            .field("rows", &self.timeline.len())
            .finish_non_exhaustive()
    }
}

/// Whether `filter` leaves the whole id sequence to browse (hidden rows
/// aside): then a scrollbar position is an id by arithmetic.
fn is_seekable(filter: &Filter) -> bool {
    let plain = Filter {
        hide: filter.hide,
        ..Filter::default()
    };
    // `Filter` has no `PartialEq`: compare the fields that matter.
    filter.kinds.as_ref().is_none_or(|kinds| kinds.is_all())
        && filter.root.is_none()
        && filter.time == plain.time
        && filter.subtree.is_none()
        && filter.name.is_none()
        && filter.pattern.is_none()
}

impl LogView {
    /// Starts reading `source` with `filter`; `wake` runs when something
    /// arrived for the UI.
    ///
    /// # Errors
    ///
    /// The error from starting the worker thread.
    pub fn new(
        source: Arc<dyn PageSource>,
        offset: Arc<OffsetFn>,
        wake: Arc<dyn Fn() + Send + Sync>,
        spec: FilterSpec,
        roots: Vec<String>,
        columns: &[String],
    ) -> io::Result<Self> {
        let now = filetime_now();
        let (filter, spec_error) = match spec.to_filter(now, offset(now)) {
            Ok(filter) => (filter, None),
            Err(error) => (Filter::default_view(), Some(error)),
        };
        let worker = Worker::start(source, Arc::clone(&offset), Arc::clone(&wake))?;
        let view = Self {
            worker,
            filter,
            generation: 1,
            cancel: CancelFlag::new(),
            timeline: Timeline::new(None, true, true),
            follow: Follow::default(),
            shown: true,
            tail_mode: TailMode::default(),
            selection: Selection::default(),
            columns: columns_from(columns),
            phase: Phase::Loading,
            watching: false,
            visible: 0..0,
            scanned: 0,
            scroll_to: None,
            status: Status::default(),
            grid_rect: None,
            coalesce_ms: peekbuddy_core::settings::DEFAULT_COALESCE_MS,
            copy_note: None,
            first_page: false,
            details: true,
            export_dirs: None,
            export_failed: None,
            saved_filters: BTreeMap::new(),
            saving: None,
            export_options: peekbuddy_core::export::Options::default(),
            export_note: None,
            export: None,
            hasher: None,
            hashing: None,
            wake,
            action: None,
            text: spec.to_text(),
            spec,
            spec_error,
            debounce: Debounce::new(DELAY),
            offset,
            clock: filetime_now,
            roots,
            reloading: false,
            hidden: None,
            hidden_due: false,
            key_menu: None,
            focus_row: false,
            more: false,
            text_error: None,
            range_from: String::new(),
            range_to: String::new(),
            range_error: None,
            focus_search: false,
            compact: false,
            expanded: BTreeSet::new(),
            expanded_gen: 0,
            folds: Folds::default(),
            live_folds: None,
            folds_key: None,
            order: Order::default(),
            pin_follow: false,
            reorder: false,
            settle_cursor: false,
            widths: Widths::default(),
        };
        view.worker.send(Job::Extent { generation: 1 });
        Ok(view)
    }

    /// Whether the first page (or the knowledge that there is none) has
    /// arrived: the viewer's first frame counts from here (F7).
    #[must_use]
    pub const fn first_page_ready(&self) -> bool {
        self.first_page
    }

    /// Rows held, for tests and diagnostics.
    #[must_use]
    pub fn held_rows(&self) -> usize {
        self.timeline.len()
    }

    /// The visible columns.
    #[must_use]
    pub fn columns(&self) -> &[Col] {
        &self.columns
    }

    /// The phase.
    #[must_use]
    pub const fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The rows the selection covers, newest first, that are held.
    pub fn selected_rows(&self) -> impl Iterator<Item = &GridRow> {
        let range = self.selection.range();
        range
            .into_iter()
            .flatten()
            .filter_map(|index| self.timeline.row_at(index))
    }

    /// Uses `clock` instead of the system clock for relative time spans
    /// (tests).
    pub fn set_clock(&mut self, clock: fn() -> u64) {
        self.clock = clock;
    }

    /// Takes `[view] coalesce_ms`; the compact view groups again with it.
    pub fn set_coalesce_ms(&mut self, ms: u32) {
        if self.coalesce_ms != ms {
            self.coalesce_ms = ms;
            self.folds_key = None;
        }
    }

    /// The order the grid shows its rows in.
    #[must_use]
    pub const fn order(&self) -> Order {
        self.order
    }

    /// Shows the rows in `order`, starting over at the newest rows (the
    /// time column header does this). The filter stays.
    pub fn set_order(&mut self, order: Order) {
        if order == self.order {
            return;
        }
        self.order = order;
        self.expanded_gen += 1;
        self.pin_follow = false;
        self.reorder = true;
        self.set_filter(self.filter.clone());
    }

    /// Scrolls so that the newest row is in sight: the top when newest
    /// first, the bottom when oldest first.
    fn scroll_to_newest(&mut self) {
        self.scroll_to = Some(match self.order {
            Order::Descending => (0, egui::Align::TOP),
            Order::Ascending => (self.timeline.newest_row(), egui::Align::BOTTOM),
        });
    }

    /// Starts over with another filter: the old reads are cancelled and the
    /// first page of the new view is fetched. Until its extent arrives the old
    /// rows stay on screen, so typing does not flicker.
    fn set_filter(&mut self, filter: Filter) {
        self.cancel.cancel();
        self.cancel = CancelFlag::new();
        self.generation += 1;
        self.filter = filter;
        self.watching = false;
        self.scanned = 0;
        self.hidden = None;
        self.hidden_due = false;
        self.selection.clear();
        self.follow = Follow::default();
        self.reloading = true;
        self.worker.send(Job::StopTail);
        self.worker.send(Job::Extent {
            generation: self.generation,
        });
    }

    /// The spec being edited changed: the filter text follows, and the filter
    /// is applied after the pause.
    fn spec_changed(&mut self) {
        self.text = self.spec.to_text();
        self.text_error = None;
        self.debounce.touch(Instant::now());
    }

    /// The From and To fields show the custom range of the spec, or are empty
    /// when the spec has none.
    fn sync_range_fields(&mut self) {
        let (from, to) = match self.spec.span {
            Span::Between { from, to } => (from, to),
            _ => (None, None),
        };
        let zone = Arc::clone(&self.offset);
        let show = |ticks: Option<u64>| {
            ticks.map_or_else(String::new, |ticks| format_local_time(ticks, zone(ticks)))
        };
        self.range_from = show(from);
        self.range_to = show(to);
        self.range_error = None;
    }

    /// Reads the From and To fields into the spec. Returns whether the spec
    /// changed; a field that is not a time says so and leaves the spec alone.
    fn range_edited(&mut self) -> bool {
        let zone = Arc::clone(&self.offset);
        let read = |text: &str, end: bool| -> Result<Option<u64>, String> {
            if text.trim().is_empty() {
                Ok(None)
            } else {
                parse_local_time(text, &*zone, end).map(Some)
            }
        };
        let (from, to) = match (read(&self.range_from, false), read(&self.range_to, true)) {
            (Ok(from), Ok(to)) => (from, to),
            (Err(error), _) => {
                self.range_error = Some(format!("From: {error}"));
                return false;
            }
            (_, Err(error)) => {
                self.range_error = Some(format!("To: {error}"));
                return false;
            }
        };
        self.range_error = None;
        let span = if from.is_none() && to.is_none() {
            Span::Any
        } else {
            Span::Between { from, to }
        };
        if span == self.spec.span {
            return false;
        }
        self.spec.span = span;
        true
    }

    /// Shows the raw rows of one path: its file name, below its folder.
    pub fn show_path(&mut self, dir: &str, name: &str) {
        // Only the file: kinds, a span or a pattern left from before would
        // show fewer rows than the link counted (#646).
        self.spec = FilterSpec {
            name: name.to_owned(),
            subtree: (!dir.is_empty()).then(|| dir.to_owned()),
            ..FilterSpec::default()
        };
        self.sync_range_fields();
        self.text = self.spec.to_text();
        self.apply_spec();
    }

    /// Applies the spec: compiles it, and on success reads the new view. An
    /// invalid spec keeps the previous results and says why.
    fn apply_spec(&mut self) {
        let now = (self.clock)();
        match self.spec.to_filter(now, (self.offset)(now)) {
            Ok(filter) => {
                self.spec_error = None;
                self.set_filter(filter);
            }
            Err(error) => self.spec_error = Some(error),
        }
    }

    /// Enables exporting: `segments` is where the rows are read, `exports`
    /// where the files go (inside the data directory, which is never watched).
    pub fn set_export_dirs(&mut self, segments: std::path::PathBuf, exports: std::path::PathBuf) {
        self.export_dirs = Some((segments, exports));
    }

    /// Cancels a running export (the partial file is removed) and a running
    /// hash. Called when the window closes.
    pub fn cancel_export(&self) {
        if let Some(export) = &self.export {
            export.cancel();
        }
        if let Some(hashing) = &self.hashing {
            hashing.cancel();
        }
    }

    /// Lets the details pane hash the file of a row on demand (#85).
    pub fn set_hasher(&mut self, hasher: Arc<crate::hasher::HashFn>) {
        self.hasher = Some(hasher);
    }

    /// Starts hashing the file at `path` (the row's exact UTF-16) for `row`;
    /// a hash still running is cancelled.
    fn start_hash(&mut self, row: i64, path: &[u16]) {
        let Some(hasher) = &self.hasher else {
            return;
        };
        if let Some(old) = &self.hashing {
            old.cancel();
        }
        #[cfg(windows)]
        let path = {
            use std::os::windows::ffi::OsStringExt as _;
            std::path::PathBuf::from(std::ffi::OsString::from_wide(path))
        };
        #[cfg(not(windows))]
        let path = std::path::PathBuf::from(String::from_utf16_lossy(path));
        self.hashing =
            crate::hasher::Hashing::start(row, path, Arc::clone(hasher), Arc::clone(&self.wake))
                .ok();
    }

    /// Starts an export of the current view in `format`.
    /// The name an export of `format` gets now.
    fn export_name(&self, format: peekbuddy_core::export::Format) -> String {
        let now = filetime_now();
        let stamp = crate::rows::format_time(now, (self.offset)(now));
        crate::exporter::file_name(&stamp, format)
    }

    fn start_export(&mut self, format: peekbuddy_core::export::Format) {
        let Some((_, exports)) = &self.export_dirs else {
            return;
        };
        let target = crate::exporter::free_target(exports, &self.export_name(format));
        self.export_to(target, format);
    }

    /// The CSV options an export uses (from `[viewer]`, #650).
    pub const fn set_export_options(&mut self, options: peekbuddy_core::export::Options) {
        self.export_options = options;
    }

    /// Exports the rows of the filter to `target`: the file "Save as" chose,
    /// or a free name in the exports folder (#650).
    pub fn export_to(
        &mut self,
        target: std::path::PathBuf,
        format: peekbuddy_core::export::Format,
    ) {
        let Some((segments, _)) = &self.export_dirs else {
            return;
        };
        let job = peekbuddy_store::export::Job {
            filter: self.filter.clone(),
            format,
            options: self.export_options,
        };
        // A file in a watched folder is a change like any other.
        let text = target.to_string_lossy().to_lowercase();
        let watched = self.roots.iter().any(|root| {
            let root = root.trim_start_matches(r"\\?\").to_lowercase();
            !root.is_empty() && text.trim_start_matches(r"\\?\").starts_with(&root)
        });
        self.export_note = watched
            .then(|| String::from("The file is in a watched folder: it shows up in the log."));
        // A folder that cannot be made is shown as a failed export.
        match crate::exporter::Export::start(
            segments,
            target,
            job,
            Arc::clone(&self.offset),
            Arc::clone(&self.wake),
        ) {
            Ok(export) => {
                self.export = Some(export);
                self.export_failed = None;
            }
            Err(error) => self.export_failed = Some(error.to_string()),
        }
    }

    /// Why the last export could not start, with Dismiss (#646). Returns
    /// whether it is shown.
    fn export_failure(&mut self, ui: &mut egui::Ui) -> bool {
        if self.export.is_some() {
            return false;
        }
        let Some(error) = &self.export_failed else {
            return false;
        };
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("Export failed: {error}"),
        );
        if ui.button("Dismiss").clicked() {
            self.export_failed = None;
        }
        true
    }

    /// The export menu, or the state of the export.
    fn export_ui(&mut self, ui: &mut egui::Ui, events: &mut Vec<ViewEvent>) {
        use crate::exporter::State;
        use peekbuddy_core::export::Format;

        if self.export_failure(ui) {
            return;
        }
        let Some(export) = &self.export else {
            if self.export_dirs.is_some() {
                let mut chosen = None;
                let mut save_as = None;
                let before = self.export_options;
                ui.menu_button("Export", |ui| {
                    if ui.button("CSV").clicked() {
                        chosen = Some(Format::Csv);
                        ui.close();
                    }
                    if ui.button("JSON Lines").clicked() {
                        chosen = Some(Format::JsonLines);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Save CSV as...").clicked() {
                        save_as = Some(Format::Csv);
                        ui.close();
                    }
                    if ui.button("Save JSON Lines as...").clicked() {
                        save_as = Some(Format::JsonLines);
                        ui.close();
                    }
                    ui.separator();
                    ui.checkbox(
                        &mut self.export_options.bom,
                        "CSV: byte order mark (for Excel)",
                    );
                    ui.checkbox(
                        &mut self.export_options.excel_safe,
                        "CSV: Excel-safe (prefix formula-like cells)",
                    );
                });
                if self.export_options != before {
                    events.push(ViewEvent::ExportOptionsChanged(self.export_options));
                }
                if let Some(format) = chosen {
                    self.start_export(format);
                }
                if let (Some(format), Some((_, exports))) = (save_as, &self.export_dirs) {
                    events.push(ViewEvent::SaveAs {
                        format,
                        folder: exports.clone(),
                        file_name: self.export_name(format),
                    });
                }
            }
            return;
        };
        let mut dismiss = false;
        if let Some(note) = &self.export_note {
            ui.label(note);
        }
        match export.state() {
            State::Running => {
                ui.label(format!(
                    "Exporting {} of about {} rows",
                    group_digits(export.written()),
                    group_digits(export.estimated())
                ));
                if ui.button("Cancel export").clicked() {
                    export.cancel();
                }
                // Progress at most ten times a second.
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            State::Done { rows, path } => {
                ui.label(format!(
                    "Exported {} rows to {}",
                    group_digits(rows),
                    path.display()
                ));
                if ui.button("Show in Explorer").clicked() {
                    events.push(ViewEvent::Open {
                        path: path.to_string_lossy().into_owned(),
                        select: true,
                    });
                }
                dismiss = ui.button("Dismiss").clicked();
            }
            State::Cancelled => {
                ui.label("Export cancelled; nothing was kept.");
                dismiss = ui.button("Dismiss").clicked();
            }
            State::Failed(error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    format!("Export failed: {error}"),
                );
                dismiss = ui.button("Dismiss").clicked();
            }
        }
        if dismiss {
            self.export = None;
        }
    }

    /// Opens or closes the details pane (from `[viewer] details_hidden`).
    pub const fn set_details(&mut self, open: bool) {
        self.details = open;
    }

    /// Switches the compact view (from `[viewer] compact`).
    pub fn set_compact(&mut self, on: bool) {
        self.compact = on;
        self.expanded.clear();
        self.expanded_gen += 1;
    }

    /// Whether the compact view is on.
    #[must_use]
    pub const fn compact(&self) -> bool {
        self.compact
    }

    /// The widths to restore (from `[viewer] column_widths`); they apply the
    /// first time the grid is drawn.
    pub fn set_column_widths(&mut self, saved: &BTreeMap<String, u32>) {
        self.widths = Widths::new(saved);
    }

    /// The watch roots the Watch filter offers: the engine's list, which
    /// changes when a folder is added or removed (#643).
    pub fn set_roots(&mut self, roots: Vec<String>) {
        self.roots = roots;
    }

    /// Whether the details pane is open.
    #[must_use]
    pub const fn details_open(&self) -> bool {
        self.details
    }

    /// The saved filters, from `[viewer.saved_filters]` (#647).
    pub fn set_saved_filters(&mut self, saved: BTreeMap<String, String>) {
        self.saved_filters = saved;
    }

    /// The text form of the filter, for `[viewer] filter`.
    #[must_use]
    pub fn filter_text(&self) -> String {
        self.spec.to_text()
    }

    /// Whether a new filter waits for the pause or for its first answer.
    #[must_use]
    pub fn is_applying(&self) -> bool {
        self.debounce.pending() || self.reloading
    }

    /// Stops the scan that is running; what was found stays.
    pub fn stop_scan(&mut self) {
        self.cancel.cancel();
        self.cancel = CancelFlag::new();
        self.timeline.abandon_pending();
        self.scanned = 0;
    }

    /// Drains what the worker found. Called once per frame, before drawing.
    pub fn logic(&mut self) {
        while let Some(reply) = self.worker.poll() {
            self.take(reply);
        }
        // Rows only for a shown view at the newest rows (#664).
        let mode = if !self.shown {
            TailMode::Hidden
        } else if self.follow.is_following() {
            TailMode::Rows
        } else {
            TailMode::Count
        };
        if mode != self.tail_mode {
            self.tail_mode = mode;
            self.worker.send(Job::TailMode(mode));
        }
        if self.debounce.due(Instant::now()) {
            self.apply_spec();
        } else if self.spec.span == Span::Today {
            // "Today" moves on at local midnight (#639).
            let now = (self.clock)();
            let start = today_start(now, (self.offset)(now));
            if self.filter.time.from.is_some_and(|from| from != start) {
                self.apply_spec();
            }
        }
        // A view with no row yet asks for its first page without waiting for
        // the table to be laid out (a streaming view has zero rows to lay out).
        let complete = self.timeline.at_newest() && self.timeline.at_oldest();
        if self.phase == Phase::Ready && !self.reloading && self.timeline.is_empty() && !complete {
            for fetch in self.timeline.plan(&self.visible) {
                self.send_page(fetch);
            }
        }
        if self.hidden_due {
            self.hidden_due = false;
            self.worker.send(Job::Hidden {
                generation: self.generation,
                filter: self.filter.clone(),
                cancel: self.cancel.clone(),
            });
        }
    }

    fn take(&mut self, reply: Reply) {
        match reply {
            Reply::Extent { generation, result } if generation == self.generation => {
                self.on_extent(result);
            }
            Reply::Page {
                generation,
                fetch,
                result,
            } if generation == self.generation => match result {
                Ok(fetched) => {
                    self.timeline.apply(&fetch, fetched);
                    if matches!(fetch, Fetch::Seek { .. }) {
                        self.first_page = true;
                        self.watch_tail();
                        self.stay_at_newest();
                    }
                }
                Err(error) => {
                    self.timeline.failed(&fetch);
                    self.first_page = true;
                    self.phase = Phase::Failed(error);
                }
            },
            Reply::Hidden {
                generation,
                count: Some(count),
            } if generation == self.generation => {
                self.hidden = Some(count);
                self.timeline.note_hidden(count);
            }
            Reply::Progress {
                generation,
                scanned,
            } if generation == self.generation => self.scanned = scanned,
            Reply::Tail {
                generation,
                fetched,
            } if generation == self.generation => match self.timeline.ingest_tail(fetched) {
                Tail::Merged(count) => match self.order {
                    // Above the old rows: they all move down.
                    Order::Descending => self.selection.shift_down(count),
                    // Below them: nothing moves, and following goes along.
                    Order::Ascending => self.stay_at_newest(),
                },
                Tail::Counted(count) => self.follow.arrived(count),
                Tail::Hole => self.watching = false,
                Tail::Nothing => {}
            },
            Reply::TailCount {
                generation,
                count,
                first,
                newest,
            } if generation == self.generation => {
                match self.timeline.ingest_count(count, first, newest) {
                    // Counted while another tab was shown: a view that
                    // follows goes to the newest rows (#664).
                    Tail::Counted(_) if self.follow.is_following() => self.resume(),
                    Tail::Counted(count) => self.follow.arrived(count),
                    Tail::Hole => self.watching = false,
                    Tail::Merged(_) | Tail::Nothing => {}
                }
            }
            // Replies of an older generation.
            Reply::Extent { .. }
            | Reply::Page { .. }
            | Reply::Hidden { .. }
            | Reply::Progress { .. }
            | Reply::Tail { .. }
            | Reply::TailCount { .. } => {}
        }
        if !self.watching && self.first_page {
            self.watch_tail();
        }
    }

    /// Oldest first, following means sitting at the last row: when the end
    /// of the view moves (a page landed, rows came in) the grid goes along.
    /// Newest first the new rows push in above the view, which stays at 0.
    fn stay_at_newest(&mut self) {
        if self.order == Order::Ascending && self.follow.is_following() {
            self.scroll_to_newest();
            self.pin_follow = true;
        }
    }

    fn on_extent(&mut self, result: Result<Option<Extent>, String>) {
        let extent = match result {
            Ok(extent) => extent,
            Err(error) => {
                self.first_page = true;
                self.phase = Phase::Failed(error);
                return;
            }
        };
        let seekable = is_seekable(&self.filter);
        self.timeline =
            Timeline::new(extent, seekable, self.filter.is_empty()).with_order(self.order);
        self.phase = Phase::Ready;
        self.reloading = false;
        if self.order == Order::Ascending || self.reorder {
            // A new view starts where following sits: at the newest rows.
            let rows = self.visible.end.saturating_sub(self.visible.start).max(1);
            self.visible = self.timeline.newest_view(rows);
            if self.reorder {
                self.scroll_to_newest();
            }
            self.stay_at_newest();
        }
        self.reorder = false;
        if extent.is_none() {
            // Nothing recorded yet: the empty view is the first page, and
            // the tail brings the first rows.
            self.timeline.empty_log();
            self.first_page = true;
        } else if self.filter.hide != Flags::NONE {
            // Sent by `logic` after the first page.
            self.hidden_due = true;
        }
        self.watch_tail();
    }

    fn watch_tail(&mut self) {
        if self.watching {
            return;
        }
        self.watching = true;
        self.worker.send(Job::WatchTail {
            generation: self.generation,
            filter: self.filter.clone(),
            cursor: self.timeline.tail_cursor(),
        });
    }

    /// Copies the selected rows that are held (#636). Nothing happens
    /// without a selection; a selection larger than the held rows copies
    /// those and the status line says how many, pointing to Export.
    fn copy_selection(&mut self, ctx: &egui::Context) {
        let Some(range) = self.selection.range() else {
            return;
        };
        let selected = range.end() - range.start() + 1;
        let held = held_in(&range, self.timeline.top(), self.timeline.len());
        ctx.copy_text(crate::rows::tsv(self.selected_rows()));
        self.copy_note = (held < selected).then(|| {
            (
                selected,
                format!(
                    "copied {} of them, the loaded rows only; Export writes the whole range",
                    group_digits(held)
                ),
            )
        });
    }

    /// The status text, rebuilt when it changes.
    fn status_text(&mut self) -> &str {
        let selected = self
            .selection
            .range()
            .map_or(0, |r| r.end() - r.start() + 1);
        let folded = self.folds.folded();
        let note = self
            .copy_note
            .as_ref()
            .filter(|(for_selected, _)| *for_selected == selected);
        let key = (
            self.timeline.total(),
            self.timeline.is_estimate() || self.compact,
            selected,
            self.scanned,
            folded,
            note.is_some(),
        );
        if self.status.key != key || self.status.text.is_empty() {
            self.status.key = key;
            let count = group_digits(self.timeline.total());
            let mut text = if key.1 {
                format!("about {count} events")
            } else {
                format!("{count} events")
            };
            if folded > 0 {
                let _ = write!(text, ", {} folded into groups", group_digits(folded));
            }
            if selected > 0 {
                let _ = write!(text, ", {} selected", group_digits(selected));
            }
            if let Some((_, note)) = note {
                let _ = write!(text, ", {note}");
            }
            self.status.text = text;
        }
        &self.status.text
    }

    /// Handles the keys of the grid: arrows, pages, Home and End, with Shift
    /// to extend the selection.
    fn keys(&mut self, ctx: &egui::Context) {
        // Ctrl+F focuses the search box and Esc clears it, wherever the focus
        // is, unless the Esc closes a menu or popup that is open (#638).
        let (find, escape) = ctx.input(|input| {
            (
                input.modifiers.command && input.key_pressed(egui::Key::F),
                input.key_pressed(egui::Key::Escape),
            )
        });
        if find {
            self.focus_search = true;
        }
        if escape && !egui::Popup::is_any_open(ctx) && !self.spec.name.is_empty() {
            self.spec.name.clear();
            self.spec_changed();
        }
        // A text field or another control has the keys; the grid's own
        // cursor node does not count (#633).
        if ctx.egui_wants_keyboard_input() && !ctx.memory(|memory| memory.has_focus(cursor_id())) {
            return;
        }
        // The menu key or Shift+F10 opens the cursor row's menu, as the
        // right mouse button does (#632).
        let menu = ctx.input(|input| {
            input.key_pressed(egui::Key::Menu)
                || (input.modifiers.shift && input.key_pressed(egui::Key::F10))
        });
        if menu && let Some(row) = self.selection.cursor() {
            self.key_menu = Some(KeyMenu {
                row,
                at: None,
                fresh: true,
            });
        }
        if ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Copy))
        }) {
            self.copy_selection(ctx);
        }
        let page = self
            .visible
            .end
            .saturating_sub(self.visible.start)
            .saturating_sub(1);
        let (step, shift) = ctx.input(|input| {
            let step = if input.key_pressed(egui::Key::ArrowDown) {
                Some(Step::Down)
            } else if input.key_pressed(egui::Key::ArrowUp) {
                Some(Step::Up)
            } else if input.key_pressed(egui::Key::PageDown) {
                Some(Step::PageDown(page))
            } else if input.key_pressed(egui::Key::PageUp) {
                Some(Step::PageUp(page))
            } else if input.key_pressed(egui::Key::Home) {
                Some(Step::Home)
            } else if input.key_pressed(egui::Key::End) {
                Some(Step::End)
            } else {
                None
            };
            (step, input.modifiers.shift)
        });
        let Some(step) = step else { return };
        // The grid takes the key: egui must not also move the focus to the
        // next control in that direction (#633).
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        let total = self.timeline.total();
        let Some(mut cursor) = self.selection.step(step, total, shift) else {
            return;
        };
        if self.compact && self.folds.is_folded(cursor) {
            // A folded row has no height: the cursor goes on to the next one
            // that is shown, the other way when the end is reached.
            let (forward, back) = match step {
                Step::Up | Step::PageUp(_) | Step::Home | Step::End => (Step::Up, Step::Down),
                Step::Down | Step::PageDown(_) => (Step::Down, Step::Up),
            };
            for direction in [forward, back] {
                while self.folds.is_folded(cursor) {
                    match self.selection.step(direction, total, shift) {
                        Some(next) if next != cursor => cursor = next,
                        _ => break,
                    }
                }
            }
        }
        self.settle_cursor = self.compact;
        self.focus_row = true;
        if cursor < self.visible.start {
            self.scroll_to = Some((cursor, egui::Align::TOP));
        } else if cursor + 1 >= self.visible.end {
            self.scroll_to = Some((cursor, egui::Align::BOTTOM));
        }
    }

    /// Draws the filter bar, the grid and the pill. Returns what the app has
    /// to do.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Vec<ViewEvent> {
        let ctx = ui.ctx().clone();
        self.keys(&ctx);
        let mut events = Vec::new();
        self.bar(ui, &mut events);
        if let Some(left) = self.debounce.remaining(Instant::now()) {
            // The pause after the last key: one repaint, no timer thread.
            ctx.request_repaint_after(left);
        }

        match &self.phase {
            Phase::Failed(error) => {
                let text = format!("The log could not be read: {error}");
                let mut retry = false;
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() / 3.0);
                    ui.label(text);
                    retry = ui.button("Retry").clicked();
                });
                if retry {
                    // The same filter, read again from the start (#646).
                    self.phase = Phase::Loading;
                    self.set_filter(self.filter.clone());
                }
                return events;
            }
            Phase::Loading => {
                ui.centered_and_justified(|ui| {
                    ui.label("Reading the log...");
                });
                return events;
            }
            Phase::Ready => {}
        }
        if self.timeline.is_empty()
            && self.timeline.at_newest()
            && self.timeline.at_oldest()
            && !self.reloading
        {
            let text = self.empty_text();
            ui.centered_and_justified(|ui| {
                ui.label(text);
            });
            return events;
        }

        if self.details {
            let cursor = self.selection.cursor();
            let mut hash_asked = None;
            egui::Panel::right("details")
                .resizable(true)
                .default_size(340.0)
                .min_size(220.0)
                .show(ui, |ui| {
                    match cursor.and_then(|at| self.timeline.row_at(at)) {
                        Some(row) => crate::details::show(ui, row, |ui| {
                            if self.hasher.is_some() && !row.is_dir {
                                let ours = self.hashing.as_ref().filter(|h| h.row() == row.id);
                                if hash_section(ui, ours) {
                                    hash_asked = Some((row.id, row.raw.path.clone()));
                                }
                            }
                        }),
                        None => {
                            ui.label("Select a row to see everything stored about it.");
                        }
                    }
                });
            if let Some((row, path)) = hash_asked {
                self.start_hash(row, &path);
            }
        }
        self.table(ui, &mut events);
        self.pill(&ctx);
        if let Some(action) = self.action.take() {
            self.act(&ctx, action, &mut events);
        }
        events
    }

    /// Carries out what a row's context menu asked for.
    fn act(&mut self, ctx: &egui::Context, action: RowAction, events: &mut Vec<ViewEvent>) {
        match action {
            RowAction::CopyPath(path) => ctx.copy_text(path),
            RowAction::CopyRows => self.copy_selection(ctx),
            RowAction::FilterFolder(folder) => {
                self.spec.subtree = Some(folder);
                self.spec_changed();
            }
            RowAction::FilterFile(name) => {
                self.spec.name = name;
                self.spec_changed();
            }
            RowAction::FilterKind(chip) => {
                self.spec.kinds = BTreeSet::from([chip]);
                self.spec_changed();
            }
            RowAction::Open { path, select } => events.push(ViewEvent::Open { path, select }),
        }
    }

    /// What the grid says when there is nothing to show.
    fn empty_text(&self) -> String {
        match self.spec.narrowest() {
            Some(narrowest) if self.timeline.total() == 0 && !self.spec.is_default() => {
                format!("No matching events. {narrowest} narrows the view the most.")
            }
            _ => String::from("No events recorded yet. Changes appear here as they happen."),
        }
    }

    /// The filter bar: search, kind chips, time span, the advanced row, the
    /// hidden counter, the scan progress and the column chooser.
    fn bar(&mut self, ui: &mut egui::Ui, events: &mut Vec<ViewEvent>) {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("Search");
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.spec.name)
                    .id(egui::Id::unique("search"))
                    .hint_text("name contains... (Ctrl+F)")
                    .desired_width(200.0),
            );
            let search = search.labelled_by(label.id);
            if self.focus_search {
                self.focus_search = false;
                search.request_focus();
            }
            changed |= search.changed();
            for chip in Chip::ALL {
                let on = self.spec.kinds.contains(&chip);
                let response = ui.selectable_label(on, chip.label());
                crate::theme::mark_on(ui, &response, on);
                if response.clicked() {
                    if on {
                        self.spec.kinds.remove(&chip);
                    } else {
                        self.spec.kinds.insert(chip);
                    }
                    changed = true;
                }
            }
            let mut custom = false;
            if span_menu(ui, &mut self.spec.span, &mut custom) {
                self.sync_range_fields();
                changed = true;
            }
            // A relative span starts where it was applied: say where (#639).
            if let (Span::Last5Minutes | Span::LastHour | Span::Today, Some(from)) =
                (self.spec.span, self.filter.time.from)
            {
                ui.label(format!(
                    "since {}",
                    crate::rows::format_time(from, (self.offset)(from))
                ));
            }
            if custom {
                self.more = true;
            }
            if ui.selectable_label(self.more, "More").clicked() {
                self.more = !self.more;
            }
            if ui
                .selectable_label(self.compact, "Compact")
                .on_hover_text(
                    "Fold renames, saves and bursts of changes to one file behind \
                     their newest row. Every raw event stays in the log; open a \
                     group to see them. Groups are found among the rows loaded \
                     now, so the counts are approximate.",
                )
                .clicked()
            {
                self.set_compact(!self.compact);
                events.push(ViewEvent::CompactToggled(self.compact));
            }
            if ui.selectable_label(self.details, "Details").clicked() {
                self.details = !self.details;
                events.push(ViewEvent::DetailsToggled(self.details));
            }
        });
        if self.more {
            changed |= self.advanced(ui);
        } else {
            changed |= self.summary(ui);
        }
        ui.horizontal_wrapped(|ui| {
            events.extend(self.columns_menu(ui));
            changed |= self.saved_menu(ui, events);
            self.export_ui(ui, events);
            let status = self.status_text().to_owned();
            ui.label(status);
            changed |= self.hidden_counter(ui);
            if self.timeline.busy() && self.scanned > 0 {
                let of = self.timeline.extent().map_or(String::new(), |extent| {
                    format!(" of {}", group_digits(extent.span()))
                });
                ui.label(format!("Scanned {}{of}", group_digits(self.scanned)));
                if ui.button("Stop").clicked() {
                    self.stop_scan();
                }
            }
        });
        if changed {
            self.spec_changed();
        }
    }

    /// "N hidden by the view" with Show or Hide. Returns whether the spec
    /// changed.
    fn hidden_counter(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(hidden) = self.hidden.filter(|hidden| *hidden > 0) else {
            return false;
        };
        let verb = if self.spec.show_hidden {
            "Hide"
        } else {
            "Show"
        };
        ui.label(format!("{} hidden by the view.", group_digits(hidden)));
        if ui.button(verb).clicked() {
            self.spec.show_hidden = !self.spec.show_hidden;
            return true;
        }
        false
    }

    /// The saved filters (#647): one applies with a click, "Save current
    /// as..." asks for a name, "Remove" lets go of one. A saved line the
    /// viewer cannot read is listed as such and kept. Returns whether the
    /// spec changed.
    fn saved_menu(&mut self, ui: &mut egui::Ui, events: &mut Vec<ViewEvent>) -> bool {
        let mut picked = None;
        let mut remove = None;
        let mut save = false;
        ui.menu_button("Saved filters", |ui| {
            for (name, text) in &self.saved_filters {
                match FilterSpec::parse(text) {
                    Ok(spec) => {
                        if ui.button(name).clicked() {
                            picked = Some(spec);
                            ui.close();
                        }
                    }
                    Err(error) => {
                        ui.add_enabled(
                            false,
                            egui::Button::new(format!("{name} (cannot be read)")),
                        )
                        .on_disabled_hover_text(error.to_string());
                    }
                }
            }
            if !self.saved_filters.is_empty() {
                ui.separator();
            }
            if ui.button("Save current as...").clicked() {
                save = true;
                ui.close();
            }
            if !self.saved_filters.is_empty() {
                ui.menu_button("Remove", |ui| {
                    for name in self.saved_filters.keys() {
                        if ui.button(format!("Remove {name}")).clicked() {
                            remove = Some(name.clone());
                            ui.close();
                        }
                    }
                });
            }
        });
        if save {
            self.saving = Some(String::new());
        }
        if let Some(name) = remove {
            self.saved_filters.remove(&name);
            events.push(ViewEvent::SavedFiltersChanged(self.saved_filters.clone()));
        }
        self.saving_row(ui, events);
        let Some(spec) = picked else {
            return false;
        };
        self.spec = spec;
        self.sync_range_fields();
        true
    }

    /// The name of the filter being saved, with Save and Cancel.
    fn saving_row(&mut self, ui: &mut egui::Ui, events: &mut Vec<ViewEvent>) {
        let Some(name) = &mut self.saving else {
            return;
        };
        let label = ui.label("Name of the saved filter");
        let field = ui
            .add(egui::TextEdit::singleline(name).desired_width(160.0))
            .labelled_by(label.id);
        let named = name.trim().to_owned();
        let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        let clicked = ui
            .add_enabled(!named.is_empty(), egui::Button::new("Save filter"))
            .clicked();
        if (clicked || entered) && !named.is_empty() {
            self.saved_filters.insert(named, self.spec.to_text());
            events.push(ViewEvent::SavedFiltersChanged(self.saved_filters.clone()));
            self.saving = None;
        } else if ui.button("Cancel").clicked() {
            self.saving = None;
        }
    }

    /// The advanced row: glob or regex, watch, folder and the text form.
    /// Returns whether the spec changed.
    fn advanced(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let (mut kind, mut text) = self
                .spec
                .pattern
                .clone()
                .unwrap_or((PatternKind::Glob, String::new()));
            let before = (kind, text.clone());
            egui::ComboBox::from_label("Match")
                .selected_text(match kind {
                    PatternKind::Glob => "Glob",
                    PatternKind::Regex => "Regex",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut kind, PatternKind::Glob, "Glob");
                    ui.selectable_value(&mut kind, PatternKind::Regex, "Regex");
                });
            let field = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .id(egui::Id::unique("pattern"))
                    .hint_text("*.tmp or \\.tmp$")
                    .desired_width(220.0),
            );
            if (kind, text.clone()) != before || field.changed() {
                self.spec.pattern = (!text.is_empty()).then_some((kind, text));
                changed = true;
            }
            if let Some(error) = self
                .spec_error
                .as_ref()
                .filter(|error| error.field == Field::Pattern)
            {
                ui.colored_label(ui.visuals().error_fg_color, format!("x {error}"));
            }
            if !self.roots.is_empty() {
                let current = self.spec.root.clone();
                egui::ComboBox::from_label("Watch")
                    .selected_text(current.as_deref().unwrap_or("All watches"))
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(current.is_none(), "All watches")
                            .clicked()
                        {
                            self.spec.root = None;
                            changed = true;
                        }
                        for root in &self.roots {
                            let chosen = current.as_deref() == Some(root.as_str());
                            if ui.selectable_label(chosen, root).clicked() {
                                self.spec.root = Some(root.clone());
                                changed = true;
                            }
                        }
                    });
            }
            if let Some(folder) = self.spec.subtree.clone() {
                ui.label(format!("In {folder}"));
                if ui.button("Clear folder").clicked() {
                    self.spec.subtree = None;
                    changed = true;
                }
            }
            if let Some(error) = self
                .spec_error
                .as_ref()
                .filter(|error| error.field != Field::Pattern)
            {
                ui.colored_label(ui.visuals().error_fg_color, format!("x {error}"));
            }
        });
        changed |= self.range_row(ui);
        changed |= self.text_row(ui);
        changed
    }

    /// The text form of the filter. Returns whether the spec changed.
    /// While "More" is closed, the fields it holds that are set, each with a
    /// button that removes it, and **Clear filter** whenever any filter is
    /// set (#634): a filtered view never looks like the whole log. Returns
    /// whether the spec changed.
    fn summary(&mut self, ui: &mut egui::Ui) -> bool {
        if self.spec.is_default() {
            return false;
        }
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(root) = self.spec.root.clone()
                && removable(ui, &format!("Watch: {root}"))
            {
                self.spec.root = None;
                changed = true;
            }
            if let Some(folder) = self.spec.subtree.clone()
                && removable(ui, &format!("In {folder}"))
            {
                self.spec.subtree = None;
                changed = true;
            }
            if let Some((kind, text)) = self.spec.pattern.clone() {
                let shown = match kind {
                    PatternKind::Glob => format!("glob: {text}"),
                    PatternKind::Regex => format!("re: {text}"),
                };
                if removable(ui, &shown) {
                    self.spec.pattern = None;
                    changed = true;
                }
            }
            if ui.button("Clear filter").clicked() {
                self.spec = FilterSpec::default();
                self.sync_range_fields();
                changed = true;
            }
        });
        if changed {
            self.text = self.spec.to_text();
        }
        changed
    }

    fn text_row(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("Filter text");
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .id(egui::Id::unique("filter-text"))
                    .desired_width(480.0),
            );
            let field = field.labelled_by(label.id);
            if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                match FilterSpec::parse(&self.text) {
                    Ok(spec) => {
                        self.spec = spec;
                        self.sync_range_fields();
                        self.text_error = None;
                        changed = true;
                    }
                    Err(error) => self.text_error = Some(error.to_string()),
                }
            }
            if ui.button("Copy filter").clicked() {
                ui.ctx().copy_text(self.spec.to_text());
            }
            if ui.button("Clear filter").clicked() {
                self.spec = FilterSpec::default();
                self.sync_range_fields();
                changed = true;
            }
            if let Some(error) = &self.text_error {
                ui.colored_label(ui.visuals().error_fg_color, format!("x {error}"));
            }
        });
        changed
    }

    /// The From and To fields of a custom range. Returns whether the spec
    /// changed.
    fn range_row(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let from = ui.label("From");
            let from_field = ui.add(
                egui::TextEdit::singleline(&mut self.range_from)
                    .id_salt("range-from")
                    .hint_text("2026-10-26 14:30")
                    .desired_width(150.0),
            );
            let from_field = from_field.labelled_by(from.id);
            let to = ui.label("To");
            let to_field = ui.add(
                egui::TextEdit::singleline(&mut self.range_to)
                    .id_salt("range-to")
                    .hint_text("2026-10-26 18:00")
                    .desired_width(150.0),
            );
            let to_field = to_field.labelled_by(to.id);
            ui.weak("local time");
            if from_field.changed() || to_field.changed() {
                changed |= self.range_edited();
            }
            if let Some(error) = &self.range_error {
                ui.colored_label(ui.visuals().error_fg_color, format!("x {error}"));
            }
        });
        changed
    }

    /// The column chooser; returns the new column names when they changed.
    fn columns_menu(&mut self, ui: &mut egui::Ui) -> Option<ViewEvent> {
        let mut event = None;
        ui.menu_button("Columns", |ui| {
            let mut changed = false;
            for col in Col::ALL {
                let mut on = self.columns.contains(&col);
                if ui.checkbox(&mut on, col.title()).changed() {
                    changed = true;
                    if on {
                        self.columns.push(col);
                    } else if self.columns.len() > 1 {
                        self.columns.retain(|c| *c != col);
                    }
                }
            }
            if changed {
                // The chooser lists them in a fixed order.
                self.columns.sort_by_key(|col| {
                    Col::ALL.iter().position(|c| c == col).unwrap_or(usize::MAX)
                });
                event = Some(ViewEvent::ColumnsChanged(
                    self.columns.iter().map(|c| c.name().to_owned()).collect(),
                ));
            }
        });
        event
    }

    /// Makes the folds again when the held rows, the mode or the opened groups
    /// changed since they were made.
    fn refresh_folds(&mut self) {
        let key = (self.timeline.revision(), self.compact, self.expanded_gen);
        if self.folds_key == Some(key) {
            self.settle_cursor();
            return;
        }
        self.folds = if self.compact {
            LiveFolds::update(
                &mut self.live_folds,
                self.timeline.iter(),
                (self.generation, self.coalesce_ms),
            );
            self.live_folds
                .as_ref()
                .map_or_else(Folds::default, |live| {
                    live.folds(
                        self.timeline.iter(),
                        self.timeline.display_top(),
                        &self.expanded,
                        self.timeline.order(),
                    )
                })
        } else {
            self.live_folds = None;
            Folds::default()
        };
        // Only the heads that are still there stay opened.
        let folds = &self.folds;
        self.expanded.retain(|id| folds.is_head(*id));
        self.folds_key = Some(key);
        self.settle_cursor();
    }

    /// Once the row under the cursor is held, moves a cursor that a key left
    /// on a folded row to the nearest row that is shown.
    fn settle_cursor(&mut self) {
        if !self.settle_cursor || !self.compact {
            self.settle_cursor = false;
            return;
        }
        let Some(cursor) = self.selection.cursor() else {
            self.settle_cursor = false;
            return;
        };
        if self.timeline.row_at(cursor).is_none() {
            return;
        }
        self.settle_cursor = false;
        if !self.folds.is_folded(cursor) {
            return;
        }
        let total = self.timeline.total();
        let shown = (1..total).find_map(|distance| {
            let before = cursor.checked_sub(distance);
            let after = cursor.checked_add(distance).filter(|at| *at < total);
            [before, after]
                .into_iter()
                .flatten()
                .find(|at| !self.folds.is_folded(*at))
        });
        if let Some(at) = shown {
            // The anchor stays, so a Shift selection keeps its start.
            self.selection.click(at, true);
            self.scroll_to = Some((at, egui::Align::Center));
        }
    }

    fn table(&mut self, ui: &mut egui::Ui, events: &mut Vec<ViewEvent>) {
        ui.style_mut().interaction.selectable_labels = false;
        self.refresh_folds();
        let columns: Vec<Column> = self
            .columns
            .iter()
            .map(|col| {
                Column::new(col.width())
                    .id(col.id())
                    .resizable(true)
                    .range(48.0..=col.max_width())
            })
            .collect();
        // The table is given the shown rows only: a folded row would still
        // cost it a row and a cell `Ui` each frame (#655).
        let mut table = Table::new()
            .id_salt("events")
            .num_rows(self.timeline.total().saturating_sub(self.folds.folded()))
            .columns(columns)
            .headers(vec![HeaderRow::new(HEADER_HEIGHT)])
            .auto_size_mode(AutoSizeMode::Always);
        if let Some((row, align)) = self.scroll_to.take() {
            table = table.scroll_to_row(self.folds.raw_to_shown(row), Some(align));
        }
        let table_id = table.get_id(ui);
        if !self.widths.is_empty() && TableState::load(ui.ctx(), table_id).is_none() {
            // First draw: start from the widths the user chose. The state is
            // keyed by column, so a column keeps its width when others come
            // and go.
            let col_widths = self
                .columns
                .iter()
                .filter_map(|col| Some((col.id(), self.widths.get(col.name())?)))
                .collect();
            TableState {
                col_widths,
                parent_width: None,
            }
            .store(ui.ctx(), table_id);
        }
        self.grid_rect = Some(ui.available_rect_before_wrap());
        let mut toggle = None;
        let mut flip_order = false;
        let mut grid = Grid {
            timeline: &mut self.timeline,
            worker: &self.worker,
            generation: self.generation,
            filter: &self.filter,
            cancel: &self.cancel,
            selection: &mut self.selection,
            follow: &mut self.follow,
            columns: &self.columns,
            visible: &mut self.visible,
            frozen: self.reloading,
            action: &mut self.action,
            key_menu: &mut self.key_menu,
            focus_row: &mut self.focus_row,
            folds: &self.folds,
            toggle: &mut toggle,
            order: self.order,
            flip_order: &mut flip_order,
            pinned: std::mem::take(&mut self.pin_follow),
        };
        table.show(ui, &mut grid);
        if flip_order {
            self.set_order(self.order.flipped());
            events.push(ViewEvent::OrderChanged(self.order));
        }
        self.note_widths(ui, table_id, events);
        if let Some(head) = toggle
            && !self.expanded.remove(&head)
        {
            self.expanded.insert(head);
        }
        if toggle.is_some() {
            self.expanded_gen += 1;
            ui.ctx().request_repaint();
        } else if self
            .folds_key
            .is_some_and(|key| key.0 != self.timeline.revision())
        {
            // The grid moved the island while drawing: draw again with folds
            // made for the rows it holds now.
            ui.ctx().request_repaint();
        }
    }

    /// Takes over the widths the user dragged to and reports them once they
    /// have been still for a moment (#347).
    fn note_widths(&mut self, ui: &egui::Ui, table_id: egui::Id, events: &mut Vec<ViewEvent>) {
        // egui_table's column edges take the focus and have no name: give
        // them one (#633).
        for col in &self.columns {
            if let Some(edge) = ui.read_response(table_id.with(col.id()).with("resize")) {
                edge.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Splitter,
                        true,
                        format!("Resize the {} column", col.title()),
                    )
                });
            }
        }
        let now = Instant::now();
        // Only a drag of a column edge (or a double click that fits it) is
        // the user's doing; egui_table also moves widths with the window.
        let user = self.columns.iter().any(|col| {
            ui.read_response(table_id.with(col.id()).with("resize"))
                .is_some_and(|r| r.dragged() || r.drag_stopped() || r.double_clicked())
        });
        if user && let Some(state) = TableState::load(ui.ctx(), table_id) {
            let current = self
                .columns
                .iter()
                .filter_map(|col| Some((col.name(), *state.col_widths.get(&col.id())?)));
            self.widths.observe(current, true, now);
        }
        if let Some(widths) = self.widths.take_due(now) {
            events.push(ViewEvent::ColumnWidthsChanged(widths));
        }
        if let Some(left) = self.widths.remaining(now) {
            ui.ctx().request_repaint_after(left);
        }
    }

    /// The "N new events" pill, over the top of the grid.
    fn pill(&mut self, ctx: &egui::Context) {
        let Some(text) = self.follow.pill() else {
            return;
        };
        let Some(grid) = self.grid_rect else {
            return;
        };
        // Inside the grid, at the end the new rows arrive at: below the
        // header when the newest are on top, at the bottom in oldest-first
        // order; never over the filter bar (#631).
        let (pivot, at) = match self.order {
            Order::Descending => (
                egui::Align2::CENTER_TOP,
                grid.center_top() + egui::vec2(0.0, HEADER_HEIGHT + PILL_GAP),
            ),
            Order::Ascending => (
                egui::Align2::CENTER_BOTTOM,
                grid.center_bottom() - egui::vec2(0.0, PILL_GAP),
            ),
        };
        let mut clicked = false;
        egui::Area::new(egui::Id::unique("new-events"))
            .pivot(pivot)
            .fixed_pos(at)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                clicked = ui.button(text).clicked();
            });
        if clicked {
            self.resume();
        }
    }

    /// Whether the Log tab is shown. While it is not, the tail only counts
    /// and wakes nobody (#664).
    pub const fn set_shown(&mut self, shown: bool) {
        self.shown = shown;
    }

    /// Back to the newest rows, following again.
    pub fn resume(&mut self) {
        self.follow.resume();
        self.selection.clear();
        let fetch = self.timeline.jump_to_newest();
        self.send_page(fetch);
        self.scroll_to_newest();
        self.pin_follow = self.order == Order::Ascending;
    }

    fn send_page(&self, fetch: Fetch) {
        self.worker.send(Job::Page {
            generation: self.generation,
            fetch,
            filter: self.filter.clone(),
            cancel: self.cancel.clone(),
        });
    }
}

/// The time span chooser. Returns whether it changed. (A custom range is set
/// with `from:` and `to:` in the filter text.)
fn span_menu(ui: &mut egui::Ui, span: &mut Span, custom: &mut bool) -> bool {
    let before = *span;
    let name = match span {
        Span::Any => "Any time",
        Span::Last5Minutes => "Last 5 minutes",
        Span::LastHour => "Last hour",
        Span::Today => "Today",
        Span::Between { .. } => "Custom range",
    };
    egui::ComboBox::from_label("When")
        .selected_text(name)
        .show_ui(ui, |ui| {
            ui.selectable_value(span, Span::Any, "Any time");
            ui.selectable_value(span, Span::Last5Minutes, "Last 5 minutes");
            ui.selectable_value(span, Span::LastHour, "Last hour");
            ui.selectable_value(span, Span::Today, "Today");
            if ui
                .selectable_label(matches!(span, Span::Between { .. }), "Custom range...")
                .clicked()
            {
                // The From and To fields are in the advanced row.
                *custom = true;
                ui.close();
            }
        });
    *span != before
}

/// The table's delegate: borrows what a frame needs from the view.
/// A row menu opened from the keyboard: for which row, where (fixed when it
/// is first drawn), and whether it still has to be opened.
#[derive(Debug, Clone, Copy)]
struct KeyMenu {
    row: u64,
    at: Option<egui::Pos2>,
    fresh: bool,
}

struct Grid<'a> {
    timeline: &'a mut Timeline<GridRow>,
    worker: &'a Worker,
    generation: u64,
    filter: &'a Filter,
    cancel: &'a CancelFlag,
    selection: &'a mut Selection,
    follow: &'a mut Follow,
    columns: &'a [Col],
    visible: &'a mut Range<u64>,
    /// A new filter waits for its extent: show, but do not extend.
    frozen: bool,
    /// Where a context menu leaves what the user asked for.
    action: &'a mut Option<RowAction>,
    /// A row menu opened from the keyboard.
    key_menu: &'a mut Option<KeyMenu>,
    /// The cursor row is to take the keyboard focus.
    focus_row: &'a mut bool,
    /// The groups folded in the held rows (none in the raw view).
    folds: &'a Folds,
    /// The head whose group the user opened or closed.
    toggle: &'a mut Option<i64>,
    /// The order of the rows, for the mark in the time column's title.
    order: Order,
    /// Set when the time column's title was clicked.
    flip_order: &'a mut bool,
    /// The grid is being scrolled to the newest row this frame: do not read
    /// the position before the scroll as the user leaving it.
    pinned: bool,
}

impl Grid<'_> {
    /// What the row menu of `cell` needs: whether the keyboard opened it,
    /// and how many rows are selected and held.
    fn menu_facts(&self, cell: &CellInfo, row_nr: u64) -> MenuFacts {
        let range = self.selection.range();
        MenuFacts {
            keyed: cell.col_nr == 0
                && self
                    .key_menu
                    .as_ref()
                    .is_some_and(|menu| menu.row == row_nr),
            many: range
                .as_ref()
                .map_or(1, |range| range.end() - range.start() + 1),
            held: range.as_ref().map_or(1, |range| {
                held_in(range, self.timeline.top(), self.timeline.len())
            }),
        }
    }
}

/// What a row menu needs to know about the selection.
struct MenuFacts {
    /// The cell is in the first column of the cursor row.
    keyed: bool,
    /// Rows selected, and of them held in memory.
    many: u64,
    held: u64,
}

/// The row menu of a cell: on the right mouse button, or from the keyboard
/// on the cursor row (#632), at the row since there is no pointer position
/// to open it at.
fn row_menu_popup(
    response: &egui::Response,
    row: &GridRow,
    facts: &MenuFacts,
    action: &mut Option<RowAction>,
    key_menu: &mut Option<KeyMenu>,
) {
    let mut popup = egui::Popup::context_menu(response);
    if facts.keyed
        && let Some(menu) = key_menu.as_mut()
    {
        popup = popup.at_position(*menu.at.get_or_insert(response.rect.left_bottom()));
        if std::mem::take(&mut menu.fresh) {
            popup = popup.open_memory(egui::SetOpenCommand::Bool(true));
        }
    }
    let shown = popup.show(|ui| {
        if let Some(chosen) = row_menu(ui, row, facts.many, facts.held) {
            *action = Some(chosen);
        }
    });
    if facts.keyed && shown.is_none() {
        *key_menu = None;
    }
}

/// The id of the grid's cursor node.
fn cursor_id() -> egui::Id {
    egui::Id::unique("peekbuddy-grid-cursor")
}

/// The grid's one Tab stop (#633): the cursor row, named by its time, kind
/// and path and marked selected, so a screen reader says which row the
/// arrow keys reached. The arrow keys stay with the grid while it has the
/// focus.
fn cursor_node(ui: &egui::Ui, rect: egui::Rect, row: &GridRow, take_focus: bool) {
    let id = cursor_id();
    let node = ui.interact(rect, id, egui::Sense::FOCUSABLE);
    let label = format!("{}, {}, {}", row.time, row.kind, row.path);
    node.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Row, true, &label));
    // egui would say "toggled"; a row is "selected".
    ui.ctx()
        .accesskit_node_builder(id, |builder| builder.set_selected(true));
    if take_focus {
        node.request_focus();
    }
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            id,
            egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..egui::EventFilter::default()
            },
        );
    });
    // egui takes the lock only from the second frame with the focus; until
    // then an arrow key would move the focus to the next control. Two quick
    // frames get there before the next key.
    if take_focus || (node.has_focus() && !ui.memory(|memory| memory.had_focus_last_frame(id))) {
        ui.ctx().request_repaint();
    }
}

/// A set filter field with a button that removes it; true when clicked.
fn removable(ui: &mut egui::Ui, text: &str) -> bool {
    ui.label(text);
    let remove = ui.small_button("x");
    remove.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Remove {text}"))
    });
    remove.on_hover_text("Remove this filter").clicked()
}

fn row_tint(ui: &egui::Ui, class: RowClass) -> Option<egui::Color32> {
    let visuals = ui.visuals();
    match class {
        RowClass::Normal => None,
        RowClass::Gap => Some(visuals.warn_fg_color.gamma_multiply(0.22)),
        RowClass::Reconcile => Some(visuals.text_color().gamma_multiply(0.07)),
        RowClass::System => Some(visuals.faint_bg_color),
    }
}

impl Grid<'_> {
    /// The virtual rows behind a range of shown rows of the table (#655).
    fn raw_range(&self, shown: &Range<u64>) -> Range<u64> {
        let start = self.folds.shown_to_raw(shown.start);
        let end = if shown.end > shown.start {
            self.folds.shown_to_raw(shown.end - 1).saturating_add(1)
        } else {
            start
        };
        start..end
    }
}

impl TableDelegate for Grid<'_> {
    fn prepare(&mut self, info: &PrefetchInfo) {
        let mut visible = self.raw_range(&info.visible_rows);
        // A folded group can stand for more rows than the island holds: then
        // it holds what fits from the top of the view, and the rows after it
        // wait, instead of fetching one end and trimming the other every
        // frame (#655).
        let fits = u64::try_from(MAX_ROWS.saturating_sub(2 * PAGE)).unwrap_or(u64::MAX);
        visible.end = visible.end.min(visible.start.saturating_add(fits));
        *self.visible = visible.clone();
        if self.frozen {
            return;
        }
        self.timeline.keep_near(&visible);
        for fetch in self.timeline.plan(&visible) {
            self.worker.send(Job::Page {
                generation: self.generation,
                fetch,
                filter: self.filter.clone(),
                cancel: self.cancel.clone(),
            });
        }
        if !self.timeline.is_empty() && !self.pinned {
            let at_edge = self.timeline.at_follow_edge(&visible);
            self.follow.moved(at_edge);
        }
    }

    fn header_cell_ui(&mut self, ui: &mut egui::Ui, cell: &HeaderCellInfo) {
        let Some(col) = self.columns.get(cell.col_range.start) else {
            return;
        };
        if *col == Col::Time {
            // The time column is the id order (F5): a click flips it.
            let clicked = ui
                .horizontal(|ui| {
                    let title = egui::Label::new(egui::RichText::new(col.title()).strong());
                    let title = ui.add(title.sense(egui::Sense::click()));
                    // A focusable title is a control with a name (#633).
                    title.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, col.title())
                    });
                    let mut hit = title;
                    if !self.order.mark().is_empty() {
                        let mark = egui::Label::new(self.order.mark());
                        hit = hit.union(ui.add(mark.sense(egui::Sense::click())));
                    }
                    hit.on_hover_text(self.order.tip())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                })
                .inner;
            if clicked {
                *self.flip_order = true;
            }
        } else {
            ui.strong(col.title()).on_hover_text(col.tip());
        }
    }

    fn cell_ui(&mut self, ui: &mut egui::Ui, cell: &CellInfo) {
        let Some(col) = self.columns.get(cell.col_nr).copied() else {
            return;
        };
        // The table counts shown rows; the rest of the view, virtual rows.
        let row_nr = self.folds.shown_to_raw(cell.row_nr);
        let rect = ui.max_rect();
        if self
            .timeline
            .row_at(row_nr)
            .is_some_and(|row| self.folds.of(row.id) == Fold::Folded)
        {
            // Folded away: no height, nothing to draw.
            return;
        }
        if self.selection.contains(row_nr) {
            ui.painter()
                .rect_filled(rect, 0.0, ui.visuals().selection.bg_fill);
            // The default text colour is 2.2:1 on the dark selection (#637).
            let text = crate::theme::selected_text(ui.visuals());
            ui.visuals_mut().override_text_color = Some(text);
        }
        let Some(row) = self.timeline.row_at(row_nr) else {
            if col == Col::Path || cell.col_nr == 0 {
                ui.weak("...");
            }
            return;
        };
        if !self.selection.contains(row_nr)
            && let Some(tint) = row_tint(ui, row.class)
        {
            ui.painter().rect_filled(rect, 0.0, tint);
        }
        // Before the content, so a button in the cell is on top of it. A
        // cell is no Tab stop of its own: the grid has one, the cursor row
        // (#633).
        let response = ui.interact(
            rect,
            ui.scope_id().with(("row", row_nr)),
            egui::Sense::CLICK,
        );
        if cell.col_nr == 0 && self.selection.cursor() == Some(row_nr) {
            cursor_node(ui, rect, row, std::mem::take(self.focus_row));
        }
        match col {
            Col::Time => {
                ui.add(egui::Label::new(&row.time).truncate())
                    .on_hover_ui(|ui| {
                        ui.label(row.time_utc());
                    });
            }
            Col::Kind => match self.folds.of(row.id) {
                Fold::Plain | Fold::Folded => {
                    ui.add(egui::Label::new(row.kind).truncate());
                }
                Fold::Inside => {
                    ui.horizontal(|ui| {
                        ui.add_space(14.0);
                        ui.add(egui::Label::new(row.kind).truncate());
                    });
                }
                Fold::Head {
                    kind,
                    members,
                    expanded,
                } => {
                    ui.horizontal(|ui| {
                        let arrow = if expanded { "v" } else { ">" };
                        let badge = ui
                            .add(egui::Button::new(format!("{arrow} {members}")).frame(false))
                            .on_hover_ui(|ui| {
                                ui.label(Fold::badge(members, kind));
                            });
                        if badge.clicked() {
                            *self.toggle = Some(row.id);
                        }
                        ui.add(egui::Label::new(row.kind).truncate());
                    });
                }
            },
            Col::Path => path_cell(ui, row),
            Col::OldPath => {
                ui.add(egui::Label::new(&row.old_path).truncate());
            }
            Col::Size => {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(&row.size).truncate());
                });
            }
            Col::Source => {
                ui.add(egui::Label::new(row.source).truncate());
            }
        }
        if response.clicked() {
            let shift = ui.input(|input| input.modifiers.shift);
            self.selection.click(row_nr, shift);
        }
        if response.secondary_clicked() && !self.selection.contains(row_nr) {
            self.selection.click(row_nr, false);
        }
        let facts = self.menu_facts(cell, row_nr);
        row_menu_popup(&response, row, &facts, self.action, self.key_menu);
    }

    fn default_row_height(&self) -> f32 {
        ROW_HEIGHT
    }
}

/// The context menu of a row. Every entry has a name; none opens, reads or
/// runs the file: only its folder is shown.
fn row_menu(ui: &mut egui::Ui, row: &GridRow, many: u64, held: u64) -> Option<RowAction> {
    let mut chosen = None;
    if ui.button("Copy path").clicked() {
        chosen = Some(RowAction::CopyPath(row.path.clone()));
    }
    // The label says what is copied: the held rows of the selection (#636).
    let label = if held < many {
        format!(
            "Copy {} loaded of {} rows",
            group_digits(held),
            group_digits(many)
        )
    } else if many > 1 {
        format!("Copy {} rows", group_digits(many))
    } else {
        String::from("Copy row")
    };
    if ui.button(label).clicked() {
        chosen = Some(RowAction::CopyRows);
    }
    ui.separator();
    if ui.button("Show in Explorer").clicked() {
        chosen = Some(RowAction::Open {
            path: row.path.clone(),
            select: true,
        });
    }
    if ui.button("Open containing folder").clicked() {
        chosen = Some(RowAction::Open {
            path: row.path.clone(),
            select: false,
        });
    }
    ui.separator();
    let folder = if row.is_dir {
        Some(row.path.as_str())
    } else {
        crate::shellpath::parent(&row.path)
    };
    if let Some(folder) = folder
        && ui.button("Filter to this folder").clicked()
    {
        chosen = Some(RowAction::FilterFolder(folder.to_owned()));
    }
    if ui.button("Filter to this file").clicked() {
        chosen = Some(RowAction::FilterFile(row.file_name().to_owned()));
    }
    if let Some(chip) = Chip::of(row.raw.kind)
        && ui
            .button(format!("Filter to {} rows", chip.label()))
            .clicked()
    {
        chosen = Some(RowAction::FilterKind(chip));
    }
    if chosen.is_some() {
        ui.close();
    }
    chosen
}

/// The path with its middle elided: the directory gives way, the file name
/// stays, and the whole path is in the tooltip.
fn path_cell(ui: &mut egui::Ui, row: &GridRow) {
    let name = row.file_name();
    let escaped = row.escaped;
    let name_width = ui
        .painter()
        .layout_no_wrap(
            name.to_owned(),
            egui::TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        )
        .size()
        .x;
    let directory_width = (ui.available_width() - name_width - 8.0).max(0.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if escaped {
            ui.colored_label(ui.visuals().warn_fg_color, "! ")
                .on_hover_text("The name has characters that were made visible");
        }
        if directory_width > 8.0 && !row.directory().is_empty() {
            ui.allocate_ui(egui::vec2(directory_width, ROW_HEIGHT), |ui| {
                ui.add(egui::Label::new(row.directory()).truncate());
            });
        }
        ui.add(egui::Label::new(name).extend())
            .on_hover_text(&row.path);
    });
}

#[cfg(test)]
mod tests;
