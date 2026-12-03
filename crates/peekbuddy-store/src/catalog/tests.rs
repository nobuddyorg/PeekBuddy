use super::*;

fn row(file: &str, first: i64, last: i64, sealed: bool) -> SegmentRow {
    SegmentRow {
        file: file.to_owned(),
        first_id: first,
        last_id: last,
        first_ts: first * 10,
        last_ts: last * 10,
        rows: last - first + 1,
        bytes: 1000,
        sealed,
        schema_version: 1,
        purge_pending: false,
    }
}

#[test]
fn segment_names_are_recognised_exactly() {
    for good in [
        "events-2026-10-26.db",
        "events-2026-10-26.1.db",
        "events-2026-10-26.12.db",
    ] {
        assert!(is_segment_name(good), "{good}");
    }
    for bad in [
        "events-2026-10-26.db-wal",
        "events-2026-10-26.db-shm",
        "events-2026-1-26.db",
        "events-2026-10-26..db",
        "events-2026-10-26.x.db",
        "event-2026-10-26.db",
        "20261026.db",
        "catalog.db",
        "events-2026-10-26.1.2.db",
        "",
    ] {
        assert!(!is_segment_name(bad), "{bad}");
    }
}

#[test]
fn the_catalog_keeps_ranges_oldest_first_and_continues_the_ids() {
    let catalog = Catalog::open_in_memory().unwrap();
    assert_eq!(catalog.next_id().unwrap(), 1);
    catalog
        .put(&row("events-2026-10-02.db", 101, 150, false))
        .unwrap();
    catalog
        .put(&row("events-2026-10-01.db", 1, 100, true))
        .unwrap();
    let all = catalog.list().unwrap();
    assert_eq!(
        all.iter().map(|r| r.file.as_str()).collect::<Vec<_>>(),
        ["events-2026-10-01.db", "events-2026-10-02.db"]
    );
    assert_eq!(catalog.next_id().unwrap(), 151);
    assert_eq!(
        catalog
            .newest_first()
            .unwrap()
            .first()
            .map(|r| r.file.as_str()),
        Some("events-2026-10-02.db")
    );
    catalog.seal("events-2026-10-02.db", 4096).unwrap();
    let sealed = catalog.get("events-2026-10-02.db").unwrap().unwrap();
    assert!(sealed.sealed);
    assert_eq!(sealed.bytes, 4096);
    catalog.defer_purge("events-2026-10-01.db").unwrap();
    assert!(
        catalog
            .get("events-2026-10-01.db")
            .unwrap()
            .unwrap()
            .purge_pending
    );
    catalog.remove("events-2026-10-01.db").unwrap();
    assert_eq!(catalog.list().unwrap().len(), 1);
    assert!(catalog.get("nope.db").unwrap().is_none());
}

#[test]
fn a_catalog_from_a_newer_build_is_refused() {
    let dir = std::env::temp_dir().join(format!("pb-catalog-new-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("catalog.db");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA user_version = 99;").unwrap();
    }
    assert!(matches!(
        Catalog::open(&path),
        Err(CatalogError::TooNew(99))
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pb-scan-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_scan_describes_good_files_and_reports_every_bad_one() {
    let dir = scratch("mixed");
    // A good segment with three events.
    let good = dir.join("events-2026-10-01.db");
    let conn = crate::schema::open(&good).unwrap();
    for id in 1..=3_i64 {
        conn.execute(
            "INSERT INTO event (id, ts, kind, source, raw_mask, node_id, is_dir, vol_id, root_id, flags) \
             VALUES (?1, ?2, 0, 0, 1, 0, 0, 0, 0, 0)",
            params![id, id * 100],
        )
        .unwrap();
    }
    drop(conn);
    // A foreign database, a truncated file, a file with a segment name that
    // is garbage, and files that are not segment names at all.
    let foreign = dir.join("events-2026-10-02.db");
    let conn = Connection::open(&foreign).unwrap();
    conn.execute_batch("CREATE TABLE x (a); PRAGMA application_id = 1234;")
        .unwrap();
    drop(conn);
    std::fs::write(
        dir.join("events-2026-10-03.db"),
        b"this is not sqlite at all",
    )
    .unwrap();
    let truncated = std::fs::read(&good).unwrap();
    std::fs::write(
        dir.join("events-2026-10-04.db"),
        &truncated[..truncated.len() / 3],
    )
    .unwrap();
    std::fs::write(dir.join("notes.txt"), b"hello").unwrap();
    std::fs::write(dir.join("events-2026-10-01.db-wal"), b"").unwrap();

    let scan = scan(&dir).unwrap();
    assert_eq!(scan.segments.len(), 1);
    let first = &scan.segments[0];
    assert_eq!(first.file, "events-2026-10-01.db");
    assert_eq!((first.first_id, first.last_id, first.rows), (1, 3, 3));
    assert_eq!((first.first_ts, first.last_ts), (100, 300));
    let skipped: Vec<&str> = scan.skipped.iter().map(|s| s.file.as_str()).collect();
    assert_eq!(
        skipped,
        [
            "events-2026-10-02.db",
            "events-2026-10-03.db",
            "events-2026-10-04.db"
        ]
    );
    assert!(
        scan.skipped[0].reason.contains("foreign application_id"),
        "{:?}",
        scan.skipped
    );
    // The skipped files were not touched.
    assert!(dir.join("events-2026-10-03.db").exists());
    assert_eq!(std::fs::read(dir.join("notes.txt")).unwrap(), b"hello");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn catalog_errors_say_what_happened() {
    let newer = CatalogError::TooNew(99).to_string();
    assert!(
        newer.starts_with("catalog.db is version 99; this build reads "),
        "{newer}"
    );
    let sqlite = CatalogError::Sqlite(rusqlite::Error::InvalidQuery).to_string();
    assert!(sqlite.starts_with("SQLite error: "), "{sqlite}");
}

#[test]
fn a_date_of_the_wrong_length_is_not_a_segment_name() {
    // Every position is a digit or the right dash, only the length is off.
    for bad in ["events-2026-10-2.db", "events-2026-10-266.db"] {
        assert!(!is_segment_name(bad), "{bad}");
    }
}

#[test]
fn a_segment_from_a_newer_schema_is_refused_by_describe() {
    let dir = scratch("newer-schema");
    let path = dir.join("events-2026-10-03.db");
    let conn = crate::schema::open(&path).unwrap();
    conn.execute_batch(&format!(
        "PRAGMA user_version = {};",
        i64::from(SCHEMA_VERSION) + 1
    ))
    .unwrap();
    drop(conn);
    let error = describe(&path).unwrap_err();
    assert!(error.contains("newer than this build"), "{error}");
    // The current version is described.
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))
        .unwrap();
    drop(conn);
    assert_eq!(describe(&path).unwrap().rows, 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn catalog_with_user_version(tag: &str, version: i64) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("pb-catalog-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("catalog.db");
    drop(Catalog::open(&path).unwrap());
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch(&format!("PRAGMA user_version = {version};"))
        .unwrap();
    (dir, path)
}

#[test]
fn a_reader_opens_a_current_catalog_read_only() {
    let (dir, path) = catalog_with_user_version("read-current", CATALOG_VERSION);
    let catalog = Catalog::open_for_reading(&path).unwrap();
    // The connection cannot write: that is what keeps it out of the way.
    assert!(
        catalog
            .put(&row("events-2026-10-26.db", 1, 5, true))
            .is_err()
    );
    assert_eq!(catalog.list().unwrap(), []);
    drop(catalog);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_reader_refuses_a_newer_catalog_and_upgrades_an_older_one() {
    let (dir, path) = catalog_with_user_version("read-newer", CATALOG_VERSION + 1);
    assert!(matches!(
        Catalog::open_for_reading(&path),
        Err(CatalogError::TooNew(version)) if version == CATALOG_VERSION + 1
    ));
    std::fs::remove_dir_all(&dir).unwrap();

    let (dir, path) = catalog_with_user_version("read-older", CATALOG_VERSION - 1);
    // The writer's open brings it forward, and that connection can write.
    let catalog = Catalog::open_for_reading(&path).unwrap();
    catalog
        .put(&row("events-2026-10-26.db", 1, 5, true))
        .unwrap();
    let version: i64 = catalog
        .conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, CATALOG_VERSION);
    drop(catalog);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A segment written by the writer, one row for each time.
fn written(dir: &Path, name: &str, times: &[u64]) -> PathBuf {
    use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};

    let path = dir.join(name);
    let mut writer = crate::writer::Writer::open(&path).unwrap();
    for chunk in times.chunks(7) {
        let mut batch = crate::batch::Batch::with_capacity(chunk.len(), 4_096);
        for &ts in chunk {
            let file: Vec<u16> = format!("file{ts}.txt").encode_utf16().collect();
            let event = Event {
                ts,
                qpc: ts,
                src_ts: 0,
                source: Source::Rdcw,
                kind: Kind::Created,
                raw_mask: 1,
                source_info: 0,
                is_dir: false,
                size: 1,
                attrs: 0x20,
                reparse_tag: 0,
                file_id: u128::from(ts),
                parent_file_id: 5,
                usn: 0,
                vol: VolIdx(0),
                root: RootIdx::NONE,
                name: NameRef::EMPTY,
                name_kind: NameKind::Long,
                flags: Flags::NONE,
            };
            batch.push(event, &file).unwrap();
        }
        writer.write(&[batch], &[]).unwrap();
    }
    path
}

/// The counts of the hours give what the event table gives, without it
/// (#665); for a clock that went back they give a span around the rows.
#[test]
fn the_extent_of_the_stats_is_that_of_the_events() {
    let dir = scratch("extent");
    let hour = u64::try_from(TICKS_PER_HOUR).unwrap();
    let start = 500 * hour + 12_345;
    for (name, times) in [
        ("one.db", vec![start]),
        ("minutes.db", (0..50).map(|n| start + n * 1_000).collect()),
        (
            "hours.db",
            (0..50).map(|n| start + n * hour / 3).collect::<Vec<_>>(),
        ),
    ] {
        let conn = Connection::open(written(&dir, name, &times)).unwrap();
        assert_eq!(
            extent_of_stats(&conn),
            Some(extent_of_events(&conn).unwrap()),
            "{name}"
        );
    }
    // The clock was set back by three hours in the middle, and on again.
    let times: Vec<u64> = (0..30)
        .map(|n| start + n * 1_000 - if (10..20).contains(&n) { 3 * hour } else { 0 })
        .chain([start + 5 * hour, start + 60_000])
        .collect();
    let conn = Connection::open(written(&dir, "clock.db", &times)).unwrap();
    let (quick, exact) = (
        extent_of_stats(&conn).unwrap(),
        extent_of_events(&conn).unwrap(),
    );
    assert_eq!(
        (quick.rows, quick.first_id, quick.last_id),
        (exact.rows, exact.first_id, exact.last_id)
    );
    assert!(quick.first_ts <= exact.first_ts, "{quick:?} {exact:?}");
    assert!(quick.last_ts >= exact.last_ts, "{quick:?} {exact:?}");
    assert!(exact.first_ts - quick.first_ts < TICKS_PER_HOUR);
    assert!(quick.last_ts - exact.last_ts < TICKS_PER_HOUR);
    drop(conn);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Counts that do not fit the ids are not believed: the table is read, as
/// before.
#[test]
fn counts_that_do_not_fit_the_ids_are_not_believed() {
    let dir = scratch("extent-unfit");
    let times: Vec<u64> = (1..=20).collect();
    for (name, damage, rows) in [
        ("fewer.db", "DELETE FROM event WHERE id = 20", 19),
        ("none.db", "DELETE FROM stats", 20),
        ("more.db", "UPDATE stats SET n = n + 1", 20),
        ("gone.db", "DROP TABLE stats", 20),
        ("empty.db", "DELETE FROM event", 0),
    ] {
        let path = written(&dir, name, &times);
        let conn = Connection::open(&path).unwrap();
        assert!(extent_of_stats(&conn).is_some(), "{name}");
        conn.execute_batch(damage).unwrap();
        assert_eq!(extent_of_stats(&conn), None, "{name}");
        drop(conn);
        assert_eq!(describe(&path).unwrap().rows, rows, "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
