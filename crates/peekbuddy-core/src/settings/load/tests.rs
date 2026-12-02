use proptest::prelude::*;

use super::super::migrate::Step;
use super::super::{
    COLUMNS, CURRENT_VERSION, Filters, Settings, Store, Theme, View, Viewer, Watch, default_toml,
    to_toml,
};
use super::{Context, Loaded, Problem, closest, distance, load, load_with};

fn ctx() -> Context {
    Context {
        data_dir: String::from(r"C:\Users\Me\AppData\Local\nobuddy\PeekBuddy"),
        export_dir: Some(String::from(r"C:\Users\Me\Exports")),
    }
}

fn problems(text: &str) -> Vec<Problem> {
    match load(text, &ctx()) {
        Loaded::Invalid(problems) => problems,
        other => panic!("expected a problem, got {other:?}"),
    }
}

fn messages(text: &str) -> String {
    problems(text)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_default_file_loads_to_the_default() {
    let Loaded::Ok {
        settings,
        migrated_from,
    } = load(&default_toml(), &ctx())
    else {
        panic!("default did not load");
    };
    // A new file also writes the retention caps of a fresh install.
    let mut expected = Settings::default();
    expected.store.max_age_days = Some(crate::settings::DEFAULT_MAX_AGE_DAYS);
    expected.store.max_total_mb = Some(crate::settings::DEFAULT_MAX_TOTAL_MB);
    assert_eq!(*settings, expected);
    assert_eq!(migrated_from, None);
    assert!(settings.general.first_run);
    assert_eq!(settings.watches, []);
}

#[test]
fn the_v1_fixture_loads_and_normalises_its_paths() {
    let text = include_str!("../../../tests/fixtures/settings/v1.toml");
    let loaded = load(text, &ctx());
    let Loaded::Ok {
        settings,
        migrated_from,
    } = loaded
    else {
        panic!("fixture did not load: {loaded:#?}");
    };
    assert_eq!(migrated_from, None);
    assert_eq!(settings.version, CURRENT_VERSION);
    assert_eq!(settings.general.theme, Theme::Dark);
    assert_eq!(settings.store.max_age_days, Some(30));
    assert_eq!(settings.view.coalesce_ms, 200);
    assert_eq!(settings.watches.len(), 1);
    assert_eq!(settings.watches[0].path, r"\\?\C:\Users\Someone\Documents");
}

#[test]
fn invalid_inputs_get_positioned_helpful_messages() {
    let cases: &[(&str, &str)] = &[
        ("syntax", "version = 1\n[general\n"),
        ("no version", "[general]\nautostart = true\n"),
        ("unknown key", "version = 1\n[general]\nautostrat = true\n"),
        (
            "unknown section",
            "version = 1\n[genral]\ntheme = \"dark\"\n",
        ),
        (
            "wrong type",
            "version = 1\n[general]\nautostart = \"yes\"\n",
        ),
        ("bad theme", "version = 1\n[general]\ntheme = \"blue\"\n"),
        (
            "bad glob",
            "version = 1\n[filters]\nexclude_globs = [\"[abc\"]\n",
        ),
        (
            "bad regex",
            "version = 1\n[filters]\nexclude_regex = [\"(unclosed\"]\n",
        ),
        (
            "unknown preset",
            "version = 1\n[filters]\npresets = [\"temp-lock-swop\"]\n",
        ),
        ("coalesce range", "version = 1\n[view]\ncoalesce_ms = 5\n"),
        (
            "unknown column",
            "version = 1\n[view]\ncolumns = [\"time\", \"pth\"]\n",
        ),
        (
            "relative path",
            "version = 1\n[[watch]]\nid = \"a\"\npath = 'Documents\\Work'\n",
        ),
        (
            "data dir as root",
            "version = 1\n[[watch]]\nid = \"a\"\npath = 'C:\\Users\\Me\\AppData\\Local\\nobuddy\\PeekBuddy\\segments'\n",
        ),
        (
            "export dir as root",
            "version = 1\n[[watch]]\nid = \"a\"\npath = 'C:\\Users\\Me\\Exports'\n",
        ),
        (
            "unc buffer",
            "version = 1\n[[watch]]\nid = \"a\"\npath = '\\\\server\\share'\nbuffer_kib = 128\n",
        ),
        (
            "duplicate id and root",
            "version = 1\n[[watch]]\nid = \"a\"\npath = 'C:\\x'\n[[watch]]\nid = \"a\"\npath = 'c:\\X\\'\n",
        ),
        (
            "bad id",
            "version = 1\n[[watch]]\nid = \"My Docs\"\npath = 'C:\\x'\n",
        ),
    ];
    let mut report = String::new();
    for (name, text) in cases {
        report.push_str(&format!("# {name}\n{}\n\n", messages(text)));
    }
    insta::assert_snapshot!(report);
}

#[test]
fn a_newer_file_loads_leniently_and_says_so() {
    let text = "version = 7\n[general]\ntheme = \"dark\"\nfuture_key = 1\n[hologram]\nx = 1\n";
    match load(text, &ctx()) {
        Loaded::TooNew { version, settings } => {
            assert_eq!(version, 7);
            assert_eq!(settings.general.theme, Theme::Dark);
        }
        other => panic!("{other:?}"),
    }
    // Even a newer file that cannot be understood is not an error.
    assert!(matches!(
        load("version = 9\n[general]\ntheme = 12\n", &ctx()),
        Loaded::TooNew { version: 9, .. }
    ));
}

fn rename_theme(mut table: toml::Table) -> Result<toml::Table, super::super::MigrationError> {
    if let Some(toml::Value::Table(general)) = table.get_mut("general")
        && let Some(value) = general.remove("appearance")
    {
        general.insert(String::from("theme"), value);
    }
    Ok(table)
}

#[test]
fn an_older_file_is_migrated_with_the_steps_of_the_build() {
    // The harness for the day version 2 exists: a version 1 file migrates
    // with the build's steps, then validation compares with the build's own
    // version, which is still 1 here, so it reports exactly that.
    let steps: &[Step] = &[rename_theme];
    let text = "version = 1\n[general]\nappearance = \"light\"\n";
    match load_with(text, &ctx(), 2, steps) {
        Loaded::Invalid(problems) => {
            assert!(
                problems.iter().any(|p| p.key_path == "version"),
                "{problems:?}"
            );
            assert!(
                !problems.iter().any(|p| p.message.contains("unknown key")),
                "the step did not run: {problems:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_committed_version_fixture_migrates_to_current_and_validates() {
    // One entry per committed version; add `v2` next to `v1` with version 2.
    let fixtures = [include_str!("../../../tests/fixtures/settings/v1.toml")];
    for (index, text) in fixtures.iter().enumerate() {
        match load(text, &ctx()) {
            Loaded::Ok { settings, .. } => {
                assert_eq!(settings.version, CURRENT_VERSION, "v{}", index + 1);
            }
            other => panic!("v{}: {other:?}", index + 1),
        }
    }
}

#[test]
fn problems_are_listed_together() {
    let text = "version = 1\n[view]\ncoalesce_ms = 5\ncolumns = [\"nope\"]\n[filters]\nexclude_globs = [\"[x\"]\n";
    assert!(problems(text).len() >= 3);
}

/// A saved filter for every column name of `widths` (#647).
fn saved_of<'a, K: ToString + 'a, V: 'a>(
    widths: impl IntoIterator<Item = (&'a K, &'a V)>,
) -> std::collections::BTreeMap<String, String> {
    widths
        .into_iter()
        .map(|(name, _)| (name.to_string(), String::from("kind:gap")))
        .collect()
}

#[expect(
    clippy::too_many_lines,
    reason = "one strategy that sets every key of the file"
)]
fn arb_settings() -> impl Strategy<Value = Settings> {
    let presets = [
        "browser-caches",
        "build-dirs",
        "git-internals",
        "temp-lock-swap",
    ];
    let watch = (
        any::<bool>(),
        any::<bool>(),
        proptest::sample::subsequence(presets.to_vec(), 0..=3),
        proptest::option::of(4u32..=64),
        any::<bool>(),
        proptest::collection::vec("[a-z]{1,6}", 0..3),
    );
    (
        (any::<bool>(), any::<bool>(), 0..3u8),
        (
            proptest::option::of(1u32..=36_500),
            proptest::option::of(1u64..=1_000_000),
            proptest::option::of(1u64..=1_000_000_000),
        ),
        (
            50u32..=500,
            proptest::sample::subsequence(COLUMNS.to_vec(), 1..=COLUMNS.len()),
        ),
        (
            proptest::collection::vec("[a-z]{1,6}", 0..3),
            proptest::sample::subsequence(presets.to_vec(), 0..=4),
        ),
        proptest::collection::vec(watch, 0..4),
        (
            proptest::option::of(-3000i32..3000),
            proptest::option::of(200u32..4000),
            any::<bool>(),
            "[a-z:,\\-]{0,20}",
            any::<bool>(),
            proptest::collection::btree_map(
                proptest::sample::select(COLUMNS.to_vec()),
                24u32..=4096,
                0..4,
            ),
            any::<bool>(),
        ),
    )
        .prop_map(|(general, store, view, filters, watches, viewer)| {
            let mut settings = Settings::default();
            settings.general.autostart = general.0;
            settings.general.first_run = general.1;
            settings.general.theme =
                [Theme::System, Theme::Light, Theme::Dark][usize::from(general.2)];
            settings.store = Store {
                max_age_days: store.0,
                max_total_mb: store.1,
                max_rows: store.2,
            };
            settings.view = View {
                coalesce_ms: view.0,
                columns: view.1.into_iter().map(String::from).collect(),
            };
            settings.viewer = Viewer {
                x: viewer.0,
                y: viewer.0.map(|y| y / 2),
                width: viewer.1,
                height: viewer.1.map(|h| h / 2 + 200),
                maximized: viewer.2,
                filter: viewer.3,
                raw: viewer.4,
                details_hidden: !viewer.4,
                compact: viewer.4,
                oldest_first: viewer.6,
                saved_filters: saved_of(&viewer.5),
                export_bom: viewer.6,
                export_excel_safe: viewer.4,
                column_widths: viewer
                    .5
                    .into_iter()
                    .map(|(name, width)| (String::from(name), width))
                    .collect(),
            };
            settings.filters = Filters {
                exclude_globs: filters.0.iter().map(|g| format!("*.{g}")).collect(),
                exclude_regex: vec![],
                presets: filters.1.into_iter().map(String::from).collect(),
            };
            settings.watches = watches
                .into_iter()
                .enumerate()
                .map(|(i, w)| Watch {
                    id: format!("w{i}"),
                    path: format!(r"\\?\C:\watched\p{i}"),
                    recursive: w.0,
                    enabled: w.1,
                    presets: w.2.into_iter().map(String::from).collect(),
                    buffer_kib: w.3,
                    follow_link_target: w.4,
                    derived_from: None,
                    exclude_globs: w.5.iter().map(|g| format!("*.{g}")).collect(),
                })
                .collect();
            settings
        })
}

proptest! {
    #[test]
    fn serialising_then_loading_gives_the_same_settings(settings in arb_settings()) {
        let text = to_toml(&settings).unwrap();
        match load(&text, &ctx()) {
            Loaded::Ok { settings: loaded, .. } => prop_assert_eq!(*loaded, settings),
            other => prop_assert!(false, "{:?}\n{}", other, text),
        }
    }

    #[test]
    fn arbitrary_text_never_panics(text in "\\PC{0,400}") {
        let _ = load(&text, &ctx());
    }

    #[test]
    fn arbitrary_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
        let _ = load(&String::from_utf8_lossy(&bytes), &ctx());
    }
}

#[test]
fn the_edit_distance_counts_insertions_deletions_and_substitutions() {
    for (a, b, d) in [
        ("", "", 0),
        ("abc", "", 3),
        ("", "abc", 3),
        ("same", "same", 0),
        ("kitten", "sitting", 3),
        ("flaw", "lawn", 2),
        ("watch", "wacth", 2),
        ("a", "b", 1),
    ] {
        assert_eq!(distance(a, b), d, "{a} -> {b}");
    }
}

#[test]
fn a_typo_gets_the_closest_known_name_and_a_stranger_gets_none() {
    assert_eq!(
        closest("wach", ["store", "watch"]),
        Some("watch".to_owned())
    );
    assert_eq!(closest("WATCH", ["watch"]), Some("watch".to_owned()));
    assert_eq!(closest("zzzzzzzz", ["watch", "store"]), None);
    // The allowed distance grows with the candidate: a quarter of its length,
    // at least 2.
    let long = "abcdefghijklmnop";
    assert_eq!(closest("wxyzefghijklmnop", [long]), Some(long.to_owned()));
    assert_eq!(closest("vwxyzfghijklmnop", [long]), None);
    // And it stays below the length of the word typed.
    assert_eq!(closest("ab", ["cd"]), None);
    assert_eq!(closest("ab", ["ac"]), Some("ac".to_owned()));
    assert_eq!(closest("", ["a"]), None);
    // The nearer of two wins.
    assert_eq!(
        closest("storr", ["stoat", "store"]),
        Some("store".to_owned())
    );
}

#[test]
fn a_newer_file_keeps_the_keys_this_build_knows_and_drops_the_rest() {
    let text = "version = 7\nfuture_top = 1\n[general]\nfirst_run = false\nfuture_key = 2\n\
[store]\nmax_age_days = 5\nfuture = 3\n[view]\nfuture = 3\n[filters]\nfuture = 3\n\
[[watch]]\nid = \"w0\"\npath = 'C:\\Data'\nfuture = 4\n";
    match load(text, &ctx()) {
        Loaded::TooNew { settings, .. } => {
            assert!(!settings.general.first_run);
            assert_eq!(settings.store.max_age_days, Some(5));
            assert_eq!(settings.watches.len(), 1);
            assert_eq!(settings.watches[0].id, "w0");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_problem_in_an_indented_line_points_at_the_key_not_the_margin() {
    let text = "version = 1\n[general]\n   frist_run = true\n";
    let found = problems(text);
    let unknown = found
        .iter()
        .find(|p| p.key_path == "general.frist_run")
        .unwrap();
    assert_eq!((unknown.line, unknown.column), (Some(3), Some(4)));
}

#[test]
fn a_buffer_size_is_judged_even_when_the_path_is_not_valid() {
    let with = |kib: u32| {
        format!("version = 1\n[[watch]]\nid = \"w0\"\npath = 'relative\\dir'\nbuffer_kib = {kib}\n")
    };
    let small = messages(&with(2));
    assert!(small.contains("buffer"), "{small}");
    let fine = messages(&with(64));
    assert!(!fine.contains("buffer"), "{fine}");
    assert!(fine.contains("absolute"), "{fine}");
    let big = messages(&with(2048));
    assert!(big.contains("buffer"), "{big}");
}

#[test]
fn the_viewer_table_is_only_written_when_something_is_remembered() {
    let text = to_toml(&Settings::default()).unwrap();
    assert!(!text.contains("[viewer]"), "{text}");
    let mut settings = Settings::default();
    settings.viewer.width = Some(1280);
    settings.viewer.height = Some(800);
    settings.viewer.filter = String::from("kind:created");
    let text = to_toml(&settings).unwrap();
    assert!(text.contains("[viewer]"), "{text}");
    assert!(!text.contains("maximized"), "defaults stay out: {text}");
    match load(&text, &ctx()) {
        Loaded::Ok {
            settings: loaded, ..
        } => assert_eq!(loaded.viewer, settings.viewer),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_bad_viewer_table_gets_positioned_messages() {
    let text = messages("version = 1\n[viewer]\nwidth = 50\nheight = 99999\nfilter = \"x\"\n");
    assert!(text.contains("viewer.width"), "{text}");
    assert!(text.contains("viewer.height"), "{text}");
    let typo = messages("version = 1\n[viewer]\nwidht = 3\n");
    assert!(typo.contains("did you mean `width`"), "{typo}");
    let long = format!("version = 1\n[viewer]\nfilter = \"{}\"\n", "a".repeat(5000));
    assert!(messages(&long).contains("viewer.filter"));
}

#[test]
fn a_filter_of_exactly_the_limit_is_kept_and_one_byte_more_is_not() {
    let filter = |len: usize| format!("version = 1\n[viewer]\nfilter = \"{}\"\n", "a".repeat(len));
    match load(&filter(crate::settings::MAX_FILTER_TEXT), &ctx()) {
        Loaded::Ok { settings, .. } => {
            assert_eq!(
                settings.viewer.filter.len(),
                crate::settings::MAX_FILTER_TEXT
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(messages(&filter(crate::settings::MAX_FILTER_TEXT + 1)).contains("viewer.filter"));
}

#[test]
fn saved_column_widths_and_compact_load_and_old_files_still_do() {
    let old = "version = 1
[viewer]
width = 900
height = 600
";
    match load(old, &ctx()) {
        Loaded::Ok { settings, .. } => {
            assert!(!settings.viewer.compact);
            assert!(!settings.viewer.oldest_first);
            assert!(settings.viewer.column_widths.is_empty());
        }
        other => panic!("{other:?}"),
    }
    let new = "version = 1
[viewer]
compact = true
oldest_first = true
[viewer.column_widths]
path = 700
time = 140
";
    match load(new, &ctx()) {
        Loaded::Ok { settings, .. } => {
            assert!(settings.viewer.compact);
            assert!(settings.viewer.oldest_first);
            assert_eq!(settings.viewer.column_widths.get("path"), Some(&700));
            assert_eq!(settings.viewer.column_widths.len(), 2);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_column_widths_get_positioned_messages() {
    let text = messages(
        "version = 1
[viewer.column_widths]
path = 5
time = 99999
pth = 100
kind = 120
",
    );
    assert!(text.contains("viewer.column_widths.path"), "{text}");
    assert!(text.contains("viewer.column_widths.time"), "{text}");
    assert!(text.contains("did you mean `path`"), "{text}");
    assert!(!text.contains("column_widths.kind"), "{text}");
}

const WITH_RULES: &str = r#"version = 1

[[watch]]
id = "docs"
path = 'C:\Users\Me\Documents'

[[rule]]
name = "Config changed"
watches = ["docs"]
glob = "*.toml"
kinds = ["modified", "created"]
threshold = 3
window_s = 20
cooldown_s = 120

[[rule]]
name = "Deletes"
kinds = ["deleted"]
threshold = 50
window_s = 10
toast = false

[rule.command]
argv = ['C:\tools\alert.exe', "%path%", "%kind%"]
timeout_s = 15
confirmed = true
"#;

#[test]
fn rules_load_round_trip_and_files_without_them_still_load() {
    match load("version = 1\n", &ctx()) {
        Loaded::Ok { settings, .. } => assert_eq!(settings.rules, []),
        other => panic!("{other:?}"),
    }
    let Loaded::Ok { settings, .. } = load(WITH_RULES, &ctx()) else {
        panic!("{}", messages(WITH_RULES));
    };
    assert_eq!(settings.rules.len(), 2);
    assert_eq!(settings.rules[0].threshold, 3);
    assert_eq!(settings.rules[0].window_s, 20);
    assert!(settings.rules[0].toast);
    let command = settings.rules[1].command.as_ref().unwrap();
    assert_eq!(command.argv.len(), 3);
    assert!(command.confirmed);
    let text = to_toml(&settings).unwrap();
    match load(&text, &ctx()) {
        Loaded::Ok {
            settings: again, ..
        } => assert_eq!(*again, *settings),
        other => panic!("{other:?}\n{text}"),
    }
    // Rules are not written when there are none.
    assert!(!to_toml(&Settings::default()).unwrap().contains("rule"));
}

#[test]
fn a_bad_rule_gets_positioned_messages_naming_the_key() {
    let typo = messages(&WITH_RULES.replace("threshold = 3", "treshold = 3"));
    assert!(
        typo.contains("rule[0]") && typo.contains("did you mean `threshold`"),
        "{typo}"
    );
    let text = WITH_RULES
        .replace("kinds = [\"deleted\"]", "kinds = [\"vanished\"]")
        .replace("confirmed = true", "confirmed = false")
        .replace("watches = [\"docs\"]", "watches = [\"nope\"]");
    let shown = messages(&text);
    assert!(shown.contains("rule[1].kinds"), "{shown}");
    assert!(shown.contains("rule[1].command.confirmed"), "{shown}");
    assert!(shown.contains("rule[0].watches[0]"), "{shown}");
}

#[test]
fn two_rules_may_not_share_a_name() {
    let text = WITH_RULES.replace("name = \"Deletes\"", "name = \" config CHANGED \"");
    assert!(
        messages(&text).contains("another rule is called"),
        "{}",
        messages(&text)
    );
}

#[test]
fn an_unknown_key_in_the_command_table_is_found() {
    let text = WITH_RULES.replace("timeout_s = 15", "timeout = 15");
    assert!(
        messages(&text).contains("rule[1].command"),
        "{}",
        messages(&text)
    );
}

#[test]
fn a_hundred_rules_load_and_one_more_is_refused() {
    let file = |count: usize| {
        let mut text = String::from(
            "version = 1
",
        );
        for index in 0..count {
            text.push_str(&format!(
                "
[[rule]]
name = \"r{index}\"
threshold = 1
window_s = 1
"
            ));
        }
        text
    };
    let Loaded::Ok { settings, .. } = load(&file(crate::rules::MAX_RULES), &ctx()) else {
        panic!("{}", messages(&file(crate::rules::MAX_RULES)));
    };
    assert_eq!(settings.rules.len(), crate::rules::MAX_RULES);
    let text = messages(&file(crate::rules::MAX_RULES + 1));
    assert!(text.contains("at most 100 rules"), "{text}");
}
