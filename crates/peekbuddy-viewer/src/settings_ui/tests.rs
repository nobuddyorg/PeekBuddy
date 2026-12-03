use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use peekbuddy_core::settings::{Settings, Theme, to_toml};

use super::{About, NO_CAP, SettingsAction, SettingsEdit, SettingsScreen, megabytes};

type State = (SettingsScreen, Vec<SettingsAction>);

fn about() -> About {
    About {
        version: String::from("1.2.3"),
        git_sha: String::from("abc1234"),
        target: String::from("x64"),
        adapter: None,
    }
}

fn harness(settings: &Settings) -> Harness<'static, State> {
    let mut screen = SettingsScreen::new(
        String::from(r"C:\Users\me\AppData\Local\nobuddy\PeekBuddy"),
        about(),
    );
    screen.load(settings);
    Harness::builder()
        .with_size(egui::vec2(700.0, 1400.0))
        .build_ui_state(
            |ui, (screen, taken): &mut State| {
                taken.extend(screen.show(ui));
            },
            (screen, Vec::new()),
        )
}

fn focus_and_type(harness: &mut Harness<'static, State>, label: &str, text: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    harness.get_by_label(label).type_text(text);
    harness.run();
}

#[test]
fn the_form_shows_what_is_saved_and_saving_without_a_change_sends_the_same_values() {
    let mut settings = Settings::default();
    settings.store.max_age_days = Some(30);
    settings.store.max_total_mb = Some(2048);
    settings.view.coalesce_ms = 200;
    settings.general.theme = Theme::Dark;
    let mut harness = harness(&settings);
    harness.run();
    assert_eq!(
        harness
            .get_by_label("Keep at most (days)")
            .value()
            .as_deref(),
        Some("30")
    );
    assert_eq!(
        harness
            .get_by_label("Keep at most (rows)")
            .value()
            .as_deref(),
        Some("")
    );
    harness.get_by_label("Save").click();
    harness.run();
    let [SettingsAction::Apply(edit)] = harness.state().1.as_slice() else {
        unreachable!("one apply is sent, got {:?}", harness.state().1);
    };
    let mut back = settings.clone();
    edit.apply_to(&mut back);
    assert_eq!(back, settings, "an untouched form changes nothing");
}

#[test]
fn every_setting_round_trips_into_the_file() {
    let edit = SettingsEdit {
        autostart: true,
        theme: Theme::Light,
        desktop_notifications: true,
        coalesce_ms: 300,
        max_age_days: Some(90),
        max_total_mb: None,
        max_rows: Some(5_000_000),
        presets: vec![String::from("build-dirs"), String::from("temp-lock-swap")],
        rules: Vec::new(),
    };
    let mut settings = Settings::default();
    edit.apply_to(&mut settings);
    let text = to_toml(&settings).unwrap();
    insta::assert_snapshot!(text);
    // The engine's loader reads the same values back.
    let loaded =
        peekbuddy_core::settings::load(&text, &peekbuddy_core::settings::Context::default());
    let peekbuddy_core::settings::Loaded::Ok { settings: back, .. } = loaded else {
        unreachable!("the written file loads");
    };
    assert!(back.general.autostart);
    assert_eq!(back.general.theme, Theme::Light);
    assert!(back.general.desktop_notifications);
    assert_eq!(back.view.coalesce_ms, 300);
    assert_eq!(back.store.max_age_days, Some(90));
    assert_eq!(back.store.max_total_mb, None);
    assert_eq!(back.store.max_rows, Some(5_000_000));
    assert_eq!(back.filters.presets, edit.presets);
}

#[test]
fn typed_values_are_sent_and_empty_caps_mean_no_cap() {
    let mut harness = harness(&Settings::default());
    harness.run();
    focus_and_type(&mut harness, "Keep at most (days)", "14");
    focus_and_type(&mut harness, "Keep at most (MB)", "500");
    harness.get_by_label("Save").click();
    harness.run();
    // New caps delete history that was kept: asked first (#635).
    harness.get_by_label("Delete and save").click();
    harness.run();
    let [SettingsAction::Apply(edit)] = harness.state().1.as_slice() else {
        unreachable!("one apply is sent");
    };
    assert_eq!(edit.max_age_days, Some(14));
    assert_eq!(edit.max_total_mb, Some(500));
    assert_eq!(edit.max_rows, None);
    assert!(!edit.autostart, "autostart stays off unless it is ticked");
}

#[test]
fn text_that_is_not_a_number_is_refused_next_to_its_field_and_nothing_is_sent() {
    let mut harness = harness(&Settings::default());
    harness.run();
    focus_and_type(&mut harness, "Keep at most (days)", "soon");
    harness.get_by_label("Save").click();
    harness.run();
    harness.get_by_label("enter a whole number");
    harness.get_by_label("Nothing was changed.");
    assert_eq!(harness.state().1, []);
}

#[test]
fn the_engines_refusal_is_shown_next_to_the_field_and_the_form_stays_as_typed() {
    let mut harness = harness(&Settings::default());
    harness.run();
    focus_and_type(
        &mut harness,
        "Group rapid events of one file within (ms)",
        "0",
    );
    harness.state_mut().0.on_result(
        false,
        "9:1: view.coalesce_ms: the coalescing window must be 50 to 500 ms\n12:1: store.max_age_days: retention must be at least 1 day",
        None,
    );
    harness.run();
    harness.get_by_label_contains("view.coalesce_ms: the coalescing window must be 50 to 500 ms");
    harness.get_by_label("Not saved.");
    harness.get_by_label("Nothing was changed.");
    assert_eq!(
        harness
            .get_by_label("Group rapid events of one file within (ms)")
            .value()
            .as_deref(),
        Some("1500")
    );
}

#[test]
fn a_saved_answer_reloads_the_form_from_the_saved_settings() {
    let mut harness = harness(&Settings::default());
    harness.run();
    let mut saved = Settings::default();
    saved.store.max_rows = Some(10);
    harness.state_mut().0.on_result(true, "saved", Some(&saved));
    harness.run();
    harness.get_by_label("Saved.");
    assert_eq!(
        harness
            .get_by_label("Keep at most (rows)")
            .value()
            .as_deref(),
        Some("10")
    );
}

#[test]
fn presets_are_labelled_as_hidden_in_view_and_recorded() {
    let mut harness = harness(&Settings::default());
    harness.run();
    harness.get_by_label_contains("Git internals - hidden in view (recorded)");
    harness.get_by_label_contains("Cloud placeholder churn - hidden in view (recorded)");
    harness
        .get_by_label_contains("Git internals - hidden in view (recorded)")
        .click();
    harness.get_by_label("Save").click();
    harness.run();
    let [SettingsAction::Apply(edit)] = harness.state().1.as_slice() else {
        unreachable!("one apply is sent");
    };
    assert_eq!(edit.presets, ["git-internals"]);
}

#[test]
fn the_screen_says_where_the_data_is_what_it_uses_and_what_the_build_is() {
    let mut harness = harness(&Settings::default());
    harness.state_mut().0.set_usage(1_234_567_890);
    harness.run();
    harness.get_by_label_contains("The log uses 1177.3 MB on disk now.");
    harness.get_by_label(r"C:\Users\me\AppData\Local\nobuddy\PeekBuddy");
    harness.get_by_label_contains("Commit abc1234 - x64 - renderer not started yet");
    harness.get_by_label("PeekBuddy 1.2.3");
    harness
        .state_mut()
        .0
        .set_adapter(String::from("WARP / dx12"));
    harness.run();
    harness.get_by_label_contains("Commit abc1234 - x64 - WARP / dx12");
    harness.get_by_label_contains("MIT licence");
    harness.get_by_label_contains("THIRD_PARTY_LICENSES.html");
    harness.get_by_label_contains("never leaves your disk");
    harness.get_by_label("Open folder").click();
    harness
        .get_by_label("Show the welcome screens again")
        .click();
    harness.run();
    assert_eq!(
        harness.state().1,
        [
            SettingsAction::OpenDataFolder,
            SettingsAction::ShowOnboarding
        ]
    );
}

#[test]
fn diagnostics_are_previewed_before_anything_can_be_copied() {
    let mut harness = harness(&Settings::default());
    harness.run();
    harness.get_by_label("Copy diagnostics...").click();
    harness.run();
    assert_eq!(harness.state().1, [SettingsAction::ShowDiagnostics]);
    harness.get_by_label("Collecting diagnostics...");
    harness
        .state_mut()
        .0
        .set_diagnostics(Some(String::from("watch C:\\secret\\folder")));
    harness.run();
    harness.get_by_label("Diagnostics");
    harness.get_by_label_contains("contains the folders you watch");
    harness.get_by_label_contains("C:\\secret\\folder");
    harness.get_by_label("Copy to clipboard");
    harness.get_by_label("Close").click();
    harness.run();
    assert!(harness.query_by_label("Copy to clipboard").is_none());
    harness.get_by_label("Copy diagnostics...");
}

#[test]
fn megabytes_are_binary_with_one_digit() {
    // The unit of `[store] max_total_mb` and of the grid (#646).
    assert_eq!(megabytes(0), "0.0 MB");
    assert_eq!(megabytes(104_857), "0.0 MB");
    assert_eq!(megabytes(1_572_864), "1.5 MB");
    assert_eq!(megabytes(2_048 * 1_024 * 1_024), "2048.0 MB");
}

#[test]
fn every_control_of_the_settings_screen_and_the_diagnostics_preview_has_a_name() {
    let mut harness = harness(&Settings::default());
    harness.run();
    crate::a11y::assert_every_control_is_named(&harness);
    harness
        .state_mut()
        .0
        .set_diagnostics(Some(String::from("text")));
    harness.run();
    crate::a11y::assert_every_control_is_named(&harness);
}

fn one_rule() -> Settings {
    let mut settings = Settings::default();
    settings.rules.push(peekbuddy_core::rules::Rule {
        name: String::from("Config changed"),
        glob: String::from("*.toml"),
        kinds: vec![String::from("modified")],
        ..peekbuddy_core::rules::Rule::default()
    });
    settings
}

fn sent(harness: &Harness<'static, State>) -> SettingsEdit {
    let [SettingsAction::Apply(edit)] = harness.state().1.as_slice() else {
        unreachable!("one apply is sent, got {:?}", harness.state().1);
    };
    edit.clone()
}

#[test]
fn an_untouched_rule_is_sent_back_unchanged() {
    let settings = one_rule();
    let mut harness = harness(&settings);
    harness.run();
    harness.get_by_label("Save").click();
    harness.run();
    let mut back = Settings::default();
    sent(&harness).apply_to(&mut back);
    assert_eq!(back.rules, settings.rules);
}

#[test]
fn a_rule_is_added_edited_and_removed() {
    let mut harness = harness(&Settings::default());
    harness.run();
    harness.get_by_label("Add a rule").click();
    harness.run();
    harness.get_by_label("Rule 1: tell me");
    focus_and_type(
        &mut harness,
        "Rule 1: path pattern (empty: every path)",
        "*.log",
    );
    harness.get_by_label("Save").click();
    harness.run();
    let mut back = Settings::default();
    sent(&harness).apply_to(&mut back);
    assert_eq!(back.rules.len(), 1);
    assert_eq!(back.rules[0].glob, "*.log");
    harness.state_mut().1.clear();
    harness.get_by_label("Remove rule 1").click();
    harness.run();
    assert!(harness.query_by_label("Rule 1: name").is_none());
}

#[test]
fn a_command_needs_the_box_ticked_and_shows_the_risk() {
    let mut harness = harness(&one_rule());
    harness.run();
    assert!(
        harness
            .query_by_label("Rule 1: program (full path)")
            .is_none()
    );
    harness.get_by_label("Rule 1: start a program").click();
    harness.run();
    harness.get_by_label_contains("chosen by whoever creates the files");
    focus_and_type(
        &mut harness,
        "Rule 1: program (full path)",
        r"C:\tools\hook.exe",
    );
    harness
        .get_by_label("Rule 1: I accept the risk above")
        .click();
    harness.get_by_label("Save").click();
    harness.run();
    let mut back = Settings::default();
    sent(&harness).apply_to(&mut back);
    let command = back.rules[0].command.clone().unwrap();
    assert_eq!(command.argv, [r"C:\tools\hook.exe"]);
    assert!(command.confirmed);
}

#[test]
fn a_number_that_is_not_a_number_is_refused_at_its_rule() {
    let mut harness = harness(&one_rule());
    harness.run();
    focus_and_type(&mut harness, "Rule 1: within (s)", "x");
    harness.get_by_label("Save").click();
    harness.run();
    harness.get_by_label("enter a whole number");
    assert_eq!(harness.state().1, []);
}

#[test]
fn the_engines_refusal_of_a_rule_is_shown_in_that_rule() {
    let mut harness = harness(&one_rule());
    harness.run();
    harness.state_mut().0.on_result(
        false,
        "rule[0].glob: the pattern does not compile: unclosed `[`",
        None,
    );
    harness.run();
    harness.get_by_label_contains("rule[0].glob: the pattern does not compile");
    harness.get_by_label("Nothing was changed.");
}

#[test]
fn every_control_of_the_rule_editor_has_a_name() {
    let mut settings = one_rule();
    settings.rules[0].command = Some(peekbuddy_core::rules::Command::default());
    let mut harness = harness(&settings);
    harness.run();
    crate::a11y::assert_every_control_is_named(&harness);
}

/// #644: the wrapped labels read as one sentence, without a run of spaces.
#[test]
fn the_notification_labels_have_no_runs_of_spaces() {
    let harness = harness(&Settings::default());
    harness.get_by_label_contains("Windows needs to show toasts");
    harness.get_by_label_contains("for example three deleted files");
}

/// #615: an install without any cap is told so; one cap is enough to drop
/// the note.
#[test]
fn the_retention_section_says_when_no_cap_is_set() {
    let mut uncapped = harness(&Settings::default());
    uncapped.run();
    uncapped.get_by_label(NO_CAP);

    let mut settings = Settings::default();
    settings.store.max_total_mb = Some(2048);
    let mut capped = harness(&settings);
    capped.run();
    assert!(capped.query_by_label(NO_CAP).is_none());
}

/// Replaces the text of the field `label` with `text`.
fn replace_text(harness: &mut Harness<'static, State>, label: &str, text: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    harness.get_by_label(label).type_text(text);
    harness.run();
}

/// #635: a lower cap is asked about before anything is applied; Cancel keeps
/// the form, the yes sends it.
#[test]
fn a_lower_cap_asks_before_it_deletes_history() {
    let mut settings = Settings::default();
    settings.store.max_age_days = Some(30);
    let mut harness = harness(&settings);
    harness.run();
    replace_text(&mut harness, "Keep at most (days)", "3");
    harness.get_by_label("Save").click();
    harness.run();
    assert!(harness.state().1.is_empty(), "applied before the question");
    harness.get_by_label_contains("Days: 30 days to 3 days");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(harness.state().1, []);
    assert!(harness.query_by_label_contains("Days: 30 days").is_none());
    harness.get_by_label("Save").click();
    harness.run();
    harness.get_by_label("Delete and save").click();
    harness.run();
    match harness.state().1.as_slice() {
        [SettingsAction::Apply(edit)] => assert_eq!(edit.max_age_days, Some(3)),
        other => panic!("{other:?}"),
    }
}

/// #635: raising or clearing a cap keeps more, so Save applies at once.
#[test]
fn raising_or_clearing_a_cap_does_not_ask() {
    use super::lowered_caps;

    assert_eq!(
        lowered_caps((Some(30), Some(2048), None), (Some(60), None, None)),
        Vec::<String>::new()
    );
    let lines = lowered_caps((None, Some(2048), None), (Some(7), Some(100), Some(5)));
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].contains("no cap to 7 days"), "{lines:?}");
    assert!(lines[1].contains("2048 MB to 100 MB"), "{lines:?}");

    let mut settings = Settings::default();
    settings.store.max_age_days = Some(30);
    let mut harness = harness(&settings);
    harness.run();
    replace_text(&mut harness, "Keep at most (days)", "60");
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(harness.state().1.len(), 1);
    assert!(harness.query_by_label("Delete and save").is_none());
}

fn with_watches() -> Settings {
    let mut settings = one_rule();
    for (id, path) in [("docs", r"C:\Users\me\Documents"), ("src", r"D:\src")] {
        settings.watches.push(peekbuddy_core::settings::Watch {
            id: id.to_owned(),
            path: path.to_owned(),
            ..peekbuddy_core::settings::Watch::default()
        });
    }
    settings
}

/// #640: the rule offers the watches by path and the kinds as chips; what
/// is ticked is saved as ids and kind names, and the rule validates.
#[test]
fn a_rule_picks_watches_by_path_and_kinds_by_chip() {
    let settings = with_watches();
    let mut harness = harness(&settings);
    harness.run();
    harness.get_by_label(r"Rule 1: D:\src").click();
    harness.run();
    harness.get_by_label("Rule 1: kind deleted").click();
    harness.run();
    harness.get_by_label("Save").click();
    harness.run();
    let mut back = settings.clone();
    sent(&harness).apply_to(&mut back);
    let rule = &back.rules[0];
    assert_eq!(rule.watches, ["src"]);
    assert_eq!(rule.kinds, ["modified", "deleted"]);
    let ids: Vec<&str> = back.watches.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(peekbuddy_core::rules::check(rule, &ids), []);
}

/// #640: a rule that names a watch that is gone says so.
#[test]
fn a_watch_id_without_a_watch_is_named() {
    let mut settings = one_rule();
    settings.rules[0].watches = vec![String::from("gone")];
    let harness = harness(&settings);
    harness.get_by_label("Rule 1: watch id gone (no such watch)");
}

/// #640: switching tabs does not empty a form with unsaved changes;
/// Discard goes back to what was saved.
#[test]
fn unsaved_changes_survive_the_tab_and_discard_drops_them() {
    let settings = with_watches();
    let mut harness = harness(&settings);
    harness.run();
    assert!(harness.query_by_label("Unsaved changes").is_none());
    focus_and_type(&mut harness, "Rule 1: name", " now");
    harness.get_by_label("Unsaved changes");
    // The app opens the tab again.
    harness.state_mut().0.open(&settings);
    harness.run();
    assert!(harness.state().0.is_dirty());
    assert_eq!(
        harness.get_by_label("Rule 1: name").value().as_deref(),
        Some("Config changed now")
    );
    harness.get_by_label("Discard").click();
    harness.run();
    assert!(!harness.state().0.is_dirty());
    assert_eq!(
        harness.get_by_label("Rule 1: name").value().as_deref(),
        Some("Config changed")
    );
    // A clean form is filled again when the tab opens.
    let mut changed = settings.clone();
    changed.rules[0].name = String::from("Renamed by hand");
    harness.state_mut().0.open(&changed);
    harness.run();
    assert_eq!(
        harness.get_by_label("Rule 1: name").value().as_deref(),
        Some("Renamed by hand")
    );
}
