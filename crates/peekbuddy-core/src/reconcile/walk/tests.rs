#![expect(
    clippy::indexing_slicing,
    reason = "tests index small fixed vectors they just built"
)]

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use proptest::prelude::*;

use super::*;
use crate::reconcile::memory::{MemorySnapshot, MemoryTree, Rows};

fn u(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn path_text(path: &[u16]) -> String {
    String::from_utf16_lossy(path)
}

const DIR: u32 = 0x10;
const ARCHIVE: u32 = 0x20;
const REPARSE_DIR: u32 = 0x410;

fn file(id: u128, size: u64, write: i64, change: i64) -> Meta {
    Meta {
        file_id: id,
        attributes: ARCHIVE,
        reparse_tag: 0,
        size,
        write_time: write,
        change_time: change,
    }
}

fn dir(id: u128) -> Meta {
    Meta {
        file_id: id,
        attributes: DIR,
        ..Meta::default()
    }
}

fn tree(entries: &[(&str, Meta)]) -> MemoryTree {
    let mut tree = MemoryTree::new();
    for (path, meta) in entries {
        tree.set(&u(path), *meta);
    }
    tree
}

fn clock() -> (u64, u64) {
    (1, 1)
}

fn reconcile(
    tree: &mut MemoryTree,
    snapshot: &mut MemorySnapshot,
    reason: Option<GapReason>,
) -> (Summary, Rows) {
    reconcile_to(Depth::Tree, tree, snapshot, reason)
}

fn reconcile_to(
    depth: Depth,
    tree: &mut MemoryTree,
    snapshot: &mut MemorySnapshot,
    reason: Option<GapReason>,
) -> (Summary, Rows) {
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth,
        reason,
        cancel: &cancel,
        clock,
        live: None,
        live_required: true,
    };
    let mut rows = Rows::new();
    let summary = run(&cfg, tree, snapshot, &mut rows).unwrap();
    (summary, rows)
}

fn kinds(rows: &Rows) -> Vec<Kind> {
    rows.rows.iter().map(|(kind, ..)| *kind).collect()
}

fn baselined(entries: &[(&str, Meta)]) -> (MemoryTree, MemorySnapshot) {
    let mut tree = tree(entries);
    let mut snapshot = MemorySnapshot::new();
    let (summary, _) = reconcile(&mut tree, &mut snapshot, None);
    assert!(summary.baseline);
    (tree, snapshot)
}

#[test]
fn the_first_walk_writes_the_snapshot_and_one_baseline_row() {
    let mut t = tree(&[
        ("a", dir(1)),
        ("a\\x.txt", file(2, 1, 1, 1)),
        ("b.txt", file(3, 1, 1, 1)),
    ]);
    let mut snapshot = MemorySnapshot::new();
    let (summary, rows) = reconcile(&mut t, &mut snapshot, None);
    assert_eq!(kinds(&rows), [Kind::BaselineEstablished]);
    let row = &rows.rows[0].2;
    assert_eq!((row.size, row.file_id), (2, 1), "files, dirs");
    assert_eq!((summary.files, summary.dirs, summary.changed), (2, 1, 0));
    assert_eq!(snapshot.paths(1), *t.entries());
}

#[test]
#[cfg_attr(miri, ignore = "100k entries are too slow for Miri")]
fn a_baseline_of_a_100k_entry_tree_is_one_row() {
    let mut t = MemoryTree::new();
    for d in 0..1000_u128 {
        t.set(&u(&format!("d{d}")), dir(d + 1));
        for f in 0..99_u128 {
            t.set(
                &u(&format!("d{d}\\f{f}")),
                file(10_000 + d * 100 + f, 1, 1, 1),
            );
        }
    }
    assert_eq!(t.entries().len(), 99_000 + 1000);
    let mut snapshot = MemorySnapshot::new();
    let (summary, rows) = reconcile(&mut t, &mut snapshot, None);
    assert_eq!(kinds(&rows), [Kind::BaselineEstablished]);
    assert_eq!(summary.scanned, 100_000);
    assert_eq!(snapshot.len(), 100_000);
}

#[test]
fn an_unchanged_tree_gives_only_the_state_rows() {
    let (mut t, mut snapshot) = baselined(&[("a", dir(1)), ("a\\x", file(2, 1, 1, 1))]);
    let (summary, rows) = reconcile(&mut t, &mut snapshot, Some(GapReason::BufferOverflow));
    assert_eq!(
        kinds(&rows),
        [Kind::ReconcileStarted, Kind::ReconcileFinished]
    );
    // The gap that asked for it is in the started row (tag + 1).
    assert_eq!(rows.rows[0].2.raw_mask, 1);
    assert_eq!((rows.rows[1].2.size, summary.changed), (2, 0));
}

#[test]
fn every_difference_case_gives_exactly_its_rows() {
    // create
    let (mut t, mut s) = baselined(&[("a.txt", file(1, 1, 1, 1))]);
    t.set(&u("new.txt"), file(2, 1, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledCreated, String::from("new.txt"))]
    );

    // delete
    let (mut t, mut s) = baselined(&[("a.txt", file(1, 1, 1, 1)), ("b.txt", file(2, 1, 1, 1))]);
    t.unset(&u("b.txt"));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledDeleted, String::from("b.txt"))]
    );

    // modify by size, by write time, attribute-only via change time
    for changed in [
        file(1, 2, 1, 1),
        file(1, 1, 2, 1),
        file(1, 1, 1, 2),
        Meta {
            attributes: ARCHIVE | 0x1,
            ..file(1, 1, 1, 1)
        },
    ] {
        let (mut t, mut s) = baselined(&[("a.txt", file(1, 1, 1, 1))]);
        t.set(&u("a.txt"), changed);
        let (_, rows) = reconcile(&mut t, &mut s, None);
        assert_eq!(
            rows.differences(),
            [(Kind::ReconciledModified, String::from("a.txt"))],
            "{changed:?}"
        );
    }

    // rename in place
    let (mut t, mut s) = baselined(&[("old.txt", file(7, 1, 1, 1))]);
    t.unset(&u("old.txt"));
    t.set(&u("new.txt"), file(7, 1, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledRenamed, String::from("new.txt"))]
    );

    // move across directories by file id
    let (mut t, mut s) = baselined(&[("x", dir(1)), ("y", dir(2)), ("x\\f.txt", file(9, 1, 1, 1))]);
    t.unset(&u("x\\f.txt"));
    t.set(&u("y\\f.txt"), file(9, 1, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledRenamed, String::from("y\\f.txt"))]
    );
    assert_eq!(s.paths(1), *t.entries());
}

#[test]
fn a_directory_replaced_by_a_file_with_the_same_name() {
    let (mut t, mut s) = baselined(&[("thing", dir(1)), ("thing\\inner.txt", file(2, 1, 1, 1))]);
    t.unset(&u("thing\\inner.txt"));
    t.unset(&u("thing"));
    t.set(&u("thing"), file(3, 5, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    let mut got = rows.differences();
    got.sort_by_key(|(_, name)| name.clone());
    assert_eq!(
        got,
        [
            (Kind::ReconciledCreated, String::from("thing")),
            (Kind::ReconciledDeleted, String::from("thing")),
            (Kind::ReconciledDeleted, String::from("thing\\inner.txt")),
        ]
    );
    assert_eq!(s.paths(1), *t.entries());
}

#[test]
fn a_deleted_directory_takes_its_subtree_with_it() {
    let (mut t, mut s) = baselined(&[
        ("d", dir(1)),
        ("d\\e", dir(2)),
        ("d\\e\\f.txt", file(3, 1, 1, 1)),
        ("keep.txt", file(4, 1, 1, 1)),
    ]);
    for path in ["d\\e\\f.txt", "d\\e", "d"] {
        t.unset(&u(path));
    }
    let (_, rows) = reconcile(&mut t, &mut s, None);
    let mut got: Vec<String> = rows
        .differences()
        .into_iter()
        .map(|(kind, name)| {
            assert_eq!(kind, Kind::ReconciledDeleted);
            name
        })
        .collect();
    got.sort();
    assert_eq!(got, ["d", "d\\e", "d\\e\\f.txt"]);
    assert_eq!(s.paths(1), *t.entries());
}

#[test]
fn a_moved_directory_pairs_every_entry_below_it() {
    let (mut t, mut s) = baselined(&[
        ("old", dir(1)),
        ("old\\a.txt", file(2, 1, 1, 1)),
        ("old\\sub", dir(3)),
        ("old\\sub\\b.txt", file(4, 1, 1, 1)),
    ]);
    for path in ["old\\sub\\b.txt", "old\\sub", "old\\a.txt", "old"] {
        t.unset(&u(path));
    }
    t.set(&u("new"), dir(1));
    t.set(&u("new\\a.txt"), file(2, 1, 1, 1));
    t.set(&u("new\\sub"), dir(3));
    t.set(&u("new\\sub\\b.txt"), file(4, 1, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert!(
        rows.differences()
            .iter()
            .all(|(kind, _)| *kind == Kind::ReconciledRenamed),
        "{:?}",
        rows.differences()
    );
    assert_eq!(rows.differences().len(), 4);
    assert_eq!(s.paths(1), *t.entries());
}

#[test]
fn a_reparse_point_is_logged_but_never_traversed() {
    let junction = Meta {
        attributes: REPARSE_DIR,
        reparse_tag: 0xA000_0003,
        ..dir(5)
    };
    let (mut t, mut s) = baselined(&[("real", dir(1))]);
    t.set(&u("link"), junction);
    // What the junction points to would be listed if it were followed.
    t.set(&u("link\\inside.txt"), file(6, 1, 1, 1));
    let listed_before = t.listed;
    let (summary, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledCreated, String::from("link"))]
    );
    assert_eq!(summary.dirs, 2);
    // Only the root and `real` were listed.
    assert_eq!(t.listed - listed_before, 2);
    assert!(!s.paths(1).contains_key(&u("link\\inside.txt")));
}

#[test]
fn a_denied_directory_is_one_row_per_run_and_keeps_its_snapshot() {
    let (mut t, mut s) = baselined(&[
        ("locked", dir(1)),
        ("locked\\secret.txt", file(2, 1, 1, 1)),
        ("open.txt", file(3, 1, 1, 1)),
    ]);
    t.deny(&u("locked"));
    let (summary, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::AccessDenied, String::from("locked"))]
    );
    assert_eq!(summary.denied, 1);
    assert!(s.paths(1).contains_key(&u("locked\\secret.txt")));
}

/// A source that cancels the walk after `after` directories.
struct CancelAfter<'a> {
    inner: MemoryTree,
    flag: &'a AtomicBool,
    after: usize,
}

impl DirSource for CancelAfter<'_> {
    fn list(&mut self, path: &[u16], out: &mut Listing) -> Result<(), ListError> {
        let result = self.inner.list(path, out);
        if self.inner.listed >= self.after {
            self.flag.store(true, Ordering::Release);
        }
        result
    }

    fn exists(&mut self, path: &[u16]) -> bool {
        self.inner.exists(path)
    }
}

#[test]
fn a_cancel_stops_within_a_directory_and_keeps_the_previous_snapshot() {
    let (mut t, mut s) = baselined(&[
        ("a", dir(1)),
        ("a\\x", file(2, 1, 1, 1)),
        ("b", dir(3)),
        ("b\\y", file(4, 1, 1, 1)),
    ]);
    t.listed = 0;
    let before = s.paths(1);
    t.set(&u("a\\new"), file(9, 1, 1, 1));
    t.set(&u("b\\new"), file(10, 1, 1, 1));
    let cancel = AtomicBool::new(false);
    let mut source = CancelAfter {
        inner: t,
        flag: &cancel,
        after: 2,
    };
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: None,
        cancel: &cancel,
        clock,
        live: None,
        live_required: true,
    };
    let mut rows = Rows::new();
    let summary = run(&cfg, &mut source, &mut s, &mut rows).unwrap();
    assert!(summary.cancelled);
    // The root and one more directory were listed, then it stopped.
    assert_eq!(source.inner.listed, 2);
    assert_eq!(s.paths(1), before, "the previous snapshot is intact");
    assert_eq!(
        rows.rows.last().map(|r| (r.0, r.2.raw_mask)),
        Some((Kind::ReconcileFinished, 1))
    );
}

#[test]
fn rows_that_are_not_durable_keep_the_snapshot_where_it_was() {
    let (mut t, mut s) = baselined(&[("a.txt", file(1, 1, 1, 1))]);
    let before = s.paths(1);
    t.set(&u("b.txt"), file(2, 1, 1, 1));
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: None,
        cancel: &cancel,
        clock,
        live: None,
        live_required: true,
    };
    let mut rows = Rows::new();
    rows.durable = false;
    let summary = run(&cfg, &mut t, &mut s, &mut rows).unwrap();
    assert!(summary.not_durable);
    assert_eq!(s.paths(1), before);
    // The next run, with durable rows, writes the rows again and moves on.
    let (summary, rows) = reconcile(&mut t, &mut s, None);
    assert!(!summary.not_durable);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledCreated, String::from("b.txt"))]
    );
}

/// #594: the first flush of a walk ran into its deadline while the last one
/// succeeded. The lookup of the live rows then missed what was not in the log
/// yet, and the walk still ended as finished: a file that was created live and
/// deleted in the gap stayed in the log.
#[test]
fn a_walk_whose_live_rows_were_not_durable_is_not_finished() {
    for with_live in [true, false] {
        let (mut t, mut s) = baselined(&[("a", dir(1))]);
        t.set(&u("b.txt"), file(2, 1, 1, 1));
        let before = s.paths(1);
        let live = crate::reconcile::memory::MemoryLive::created(vec![u("gone.txt")]);
        let cancel = AtomicBool::new(false);
        let cfg = Config {
            root: RootIdx(1),
            vol: VolIdx(0),
            depth: Depth::Tree,
            reason: Some(GapReason::BufferOverflow),
            cancel: &cancel,
            clock,
            // Without a live log the first flush is the one before the end.
            live: with_live.then_some(&live as &dyn LiveLog),
            live_required: true,
        };
        let mut rows = Rows::new();
        rows.failing = 1;
        let summary = run(&cfg, &mut t, &mut s, &mut rows).unwrap();
        assert!(summary.not_durable && !summary.cancelled);
        assert_eq!(s.paths(1), before);
        assert_eq!(
            rows.rows.last().map(|r| (r.0, r.2.raw_mask)),
            Some((Kind::ReconcileFinished, 1))
        );
        // The repeat finds both, and is finished.
        let (summary, rows) = reconcile_with_live(&mut t, &mut s, &live);
        assert!(!summary.not_durable);
        assert_eq!(
            rows.differences(),
            [
                (Kind::ReconciledCreated, String::from("b.txt")),
                (Kind::ReconciledDeleted, String::from("gone.txt"))
            ]
        );
        assert_eq!(
            rows.rows.last().map(|r| (r.0, r.2.raw_mask)),
            Some((Kind::ReconcileFinished, 0))
        );
    }
}

/// The log and the snapshot agree whichever flush fails: a walk that was
/// rolled back never says it finished, one that was committed always does.
#[test]
fn a_walk_says_it_finished_exactly_when_the_snapshot_moved() {
    struct FailsAt(Rows, usize);
    impl RowOut for FailsAt {
        fn row(&mut self, event: &Event, name: &[u16]) {
            self.0.row(event, name);
        }
        fn flush(&mut self, _: &AtomicBool) -> bool {
            self.1 = self.1.wrapping_sub(1);
            self.1 != 0
        }
    }
    for (failing, finished) in [(1, false), (2, false), (3, true), (4, true)] {
        let (mut t, mut s) = baselined(&[("a", dir(1))]);
        let before = s.paths(1);
        t.set(&u("b.txt"), file(2, 1, 1, 1));
        let live = crate::reconcile::memory::MemoryLive::created(vec![u("gone.txt")]);
        let cancel = AtomicBool::new(false);
        let cfg = Config {
            root: RootIdx(1),
            vol: VolIdx(0),
            depth: Depth::Tree,
            reason: None,
            cancel: &cancel,
            clock,
            live: Some(&live),
            live_required: true,
        };
        let mut out = FailsAt(Rows::new(), failing);
        let summary = run(&cfg, &mut t, &mut s, &mut out).unwrap();
        assert_eq!(summary.not_durable, !finished, "flush {failing}");
        assert_eq!(s.paths(1) != before, finished, "flush {failing}");
        assert_eq!(
            out.0.rows.last().map(|r| (r.0, r.2.raw_mask)),
            Some((Kind::ReconcileFinished, u32::from(!finished))),
            "flush {failing}"
        );
    }
}

/// A log that cannot be read may hold entries of the gap: the walk runs again,
/// or, when the caller has given up on the log, ends with what was read.
#[test]
fn a_walk_that_could_not_read_the_log_runs_again_unless_it_may_do_without() {
    for live_required in [true, false] {
        let (mut t, mut s) = baselined(&[("a", dir(1))]);
        let before = s.paths(1);
        t.set(&u("b.txt"), file(2, 1, 1, 1));
        let mut live = crate::reconcile::memory::MemoryLive::created(vec![u("gone.txt")]);
        live.unread = true;
        let cancel = AtomicBool::new(false);
        let cfg = Config {
            root: RootIdx(1),
            vol: VolIdx(0),
            depth: Depth::Tree,
            reason: None,
            cancel: &cancel,
            clock,
            live: Some(&live),
            live_required,
        };
        let mut rows = Rows::new();
        let summary = run(&cfg, &mut t, &mut s, &mut rows).unwrap();
        assert!(summary.log_unread);
        assert_eq!(summary.not_durable, live_required);
        assert_eq!(s.paths(1) == before, live_required);
        assert_eq!(
            rows.rows.last().map(|r| (r.0, r.2.raw_mask)),
            Some((Kind::ReconcileFinished, if live_required { 1 } else { 2 }))
        );
        // What was read is reported either way; the repeat finds that row.
        assert!(kinds(&rows).contains(&Kind::ReconciledDeleted));
    }
}

#[test]
fn a_denied_root_does_not_establish_a_baseline() {
    let mut t = tree(&[("a.txt", file(1, 1, 1, 1))]);
    t.deny(&[]);
    let mut s = MemorySnapshot::new();
    let (summary, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(summary.denied, 1);
    assert_eq!(kinds(&rows), []);
    // Once the root can be read, the baseline is written.
    let mut t = tree(&[("a.txt", file(1, 1, 1, 1))]);
    let (summary, _) = reconcile(&mut t, &mut s, None);
    assert!(summary.baseline);
}

// A random model: a tree with unique ids, mutated, reconciled and compared.

#[derive(Debug, Clone)]
enum Op {
    NewFile(usize, u8),
    NewDir(usize, u8),
    Delete(usize),
    Touch(usize),
    Move(usize, usize, u8),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0..50_usize, 0..6_u8).prop_map(|(d, n)| Op::NewFile(d, n)),
        (0..50_usize, 0..6_u8).prop_map(|(d, n)| Op::NewDir(d, n)),
        (0..50_usize).prop_map(Op::Delete),
        (0..50_usize).prop_map(Op::Touch),
        (0..50_usize, 0..50_usize, 0..6_u8).prop_map(|(a, d, n)| Op::Move(a, d, n)),
    ]
}

struct Model {
    entries: BTreeMap<String, Meta>,
    next_id: u128,
    clock: i64,
}

impl Model {
    fn dirs(&self) -> Vec<String> {
        let mut dirs = vec![String::new()];
        dirs.extend(
            self.entries
                .iter()
                .filter(|(_, m)| m.is_dir())
                .map(|(p, _)| p.clone()),
        );
        dirs
    }

    fn pick(&self, index: usize) -> Option<String> {
        let keys: Vec<&String> = self.entries.keys().collect();
        (!keys.is_empty()).then(|| keys[index % keys.len()].clone())
    }

    fn child(dir: &str, name: u8) -> String {
        if dir.is_empty() {
            format!("n{name}")
        } else {
            format!("{dir}\\n{name}")
        }
    }

    fn apply(&mut self, op: &Op) {
        self.clock += 1;
        match *op {
            Op::NewFile(d, n) | Op::NewDir(d, n) => {
                let dirs = self.dirs();
                let path = Self::child(&dirs[d % dirs.len()], n);
                if self.entries.contains_key(&path) {
                    return;
                }
                self.next_id += 1;
                let meta = if matches!(op, Op::NewDir(..)) {
                    dir(self.next_id)
                } else {
                    file(self.next_id, 1, self.clock, self.clock)
                };
                self.entries.insert(path, meta);
            }
            Op::Delete(i) => {
                if let Some(path) = self.pick(i) {
                    let prefix = format!("{path}\\");
                    self.entries
                        .retain(|p, _| *p != path && !p.starts_with(&prefix));
                }
            }
            Op::Touch(i) => {
                if let Some(path) = self.pick(i) {
                    let clock = self.clock;
                    if let Some(meta) = self.entries.get_mut(&path).filter(|m| !m.is_dir()) {
                        meta.size += 1;
                        meta.write_time = clock;
                        meta.change_time = clock;
                    }
                }
            }
            Op::Move(i, d, n) => {
                let Some(from) = self.pick(i) else { return };
                let dirs = self.dirs();
                let target_dir = dirs[d % dirs.len()].clone();
                let to = Self::child(&target_dir, n);
                let prefix = format!("{from}\\");
                if to == from || to.starts_with(&prefix) || self.entries.contains_key(&to) {
                    return;
                }
                let moved: Vec<(String, Meta)> = self
                    .entries
                    .iter()
                    .filter(|(p, _)| **p == from || p.starts_with(&prefix))
                    .map(|(p, m)| (p.clone(), *m))
                    .collect();
                for (path, _) in &moved {
                    self.entries.remove(path);
                }
                for (path, meta) in moved {
                    let renamed = format!("{to}{}", &path[from.len()..]);
                    self.entries.insert(renamed, meta);
                }
            }
        }
    }

    fn source(&self) -> MemoryTree {
        let mut tree = MemoryTree::new();
        for (path, meta) in &self.entries {
            tree.set(&u(path), *meta);
        }
        tree
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 8 } else { 200 }, ..ProptestConfig::default() })]

    #[test]
    fn a_reconcile_leaves_the_snapshot_equal_to_the_tree_and_explains_every_change(
        setup in proptest::collection::vec(op(), 0..25),
        mutations in proptest::collection::vec(op(), 1..25),
    ) {
        let mut model = Model { entries: BTreeMap::new(), next_id: 100, clock: 10 };
        for step in &setup {
            model.apply(step);
        }
        let mut snapshot = MemorySnapshot::new();
        let mut source = model.source();
        let (baseline, _) = reconcile(&mut source, &mut snapshot, None);
        prop_assert!(baseline.baseline);
        prop_assert_eq!(snapshot.paths(1), source.entries().clone());

        let before = model.entries.clone();
        for step in &mutations {
            model.apply(step);
        }
        let mut source = model.source();
        let (_, rows) = reconcile(&mut source, &mut snapshot, None);
        prop_assert_eq!(snapshot.paths(1), source.entries().clone());

        // Every difference is explained by a row: a path that is new or
        // changed has a row under its path; a path that is gone has a delete
        // row, or its file id shows up in a rename row.
        let renamed_ids: Vec<u128> = rows
            .rows
            .iter()
            .filter(|(kind, ..)| *kind == Kind::ReconciledRenamed)
            .map(|(_, _, event)| event.file_id)
            .collect();
        let row_paths: Vec<(Kind, String)> = rows.differences();
        let has = |path: &str, kinds: &[Kind]| {
            row_paths.iter().any(|(k, p)| p == path && kinds.contains(k))
        };
        for (path, meta) in &model.entries {
            match before.get(path) {
                None => prop_assert!(
                    has(path, &[Kind::ReconciledCreated, Kind::ReconciledRenamed]),
                    "new {path} has no row"
                ),
                Some(old) if meta.differs_from(old) => prop_assert!(
                    has(path, &[
                        Kind::ReconciledModified,
                        Kind::ReconciledCreated,
                        Kind::ReconciledRenamed,
                    ]),
                    "changed {path} has no row"
                ),
                Some(_) => {}
            }
        }
        for (path, meta) in &before {
            if !model.entries.contains_key(path) {
                prop_assert!(
                    has(path, &[Kind::ReconciledDeleted]) || renamed_ids.contains(&meta.file_id),
                    "gone {path} has no row"
                );
            }
        }

        // Nothing is left to find.
        let (again, rows) = reconcile(&mut source, &mut snapshot, None);
        prop_assert_eq!(again.changed, 0);
        prop_assert_eq!(rows.differences(), vec![]);
    }
}

#[test]
fn path_text_helper_round_trips() {
    assert_eq!(path_text(&u("a\\b")), "a\\b");
}

#[test]
fn the_finish_row_carries_the_elapsed_time_in_100_tick_units() {
    use std::sync::atomic::{AtomicU64, Ordering};

    static CALLS: AtomicU64 = AtomicU64::new(0);
    // The first call is the start of the run; every later one is 10_000
    // ticks after it.
    fn jumping() -> (u64, u64) {
        let first = CALLS.fetch_add(1, Ordering::Relaxed) == 0;
        (1, if first { 0 } else { 10_000 })
    }

    let mut t = tree(&[("a.txt", file(1, 1, 1, 1))]);
    let mut s = MemorySnapshot::new();
    reconcile(&mut t, &mut s, None);
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: None,
        cancel: &cancel,
        clock: jumping,
        live: None,
        live_required: true,
    };
    let mut rows = Rows::new();
    run(&cfg, &mut t, &mut s, &mut rows).unwrap();
    let finish = rows
        .rows
        .iter()
        .find(|row| row.0 == Kind::ReconcileFinished)
        .unwrap();
    assert_eq!(finish.2.src_ts, 100);
}

#[test]
fn a_deleted_reparse_directory_does_not_take_a_subtree_with_it() {
    let (mut t, mut s) = baselined(&[("keep.txt", file(1, 1, 1, 1))]);
    // A junction row that has a child in the snapshot (it was a plain
    // directory when the child was recorded).
    let junction = Meta {
        attributes: REPARSE_DIR,
        reparse_tag: 0xA000_0003,
        ..dir(5)
    };
    let id = s.upsert(1, 0, &u("link"), &junction, None).unwrap();
    s.upsert(1, id, &u("inside.txt"), &file(6, 1, 1, 1), None)
        .unwrap();
    let (_, rows) = reconcile(&mut t, &mut s, None);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledDeleted, String::from("link"))]
    );
}

#[test]
fn a_snapshot_reports_its_size_and_emptiness() {
    let mut s = MemorySnapshot::new();
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
    s.upsert(1, 0, &u("a"), &file(1, 1, 1, 1), None).unwrap();
    assert!(!s.is_empty());
    assert_eq!(s.len(), 1);
}

#[test]
fn a_committed_transaction_cannot_be_rolled_back() {
    let mut s = MemorySnapshot::new();
    s.begin().unwrap();
    s.upsert(1, 0, &u("a"), &file(1, 1, 1, 1), None).unwrap();
    s.commit().unwrap();
    s.rollback();
    assert_eq!(s.len(), 1);
}

fn reconcile_with_live(
    tree: &mut MemoryTree,
    snapshot: &mut MemorySnapshot,
    live: &crate::reconcile::memory::MemoryLive,
) -> (Summary, Rows) {
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: Some(GapReason::BufferOverflow),
        cancel: &cancel,
        clock,
        live: Some(live),
        live_required: true,
    };
    let mut rows = Rows::new();
    let summary = run(&cfg, tree, snapshot, &mut rows).unwrap();
    (summary, rows)
}

#[test]
fn a_path_created_live_and_deleted_in_the_gap_is_reported_deleted() {
    // The live stream logged `a\\gone.txt` as created; the snapshot never knew
    // it (no walk since), and it was deleted during the gap: the walk sees it
    // neither on disk nor in the snapshot (#290).
    let (mut t, mut snapshot) = baselined(&[("a", dir(1)), ("a\\kept.txt", file(2, 1, 1, 1))]);
    let live = crate::reconcile::memory::MemoryLive::created(vec![
        u("a\\kept.txt"),
        u("a\\gone.txt"),
        u("b"),
    ]);
    let (summary, rows) = reconcile_with_live(&mut t, &mut snapshot, &live);
    let deleted: Vec<String> = rows
        .rows
        .iter()
        .filter(|(kind, ..)| *kind == Kind::ReconciledDeleted)
        .map(|(_, path, _)| path_text(path))
        .collect();
    assert_eq!(deleted, ["a\\gone.txt", "b"]);
    assert_eq!(summary.changed, 2);
    assert_eq!(
        kinds(&rows).last(),
        Some(&Kind::ReconcileFinished),
        "the rows come before the end of the walk"
    );
}

#[test]
fn paths_that_still_exist_are_not_reported_and_no_live_log_is_no_change() {
    let (mut t, mut snapshot) = baselined(&[("a", dir(1)), ("a\\x", file(2, 1, 1, 1))]);
    let live = crate::reconcile::memory::MemoryLive::created(vec![u("a"), u("a\\x")]);
    let (summary, rows) = reconcile_with_live(&mut t, &mut snapshot, &live);
    assert_eq!(summary.changed, 0);
    assert!(!kinds(&rows).contains(&Kind::ReconciledDeleted));
    let (summary, _) = reconcile(&mut t, &mut snapshot, Some(GapReason::BufferOverflow));
    assert_eq!(summary.changed, 0);
}

#[test]
fn a_cancel_while_reading_the_live_log_rolls_the_walk_back() {
    let (mut t, mut snapshot) = baselined(&[("a", dir(1))]);
    let cancel = AtomicBool::new(true);
    let live = crate::reconcile::memory::MemoryLive::created(vec![u("a\\gone.txt")]);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: Some(GapReason::BufferOverflow),
        cancel: &cancel,
        clock,
        live: Some(&live),
        live_required: true,
    };
    let mut rows = Rows::new();
    let summary = run(&cfg, &mut t, &mut snapshot, &mut rows).unwrap();
    assert!(summary.cancelled);
    assert!(!kinds(&rows).contains(&Kind::ReconciledDeleted));
}

/// #675: a path the live stream reported as deleted gets no row of the
/// walk; one created a hundred thousand times is probed and reported once.
#[test]
fn live_deletes_are_not_reported_again_and_repeats_once() {
    use crate::reconcile::LiveRow;

    let (mut t, mut snapshot) = baselined(&[("a", dir(1))]);
    let mut rows = vec![(u("a\\logged.txt"), LiveRow::Created)];
    rows.push((u("a\\logged.txt"), LiveRow::Gone));
    for _ in 0..100_000 {
        rows.push((u("a\\tmp.txt"), LiveRow::Created));
    }
    let live = crate::reconcile::memory::MemoryLive {
        rows,
        unread: false,
    };
    let (_, rows) = reconcile_with_live(&mut t, &mut snapshot, &live);
    let deleted: Vec<String> = rows
        .rows
        .iter()
        .filter(|(kind, ..)| *kind == Kind::ReconciledDeleted)
        .map(|(_, path, _)| path_text(path))
        .collect();
    assert_eq!(deleted, ["a\\tmp.txt"]);
}

/// #676: a walk over an unchanged tree writes nothing to the snapshot; a
/// changed entry, and a name that only changed its case, are written.
#[test]
fn an_unchanged_entry_is_not_written_again() {
    let (mut t, mut snapshot) = baselined(&[
        ("a", dir(1)),
        ("a\\x.txt", file(2, 10, 5, 6)),
        ("b.txt", file(3, 20, 5, 6)),
    ]);
    let after_baseline = snapshot.upserts();
    assert_eq!(after_baseline, 3);
    let (summary, rows) = reconcile(&mut t, &mut snapshot, None);
    assert_eq!(summary.scanned, 3);
    assert_eq!(kinds(&rows).len(), 2, "only the state rows");
    assert_eq!(snapshot.upserts(), after_baseline);
    t.set(&u("b.txt"), file(3, 21, 7, 8));
    let (_, rows) = reconcile(&mut t, &mut snapshot, None);
    assert!(kinds(&rows).contains(&Kind::ReconciledModified));
    assert_eq!(snapshot.upserts(), after_baseline + 1);
    t.unset(&u("b.txt"));
    t.set(&u("B.txt"), file(3, 21, 7, 8));
    reconcile(&mut t, &mut snapshot, None);
    assert!(snapshot.paths(1).contains_key(&u("B.txt")));
    assert_eq!(
        snapshot.paths(1).get(&u("a\\x.txt")),
        Some(&file(2, 10, 5, 6))
    );
}

fn changes(rows: &Rows) -> Vec<(Kind, String)> {
    rows.rows
        .iter()
        .filter(|(_, path, _)| !path.is_empty())
        .map(|(kind, path, _)| (*kind, path_text(path)))
        .collect()
}

const TREE: [(&str, u128); 2] = [("sub", 1), ("sub\\deep", 2)];

fn nested() -> MemoryTree {
    let mut t = MemoryTree::new();
    for (path, id) in TREE {
        t.set(&u(path), dir(id));
    }
    t.set(&u("top.txt"), file(3, 1, 1, 1));
    t.set(&u("sub\\in.txt"), file(4, 1, 1, 1));
    t.set(&u("sub\\deep\\low.txt"), file(5, 1, 1, 1));
    t
}

/// #651: a watch of the folder only neither lists nor reports what is below
/// its subfolders, in a baseline or a later walk.
#[test]
fn a_flat_walk_stays_in_the_root_folder() {
    let mut t = nested();
    let mut snapshot = MemorySnapshot::new();
    let (summary, rows) = reconcile_to(Depth::Flat, &mut t, &mut snapshot, None);
    assert!(summary.baseline);
    assert_eq!(t.listed, 1);
    assert_eq!(kinds(&rows), [Kind::BaselineEstablished]);
    assert_eq!(snapshot.baseline(1).unwrap(), Some(Depth::Flat));
    assert_eq!(snapshot.len(), 2, "the file and the subfolder");

    t.set(&u("new.txt"), file(6, 1, 1, 1));
    t.set(&u("sub\\new.txt"), file(7, 1, 1, 1));
    t.set(&u("sub\\in.txt"), file(4, 9, 2, 2));
    let (_, rows) = reconcile_to(Depth::Flat, &mut t, &mut snapshot, None);
    assert_eq!(
        changes(&rows),
        [(Kind::ReconciledCreated, String::from("new.txt"))]
    );
}

/// #651: from the folder to its whole tree: the difference in the folder is
/// reported, and what is below is a baseline, not a flood of creates.
#[test]
fn a_watch_that_goes_deeper_takes_the_rest_as_a_baseline() {
    let mut t = nested();
    let mut snapshot = MemorySnapshot::new();
    let _ = reconcile_to(Depth::Flat, &mut t, &mut snapshot, None);
    t.set(&u("new.txt"), file(6, 1, 1, 1));
    t.unset(&u("top.txt"));
    let (summary, rows) = reconcile(&mut t, &mut snapshot, None);
    assert!(!summary.baseline);
    assert_eq!(
        changes(&rows),
        [
            (Kind::ReconciledCreated, String::from("new.txt")),
            (Kind::ReconciledDeleted, String::from("top.txt")),
        ]
    );
    assert_eq!(snapshot.baseline(1).unwrap(), Some(Depth::Tree));
    assert_eq!(snapshot.paths(1), *t.entries());
    // From here on the whole tree is compared.
    t.set(&u("sub\\deep\\more.txt"), file(8, 1, 1, 1));
    let (_, rows) = reconcile(&mut t, &mut snapshot, None);
    assert_eq!(
        changes(&rows),
        [(Kind::ReconciledCreated, String::from("sub\\deep\\more.txt"))]
    );
}

/// #651: from the tree to the folder only: what is below is forgotten
/// without rows, so a later walk of the tree does not compare with it.
#[test]
fn a_watch_that_stays_in_the_folder_forgets_the_rest_without_rows() {
    let (mut t, mut snapshot) = {
        let mut t = nested();
        let mut snapshot = MemorySnapshot::new();
        let _ = reconcile(&mut t, &mut snapshot, None);
        (t, snapshot)
    };
    // A subfolder went with its files before the walk: one row for it.
    t.unset(&u("sub\\deep\\low.txt"));
    t.unset(&u("sub\\deep"));
    t.unset(&u("sub\\in.txt"));
    t.unset(&u("sub"));
    let (_, rows) = reconcile_to(Depth::Flat, &mut t, &mut snapshot, None);
    assert_eq!(
        changes(&rows),
        [(Kind::ReconciledDeleted, String::from("sub"))]
    );
    assert_eq!(snapshot.baseline(1).unwrap(), Some(Depth::Flat));
    assert_eq!(snapshot.paths(1), *t.entries());
}

/// #651: a cancelled walk of a new extent changes nothing, so the next one
/// takes it up again.
#[test]
fn a_cancelled_change_of_depth_keeps_the_old_one() {
    let mut t = nested();
    let mut snapshot = MemorySnapshot::new();
    let _ = reconcile(&mut t, &mut snapshot, None);
    let before = snapshot.paths(1);
    let cancel = AtomicBool::new(true);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Flat,
        reason: None,
        cancel: &cancel,
        clock,
        live: None,
        live_required: true,
    };
    let summary = run(&cfg, &mut t, &mut snapshot, &mut Rows::new()).unwrap();
    assert!(summary.cancelled);
    assert_eq!(snapshot.paths(1), before);
    assert_eq!(snapshot.baseline(1).unwrap(), Some(Depth::Tree));
}

/// #651: what a wider watch recorded below the folder is not probed by the
/// walk of a watch of the folder only.
#[test]
fn a_flat_walk_does_not_probe_live_rows_of_subfolders() {
    let mut t = nested();
    let mut snapshot = MemorySnapshot::new();
    let _ = reconcile(&mut t, &mut snapshot, None);
    let live =
        crate::reconcile::memory::MemoryLive::created(vec![u("gone.txt"), u("sub\\gone.txt")]);
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(1),
        vol: VolIdx(0),
        depth: Depth::Flat,
        reason: None,
        cancel: &cancel,
        clock,
        live: Some(&live),
        live_required: true,
    };
    let mut rows = Rows::new();
    run(&cfg, &mut t, &mut snapshot, &mut rows).unwrap();
    assert_eq!(
        changes(&rows),
        [(Kind::ReconciledDeleted, String::from("gone.txt"))]
    );
}
