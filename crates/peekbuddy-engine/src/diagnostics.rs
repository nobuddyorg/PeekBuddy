//! `peekbuddy --diagnostics [--full]` (#24, #161).
//!
//! The text a bug report pastes. Watched paths and user folders are redacted
//! unless `--full` is given; the default output has no absolute user paths.

use std::fmt::Write as _;

/// Build facts the exe knows at compile time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// Package version.
    pub version: String,
    /// Short git SHA, or `unknown`.
    pub git_sha: String,
    /// `rustc -V` of the build, or `unknown`.
    pub rustc: String,
    /// Key dependency versions as `(name, version)`.
    pub dependencies: Vec<(String, String)>,
}

impl Facts {
    /// Parses `name=version,name=version` as written by the exe's build
    /// script.
    #[must_use]
    pub fn parse_dependencies(list: &str) -> Vec<(String, String)> {
        list.split(',')
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, version)| (name.to_owned(), version.to_owned()))
            .collect()
    }
}

/// Everything `--diagnostics` prints.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnostics {
    /// Compile-time facts.
    pub facts: Facts,
    /// Bundled SQLite version, or why it is not known.
    pub sqlite: String,
    /// `major.minor.build.UBR`.
    pub os: String,
    /// Architecture the process runs as and whether that is native.
    pub arch: String,
    /// Renderer and adapter the viewer recorded last, if it did.
    pub renderer: Option<String>,
    /// Data directory, redacted unless `--full`.
    pub data_dir: String,
    /// How the data directory was chosen.
    pub data_mode: String,
    /// State of `settings.toml`, read without changing anything.
    pub settings: String,
    /// Whether an engine runs in this session.
    pub engine: String,
    /// Watch states, from the running engine's pipe: the count and each
    /// state in settings order (#628).
    pub watches: String,
    /// One line per watch with its id, path and state; only with `--full`,
    /// since paths name the user's folders.
    pub watch_paths: Vec<String>,
    /// The segments from the catalog: count, size, rows.
    pub store: String,
    /// The retention caps of the settings.
    pub retention: String,
    /// Crash logs and the segment-skip log in `logs\`.
    pub logs: String,
    /// Defender real-time protection, when the registry says.
    pub defender: String,
}

impl Diagnostics {
    /// The text, one `key: value` per line.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let mut line = |key: &str, value: &str| {
            let _ = writeln!(out, "{key}: {value}");
        };
        line(
            "PeekBuddy",
            &format!("{} ({})", self.facts.version, self.facts.git_sha),
        );
        line("rustc", &self.facts.rustc);
        for (name, version) in &self.facts.dependencies {
            line(&format!("dependency {name}"), version);
        }
        line("bundled SQLite", &self.sqlite);
        line("Windows", &self.os);
        line("architecture", &self.arch);
        line(
            "viewer renderer",
            self.renderer.as_deref().unwrap_or("not recorded yet"),
        );
        line("data directory", &self.data_dir);
        line("data mode", &self.data_mode);
        line("settings", &self.settings);
        line("engine", &self.engine);
        line("watches", &self.watches);
        for watch in &self.watch_paths {
            line("watch", watch);
        }
        line("store", &self.store);
        line("retention", &self.retention);
        line("logs", &self.logs);
        line("Defender real-time protection", &self.defender);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Diagnostics, Facts};

    fn diagnostics() -> Diagnostics {
        Diagnostics {
            facts: Facts {
                version: String::from("0.0.0"),
                git_sha: String::from("abcdef123456"),
                rustc: String::from("rustc 1.100.0"),
                dependencies: vec![(String::from("windows-sys"), String::from("0.61.2"))],
            },
            sqlite: String::from("3.50.4"),
            os: String::from("10.0.26100.5039"),
            arch: String::from("x86_64 (native)"),
            renderer: None,
            data_dir: String::from(r"%LOCALAPPDATA%\nobuddy\PeekBuddy"),
            data_mode: String::from("installed"),
            settings: String::from("ok, 0 watch(es)"),
            engine: String::from("not running"),
            watches: String::from("engine not running"),
            watch_paths: Vec::new(),
            store: String::from("2 segment(s), 12.3 MB, 104857 row(s)"),
            retention: String::from("30 days, 2048 MB, no row cap"),
            logs: String::from("0 crash log(s), no segments.log"),
            defender: String::from("on"),
        }
    }

    #[test]
    fn the_report_has_one_line_per_fact() {
        let text = diagnostics().render();
        insta::assert_snapshot!(text);
    }

    #[test]
    fn a_recorded_renderer_is_shown() {
        let mut data = diagnostics();
        data.renderer = Some(String::from("wgpu DX12 / Intel(R) Graphics"));
        assert!(
            data.render()
                .contains("viewer renderer: wgpu DX12 / Intel(R) Graphics\n")
        );
    }

    #[test]
    fn dependencies_are_parsed_from_the_build_script_format() {
        assert_eq!(
            Facts::parse_dependencies("windows-sys=0.61.2,regex-automata=0.4.18"),
            [
                (String::from("windows-sys"), String::from("0.61.2")),
                (String::from("regex-automata"), String::from("0.4.18")),
            ]
        );
        assert_eq!(Facts::parse_dependencies("").len(), 0);
    }
}
