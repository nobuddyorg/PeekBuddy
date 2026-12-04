use super::*;
use crate::usn::record::encode::{Spec, buffer, record};
use crate::usn::record::records;

const DIR: u32 = 0x10;
const FILE: u32 = 0x20;

const ROOT: u128 = 100;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// One journal record as a recorded stream would hold it.
fn spec(frn: u128, parent: u128, name: &str, reason: u32, attributes: u32) -> Spec {
    Spec {
        major: 3,
        frn,
        parent,
        usn: 0,
        timestamp: 0,
        reason,
        source_info: 0,
        attributes,
        name: units(name),
    }
}

fn apply(scope: &mut Scope, spec: &Spec) -> Verdict {
    let buf = buffer(0, &[record(spec)]);
    let rec = records(&buf).unwrap().next().unwrap().unwrap();
    scope.apply(&rec)
}

fn path(verdict: &Verdict) -> String {
    String::from_utf16_lossy(&verdict.parent_path)
}

fn scope_with_tree() -> Scope {
    // root(100) \ a(101) \ b(102)
    let mut scope = Scope::new(ROOT);
    scope.insert(101, ROOT, &units("a"));
    scope.insert(102, 101, &units("b"));
    scope
}

#[test]
fn nested_directories_and_files_are_scoped_with_their_paths() {
    let mut scope = Scope::new(ROOT);
    let made = apply(&mut scope, &spec(101, ROOT, "a", reason::FILE_CREATE, DIR));
    assert!(made.accept);
    assert_eq!(path(&made), "");
    let deeper = apply(&mut scope, &spec(102, 101, "b", reason::FILE_CREATE, DIR));
    assert_eq!(path(&deeper), "a");
    let file = apply(
        &mut scope,
        &spec(200, 102, "f.txt", reason::FILE_CREATE, FILE),
    );
    assert!(file.accept);
    assert_eq!(path(&file), r"a\b");
    assert!(!file.path_partial);
    assert_eq!(scope.len(), 3);
}

#[test]
fn records_outside_the_tree_are_ignored() {
    let mut scope = scope_with_tree();
    let file = apply(
        &mut scope,
        &spec(300, 999, "x.txt", reason::DATA_EXTEND, FILE),
    );
    assert!(!file.accept);
    let dir = apply(&mut scope, &spec(301, 999, "d", reason::FILE_CREATE, DIR));
    assert!(!dir.accept);
    assert!(!scope.contains(301));
}

#[test]
fn a_rename_inside_the_tree_logs_the_old_path_first() {
    let mut scope = scope_with_tree();
    let old = apply(
        &mut scope,
        &spec(102, 101, "b", reason::RENAME_OLD_NAME, DIR),
    );
    assert!(old.accept);
    assert_eq!(path(&old), "a");
    // Moved to the root and renamed.
    let new = apply(
        &mut scope,
        &spec(102, ROOT, "c", reason::RENAME_NEW_NAME, DIR),
    );
    assert!(new.accept);
    assert_eq!(new.action, Action::None);
    // A file below it now has the new path.
    let file = apply(&mut scope, &spec(200, 102, "f", reason::DATA_EXTEND, FILE));
    assert_eq!(path(&file), "c");
}

#[test]
fn a_directory_moved_in_asks_for_a_walk_and_its_descendants_become_visible() {
    let mut scope = scope_with_tree();
    // Outside: X(500) with child Y(501); they emit nothing when X moves.
    let before = apply(&mut scope, &spec(600, 501, "f", reason::DATA_EXTEND, FILE));
    assert!(!before.accept);
    let moved = apply(
        &mut scope,
        &spec(500, ROOT, "x", reason::RENAME_NEW_NAME, DIR),
    );
    assert!(moved.accept);
    assert_eq!(moved.action, Action::Walk(500));
    // The caller walks the subtree and adds what it finds.
    scope.insert(501, 500, &units("y"));
    let after = apply(&mut scope, &spec(600, 501, "f", reason::DATA_EXTEND, FILE));
    assert!(after.accept);
    assert_eq!(path(&after), r"x\y");
}

#[test]
fn a_directory_moved_out_takes_its_members_with_it() {
    let mut scope = scope_with_tree();
    let old = apply(
        &mut scope,
        &spec(101, ROOT, "a", reason::RENAME_OLD_NAME, DIR),
    );
    assert!(old.accept);
    let out = apply(
        &mut scope,
        &spec(101, 777, "gone", reason::RENAME_NEW_NAME, DIR),
    );
    assert!(!out.accept);
    assert!(!scope.contains(101));
    assert!(!scope.contains(102));
    let file = apply(&mut scope, &spec(200, 102, "f", reason::DATA_EXTEND, FILE));
    assert!(!file.accept);
    assert_eq!(scope.len(), 1);
}

#[test]
fn a_deleted_directory_is_removed_with_its_members() {
    let mut scope = scope_with_tree();
    let gone = apply(&mut scope, &spec(101, ROOT, "a", reason::FILE_DELETE, DIR));
    assert!(gone.accept);
    assert_eq!(scope.len(), 1);
}

#[test]
fn a_reused_mft_slot_with_a_new_sequence_number_is_another_directory() {
    let mut scope = scope_with_tree();
    // Same index (102 is 0x66) but sequence 2 in the top bits of the low half.
    let reused: u128 = 0x66 | (2_u128 << 48);
    assert_ne!(reused, 102);
    let file = apply(
        &mut scope,
        &spec(200, reused, "f", reason::FILE_CREATE, FILE),
    );
    assert!(!file.accept, "a stale parent number must not match");
    // The old directory is deleted, the slot reused for a new one elsewhere.
    apply(&mut scope, &spec(102, 101, "b", reason::FILE_DELETE, DIR));
    assert!(!scope.contains(102));
    let other = apply(
        &mut scope,
        &spec(reused, 999, "z", reason::FILE_CREATE, DIR),
    );
    assert!(!other.accept);
    assert!(!scope.contains(reused));
}

#[test]
fn hard_links_are_judged_by_the_parent_of_each_record() {
    let mut scope = scope_with_tree();
    let inside = apply(
        &mut scope,
        &spec(200, 102, "link1", reason::HARD_LINK_CHANGE, FILE),
    );
    let outside = apply(
        &mut scope,
        &spec(200, 999, "link2", reason::HARD_LINK_CHANGE, FILE),
    );
    assert!(inside.accept);
    assert!(!outside.accept);
}

#[test]
fn a_withheld_name_is_resolved_later_and_the_path_is_partial_until_then() {
    let mut scope = Scope::new(ROOT);
    let made = apply(&mut scope, &spec(101, ROOT, "", reason::FILE_CREATE, DIR));
    assert_eq!(made.action, Action::NeedName(101));
    let file = apply(&mut scope, &spec(200, 101, "", reason::FILE_CREATE, FILE));
    assert!(file.accept);
    assert!(file.path_partial);
    scope.set_name(101, &units("docs"));
    let again = apply(&mut scope, &spec(200, 101, "", reason::DATA_EXTEND, FILE));
    assert!(!again.path_partial);
    assert_eq!(path(&again), "docs");
}

#[test]
fn the_root_cannot_be_removed_or_replaced() {
    let mut scope = scope_with_tree();
    assert_eq!(scope.remove_subtree(ROOT), 0);
    scope.insert(ROOT, 5, &units("evil"));
    scope.set_name(ROOT, &units("evil"));
    assert!(scope.contains(ROOT));
    let file = apply(&mut scope, &spec(200, ROOT, "f", reason::DATA_EXTEND, FILE));
    assert_eq!(path(&file), "");
}

#[test]
fn a_damaged_parent_chain_does_not_loop() {
    let mut scope = Scope::new(ROOT);
    scope.insert(1, 2, &units("a"));
    scope.insert(2, 1, &units("b"));
    let file = apply(&mut scope, &spec(200, 1, "f", reason::DATA_EXTEND, FILE));
    assert!(file.accept);
    assert!(file.path_partial);
}

#[test]
fn memory_per_directory_is_small_and_linear() {
    let mut scope = Scope::new(ROOT);
    for index in 1..=20_000_u128 {
        scope.insert(ROOT + index, ROOT, &units("dir"));
    }
    let per_dir = scope.memory_usage() / scope.len();
    // The set entry plus the name share; the target is 16 to 32 B for the
    // entry, this table keeps the parent and a name vector per directory.
    assert!(per_dir <= 160, "{per_dir} B per directory");
    assert!(per_dir >= 16);
}

#[test]
fn a_hundred_thousand_watched_directories_stay_within_the_measured_bound() {
    // F8 (`engine.private_bytes.idle`, 15 MB with 100k watched directories)
    // was set for RDCW, which keeps nothing per directory. The USN scope
    // does: measured at 4.24 MB for 100k directories with a 12-unit name,
    // about 42 B each (a 36 B table slot; the name is interned and shared).
    // It was 9.85 MB, 98 B each, with a name vector per directory. The bound
    // is the measurement plus 5 %, so growth is noticed.
    let mut scope = Scope::new(ROOT);
    for index in 1..=100_000_u128 {
        scope.insert(ROOT + index, ROOT + index / 10, &units("node_modules"));
    }
    assert_eq!(scope.len(), 100_001);
    let bytes = scope.memory_usage();
    assert!(bytes <= 4_456_000, "{bytes} B for 100k directories");
    let table = scope.dirs.capacity() * (size_of::<Key>() + size_of::<Dir>() + 1);
    assert!(bytes > table, "{bytes} B: the estimate lost its names");
}

#[test]
fn the_root_and_the_membership_are_what_the_scope_was_made_with() {
    let scope = scope_with_tree();
    assert_eq!(scope.root(), ROOT);
    assert!(!scope.is_empty());
    assert_eq!(scope.len(), 3);
}

#[test]
fn the_memory_estimate_counts_table_slots_and_names() {
    let mut scope = Scope::new(ROOT);
    let slot = size_of::<Key>() + size_of::<Dir>() + 1;
    let empty = scope.memory_usage();
    assert_eq!(
        empty - scope.names.memory_usage(),
        scope.dirs.capacity() * slot
    );
    scope.insert(101, ROOT, &units("0123456789"));
    let one = scope.names.memory_usage();
    // The ten units are in the estimate, once.
    assert!(one >= empty - scope.dirs.capacity() * slot + 20);
    assert_eq!(scope.memory_usage(), scope.dirs.capacity() * slot + one);
    scope.insert(102, ROOT, &units("0123456789"));
    assert_eq!(scope.names.memory_usage(), one, "equal names are shared");
    scope.insert(103, ROOT, &units("abcdefghij"));
    assert!(scope.names.memory_usage() > one + 20);
}

/// Every part of the estimate, exactly: the slots, the free list, the index
/// and, per name in use, its shared allocation (two counters and the units).
/// The reserved empty name at slot 0 is not in use and adds nothing.
#[test]
fn the_name_estimate_is_its_parts() {
    let entry = size_of::<Arc<[u16]>>() + size_of::<u32>() + 1;
    let mut names = Names::new();
    assert_eq!(
        names.memory_usage(),
        names.slots.capacity() * size_of::<NameSlot>()
    );
    let id = names.acquire(&units("0123456789"));
    names.acquire(&units("abc"));
    let parts = |names: &Names| {
        names.slots.capacity() * size_of::<NameSlot>()
            + names.free.capacity() * size_of::<u32>()
            + names.index.capacity() * entry
    };
    let shared = 2 * size_of::<usize>();
    assert_eq!(
        names.memory_usage(),
        parts(&names) + (shared + 20) + (shared + 6)
    );
    // A freed name leaves the shared part; its slot waits on the free list.
    names.release(id);
    assert!(names.free.capacity() > 0);
    assert_eq!(names.memory_usage(), parts(&names) + shared + 6);
}

#[test]
fn a_name_is_freed_with_its_last_directory() {
    let mut scope = Scope::new(ROOT);
    let base = scope.names.memory_usage();
    scope.insert(101, ROOT, &units("shared"));
    scope.insert(102, ROOT, &units("shared"));
    scope.remove_subtree(101);
    let mut path = Vec::new();
    assert_eq!(scope.path_into(102, &mut path), Some(false));
    assert_eq!(path, units("shared"));
    scope.set_name(102, &units("other"));
    scope.remove_subtree(102);
    assert!(scope.names.index.is_empty());
    // The slot is reused, not grown, by the next name.
    scope.insert(103, ROOT, &units("again"));
    assert_eq!(scope.names.slots.len(), 3);
    assert_eq!(scope.names.free.len(), 1);
    assert!(scope.names.memory_usage() >= base);
}

#[test]
fn a_rename_inside_the_tree_logs_the_new_name_under_the_new_parent() {
    let mut scope = Scope::new(ROOT);
    apply(&mut scope, &spec(101, ROOT, "a", reason::FILE_CREATE, DIR));
    apply(&mut scope, &spec(102, ROOT, "c", reason::FILE_CREATE, DIR));
    apply(&mut scope, &spec(103, 101, "b", reason::FILE_CREATE, DIR));
    // a\b moves to c\b: the new-name record has the new parent.
    let renamed = apply(
        &mut scope,
        &spec(103, 102, "b", reason::RENAME_NEW_NAME, DIR),
    );
    assert!(renamed.accept);
    assert_eq!(path(&renamed), "c");
}

#[test]
fn a_directory_moved_out_reports_the_path_it_left() {
    let mut scope = Scope::new(ROOT);
    apply(&mut scope, &spec(101, ROOT, "a", reason::FILE_CREATE, DIR));
    apply(&mut scope, &spec(103, 101, "b", reason::FILE_CREATE, DIR));
    let moved = apply(
        &mut scope,
        &spec(103, 999, "b", reason::RENAME_NEW_NAME, DIR),
    );
    assert!(!moved.accept);
    assert_eq!(path(&moved), "a");
    assert!(!scope.contains(103));
}

#[test]
fn a_change_to_a_directory_without_a_name_keeps_the_name_it_has() {
    let mut scope = Scope::new(ROOT);
    apply(&mut scope, &spec(101, ROOT, "a", reason::FILE_CREATE, DIR));
    // A security change on `a`, read without names.
    let changed = apply(
        &mut scope,
        &spec(101, ROOT, "", reason::SECURITY_CHANGE, DIR),
    );
    assert!(changed.accept);
    assert_eq!(changed.action, Action::None);
    let below = apply(&mut scope, &spec(200, 101, "f", reason::FILE_CREATE, FILE));
    assert_eq!(path(&below), "a");
    assert!(!below.path_partial);
}

#[test]
fn a_cycle_of_parents_ends_in_none_within_the_depth_bound() {
    use std::sync::mpsc;
    use std::time::Duration;

    let mut scope = Scope::new(ROOT);
    // Two directories that are each other's parent, not reachable from the
    // root: the walk up must stop at the depth bound, not run forever.
    scope.insert(101, 102, &units("a"));
    scope.insert(102, 101, &units("b"));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut path = Vec::new();
        let _ = tx.send(scope.path_into(101, &mut path));
    });
    // A hang is a failure here, not a stuck test run.
    let answer = rx.recv_timeout(Duration::from_secs(10));
    assert_eq!(answer, Ok(None));
}
