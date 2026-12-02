use std::collections::BTreeSet;

use peekbuddy_core::derive::GroupKind;
use peekbuddy_core::event::{Kind, Source};
use peekbuddy_core::query::Row;
use proptest::prelude::*;

use super::{Fold, Folds};
use crate::rows::GridRow;

/// 10 ms in FILETIME ticks.
const MS10: u64 = 100_000;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn grid(id: i64, ms10: u64, kind: Kind, path: &str) -> GridRow {
    GridRow::new(
        Row {
            id,
            ts: 134_374_896_000_000_000 + ms10 * MS10,
            kind,
            source: Source::Rdcw,
            raw_mask: 3,
            is_dir: false,
            size: None,
            attrs: None,
            reparse_tag: 0,
            file_id: u128::try_from(id).unwrap_or(0),
            name: Vec::new(),
            path: units(path),
            old_path: Vec::new(),
            root: units("C:\\w"),
            flags: 0,
        },
        &|_| 0,
    )
}

/// Newest first: three writes to one file, then a change to another file.
fn rows() -> Vec<GridRow> {
    vec![
        grid(5, 40, Kind::Created, r"C:\w\other.txt"),
        grid(4, 3, Kind::Modified, r"C:\w\a.txt"),
        grid(3, 2, Kind::Modified, r"C:\w\a.txt"),
        grid(2, 1, Kind::Modified, r"C:\w\a.txt"),
        grid(1, 0, Kind::Created, r"C:\w\far.txt"),
    ]
}

#[test]
fn the_newest_member_heads_a_group_and_the_older_ones_fold_away() {
    let rows = rows();
    let folds = Folds::build(rows.iter(), 0, &BTreeSet::new());
    assert_eq!(
        folds.of(4),
        Fold::Head {
            kind: GroupKind::Coalesced,
            members: 3,
            expanded: false
        }
    );
    assert_eq!(folds.of(3), Fold::Folded);
    assert_eq!(folds.of(2), Fold::Folded);
    assert_eq!(folds.of(5), Fold::Plain);
    assert_eq!(folds.of(1), Fold::Plain);
    assert_eq!(folds.folded(), 2);
}

#[test]
fn folded_rows_are_counted_by_position() {
    let rows = rows();
    let folds = Folds::build(rows.iter(), 100, &BTreeSet::new());
    // Rows 100..105 are held; ids 3 and 2 sit at 102 and 103.
    assert_eq!(folds.hidden_before(0), 0);
    assert_eq!(folds.hidden_before(102), 0);
    assert_eq!(folds.hidden_before(103), 1);
    assert_eq!(folds.hidden_before(104), 2);
    assert_eq!(folds.hidden_before(10_000), 2);
    assert!(!folds.is_folded(101));
    assert!(folds.is_folded(102));
    assert!(folds.is_folded(103));
    assert!(!folds.is_folded(104));
    assert!(!folds.is_folded(10_000));
    // Folded rows take no room: of the 105 rows before index 105 two are
    // folded, and the count stops growing past the held rows.
    assert_eq!(folds.shown_before(0), 0);
    assert_eq!(folds.shown_before(102), 102);
    assert_eq!(folds.shown_before(103), 102);
    assert_eq!(folds.shown_before(104), 102);
    assert_eq!(folds.shown_before(105), 103);
    assert_eq!(folds.shown_before(110), 108);
    assert_eq!(folds.shown_before(10_000), 9_998);
}

/// #655: the table is given the shown rows; its row numbers map back to
/// the virtual index and the other way.
#[test]
fn shown_rows_map_to_the_virtual_index_and_back() {
    let rows = rows();
    let folds = Folds::build(rows.iter(), 100, &BTreeSet::new());
    // Held 100..105, folded 102 and 103: shown 100, 101, 104.
    for (shown, raw) in [
        (0, 0),
        (99, 99),
        (100, 100),
        (101, 101),
        (102, 104),
        (103, 105),
        (9_998, 10_000),
    ] {
        assert_eq!(folds.shown_to_raw(shown), raw, "shown {shown}");
        assert_eq!(folds.raw_to_shown(raw), shown, "raw {raw}");
    }
    // A folded row maps to the next shown one.
    assert_eq!(folds.raw_to_shown(102), 102);
    assert_eq!(folds.raw_to_shown(103), 102);
    // Without folds the two are the same.
    let none = Folds::default();
    assert_eq!(none.shown_to_raw(42), 42);
    assert_eq!(none.raw_to_shown(42), 42);
}

#[test]
fn only_a_head_is_a_head() {
    let rows = rows();
    let folds = Folds::build(rows.iter(), 0, &BTreeSet::new());
    assert!(folds.is_head(4));
    for id in [1, 2, 3, 5, 99] {
        assert!(!folds.is_head(id), "{id}");
    }
}

#[test]
fn rows_of_several_watches_are_told_apart_by_root() {
    // The same file name under two roots is two paths, not one burst.
    let mut a = grid(2, 1, Kind::Modified, r"C:\w\same.txt");
    let mut b = grid(1, 0, Kind::Modified, r"C:\w\same.txt");
    a.raw.root = units(r"C:\one");
    b.raw.root = units(r"C:\two");
    let separate = Folds::build([&a, &b].into_iter(), 0, &BTreeSet::new());
    assert_eq!(separate.folded(), 0);
    b.raw.root = units(r"C:\one");
    let together = Folds::build([&a, &b].into_iter(), 0, &BTreeSet::new());
    assert_eq!(together.folded(), 1);
}

#[test]
fn an_expanded_group_shows_every_member_and_folds_nothing() {
    let rows = rows();
    let expanded = BTreeSet::from([4]);
    let folds = Folds::build(rows.iter(), 0, &expanded);
    assert_eq!(folds.of(3), Fold::Inside);
    assert_eq!(folds.of(2), Fold::Inside);
    assert_eq!(folds.folded(), 0);
    assert!((0..5).all(|row| !folds.is_folded(row)));
}

#[test]
fn the_raw_view_folds_nothing() {
    let folds = Folds::default();
    assert_eq!(folds.of(4), Fold::Plain);
    assert_eq!(folds.folded(), 0);
    assert_eq!(folds.hidden_before(50), 0);
    assert!(!folds.is_folded(0));
}

#[test]
fn a_badge_says_how_many_events_stand_behind_a_row() {
    assert_eq!(Fold::badge(3, GroupKind::Saved), "3 events, saved");
    assert_eq!(Fold::badge(2, GroupKind::Renamed), "2 events, renamed");
    assert_eq!(Fold::badge(9, GroupKind::Coalesced), "9 events, changed");
}

#[test]
fn rows_that_are_not_paths_are_never_folded() {
    let rows = [
        grid(3, 3, Kind::EngineStarted, ""),
        grid(2, 2, Kind::EngineStarted, ""),
        grid(1, 1, Kind::EngineStarted, ""),
    ];
    assert_eq!(Folds::build(rows.iter(), 0, &BTreeSet::new()).folded(), 0);
}

fn kind_of(code: u8) -> Kind {
    match code % 3 {
        0 => Kind::Created,
        1 => Kind::Modified,
        _ => Kind::Deleted,
    }
}

proptest! {
    /// With every group expanded the grid shows exactly the raw rows; with
    /// none expanded the rows left are the raw rows minus the folded ones,
    /// and a group always keeps its head.
    #[test]
    fn expanding_all_groups_gives_back_exactly_the_raw_rows(
        steps in prop::collection::vec((0_u8..4, 0_u8..4, 0_u64..8), 1..80)
    ) {
        let mut ms = 0;
        let mut rows: Vec<GridRow> = Vec::new();
        for (at, (path, kind, gap)) in (1_i64..).zip(steps) {
            ms += gap;
            rows.push(grid(at, ms, kind_of(kind), &format!(r"C:\w\f{path}.txt")));
        }
        rows.reverse();
        let collapsed = Folds::build(rows.iter(), 0, &BTreeSet::new());
        let heads: BTreeSet<i64> = collapsed.heads().collect();
        let expanded = Folds::build(rows.iter(), 0, &heads);
        prop_assert_eq!(expanded.folded(), 0);
        let shown = rows
            .iter()
            .filter(|row| collapsed.of(row.id) != Fold::Folded)
            .count();
        prop_assert_eq!(
            u64::try_from(shown).unwrap() + collapsed.folded(),
            u64::try_from(rows.len()).unwrap()
        );
        // A folded row always has a head above it (towards the newest).
        for (at, row) in rows.iter().enumerate() {
            if collapsed.of(row.id) == Fold::Folded {
                let head_above = rows[..at]
                    .iter()
                    .any(|above| collapsed.is_head(above.id));
                prop_assert!(head_above, "row {} is folded with no head", row.id);
            }
        }
        // The room a row takes never shrinks towards the oldest, and a folded
        // row takes none.
        for row in 0..u64::try_from(rows.len()).unwrap() {
            let (here, next) = (collapsed.shown_before(row), collapsed.shown_before(row + 1));
            prop_assert_eq!(next - here, u64::from(!collapsed.is_folded(row)));
        }
        for row in 0..u64::try_from(rows.len()).unwrap() {
            prop_assert_eq!(
                collapsed.is_folded(row),
                collapsed.of(rows[usize::try_from(row).unwrap()].id) == Fold::Folded
            );
        }
    }
}

#[test]
fn oldest_first_the_head_sits_below_the_rows_folded_into_it() {
    use crate::order::Order;

    let rows = rows();
    // Shown oldest first, ids 1..=5 sit at 100..=104; 2 and 3 are folded, and
    // 4 (the newest of the group) is the head below them.
    let folds = Folds::build_ordered(
        rows.iter(),
        100,
        &BTreeSet::new(),
        Order::Ascending,
        peekbuddy_core::settings::DEFAULT_COALESCE_MS,
    );
    assert_eq!(folds.folded(), 2);
    assert_eq!(
        folds.of(4),
        Folds::build(rows.iter(), 0, &BTreeSet::new()).of(4)
    );
    for (row, folded) in [
        (100, false),
        (101, true),
        (102, true),
        (103, false),
        (104, false),
    ] {
        assert_eq!(folds.is_folded(row), folded, "row {row}");
    }
    assert_eq!(folds.hidden_before(101), 0);
    assert_eq!(folds.hidden_before(102), 1);
    assert_eq!(folds.hidden_before(103), 2);
    assert_eq!(folds.shown_before(103), 101);
    assert_eq!(folds.shown_before(10_000), 9_998);
    // Opened, nothing is folded.
    let open = BTreeSet::from([4]);
    let opened = Folds::build_ordered(
        rows.iter(),
        100,
        &open,
        Order::Ascending,
        peekbuddy_core::settings::DEFAULT_COALESCE_MS,
    );
    assert_eq!(opened.folded(), 0);
}

/// #645: the window of the setting decides: two changes of one file 300 ms
/// apart fold at 500 ms and do not at 50 ms.
#[test]
fn the_setting_is_the_window_of_a_group() {
    use crate::order::Order;

    let rows = [
        grid(2, 30, Kind::Modified, r"C:\w\a.txt"),
        grid(1, 0, Kind::Modified, r"C:\w\a.txt"),
    ];
    let folded = |window_ms| {
        Folds::build_ordered(
            rows.iter(),
            0,
            &BTreeSet::new(),
            Order::Descending,
            window_ms,
        )
        .folded()
    };
    assert_eq!(folded(500), 1);
    assert_eq!(folded(50), 0);
}

proptest! {
    /// #659: rows fed to the live deriver as they arrive at the newest end
    /// fold exactly as a derive of all of them at once.
    #[test]
    fn live_folds_fed_in_batches_fold_as_a_full_derive(
        steps in prop::collection::vec((0_u8..4, 0_u8..4, 0_u64..8), 1..80),
        cuts in prop::collection::vec(1_usize..20, 1..6),
    ) {
        let mut ms = 0;
        let mut oldest_first: Vec<GridRow> = Vec::new();
        for (at, (path, kind, gap)) in (1_i64..).zip(steps) {
            ms += gap;
            oldest_first.push(grid(at, ms, kind_of(kind), &format!(r"C:\w\f{path}.txt")));
        }
        let mut live = None;
        let mut held: usize = 0;
        for cut in cuts.iter().copied().chain(std::iter::once(usize::MAX)) {
            held = held.saturating_add(cut).min(oldest_first.len());
            let rows: Vec<GridRow> = oldest_first[..held].iter().rev().cloned().collect();
            super::LiveFolds::update(&mut live, rows.iter(), (1, 150));
            let folds = live
                .as_ref()
                .unwrap()
                .folds(rows.iter(), 0, &BTreeSet::new(), crate::order::Order::Descending);
            let full = Folds::build(rows.iter(), 0, &BTreeSet::new());
            for row in &rows {
                prop_assert_eq!(folds.of(row.id), full.of(row.id), "row {}", row.id);
            }
            prop_assert_eq!(folds.folded(), full.folded());
            if held == oldest_first.len() {
                break;
            }
        }
    }
}

/// #659: another generation (a new filter) or older rows derive again; a
/// newer batch is only fed.
#[test]
fn live_folds_start_again_for_another_view_or_older_rows() {
    let rows = rows();
    let mut live = None;
    super::LiveFolds::update(&mut live, rows[2..].iter(), (1, 150));
    super::LiveFolds::update(&mut live, rows.iter(), (1, 150));
    let folds = live.as_ref().unwrap().folds(
        rows.iter(),
        0,
        &BTreeSet::new(),
        crate::order::Order::Descending,
    );
    assert_eq!(
        folds.of(4),
        Fold::Head {
            kind: GroupKind::Coalesced,
            members: 3,
            expanded: false,
        }
    );
    // Another view: the rows it saw before do not count.
    super::LiveFolds::update(&mut live, rows[..1].iter(), (2, 150));
    let folds = live.as_ref().unwrap().folds(
        rows[..1].iter(),
        0,
        &BTreeSet::new(),
        crate::order::Order::Descending,
    );
    assert_eq!(folds.folded(), 0);
    // Nothing held: nothing kept.
    super::LiveFolds::update(&mut live, std::iter::empty(), (2, 150));
    assert!(live.is_none());
}
