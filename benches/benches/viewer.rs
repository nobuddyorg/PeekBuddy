//! Frame time of the log grid under a scripted scroll (#347, F9, F11).
//!
//! The UI pass of the log screen runs frame after frame on a 10M-row log
//! while a scripted mouse wheel sweeps the grid down and back up, pages
//! arriving from the worker thread as the island moves. Criterion measures
//! one number per bench, so the two benches below measure a percentile of
//! the frame time: each sample runs `iters` frames and reports the 95th
//! (or 99th) percentile of them as the time of one iteration. The A/B gate
//! of `cargo xtask bench-ab` compares them like any other bench.
//!
//! The frame is the UI pass only, with the textures dropped: the hosted
//! runners have no GPU, so the rasteriser is not part of the number (F12).
//!
//! `viewer/compact_scroll_frame_p95` runs the same script in the compact
//! view over bursts of 500 changes to one file each (#655).
//!
//! `viewer/folds_build_12800` derives the folds of a full island of 12,800
//! rows from nothing, as the compact view does when rows land at the old
//! end; `viewer/folds_feed_200_on_12800` takes a tail batch of 200 rows into
//! the live folds of such an island (#659).

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use peekbuddy_viewer::compact::{Folds, LiveFolds};
use peekbuddy_viewer::filterspec::FilterSpec;
use peekbuddy_viewer::order::Order;
use peekbuddy_viewer::rows::GridRow;
use peekbuddy_viewer::source::fake::FakeLog;
use peekbuddy_viewer::view::LogView;

/// `rows` grid rows, newest first, in bursts of 50 changes to one file.
fn burst_rows(rows: i64) -> Vec<GridRow> {
    (1..=rows)
        .rev()
        .map(|id| {
            let mut row = FakeLog::row(id);
            row.path = format!(r"C:\w\f{}.txt", id / 50).encode_utf16().collect();
            GridRow::new(row, &|_| 0)
        })
        .collect()
}

/// The folds of a full island, derived from nothing and fed a tail batch.
fn folds(c: &mut Criterion) {
    let mut group = c.benchmark_group("viewer");
    let rows = burst_rows(12_800);
    let none = BTreeSet::new();
    group.bench_function("folds_build_12800", |b| {
        b.iter(|| Folds::build_ordered(rows.iter(), 0, &none, Order::Descending, 150));
    });
    let mut live = None;
    LiveFolds::update(&mut live, rows.iter().skip(200), (1, 150));
    group.bench_function("folds_feed_200_on_12800", |b| {
        b.iter_batched(
            || live.clone(),
            |mut fed| {
                LiveFolds::update(&mut fed, rows.iter(), (1, 150));
                fed.map(|kept| kept.folds(rows.iter(), 0, &none, Order::Descending))
            },
            BatchSize::LargeInput,
        );
    });
    group.finish();
}

/// Frames of one sweep in one direction.
const SWEEP: u64 = 400;

struct Screen {
    ctx: egui::Context,
    view: LogView,
    time: f64,
    frames: u64,
}

impl Screen {
    fn new(burst: Option<i64>) -> Option<Self> {
        let log = FakeLog::new(10_000_000);
        if let Some(rows) = burst {
            log.bursts(rows);
        }
        let mut view = LogView::new(
            log,
            Arc::new(|_| 0),
            Arc::new(|| {}),
            FilterSpec::default(),
            vec![String::from(r"C:\w")],
            &["time", "kind", "path"].map(String::from),
        )
        .ok()?;
        view.set_compact(burst.is_some());
        let mut screen = Self {
            ctx: egui::Context::default(),
            view,
            time: 0.0,
            frames: 0,
        };
        // The pointer over the grid and the first page in.
        screen.frame(vec![egui::Event::PointerMoved(egui::pos2(500.0, 250.0))]);
        for _ in 0..50 {
            screen.frame(Vec::new());
            std::thread::sleep(Duration::from_millis(2));
        }
        Some(screen)
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        self.time += 1.0 / 60.0;
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1100.0, 520.0),
            )),
            time: Some(self.time),
            events,
            ..egui::RawInput::default()
        };
        let view = &mut self.view;
        let mut output = self.ctx.run_ui(raw, |ui| {
            view.logic();
            let _ = view.show(ui);
        });
        // The renderer would upload the textures; here nobody does.
        output.textures_delta.clear();
        self.frames += 1;
    }

    /// One frame of the script: three lines of wheel per frame, down for
    /// `SWEEP` frames, then up again.
    fn scroll_frame(&mut self) -> Duration {
        let down = (self.frames / SWEEP).is_multiple_of(2);
        let lines = if down { -3.0 } else { 3.0 };
        let events = vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }];
        let start = Instant::now();
        self.frame(events);
        start.elapsed()
    }
}

/// The time at `permille` thousandths of the sorted frame times.
fn percentile(sorted: &[Duration], permille: usize) -> Duration {
    let last = sorted.len().saturating_sub(1);
    sorted
        .get((last * permille).div_ceil(1000).min(last))
        .copied()
        .unwrap_or_default()
}

fn scroll(c: &mut Criterion) {
    let mut group = c.benchmark_group("viewer");
    let runs = [
        (None, "scroll_frame_p95", 950),
        (None, "scroll_frame_p99", 990),
        (Some(500), "compact_scroll_frame_p95", 950),
    ];
    let mut screens: Vec<(Option<i64>, Screen)> = Vec::new();
    for (burst, name, permille) in runs {
        if !screens.iter().any(|(made, _)| *made == burst) {
            let Some(screen) = Screen::new(burst) else {
                return;
            };
            screens.push((burst, screen));
        }
        let Some((_, screen)) = screens.iter_mut().find(|(made, _)| *made == burst) else {
            return;
        };
        group.bench_function(name, |b| {
            b.iter_custom(|iters| {
                let mut frames: Vec<Duration> = (0..iters).map(|_| screen.scroll_frame()).collect();
                frames.sort();
                let per_frame = percentile(&frames, permille);
                per_frame * u32::try_from(iters).unwrap_or(u32::MAX)
            });
        });
    }
    group.finish();
}

criterion_group!(benches, scroll, folds);
criterion_main!(benches);
