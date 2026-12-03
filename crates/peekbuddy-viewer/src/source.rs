//! Where the rows come from (#66).
//!
//! [`PageSource`] is what the query worker needs from the store: a page by
//! keyset, the extent of the log, and the count of hidden rows. The real
//! source reads the segments with [`Reader`] (read-only connections, one
//! segment at a time); tests use an in-memory log, which is also how the
//! "no query runs on the UI thread" rule is checked.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use peekbuddy_core::query::{CancelFlag, Filter, Page, PageRequest};
pub use peekbuddy_store::read::HiddenCount;
use peekbuddy_store::read::{Pages, Reader};

use crate::timeline::Extent;

/// Asked by a count that can stop: `true` stops it (#658).
pub type Stop = Arc<dyn Fn() -> bool + Send + Sync>;

/// The pages of one job, read over connections that are held for the job
/// and closed when it is dropped (#663, ADR 0020: nothing is held between
/// jobs).
pub trait PageSession {
    /// Answers one request, as [`PageSource::page`].
    ///
    /// # Errors
    ///
    /// The reason, in words for the status line.
    fn page(&mut self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String>;
}

/// A session that asks the source once per page.
struct EachAlone<'s, S: ?Sized>(&'s S);

impl<S: PageSource + ?Sized> PageSession for EachAlone<'_, S> {
    fn page(&mut self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String> {
        self.0.page(request, cancel)
    }
}

/// The store's session: one [`Pages`] for the whole job.
struct StoreSession<'r>(Pages<'r>);

impl PageSession for StoreSession<'_> {
    fn page(&mut self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String> {
        self.0
            .page(request, cancel)
            .map_err(|error| error.to_string())
    }
}

/// What the worker reads.
pub trait PageSource: Send + Sync + 'static {
    /// Answers one request.
    ///
    /// # Errors
    ///
    /// The reason, in words for the status line.
    fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String>;

    /// A session for the pages of one job. The default asks [`page`] for
    /// each; the store keeps its catalog and segment open until the session
    /// is dropped, instead of opening them for every step of a scan (#663).
    ///
    /// [`page`]: PageSource::page
    fn session(&self) -> Box<dyn PageSession + '_> {
        Box::new(EachAlone(self))
    }

    /// The newest and the oldest event id (never by counting rows): sealed
    /// segments from the catalog, the open one from its file. `None` for a
    /// log that has no row.
    ///
    /// # Errors
    ///
    /// The reason, in words.
    fn extent(&self) -> Result<Option<Extent>, String>;

    /// The newest event id, for the live tail of a filtered view (#656).
    ///
    /// # Errors
    ///
    /// The reason, in words.
    fn newest_id(&self) -> Result<Option<i64>, String> {
        self.extent()
            .map(|extent| extent.map(|extent| extent.newest))
    }

    /// Counts the rows the filter hides (`filter.hide`) that pass the rest
    /// of it, going on from `progress`. Returns `false` when `stop` said so
    /// before the count was complete: the next call goes on from there
    /// (#658).
    ///
    /// # Errors
    ///
    /// The reason, in words.
    fn hidden(
        &self,
        filter: &Filter,
        progress: &mut HiddenCount,
        stop: Stop,
    ) -> Result<bool, String>;
}

/// The segments of a data directory.
#[derive(Debug)]
pub struct StoreSource {
    reader: Reader,
    catalog: PathBuf,
}

impl StoreSource {
    /// A source over the segments in `dir` (where `catalog.db` lives).
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            reader: Reader::new(dir),
            catalog: dir.join("catalog.db"),
        }
    }

    /// Whether any engine ever wrote here. Without a catalog there is
    /// nothing to read, and opening one for reading would create it.
    fn exists(&self) -> bool {
        self.catalog.is_file()
    }
}

impl PageSource for StoreSource {
    fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String> {
        if !self.exists() {
            return Ok(Page {
                generation: request.generation,
                ..Page::default()
            });
        }
        self.reader
            .page(request, cancel)
            .map_err(|error| error.to_string())
    }

    fn session(&self) -> Box<dyn PageSession + '_> {
        if self.exists() {
            Box::new(StoreSession(self.reader.pages()))
        } else {
            Box::new(EachAlone(self))
        }
    }

    fn extent(&self) -> Result<Option<Extent>, String> {
        if !self.exists() {
            return Ok(None);
        }
        let extent = self.reader.extent().map_err(|error| error.to_string())?;
        Ok(extent.map(|(oldest, newest)| Extent { newest, oldest }))
    }

    fn hidden(
        &self,
        filter: &Filter,
        progress: &mut HiddenCount,
        stop: Stop,
    ) -> Result<bool, String> {
        if !self.exists() {
            return Ok(true);
        }
        self.reader
            .hidden_until(filter, progress, move || stop())
            .map_err(|error| error.to_string())
    }
}

#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(not(test), doc(hidden))]
pub mod fake {
    //! An in-memory log with the reader's keyset semantics, for the tests and
    //! for the allocation budget test (`tests/alloc_viewer.rs`), which is a
    //! separate binary and so needs it public under the `test-support`
    //! feature.

    use std::sync::{Arc, Mutex, PoisonError};
    use std::thread::ThreadId;
    use std::time::{Duration, Instant};

    use peekbuddy_core::event::{Kind, Source};
    use peekbuddy_core::query::{CancelFlag, Direction, Filter, Page, PageRequest, Row};

    use super::{HiddenCount, PageSource, Stop};
    use crate::timeline::Extent;

    /// A log with the ids `first..=last`.
    #[derive(Debug)]
    pub struct FakeLog {
        state: Mutex<State>,
    }

    #[derive(Debug)]
    struct State {
        first: i64,
        last: i64,
        /// At most this many rows per call, with a `resume` cursor, like a
        /// scan that ends at its time budget.
        step: Option<usize>,
        /// The threads that asked.
        threads: Vec<ThreadId>,
        calls: usize,
        extents: usize,
        /// How often the newest id was asked for.
        heads: usize,
        hidden: u64,
        /// How long a count takes, asking its stop every millisecond.
        hidden_takes: Duration,
        /// `page` and `hidden`, in the order they were asked.
        order: Vec<&'static str>,
        /// Which ids pass the filter; every id when unset.
        matching: Option<fn(i64) -> bool>,
        /// The ids each page call walked.
        scans: Vec<u64>,
        /// How long each page call takes.
        page_takes: Duration,
        /// Rows per file: `1` gives every row its own path.
        burst: i64,
        /// Changes every row after it was made (names, attributes).
        shape: Option<fn(&mut Row)>,
    }

    impl FakeLog {
        /// A log of `rows` rows with the ids `1..=rows`.
        #[must_use]
        pub fn new(rows: i64) -> Arc<Self> {
            Arc::new(Self {
                state: Mutex::new(State {
                    first: 1,
                    last: rows,
                    step: None,
                    threads: Vec::new(),
                    calls: 0,
                    extents: 0,
                    heads: 0,
                    hidden: 0,
                    hidden_takes: Duration::ZERO,
                    order: Vec::new(),
                    matching: None,
                    scans: Vec::new(),
                    page_takes: Duration::ZERO,
                    burst: 1,
                    shape: None,
                }),
            })
        }

        fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
            f(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
        }

        /// Appends `by` rows at the newest end.
        pub fn grow(&self, by: i64) {
            self.with(|s| s.last += by);
        }

        /// Answers at most `rows` rows per call, with a resume cursor.
        pub fn step(&self, rows: usize) {
            self.with(|s| s.step = Some(rows));
        }

        /// Makes `rows` consecutive ids share one path, so that a few
        /// milliseconds of changes to one file fold into a group.
        pub fn bursts(&self, rows: i64) {
            self.with(|s| s.burst = rows.max(1));
        }

        /// Lets `shape` change every row before it is served, for the tests
        /// that need a spoofed name or a cloud placeholder.
        pub fn shape_rows(&self, shape: fn(&mut Row)) {
            self.with(|s| s.shape = Some(shape));
        }

        /// What the log says the filter hides.
        pub fn set_hidden(&self, hidden: u64) {
            self.with(|s| s.hidden = hidden);
        }

        /// Makes every count take `takes`, like a count over a large log.
        pub fn slow_hidden(&self, takes: Duration) {
            self.with(|s| s.hidden_takes = takes);
        }

        /// `"page"` and `"hidden"`, in the order they were asked.
        pub fn order(&self) -> Vec<&'static str> {
            self.with(|s| s.order.clone())
        }

        /// Lets only the ids `keep` accepts pass, whatever the filter: a
        /// filter that matches rarely or never.
        pub fn match_only(&self, keep: fn(i64) -> bool) {
            self.with(|s| s.matching = Some(keep));
        }

        /// The ids each page call walked, in call order.
        pub fn scans(&self) -> Vec<u64> {
            self.with(|s| s.scans.clone())
        }

        /// Makes every page call take `takes`, like a slow scan step.
        pub fn slow_pages(&self, takes: Duration) {
            self.with(|s| s.page_takes = takes);
        }

        /// The threads that asked for pages.
        pub fn threads(&self) -> Vec<ThreadId> {
            self.with(|s| s.threads.clone())
        }

        /// How often the newest id was asked for.
        pub fn heads(&self) -> usize {
            self.with(|s| s.heads)
        }

        /// How many page requests were answered.
        pub fn calls(&self) -> usize {
            self.with(|s| s.calls)
        }

        /// How many times the extent was read.
        pub fn extents(&self) -> usize {
            self.with(|s| s.extents)
        }

        /// The row with the id `id`.
        #[must_use]
        pub fn row(id: i64) -> Row {
            Self::row_in(id, 1)
        }

        fn made(state: &State, id: i64) -> Row {
            let mut row = Self::row_in(id, state.burst);
            if let Some(shape) = state.shape {
                shape(&mut row);
            }
            row
        }

        fn row_in(id: i64, burst: i64) -> Row {
            Row {
                id,
                ts: 134_374_896_000_000_000 + u64::try_from(id).unwrap_or(0) * 10_000,
                kind: Kind::Modified,
                source: Source::Rdcw,
                raw_mask: 3,
                is_dir: false,
                size: Some(100),
                attrs: None,
                reparse_tag: 0,
                file_id: 0,
                name: Vec::new(),
                path: format!(r"C:\w\f{}.txt", id / burst)
                    .encode_utf16()
                    .collect(),
                old_path: Vec::new(),
                root: Vec::new(),
                flags: 0,
            }
        }
    }

    impl PageSource for FakeLog {
        fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String> {
            let takes = self.with(|s| s.page_takes);
            if !takes.is_zero() {
                std::thread::sleep(takes);
            }
            self.with(|s| {
                s.threads.push(std::thread::current().id());
                s.calls += 1;
                s.order.push("page");
                if cancel.is_cancelled() {
                    return Ok(Page {
                        generation: request.generation,
                        cancelled: true,
                        ..Page::default()
                    });
                }
                // A step ends after `step` ids, matching or not, like a
                // scan at its time budget.
                let step = s.step.unwrap_or(usize::MAX);
                let keep = s.matching.unwrap_or(|_| true);
                let mut rows = Vec::new();
                let mut walked = 0_usize;
                let mut resume = None;
                let more;
                match request.direction {
                    Direction::Older => {
                        let mut id = request.cursor.map_or(s.last, |c| (c - 1).min(s.last));
                        while id >= s.first && rows.len() < request.limit && walked < step {
                            if keep(id) {
                                rows.push(Self::made(s, id));
                            }
                            walked += 1;
                            id -= 1;
                        }
                        more = id >= s.first;
                        if more && s.step.is_some() {
                            resume = Some(id + 1);
                        }
                    }
                    Direction::Newer => {
                        let mut id = request.cursor.map_or(s.first, |c| c + 1).max(s.first);
                        while id <= s.last && rows.len() < request.limit && walked < step {
                            if keep(id) {
                                rows.push(Self::made(s, id));
                            }
                            walked += 1;
                            id += 1;
                        }
                        more = id <= s.last;
                        if more && s.step.is_some() {
                            resume = Some(id - 1);
                        }
                        rows.reverse();
                    }
                }
                let scanned = u64::try_from(walked).unwrap_or(0);
                s.scans.push(scanned);
                Ok(Page {
                    generation: request.generation,
                    scanned,
                    rows,
                    more,
                    resume,
                    ..Page::default()
                })
            })
        }

        fn newest_id(&self) -> Result<Option<i64>, String> {
            // Not counted in `extents`: the tests count the view's reads.
            self.with(|s| {
                s.heads += 1;
                Ok((s.last >= s.first).then_some(s.last))
            })
        }

        fn extent(&self) -> Result<Option<Extent>, String> {
            self.with(|s| {
                s.extents += 1;
                Ok((s.last >= s.first).then_some(Extent {
                    newest: s.last,
                    oldest: s.first,
                }))
            })
        }

        fn hidden(
            &self,
            _: &Filter,
            progress: &mut HiddenCount,
            stop: Stop,
        ) -> Result<bool, String> {
            let (hidden, takes) = self.with(|s| {
                s.order.push("hidden");
                (s.hidden, s.hidden_takes)
            });
            let until = Instant::now() + takes;
            loop {
                if stop() {
                    return Ok(false);
                }
                if Instant::now() >= until {
                    break;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            progress.add("fake", hidden);
            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use peekbuddy_core::query::{CancelFlag, Filter, PageRequest};

    use super::{PageSource, StoreSource};

    fn missing() -> PathBuf {
        std::env::temp_dir().join(format!("pb-viewer-missing-{}", std::process::id()))
    }

    #[test]
    fn a_directory_without_a_catalog_is_an_empty_log_and_stays_that_way() {
        let dir = missing();
        let source = StoreSource::new(&dir);
        assert_eq!(source.extent().unwrap(), None);
        let page = source
            .page(
                &PageRequest::newest(4, Filter::default()),
                &CancelFlag::new(),
            )
            .unwrap();
        assert!(page.rows.is_empty() && !page.more);
        assert_eq!(page.generation, 4);
        let mut progress = super::HiddenCount::default();
        assert!(
            source
                .hidden(
                    &Filter::default_view(),
                    &mut progress,
                    std::sync::Arc::new(|| false)
                )
                .unwrap()
        );
        assert_eq!(progress.total(), 0);
        let mut session = source.session();
        let page = session
            .page(
                &PageRequest::newest(5, Filter::default()),
                &CancelFlag::new(),
            )
            .unwrap();
        assert_eq!(page.rows, []);
        drop(session);
        // Reading did not create anything.
        assert!(!dir.exists());
    }
}
