//! `cargo xtask check-docs`: the user docs do not fall behind the releases
//! (#652). The README must not say PeekBuddy is unreleased, and every
//! how-to guide must be listed in `docs/how-to/index.md`.

use std::path::Path;

/// Phrases of the time before v1 that must not come back to the README.
const STALE: &[&str] = &[
    "not released yet",
    "planned for v1",
    "follow with v1",
    "follows with v1",
];

/// The folder of the how-to guides and its index.
const HOW_TO: &str = "docs/how-to";

pub fn run() -> Result<String, String> {
    run_in(Path::new("."))
}

/// The check on the repository at `root`.
fn run_in(root: &Path) -> Result<String, String> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))
    };
    let readme = read("README.md")?;
    let index = read(&format!("{HOW_TO}/index.md"))?;
    let mut pages = Vec::new();
    let dir = root.join(HOW_TO);
    for entry in std::fs::read_dir(&dir).map_err(|error| format!("{HOW_TO}: {error}"))? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if let Some(name) = page_name(&path) {
            pages.push(name);
        }
    }
    pages.sort();
    let problems = check(&readme, &index, &pages);
    if problems.is_empty() {
        Ok(format!(
            "check-docs: ok ({} how-to guides indexed)",
            pages.len()
        ))
    } else {
        Err(format!("check-docs failed:\n  {}", problems.join("\n  ")))
    }
}

/// The file name of a how-to page; `None` for the index and anything that is
/// not Markdown.
fn page_name(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    (path.extension().is_some_and(|ext| ext == "md") && name != "index.md").then(|| name.to_owned())
}

/// What is wrong with the README and the how-to index.
pub fn check(readme: &str, index: &str, pages: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let words = readme.split_whitespace().collect::<Vec<_>>().join(" ");
    let lowered = words.to_lowercase();
    for phrase in STALE {
        if lowered.contains(phrase) {
            out.push(format!("README.md says \"{phrase}\": v1 is released"));
        }
    }
    for page in pages {
        if !index.contains(&format!("]({page})")) {
            out.push(format!(
                "{HOW_TO}/{page} is not listed in {HOW_TO}/index.md"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn a_readme_that_says_unreleased_fails() {
        let problems = check("PeekBuddy is not\nreleased yet.", "", &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn a_how_to_missing_from_the_index_fails() {
        let pages = [String::from("a.md"), String::from("b.md")];
        let problems = check("ok", "- [A](a.md): one.", &pages);
        assert_eq!(
            problems,
            ["docs/how-to/b.md is not listed in docs/how-to/index.md"]
        );
    }

    #[test]
    fn the_repository_passes() {
        // The tests of a crate run in its own folder; the docs are one up.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        super::run_in(&root).unwrap();
    }
}
