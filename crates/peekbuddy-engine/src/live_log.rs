//! The live rows of the event store, read back for the reconcile walk (#290).
//!
//! A walk after a gap asks which entries the live stream logged as created or
//! renamed to since the last finished walk, and looks whether they are still
//! there. Entries that are gone were created and deleted inside the gap: the
//! snapshot never knew them and the disk no longer has them, so only the log
//! can tell. Nothing here is on the capture path: it runs on the reconcile
//! thread and reads the segments through the same read API as the viewer.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use peekbuddy_core::event::Kind;
use peekbuddy_core::filter::KindSet;
use peekbuddy_core::query::{CancelFlag, Direction, Filter, Page, PageRequest, Row};
use peekbuddy_core::reconcile::{LiveLog, LiveRow, LogUnread};
use peekbuddy_store::read::Reader;

use crate::reconciler::RootSpec;

/// Rows per page; a page is read in one go.
const PAGE: usize = 5_000;
/// How many finished walks are looked at to find one that was not cancelled.
const WALKS_LOOKED_AT: usize = 16;
/// How long before the start of a walk its live rows are still read: 10 s in
/// FILETIME ticks. The row that starts a walk is written some hundreds of
/// milliseconds after the walk began (it queues behind the live rows), so
/// rows with a lower id can describe entries that were made after the walk had
/// listed their directory.
const START_SLACK: u64 = 100_000_000;
/// How often a page is read before the lookup gives up, and the pause between
/// two attempts: a segment can be busy for a moment.
const READ_ATTEMPTS: u32 = 5;
const READ_PAUSE: std::time::Duration = std::time::Duration::from_millis(200);

/// The live rows of the segments in one data directory.
#[derive(Debug)]
pub struct StoreLiveLog {
    reader: Reader,
    segments: PathBuf,
    roots: Mutex<Vec<(u16, Vec<u16>)>>,
}

impl StoreLiveLog {
    /// A live log over the segments in `segments`, for the roots of `specs`.
    #[must_use]
    pub fn new(segments: &Path, specs: &[RootSpec]) -> Self {
        Self {
            reader: Reader::new(segments),
            segments: segments.to_path_buf(),
            roots: Mutex::new(
                specs
                    .iter()
                    .map(|spec| (spec.root.0, spec.path.clone()))
                    .collect(),
            ),
        }
    }

    /// Adds the root of a watch armed while the engine runs.
    pub fn add_root(&self, spec: &RootSpec) {
        let mut roots = self
            .roots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        roots.retain(|(index, _)| *index != spec.root.0);
        roots.push((spec.root.0, spec.path.clone()));
    }

    /// One page of the log. A segment that cannot be opened is an error here
    /// as long as its file is there: only retention may take rows away.
    fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, LogUnread> {
        retried(|| {
            let page = self
                .reader
                .page(request, cancel)
                .map_err(|error| error.to_string())?;
            match page
                .retired
                .iter()
                .find(|file| self.segments.join(file).exists())
            {
                Some(file) => Err(format!("{file} cannot be opened")),
                None => Ok(page),
            }
        })
    }

    /// The newest row of `kinds` older than `before` (the newest of all for
    /// `None`) that `accept` takes.
    ///
    /// A scan that stops at its step limit says where to go on: after a burst
    /// of rows since the last walk, the row looked for is far back.
    fn newest_row(
        &self,
        root: &[u16],
        kinds: &[Kind],
        before: Option<i64>,
        accept: impl Fn(&Row) -> bool,
        cancel: &CancelFlag,
    ) -> Result<Option<Row>, LogUnread> {
        let filter = Filter {
            kinds: Some(KindSet::of(kinds)),
            root: Some(root.to_vec()),
            ..Filter::default()
        };
        let mut cursor = before;
        loop {
            let request = PageRequest {
                generation: 0,
                filter: filter.clone(),
                cursor,
                direction: Direction::Older,
                limit: WALKS_LOOKED_AT,
            };
            let page = self.page(&request, cancel)?;
            if let Some(row) = page.rows.iter().find(|row| accept(row)) {
                return Ok(Some(row.clone()));
            }
            cursor = match page.resume {
                Some(resume) => Some(resume),
                None if page.more => page.oldest_id(),
                None => return Ok(None),
            };
        }
    }

    /// The id from which the live rows are read: the newest row older than
    /// the start of the newest walk that was not cancelled (by the time of its
    /// start row, less [`START_SLACK`]), or 0 for a baseline, which has no
    /// start row.
    ///
    /// The snapshot is as of the listing of the walk, not of its end: an entry
    /// a live row created while the walk ran may be in no snapshot, and a row
    /// that ends the walk would leave it out of the lookup. The id of the
    /// start row is no bound either: it is written after live rows of events
    /// that came later than the start of the walk. A baseline can run for
    /// minutes on a large tree, so every row of the root counts.
    fn last_finished_walk(
        &self,
        root: &[u16],
        cancel: &CancelFlag,
    ) -> Result<Option<i64>, LogUnread> {
        // `raw_mask` 1 on a finish row: the walk was cancelled and rolled
        // back, so the snapshot is older than that row.
        let Some(end) = self.newest_row(
            root,
            &[Kind::ReconcileFinished, Kind::BaselineEstablished],
            None,
            |row| !(row.kind == Kind::ReconcileFinished && row.raw_mask == 1),
            cancel,
        )?
        else {
            return Ok(None);
        };
        if end.kind != Kind::ReconcileFinished {
            return Ok(Some(0));
        }
        // Walks of a root do not overlap: the newest start before the finish
        // is its own.
        let start = self.newest_row(
            root,
            &[Kind::ReconcileStarted],
            Some(end.id),
            |_| true,
            cancel,
        )?;
        let from = start.unwrap_or(end);
        let before = retried(|| {
            self.reader
                .id_before(from.ts.saturating_sub(START_SLACK))
                .map_err(|error| error.to_string())
        })?;
        Ok(Some(before.min(from.id)))
    }
}

/// Reads until it works, [`READ_ATTEMPTS`] times at most; the last error goes
/// to the engine log.
fn retried<T>(mut read: impl FnMut() -> Result<T, String>) -> Result<T, LogUnread> {
    let mut attempt = 1;
    loop {
        match read() {
            Ok(value) => return Ok(value),
            Err(_) if attempt < READ_ATTEMPTS => std::thread::sleep(READ_PAUSE),
            Err(error) => {
                crate::instrument::log(&format!(
                    "reconcile: the log could not be read back: {error}"
                ));
                return Err(LogUnread);
            }
        }
        attempt += 1;
    }
}

/// `path` below `root` (both without a `\\?\` prefix), or `None` when it is
/// not below it. Case is ignored, as the file system does.
fn relative<'a>(path: &'a [u16], root: &[u16]) -> Option<&'a [u16]> {
    let (head, rest) = (path.get(..root.len())?, path.get(root.len()..)?);
    let same = head.len() == root.len()
        && head.iter().zip(root).all(|(a, b)| {
            char::from_u32(u32::from(*a)).map(|c| c.to_ascii_lowercase())
                == char::from_u32(u32::from(*b)).map(|c| c.to_ascii_lowercase())
        });
    if !same {
        return None;
    }
    match rest.split_first() {
        Some((separator, below)) if *separator == u16::from(b'\\') && !below.is_empty() => {
            Some(below)
        }
        _ => None,
    }
}

/// The root path without the `\\?\` of a long path.
fn plain(root: &[u16]) -> &[u16] {
    let prefix: Vec<u16> = r"\\?\".encode_utf16().collect();
    root.strip_prefix(prefix.as_slice()).unwrap_or(root)
}

impl LiveLog for StoreLiveLog {
    fn since_last_walk(
        &self,
        root: u16,
        each: &mut dyn FnMut(&[u16], LiveRow) -> bool,
    ) -> Result<(), LogUnread> {
        let Some(root_path) = self
            .roots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .find(|(index, _)| *index == root)
            .map(|(_, path)| path.clone())
        else {
            return Ok(());
        };
        let root_path = &root_path;
        let cancel = CancelFlag::new();
        let Some(after) = self.last_finished_walk(root_path, &cancel)? else {
            return Ok(());
        };
        let top = plain(root_path);
        let filter = Filter {
            // The rows of a walk that was cancelled count too: they logged
            // entries whose snapshot was rolled back.
            kinds: Some(KindSet::of(&[
                Kind::Created,
                Kind::RenamedTo,
                Kind::ReconciledCreated,
                Kind::ReconciledRenamed,
                // Their ends, so the walk does not report them again (#675).
                Kind::Deleted,
                Kind::RenamedFrom,
                Kind::ReconciledDeleted,
            ])),
            root: Some(root_path.clone()),
            ..Filter::default()
        };
        let mut cursor = Some(after);
        loop {
            let request = PageRequest {
                generation: 0,
                filter: filter.clone(),
                cursor,
                direction: Direction::Newer,
                limit: PAGE,
            };
            let page = self.page(&request, &cancel)?;
            // A page is newest first; the walk wants oldest first.
            for row in page.rows.iter().rev() {
                let live = match row.kind {
                    Kind::Deleted | Kind::RenamedFrom | Kind::ReconciledDeleted => LiveRow::Gone,
                    _ => LiveRow::Created,
                };
                if let Some(below) = relative(&row.path, top)
                    && !each(below, live)
                {
                    return Ok(());
                }
            }
            if let Some(resume) = page.resume {
                cursor = Some(resume);
                continue;
            }
            cursor = page.newest_id();
            if !page.more || cursor.is_none() {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
    use peekbuddy_core::reconcile::{LiveLog, LiveRow, LogUnread};
    use peekbuddy_store::batch::Batch;
    use peekbuddy_store::retention::{Caps, NoViewer};
    use peekbuddy_store::segment::{DayFn, DayKey, Rotation};
    use peekbuddy_store::writer::{RootInfo, SegmentsConfig, VolInfo, Writer};

    use super::{PAGE, START_SLACK, StoreLiveLog, plain, relative};
    use crate::reconciler::RootSpec;

    fn w(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn a_path_below_the_root_is_made_relative_whatever_its_case() {
        let root = w(r"C:\Demo\Projects");
        assert_eq!(
            relative(&w(r"c:\demo\projects\a\b.txt"), &root),
            Some(w(r"a\b.txt").as_slice())
        );
    }

    #[test]
    fn the_root_itself_a_sibling_and_a_longer_name_are_not_below_it() {
        let root = w(r"C:\Demo\Projects");
        assert_eq!(relative(&w(r"C:\Demo\Projects"), &root), None);
        assert_eq!(relative(&w(r"C:\Demo\Projects\"), &root), None);
        assert_eq!(relative(&w(r"C:\Demo\Projects2\a"), &root), None);
        assert_eq!(relative(&w(r"C:\Demo\Other\a"), &root), None);
        assert_eq!(relative(&w(r"C:\Demo"), &root), None);
        // As long as the root, with another name.
        assert_eq!(relative(&w(r"C:\Demo\Projeqts\a"), &root), None);
    }

    #[test]
    fn the_long_prefix_comes_off_a_root_path() {
        assert_eq!(plain(&w(r"\\?\C:\x")), w(r"C:\x").as_slice());
        assert_eq!(plain(&w(r"C:\x")), w(r"C:\x").as_slice());
    }

    const ROOT_A: &str = r"\\?\C:\Watched";
    const ROOT_B: &str = r"\\?\C:\Watched\Inner";

    struct Dir(PathBuf);

    impl Dir {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("pb-livelog-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn event(ts: u64, root: u16, kind: Kind, raw_mask: u32) -> Event {
        Event {
            ts,
            qpc: ts,
            src_ts: 0,
            source: Source::Rdcw,
            kind,
            raw_mask,
            source_info: 0,
            is_dir: false,
            size: 1,
            attrs: 0x20,
            reparse_tag: 0,
            file_id: u128::from(ts),
            parent_file_id: 5,
            usn: 0,
            vol: VolIdx(0),
            root: RootIdx(root),
            name: NameRef::EMPTY,
            name_kind: NameKind::Long,
            flags: Flags::NONE,
        }
    }

    /// A store with the two roots and the rows of `rows`, in order, each a
    /// further 20 s apart (twice the slack before the start of a walk):
    /// `(root, kind, raw_mask, name below the root)`.
    fn store(dir: &Dir, rows: &[(u16, Kind, u32, &str)]) -> StoreLiveLog {
        let timed: Vec<(u64, u16, Kind, u32, &str)> = rows
            .iter()
            .enumerate()
            .map(|(index, &(root, kind, raw_mask, name))| {
                (
                    (index as u64 + 1) * 2 * START_SLACK,
                    root,
                    kind,
                    raw_mask,
                    name,
                )
            })
            .collect();
        store_at(dir, &timed)
    }

    /// As [`store`], each row with its own time (FILETIME ticks).
    fn store_at(dir: &Dir, rows: &[(u64, u16, Kind, u32, &str)]) -> StoreLiveLog {
        let day_of: DayFn = Arc::new(|_| DayKey {
            year: 2026,
            month: 11,
            day: 18,
        });
        let config = SegmentsConfig {
            rotation: Rotation {
                dir: dir.0.clone(),
                day_of,
                size_cap: u64::MAX,
            },
            caps: Caps::default(),
            retire: Arc::new(NoViewer),
        };
        let (mut writer, _) = Writer::open_segments(config, 1).unwrap();
        for (idx, path) in [(0, ROOT_A), (1, ROOT_B)] {
            writer
                .register_root(&RootInfo {
                    idx: RootIdx(idx),
                    vol: VolInfo {
                        guid: String::from("vol-1"),
                        serial: 1,
                        letter: Some(String::from("C:")),
                        journal_id: None,
                    },
                    path: w(path),
                    recursive: true,
                })
                .unwrap();
        }
        for group in rows.chunks(200) {
            let mut batch = Batch::with_capacity(201, 1 << 16);
            for (ts, root, kind, raw_mask, name) in group {
                batch
                    .push(event(*ts, *root, *kind, *raw_mask), &w(name))
                    .unwrap();
            }
            writer.write(&[batch], &[]).unwrap();
        }
        writer.wait_background();
        let specs: Vec<RootSpec> = [(0, ROOT_A), (1, ROOT_B)]
            .iter()
            .map(|(idx, path)| RootSpec {
                root: RootIdx(*idx),
                vol: VolIdx(0),
                path: w(path),
                depth: peekbuddy_core::reconcile::Depth::Tree,
            })
            .collect();
        StoreLiveLog::new(&dir.0, &specs)
    }

    fn created(log: &StoreLiveLog, root: u16) -> Vec<String> {
        let mut names = Vec::new();
        log.since_last_walk(root, &mut |below, row| {
            if row == LiveRow::Created {
                names.push(String::from_utf16_lossy(below));
            }
            true
        })
        .unwrap();
        names
    }

    #[test]
    fn the_lookup_starts_at_the_newest_walk_that_was_not_cancelled_of_its_own_root() {
        use Kind::{Created, Modified, ReconcileFinished as Done, ReconcileStarted as Start};
        let dir = Dir::new("walks");
        let mut rows = vec![
            (0, Created, 1, "before"),
            (0, Start, 1, ""),
            (0, Created, 1, "inwalk"),
            (0, Modified, 1, "touched"),
            (0, Done, 0, ""),
            (0, Created, 1, "after"),
            // A walk of the other root, which lies inside the first and is
            // newer than everything of the first.
            (1, Start, 1, ""),
            (1, Created, 1, "other-only"),
            (1, Done, 0, ""),
            // A cancelled walk of the first root does not move the start.
            (0, Start, 1, ""),
            (0, Created, 1, "cancelled"),
        ];
        // Enough cancelled finishes to push the good one past the first page.
        rows.extend((0..40).map(|_| (0, Done, 1, "")));
        let log = store(&dir, &rows);
        assert_eq!(created(&log, 0), ["inwalk", "after", "cancelled"]);
        assert_eq!(created(&log, 1), ["other-only"]);
    }

    #[test]
    fn a_baseline_counts_every_row_of_its_root() {
        use Kind::{BaselineEstablished as Base, Created};
        let dir = Dir::new("baseline");
        let log = store(
            &dir,
            &[
                (0, Created, 1, "early"),
                (0, Base, 1, ""),
                (0, Created, 1, "late"),
                (1, Created, 1, "other"),
            ],
        );
        assert_eq!(created(&log, 0), ["early", "late"]);
    }

    #[test]
    fn a_root_without_a_walk_or_an_unknown_root_gives_nothing() {
        let dir = Dir::new("none");
        let log = store(&dir, &[(0, Kind::Created, 1, "a")]);
        assert_eq!(created(&log, 0), Vec::<String>::new());
        assert_eq!(created(&log, 7), Vec::<String>::new());
    }

    #[test]
    fn a_root_added_later_is_looked_up_like_the_others() {
        use Kind::{BaselineEstablished as Base, Created};
        let dir = Dir::new("added");
        let _all = store(&dir, &[(1, Base, 1, ""), (1, Created, 1, "late")]);
        let spec = |idx: u16, path: &str| RootSpec {
            root: RootIdx(idx),
            vol: VolIdx(0),
            path: w(path),
            depth: peekbuddy_core::reconcile::Depth::Tree,
        };
        let log = StoreLiveLog::new(&dir.0, &[spec(0, ROOT_A)]);
        assert_eq!(created(&log, 1), Vec::<String>::new());
        log.add_root(&spec(1, ROOT_B));
        assert_eq!(created(&log, 1), ["late"]);
    }

    #[test]
    fn only_cancelled_walks_give_nothing_to_look_from() {
        use Kind::{Created, ReconcileFinished as Done};
        let dir = Dir::new("cancelled");
        let log = store(&dir, &[(0, Created, 1, "a"), (0, Done, 1, "")]);
        assert_eq!(created(&log, 0), Vec::<String>::new());
    }

    #[test]
    fn a_callback_that_says_stop_ends_the_lookup() {
        use Kind::Created;
        let dir = Dir::new("stop");
        let log = store(
            &dir,
            &[
                (0, Kind::BaselineEstablished, 1, ""),
                (0, Created, 1, "a"),
                (0, Created, 1, "b"),
                (0, Created, 1, "c"),
            ],
        );
        let mut seen = Vec::new();
        log.since_last_walk(0, &mut |below, _| {
            seen.push(String::from_utf16_lossy(below));
            seen.len() < 2
        })
        .unwrap();
        assert_eq!(seen, ["a", "b"]);
    }

    #[test]
    fn a_log_that_cannot_be_read_is_not_an_empty_one() {
        use Kind::Created;
        let dir = Dir::new("unread");
        let log = store(
            &dir,
            &[(0, Kind::BaselineEstablished, 1, ""), (0, Created, 1, "a")],
        );
        let read = || log.since_last_walk(0, &mut |_, _| true);
        let catalog = dir.0.join("catalog.db");
        let away = dir.0.join("away");
        // A directory of that name cannot be opened, and is still there.
        std::fs::rename(&catalog, &away).unwrap();
        std::fs::create_dir(&catalog).unwrap();
        assert_eq!(read(), Err(LogUnread));
        std::fs::remove_dir(&catalog).unwrap();
        std::fs::rename(&away, &catalog).unwrap();
        assert_eq!(read(), Ok(()));
        let segment = std::fs::read_dir(&dir.0)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path != &catalog && path.extension().is_some_and(|e| e == "db"))
            .unwrap();
        std::fs::rename(&segment, &away).unwrap();
        std::fs::create_dir(&segment).unwrap();
        assert_eq!(read(), Err(LogUnread));
        // Retention took it: there is nothing left to read.
        std::fs::remove_dir(&segment).unwrap();
        assert_eq!(read(), Ok(()));
    }

    #[test]
    fn more_rows_than_a_page_are_all_looked_at_oldest_first() {
        let dir = Dir::new("pages");
        let names: Vec<String> = (0..PAGE * 6).map(|index| format!("f{index}")).collect();
        let mut rows: Vec<(u16, Kind, u32, &str)> = vec![(0, Kind::BaselineEstablished, 1, "")];
        rows.extend(
            names
                .iter()
                .map(|name| (0, Kind::Created, 1, name.as_str())),
        );
        let log = store(&dir, &rows);
        let found = created(&log, 0);
        assert_eq!(found.len(), names.len());
        assert!(found == names, "the rows came back in another order");
    }

    #[test]
    fn a_row_logged_before_the_start_row_of_a_walk_but_after_its_start_counts() {
        use Kind::ReconcileStarted as Start;
        use Kind::{BaselineEstablished as Base, Created, ReconcileFinished as Done};
        let dir = Dir::new("late-start");
        let second = 10_000_000;
        let log = store_at(
            &dir,
            &[
                (1_000 * second, 0, Base, 1, ""),
                (1_900 * second, 0, Created, 1, "well-before"),
                // The walk started at 2,000 s; its row is written after the
                // row of an event that came a moment later.
                (2_001 * second, 0, Created, 1, "made-after-the-start"),
                (2_000 * second, 0, Start, 1, ""),
                (2_050 * second, 0, Done, 0, ""),
                (2_100 * second, 0, Created, 1, "after"),
            ],
        );
        assert_eq!(created(&log, 0), ["made-after-the-start", "after"]);
    }
}
