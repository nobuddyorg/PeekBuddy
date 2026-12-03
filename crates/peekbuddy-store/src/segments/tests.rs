use super::*;

fn previous() -> SegmentRow {
    SegmentRow {
        file: String::from("events-2026-10-25.db"),
        first_id: 11,
        last_id: 60,
        first_ts: 100,
        last_ts: 200,
        rows: 50,
        bytes: 8192,
        sealed: false,
        schema_version: 1,
        purge_pending: false,
    }
}

#[test]
fn the_rotation_row_names_the_new_file_and_the_range_it_follows() {
    let row = rotated_row(300, &previous(), "events-2026-10-26.db");
    assert_eq!(row.event.kind, Kind::SegmentRotated);
    assert_eq!(row.event.source, Source::System);
    assert_eq!(row.event.root, RootIdx::NONE);
    assert_eq!((row.event.usn, row.event.size), (60, 50));
    assert_eq!(row.event.file_id, 8192);
    assert_eq!(String::from_utf16_lossy(&row.name), "events-2026-10-26.db");
}

#[test]
fn the_purge_row_carries_the_id_range_rows_and_bytes() {
    let row = purged_row(400, &previous());
    assert_eq!(row.event.kind, Kind::RetentionPurged);
    assert_eq!(row.event.usn, 11);
    assert_eq!((row.event.size, row.event.file_id), (50, 8192));
    assert_eq!(String::from_utf16_lossy(&row.name), "events-2026-10-25.db");
}

#[test]
fn a_seal_context_shows_its_directory_and_caps_in_debug_output() {
    use crate::retention::{Caps, NoViewer};

    let context = SealContext {
        dir: PathBuf::from("data-dir-name"),
        catalog: Arc::new(Mutex::new(Catalog::open_in_memory().unwrap())),
        caps: Caps {
            max_age_days: Some(7),
            max_total_bytes: None,
            max_rows: None,
        },
        retire: Arc::new(NoViewer),
        system: Arc::default(),
    };
    let text = format!("{context:?}");
    assert!(text.contains("SealContext"), "{text}");
    assert!(text.contains("data-dir-name"), "{text}");
    assert!(text.contains("max_age_days: Some(7)"), "{text}");
}

/// The size of the file is asked for at once, and then once for every 256 KiB
/// of the cap in rows: 4,096 at the default and at most, each row at a small
/// one.
#[test]
fn the_size_of_a_file_is_asked_for_every_few_thousand_rows() {
    for (cap, every) in [
        (crate::segment::DEFAULT_SIZE_CAP, 4_096),
        (u64::MAX, 4_096),
        (64 << 20, 256),
        (256 << 10, 1),
        (0, 1),
    ] {
        assert_eq!(size_check_rows(cap), every, "{cap}");
        let mut state = SegmentState {
            rotation: Rotation {
                dir: PathBuf::new(),
                day_of: Arc::new(|_| DayKey {
                    year: 2026,
                    month: 12,
                    day: 3,
                }),
                size_cap: cap,
            },
            context: SealContext {
                dir: PathBuf::new(),
                catalog: Arc::new(Mutex::new(Catalog::open_in_memory().unwrap())),
                caps: Caps::default(),
                retire: Arc::new(retention::NoViewer),
                system: Arc::default(),
            },
            file: String::new(),
            day: DayKey {
                year: 2026,
                month: 12,
                day: 3,
            },
            first_id: 1,
            first_ts: 0,
            last_ts: 0,
            sized_at: None,
            sealers: Vec::new(),
        };
        assert!(state.size_due(100), "the first time, {cap}");
        assert!(!state.size_due(100 + every - 1) || every == 1, "{cap}");
        assert!(state.size_due(100 + 2 * every), "{cap}");
        assert!(!state.size_due(100 + 2 * every), "asked just now, {cap}");
    }
}
