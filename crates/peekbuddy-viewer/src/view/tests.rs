use std::sync::Arc;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use peekbuddy_core::query::{CancelFlag, Filter, Page, PageRequest};

use super::{Col, LogView, Phase, ViewEvent, columns_from, group_digits};
use crate::filterspec::{FilterSpec, PatternKind};
use crate::source::PageSource;
use crate::source::fake::FakeLog;
use crate::timeline::{Extent, MAX_ROWS, PAGE};

mod store;

struct App {
    view: LogView,
    event: Option<ViewEvent>,
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn app(source: Arc<dyn PageSource>, spec: FilterSpec, columns: &[&str]) -> Harness<'static, App> {
    let view = LogView::new(
        source,
        Arc::new(|_| 0),
        Arc::new(|| {}),
        spec,
        vec![String::from("C:\\w")],
        &names(columns),
    )
    .unwrap();
    Harness::builder()
        .with_size(egui::vec2(1100.0, 520.0))
        .build_ui_state(
            |ui, app: &mut App| {
                app.view.logic();
                for event in app.view.show(ui) {
                    app.event = Some(event);
                }
            },
            App { view, event: None },
        )
}

fn log_app(log: &Arc<FakeLog>) -> Harness<'static, App> {
    app(
        Arc::clone(log) as Arc<dyn PageSource>,
        FilterSpec::default(),
        &["time", "kind", "path"],
    )
}

/// Steps frames until `done`, giving the worker thread time to answer.
#[track_caller]
fn until(harness: &mut Harness<'static, App>, what: &str, done: impl Fn(&LogView) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        harness.step();
        if done(&harness.state().view) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Right-clicks the row `row` until the item `item` of its menu is on
/// screen. A menu can close when rows arrive from the worker thread between
/// two frames, so one click is not always enough on a slow runner.
#[track_caller]
fn open_menu(harness: &mut Harness<'static, App>, row: &str, item: &str) {
    for _ in 0..10 {
        harness.get_by_label(row).click_secondary();
        harness.run_steps(4);
        if harness.query_by_label(item).is_some() {
            return;
        }
        harness.run_steps(2);
    }
    // Fails with the tree of the screen, which shows why there is no menu.
    harness.get_by_label(item);
}

/// Lets the worker thread answer everything that is outstanding (the hidden
/// count, the extent) before a test clicks: an answer that arrives between
/// the lookup of a row and the click can move the row under the pointer.
fn settle(harness: &mut Harness<'static, App>) {
    let end = Instant::now() + Duration::from_millis(400);
    while Instant::now() < end {
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    harness.step();
}

#[test]
fn the_first_page_appears_and_only_it_is_held() {
    let log = FakeLog::new(10_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.step();
    harness.get_by_label("f10000.txt");
    harness.get_by_label("Time");
    harness.get_by_label("about 10 000 events");
    assert!(harness.state().view.first_page_ready());
    assert_eq!(harness.state().view.phase(), &Phase::Ready);
}

#[test]
fn an_empty_log_says_so_and_the_first_rows_arrive_through_the_tail() {
    let log = FakeLog::new(0);
    let mut harness = log_app(&log);
    until(&mut harness, "the empty state", LogView::first_page_ready);
    harness.step();
    harness.get_by_label_contains("No events recorded yet");
    log.grow(3);
    until(&mut harness, "the tail", |v| v.held_rows() == 3);
    harness.step();
    harness.get_by_label("f3.txt");
    assert!(
        harness
            .query_by_label_contains("No events recorded yet")
            .is_none()
    );
}

#[test]
fn new_rows_appear_at_the_top_while_following() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    log.grow(2);
    until(&mut harness, "the tail", |v| v.held_rows() == PAGE + 2);
    harness.step();
    harness.get_by_label("f1002.txt");
    assert!(harness.state().view.follow.is_following());
    assert!(harness.query_by_label_contains("new event").is_none());
}

/// #664: while another tab is shown the tail takes no rows; back on the Log
/// tab, a view that followed shows the newest rows again, with no pill.
#[test]
fn a_hidden_log_takes_no_rows_and_catches_up_when_shown() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.state_mut().view.set_shown(false);
    harness.step();
    log.grow(3);
    for _ in 0..200 {
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        harness.state().view.held_rows(),
        PAGE,
        "no rows while hidden"
    );
    harness.state_mut().view.set_shown(true);
    until(&mut harness, "the newest rows", |v| {
        v.timeline.row_at(0).is_some_and(|row| row.id == 1_003)
    });
    harness.step();
    assert!(harness.state().view.follow.is_following());
    assert!(harness.query_by_label_contains("new event").is_none());
}

#[test]
fn scrolled_away_the_grid_counts_and_the_pill_goes_back() {
    let log = FakeLog::new(5_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    // The user scrolls far away.
    harness.state_mut().view.scroll_to = Some((2_500, egui::Align::TOP));
    until(&mut harness, "the pause", |v| !v.follow.is_following());
    until(&mut harness, "the island at the target", |v| {
        v.timeline.row_at(2_500).is_some()
    });
    let id_at = |harness: &Harness<'static, App>| {
        harness
            .state()
            .view
            .timeline
            .row_at(2_500)
            .map(|row| row.id)
    };
    let before = id_at(&harness);
    assert_eq!(before, Some(5_000 - 2_500));
    log.grow(5);
    until(&mut harness, "five counted rows", |v| {
        v.follow.new_rows() == 5
    });
    harness.step();
    harness.get_by_label("5 new events");
    // The island may extend at its edges, but the rows stay where they are.
    assert_eq!(id_at(&harness), before, "the rows did not move");

    harness.get_by_label("5 new events").click();
    until(&mut harness, "following again", |v| {
        v.follow.is_following() && v.timeline.row_at(0).is_some_and(|r| r.id == 5_005)
    });
    assert!(harness.query_by_label_contains("new event").is_none());
}

#[test]
fn the_keyboard_moves_the_selection_and_the_view_follows_it() {
    let log = FakeLog::new(100_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().view.selection.cursor(), Some(0));
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().view.selection.cursor(), Some(1));
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().view.selection.range(), Some(1..=2));

    harness.key_press(egui::Key::End);
    harness.step();
    assert_eq!(harness.state().view.selection.cursor(), Some(99_999));
    until(&mut harness, "the oldest rows", |v| {
        v.timeline.row_at(99_999).is_some()
    });
    assert!(!harness.state().view.follow.is_following());

    harness.key_press(egui::Key::Home);
    harness.step();
    assert_eq!(harness.state().view.selection.cursor(), Some(0));
    until(&mut harness, "the newest rows again", |v| {
        v.timeline.row_at(0).is_some_and(|r| r.id == 100_000)
    });
}

#[test]
fn a_click_selects_the_row() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    harness.get_by_label("f998.txt").click();
    harness.step();
    assert_eq!(harness.state().view.selection.range(), Some(2..=2));
    assert_eq!(
        harness
            .state()
            .view
            .selected_rows()
            .map(|r| r.id)
            .collect::<Vec<_>>(),
        vec![998]
    );
    harness.step();
    harness.get_by_label_contains("1 selected");
}

#[test]
fn memory_stays_bounded_across_a_log_of_ten_million_rows() {
    let log = FakeLog::new(10_000_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("about 10 000 000 events");
    for target in [5_000_000_u64, 9_999_999, 123_456, 0] {
        harness.state_mut().view.scroll_to = Some((target, egui::Align::TOP));
        until(&mut harness, "the island at the target", |v| {
            v.timeline.row_at(target).is_some()
        });
        let view = &harness.state().view;
        assert!(view.held_rows() <= MAX_ROWS);
        // Exact ids: row `i` of an unfiltered log is `newest - i`.
        assert_eq!(
            view.timeline.row_at(target).map(|r| r.id),
            Some(10_000_000 - i64::try_from(target).unwrap())
        );
    }
}

struct Broken;

impl PageSource for Broken {
    fn page(&self, _: &PageRequest, _: &CancelFlag) -> Result<Page, String> {
        Err(String::from("disk on fire"))
    }

    fn extent(&self) -> Result<Option<Extent>, String> {
        Err(String::from("catalog.db is damaged"))
    }

    fn hidden(
        &self,
        _: &Filter,
        _: &mut crate::source::HiddenCount,
        _: crate::source::Stop,
    ) -> Result<bool, String> {
        Err(String::from("no"))
    }
}

#[test]
fn a_log_that_cannot_be_read_says_why() {
    let mut harness = app(Arc::new(Broken), FilterSpec::default(), &["path"]);
    until(&mut harness, "the failure", |v| {
        matches!(v.phase(), Phase::Failed(_))
    });
    harness.step();
    harness.get_by_label_contains("The log could not be read: catalog.db is damaged");
    assert!(
        harness.state().view.first_page_ready(),
        "the viewer still opens"
    );
}

/// A log that cannot be read once, then can.
struct Flaky {
    log: Arc<FakeLog>,
    failed: std::sync::atomic::AtomicBool,
}

impl PageSource for Flaky {
    fn page(&self, request: &PageRequest, cancel: &CancelFlag) -> Result<Page, String> {
        self.log.page(request, cancel)
    }

    fn extent(&self) -> Result<Option<Extent>, String> {
        if self.failed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            self.log.extent()
        } else {
            Err(String::from("the disk was busy"))
        }
    }

    fn hidden(
        &self,
        filter: &Filter,
        count: &mut crate::source::HiddenCount,
        stop: crate::source::Stop,
    ) -> Result<bool, String> {
        self.log.hidden(filter, count, stop)
    }
}

/// #646: a failed read offers Retry, which reads the same view again.
#[test]
fn a_failed_read_can_be_retried() {
    let source = Arc::new(Flaky {
        log: FakeLog::new(1_000),
        failed: std::sync::atomic::AtomicBool::new(false),
    });
    let mut harness = app(source, FilterSpec::default(), &["path"]);
    until(&mut harness, "the failure", |v| {
        matches!(v.phase(), Phase::Failed(_))
    });
    harness.step();
    harness.get_by_label_contains("The log could not be read: the disk was busy");
    harness.get_by_label("Retry").click();
    until(&mut harness, "the rows", |v| v.held_rows() == PAGE);
}

/// #646: an export that cannot start says why instead of nothing.
#[test]
fn an_export_that_cannot_start_says_so() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    let dir = std::env::temp_dir().join(format!("pb-view-export-fail-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The exports "folder" is a file: it cannot be made.
    std::fs::write(dir.join("exports"), b"not a folder").unwrap();
    harness
        .state_mut()
        .view
        .set_export_dirs(dir.join("segments"), dir.join("exports"));
    harness.step();
    harness.get_by_label("Export").click();
    harness.run_steps(4);
    harness.get_by_label("CSV").click();
    harness.run_steps(3);
    harness.get_by_label_contains("Export failed:");
    harness.get_by_label("Dismiss").click();
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("Export failed").is_none());
}

/// #646: "raw events" from the Changes tab shows that file only: filters
/// set before do not make the count smaller than the link said.
#[test]
fn showing_a_path_drops_the_filters_set_before() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("Deleted").click();
    harness.run_steps(3);
    assert!(!harness.state().view.spec.kinds.is_empty());
    harness.state_mut().view.show_path(r"C:\w", "f1.txt");
    let spec = &harness.state().view.spec;
    assert!(spec.kinds.is_empty(), "{spec:?}");
    assert_eq!(spec.name, "f1.txt");
    assert_eq!(spec.subtree.as_deref(), Some(r"C:\w"));
}

#[test]
fn the_column_chooser_reports_the_new_list_and_keeps_one_column() {
    let log = FakeLog::new(1_000);
    let mut harness = app(
        Arc::clone(&log) as Arc<dyn PageSource>,
        FilterSpec::default(),
        &["kind", "path"],
    );
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    harness.get_by_label("Columns").click();
    harness.run_steps(12);
    harness.get_by_label("Size").click();
    harness.run_steps(12);
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::ColumnsChanged(names(&["kind", "path", "size"])))
    );
    assert_eq!(
        harness.state().view.columns(),
        &[Col::Kind, Col::Path, Col::Size]
    );
    until(&mut harness, "the size cells", |_| true);
    harness.get_by_label("Size");
    assert!(
        harness.get_all_by_label("100 B").count() > 3,
        "every visible row has a size"
    );
}

#[test]
fn the_default_view_filter_does_not_break_the_grid() {
    // The default view hides cloud churn: the id span is only an estimate.
    let log = FakeLog::new(2_000);
    log.set_hidden(50);
    let mut harness = app(
        Arc::clone(&log) as Arc<dyn PageSource>,
        FilterSpec::default(),
        &["path"],
    );
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    until(&mut harness, "the hidden count", |v| {
        v.timeline.total() == 1_950
    });
    harness.step();
    harness.get_by_label("about 1 950 events");
}

/// #658: the hidden count reads the whole log, so the first page is asked
/// for before it.
#[test]
fn the_first_page_is_asked_for_before_the_hidden_count() {
    let log = FakeLog::new(2_000);
    log.set_hidden(50);
    log.slow_hidden(Duration::from_millis(200));
    let mut harness = app(
        Arc::clone(&log) as Arc<dyn PageSource>,
        FilterSpec::default(),
        &["path"],
    );
    until(&mut harness, "the hidden count", |v| {
        v.held_rows() == PAGE && v.timeline.total() == 1_950
    });
    let order = log.order();
    assert_eq!(order.first(), Some(&"page"), "{order:?}");
    assert!(order.contains(&"hidden"), "{order:?}");
}

#[test]
fn columns_come_from_the_settings_names_and_never_end_up_empty() {
    assert_eq!(
        columns_from(&names(&["path", "time", "path", "process", "volume"])),
        vec![Col::Path, Col::Time]
    );
    assert_eq!(
        columns_from(&names(&["process"])),
        vec![Col::Time, Col::Kind, Col::Path]
    );
    for col in Col::ALL {
        assert_eq!(Col::from_name(col.name()), Some(col));
        assert!(!col.title().is_empty() && !col.tip().is_empty());
    }
}

#[test]
fn numbers_are_grouped_by_thousands() {
    assert_eq!(group_digits(0), "0");
    assert_eq!(group_digits(999), "999");
    assert_eq!(group_digits(1_000), "1 000");
    assert_eq!(group_digits(1_234_567), "1 234 567");
    assert_eq!(group_digits(10_000_000), "10 000 000");
}

#[test]
fn typing_quickly_asks_the_database_once() {
    let log = FakeLog::new(5_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    let before = log.extents();
    // Ten keystrokes in 200 ms.
    for key in 0..10 {
        let view = &mut harness.state_mut().view;
        view.spec.name.push('a');
        view.spec_changed();
        harness.step();
        std::thread::sleep(Duration::from_millis(20));
        let _ = key;
    }
    until(&mut harness, "the pause", |v| !v.is_applying());
    until(&mut harness, "the new view", |v| v.held_rows() == PAGE);
    assert_eq!(log.extents() - before, 1, "one query for ten keystrokes");
    assert_eq!(
        harness.state().view.filter.name.as_deref(),
        Some("aaaaaaaaaa")
    );
}

#[test]
fn an_invalid_regex_says_where_and_keeps_the_results() {
    let log = FakeLog::new(5_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.state_mut().view.more = true;
    {
        let view = &mut harness.state_mut().view;
        view.spec.pattern = Some((PatternKind::Regex, String::from("(unclosed")));
        view.spec_changed();
    }
    until(&mut harness, "the error", |v| v.spec_error.is_some());
    harness.step();
    harness.get_by_label_contains("x rule 0");
    // The previous results are still there and the filter did not change.
    assert_eq!(harness.state().view.held_rows(), PAGE);
    assert!(harness.state().view.filter.pattern.is_none());
    harness.get_by_label("f5000.txt");
}

#[test]
fn the_hidden_counter_counts_and_the_button_shows_them() {
    let log = FakeLog::new(2_000);
    log.set_hidden(7);
    let mut harness = log_app(&log);
    until(&mut harness, "the count", |v| v.hidden == Some(7));
    harness.step();
    harness.get_by_label("7 hidden by the view.");
    harness.get_by_label("Show").click();
    until(&mut harness, "the pause", |v| !v.is_applying());
    assert_eq!(
        harness.state().view.filter.hide,
        peekbuddy_core::event::Flags::NONE
    );
    assert!(harness.state().view.spec.show_hidden);
}

#[test]
fn ctrl_f_finds_the_search_box_and_escape_clears_it() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
    harness.run_steps(12);
    assert!(!harness.state().view.focus_search, "the request was served");
    harness.get_by_label("Search").type_text("rep");
    harness.run_steps(12);
    assert_eq!(harness.state().view.spec.name, "rep");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(12);
    assert_eq!(harness.state().view.spec.name, "");
}

/// #638: an Esc that closes a menu keeps the search text.
#[test]
fn escape_that_closes_a_menu_keeps_the_search() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("Search").focus();
    harness.run_steps(2);
    harness.get_by_label("Search").type_text("f9");
    harness.run_steps(12);
    assert_eq!(harness.state().view.spec.name, "f9");
    harness.get_by_label("Columns").click();
    harness.run_steps(4);
    assert!(egui::Popup::is_any_open(&harness.ctx), "the menu is open");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(12);
    assert!(!egui::Popup::is_any_open(&harness.ctx), "the menu closed");
    assert_eq!(harness.state().view.spec.name, "f9");
    // With nothing open, Esc clears it as before.
    harness.key_press(egui::Key::Escape);
    harness.run_steps(12);
    assert_eq!(harness.state().view.spec.name, "");
}

#[test]
fn a_view_without_matches_names_the_filter_that_narrows_it() {
    let log = FakeLog::new(0);
    let mut harness = app(
        Arc::clone(&log) as Arc<dyn PageSource>,
        FilterSpec::parse("name:zzz since:1h").unwrap(),
        &["path"],
    );
    until(&mut harness, "the empty view", LogView::first_page_ready);
    harness.step();
    harness.get_by_label_contains("No matching events");
    harness.get_by_label_contains("the name \"zzz\"");
}

#[test]
fn the_filter_text_edits_the_spec_and_a_typo_says_where() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.state_mut().view.more = true;
    harness.step();
    {
        let view = &mut harness.state_mut().view;
        view.text = String::from("kind:deleted since:1h");
    }
    harness.get_by_label("Filter text").focus();
    harness.run_steps(4);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(4);
    assert!(
        harness
            .state()
            .view
            .spec
            .kinds
            .contains(&crate::filterspec::Chip::Deleted)
    );
    assert_eq!(
        harness.state().view.spec.span,
        crate::filterspec::Span::LastHour
    );

    {
        let view = &mut harness.state_mut().view;
        view.text = String::from("kind:sparkly");
    }
    harness.get_by_label("Filter text").focus();
    harness.run_steps(4);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(4);
    harness.get_by_label_contains("unknown kind `sparkly`");
}

#[test]
fn stopping_a_scan_forgets_the_requests_that_were_cancelled() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    let view = &mut harness.state_mut().view;
    // A request is out that will never be answered once it is cancelled.
    assert_eq!(view.timeline.plan(&(150..190)).len(), 1);
    assert!(view.timeline.busy());
    view.stop_scan();
    assert!(!view.timeline.busy());
    assert_eq!(view.timeline.plan(&(150..190)).len(), 1, "it asks again");
}

#[test]
fn the_details_pane_follows_the_selected_row_and_can_be_closed() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    harness.get_by_label_contains("Select a row");
    harness.get_by_label("f998.txt").click();
    harness.run_steps(4);
    harness.get_by_label("Raw value");
    harness.get_by_label("0x00000003  FILE_ACTION_MODIFIED");
    harness.get_by_label("Time (FILETIME)");
    harness.get_by_label("Details").click();
    harness.run_steps(4);
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::DetailsToggled(false))
    );
    assert!(harness.query_by_label("Raw value").is_none());
    assert!(!harness.state().view.details_open());
}

#[test]
fn the_details_pane_hashes_the_rows_file_only_when_asked() {
    use std::sync::Mutex;

    use peekbuddy_core::filehash::Outcome;

    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    // Without a way to read files (off Windows) there is no button.
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    harness.get_by_label("f998.txt").click();
    harness.run_steps(4);
    assert!(harness.query_by_label("SHA-256 of the file now").is_none());

    let asked: Arc<Mutex<Vec<std::path::PathBuf>>> = Arc::default();
    let seen = Arc::clone(&asked);
    harness
        .state_mut()
        .view
        .set_hasher(Arc::new(move |path, _cancelled, progress| {
            seen.lock().unwrap().push(path.to_owned());
            progress(5);
            // As text: off Windows a backslash is no separator.
            if path.to_string_lossy().ends_with("f997.txt") {
                Ok(Outcome::Placeholder)
            } else {
                Ok(Outcome::Done([0xCD; 32]))
            }
        }));
    harness.run_steps(4);
    // Selecting a row reads nothing.
    assert!(asked.lock().unwrap().is_empty());
    harness.get_by_label("SHA-256 of the file now").click();
    let digest = "cd".repeat(32);
    let deadline = Instant::now() + Duration::from_secs(20);
    while harness.query_by_label(&digest).is_none() {
        assert!(Instant::now() < deadline, "the hash never showed");
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    harness.get_by_label("Copy hash");
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert!(
        asked.lock().unwrap()[0]
            .to_string_lossy()
            .ends_with("f998.txt")
    );

    // Another row: its own button, and a cloud file is said as such.
    harness.get_by_label("f997.txt").click();
    harness.run_steps(4);
    assert!(harness.query_by_label(&digest).is_none());
    harness.get_by_label("SHA-256 of the file now").click();
    let deadline = Instant::now() + Duration::from_secs(20);
    while harness
        .query_by_label_contains("data is in the cloud")
        .is_none()
    {
        assert!(
            Instant::now() < deadline,
            "the placeholder note never showed"
        );
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_context_menu_narrows_the_view_and_asks_for_explorer() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    open_menu(&mut harness, "f998.txt", "Copy path");
    harness.get_by_label("Copy path");
    harness.get_by_label("Copy row");
    harness.get_by_label("Open containing folder");
    harness.get_by_label("Filter to this file").click();
    harness.run_steps(4);
    assert_eq!(harness.state().view.spec.name, "f998.txt");
    until(&mut harness, "the new view", |v| !v.is_applying());

    // Explorer is the app's job: the view only says what to show.
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.step();
    open_menu(&mut harness, "f998.txt", "Show in Explorer");
    harness.get_by_label("Show in Explorer").click();
    harness.run_steps(4);
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::Open {
            path: String::from("C:\\w\\f998.txt"),
            select: true
        })
    );
}

#[test]
fn the_folder_filter_uses_the_folder_of_the_row() {
    let log = FakeLog::new(500);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    open_menu(&mut harness, "f498.txt", "Filter to this folder");
    harness.get_by_label("Filter to this folder").click();
    harness.run_steps(4);
    assert_eq!(harness.state().view.spec.subtree.as_deref(), Some("C:\\w"));
}

#[test]
fn the_export_menu_starts_an_export_that_reports_and_can_be_dismissed() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    // Without a data directory there is nothing to export to: no menu.
    assert!(harness.query_by_label("Export").is_none());

    let dir = std::env::temp_dir().join(format!("pb-view-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("segments")).unwrap();
    harness
        .state_mut()
        .view
        .set_export_dirs(dir.join("segments"), dir.join("exports"));
    harness.step();
    harness.get_by_label("Export").click();
    harness.run_steps(4);
    harness.get_by_label("CSV").click();
    until(&mut harness, "the export", |v| {
        v.export
            .as_ref()
            .is_some_and(crate::exporter::Export::finished)
    });
    harness.run_steps(3);
    harness.get_by_label_contains("Exported 0 rows to");
    harness.get_by_label("Show in Explorer").click();
    harness.run_steps(3);
    assert!(matches!(
        harness.state().event,
        Some(ViewEvent::Open { select: true, .. })
    ));
    harness.get_by_label("Dismiss").click();
    harness.run_steps(3);
    assert!(harness.state().view.export.is_none());
    assert!(dir.join("exports").is_dir());
}

/// #647: the current filter is saved under a name, the filter is cleared,
/// and picking the name brings the same filter back; a saved line that
/// cannot be read is listed as such and kept when another is saved.
#[test]
fn a_saved_filter_comes_back_from_the_menu() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness
        .state_mut()
        .view
        .set_saved_filters(std::collections::BTreeMap::from([(
            String::from("broken"),
            String::from("kind:nonsense"),
        )]));
    harness.get_by_label("Deleted").click();
    harness.run_steps(3);
    let line = harness.state().view.filter_text();
    assert!(!line.is_empty(), "the chip set a filter");
    harness.get_by_label("Saved filters").click();
    harness.run_steps(3);
    harness.get_by_label("broken (cannot be read)");
    harness.get_by_label("Save current as...").click();
    harness.run_steps(3);
    // Steps, not `run`: the grid's scroll area may still be settling.
    harness.get_by_label("Name of the saved filter").focus();
    harness.run_steps(3);
    harness
        .get_by_label("Name of the saved filter")
        .type_text("deletes");
    harness.run_steps(3);
    harness.get_by_label("Save filter").click();
    harness.run_steps(3);
    let Some(ViewEvent::SavedFiltersChanged(saved)) = harness.state().event.clone() else {
        unreachable!("no save: {:?}", harness.state().event);
    };
    assert_eq!(
        saved,
        std::collections::BTreeMap::from([
            (String::from("broken"), String::from("kind:nonsense")),
            (String::from("deletes"), line.clone()),
        ])
    );
    harness.get_by_label("Clear filter").click();
    harness.run_steps(3);
    assert_eq!(harness.state().view.filter_text(), "");
    harness.get_by_label("Saved filters").click();
    harness.run_steps(3);
    harness.get_by_label("deletes").click();
    harness.run_steps(3);
    assert_eq!(harness.state().view.filter_text(), line);
}

/// #650: the CSV options of the Export menu reach the job and are reported
/// for `[viewer]`; "Save as" asks the app where, and the answer is exported
/// there with the same options.
#[test]
fn the_export_options_reach_the_job_and_save_as_asks_where() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    let dir = std::env::temp_dir().join(format!("pb-view-export-opt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("segments")).unwrap();
    harness
        .state_mut()
        .view
        .set_export_dirs(dir.join("segments"), dir.join("exports"));
    harness.step();
    harness.get_by_label("Export").click();
    harness.run_steps(4);
    harness
        .get_by_label("CSV: byte order mark (for Excel)")
        .click();
    harness.run_steps(2);
    let both = peekbuddy_core::export::Options {
        bom: true,
        excel_safe: true,
    };
    // A click in the menu closes it, as for every menu.
    let reopen = |harness: &mut Harness<'static, App>| {
        if harness.query_by_label("Save CSV as...").is_none() {
            harness.get_by_label("Export").click();
            harness.run_steps(4);
        }
    };
    reopen(&mut harness);
    harness
        .get_by_label("CSV: Excel-safe (prefix formula-like cells)")
        .click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::ExportOptionsChanged(both))
    );
    reopen(&mut harness);
    harness.get_by_label("Save CSV as...").click();
    harness.run_steps(3);
    let Some(ViewEvent::SaveAs {
        format,
        folder,
        file_name,
    }) = harness.state().event.clone()
    else {
        unreachable!("no save as: {:?}", harness.state().event);
    };
    assert_eq!(format, peekbuddy_core::export::Format::Csv);
    assert_eq!(folder, dir.join("exports"));
    assert!(
        std::path::Path::new(&file_name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv")),
        "{file_name}"
    );
    // The app's dialog answered with a place of the user's choice.
    let chosen = dir.join("elsewhere").join("mine.csv");
    harness.state_mut().view.export_to(chosen.clone(), format);
    until(&mut harness, "the export", |v| {
        v.export
            .as_ref()
            .is_some_and(crate::exporter::Export::finished)
    });
    let export = harness.state().view.export.as_ref().unwrap();
    assert_eq!(export.options(), both);
    let bytes = std::fs::read(&chosen).unwrap();
    assert!(
        bytes.starts_with(b"\xEF\xBB\xBF"),
        "a byte order mark first"
    );
}

#[test]
fn every_control_of_the_log_screen_has_a_name() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.step();
    crate::a11y::assert_every_control_is_named(&harness);
}

/// A log where every four rows are changes to one file, folded in compact mode.
fn compact_app() -> Harness<'static, App> {
    let log = FakeLog::new(10_000);
    log.bursts(4);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("Compact").click();
    settle(&mut harness);
    harness
}

#[test]
fn the_compact_toggle_folds_bursts_and_the_raw_view_shows_every_row() {
    let mut harness = compact_app();
    let view = &harness.state().view;
    assert!(view.compact);
    // 200 rows in bursts of four: nearly three of every four are folded.
    assert!(view.folds.folded() >= 140, "{}", view.folds.folded());
    assert!(view.status.text.contains("folded into groups"));
    // The scrollbar still counts raw rows, and says it is an estimate.
    assert_eq!(view.timeline.total(), 10_000);
    assert!(view.status.text.starts_with("about 10 000 events"));

    harness.get_by_label("Compact").click();
    settle(&mut harness);
    let view = &harness.state().view;
    assert!(!view.compact);
    assert_eq!(view.folds.folded(), 0);
    assert!(!view.status.text.contains("folded"));
    // The switch is reported, so the app can save it.
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::CompactToggled(false))
    );
}

/// #655: on a group larger than the island the compact view settles: no
/// page is asked for and no frame is requested while nothing happens.
#[test]
fn a_compact_view_on_a_huge_group_settles() {
    let log = FakeLog::new(100_000);
    log.bursts(20_000);
    let mut harness = log_app(&log);
    harness.state_mut().view.set_compact(true);
    until(&mut harness, "the first page", |v| v.held_rows() > 0);
    // Time to settle: whatever the island needs is fetched now.
    for _ in 0..100 {
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    // The tail's polls are calls too, so the island's revision says it: no
    // page came in and nothing was trimmed.
    let revision = harness.state().view.timeline.revision();
    for _ in 0..60 {
        harness.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        harness.state().view.timeline.revision(),
        revision,
        "pages taken in while nothing happens"
    );
    assert!(
        !harness.ctx.has_requested_repaint(),
        "a frame is requested while nothing happens"
    );
}

#[test]
fn restored_settings_apply_without_a_write_until_the_user_resizes() {
    let log = FakeLog::new(100);
    let mut harness = log_app(&log);
    {
        let view = &mut harness.state_mut().view;
        view.set_compact(true);
        view.set_column_widths(&std::collections::BTreeMap::from([(
            String::from("path"),
            333,
        )]));
    }
    until(&mut harness, "the first page", |v| v.held_rows() > 0);
    harness.run_steps(40);
    assert!(harness.state().view.compact());
    // Restoring and drawing report nothing to save.
    assert_eq!(harness.state().event, None);
}

#[test]
fn a_restored_order_applies_without_a_write() {
    use crate::order::Order;

    let log = FakeLog::new(100);
    let mut harness = log_app(&log);
    harness.state_mut().view.set_order(Order::Ascending);
    until(&mut harness, "the oldest-first view", |v| {
        v.order() == Order::Ascending && v.first_page_ready()
    });
    harness.run_steps(40);
    assert_eq!(harness.state().event, None);
}

#[test]
fn opening_a_group_shows_its_members_and_closing_folds_them_again() {
    let mut harness = compact_app();
    let folded = harness.state().view.folds.folded();
    let badges = harness.query_all_by_label("> 4").count();
    assert!(badges > 0);
    harness.query_all_by_label("> 4").next().unwrap().click();
    settle(&mut harness);
    let view = &harness.state().view;
    assert_eq!(view.folds.folded(), folded - 3);
    assert_eq!(view.expanded.len(), 1);

    harness.query_all_by_label("v 4").next().unwrap().click();
    settle(&mut harness);
    let view = &harness.state().view;
    assert_eq!(view.folds.folded(), folded);
    assert!(view.expanded.is_empty());
}

#[test]
fn the_arrow_keys_skip_the_rows_that_are_folded_away() {
    let mut harness = compact_app();
    // Row 0 is id 10000 alone; ids 9999..=9996 are a burst: the head is row 1
    // and rows 2 to 4 are folded, so the next row that is shown is row 5, then 9.
    for expected in [0, 1, 5, 9] {
        harness.key_press(egui::Key::ArrowDown);
        harness.step();
        assert_eq!(harness.state().view.selection.cursor(), Some(expected));
    }
    harness.key_press(egui::Key::ArrowUp);
    harness.step();
    harness.key_press(egui::Key::ArrowUp);
    harness.step();
    assert_eq!(harness.state().view.selection.cursor(), Some(1));
}

#[test]
fn the_from_and_to_fields_make_a_custom_range() {
    let log = FakeLog::new(5_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.state_mut().view.more = true;
    harness.run_steps(10);
    harness.get_by_label("From").focus();
    harness.run_steps(10);
    harness.get_by_label("From").type_text("2026-10-26 14:00");
    harness.run_steps(10);
    harness.get_by_label("To").focus();
    harness.run_steps(10);
    harness.get_by_label("To").type_text("2026-10-26");
    harness.run_steps(10);
    // The offset of this harness is 0, so local time is UTC.
    let span = harness.state().view.spec.span;
    assert!(matches!(span, super::Span::Between { .. }), "{span:?}");
    let super::Span::Between { from, to } = span else {
        return;
    };
    let hour = 36_000_000_000;
    assert_eq!(to.unwrap() - from.unwrap(), 10 * hour - 1);
    assert!(harness.state().view.range_error.is_none());
    assert!(harness.state().view.spec.to_text().contains("from:"));

    // A field that is not a time says so and leaves the range alone.
    harness.get_by_label("To").focus();
    harness.run_steps(10);
    harness.get_by_label("To").type_text("x");
    harness.run_steps(10);
    assert!(harness.state().view.range_error.is_some());
    assert_eq!(harness.state().view.spec.span, span);

    // Emptying both fields goes back to any time.
    for label in ["From", "To"] {
        let view = &mut harness.state_mut().view;
        if label == "From" {
            view.range_from.clear();
        } else {
            view.range_to.clear();
        }
    }
    harness.get_by_label("From").focus();
    harness.run_steps(10);
    harness.get_by_label("From").type_text(" ");
    harness.run_steps(10);
    assert_eq!(harness.state().view.spec.span, super::Span::Any);
}

#[test]
fn a_click_on_the_time_header_flips_the_order_and_the_view_follows_at_the_bottom() {
    use crate::order::Order;

    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("Time").click();
    harness.step();
    // The flip is reported, so the app can save it.
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::OrderChanged(Order::Ascending))
    );
    until(&mut harness, "the oldest-first view", |v| {
        v.order() == Order::Ascending && v.held_rows() == PAGE && v.first_page_ready()
    });
    // Following sits at the last row, which is the newest.
    until(&mut harness, "the bottom", |v| {
        v.timeline.row_at(999).is_some_and(|row| row.id == 1_000)
    });
    harness.run_steps(4);
    harness.get_by_label("f1000.txt");
    assert!(harness.state().view.follow.is_following());
    assert!(harness.state().view.timeline.row_at(0).is_none());

    // A row that arrives goes below, and the view goes along.
    log.grow(2);
    until(&mut harness, "the tail", |v| {
        v.timeline.row_at(1_001).is_some_and(|row| row.id == 1_002)
    });
    harness.run_steps(4);
    harness.get_by_label("f1002.txt");
    assert!(harness.state().view.follow.is_following());
    assert!(harness.query_by_label_contains("new event").is_none());

    harness.get_by_label("Time").click();
    harness.step();
    assert_eq!(
        harness.state().event,
        Some(ViewEvent::OrderChanged(Order::Descending))
    );
    until(&mut harness, "the newest-first view", |v| {
        v.order() == Order::Descending && v.timeline.row_at(0).is_some_and(|row| row.id == 1_002)
    });
}

#[test]
fn oldest_first_scrolled_away_the_grid_counts_and_the_pill_goes_back_down() {
    use crate::order::Order;

    let log = FakeLog::new(5_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.state_mut().view.set_order(Order::Ascending);
    until(&mut harness, "the bottom", |v| {
        v.timeline.row_at(4_999).is_some_and(|row| row.id == 5_000)
    });
    // The page that landed still scrolls the grid to the bottom: let it.
    settle(&mut harness);
    harness.state_mut().view.scroll_to = Some((2_500, egui::Align::TOP));
    until(&mut harness, "the pause", |v| !v.follow.is_following());
    until(&mut harness, "the island at the target", |v| {
        v.timeline.row_at(2_500).is_some()
    });
    let id_at = |harness: &Harness<'static, App>| {
        harness
            .state()
            .view
            .timeline
            .row_at(2_500)
            .map(|row| row.id)
    };
    let before = id_at(&harness);
    assert_eq!(before, Some(2_501));
    log.grow(5);
    until(&mut harness, "five counted rows", |v| {
        v.follow.new_rows() == 5
    });
    harness.step();
    harness.get_by_label("5 new events");
    assert_eq!(id_at(&harness), before, "the rows did not move");
    assert_eq!(harness.state().view.timeline.total(), 5_000);

    harness.get_by_label("5 new events").click();
    until(&mut harness, "following again", |v| {
        v.follow.is_following() && v.timeline.row_at(5_004).is_some_and(|r| r.id == 5_005)
    });
    assert!(harness.query_by_label_contains("new event").is_none());
}

/// A dehydrated cloud file: `OFFLINE` and `RECALL_ON_DATA_ACCESS`, the cloud tag.
fn dehydrated(row: &mut peekbuddy_core::query::Row) {
    row.attrs = Some(0x20 | 0x1000 | 0x0040_0000);
    row.reparse_tag = 0x9000_001A;
    row.size = Some(8 * 1024 * 1024 * 1024);
}

#[test]
fn every_row_action_on_a_cloud_placeholder_stays_in_the_log_and_the_folder() {
    let log = FakeLog::new(300);
    log.shape_rows(dehydrated);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);

    // The details pane says what the log knows, in words.
    harness.get_by_label("f298.txt").click();
    harness.run_steps(4);
    harness.get_by_label_contains("RECALL_ON_DATA_ACCESS");
    harness.get_by_label_contains("IO_REPARSE_TAG_CLOUD");

    // Every entry of the menu either copies from the log, narrows the view or
    // hands the path to the app, whose Explorer call selects the item in its
    // folder; none of them is an "open file" (#49 fixture).
    // The copy command is in the output of the frame that handled the click.
    let click = |harness: &mut Harness<'static, App>, item: &str| {
        harness.get_by_label(item).click();
        let mut copies = 0;
        for _ in 0..4 {
            harness.step();
            copies += harness
                .output()
                .platform_output
                .commands
                .iter()
                .filter(|command| matches!(command, egui::OutputCommand::CopyText(_)))
                .count();
        }
        copies
    };
    for (item, event) in [
        ("Copy path", None),
        ("Copy row", None),
        (
            "Show in Explorer",
            Some(ViewEvent::Open {
                path: String::from("C:\\w\\f298.txt"),
                select: true,
            }),
        ),
        (
            "Open containing folder",
            Some(ViewEvent::Open {
                path: String::from("C:\\w\\f298.txt"),
                select: false,
            }),
        ),
    ] {
        harness.state_mut().event = None;
        open_menu(&mut harness, "f298.txt", item);
        let copies = click(&mut harness, item);
        assert_eq!(harness.state().event, event, "{item}");
        assert_eq!(
            copies,
            usize::from(event.is_none()),
            "{item}: only the copy entries copy, from the log"
        );
    }
    // No entry of the menu is an action on the file itself.
    open_menu(&mut harness, "f298.txt", "Copy path");
    for forbidden in ["Open", "Open file", "Run", "Preview", "Hash"] {
        assert!(
            harness.query_by_label(forbidden).is_none(),
            "{forbidden} must not be offered"
        );
    }
}

/// The part of `source` before its test module.
fn production(source: &str) -> &str {
    source.split("#[cfg(test)]").next().unwrap_or(source)
}

#[test]
fn the_row_actions_contain_no_call_that_reads_or_runs_a_file() {
    // A recall is triggered by opening a placeholder for data. The sources
    // of the grid, the details, the copy and the Explorer path conversion
    // never do; this keeps it that way when one of them grows.
    let sources = [
        ("view.rs", production(include_str!("../view.rs"))),
        ("details.rs", production(include_str!("../details.rs"))),
        ("rows.rs", production(include_str!("../rows.rs"))),
        ("shellpath.rs", production(include_str!("../shellpath.rs"))),
    ];
    let app = include_str!("../app.rs").replace("\r\n", "\n");
    let explorer = app
        .split("fn open_in_explorer")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .unwrap_or_default();
    assert!(explorer.contains("symlink_metadata"), "the body was found");
    let forbidden = [
        "File::open",
        "fs::read",
        "read_to_string",
        "OpenOptions",
        "ShellExecute",
        "Command::new",
        "fs::copy",
        "CreateFile",
        "memmap",
    ];
    for (name, text) in sources.into_iter().chain([("open_in_explorer", explorer)]) {
        for call in forbidden {
            assert!(!text.contains(call), "{name} contains {call}");
        }
    }
}

/// The cursor row of the compact grid is never one that is folded away.
#[track_caller]
fn assert_cursor_is_shown(harness: &Harness<'static, App>, after: &str) {
    let view = &harness.state().view;
    let cursor = view.selection.cursor();
    assert!(cursor.is_some(), "no cursor after {after}");
    assert!(
        cursor.is_some_and(|at| !view.folds.is_folded(at)),
        "the cursor {cursor:?} is a folded row after {after}"
    );
}

#[test]
fn every_navigation_key_of_the_compact_grid_lands_on_a_row_that_is_shown() {
    let mut harness = compact_app();
    for (modifiers, key) in [
        (egui::Modifiers::NONE, egui::Key::ArrowDown),
        (egui::Modifiers::NONE, egui::Key::ArrowDown),
        (egui::Modifiers::NONE, egui::Key::ArrowDown),
        (egui::Modifiers::NONE, egui::Key::PageDown),
        (egui::Modifiers::NONE, egui::Key::PageDown),
        (egui::Modifiers::NONE, egui::Key::PageUp),
        (egui::Modifiers::NONE, egui::Key::ArrowUp),
        (egui::Modifiers::SHIFT, egui::Key::ArrowDown),
        (egui::Modifiers::SHIFT, egui::Key::PageDown),
        (egui::Modifiers::NONE, egui::Key::Home),
        (egui::Modifiers::NONE, egui::Key::End),
        (egui::Modifiers::NONE, egui::Key::ArrowUp),
    ] {
        harness.key_press_modifiers(modifiers, key);
        harness.step();
        if matches!(key, egui::Key::Home | egui::Key::End) {
            // The far end of the log arrives from the worker; the folds are
            // known once it has.
            settle(&mut harness);
        }
        assert_cursor_is_shown(&harness, &format!("{modifiers:?} {key:?}"));
    }
}

#[test]
fn shift_and_the_arrows_select_across_a_folded_group_and_ctrl_c_copies_it() {
    let mut harness = compact_app();
    for _ in 0..2 {
        harness.key_press(egui::Key::ArrowDown);
        harness.step();
    }
    // Row 1 heads the burst of rows 1 to 4; the next shown row is 5.
    assert_eq!(harness.state().view.selection.cursor(), Some(1));
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().view.selection.range(), Some(1..=5));
    harness.step();
    harness.get_by_label_contains("selected");

    harness.event(egui::Event::Copy);
    harness.step();
    let copied: Vec<String> = harness
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied.len(), 1, "one copy command");
    assert!(copied[0].starts_with("id\t"), "{}", copied[0]);
    assert!(copied[0].lines().count() >= 3, "{}", copied[0]);
}

/// The names of the controls that have the focus, in the order Tab reaches them.
fn tab_order(harness: &mut Harness<'static, App>, presses: usize) -> Vec<String> {
    use egui_kittest::kittest::NodeT as _;
    let mut order = Vec::new();
    for _ in 0..presses {
        harness.key_press(egui::Key::Tab);
        harness.run_steps(2);
        let focused = harness
            .root()
            .children_recursive()
            .find(|node| node.accesskit_node().is_focused())
            .and_then(|node| node.accesskit_node().label());
        if let Some(label) = focused
            && order.last() != Some(&label)
        {
            order.push(label);
        }
    }
    order
}

#[test]
fn tab_reaches_the_search_box_every_chip_and_the_view_switches_in_order() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    let order = tab_order(&mut harness, 40);
    let position = |name: &str| order.iter().position(|label| label == name);
    let search = position("Search");
    let compact = position("Compact");
    let details = position("Details");
    assert!(search.is_some(), "Search is not reached by Tab: {order:?}");
    assert!(compact.is_some(), "Compact is not reached: {order:?}");
    assert!(details.is_some(), "Details is not reached: {order:?}");
    assert!(search < compact, "the search box comes first: {order:?}");
    assert!(compact < details, "{order:?}");
    // #647: the saved filters are reached after the view switches.
    let saved = position("Saved filters");
    assert!(saved.is_some(), "Saved filters is not reached: {order:?}");
    assert!(details < saved, "{order:?}");
}

#[test]
fn enter_and_space_operate_the_compact_toggle_and_a_group_without_the_mouse() {
    let mut harness = compact_app();
    // The toggle: focus it, switch it off with Enter and on with Space.
    harness.get_by_label("Compact").focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    settle(&mut harness);
    assert!(!harness.state().view.compact);
    harness.get_by_label("Compact").focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::Space);
    settle(&mut harness);
    assert!(harness.state().view.compact);

    // A group: focus its badge, open it with Enter and fold it with Space.
    let folded = harness.state().view.folds.folded();
    harness.query_all_by_label("> 4").next().unwrap().focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    settle(&mut harness);
    assert_eq!(harness.state().view.folds.folded(), folded - 3);
    harness.query_all_by_label("v 4").next().unwrap().focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::Space);
    settle(&mut harness);
    assert_eq!(harness.state().view.folds.folded(), folded);
}

#[test]
fn end_in_the_compact_grid_lands_on_a_row_that_is_shown() {
    let mut harness = compact_app();
    harness.key_press(egui::Key::End);
    settle(&mut harness);
    assert_cursor_is_shown(&harness, "End");
    // The oldest burst is folded behind its head: the cursor is near the end
    // of the log, not thrown back to the top.
    let cursor = harness.state().view.selection.cursor();
    assert!(cursor.is_some_and(|at| at > 9_900), "{cursor:?}");
}

/// #644: a log that is held from end to end counts exactly, even in the
/// default view, which hides cloud churn.
#[test]
fn a_fully_loaded_log_says_its_exact_count() {
    let log = FakeLog::new(20);
    let mut harness = log_app(&log);
    until(&mut harness, "all rows", |v| v.held_rows() == 20);
    harness.step();
    harness.get_by_label("20 events");
    assert!(harness.query_by_label("about 20 events").is_none());
}

/// #643: the Watch filter takes the roots the engine reports now.
#[test]
fn the_watch_roots_follow_the_engine() {
    let log = FakeLog::new(20);
    let mut harness = log_app(&log);
    harness.step();
    harness
        .state_mut()
        .view
        .set_roots(vec![String::from(r"C:\w"), String::from(r"D:\new")]);
    assert_eq!(harness.state().view.roots, [r"C:\w", r"D:\new"]);
}

fn copies(harness: &Harness<'static, App>) -> Vec<String> {
    harness
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// #636: Ctrl+C without a selection leaves the clipboard alone.
#[test]
fn copy_without_a_selection_copies_nothing() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    assert_eq!(harness.state().view.selection.range(), None);
    harness.event(egui::Event::Copy);
    harness.step();
    assert_eq!(copies(&harness), Vec::<String>::new());
}

/// #636: a selection larger than the held rows copies those, and the status
/// line and the menu say how many of the selection that is.
#[test]
fn a_selection_larger_than_the_held_rows_says_what_was_copied() {
    let log = FakeLog::new(100_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::End);
    harness.step();
    assert_eq!(harness.state().view.selection.range(), Some(0..=99_999));
    let held = harness.state().view.held_rows();
    assert!(held < 100_000);
    harness.event(egui::Event::Copy);
    harness.step();
    let copied = copies(&harness);
    assert_eq!(copied.len(), 1);
    // The header and one line per row copied.
    let lines = copied[0].lines().count() - 1;
    harness.step();
    let status = harness.state_mut().view.status_text().to_owned();
    assert!(
        status.contains(&format!("copied {} of them", group_digits(lines as u64))),
        "{status}"
    );
    assert!(status.contains("Export"), "{status}");

    // The menu of a selected row on screen (End showed the oldest) names the
    // same numbers.
    settle(&mut harness);
    open_menu(&mut harness, "f1.txt", "Copy path");
    harness.get_by_label_contains("loaded of 100 000 rows");
}

/// #631: the "new events" pill sits inside the grid, over no control of
/// the filter bar, at the top below the header for newest-first and at the
/// bottom for oldest-first.
#[test]
fn the_new_events_pill_stays_inside_the_grid() {
    use crate::order::Order;

    for (width, order) in [
        (1100.0, Order::Descending),
        (640.0, Order::Descending),
        (1100.0, Order::Ascending),
    ] {
        let log = FakeLog::new(5_000);
        let view = LogView::new(
            Arc::clone(&log) as Arc<dyn PageSource>,
            Arc::new(|_| 0),
            Arc::new(|| {}),
            FilterSpec::default(),
            vec![String::from(r"C:\w")],
            &names(&["time", "kind", "path"]),
        )
        .unwrap();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(width, 520.0))
            .build_ui_state(
                |ui, app: &mut App| {
                    app.view.logic();
                    for event in app.view.show(ui) {
                        app.event = Some(event);
                    }
                },
                App { view, event: None },
            );
        harness.state_mut().view.set_order(order);
        until(&mut harness, "the first page", LogView::first_page_ready);
        settle(&mut harness);
        // The user scrolls away from the newest rows.
        harness.state_mut().view.scroll_to = Some((2_500, egui::Align::TOP));
        until(&mut harness, "the pause", |v| !v.follow.is_following());
        settle(&mut harness);
        let pill = harness.get_by_label_contains("Jump to the newest").rect();
        let grid = harness.state().view.grid_rect.unwrap();
        assert!(
            grid.contains_rect(pill),
            "{width} {order:?}: {pill:?} in {grid:?}"
        );
        // No other control of the screen is under it.
        for node in harness.query_all_by_role(egui::accesskit::Role::Button) {
            let rect = node.rect();
            assert!(
                rect == pill || !rect.intersects(pill) || grid.contains_rect(rect),
                "{width} {order:?}: the pill covers a control at {rect:?}"
            );
        }
        let middle = grid.center().y;
        match order {
            Order::Descending => assert!(pill.center().y < middle, "{pill:?}"),
            Order::Ascending => assert!(pill.center().y > middle, "{pill:?}"),
        }
    }
}

/// #645: a new `[view] coalesce_ms` (a save in Settings) regroups the open
/// compact view.
#[test]
fn a_new_grouping_window_regroups_the_compact_view() {
    let log = FakeLog::new(2_000);
    log.bursts(4);
    // 100 ms between rows: inside the default window, outside 50 ms.
    log.shape_rows(|row| row.ts = 134_374_896_000_000_000 + row.ts % 100_000_000 * 100);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.get_by_label("Compact").click();
    settle(&mut harness);
    assert!(harness.state().view.folds.folded() > 0);
    harness.state_mut().view.set_coalesce_ms(50);
    settle(&mut harness);
    assert_eq!(harness.state().view.folds.folded(), 0);
    harness.state_mut().view.set_coalesce_ms(150);
    settle(&mut harness);
    assert!(harness.state().view.folds.folded() > 0);
}

static CLOCK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn test_clock() -> u64 {
    CLOCK.load(std::sync::atomic::Ordering::Relaxed)
}

/// #639: a relative span names the start it was applied with, and "Today"
/// moves on at local midnight.
#[test]
fn relative_spans_say_where_they_start_and_today_rolls_over() {
    use std::sync::atomic::Ordering;

    use crate::filterspec::Span;

    const MINUTE: u64 = 600_000_000;
    const DAY: u64 = 1_440 * MINUTE;
    // 2026-10-26 23:59:00 UTC; the harness's offset is 0.
    let before_midnight = 134_374_896_000_000_000 + DAY / 2 - MINUTE;
    CLOCK.store(before_midnight, Ordering::Relaxed);
    let log = FakeLog::new(100);
    let mut harness = log_app(&log);
    harness.state_mut().view.set_clock(test_clock);
    until(&mut harness, "the first page", LogView::first_page_ready);

    harness.state_mut().view.spec.span = Span::Last5Minutes;
    harness.state_mut().view.apply_spec();
    settle(&mut harness);
    let start = crate::rows::format_time(before_midnight - 5 * MINUTE, 0);
    harness.get_by_label(&format!("since {start}"));
    // Ten minutes later the label still names the start it was applied with.
    CLOCK.store(before_midnight + 10 * MINUTE, Ordering::Relaxed);
    settle(&mut harness);
    harness.get_by_label(&format!("since {start}"));

    CLOCK.store(before_midnight, Ordering::Relaxed);
    harness.state_mut().view.spec.span = Span::Today;
    harness.state_mut().view.apply_spec();
    settle(&mut harness);
    let today = before_midnight + MINUTE - DAY;
    assert_eq!(harness.state().view.filter.time.from, Some(today));
    // Two minutes later it is the next day.
    CLOCK.store(before_midnight + 2 * MINUTE, Ordering::Relaxed);
    settle(&mut harness);
    assert_eq!(harness.state().view.filter.time.from, Some(today + DAY));
}

/// #632: the menu key and Shift+F10 open the cursor row's menu; Esc closes
/// it and leaves the search alone (#638).
#[test]
fn the_row_menu_opens_from_the_keyboard() {
    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(2);
    assert!(harness.query_by_label("Copy path").is_none());
    harness.key_press(egui::Key::Menu);
    harness.run_steps(3);
    harness.get_by_label("Copy path");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("Copy path").is_none());
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
    harness.run_steps(3);
    harness.get_by_label("Copy path");
    harness.get_by_label("Show in Explorer").click();
    harness.run_steps(2);
    assert!(harness.query_by_label("Copy path").is_none());
}

/// #634: a folder, watch or pattern filter is on screen while "More" is
/// closed, each removable on its own, with Clear filter next to them.
#[test]
fn set_advanced_filters_show_while_more_is_closed() {
    let log = FakeLog::new(100);
    let spec = FilterSpec {
        subtree: Some(String::from(r"C:\w\logs")),
        root: Some(String::from(r"C:\w")),
        ..FilterSpec::default()
    };
    let mut harness = app(Arc::clone(&log) as Arc<dyn PageSource>, spec, &["path"]);
    harness.run_steps(3);
    harness.get_by_label(r"In C:\w\logs");
    harness.get_by_label(r"Watch: C:\w");
    harness.get_by_label("Clear filter");
    harness.get_by_label(r"Remove In C:\w\logs").click();
    harness.run_steps(2);
    assert!(harness.query_by_label(r"In C:\w\logs").is_none());
    assert_eq!(harness.state().view.spec.subtree, None);
    harness.get_by_label(r"Watch: C:\w");
    harness.get_by_label("Clear filter").click();
    harness.run_steps(2);
    assert!(harness.state().view.spec.is_default());
    assert!(harness.query_by_label("Clear filter").is_none());
}

/// #633: the grid is one Tab stop at most, and after `ArrowDown` the focused
/// node is the cursor row, named by its time, kind and path and selected.
#[test]
fn the_cursor_row_is_the_grids_one_focus_node() {
    use egui_kittest::kittest::NodeT as _;

    let log = FakeLog::new(1_000);
    let mut harness = log_app(&log);
    until(&mut harness, "the first page", |v| v.held_rows() == PAGE);
    settle(&mut harness);
    let order = tab_order(&mut harness, 60);
    let unnamed = order.iter().filter(|label| label.trim().is_empty()).count();
    assert_eq!(unnamed, 0, "{order:?}");
    // Tab comes back to the search box within one round of the bar: no
    // cell of the grid is a stop of its own.
    let first = order.iter().position(|label| label == "Search").unwrap();
    let again = order
        .iter()
        .skip(first + 1)
        .position(|label| label == "Search")
        .expect("Tab never came round");
    assert!(again < 20, "{again} stops in one round: {order:?}");
    // Esc leaves whatever control Tab ended on; the arrows go to the grid.
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(3);
    let focused = harness
        .root()
        .children_recursive()
        .find(|node| node.accesskit_node().is_focused())
        .expect("a focused node");
    let node = focused.accesskit_node();
    let label = node.label().unwrap_or_default();
    assert!(label.ends_with(r"C:\w\f1000.txt"), "{label}");
    assert!(label.contains(", "), "{label}");
    assert_eq!(node.is_selected(), Some(true));
    crate::a11y::assert_every_control_is_named(&harness);
}
