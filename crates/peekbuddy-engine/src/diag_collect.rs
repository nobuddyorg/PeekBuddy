//! Gathers the facts of `--diagnostics` on Windows.

use std::path::Path;

use peekbuddy_win::metrics::{Arch, arch, current_process};
use peekbuddy_win::osinfo;
use peekbuddy_win::single_instance::SingleInstance;

use crate::diagnostics::{Diagnostics, Facts};
use crate::portable::Decision;
use crate::{Names, datadir};

/// File in the data directory where the viewer records its renderer and
/// adapter (#65): one line, `<renderer> / <adapter>`.
pub const RENDERER_FILE: &str = "renderer.txt";

fn redact(root: &Path, decision: Decision) -> String {
    if matches!(decision, Decision::Portable) {
        return String::from(r"<exe folder>\data");
    }
    let local = known_folders::get_known_folder_path(known_folders::KnownFolder::LocalAppData);
    match local.and_then(|local| root.strip_prefix(local).ok().map(Path::to_path_buf)) {
        Some(rest) => format!(r"%LOCALAPPDATA%\{}", rest.display()),
        None => String::from("<custom location>"),
    }
}

fn describe(decision: Decision) -> String {
    match decision {
        Decision::Portable => String::from("portable"),
        Decision::Installed(None) => String::from("installed"),
        Decision::Installed(Some(why)) => format!("installed ({})", why.describe()),
    }
}

/// The watches of the running engine, asked on its pipe: `N (state, ...)`,
/// and with `full` one `id: path (state)` line per watch.
fn watches_lines(full: bool, data_dir: Option<&Path>) -> (String, Vec<String>) {
    let asked = crate::ipc_server::pipe_name(data_dir)
        .and_then(|name| crate::ipc_server::list_watches_of(&name, &std::env::current_exe()?));
    match asked {
        Ok(list) => (
            watches_summary(&list),
            if full {
                list.iter()
                    .map(|watch| format!("{}: {} ({})", watch.id, watch.path, watch.state.name()))
                    .collect()
            } else {
                Vec::new()
            },
        ),
        Err(error) => (format!("the engine did not answer: {error}"), Vec::new()),
    }
}

/// `1 (live)`, `3 (live, paused, lost)`: the count and each state.
fn watches_summary(list: &[peekbuddy_core::ipc::WatchInfo]) -> String {
    let states: Vec<&str> = list
        .iter()
        .map(|watch| {
            if watch.armed {
                watch.state.name()
            } else {
                "not armed until the next start"
            }
        })
        .collect();
    if states.is_empty() {
        String::from("0")
    } else {
        format!("{} ({})", states.len(), states.join(", "))
    }
}

/// The segments the catalog knows, without creating a catalog.
fn store_line(segments: &Path) -> String {
    let path = segments.join("catalog.db");
    if !path.is_file() {
        return String::from("no catalog yet (created on the first engine start)");
    }
    let listed = peekbuddy_store::catalog::Catalog::open_for_reading(&path)
        .map_err(|error| error.to_string())
        .and_then(|catalog| catalog.list().map_err(|error| error.to_string()));
    match listed {
        Ok(rows) => {
            let bytes: i64 = rows.iter().map(|row| row.bytes).sum();
            let events: i64 = rows.iter().map(|row| row.rows).sum();
            format!(
                "{} segment(s), {:.1} MB, {events} row(s) in the catalog",
                rows.len(),
                // Display only: a size in MB with one digit.
                f64::from(u32::try_from(bytes / 100_000).unwrap_or(u32::MAX)) / 10.0
            )
        }
        Err(error) => format!("catalog unreadable: {error}"),
    }
}

/// The size of `snapshot.db` with its WAL (#669): the WAL of a large walk
/// is truncated after it, so a big number here is worth a report.
fn snapshot_line(root: &Path) -> String {
    let size = |name: &str| std::fs::metadata(root.join(name)).map(|meta| meta.len());
    match size("snapshot.db") {
        Ok(db) => {
            let wal = size("snapshot.db-wal").unwrap_or(0);
            format!(
                "snapshot.db {} with its WAL",
                megabytes(db.saturating_add(wal))
            )
        }
        Err(_) => String::from("no snapshot.db yet"),
    }
}

/// `bytes` in MB with one digit, for display.
fn megabytes(bytes: u64) -> String {
    format!(
        "{:.1} MB",
        f64::from(u32::try_from(bytes / 100_000).unwrap_or(u32::MAX)) / 10.0
    )
}

/// The caps of `settings.toml`, read without writing.
fn retention_line(root: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(root.join("settings.toml")) else {
        return String::from("no settings file yet");
    };
    let context = peekbuddy_core::settings::Context {
        data_dir: root.to_string_lossy().into_owned(),
        export_dir: None,
    };
    let peekbuddy_core::settings::Loaded::Ok { settings, .. } =
        peekbuddy_core::settings::load(&text, &context)
    else {
        return String::from("unknown (the settings file does not load)");
    };
    let store = &settings.store;
    format!(
        "{}, {}, {}",
        store
            .max_age_days
            .map_or_else(|| String::from("no age cap"), |days| format!("{days} days")),
        store
            .max_total_mb
            .map_or_else(|| String::from("no size cap"), |mb| format!("{mb} MB")),
        store
            .max_rows
            .map_or_else(|| String::from("no row cap"), |rows| format!("{rows} rows")),
    )
}

/// How many crash logs there are and whether a segment was skipped.
fn logs_line(logs: &Path) -> String {
    let crashes = std::fs::read_dir(logs).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("crash-"))
            .count()
    });
    let skipped = if logs.join("segments.log").is_file() {
        "segments.log exists (a segment was skipped)"
    } else {
        "no segments.log"
    };
    format!("{crashes} crash log(s), {skipped}")
}

/// Collects everything `--diagnostics` prints. `full` shows the real data
/// directory and the watched paths instead of hiding them.
/// `isolated` is the directory of `--data-dir` (tests); `None` is the
/// user's.
#[must_use]
pub fn collect(facts: Facts, full: bool, isolated: Option<&Path>) -> Diagnostics {
    let located = match isolated {
        Some(root) => Ok((root.to_path_buf(), Decision::Installed(None))),
        None => std::env::current_exe()
            .map_err(|error| error.to_string())
            .and_then(|exe| datadir::locate(&exe).map_err(|error| error.to_string())),
    };
    let mut settings = String::from("unknown");
    let mut store = String::from("unknown");
    let mut retention = String::from("unknown");
    let mut logs = String::from("unknown");
    let (data_dir, data_mode, renderer) = match located {
        Ok((root, decision)) => {
            store = format!(
                "{}; {}",
                store_line(&root.join("segments")),
                snapshot_line(&root)
            );
            retention = retention_line(&root);
            logs = logs_line(&root.join("logs"));
            let shown = if full {
                root.display().to_string()
            } else {
                redact(&root, decision)
            };
            settings =
                crate::settings::inspect(&root.join("settings.toml"), &root.to_string_lossy());
            let renderer = std::fs::read_to_string(root.join(RENDERER_FILE))
                .ok()
                .and_then(|text| text.lines().next().map(str::to_owned));
            (shown, describe(decision), renderer)
        }
        Err(error) => (format!("unknown ({error})"), String::from("unknown"), None),
    };
    let running = matches!(
        SingleInstance::acquire(&Names::new(isolated).mutex),
        Ok(None)
    );
    let arch_text = arch(current_process()).map_or_else(
        |_| String::from("unknown"),
        |arch| {
            format!(
                "{} ({}; machine {})",
                Arch::name(arch.process.max(arch.native)),
                if arch.emulated() {
                    "emulated"
                } else {
                    "native"
                },
                Arch::name(arch.native),
            )
        },
    );
    let (watches, watch_paths) = if running {
        watches_lines(full, isolated)
    } else {
        (String::from("engine not running"), Vec::new())
    };
    Diagnostics {
        facts,
        sqlite: peekbuddy_store::sqlite_version().to_owned(),
        os: osinfo::update_build_revision().map_or_else(osinfo::os_build, |ubr| {
            format!("{}.{ubr}", osinfo::os_build())
        }),
        arch: arch_text,
        renderer,
        data_dir,
        data_mode,
        settings,
        engine: String::from(if running { "running" } else { "not running" }),
        watches,
        watch_paths,
        store,
        retention,
        logs,
        defender: match osinfo::defender_realtime_enabled() {
            Some(true) => String::from("on"),
            Some(false) => String::from("off"),
            None => String::from("unknown"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::collect;
    use crate::diagnostics::Facts;

    #[test]
    fn the_default_output_has_no_absolute_user_path() {
        let text = collect(Facts::default(), false, None).render();
        let user = std::env::var("USERPROFILE").unwrap();
        assert!(!text.contains(&user), "{text}");
        assert!(!text.to_lowercase().contains(r"c:\users"), "{text}");
    }

    #[test]
    fn full_shows_the_real_data_directory() {
        let text = collect(Facts::default(), true, None).render();
        assert!(
            text.to_lowercase().contains(r"\nobuddy\peekbuddy"),
            "{text}"
        );
    }

    /// #669: the store line names the size of the snapshot with its WAL.
    #[test]
    fn the_snapshot_is_listed_with_its_wal() {
        let dir = std::env::temp_dir().join(format!("pb-diag-snapshot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text = collect(Facts::default(), false, Some(&dir)).render();
        assert!(text.contains("no snapshot.db yet"), "{text}");
        std::fs::write(dir.join("snapshot.db"), vec![0_u8; 1_000_000]).unwrap();
        std::fs::write(dir.join("snapshot.db-wal"), vec![0_u8; 500_000]).unwrap();
        let text = collect(Facts::default(), false, Some(&dir)).render();
        assert!(text.contains("snapshot.db 1.5 MB with its WAL"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_facts_come_from_this_machine() {
        let text = collect(Facts::default(), false, None).render();
        assert!(text.contains("Windows: 10.0."), "{text}");
        assert!(text.contains("architecture: "), "{text}");
        assert!(text.contains("data mode: installed"), "{text}");
    }

    #[test]
    fn the_data_directory_is_redacted_by_where_it_lives() {
        use std::path::Path;

        use super::redact;
        use crate::portable::Decision;

        assert_eq!(
            redact(Path::new(r"D:\tools\pb\data"), Decision::Portable),
            r"<exe folder>\data"
        );
        let local =
            known_folders::get_known_folder_path(known_folders::KnownFolder::LocalAppData).unwrap();
        assert_eq!(
            redact(
                &local.join("nobuddy").join("PeekBuddy"),
                Decision::Installed(None)
            ),
            r"%LOCALAPPDATA%\nobuddy\PeekBuddy"
        );
        assert_eq!(
            redact(Path::new(r"D:\elsewhere"), Decision::Installed(None)),
            "<custom location>"
        );
    }
}
