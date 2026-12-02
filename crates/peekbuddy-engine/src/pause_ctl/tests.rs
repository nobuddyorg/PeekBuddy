use std::sync::{Arc, Mutex};

use peekbuddy_core::event::{Kind, WatchState};
use peekbuddy_core::settings::{Loaded, Watch, load, to_toml};

use super::*;

#[derive(Clone, Default)]
struct Rows(Arc<Mutex<Vec<Event>>>);

impl RowSink for Rows {
    fn row(&mut self, event: Event) {
        self.0.lock().unwrap().push(event);
    }
}

impl Rows {
    fn states(&self) -> Vec<(u16, WatchState, u64)> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|e| match e.kind {
                Kind::WatchStateChanged(state) => Some((e.root.0, state, e.size)),
                _ => None,
            })
            .collect()
    }
}

fn watch(id: &str, enabled: bool) -> Watch {
    Watch {
        id: id.to_owned(),
        path: format!("C:/watched/{id}"),
        enabled,
        ..Watch::default()
    }
}

fn temp(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("peekbuddy-pause-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path.join("settings.toml")
}

fn ctl(tag: &str, watches: Vec<Watch>, writable: bool) -> (Arc<PauseCtl>, Rows, PathBuf) {
    ctl_of(
        tag,
        Settings {
            watches,
            ..Settings::default()
        },
        writable,
    )
}

fn ctl_of(tag: &str, settings: Settings, writable: bool) -> (Arc<PauseCtl>, Rows, PathBuf) {
    ctl_at(tag, settings, writable, || (1, 2))
}

fn ctl_at(
    tag: &str,
    settings: Settings,
    writable: bool,
    clock: Clock,
) -> (Arc<PauseCtl>, Rows, PathBuf) {
    let path = temp(tag);
    std::fs::write(&path, to_toml(&settings).unwrap()).unwrap();
    let rows = Rows::default();
    let ctl = PauseCtl::new(
        settings,
        path.clone(),
        if writable {
            None
        } else {
            crate::settings::State::TooNew { version: 2 }.refusal()
        },
        Box::new(rows.clone()),
        clock,
    );
    (ctl, rows, path)
}

#[expect(clippy::panic, reason = "a test helper fails the test with the cause")]
fn reload(path: &PathBuf) -> Settings {
    let text = std::fs::read_to_string(path).unwrap();
    let context = Context {
        data_dir: String::from("C:/data"),
        export_dir: None,
    };
    match load(&text, &context) {
        Loaded::Ok { settings, .. } => *settings,
        other => panic!("settings did not load: {other:?}"),
    }
}

#[test]
fn pause_all_and_resume_all_write_one_row_per_watch_with_the_missed_count() {
    let (ctl, rows, path) = ctl("all", vec![watch("a", true), watch("b", true)], true);
    ctl.pause_all();
    assert_eq!(
        rows.states(),
        [
            (0, WatchState::SuspendedByUser, 0),
            (1, WatchState::SuspendedByUser, 0)
        ]
    );
    for _ in 0..3 {
        ctl.pause().note_missed(RootIdx(1));
    }
    ctl.resume_all();
    let states = rows.states();
    assert_eq!(states.get(2), Some(&(0, WatchState::Live, 0)));
    assert_eq!(states.get(3), Some(&(1, WatchState::Live, 3)));
    // A global pause is not persisted.
    assert!(reload(&path).watches.iter().all(|w| w.enabled));
}

/// The clock of the timed pause test, in FILETIME ticks.
static NOW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1_000);

fn test_clock() -> (u64, u64) {
    (NOW.load(std::sync::atomic::Ordering::SeqCst), 0)
}

/// #648: a timed pause resumes once its time is up, with the usual `Live`
/// rows and what was missed meanwhile; a pause until resumed has no end.
#[test]
fn a_timed_pause_resumes_when_the_time_is_up_with_the_missed_count() {
    let settings = Settings {
        watches: vec![watch("a", true), watch("b", true)],
        ..Settings::default()
    };
    let (ctl, rows, _) = ctl_at("timed", settings, true, test_clock);
    ctl.pause_all_for(60);
    let until = 1_000 + 60 * 10_000_000;
    assert_eq!(ctl.paused_until(), Some(until));
    ctl.pause().note_missed(RootIdx(1));
    ctl.pause().note_missed(RootIdx(1));
    NOW.store(until - 1, std::sync::atomic::Ordering::SeqCst);
    assert!(!ctl.resume_if_due(), "not yet");
    assert_eq!(rows.states().len(), 2, "only the two pause rows");
    NOW.store(until, std::sync::atomic::Ordering::SeqCst);
    assert!(ctl.resume_if_due());
    let states = rows.states();
    assert_eq!(states.get(2), Some(&(0, WatchState::Live, 0)));
    assert_eq!(states.get(3), Some(&(1, WatchState::Live, 2)));
    assert_eq!(ctl.paused_until(), None);
    assert!(!ctl.resume_if_due(), "once");
    // A pause until resumed has no end, and a resume clears a timed one.
    ctl.pause_all();
    assert_eq!(ctl.paused_until(), None);
    ctl.pause_all_for(1);
    assert!(ctl.paused_until().is_some());
    ctl.resume_all();
    assert_eq!(ctl.paused_until(), None);
}

#[test]
fn a_single_watch_pause_is_persisted_and_logged_on_start() {
    let (ctl, rows, path) = ctl("one", vec![watch("a", true), watch("b", true)], true);
    ctl.set_watch("b", true).unwrap();
    assert_eq!(rows.states(), [(1, WatchState::SuspendedByUser, 0)]);
    assert!(!reload(&path).watches.get(1).unwrap().enabled);

    // The next start: the watch comes up paused and says so.
    let settings = reload(&path);
    let rows = Rows::default();
    let restarted = PauseCtl::new(settings, path.clone(), None, Box::new(rows.clone()), || {
        (1, 2)
    });
    assert!(restarted.pause().is_paused(RootIdx(1)));
    assert!(!restarted.pause().is_paused(RootIdx(0)));
    restarted.announce_start();
    assert_eq!(rows.states(), [(1, WatchState::SuspendedByUser, 0)]);
    restarted.set_watch("b", false).unwrap();
    assert!(reload(&path).watches.get(1).unwrap().enabled);
}

#[test]
fn an_unknown_watch_is_an_error_and_a_repeat_is_not_a_second_row() {
    let (ctl, rows, _) = ctl("unknown", vec![watch("a", true)], true);
    assert!(ctl.set_watch("nope", true).unwrap_err().contains("nope"));
    ctl.set_watch("a", true).unwrap();
    ctl.set_watch("a", true).unwrap();
    assert_eq!(rows.states().len(), 1);
    assert!(ctl.set_watch_at(5, true).is_err());
    ctl.set_watch_at(0, false).unwrap();
    assert_eq!(rows.states().len(), 2);
}

#[test]
fn a_newer_settings_file_is_never_written() {
    let (ctl, rows, path) = ctl("newer", vec![watch("a", true)], false);
    let before = std::fs::read(&path).unwrap();
    let error = ctl.set_watch("a", true).unwrap_err();
    assert!(error.contains("newer version"), "{error}");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    // The pause itself took effect, with its row.
    assert!(ctl.pause().is_paused(RootIdx(0)));
    assert_eq!(rows.states().len(), 1);
}

#[test]
fn the_clock_reads_wall_time_in_filetime_ticks_and_a_rising_monotonic_count() {
    use std::time::{SystemTime, UNIX_EPOCH};

    /// 100 ns ticks from 1601-01-01 to 1970-01-01.
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    let (wall, mono) = now_ticks();
    let expected = UNIX_EPOCH_TICKS
        + u64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
                / 100,
        )
        .unwrap();
    // Within a second of the system clock.
    assert!(wall.abs_diff(expected) < 10_000_000, "{wall} vs {expected}");
    std::thread::sleep(std::time::Duration::from_millis(5));
    let (later_wall, later_mono) = now_ticks();
    assert!(later_wall > wall);
    assert!(later_mono > mono);
    // 5 ms are at least 50,000 ticks.
    assert!(later_mono - mono >= 50_000, "{mono} -> {later_mono}");
}

#[test]
fn the_pause_control_describes_itself_in_debug_output() {
    let ctl = PauseCtl::new(
        Settings::default(),
        std::env::temp_dir().join("pb-pausectl-debug.toml"),
        Some(String::from("locked")),
        Box::new(Rows::default()),
        now_ticks,
    );
    let text = format!("{ctl:?}");
    assert!(text.contains("PauseCtl"), "{text}");
    assert!(text.contains("global: false"), "{text}");
}

fn context() -> Context {
    Context {
        data_dir: String::from("C:/data"),
        export_dir: None,
    }
}

#[test]
fn an_added_watch_is_saved_listed_unarmed_and_removing_it_leaves_no_row() {
    let (ctl, rows, path) = ctl("add", vec![watch("a", true)], true);
    let (added, armed) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    assert!(!armed, "nothing armed it");
    let listed = ctl.list_with(|_| Some(WatchState::Live));
    assert_eq!(listed.len(), 2);
    assert!(listed[0].armed && !listed[1].armed);
    assert_eq!(listed[0].state, WatchState::Live);
    assert_eq!(listed[1].state, WatchState::Arming);
    assert_eq!(reload(&path).watches.len(), 2);
    ctl.remove_watch(&added.watch.id).unwrap();
    assert_eq!(rows.states(), []);
    assert_eq!(ctl.list_with(|_| None).len(), 1);
    assert_eq!(reload(&path).watches.len(), 1);
}

#[test]
fn removing_an_armed_watch_pauses_it_at_once_and_keeps_the_other_positions() {
    let (ctl, rows, path) = ctl("remove", vec![watch("a", true), watch("b", true)], true);
    ctl.remove_watch("a").unwrap();
    assert_eq!(rows.states(), [(0, WatchState::SuspendedByUser, 0)]);
    let ids: Vec<String> = ctl
        .list_with(|_| Some(WatchState::Live))
        .into_iter()
        .map(|watch| watch.id)
        .collect();
    assert_eq!(ids, ["b"]);
    // `b` is still root 1 of the running host.
    ctl.set_watch("b", true).unwrap();
    assert_eq!(
        rows.states().last(),
        Some(&(1, WatchState::SuspendedByUser, 0))
    );
    let saved = reload(&path);
    assert_eq!(saved.watches.len(), 1);
    assert_eq!(saved.watches[0].id, "b");
    assert!(!saved.watches[0].enabled);
    assert!(ctl.set_watch("a", false).is_err(), "a is gone");
    // The same folder can be added again while the old root is still armed.
    let (again, _) = ctl
        .add_watch("C:/watched/a", true, false, &context())
        .unwrap();
    assert!(again.watch.id.starts_with("a-"), "{}", again.watch.id);
    assert_eq!(ctl.list_with(|_| None).len(), 2);
}

/// The arming the engine binds, as a fake: records what it was asked and
/// answers `take`.
fn bind_fake(ctl: &PauseCtl, take: bool) -> Arc<Mutex<Vec<(u16, String)>>> {
    let asked: Arc<Mutex<Vec<(u16, String)>>> = Arc::default();
    let record = Arc::clone(&asked);
    ctl.bind_arming(Box::new(move |root, watch| {
        record.lock().unwrap().push((root.0, watch.path.clone()));
        take
    }));
    asked
}

#[test]
fn an_added_watch_the_engine_takes_is_armed_at_the_next_position() {
    let (ctl, rows, _path) = ctl("arm", vec![watch("a", true)], true);
    let asked = bind_fake(&ctl, true);
    let (added, armed) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    assert!(armed);
    assert_eq!(
        *asked.lock().unwrap(),
        [(1, added.watch.path.clone())],
        "the new watch is root 1"
    );
    let listed = ctl.list_with(|_| Some(WatchState::Live));
    assert!(listed.iter().all(|watch| watch.armed), "{listed:?}");
    assert_eq!(listed[1].state, WatchState::Live);
    // Arming writes no row of its own: the lifecycle machine does.
    assert_eq!(rows.states(), []);
    // It pauses and resumes like a watch armed at start.
    ctl.set_watch(&added.watch.id, true).unwrap();
    assert_eq!(rows.states(), [(1, WatchState::SuspendedByUser, 0)]);
    assert_eq!(
        ctl.list_with(|_| Some(WatchState::Live))[1].state,
        WatchState::SuspendedByUser
    );
}

#[test]
fn an_added_watch_the_engine_cannot_take_waits_for_a_restart() {
    let (ctl, _rows, _path) = ctl("arm-refused", vec![watch("a", true)], true);
    let asked = bind_fake(&ctl, false);
    let (_, armed) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    assert!(!armed);
    assert_eq!(asked.lock().unwrap().len(), 1);
    let listed = ctl.list_with(|_| Some(WatchState::Live));
    assert!(!listed[1].armed);
    assert_eq!(listed[1].state, WatchState::Arming);
}

#[test]
fn a_watch_added_during_a_global_pause_is_paused_with_its_row() {
    let (ctl, rows, _path) = ctl("arm-paused", vec![watch("a", true)], true);
    let _asked = bind_fake(&ctl, true);
    ctl.pause_all();
    let (_, armed) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    assert!(armed);
    assert!(ctl.pause().is_paused(RootIdx(1)));
    assert_eq!(
        rows.states(),
        [
            (0, WatchState::SuspendedByUser, 0),
            (1, WatchState::SuspendedByUser, 0)
        ]
    );
    ctl.pause().note_missed(RootIdx(1));
    ctl.resume_all();
    assert_eq!(rows.states().last(), Some(&(1, WatchState::Live, 1)));
}

#[test]
fn removing_a_watch_armed_while_running_pauses_it_and_keeps_its_position() {
    let (ctl, rows, path) = ctl("arm-remove", vec![watch("a", true)], true);
    let _asked = bind_fake(&ctl, true);
    let (added, _) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    let (later, _) = ctl.add_watch("C:/later", true, false, &context()).unwrap();
    ctl.remove_watch(&added.watch.id).unwrap();
    // It stops recording at once, with a row, like a watch armed at start.
    assert_eq!(rows.states(), [(1, WatchState::SuspendedByUser, 0)]);
    assert!(ctl.pause().is_paused(RootIdx(1)));
    let ids: Vec<String> = ctl
        .list_with(|_| Some(WatchState::Live))
        .into_iter()
        .map(|watch| watch.id)
        .collect();
    assert_eq!(ids, ["a".to_owned(), later.watch.id.clone()]);
    assert_eq!(reload(&path).watches.len(), 2);
    // The later watch is still root 2 of the running host.
    ctl.set_watch(&later.watch.id, true).unwrap();
    assert_eq!(
        rows.states().last(),
        Some(&(2, WatchState::SuspendedByUser, 0))
    );
}

#[test]
fn removing_a_watch_that_waits_for_a_restart_keeps_the_positions_after_it() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let (ctl, rows, path) = ctl("arm-shift", vec![watch("a", true)], true);
    let take = Arc::new(AtomicBool::new(false));
    let answer = Arc::clone(&take);
    ctl.bind_arming(Box::new(move |_, _| answer.load(Ordering::Acquire)));
    let (waiting, armed) = ctl
        .add_watch("C:/waiting", true, false, &context())
        .unwrap();
    assert!(!armed);
    take.store(true, Ordering::Release);
    let (live, armed) = ctl.add_watch("C:/live", true, false, &context()).unwrap();
    assert!(armed);
    ctl.remove_watch(&waiting.watch.id).unwrap();
    assert_eq!(rows.states(), [], "a watch that was not armed has no row");
    let listed = ctl.list_with(|_| Some(WatchState::Live));
    assert_eq!(listed.len(), 2);
    assert!(listed[1].armed && listed[1].id == live.watch.id);
    assert_eq!(reload(&path).watches.len(), 2);
    // The armed watch is still root 2 of the running host.
    ctl.set_watch(&live.watch.id, true).unwrap();
    assert_eq!(rows.states(), [(2, WatchState::SuspendedByUser, 0)]);
}

#[test]
fn a_paused_watch_is_listed_as_suspended_with_what_it_missed() {
    let (ctl, _rows, _path) = ctl("listpaused", vec![watch("a", true), watch("b", true)], true);
    ctl.set_watch("a", true).unwrap();
    ctl.pause().note_missed(RootIdx(0));
    ctl.pause().note_missed(RootIdx(0));
    let listed = ctl.list_with(|_| Some(WatchState::Live));
    assert_eq!(listed[0].state, WatchState::SuspendedByUser);
    assert_eq!(listed[0].missed_while_paused, 2);
    assert_eq!(listed[1].state, WatchState::Live);
    assert_eq!(listed[1].missed_while_paused, 0);
}

#[test]
fn a_file_from_a_newer_version_is_not_edited() {
    let (ctl, _rows, path) = ctl("newer-edit", vec![watch("a", true)], false);
    let before = std::fs::read_to_string(&path).unwrap();
    assert!(matches!(
        ctl.add_watch("C:/x", true, false, &context()),
        Err(EditError::Failed(_))
    ));
    assert!(matches!(ctl.remove_watch("a"), Err(EditError::Failed(_))));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn applied_settings_keep_the_watches_and_a_later_pause_does_not_undo_them() {
    use peekbuddy_core::settings::Theme;

    let (ctl, _rows, path) = ctl("apply", vec![watch("a", true)], true);
    let mut new = Settings::default();
    new.general.theme = Theme::Dark;
    new.store.max_age_days = Some(7);
    // The viewer's text never changes the watches.
    new.watches = vec![watch("elsewhere", true)];
    ctl.apply_settings(&new).unwrap();
    let saved = reload(&path);
    assert_eq!(saved.general.theme, Theme::Dark);
    assert_eq!(saved.store.max_age_days, Some(7));
    let ids: Vec<&str> = saved.watches.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(ids, ["a"]);
    // Pausing writes the file from the control's own state, which holds the
    // new values too.
    ctl.set_watch("a", true).unwrap();
    let again = reload(&path);
    assert_eq!(again.store.max_age_days, Some(7));
    assert_eq!(again.general.theme, Theme::Dark);
    assert!(!again.watches[0].enabled);
}

/// #616: rules from the settings screen are saved, and the answer says
/// they wait for the next start; one that names a watch the engine does not
/// have is refused and nothing is written.
#[test]
fn applied_rules_are_saved_and_wait_for_the_next_start() {
    use peekbuddy_core::rules::Rule;

    let (ctl, _rows, path) = ctl("apply-rules", vec![watch("a", true)], true);
    let rule = Rule {
        name: String::from("new"),
        watches: vec![String::from("a")],
        ..Rule::default()
    };
    let mut new = Settings {
        rules: vec![rule.clone()],
        ..Settings::default()
    };
    assert!(ctl.apply_settings(&new).unwrap().rules_at_restart);
    assert_eq!(reload(&path).rules, std::slice::from_ref(&rule));
    // A pause writes the file from the control's state, which has the rule.
    ctl.set_watch("a", true).unwrap();
    assert_eq!(reload(&path).rules, [rule]);
    // Back to the rules the engine runs: nothing waits.
    assert!(
        !ctl.apply_settings(&Settings::default())
            .unwrap()
            .rules_at_restart
    );
    assert_eq!(reload(&path).rules, []);

    let before = std::fs::read_to_string(&path).unwrap();
    new.rules[0].watches = vec![String::from("gone")];
    let refused = ctl.apply_settings(&new).unwrap_err();
    assert!(refused.contains("gone"), "{refused}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn settings_from_a_newer_version_are_not_applied() {
    let (ctl, _rows, path) = ctl("apply-newer", vec![watch("a", true)], false);
    let before = std::fs::read_to_string(&path).unwrap();
    assert!(ctl.apply_settings(&Settings::default()).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn the_tray_lists_an_added_watch_and_not_a_removed_one_with_their_positions() {
    let (ctl, _rows, _path) = ctl("tray-list", vec![watch("a", true), watch("b", false)], true);
    let _asked = bind_fake(&ctl, true);
    let (added, _) = ctl.add_watch("C:/added", true, false, &context()).unwrap();
    ctl.remove_watch("a").unwrap();
    let listed = ctl.tray_watches();
    let positions: Vec<usize> = listed.iter().map(|(position, ..)| *position).collect();
    assert_eq!(positions, [1, 2], "{listed:?}");
    assert_eq!(listed[1].1, added.watch.path);
    // `b` starts paused, the added watch does not.
    assert!(listed[0].2);
    assert!(!listed[1].2);
    // A global pause shows on every listed watch.
    ctl.pause_all();
    assert!(ctl.tray_watches().iter().all(|(_, _, paused)| *paused));
}

/// #618: an engine that could not use the file refuses every edit with what
/// is wrong and where, not with the text for a file from a newer build.
#[test]
fn an_invalid_file_is_refused_with_its_problem_and_position() {
    let state = crate::settings::State::Invalid {
        problems: vec![String::from("3:1: unknown key `autostrat`")],
    };
    let path = temp("invalid-lock");
    std::fs::write(&path, "version = 1\nautostrat = true\n").unwrap();
    let before = std::fs::read_to_string(&path).unwrap();
    let ctl = PauseCtl::new(
        Settings::default(),
        path.clone(),
        state.refusal(),
        Box::new(Rows::default()),
        || (1, 2),
    );
    let refused = ctl.apply_settings(&Settings::default()).unwrap_err();
    assert!(refused.contains("has a problem"), "{refused}");
    assert!(refused.contains("3:1"), "{refused}");
    assert!(!refused.contains("newer version"), "{refused}");
    let edit = ctl
        .add_watch("C:/added", true, false, &context())
        .unwrap_err();
    assert!(edit.to_string().contains("3:1"), "{edit}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

/// #624: an edit made by hand while the engine runs is not written over by
/// a pause, an add or an apply; each says why.
#[test]
fn a_hand_edit_made_while_the_engine_runs_survives() {
    let (ctl, _rows, path) = ctl("hand-edit", vec![watch("a", true)], true);
    // The engine's own writes go on as long as nobody else writes.
    ctl.set_watch("a", true).unwrap();
    ctl.set_watch("a", false).unwrap();
    let mut edited = std::fs::read_to_string(&path).unwrap();
    edited.insert_str(0, "# my note\n");
    edited = edited.replace("recursive = true", "recursive = false");
    std::fs::write(&path, &edited).unwrap();

    let refused = ctl.set_watch("a", true).unwrap_err();
    assert!(refused.contains("changed outside PeekBuddy"), "{refused}");
    assert!(ctl.pause().is_paused(RootIdx(0)), "the pause itself holds");
    assert!(ctl.apply_settings(&Settings::default()).is_err());
    let _asked = bind_fake(&ctl, true);
    assert!(ctl.add_watch("C:/added", true, false, &context()).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), edited);
}

/// #620: the tray hint is noted through the control, once: a pause later
/// in the same session keeps the note and is not refused as a hand edit,
/// `first_run` stays for the viewer, and a file the engine does not write
/// is left alone.
#[test]
fn the_tray_hint_is_noted_once_and_first_run_is_left_to_the_viewer() {
    let mut settings = Settings {
        watches: vec![watch("a", true)],
        ..Settings::default()
    };
    settings.general.first_run = true;
    let path = temp("firstrun");
    std::fs::write(&path, to_toml(&settings).unwrap()).unwrap();
    let ctl = PauseCtl::new(
        settings.clone(),
        path.clone(),
        None,
        Box::new(Rows::default()),
        || (1, 2),
    );
    ctl.mark_tray_hint_shown().unwrap();
    let saved = reload(&path);
    assert!(saved.general.tray_hint_shown);
    assert!(saved.general.first_run);
    ctl.set_watch("a", true).unwrap();
    assert!(reload(&path).general.tray_hint_shown);

    let path = temp("firstrun-locked");
    std::fs::write(&path, to_toml(&settings).unwrap()).unwrap();
    let locked = PauseCtl::new(
        settings,
        path.clone(),
        Some(String::from("locked")),
        Box::new(Rows::default()),
        || (1, 2),
    );
    let before = std::fs::read(&path).unwrap();
    locked.mark_tray_hint_shown().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

fn rule(name: &str, watches: &[&str]) -> peekbuddy_core::rules::Rule {
    peekbuddy_core::rules::Rule {
        name: name.to_owned(),
        watches: watches.iter().map(|id| (*id).to_owned()).collect(),
        ..peekbuddy_core::rules::Rule::default()
    }
}

/// #617: removing a watch that rules name leaves a file the next start
/// accepts: a rule that named only it goes, the others lose it.
#[test]
fn removing_a_watch_that_rules_name_leaves_a_valid_file() {
    let (ctl, _rows, path) = ctl_of(
        "remove-rules",
        Settings {
            watches: vec![watch("docs", true), watch("src", true)],
            rules: vec![
                rule("only docs", &["docs"]),
                rule("both", &["docs", "src"]),
                rule("every watch", &[]),
            ],
            ..Settings::default()
        },
        true,
    );
    let removed = ctl.remove_watch("docs").unwrap();
    assert_eq!(removed.rules.deleted, ["only docs"]);
    assert_eq!(removed.rules.narrowed, ["both"]);
    let saved = reload(&path);
    let rules: Vec<(&str, Vec<&str>)> = saved
        .rules
        .iter()
        .map(|r| {
            (
                r.name.as_str(),
                r.watches.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(rules, [("both", vec!["src"]), ("every watch", vec![])]);
    // A later pause writes the control's state, which has the same rules.
    ctl.set_watch("src", true).unwrap();
    assert_eq!(reload(&path).rules, saved.rules);
}

/// #617: every write the engine makes (add, remove, pause, apply) gives a
/// file `load` accepts, and a state that would not load is never written.
#[test]
fn no_write_of_the_engine_produces_a_file_the_next_start_refuses() {
    let (ctl, _rows, path) = ctl_of(
        "valid-writes",
        Settings {
            watches: vec![watch("a", true), watch("b", true)],
            rules: vec![rule("on a", &["a"])],
            ..Settings::default()
        },
        true,
    );
    let _asked = bind_fake(&ctl, true);
    ctl.add_watch("C:/added", true, false, &context()).unwrap();
    let _ = reload(&path);
    ctl.set_watch("b", true).unwrap();
    let _ = reload(&path);
    ctl.pause_all();
    ctl.resume_all();
    let _ = reload(&path);
    ctl.remove_watch("a").unwrap();
    let _ = reload(&path);
    let mut new = reload(&path);
    new.general.theme = peekbuddy_core::settings::Theme::Dark;
    ctl.apply_settings(&new).unwrap();
    let _ = reload(&path);

    // A state the validator refuses (a rule naming a watch that is not
    // there) is not written, and the file stays as it was.
    let (broken, _rows, path) = ctl_of(
        "invalid-write",
        Settings {
            watches: vec![watch("a", true)],
            rules: vec![rule("on gone", &["gone"])],
            ..Settings::default()
        },
        true,
    );
    let before = std::fs::read_to_string(&path).unwrap();
    let refused = broken.set_watch("a", true).unwrap_err();
    assert!(refused.contains("would refuse"), "{refused}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

/// #625: saved caps go to the running store at once; saved filters wait
/// for the next start, and the answer says which is which.
#[test]
fn saved_caps_reach_the_store_and_filters_wait_for_a_restart() {
    use std::sync::{Arc, Mutex};

    let (ctl, _rows, _path) = ctl("apply-caps", vec![watch("a", true)], true);
    let seen: Arc<Mutex<Vec<Option<u32>>>> = Arc::default();
    let sink = Arc::clone(&seen);
    ctl.on_caps(Box::new(move |store| {
        sink.lock().unwrap().push(store.max_age_days);
    }));
    let mut new = Settings::default();
    new.store.max_age_days = Some(3);
    let applied = ctl.apply_settings(&new).unwrap();
    assert!(
        applied.caps_now && !applied.filters_at_restart,
        "{applied:?}"
    );
    assert_eq!(*seen.lock().unwrap(), [Some(3)]);
    // The same caps again: nothing new for the store.
    let applied = ctl.apply_settings(&new).unwrap();
    assert!(!applied.caps_now, "{applied:?}");
    assert_eq!(seen.lock().unwrap().len(), 1);
    // A filter change is saved and waits for the next start.
    new.filters.exclude_globs.push(String::from("*.tmp"));
    let applied = ctl.apply_settings(&new).unwrap();
    assert!(
        applied.filters_at_restart && !applied.caps_now,
        "{applied:?}"
    );
}

/// What the bound options were asked to do.
#[derive(Clone, Default)]
struct Asked {
    rearmed: Arc<Mutex<Vec<(u16, bool)>>>,
    refiltered: Arc<Mutex<Vec<Settings>>>,
}

fn bind_fake_options(ctl: &PauseCtl, take: bool) -> Asked {
    let asked = Asked::default();
    let (rearmed, refiltered) = (Arc::clone(&asked.rearmed), Arc::clone(&asked.refiltered));
    ctl.bind_options(OptionsFns {
        rearm: Box::new(move |root, watch| {
            rearmed.lock().unwrap().push((root.0, watch.recursive));
            take
        }),
        refilter: Box::new(move |settings| refiltered.lock().unwrap().push(settings.clone())),
    });
    asked
}

fn with(recursive: bool, globs: &[&str]) -> WatchOptions {
    WatchOptions {
        recursive,
        exclude_globs: globs.iter().map(|glob| (*glob).to_owned()).collect(),
        presets: Vec::new(),
    }
}

/// #651: a change of the extent arms the watch again, a change of the
/// excludes swaps the filters, and nothing else is touched.
#[test]
fn changed_options_are_saved_and_only_what_changed_is_applied() {
    let (ctl, rows, path) = ctl("options", vec![watch("a", true), watch("b", true)], true);
    let asked = bind_fake_options(&ctl, true);

    assert_eq!(ctl.set_watch_options("b", &with(false, &[])), Ok(true));
    assert_eq!(*asked.rearmed.lock().unwrap(), [(1, false)]);
    assert_eq!(asked.refiltered.lock().unwrap().len(), 0);

    assert_eq!(
        ctl.set_watch_options("b", &with(false, &["*.tmp"])),
        Ok(true)
    );
    assert_eq!(asked.rearmed.lock().unwrap().len(), 1);
    {
        let refiltered = asked.refiltered.lock().unwrap();
        assert_eq!(refiltered.len(), 1);
        assert_eq!(refiltered[0].watches[1].exclude_globs, ["*.tmp"]);
    }
    // The same again: nothing to do, nothing written.
    assert_eq!(
        ctl.set_watch_options("b", &with(false, &["*.tmp"])),
        Ok(true)
    );
    assert_eq!(asked.refiltered.lock().unwrap().len(), 1);

    let saved = reload(&path);
    assert!(!saved.watches[1].recursive);
    assert_eq!(saved.watches[1].exclude_globs, ["*.tmp"]);
    assert!(saved.watches[0].recursive);
    assert_eq!(ctl.list_with(|_| None)[1].options, with(false, &["*.tmp"]));
    // The rows of the change are the lifecycle machine's.
    assert_eq!(rows.states(), []);
}

#[test]
fn filters_saved_for_the_next_start_stay_out_of_a_live_change() {
    let (ctl, _rows, _path) = ctl("options-global", vec![watch("a", true)], true);
    let asked = bind_fake_options(&ctl, true);
    let mut saved = Settings {
        watches: vec![watch("a", true)],
        ..Settings::default()
    };
    saved.filters.exclude_globs = vec![String::from("*.later")];
    assert!(ctl.apply_settings(&saved).unwrap().filters_at_restart);
    ctl.set_watch_options("a", &with(true, &["*.tmp"])).unwrap();
    let refiltered = asked.refiltered.lock().unwrap();
    assert_eq!(refiltered[0].filters.exclude_globs, Vec::<String>::new());
}

#[test]
fn options_the_running_engine_cannot_take_apply_at_the_next_start() {
    // No capture host.
    let (ctl, _rows, path) = ctl("options-none", vec![watch("a", true)], true);
    assert_eq!(ctl.set_watch_options("a", &with(false, &[])), Ok(false));
    assert!(!reload(&path).watches[0].recursive);
    // A host that does not watch it.
    let asked = bind_fake_options(&ctl, false);
    assert_eq!(ctl.set_watch_options("a", &with(true, &[])), Ok(false));
    assert_eq!(asked.rearmed.lock().unwrap().len(), 1);
}

#[test]
fn refused_options_change_nothing() {
    let (ctl, _rows, path) = ctl("options-refused", vec![watch("a", true)], true);
    let asked = bind_fake_options(&ctl, true);
    let before = std::fs::read(&path).unwrap();
    assert!(matches!(
        ctl.set_watch_options("a", &with(false, &["a["])),
        Err(EditError::Refused(Refusal::Invalid(_)))
    ));
    assert!(matches!(
        ctl.set_watch_options("nope", &with(false, &[])),
        Err(EditError::Refused(Refusal::Unknown(_)))
    ));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(asked.rearmed.lock().unwrap().len(), 0);
    assert!(ctl.list_with(|_| None)[0].options.recursive);
}
