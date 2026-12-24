use std::sync::atomic::AtomicBool;

use peekbuddy_core::event::{GapReason, Kind, RootIdx, VolIdx};
use peekbuddy_core::reconcile::memory::{MemoryTree, Rows};
use peekbuddy_core::reconcile::walk::{Config, Summary, run};

use super::*;

fn u(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn file(id: u128, size: u64) -> Meta {
    Meta {
        file_id: id,
        attributes: 0x20,
        reparse_tag: 0,
        size,
        write_time: 5,
        change_time: 6,
    }
}

fn dir(id: u128) -> Meta {
    Meta {
        file_id: id,
        attributes: 0x10,
        ..Meta::default()
    }
}

fn clock() -> (u64, u64) {
    (1, 1)
}

fn walk(tree: &mut MemoryTree, db: &mut SnapshotDb) -> (Summary, Rows) {
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(3),
        vol: VolIdx(0),
        depth: Depth::Tree,
        reason: Some(GapReason::NotifyEnumDir),
        cancel: &cancel,
        clock,
        live: None,
        live_required: true,
    };
    let mut rows = Rows::new();
    let summary = run(&cfg, tree, db, &mut rows).unwrap();
    (summary, rows)
}

fn temp(tag: &str) -> std::path::PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("peekbuddy-snapshot-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path.join("snapshot.db")
}

#[test]
fn a_baseline_and_a_reconcile_against_sqlite() {
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    tree.set(&u("a"), dir(1));
    tree.set(&u("a\\x.txt"), file(2, 10));
    tree.set(&u("b.txt"), file(3, 20));
    let (summary, rows) = walk(&mut tree, &mut db);
    assert!(summary.baseline);
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(db.paths(3).unwrap(), *tree.entries());
    assert_eq!(db.count(3).unwrap(), 3);
    assert_eq!(db.count(4).unwrap(), 0, "other roots are separate");

    tree.unset(&u("b.txt"));
    tree.set(&u("a\\x.txt"), file(2, 11));
    tree.set(&u("a\\y.txt"), file(4, 1));
    let (summary, rows) = walk(&mut tree, &mut db);
    assert!(!summary.baseline);
    let mut got = rows.differences();
    got.sort_by_key(|(_, name)| name.clone());
    assert_eq!(
        got,
        [
            (Kind::ReconciledModified, String::from(r"a\x.txt")),
            (Kind::ReconciledCreated, String::from(r"a\y.txt")),
            (Kind::ReconciledDeleted, String::from("b.txt")),
        ]
    );
    assert_eq!(db.paths(3).unwrap(), *tree.entries());
}

#[test]
fn the_snapshot_survives_a_restart() {
    let path = temp("restart");
    let mut tree = MemoryTree::new();
    tree.set(&u("keep.txt"), file(1, 1));
    tree.set(&u("gone.txt"), file(2, 1));
    {
        let mut db = SnapshotDb::open(&path).unwrap();
        walk(&mut tree, &mut db);
    }
    tree.unset(&u("gone.txt"));
    let mut db = SnapshotDb::open(&path).unwrap();
    let (summary, rows) = walk(&mut tree, &mut db);
    assert!(!summary.baseline);
    assert_eq!(
        rows.differences(),
        [(Kind::ReconciledDeleted, String::from("gone.txt"))]
    );
    drop(db);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn a_rollback_leaves_the_previous_snapshot() {
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    tree.set(&u("a.txt"), file(1, 1));
    walk(&mut tree, &mut db);
    let before = db.paths(3).unwrap();

    tree.set(&u("b.txt"), file(2, 1));
    let cancel = AtomicBool::new(false);
    let cfg = Config {
        root: RootIdx(3),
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
    let summary = run(&cfg, &mut tree, &mut db, &mut rows).unwrap();
    assert!(summary.not_durable);
    assert_eq!(db.paths(3).unwrap(), before);
    // The database is usable afterwards.
    let (summary, _) = walk(&mut tree, &mut db);
    assert!(!summary.not_durable);
    assert_eq!(db.count(3).unwrap(), 2);
}

#[test]
fn exact_names_and_wide_ids_round_trip() {
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    // Two names that differ only in a lone surrogate, a 128-bit id and a
    // size above i64::MAX.
    let lone_a: Vec<u16> = vec![0x61, 0xD800, 0x62];
    let lone_b: Vec<u16> = vec![0x61, 0xD801, 0x62];
    tree.set(&lone_a, file(u128::MAX - 1, u64::MAX));
    tree.set(&lone_b, file(1 << 100, 1 << 63));
    walk(&mut tree, &mut db);
    let back = db.paths(3).unwrap();
    assert_eq!(back.get(&lone_a), tree.entries().get(&lone_a));
    assert_eq!(back.get(&lone_b), tree.entries().get(&lone_b));
    assert_eq!(back.len(), 2);
}

#[test]
fn forgetting_a_root_makes_the_next_walk_a_baseline() {
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    tree.set(&u("a.txt"), file(1, 1));
    walk(&mut tree, &mut db);
    db.forget_root(3).unwrap();
    assert_eq!(db.count(3).unwrap(), 0);
    let (summary, rows) = walk(&mut tree, &mut db);
    assert!(summary.baseline);
    assert_eq!(rows.rows.len(), 1);
}

#[test]
fn a_database_from_a_newer_build_is_refused() {
    let path = temp("toonew");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA user_version = 99;").unwrap();
    }
    let error = SnapshotDb::open(&path).unwrap_err();
    assert!(matches!(error, OpenError::TooNew(99)), "{error}");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn open_errors_say_what_happened() {
    let newer = OpenError::TooNew(99).to_string();
    assert!(
        newer.starts_with("snapshot.db is version 99; this build reads "),
        "{newer}"
    );
    let sqlite = OpenError::Sqlite(rusqlite::Error::InvalidQuery).to_string();
    assert!(sqlite.starts_with("SQLite error: "), "{sqlite}");
}

#[test]
fn a_root_claimed_for_another_folder_is_forgotten_and_the_same_folder_kept() {
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    tree.set(&u("a.txt"), file(1, 1));
    db.claim_root(3, &u(r"C:\one")).unwrap();
    walk(&mut tree, &mut db);
    assert_eq!(db.count(3).unwrap(), 1);
    // The same folder again (a restart): the snapshot stays.
    db.claim_root(3, &u(r"C:\one")).unwrap();
    assert_eq!(db.count(3).unwrap(), 1);
    assert_eq!(db.baseline(3).unwrap(), Some(Depth::Tree));
    // Another folder at the position (a watch before it was removed): the
    // next walk is a baseline, not a diff against the old folder.
    db.claim_root(3, &u(r"C:\two")).unwrap();
    assert_eq!(db.count(3).unwrap(), 0);
    let (summary, _) = walk(&mut tree, &mut db);
    assert!(summary.baseline);
}

#[test]
fn a_root_without_a_recorded_folder_keeps_what_it_knows() {
    // A file written before folders were recorded.
    let mut db = SnapshotDb::open_in_memory().unwrap();
    let mut tree = MemoryTree::new();
    tree.set(&u("a.txt"), file(1, 1));
    walk(&mut tree, &mut db);
    db.claim_root(3, &u(r"C:\one")).unwrap();
    assert_eq!(db.count(3).unwrap(), 1);
}

/// #676: a file written before `root_path` existed (#564) has version 1
/// and no such table; opening it adds the table, reopening a complete file
/// leaves it alone.
#[test]
fn a_file_without_root_path_gets_it_and_a_complete_one_is_not_rewritten() {
    let path = temp("old-schema");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE entry (id INTEGER PRIMARY KEY, root INTEGER NOT NULL, \
             parent INTEGER NOT NULL, name BLOB NOT NULL, file_id BLOB NOT NULL, \
             attrs INTEGER NOT NULL, tag INTEGER NOT NULL, size INTEGER NOT NULL, \
             write_time INTEGER NOT NULL, change_time INTEGER NOT NULL) STRICT;\n\
             CREATE UNIQUE INDEX entry_key ON entry (root, parent, name);\n\
             CREATE TABLE root_state (root INTEGER PRIMARY KEY, baselined INTEGER NOT NULL) STRICT;\n\
             PRAGMA user_version = 1;",
        )
        .unwrap();
    }
    let mut db = SnapshotDb::open(&path).unwrap();
    db.claim_root(3, &u(r"C:\one")).unwrap();
    drop(db);
    let schema = |path: &Path| -> i64 {
        let conn = Connection::open(path).unwrap();
        conn.query_row("PRAGMA schema_version", [], |row| row.get(0))
            .unwrap()
    };
    let before = schema(&path);
    drop(SnapshotDb::open(&path).unwrap());
    assert_eq!(schema(&path), before, "a complete file was changed");
}

/// #669: a large baseline (one transaction) and one more commit leave a WAL
/// below the limit, not one as large as the database.
#[test]
fn a_large_walk_leaves_no_large_wal_behind() {
    let path = temp("wal");
    let mut tree = MemoryTree::new();
    for index in 0..40_000_u128 {
        tree.set(
            &u(&format!("dir{}\\file{index}.txt", index % 100)),
            file(10 + index, 1),
        );
    }
    for index in 0..100_u128 {
        tree.set(&u(&format!("dir{index}")), dir(1_000_000 + index));
    }
    let mut db = SnapshotDb::open(&path).unwrap();
    walk(&mut tree, &mut db);
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let wal = path.with_file_name("snapshot.db-wal");
    assert!(
        size(&path) > 4 * 1024 * 1024,
        "the walk is large: {}",
        size(&path)
    );
    tree.set(&u("one-more.txt"), file(5, 1));
    walk(&mut tree, &mut db);
    let limit = u64::try_from(WAL_LIMIT).unwrap();
    assert!(size(&wal) <= limit, "the WAL is {} bytes", size(&wal));
    drop(db);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// #651: the depth of a root's baseline is kept in the file.
#[test]
fn the_depth_of_a_baseline_survives_a_reopen() {
    let path = temp("depth");
    {
        let mut db = SnapshotDb::open(&path).unwrap();
        assert_eq!(db.baseline(3).unwrap(), None);
        db.set_baselined(3, Depth::Flat).unwrap();
        db.set_baselined(4, Depth::Tree).unwrap();
    }
    let mut db = SnapshotDb::open(&path).unwrap();
    assert_eq!(db.baseline(3).unwrap(), Some(Depth::Flat));
    assert_eq!(db.baseline(4).unwrap(), Some(Depth::Tree));
    db.set_baselined(3, Depth::Tree).unwrap();
    assert_eq!(db.baseline(3).unwrap(), Some(Depth::Tree));
    drop(db);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}
