//! What a start reads of the segments (#665): a sealed segment whose file
//! still has the size of its seal is taken from the catalog, without reading
//! its event table; a replaced or damaged one is still noticed. A test binary
//! of its own, because it counts the files `describe` read in this process.
#![expect(clippy::unwrap_used, reason = "tests unwrap")]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::catalog::{Catalog, describe_count};
use peekbuddy_store::retention::{Caps, NoViewer};
use peekbuddy_store::segment::{DayFn, DayKey, Rotation};
use peekbuddy_store::writer::{SegmentsConfig, Writer};

const DAY: u64 = 864_000_000_000;

fn event(ts: u64) -> Event {
    Event {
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
    }
}

fn batch(timestamps: &[u64]) -> Batch {
    let mut batch = Batch::with_capacity(timestamps.len() + 1, 8192);
    for &ts in timestamps {
        let name: Vec<u16> = format!("file{ts}.txt").encode_utf16().collect();
        batch.push(event(ts), &name).unwrap();
    }
    batch
}

fn days() -> DayFn {
    Arc::new(|ts| DayKey {
        year: 2026,
        month: 10,
        day: u8::try_from(1 + ts / DAY).unwrap_or(28).min(28),
    })
}

fn open(dir: &Path, now: u64) -> (Writer, Vec<String>) {
    let (writer, skipped) = Writer::open_segments(
        SegmentsConfig {
            rotation: Rotation {
                dir: dir.to_path_buf(),
                day_of: days(),
                size_cap: u64::MAX,
            },
            caps: Caps::default(),
            retire: Arc::new(NoViewer),
        },
        now,
    )
    .unwrap();
    (writer, skipped.into_iter().map(|s| s.file).collect())
}

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_start_reads_only_the_segments_it_cannot_trust() {
    let dir = Dir(std::env::temp_dir().join(format!("pb-start-scan-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&dir.0);
    std::fs::create_dir_all(&dir.0).unwrap();

    // Three days: two sealed segments and the open one.
    {
        let (mut writer, _) = open(&dir.0, 10);
        for day in 0..3 {
            writer
                .write(&[batch(&[day * DAY + 10, day * DAY + 20])], &[])
                .unwrap();
        }
        writer.wait_background();
    }
    let catalog = Catalog::open(&dir.0.join("catalog.db")).unwrap();
    let rows = catalog.list().unwrap();
    assert_eq!(rows.iter().filter(|row| row.sealed).count(), 2, "{rows:?}");

    // The next start reads the open segment only.
    let before = describe_count();
    {
        let (mut writer, skipped) = open(&dir.0, 2 * DAY + 30);
        assert_eq!(skipped, Vec::<String>::new());
        writer.wait_background();
    }
    assert_eq!(
        describe_count() - before,
        1,
        "only the open segment is read"
    );
    // The sealed rows are as they were; the open one now has its rows (its
    // catalog row is written when a writer opens it, #613).
    let after = catalog.list().unwrap();
    assert_eq!(after[..2], rows[..2], "the sealed rows are kept");
    assert_eq!(after[2].rows, 3);

    // A sealed file that is not what the catalog sealed (another size) is
    // read again, and a damaged one is reported.
    let oldest = rows.first().unwrap().file.clone();
    std::fs::write(dir.0.join(&oldest), b"not a segment any more").unwrap();
    let before = describe_count();
    let (_writer, skipped) = open(&dir.0, 2 * DAY + 40);
    assert_eq!(describe_count() - before, 2);
    assert_eq!(skipped, [oldest]);
}
