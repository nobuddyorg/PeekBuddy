//! Heap allocations of the log screen per frame while scrolling (#66, F10,
//! #268).
//!
//! The UI pass of the log view runs frame after frame on a 10M-row log while
//! a scripted wheel moves the grid up and down inside the rows it holds, and
//! the allocations of this thread are counted. The same frames without the
//! view are counted too and subtracted, so what is left is what the viewer
//! and egui do for the screen, not what the test builds to drive it. Pages
//! arrive on the worker thread and are not part of a steady-state frame: the
//! test waits until the island stops growing before it counts.
//! It runs twice: the raw view, and the compact view over bursts of 500
//! changes to one file each (#655). A third run follows the newest rows in
//! the compact view while a tail batch lands in every frame (#659).
//! `harness = false`: libtest itself allocates.

use std::alloc::System;
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use peekbuddy_alloc::{CountingAlloc, answer_nextest_list, measure};
use peekbuddy_viewer::filterspec::FilterSpec;
use peekbuddy_viewer::source::fake::FakeLog;
use peekbuddy_viewer::view::LogView;

#[global_allocator]
static ALLOC: CountingAlloc<System> = CountingAlloc::new(System);

/// The budget `alloc.viewer_per_frame` in `perf/budgets.toml`.
const BUDGET: u64 = 1100;
/// The budget `alloc.viewer_compact_per_frame`: rows that land at the old
/// end still make the folds again, once per row (#655, #659).
const BUDGET_COMPACT: u64 = 6_500;
/// The budget `alloc.viewer_compact_tail_per_frame`: a frame in which a tail
/// batch lands in the compact view; the batch is fed, not derived again
/// (#659).
const BUDGET_TAIL: u64 = 2_000;
/// Frames of the tail run: each waits for the worker's batch.
const TAIL_FRAMES: u64 = 20;
const FRAMES: u64 = 200;

struct Screen {
    ctx: egui::Context,
    time: f64,
}

impl Screen {
    fn raw(&mut self, events: Vec<egui::Event>) -> egui::RawInput {
        self.time += 1.0 / 60.0;
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1100.0, 520.0),
            )),
            time: Some(self.time),
            events,
            ..egui::RawInput::default()
        }
    }

    fn wheel(lines: f32) -> Vec<egui::Event> {
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }]
    }

    fn frame(&mut self, view: &mut LogView, events: Vec<egui::Event>) {
        let raw = self.raw(events);
        let mut output = self.ctx.run_ui(raw, |ui| {
            view.logic();
            let _ = view.show(ui);
        });
        // The renderer would upload the textures; here nobody does.
        output.textures_delta.clear();
    }

    fn empty_frame(&mut self, events: Vec<egui::Event>) {
        let raw = self.raw(events);
        let mut output = self.ctx.run_ui(raw, |_ui| {});
        output.textures_delta.clear();
    }
}

fn main() -> ExitCode {
    if answer_nextest_list("alloc_viewer") {
        return ExitCode::SUCCESS;
    }
    let runs = [
        ("raw", None, BUDGET),
        ("compact, bursts of 500", Some(500), BUDGET_COMPACT),
    ];
    for (label, burst, budget) in runs {
        if run(label, burst, budget) == ExitCode::FAILURE {
            return ExitCode::FAILURE;
        }
    }
    run_tail()
}

/// Counts the allocations of frames in which a tail batch lands while the
/// compact view follows the newest rows: the groups are fed, not derived
/// again (#659).
fn run_tail() -> ExitCode {
    let log = FakeLog::new(100_000);
    log.bursts(500);
    let Ok(mut view) = LogView::new(
        log.clone(),
        Arc::new(|_| 0),
        Arc::new(|| {}),
        FilterSpec::default(),
        vec![String::from(r"C:\w")],
        &["time", "kind", "path"].map(String::from),
    ) else {
        return ExitCode::FAILURE;
    };
    view.set_compact(true);
    let mut screen = Screen {
        ctx: egui::Context::default(),
        time: 0.0,
    };
    screen.frame(
        &mut view,
        vec![egui::Event::PointerMoved(egui::pos2(500.0, 250.0))],
    );
    // The folded groups stand for many rows: the island fills until the
    // screen's rows are held, then stops.
    let deadline = Instant::now() + Duration::from_secs(60);
    let (mut steady, mut last) = (0, 0);
    while steady < 30 {
        screen.frame(&mut view, Vec::new());
        std::thread::sleep(Duration::from_millis(5));
        let held = view.held_rows();
        steady = if held == last && held > 0 {
            steady + 1
        } else {
            0
        };
        last = held;
        if Instant::now() > deadline {
            let _ = writeln!(std::io::stderr(), "alloc_viewer: the island never settled");
            return ExitCode::FAILURE;
        }
    }
    // A batch of 25 rows per frame; the tail polls every 250 ms while rows
    // keep coming. The batch is taken in without drawing, then one frame
    // draws it, as when the worker wakes the window.
    let batch = |screen: &mut Screen, view: &mut LogView, with_view: bool| {
        let before = view.held_rows();
        log.grow(25);
        let until = Instant::now() + Duration::from_secs(2);
        while view.held_rows() == before && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
            view.logic();
        }
        if with_view {
            screen.frame(view, Vec::new());
        } else {
            screen.empty_frame(Vec::new());
        }
    };
    let with_view = measure(3, TAIL_FRAMES, || batch(&mut screen, &mut view, true));
    let held = view.held_rows();
    let without = measure(3, TAIL_FRAMES, || batch(&mut screen, &mut view, false));
    let per_batch = with_view.allocs.saturating_sub(without.allocs) / TAIL_FRAMES;
    let _ = writeln!(
        std::io::stderr(),
        "alloc_viewer (compact, a tail batch each frame): {per_batch} allocations per frame \
         for the screen (budget {BUDGET_TAIL}); {held} rows held"
    );
    if per_batch > BUDGET_TAIL {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Counts the allocations per frame of the log screen; `burst` switches on
/// the compact view over groups of that many rows.
fn run(label: &str, burst: Option<i64>, budget: u64) -> ExitCode {
    let log = FakeLog::new(10_000_000);
    if let Some(rows) = burst {
        log.bursts(rows);
    }
    let Ok(mut view) = LogView::new(
        log,
        Arc::new(|_| 0),
        Arc::new(|| {}),
        FilterSpec::default(),
        vec![String::from(r"C:\w")],
        &["time", "kind", "path"].map(String::from),
    ) else {
        return ExitCode::FAILURE;
    };
    view.set_compact(burst.is_some());
    let mut screen = Screen {
        ctx: egui::Context::default(),
        time: 0.0,
    };
    // Put the pointer over the grid, then scroll down through ten pages and
    // wait until the island stops growing.
    screen.frame(
        &mut view,
        vec![egui::Event::PointerMoved(egui::pos2(500.0, 250.0))],
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut steady = 0;
    let mut last = 0;
    while steady < 30 {
        screen.frame(&mut view, Screen::wheel(-3.0));
        std::thread::sleep(Duration::from_millis(2));
        let held = view.held_rows();
        steady = if held == last && held > 0 {
            steady + 1
        } else {
            0
        };
        last = held;
        if Instant::now() > deadline {
            let _ = writeln!(std::io::stderr(), "alloc_viewer: the island never settled");
            return ExitCode::FAILURE;
        }
        if screen.time > 60.0 * 5.0 {
            break;
        }
    }
    // Back and forth inside the rows that are held: one line down, one up.
    let mut direction = -1.0f32;
    let with_view = measure(30, FRAMES, || {
        direction = -direction;
        screen.frame(&mut view, Screen::wheel(direction));
    });
    let without = measure(30, FRAMES, || {
        direction = -direction;
        screen.empty_frame(Screen::wheel(direction));
    });
    let per_frame = with_view.allocs.saturating_sub(without.allocs) / FRAMES;
    let _ = writeln!(
        std::io::stderr(),
        "alloc_viewer ({label}): {} allocations per frame with the log screen, {} without \
         (the test's own); {per_frame} for the screen (budget {budget}); {} rows held",
        with_view.allocs / FRAMES,
        without.allocs / FRAMES,
        view.held_rows()
    );
    if per_frame > budget {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
