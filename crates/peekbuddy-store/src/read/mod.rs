//! Paging through the event log from the viewer (#55).
//!
//! A [`Reader`] answers [`PageRequest`]s over every segment of a data
//! directory. It never holds more than one read-only connection (one segment
//! at a time, no `ATTACH`, ADR 0017) and pages by keyset: `id < cursor`,
//! never `OFFSET`. The segments come from `catalog.db`, newest first for
//! [`Direction::Older`] and oldest first for [`Direction::Newer`]. A segment
//! that retention deleted since the catalog was read is reported in
//! [`Page::retired`] and skipped, not an error.
//!
//! # What the database answers
//!
//! | Filter | How |
//! | --- | --- |
//! | kinds | `kind / 256 IN (...)` |
//! | root | the root id in this segment by path, then `event_root` |
//! | time | `stats` bounds the id range per hour, then `ts` refines |
//! | subtree | the segment's nodes below the directory, a `nodes::NodeSet` |
//! | name | the trigram index for three characters or more, else `LIKE`, a `nodes::NodeSet` |
//! | hide | `flags & mask = 0`; [`Reader::hidden`] counts the other side |
//!
//! A glob or regex runs in Rust over the reconstructed path, in chunks of
//! [`CHUNK`] rows, checking the cancel flag between chunks. Every query that
//! cannot use an index to find its first page (a pattern, kinds, a subtree, a
//! name, hidden flags) walks the segment in windows of ids and stops after
//! [`SCAN_BUDGET`] with a resume cursor; the window grows while windows are
//! cheap and shrinks when they are not, so a step ends after about the
//! budget, not after a row count.
//!
//! The subtree and name filters resolve to a set of node ids per segment, a
//! `nodes::NodeSet` built in budgeted steps and kept between calls (#657).
//! The id walk reads the ids in order without a node clause and tests each
//! row's node against the set, so SQLite never sorts every match (`USE TEMP
//! B-TREE FOR ORDER BY`) and never builds the set again: a page costs about
//! the same as without the filter. A filter whose nodes have few events
//! (`SELECTIVE_EVENTS`, counted while the set is built) takes the
//! `event_node` index and a sort instead.
//!
//! # Memory
//!
//! Rows come in chunks of at most [`CHUNK`]; the path cache holds at most
//! [`PATH_CACHE_NODES`] nodes and as many directory paths of at most
//! [`PATH_CACHE_UNITS`] units together, and each part is dropped when it is
//! full. A node filter's set takes one bit per node id of the segment from
//! the subtree's directory on (two bitmaps for a subtree: its nodes and the
//! matches), about 125 KiB per million nodes each, and only the current
//! filter's set is kept per segment.
//!
//! # Connections
//!
//! [`Reader::page`] opens the catalog and each segment it reads and closes
//! them before it returns: the viewer holds no file between requests (ADR
//! 0020). [`Pages`], the long reader of an export, keeps the catalog and the
//! segment its last page ended in open with their prepared statements, so a
//! page costs no open and no schema parse. Segments are opened `NO_MUTEX`
//! (see `open_segment`).

pub mod changes;
mod nodes;
pub mod stats;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_core::filter::Scratch;
use peekbuddy_core::name::WideStr;
use peekbuddy_core::query::{
    CancelFlag, Direction, Filter, Page, PageRequest, Row, SCAN_BUDGET, fts_phrase, is_indexable,
    like_literal,
};
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params_from_iter};

use crate::catalog::{Catalog, CatalogError, SegmentRow};
use crate::ids::{FileIdColumns, join};
use crate::interner::TOP_LEVEL;
use crate::names::{from_columns, to_columns};
use crate::schema::{TICKS_PER_HOUR, hour_bucket};

use self::nodes::{NameTest, NodeSet, NodeSpec};

/// Rows fetched from SQLite at once for a post-filter.
pub const CHUNK: usize = 1_000;
/// Nodes in the path cache of one segment, and directory paths.
pub const PATH_CACHE_NODES: usize = 65_536;
/// UTF-16 units of the directory paths in the path cache of one segment
/// (2 MiB).
pub const PATH_CACHE_UNITS: usize = 1 << 20;
/// Rows a fetch reserves room for at once.
const RESERVE_ROWS: usize = 8_192;
/// The ids a scan window starts with.
const FIRST_WINDOW: i64 = 4_096;
/// The smallest and the largest scan window, in ids.
const WINDOW_RANGE: (i64, i64) = (256, 4_000_000);

const BACKSLASH: u16 = 0x5C;

/// Reads pages from the segments of one data directory.
#[derive(Debug)]
pub struct Reader {
    dir: PathBuf,
    scan_budget: Duration,
    /// The nodes and roots seen in each segment, kept between calls: a scan
    /// that runs in 4 ms steps would otherwise look up the same directories
    /// again at the start of every step. Nodes never change once written, and
    /// a segment file is never rewritten, so an entry stays right until the
    /// file is deleted.
    caches: Mutex<KeptCaches>,
}

/// Segments whose path caches a reader keeps.
const KEPT_SEGMENTS: usize = 8;
/// What the kept path caches hold together, about: a log of many day files
/// must not cost eight times what one file costs. The cache kept last stays
/// whatever its size; it has bounds of its own.
const KEPT_BYTES: usize = 4 << 20;

/// The path caches of the segments read last, the newest at the end.
#[derive(Debug, Default)]
struct KeptCaches(Vec<(String, PathCache)>);

impl KeptCaches {
    fn take(&mut self, file: &str) -> PathCache {
        self.0
            .iter()
            .position(|(name, _)| name == file)
            .map_or_default(|at| self.0.remove(at).1)
    }

    /// Keeps `cache` as the newest and lets go of the oldest ones over the
    /// bounds.
    fn keep(&mut self, file: &str, cache: PathCache) {
        self.0.retain(|(name, _)| name != file);
        self.0.push((file.to_owned(), cache));
        let mut total: usize = self.0.iter().map(|(_, cache)| cache.bytes()).sum();
        while self.0.len() > 1 && (self.0.len() > KEPT_SEGMENTS || total > KEPT_BYTES) {
            total = total.saturating_sub(self.0.remove(0).1.bytes());
        }
    }
}

impl Reader {
    /// A reader over the segments in `dir` (where `catalog.db` lives).
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
            scan_budget: SCAN_BUDGET,
            caches: Mutex::default(),
        }
    }

    /// The same reader with another budget for one scan step (tests use a
    /// zero budget to get one window per call).
    #[must_use]
    pub const fn with_scan_budget(mut self, budget: Duration) -> Self {
        self.scan_budget = budget;
        self
    }

    fn take_cache(&self, file: &str) -> PathCache {
        self.caches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take(file)
    }

    fn keep_cache(&self, file: &str, cache: PathCache) {
        self.caches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .keep(file, cache);
    }

    /// The data directory this reader reads.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Answers one request.
    ///
    /// # Errors
    ///
    /// SQLite's error, or the catalog's. A segment that disappeared is not an
    /// error: it is listed in [`Page::retired`].
    pub fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, CatalogError> {
        self.pages().page(request, cancel)
    }

    /// The oldest and the newest event id of the log, as `(oldest, newest)`;
    /// `None` when no segment holds a row.
    ///
    /// Sealed segments answer from the catalog. A segment that is not sealed
    /// yet (the one the writer has open, or one whose seal still runs) is
    /// read from its file: the catalog row of the open segment is written
    /// only when the writer opens or rotates it, so it says nothing about the
    /// rows of the running session (#613). The file answers with two lookups
    /// of the primary key, not a scan.
    ///
    /// # Errors
    ///
    /// The catalog's or SQLite's error. A segment file that is gone (retired
    /// since the catalog was read) is skipped.
    pub fn extent(&self) -> Result<Option<(i64, i64)>, CatalogError> {
        let catalog = Catalog::open_for_reading(&self.dir.join("catalog.db"))?;
        let mut extent: Option<(i64, i64)> = None;
        for segment in catalog.list()? {
            let ids = if segment.sealed {
                (segment.rows > 0).then_some((segment.first_id, segment.last_id))
            } else {
                match open_segment(&self.dir.join(&segment.file)) {
                    Ok(conn) => segment_ids(&conn)?,
                    Err(_) => None,
                }
            };
            if let Some((low, high)) = ids {
                extent = Some(extent.map_or((low, high), |(oldest, newest)| {
                    (oldest.min(low), newest.max(high))
                }));
            }
        }
        Ok(extent)
    }

    /// A run of requests that keeps its connections open until it is
    /// dropped (see the module comment): for a reader that asks page after
    /// page, like an export.
    #[must_use]
    pub const fn pages(&self) -> Pages<'_> {
        Pages {
            reader: self,
            catalog: None,
            segment: None,
        }
    }

    /// How many rows the filter hides (`filter.hide`) that pass everything
    /// else in it: the "N hidden" of the view. One `COUNT` per segment, which
    /// a cancel stops within a few thousand SQLite steps; a cancelled count
    /// is `None`.
    ///
    /// # Errors
    ///
    /// SQLite's error, or the catalog's.
    pub fn hidden(
        &self,
        filter: &Filter,
        cancel: &CancelFlag,
    ) -> Result<Option<u64>, CatalogError> {
        let mut progress = HiddenCount::default();
        let flag = cancel.clone();
        let done = self.hidden_until(filter, &mut progress, move || flag.is_cancelled())?;
        Ok(done.then(|| progress.total()))
    }

    /// Counts like [`Reader::hidden`], going on from `progress` (#658):
    /// segments already in it are not counted again. `stop` is asked between
    /// segments and every [`STOP_CHECK_STEPS`] SQLite steps inside one; when
    /// it says so, the count of that segment is dropped and the call returns
    /// `false`, so the next call starts that segment again. `true` when every
    /// segment is counted.
    ///
    /// The viewer's worker stops the count whenever another job is waiting,
    /// so a page is never queued behind it.
    ///
    /// # Errors
    ///
    /// SQLite's error, or the catalog's.
    pub fn hidden_until<F>(
        &self,
        filter: &Filter,
        progress: &mut HiddenCount,
        stop: F,
    ) -> Result<bool, CatalogError>
    where
        F: Fn() -> bool + Clone + Send + 'static,
    {
        let catalog = Catalog::open_for_reading(&self.dir.join("catalog.db"))?;
        for segment in catalog.list()? {
            if progress.counted.contains(&segment.file) {
                continue;
            }
            if stop() {
                return Ok(false);
            }
            let path = self.dir.join(&segment.file);
            let Ok(mut conn) = open_for_count(&path) else {
                continue;
            };
            let count = match SegmentQuery::hidden(&conn, filter)? {
                None => 0,
                Some(query) => {
                    conn.progress_handler(STOP_CHECK_STEPS, Some(stop.clone()))?;
                    match query.count(&conn) {
                        Ok(count) => count,
                        Err(rusqlite::Error::SqliteFailure(error, _))
                            if error.code == rusqlite::ErrorCode::OperationInterrupted =>
                        {
                            return Ok(false);
                        }
                        Err(error) => return Err(error.into()),
                    }
                }
            };
            progress.total = progress.total.saturating_add(count);
            progress.counted.push(segment.file);
        }
        Ok(true)
    }
}

/// How often SQLite asks the `stop` of [`Reader::hidden_until`], in virtual
/// machine steps: a few hundred microseconds of a count.
pub const STOP_CHECK_STEPS: i32 = 10_000;

/// A count of hidden rows that can stop and go on (#658): the segments
/// counted so far and their sum.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HiddenCount {
    counted: Vec<String>,
    total: u64,
}

impl HiddenCount {
    /// The rows counted so far.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }

    /// Records `rows` hidden rows in `segment` as counted: for sources that
    /// count some other way (the viewer's in-memory test log).
    pub fn add(&mut self, segment: &str, rows: u64) {
        self.total = self.total.saturating_add(rows);
        self.counted.push(segment.to_owned());
    }
}

/// Requests answered one after the other over the same open connections: the
/// catalog, and the segment the last page ended in, with its prepared
/// statements. It is closed when a page moves on to another segment, so at
/// most one segment is open at a time. While it is open, retention cannot
/// delete the file and defers it (ADR 0020); a segment whose file is gone is
/// still reported in [`Page::retired`].
#[derive(Debug)]
pub struct Pages<'r> {
    reader: &'r Reader,
    catalog: Option<Catalog>,
    /// The segment the last page ended in, by file name.
    segment: Option<(String, Connection)>,
}

impl Pages<'_> {
    /// Answers one request, as [`Reader::page`].
    ///
    /// # Errors
    ///
    /// SQLite's error, or the catalog's. A segment that disappeared is not an
    /// error: it is listed in [`Page::retired`].
    pub fn page(
        &mut self,
        request: &PageRequest,
        cancel: &CancelFlag,
    ) -> Result<Page, CatalogError> {
        let reader = self.reader;
        let catalog = match &mut self.catalog {
            Some(catalog) => catalog,
            empty @ None => {
                empty.insert(Catalog::open_for_reading(&reader.dir.join("catalog.db"))?)
            }
        };
        let mut segments = catalog.list()?;
        segments.retain(|segment| reaches(segment, request));
        if request.direction == Direction::Older {
            segments.reverse();
        }
        let mut walk = Walk::new(request, cancel, reader.scan_budget);
        let mut open = self.segment.take();
        for segment in &segments {
            if walk.finished() {
                break;
            }
            let path = reader.dir.join(&segment.file);
            let conn = match open.take() {
                Some((file, conn)) if file == segment.file => Ok(conn),
                other => {
                    // One connection at a time (ADR 0017): the previous
                    // segment is closed before the next one opens.
                    drop(other);
                    open_segment(&path)
                }
            };
            match conn {
                Ok(conn) if path.exists() => {
                    let cache = reader.take_cache(&segment.file);
                    let (result, cache) = walk.segment(&conn, cache);
                    reader.keep_cache(&segment.file, cache);
                    result?;
                    open = Some((segment.file.clone(), conn));
                }
                _ => walk.page.retired.push(segment.file.clone()),
            }
        }
        self.segment = open;
        Ok(walk.into_page())
    }
}

/// A segment opened for reading. `NO_MUTEX`: a `Connection` is used by one
/// thread at a time (it is not `Sync`), and without it every column read
/// takes and releases the connection's mutex, twice per column of a row.
fn open_segment(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

/// The page cache of a hidden count, in KiB (negative, as SQLite writes it).
/// A count reads each page once, so the 2 MiB of the default only add to what
/// the viewer holds: on a log that takes a second to count, the rows loaded
/// meanwhile are allocated between its pages, which then stay.
const COUNT_CACHE: i64 = -256;

/// [`open_segment`] for a count.
fn open_for_count(path: &Path) -> rusqlite::Result<Connection> {
    let conn = open_segment(path)?;
    conn.pragma_update(None, "cache_size", COUNT_CACHE)?;
    Ok(conn)
}

/// The query plan of the page query for `filter` in one segment, one line per
/// step, for the plan snapshots and for diagnostics. Empty when the filter
/// cannot match anything in the segment.
///
/// # Errors
///
/// SQLite's error.
pub fn explain(
    conn: &Connection,
    filter: &Filter,
    direction: Direction,
) -> rusqlite::Result<Vec<String>> {
    let Some(query) = SegmentQuery::new(conn, filter)? else {
        return Ok(Vec::new());
    };
    query.plan(conn, direction)
}

/// As [`explain`], for the statement a node filter with few events uses (the
/// index and a sort); the same as [`explain`] for a filter without nodes.
///
/// # Errors
///
/// SQLite's error.
pub fn explain_selective(
    conn: &Connection,
    filter: &Filter,
    direction: Direction,
) -> rusqlite::Result<Vec<String>> {
    let Some(mut query) = SegmentQuery::new(conn, filter)? else {
        return Ok(Vec::new());
    };
    query.use_index = query.indexed.is_some();
    query.plan(conn, direction)
}

/// Whether `segment` can have ids on the requested side of the cursor. The
/// catalog row of the segment being written lags (`rows` and `last_id` are
/// set when it is sealed), so an unsealed segment is never ruled out by them.
fn reaches(segment: &SegmentRow, request: &PageRequest) -> bool {
    match (request.direction, request.cursor) {
        (_, None) => true,
        (Direction::Older, Some(cursor)) => segment.first_id < cursor,
        (Direction::Newer, Some(cursor)) => !segment.sealed || segment.last_id > cursor,
    }
}

/// The state of one request while it walks the segments.
struct Walk<'a> {
    request: &'a PageRequest,
    cancel: &'a CancelFlag,
    page: Page,
    rows: Vec<Row>,
    cursor: Option<i64>,
    full: bool,
    stopped: bool,
    scratch: Option<Scratch>,
    budget: Duration,
    started: Instant,
    /// Ids the next scan window covers.
    window: i64,
    /// A segment was scanned in this call (its setup did not count).
    scanned_any: bool,
}

impl<'a> Walk<'a> {
    fn new(request: &'a PageRequest, cancel: &'a CancelFlag, budget: Duration) -> Self {
        Self {
            request,
            cancel,
            page: Page {
                generation: request.generation,
                ..Page::default()
            },
            rows: Vec::with_capacity(request.limit.saturating_add(1).min(RESERVE_ROWS)),
            cursor: request.cursor,
            full: false,
            stopped: false,
            scratch: request.filter.pattern.is_some().then(Scratch::new),
            budget,
            started: Instant::now(),
            window: FIRST_WINDOW,
            scanned_any: false,
        }
    }

    /// Whether this call has used up its time.
    fn out_of_time(&self) -> bool {
        self.started.elapsed() >= self.budget
    }

    /// The window after one that took `took`: twice as big when it was cheap,
    /// half when it used more than half the budget.
    fn adapt(&mut self, took: Duration) {
        let half = self.budget / 2;
        if took < half / 4 {
            self.window = self.window.saturating_mul(2).min(WINDOW_RANGE.1);
        } else if took > half {
            self.window = (self.window / 2).max(WINDOW_RANGE.0);
        }
    }

    fn finished(&self) -> bool {
        self.full || self.stopped
    }

    fn into_page(mut self) -> Page {
        if self.rows.len() > self.request.limit {
            self.rows.truncate(self.request.limit);
            self.page.more = true;
        }
        if self.request.direction == Direction::Newer {
            self.rows.reverse();
        }
        self.page.more |= self.page.resume.is_some();
        self.page.rows = self.rows;
        self.page
    }

    /// Reads from one segment until it is exhausted, the page is full, the
    /// time budget is used up or the request is cancelled.
    fn segment(
        &mut self,
        conn: &Connection,
        mut cache: PathCache,
    ) -> (Result<(), CatalogError>, PathCache) {
        // The node set is held apart while the rows are completed, which
        // borrows the rest of the cache.
        let mut node_set = cache.node_set.take();
        let mut paths = Paths::with_cache(conn, cache);
        let result = self.scan(conn, &mut paths, &mut node_set);
        let mut cache = paths.into_cache();
        cache.node_set = node_set;
        (result, cache)
    }

    /// Starts the budget at the first segment that is scanned: opening the
    /// segment and reading its bounds do not use it up (#654).
    fn start_budget(&mut self) {
        if !self.scanned_any {
            self.scanned_any = true;
            self.started = Instant::now();
        }
    }

    /// Builds or extends the segment's node set for `spec` within the
    /// budget. `false` when the walk of this segment cannot start: the
    /// segment is empty, or the set is not complete yet and the page says
    /// where to resume.
    fn node_set(
        &mut self,
        conn: &Connection,
        spec: NodeSpec,
        kept: &mut Option<NodeSet>,
    ) -> Result<bool, CatalogError> {
        let Some((low, high)) = segment_ids(conn)? else {
            return Ok(false);
        };
        self.start_budget();
        let set = match kept.take() {
            Some(set) if set.is_for(&spec) => kept.insert(set),
            _ => kept.insert(NodeSet::new(spec)),
        };
        let (budget, started, cancel) = (self.budget, self.started, self.cancel);
        let complete = set.extend(conn, &mut || {
            started.elapsed() >= budget || cancel.is_cancelled()
        })?;
        if complete {
            set.count_new_events(conn, high)?;
        } else {
            // The set is built in steps: the next call goes on with it from
            // the same place (#657).
            self.page.cancelled = cancel.is_cancelled();
            self.page.resume = Some(self.cursor.unwrap_or(match self.request.direction {
                Direction::Older => high.saturating_add(1),
                Direction::Newer => low.saturating_sub(1),
            }));
            self.stopped = true;
        }
        Ok(complete)
    }

    fn scan(
        &mut self,
        conn: &Connection,
        paths: &mut Paths<'_>,
        kept: &mut Option<NodeSet>,
    ) -> Result<(), CatalogError> {
        let Some(mut query) = SegmentQuery::new(conn, &self.request.filter)? else {
            return Ok(());
        };
        let direction = self.request.direction;
        let by_set = query.nodes.is_some();
        if let Some(spec) = query.nodes.take()
            && !self.node_set(conn, spec, kept)?
        {
            return Ok(());
        }
        query.choose(kept.as_ref().filter(|_| by_set));
        // The index statement tests the nodes itself.
        let by_set = by_set && !query.use_index;
        // Queries that cannot start from an index scan in windows of ids.
        let bounds = if query.walks_windows() {
            let Some(bounds) = segment_ids(conn)? else {
                return Ok(());
            };
            Some(bounds)
        } else {
            None
        };
        self.start_budget();
        let stepped = query.walks_windows() || self.scratch.is_some();
        let limit = self.request.limit;
        loop {
            if self.cancel.is_cancelled() {
                self.page.cancelled = true;
                self.stopped = true;
                return Ok(());
            }
            // Rows a post-filter rejects count against the limit as well.
            let want = if self.scratch.is_some() || by_set {
                CHUNK
            } else {
                (limit + 1).saturating_sub(self.rows.len()).max(1)
            };
            // The ids this fetch may look at: from `start` to `bound`.
            let (start, bound) = match (bounds, direction) {
                (Some((low, high)), Direction::Older) => {
                    let start = self
                        .cursor
                        .map_or(high.saturating_add(1), |at| at.min(high.saturating_add(1)));
                    (Some(start), start.saturating_sub(self.window).max(low))
                }
                (Some((low, high)), Direction::Newer) => {
                    let start = self
                        .cursor
                        .map_or(low.saturating_sub(1), |at| at.max(low.saturating_sub(1)));
                    (Some(start), start.saturating_add(self.window).min(high))
                }
                (None, Direction::Older) => (self.cursor, i64::MIN),
                (None, Direction::Newer) => (self.cursor, i64::MAX),
            };
            let fetch_started = Instant::now();
            let set = kept.as_mut().filter(|_| by_set);
            let fetched = query.fetch(conn, start, direction, want, bound, set)?;
            let took = fetch_started.elapsed();
            let count = fetched.seen;
            self.page.scanned += u64::try_from(fetched.seen).unwrap_or(u64::MAX);
            for found in fetched.rows {
                self.cursor = Some(found.id);
                let row = paths.complete(found);
                if self.passes(&row) {
                    self.rows.push(row);
                    if self.rows.len() > limit {
                        self.full = true;
                        return Ok(());
                    }
                }
            }
            if fetched.last.is_some() {
                self.cursor = fetched.last;
            }
            let exhausted = count < want;
            if let (Some((low, high)), true) = (bounds, exhausted) {
                // The window had fewer matches than wanted: it is done, and so
                // is the segment when the window reached its end.
                self.cursor = Some(bound);
                self.page.scanned += start
                    .map_or(0, |at| at.abs_diff(bound))
                    .saturating_sub(u64::try_from(count).unwrap_or(0));
                self.adapt(took);
                let at_end = match direction {
                    Direction::Older => bound <= low,
                    Direction::Newer => bound >= high,
                };
                if at_end {
                    return Ok(());
                }
            } else if exhausted {
                return Ok(());
            }
            if stepped && self.out_of_time() {
                self.page.resume = self.cursor;
                self.stopped = true;
                return Ok(());
            }
        }
    }

    /// The glob or regex post-filter; rows pass when there is none.
    fn passes(&mut self, row: &Row) -> bool {
        let (Some(set), Some(scratch)) = (&self.request.filter.pattern, self.scratch.as_mut())
        else {
            return true;
        };
        let event = Event {
            ts: row.ts,
            qpc: 0,
            src_ts: 0,
            source: row.source,
            kind: row.kind,
            raw_mask: row.raw_mask,
            source_info: 0,
            is_dir: row.is_dir,
            size: row.size.unwrap_or(0),
            attrs: row.attrs.unwrap_or(0),
            reparse_tag: row.reparse_tag,
            file_id: row.file_id,
            parent_file_id: 0,
            usn: 0,
            vol: VolIdx(0),
            root: RootIdx(0),
            name: NameRef::EMPTY,
            name_kind: NameKind::Unknown,
            flags: Flags::NONE,
        };
        set.eval(&event, WideStr::new(&row.path), scratch)
            .matched_rule
            .is_some()
    }
}

/// A row as SQLite returns it, before its path is built.
struct Found {
    id: i64,
    ts: u64,
    kind: Kind,
    source: Source,
    raw_mask: u32,
    node_id: i64,
    old_node_id: Option<i64>,
    root_id: i64,
    flags: u16,
    is_dir: bool,
    size: Option<u64>,
    attrs: Option<u32>,
    reparse_tag: u32,
    file_id: u128,
    /// The node of the row, from the same statement: its parent and exact
    /// name. `None` when the node row is missing (a damaged file).
    leaf: Option<(i64, Vec<u16>)>,
}

/// The `SELECT` of one segment with the filter resolved against that
/// segment's dictionary (node and root ids differ between files).
struct SegmentQuery {
    /// The statement that walks the ids in order and tests node membership
    /// (`+node_id`): no sort, cost proportional to the ids it looks at.
    sql: String,
    /// For a filter on nodes: the statement that finds the events of the
    /// matching nodes through `event_node` and sorts them, for a node set
    /// with few events.
    indexed: Option<String>,
    params: Vec<Value>,
    /// The parameters the id walk binds: the node tests' come last, and the
    /// id walk of a page leaves them to a [`NodeSet`].
    walk_params: usize,
    /// The node tests for a [`NodeSet`]; `None` without a subtree or name
    /// filter, or for a count.
    nodes: Option<NodeSpec>,
    /// The query has no index to start from: it walks windows of ids.
    windowed: bool,
    /// The sorting statement was chosen for this segment.
    use_index: bool,
}

/// Matching events up to which a node filter is answered through the index
/// and a sort: sorting them costs about as much as looking at that many ids,
/// and a rare filter would otherwise walk every id of the segment.
const SELECTIVE_EVENTS: i64 = 20_000;

impl SegmentQuery {
    /// `None` when the filter cannot match anything in this segment (its root
    /// or directory is not in the dictionary).
    fn new(conn: &Connection, filter: &Filter) -> rusqlite::Result<Option<Self>> {
        Self::build(conn, filter, false)
    }

    /// The count of the rows the filter hides in this segment (those with any
    /// of `filter.hide` that pass everything else). `None` when nothing is
    /// hidden by the filter or the segment cannot match.
    fn hidden(conn: &Connection, filter: &Filter) -> rusqlite::Result<Option<Self>> {
        Self::build(conn, filter, true)
    }

    fn build(conn: &Connection, filter: &Filter, hidden: bool) -> rusqlite::Result<Option<Self>> {
        let mut clauses: Vec<String> = Vec::new();
        let mut windowed = false;
        // ?1 cursor, ?2 limit, ?3 the end of the id window; filter values from
        // ?4 on.
        let mut params: Vec<Value> = Vec::new();
        let mut bind = |value: Value| {
            params.push(value);
            params.len() + 3
        };
        if let Some(kinds) = filter.kinds.filter(|kinds| !kinds.is_all()) {
            let tags: Vec<String> = kinds.tags().iter().map(u8::to_string).collect();
            clauses.push(format!("e.kind / 256 IN ({})", tags.join(",")));
            windowed = true;
        }
        if let Some(root) = &filter.root {
            let columns = to_columns(WideStr::new(root));
            let found: Option<i64> = conn
                .query_row(
                    "SELECT id FROM root WHERE path = ?1 ORDER BY id LIMIT 1",
                    [&columns.text],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(id) = found else {
                return Ok(None);
            };
            clauses.push(format!("e.root_id = ?{}", bind(Value::Integer(id))));
        }
        if filter.time.from.is_some() || filter.time.to.is_some() {
            let Some((low, high)) = id_bounds(conn, filter)? else {
                return Ok(None);
            };
            let low = bind(Value::Integer(low));
            let high = bind(Value::Integer(high));
            clauses.push(format!("e.id BETWEEN ?{low} AND ?{high}"));
            // The hour buckets bound the ids; `ts` refines within them, and
            // an hour of many rows can hide the first match behind all of
            // them: walk it in windows with the budget like any scan (#670).
            windowed = true;
            if let Some(from) = filter.time.from {
                let at = bind(Value::Integer(to_i64(from)));
                clauses.push(format!("e.ts >= ?{at}"));
            }
            if let Some(to) = filter.time.to {
                let at = bind(Value::Integer(to_i64(to)));
                clauses.push(format!("e.ts <= ?{at}"));
            }
        }
        // The node tests bind their values last: the id walk leaves them out.
        let walk_params = params.len();
        let mut bind = |value: Value| {
            params.push(value);
            params.len() + 3
        };
        let Some((prefix, nodes, spec)) = node_tests(conn, filter, &mut bind)? else {
            return Ok(None);
        };
        windowed |= !nodes.is_empty();
        let mask = filter.hide.bits();
        if mask != 0 {
            let test = if hidden { "!= 0" } else { "= 0" };
            clauses.push(format!("e.flags & {mask} {test}"));
            windowed |= !hidden;
        } else if hidden {
            return Ok(None);
        }
        // The leaf node rides along (its parent and name), so a row costs no
        // second statement; the join is by primary key from the event side.
        let select = if hidden {
            "SELECT COUNT(*) FROM event e"
        } else {
            "SELECT e.id, e.ts, e.kind, e.source, e.raw_mask, e.node_id, e.is_dir, \
             e.size, e.attrs, e.file_id, e.file_id_hi, e.old_node_id, e.root_id, e.flags, \
             e.reparse_tag, n.parent_id, n.name, n.name_w \
             FROM event e LEFT JOIN node n ON n.id = e.node_id"
        };
        let (sql, indexed) = statements(&prefix, select, &clauses, &nodes, hidden);
        // A count tests the nodes in its statement: it runs once per
        // segment and request.
        let by_set = !nodes.is_empty() && !hidden;
        Ok(Some(Self {
            sql,
            indexed,
            walk_params: if by_set { walk_params } else { params.len() },
            params,
            nodes: by_set.then_some(spec),
            windowed,
            use_index: false,
        }))
    }

    /// Picks the statement for this segment: a node filter whose events are
    /// few is answered through the index and a sort, any other walks the ids.
    /// The node set counted the events while it was built and counts the new
    /// ones of the open segment as they come.
    fn choose(&mut self, set: Option<&NodeSet>) {
        self.use_index = self.indexed.is_some() && set.is_some_and(NodeSet::selective);
    }

    /// The parameters the statement in use binds after the three of the
    /// page.
    fn bound(&self) -> &[Value] {
        if self.use_index {
            &self.params
        } else {
            self.params.get(..self.walk_params).unwrap_or(&self.params)
        }
    }

    /// Whether the statement in use walks windows of ids.
    fn walks_windows(&self) -> bool {
        self.windowed && !self.use_index
    }

    /// The number a counting query returns.
    fn count(&self, conn: &Connection) -> rusqlite::Result<u64> {
        let mut statement = conn.prepare_cached(&self.sql(Direction::Newer))?;
        let head = [
            Value::Integer(i64::MIN),
            Value::Integer(i64::MAX),
            Value::Integer(i64::MAX),
        ];
        let found: i64 = statement.query_row(
            params_from_iter(head.iter().chain(self.params.iter())),
            |row| row.get(0),
        )?;
        Ok(u64::try_from(found).unwrap_or(0))
    }

    fn plan(&self, conn: &Connection, direction: Direction) -> rusqlite::Result<Vec<String>> {
        let sql = format!("EXPLAIN QUERY PLAN {}", self.sql(direction));
        let mut statement = conn.prepare(&sql)?;
        let head = [
            Value::Integer(i64::MAX),
            Value::Integer(200),
            Value::Integer(i64::MIN),
        ];
        let rows = statement.query_map(
            params_from_iter(head.iter().chain(self.bound().iter())),
            |row| row.get::<_, String>(3),
        )?;
        rows.collect()
    }

    fn sql(&self, direction: Direction) -> String {
        let (cmp, win, order) = match direction {
            Direction::Older => ("<", ">=", "DESC"),
            Direction::Newer => (">", "<=", "ASC"),
        };
        let text = match (&self.indexed, self.use_index) {
            (Some(index), true) => index,
            _ => &self.sql,
        };
        text.replace("{cmp}", cmp)
            .replace("{win}", win)
            .replace("{order}", order)
    }

    /// Up to `limit` rows from `cursor` to `bound`. With a node set, a row
    /// whose node the set rejects is counted and skipped without being read
    /// further. A row of a node the writer added after the set was extended
    /// makes the set catch up before that row is tested.
    fn fetch(
        &self,
        conn: &Connection,
        cursor: Option<i64>,
        direction: Direction,
        limit: usize,
        bound: i64,
        set: Option<&mut NodeSet>,
    ) -> rusqlite::Result<Fetched> {
        let start = match direction {
            Direction::Older => i64::MAX,
            Direction::Newer => i64::MIN,
        };
        let mut statement = conn.prepare_cached(&self.sql(direction))?;
        let head = [
            Value::Integer(cursor.unwrap_or(start)),
            Value::Integer(i64::try_from(limit).unwrap_or(i64::MAX)),
            Value::Integer(bound),
        ];
        let mut rows = statement.query(params_from_iter(head.iter().chain(self.bound().iter())))?;
        let mut fetched = Fetched {
            rows: Vec::with_capacity(limit.min(RESERVE_ROWS)),
            seen: 0,
            last: None,
        };
        let mut late = false;
        while let Some(row) = rows.next()? {
            fetched.seen += 1;
            let id: i64 = row.get(0)?;
            fetched.last = Some(id);
            let node_id: i64 = row.get(5)?;
            if let Some(set) = set.as_deref() {
                if !set.knows(node_id) {
                    late = true;
                } else if !set.contains(node_id) {
                    continue;
                }
            }
            fetched.rows.push(found_of(row, id, node_id)?);
        }
        drop(rows);
        if late && let Some(set) = set {
            set.extend(conn, &mut || false)?;
            fetched.rows.retain(|found| set.contains(found.node_id));
        }
        Ok(fetched)
    }
}

/// What one fetch read.
struct Fetched {
    /// The rows that passed the node set (all of them without one).
    rows: Vec<Found>,
    /// The rows SQLite returned.
    seen: usize,
    /// The id of the last of them.
    last: Option<i64>,
}

/// A row of the page statement, its id and node already read.
fn found_of(row: &rusqlite::Row<'_>, id: i64, node_id: i64) -> rusqlite::Result<Found> {
    let kind: i64 = row.get(2)?;
    let source: i64 = row.get(3)?;
    let lo: Option<i64> = row.get(9)?;
    let hi: Option<i64> = row.get(10)?;
    Ok(Found {
        id,
        ts: u64::try_from(row.get::<_, i64>(1)?).unwrap_or(0),
        kind: kind_of(kind),
        source: u8::try_from(source)
            .ok()
            .and_then(Source::from_tag)
            .unwrap_or(Source::System),
        raw_mask: u32::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
        node_id,
        is_dir: row.get::<_, i64>(6)? != 0,
        size: row
            .get::<_, Option<i64>>(7)?
            .and_then(|size| u64::try_from(size).ok()),
        attrs: row
            .get::<_, Option<i64>>(8)?
            .and_then(|attrs| u32::try_from(attrs).ok()),
        file_id: join(FileIdColumns {
            lo: lo.unwrap_or(0),
            hi,
        }),
        old_node_id: row.get(11)?,
        root_id: row.get(12)?,
        flags: u16::try_from(row.get::<_, i64>(13)?).unwrap_or(0),
        reparse_tag: row
            .get::<_, Option<i64>>(14)?
            .and_then(|tag| u32::try_from(tag).ok())
            .unwrap_or(0),
        leaf: match (row.get::<_, Option<i64>>(15)?, text_at(row, 16)?) {
            (Some(parent), Some(text)) => {
                from_columns(text, blob_at(row, 17)?).map(|name| (parent, name.into_units()))
            }
            _ => None,
        },
    })
}

/// The node tests of `filter` in one segment: the prefix of a subtree's
/// recursive CTE, the `IN` clauses of the index statement, the probe and a
/// count, and the same tests for a [`NodeSet`]. Values are bound with
/// `bind`, which answers their parameter number. `None` when the subtree's
/// directory is not in the segment.
fn node_tests(
    conn: &Connection,
    filter: &Filter,
    bind: &mut dyn FnMut(Value) -> usize,
) -> rusqlite::Result<Option<(String, Vec<String>, NodeSpec)>> {
    let mut prefix = String::new();
    let mut nodes: Vec<String> = Vec::new();
    let mut spec = NodeSpec {
        subtree: None,
        name: None,
    };
    if let Some(dir) = &filter.subtree {
        let Some(node) = find_node(conn, dir)? else {
            return Ok(None);
        };
        spec.subtree = Some(node);
        let at = bind(Value::Integer(node));
        prefix = format!(
            "WITH RECURSIVE sub(id) AS (SELECT ?{at} UNION ALL \
             SELECT n.id FROM node n JOIN sub ON n.parent_id = sub.id) "
        );
        nodes.push("e.node_id IN (SELECT id FROM sub)".to_owned());
    }
    if let Some(name) = filter.name.as_deref().filter(|name| !name.is_empty()) {
        if is_indexable(name) {
            let phrase = fts_phrase(name);
            let at = bind(Value::Text(phrase.clone()));
            nodes.push(format!(
                "e.node_id IN (SELECT rowid FROM node_fts WHERE node_fts MATCH ?{at})"
            ));
            spec.name = Some(NameTest::Trigram(phrase));
        } else {
            let pattern = like_literal(name);
            let at = bind(Value::Text(pattern.clone()));
            nodes.push(format!(
                "e.node_id IN (SELECT id FROM node WHERE name LIKE ?{at} ESCAPE '\\')"
            ));
            spec.name = Some(NameTest::Like(pattern));
        }
    }
    Ok(Some((prefix, nodes, spec)))
}

/// A text column borrowed from the row, without a copy.
fn text_at<'r>(row: &'r rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Option<&'r str>> {
    let value = row.get_ref(at)?;
    value
        .as_str_or_null()
        .map_err(|_| rusqlite::Error::InvalidColumnType(at, String::new(), value.data_type()))
}

/// A blob column borrowed from the row, without a copy.
fn blob_at<'r>(row: &'r rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Option<&'r [u8]>> {
    let value = row.get_ref(at)?;
    value
        .as_blob_or_null()
        .map_err(|_| rusqlite::Error::InvalidColumnType(at, String::new(), value.data_type()))
}

/// The two statements of a query: the id walk, and for a filter on nodes the
/// index statement for a node set with few events.
fn statements(
    prefix: &str,
    select: &str,
    clauses: &[String],
    nodes: &[String],
    hidden: bool,
) -> (String, Option<String>) {
    // The id walk of a page tests the nodes against a `NodeSet` (#657); a
    // count tests them here.
    let walk_prefix = if hidden { prefix } else { "" };
    let mut sql = format!("{walk_prefix}{select} WHERE e.id {{cmp}} ?1 AND e.id {{win}} ?3");
    // The node set counts the events of the matching nodes alone, so the
    // index statement visits at most `SELECTIVE_EVENTS` of them whatever the
    // other clauses reject (#667).
    let mut index = format!("{prefix}{select} WHERE e.id {{cmp}} ?1");
    for clause in clauses {
        sql.push_str(" AND ");
        sql.push_str(clause);
        // The index statement goes by `event_node`: a root clause written
        // plainly would make the planner walk the root through `event_root`
        // instead, every event of the watch (#666).
        index.push_str(" AND ");
        if clause.starts_with("e.root_id") {
            index.push('+');
        }
        index.push_str(clause);
    }
    for clause in nodes {
        if hidden {
            // The unary plus keeps the planner from the `event_node` index:
            // the ids are walked in order and the node is looked up.
            sql.push_str(" AND +");
            sql.push_str(clause);
        }
        index.push_str(" AND ");
        index.push_str(clause);
    }
    if !hidden {
        sql.push_str(" ORDER BY e.id {order}");
        index.push_str(" ORDER BY e.id {order}");
    }
    sql.push_str(" LIMIT ?2");
    index.push_str(" LIMIT ?2");
    let indexed = (!nodes.is_empty() && !hidden).then_some(index);
    (sql, indexed)
}

/// The bounds of a segment as two scalar subqueries: SQLite answers a lone
/// `min(id)` or `max(id)` with one lookup of the primary key, while both in
/// one statement scan a whole index, 45 ms per million rows (#654).
pub(crate) const SEGMENT_IDS: &str =
    "SELECT (SELECT min(id) FROM event), (SELECT max(id) FROM event)";

/// The lowest and the highest event id of the segment; `None` when it is
/// empty.
pub(crate) fn segment_ids(conn: &Connection) -> rusqlite::Result<Option<(i64, i64)>> {
    conn.prepare_cached(SEGMENT_IDS)?
        .query_row([], |row| {
            Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?))
        })
        .map(|(low, high)| low.zip(high))
}

/// The query plan of the statement that reads a segment's lowest and
/// highest event id, one line per step, for the plan snapshot: two searches
/// of the primary key, no scan (#654).
///
/// # Errors
///
/// SQLite's error.
pub fn explain_segment_ids(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {SEGMENT_IDS}"))?;
    let rows = statement.query_map([], |row| row.get::<_, String>(3))?;
    rows.collect()
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn kind_of(packed: i64) -> Kind {
    let tag = u8::try_from(packed / 256).unwrap_or(u8::MAX);
    let arg = u8::try_from(packed % 256).unwrap_or(0);
    Kind::from_wire(tag, arg).unwrap_or(Kind::Other)
}

/// The id range the hours of the time filter cover, from `stats`; `None`
/// when no hour in the range has an event.
fn id_bounds(conn: &Connection, filter: &Filter) -> rusqlite::Result<Option<(i64, i64)>> {
    let from = filter
        .time
        .from
        .map_or(i64::MIN, |ts| hour_bucket(to_i64(ts)));
    let to = filter.time.to.map_or(i64::MAX, |ts| {
        hour_bucket(to_i64(ts)).min(i64::MAX - TICKS_PER_HOUR)
    });
    conn.query_row(
        "SELECT min(min_id), max(max_id) FROM stats WHERE hour_ts BETWEEN ?1 AND ?2",
        [from, to],
        |row| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?)),
    )
    .map(|(low, high)| low.zip(high))
}

/// The node of the directory `path` (components joined by `\`, a `\\?\`
/// prefix ignored), walking from the top level.
fn find_node(conn: &Connection, path: &[u16]) -> rusqlite::Result<Option<i64>> {
    let mut parent = TOP_LEVEL;
    let mut statement = conn.prepare_cached(
        "SELECT id FROM node WHERE parent_id = ?1 AND name = ?2 \
         AND coalesce(name_w, x'') = coalesce(?3, x'')",
    )?;
    for part in path.split(|unit| *unit == BACKSLASH) {
        if part.is_empty() || part == [0x3F] {
            continue;
        }
        let columns = to_columns(WideStr::new(part));
        let found: Option<i64> = statement
            .query_row(
                rusqlite::params![parent, columns.text, columns.wide],
                |row| row.get(0),
            )
            .optional()?;
        match found {
            Some(id) => parent = id,
            None => return Ok(None),
        }
    }
    Ok((parent != TOP_LEVEL).then_some(parent))
}

/// A path or name as text: exact when it is valid UTF-16, else with each
/// lone surrogate as `\u{D800}` as the grid shows it (F17, #646), not as
/// U+FFFD.
#[must_use]
pub fn path_text(units: &[u16]) -> String {
    String::from_utf16(units)
        .unwrap_or_else(|_| peekbuddy_core::name::escape_for_display(WideStr::new(units)))
}

/// `dir` followed by `name`, in one allocation.
fn joined(dir: &[u16], name: &[u16]) -> Vec<u16> {
    let mut path = Vec::with_capacity(dir.len() + name.len());
    path.extend_from_slice(dir);
    path.extend_from_slice(name);
    path
}

/// Builds paths and names from a segment's node tree, with a bounded cache.
struct Paths<'a> {
    conn: &'a Connection,
    cache: PathCache,
}

/// What a segment's node tree and roots gave so far.
#[derive(Debug, Default)]
struct PathCache {
    nodes: HashMap<i64, (i64, Arc<[u16]>)>,
    /// The full path of a directory, each component followed by `\`: a row
    /// costs one lookup of its parent, not one per component.
    dirs: HashMap<i64, Box<[u16]>>,
    /// The units in `dirs`, for its bound.
    dir_units: usize,
    roots: HashMap<i64, Vec<u16>>,
    /// The nodes the current subtree or name filter matches (#657).
    node_set: Option<NodeSet>,
}

impl PathCache {
    /// About what it holds, in bytes: the texts of the directories, a table
    /// entry and an allocation for each directory and node, and the node set.
    fn bytes(&self) -> usize {
        self.dir_units * 2
            + self.dirs.len() * 48
            + self.nodes.len() * 96
            + self.node_set.as_ref().map_or(0, NodeSet::bytes)
    }
}

impl<'a> Paths<'a> {
    #[cfg(test)]
    fn new(conn: &'a Connection) -> Self {
        Self::with_cache(conn, PathCache::default())
    }

    fn with_cache(conn: &'a Connection, cache: PathCache) -> Self {
        Self { conn, cache }
    }

    fn into_cache(self) -> PathCache {
        self.cache
    }

    /// The parent and exact name of a node. `keep` caches it: the parents on
    /// a path are met again by the next row, the leaf almost never.
    fn node(&mut self, id: i64, keep: bool) -> Option<(i64, Arc<[u16]>)> {
        if let Some(hit) = self.cache.nodes.get(&id) {
            return Some(hit.clone());
        }
        let (parent, text, wide): (i64, String, Option<Vec<u8>>) = self
            .conn
            .prepare_cached("SELECT parent_id, name, name_w FROM node WHERE id = ?1")
            .ok()?
            .query_row([id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .optional()
            .ok()??;
        let name: Arc<[u16]> = from_columns(&text, wide.as_deref())?.into_units().into();
        if keep {
            if self.cache.nodes.len() >= PATH_CACHE_NODES {
                self.cache.nodes.clear();
            }
            self.cache.nodes.insert(id, (parent, Arc::clone(&name)));
        }
        Some((parent, name))
    }

    /// The name and full path of a node, found by its id.
    fn path_of(&mut self, node_id: i64) -> (Vec<u16>, Vec<u16>) {
        match self.node(node_id, false) {
            Some((parent, name)) => {
                let path = self.path_below(parent, &name);
                (name.to_vec(), path)
            }
            None => (Vec::new(), Vec::new()),
        }
    }

    /// The full path of a node whose parent and name are known.
    fn path_below(&mut self, parent: i64, name: &[u16]) -> Vec<u16> {
        if parent == TOP_LEVEL {
            return name.to_vec();
        }
        if let Some(dir) = self.cache.dirs.get(&parent) {
            return joined(dir, name);
        }
        let (dir, complete) = self.walk_up(parent);
        let path = joined(&dir, name);
        // A walk that met a missing node is not kept: the node may be
        // written later (the segment being written), as with `node`.
        if complete {
            self.keep_dir(parent, dir.into_boxed_slice());
        }
        path
    }

    /// The path of directory `id` with a `\` after each component, and
    /// whether the walk reached the top level.
    fn walk_up(&mut self, id: i64) -> (Vec<u16>, bool) {
        let mut parents: Vec<Arc<[u16]>> = Vec::new();
        let mut at = id;
        let mut complete = false;
        // The tree is acyclic by construction; the bound guards a damaged file.
        for _ in 0..4_096 {
            if at == TOP_LEVEL {
                complete = true;
                break;
            }
            let Some((up, part)) = self.node(at, true) else {
                break;
            };
            parents.push(part);
            at = up;
        }
        let mut dir = Vec::with_capacity(parents.iter().map(|part| part.len() + 1).sum());
        for part in parents.iter().rev() {
            dir.extend_from_slice(part);
            dir.push(BACKSLASH);
        }
        (dir, complete)
    }

    fn keep_dir(&mut self, id: i64, dir: Box<[u16]>) {
        if self.cache.dirs.len() >= PATH_CACHE_NODES
            || self.cache.dir_units.saturating_add(dir.len()) > PATH_CACHE_UNITS
        {
            self.cache.dirs.clear();
            self.cache.dir_units = 0;
        }
        self.cache.dir_units = self.cache.dir_units.saturating_add(dir.len());
        self.cache.dirs.insert(id, dir);
    }

    /// The path of a watch root as stored (cached: a segment has a few).
    fn root(&mut self, id: i64) -> Vec<u16> {
        if let Some(hit) = self.cache.roots.get(&id) {
            return hit.clone();
        }
        let found: Option<(String, Option<Vec<u8>>)> = self
            .conn
            .prepare_cached("SELECT path, path_w FROM root WHERE id = ?1")
            .ok()
            .and_then(|mut statement| {
                statement
                    .query_row([id], |row| Ok((row.get(0)?, row.get(1)?)))
                    .optional()
                    .ok()
                    .flatten()
            });
        let path = found
            .and_then(|(text, wide)| from_columns(&text, wide.as_deref()))
            .map_or_else(Vec::new, peekbuddy_core::name::WideName::into_units);
        self.cache.roots.insert(id, path.clone());
        path
    }

    /// The row with its name and full path.
    fn complete(&mut self, found: Found) -> Row {
        let (name, path) = match found.leaf {
            Some((parent, name)) => {
                let path = self.path_below(parent, &name);
                (name, path)
            }
            None => self.path_of(found.node_id),
        };
        let old_path = found
            .old_node_id
            .map_or_else(Vec::new, |old| self.path_of(old).1);
        let root = self.root(found.root_id);
        Row {
            id: found.id,
            ts: found.ts,
            kind: found.kind,
            source: found.source,
            raw_mask: found.raw_mask,
            is_dir: found.is_dir,
            size: found.size,
            attrs: found.attrs,
            reparse_tag: found.reparse_tag,
            file_id: found.file_id,
            name,
            path,
            old_path,
            root,
            flags: found.flags,
        }
    }
}

#[cfg(test)]
mod path_cache_tests {
    use rusqlite::params;

    use super::*;

    /// A hidden count does not hold SQLite's 2 MiB of pages.
    #[test]
    fn a_count_reads_over_a_small_page_cache() {
        let dir = std::env::temp_dir().join(format!("pb-count-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY);")
            .unwrap();
        let cache = |conn: &Connection| -> i64 {
            conn.query_row("PRAGMA cache_size", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(cache(&open_for_count(&path).unwrap()), -256);
        assert_ne!(cache(&open_segment(&path).unwrap()), -256);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// What is kept of many segments is bounded together, the newest stays,
    /// and the oldest go first.
    #[test]
    fn the_caches_of_many_segments_are_bounded_together() {
        let cache = |dirs: i64, units: usize| {
            let mut paths_cache = PathCache::default();
            for id in 0..dirs {
                paths_cache.dir_units += units;
                paths_cache
                    .dirs
                    .insert(id, vec![0_u16; units].into_boxed_slice());
            }
            paths_cache
        };
        let names = |kept: &KeptCaches| -> Vec<String> {
            kept.0.iter().map(|(name, _)| name.clone()).collect()
        };
        // Small ones: as many as the count allows, the oldest go.
        let mut kept = KeptCaches::default();
        for day in 0..12 {
            kept.keep(&format!("d{day}"), cache(10, 20));
        }
        assert_eq!(
            names(&kept),
            ["d4", "d5", "d6", "d7", "d8", "d9", "d10", "d11"]
        );
        // Used again: the newest, with what it held.
        let again = kept.take("d5");
        assert_eq!(again.dirs.len(), 10);
        kept.keep("d5", again);
        assert_eq!(kept.0.last().unwrap().0, "d5");
        assert_eq!(kept.0.len(), 8);
        assert_eq!(kept.take("nothing").dirs.len(), 0);
        // A megabyte each: no more than the bound together.
        let mut kept = KeptCaches::default();
        for day in 0..8 {
            kept.keep(&format!("d{day}"), cache(1_000, 500));
            let total: usize = kept.0.iter().map(|(_, cache)| cache.bytes()).sum();
            assert!(total <= KEPT_BYTES, "{total}");
        }
        assert!((2..=4).contains(&kept.0.len()), "{}", kept.0.len());
        assert_eq!(kept.0.last().unwrap().0, "d7");
        // One over the bound alone is kept, alone.
        kept.keep("big", cache(1_000, 3_000));
        assert_eq!(names(&kept), ["big"]);
    }

    /// A node table with just the columns `Paths` reads.
    fn tree(nodes: i64) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, parent_id INTEGER NOT NULL, \
             name TEXT NOT NULL, name_w BLOB);",
        )
        .unwrap();
        let mut insert = conn
            .prepare("INSERT INTO node (id, parent_id, name) VALUES (?1, ?2, ?3)")
            .unwrap();
        for id in 1..=nodes {
            insert.execute(params![id, 0, format!("n{id}")]).unwrap();
        }
        drop(insert);
        conn
    }

    #[test]
    fn the_path_cache_never_outgrows_its_bound_whatever_the_log_size() {
        let nodes = i64::try_from(PATH_CACHE_NODES * 3).unwrap();
        let conn = tree(nodes);
        let mut paths = Paths::new(&conn);
        for id in 1..=nodes {
            let (parent, name) = paths.node(id, true).unwrap();
            assert_eq!(parent, TOP_LEVEL);
            assert_eq!(String::from_utf16_lossy(&name), format!("n{id}"));
            assert!(paths.cache.nodes.len() <= PATH_CACHE_NODES);
        }
        // The same bound for a log a tenth of the size: memory follows the
        // constant, not the log.
        let small = tree(i64::try_from(PATH_CACHE_NODES / 10).unwrap());
        let mut paths = Paths::new(&small);
        for id in 1..=i64::try_from(PATH_CACHE_NODES / 10).unwrap() {
            paths.node(id, true).unwrap();
        }
        assert_eq!(paths.cache.nodes.len(), PATH_CACHE_NODES / 10);
    }

    #[test]
    fn a_chain_of_nodes_gives_the_joined_path_and_the_leaf_name() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, parent_id INTEGER NOT NULL, \
             name TEXT NOT NULL, name_w BLOB);
             INSERT INTO node VALUES (1, 0, 'a', NULL), (2, 1, 'b', NULL), (3, 2, 'c.txt', NULL);",
        )
        .unwrap();
        let mut paths = Paths::new(&conn);
        let (name, path) = paths.path_of(3);
        assert_eq!(String::from_utf16_lossy(&name), "c.txt");
        assert_eq!(String::from_utf16_lossy(&path), r"a\b\c.txt");
    }

    #[test]
    fn a_directory_path_is_built_once_and_kept() {
        let conn = tree(0);
        conn.execute_batch(
            "INSERT INTO node VALUES (1, 0, 'a', NULL), (2, 1, 'b', NULL), (3, 2, 'c.txt', NULL);",
        )
        .unwrap();
        let mut paths = Paths::new(&conn);
        let wide = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(paths.path_below(2, &wide("c.txt")), wide(r"a\b\c.txt"));
        assert_eq!(
            paths.cache.dirs.get(&2).map(|dir| &dir[..]),
            Some(&wide(r"a\b\")[..])
        );
        assert_eq!(paths.cache.dir_units, 4);
        // Kept: the node rows are no longer needed for that directory.
        conn.execute("DELETE FROM node", []).unwrap();
        assert_eq!(paths.path_below(2, &wide("d.txt")), wide(r"a\b\d.txt"));
        assert_eq!(paths.path_below(TOP_LEVEL, &wide("e")), wide("e"));
    }

    #[test]
    fn a_directory_with_a_missing_node_is_not_kept() {
        let conn = tree(0);
        conn.execute_batch("INSERT INTO node VALUES (2, 1, 'b', NULL);")
            .unwrap();
        let mut paths = Paths::new(&conn);
        let wide = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        // Node 1 is missing: the path stops at what was found, as before.
        assert_eq!(paths.path_below(2, &wide("c.txt")), wide(r"b\c.txt"));
        assert!(paths.cache.dirs.is_empty());
        conn.execute_batch("INSERT INTO node VALUES (1, 0, 'a', NULL);")
            .unwrap();
        assert_eq!(paths.path_below(2, &wide("c.txt")), wide(r"a\b\c.txt"));
    }

    #[test]
    fn the_directory_paths_never_outgrow_their_bound() {
        // Directories with long names: the units bound is reached long before
        // the count bound.
        let conn = tree(0);
        let long = "d".repeat(200);
        let dirs = i64::try_from(PATH_CACHE_UNITS / 200 * 2).unwrap();
        let mut insert = conn
            .prepare("INSERT INTO node (id, parent_id, name) VALUES (?1, 0, ?2)")
            .unwrap();
        for id in 1..=dirs {
            insert.execute(params![id, format!("{long}{id}")]).unwrap();
        }
        drop(insert);
        let mut paths = Paths::new(&conn);
        for id in 1..=dirs {
            let path = paths.path_below(id, &[0x78]);
            assert_eq!(path.last(), Some(&0x78));
            assert!(paths.cache.dir_units <= PATH_CACHE_UNITS);
            assert!(paths.cache.dirs.len() <= PATH_CACHE_NODES);
        }
        let held: usize = paths.cache.dirs.values().map(|dir| dir.len()).sum();
        assert_eq!(held, paths.cache.dir_units);
    }

    #[test]
    fn a_packed_kind_gives_back_every_tag_and_payload() {
        let mut kinds = vec![
            Kind::Created,
            Kind::Deleted,
            Kind::ReconciledRenamed,
            Kind::StoreRecovered,
        ];
        for tag in [9, 10] {
            kinds.extend((0..=u8::MAX).filter_map(|arg| Kind::from_wire(tag, arg)));
        }
        for kind in kinds {
            let (tag, arg) = kind.to_wire();
            assert_eq!(kind_of(i64::from(tag) * 256 + i64::from(arg)), kind);
        }
        assert_eq!(kind_of(i64::from(u8::MAX) * 256 + 255), Kind::Other);
    }

    /// #646: a path is exact when it is valid UTF-16; a lone surrogate is
    /// written as the grid shows it, not as U+FFFD.
    #[test]
    fn a_path_text_keeps_valid_names_and_escapes_lone_surrogates() {
        let units: Vec<u16> = "C:\\w\\a\u{202E}b".encode_utf16().collect();
        assert_eq!(path_text(&units), "C:\\w\\a\u{202E}b");
        assert_eq!(path_text(&[0x61, 0xD800, 0x62]), "a\\u{D800}b");
    }

    #[test]
    fn a_root_is_read_once_and_kept_in_the_cache() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE node (id INTEGER PRIMARY KEY, parent_id INTEGER NOT NULL,              name TEXT NOT NULL, name_w BLOB);
             CREATE TABLE root (id INTEGER PRIMARY KEY, path TEXT NOT NULL, path_w BLOB);
             INSERT INTO root VALUES (7, 'C:\\data', NULL);",
        )
        .unwrap();
        let mut paths = Paths::new(&conn);
        let expected: Vec<u16> = r"C:\data".encode_utf16().collect();
        assert_eq!(paths.root(7), expected);
        conn.execute("DELETE FROM root", []).unwrap();
        assert_eq!(paths.root(7), expected);
        assert_eq!(paths.root(8), Vec::<u16>::new());
        let cache = paths.into_cache();
        assert_eq!(cache.roots.len(), 2);
    }

    #[test]
    fn a_path_with_a_device_prefix_finds_its_directory_node() {
        let conn = tree(0);
        conn.execute_batch("INSERT INTO node VALUES (1, 0, 'a', NULL), (2, 1, 'b', NULL);")
            .unwrap();
        let wide = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(find_node(&conn, &wide(r"\\?\a\b")).unwrap(), Some(2));
        assert_eq!(find_node(&conn, &wide(r"a\\b")).unwrap(), Some(2));
        assert_eq!(find_node(&conn, &wide(r"a\c")).unwrap(), None);
        assert_eq!(find_node(&conn, &wide("")).unwrap(), None);
    }
}
