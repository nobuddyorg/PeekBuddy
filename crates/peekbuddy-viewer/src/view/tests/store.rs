//! The view over real segment files (#613): a log written by a writer that
//! is still open, whose catalog row is behind the file.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui_kittest::Harness;
use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
use peekbuddy_store::batch::Batch;
use peekbuddy_store::retention::{Caps, NoViewer};
use peekbuddy_store::segment::{DayKey, Rotation};
use peekbuddy_store::writer::{RootInfo, SegmentsConfig, VolInfo, Writer};

use super::{App, app, settle, until};
use crate::filterspec::FilterSpec;
use crate::source::{PageSource, StoreSource};
use crate::timeline::{Extent, PAGE};

struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pb-view-{tag}-{}", std::process::id()));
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

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn event(ts: u64) -> Event {
    Event {
        ts,
        qpc: ts,
        src_ts: 0,
        source: Source::Rdcw,
        kind: Kind::Modified,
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
        root: RootIdx(0),
        name: NameRef::EMPTY,
        name_kind: NameKind::Long,
        flags: Flags::NONE,
    }
}

/// A writer over `dir`, opened as the engine opens it.
fn open_writer(dir: &Path) -> Writer {
    let config = SegmentsConfig {
        rotation: Rotation {
            dir: dir.to_path_buf(),
            day_of: Arc::new(|_| DayKey {
                year: 2026,
                month: 11,
                day: 1,
            }),
            size_cap: u64::MAX,
        },
        caps: Caps::default(),
        retire: Arc::new(NoViewer),
    };
    let (mut writer, _) = Writer::open_segments(config, 1).unwrap();
    writer
        .register_root(&RootInfo {
            idx: RootIdx(0),
            vol: VolInfo {
                guid: String::from("vol-1"),
                serial: 1,
                letter: Some(String::from("C:")),
                journal_id: None,
            },
            path: units(r"\\?\C:\w"),
            recursive: true,
        })
        .unwrap();
    writer
}

/// Writes the rows `from..from + rows`, one file each.
fn write(writer: &mut Writer, from: u64, rows: u64) {
    let mut batch = Batch::with_capacity(8_192, 1 << 20);
    for index in from..from + rows {
        batch
            .push(event(1 + index), &units(&format!("f{index}.txt")))
            .unwrap();
    }
    writer.write(&[batch], &[]).unwrap();
}

fn store_app(dir: &Dir) -> (Harness<'static, App>, Extent) {
    let source = Arc::new(StoreSource::new(&dir.0));
    let extent = source.extent().unwrap().unwrap();
    let harness = app(
        source as Arc<dyn PageSource>,
        FilterSpec::default(),
        &["time", "kind", "path"],
    );
    (harness, extent)
}

#[test]
fn end_reaches_the_first_row_of_a_log_written_in_one_session() {
    let dir = Dir::new("one-session");
    let mut writer = open_writer(&dir.0);
    write(&mut writer, 0, 5_000);
    let (mut harness, extent) = store_app(&dir);
    assert!(extent.span() >= 5_000, "{extent:?}");
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    assert_eq!(harness.state().view.timeline.total(), extent.span());

    harness.key_press(egui::Key::End);
    settle(&mut harness);
    let last = extent.span() - 1;
    assert_eq!(harness.state().view.selection.cursor(), Some(last));
    until(&mut harness, "the oldest row", |v| {
        v.timeline.row_at(last).is_some()
    });
    assert_eq!(
        harness.state().view.timeline.row_at(last).map(|r| r.id),
        Some(extent.oldest)
    );
    writer.wait_background();
}

#[test]
fn a_seek_into_rows_newer_than_the_catalog_lands_on_the_right_id() {
    let dir = Dir::new("stale-catalog");
    let mut first = open_writer(&dir.0);
    write(&mut first, 0, 2_000);
    first.wait_background();
    drop(first);
    // The catalog now holds the first session; the rows below are newer.
    let mut second = open_writer(&dir.0);
    write(&mut second, 2_000, 6_000);
    let (mut harness, extent) = store_app(&dir);
    assert!(extent.span() >= 8_000, "{extent:?}");
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);

    let target = extent.span() / 2;
    harness.state_mut().view.scroll_to = Some((target, egui::Align::TOP));
    until(&mut harness, "the island at the target", |v| {
        v.timeline.row_at(target).is_some()
    });
    assert_eq!(
        harness.state().view.timeline.row_at(target).map(|r| r.id),
        Some(extent.newest - i64::try_from(target).unwrap())
    );
    second.wait_background();
}
