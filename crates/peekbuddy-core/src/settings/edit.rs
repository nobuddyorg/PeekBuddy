//! Adding and removing watches on behalf of the viewer (#68).
//!
//! The engine decides, the viewer only shows: what may be watched, what the
//! user has to confirm and what is only worth a word of information are all
//! decided here, from the settings and the machine's two refused directories.
//! The functions are pure, so they run on Linux and are tested there.

use super::validate::{Context, exclude_issues, is_inside, is_unc, is_whole_drive, normalize_root};
use super::{Settings, Watch};
use crate::rules::Rule;

/// Something about a new watch the user should know. Notices never stop an
/// add, except [`Notice::WholeDrive`], which has to be confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// The root is a whole drive. Noisy, and memory grows with the number of
    /// watched directories (F8): the user confirms explicitly.
    WholeDrive,
    /// A network path: a 64 KiB buffer and a slow health check (F6).
    Network,
    /// The folder lies inside a recursive watch that already records it.
    CoveredBy {
        /// The id of the watch that covers it.
        id: String,
    },
    /// The folder contains watches that exist already; their events would
    /// be recorded once, the capture deduplicates by file identity.
    Covers {
        /// The ids of the contained watches.
        ids: Vec<String>,
    },
}

impl Notice {
    /// The sentence the viewer shows.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::WholeDrive => String::from(
                "This is a whole drive. It is noisy, and memory grows with the number of \
                 folders watched. Consider watching the folders you care about instead.",
            ),
            Self::Network => String::from(
                "This is a network folder. Network folders are not supported: PeekBuddy \
                 cannot promise to see every change there.",
            ),
            Self::CoveredBy { id } => {
                format!("This folder is already watched as part of the watch `{id}`.")
            }
            Self::Covers { ids } => format!(
                "This folder contains the watches {}. Each change is recorded once.",
                ids.iter()
                    .map(|id| format!("`{id}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

/// Why a watch cannot be added or removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The path is not usable at all.
    Invalid(String),
    /// The path is the data directory or inside it (ADR 0008).
    DataDir,
    /// The path is the export directory or inside it (F16).
    ExportDir,
    /// The root is watched already.
    Duplicate {
        /// The id of the watch with this root.
        id: String,
    },
    /// A whole drive needs the user's confirmation first.
    NeedsConfirmation(Notice),
    /// There is no watch with this id.
    Unknown(String),
    /// Too many watches for the id space to stay readable.
    TooMany,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => write!(f, "{message}"),
            Self::DataDir => write!(
                f,
                "That folder is PeekBuddy's own data folder (or inside it). Watching it \
                 would record PeekBuddy writing its own log."
            ),
            Self::ExportDir => write!(
                f,
                "That folder is the export folder (or inside it). Watching it would record \
                 PeekBuddy writing its own exports."
            ),
            Self::Duplicate { id } => write!(f, "That folder is already watched (`{id}`)."),
            Self::NeedsConfirmation(notice) => write!(f, "{}", notice.text()),
            Self::Unknown(id) => write!(f, "There is no watch `{id}`."),
            Self::TooMany => write!(f, "There are too many watches."),
        }
    }
}

impl std::error::Error for Refusal {}

/// The most watches one file may hold; also keeps generated ids unique with
/// a short counter.
pub const MAX_WATCHES: usize = 256;

/// The highest counter tried for an id that clashes: every existing watch
/// can take at most one, so one more than the cap is always free. A literal
/// (a test checks it against [`MAX_WATCHES`]) so that no arithmetic is left
/// to mutate.
const ID_COUNTER_LIMIT: usize = 258;

/// What a successful add did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// The new watch, as stored.
    pub watch: Watch,
    /// Information for the user.
    pub notices: Vec<Notice>,
}

/// What a successful removal did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removed {
    /// The watch that was taken out.
    pub watch: Watch,
    /// What happened to the rules that named it.
    pub rules: Affected,
}

/// The rules that name a watch, by what removing the watch does to them
/// (#617): a rule must not name a watch that does not exist, or the next
/// start refuses the whole file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Affected {
    /// Rules that named only this watch: they go with it.
    pub deleted: Vec<String>,
    /// Rules that name other watches too: they lose this one.
    pub narrowed: Vec<String>,
}

impl Affected {
    /// What removing the watch `id` does to `rules`, without doing it.
    #[must_use]
    pub fn of(rules: &[Rule], id: &str) -> Self {
        let mut affected = Self::default();
        for rule in rules
            .iter()
            .filter(|rule| rule.watches.iter().any(|w| w == id))
        {
            if rule.watches.iter().all(|w| w == id) {
                affected.deleted.push(rule.name.clone());
            } else {
                affected.narrowed.push(rule.name.clone());
            }
        }
        affected
    }

    /// Whether no rule names the watch.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.deleted.is_empty() && self.narrowed.is_empty()
    }

    /// The effect in words, for the question before a removal and the
    /// answer after it; empty when no rule names the watch.
    #[must_use]
    pub fn describe(&self) -> String {
        let quoted = |names: &[String]| {
            names
                .iter()
                .map(|name| format!("\"{name}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut parts = Vec::new();
        if !self.deleted.is_empty() {
            parts.push(format!(
                "deletes the rule{} {} (it names only this watch)",
                if self.deleted.len() == 1 { "" } else { "s" },
                quoted(&self.deleted)
            ));
        }
        if !self.narrowed.is_empty() {
            parts.push(format!(
                "takes this watch out of the rule{} {}",
                if self.narrowed.len() == 1 { "" } else { "s" },
                quoted(&self.narrowed)
            ));
        }
        parts.join("; ")
    }
}

/// Whether `path` is the data or export directory of `ctx`, or inside one.
/// Both sides must be in the same spelling: the engine passes the forms the
/// file system resolved (long names, final paths), so a short `RUNNER~1` name
/// or a junction into the data folder is caught too.
#[must_use]
pub fn inside_own_folders(path: &str, ctx: &Context) -> Option<Refusal> {
    let normalised = normalize_root(path.trim()).ok()?;
    for (refusal, dir) in [
        (Refusal::DataDir, Some(&ctx.data_dir)),
        (Refusal::ExportDir, ctx.export_dir.as_ref()),
    ] {
        let dir = dir.and_then(|dir| normalize_root(dir).ok());
        if dir.is_some_and(|dir| is_inside(&normalised, &dir)) {
            return Some(refusal);
        }
    }
    None
}

/// Checks `path` against `settings` and `ctx` without changing anything.
///
/// # Errors
///
/// The [`Refusal`]; a whole drive is refused with
/// [`Refusal::NeedsConfirmation`] unless `confirmed`.
pub fn check(
    settings: &Settings,
    path: &str,
    confirmed: bool,
    ctx: &Context,
) -> Result<(String, Vec<Notice>), Refusal> {
    let normalised = normalize_root(path.trim()).map_err(Refusal::Invalid)?;
    if let Some(refusal) = inside_own_folders(&normalised, ctx) {
        return Err(refusal);
    }
    if settings.watches.len() >= MAX_WATCHES {
        return Err(Refusal::TooMany);
    }
    let mut notices = Vec::new();
    let mut covered_by = None;
    let mut covers = Vec::new();
    for watch in &settings.watches {
        let Ok(existing) = normalize_root(&watch.path) else {
            continue;
        };
        if existing.eq_ignore_ascii_case(&normalised) {
            return Err(Refusal::Duplicate {
                id: watch.id.clone(),
            });
        }
        if watch.recursive && is_inside(&normalised, &existing) && covered_by.is_none() {
            covered_by = Some(watch.id.clone());
        }
        if is_inside(&existing, &normalised) {
            covers.push(watch.id.clone());
        }
    }
    if is_whole_drive(&normalised) {
        if !confirmed {
            return Err(Refusal::NeedsConfirmation(Notice::WholeDrive));
        }
        notices.push(Notice::WholeDrive);
    }
    if is_unc(&normalised) {
        notices.push(Notice::Network);
    }
    if let Some(id) = covered_by {
        notices.push(Notice::CoveredBy { id });
    }
    if !covers.is_empty() {
        notices.push(Notice::Covers { ids: covers });
    }
    Ok((normalised, notices))
}

/// Adds a watch on `path`, with its subfolders when `recursive`.
///
/// # Errors
///
/// See [`check`].
pub fn add_watch(
    settings: &mut Settings,
    path: &str,
    recursive: bool,
    confirmed: bool,
    ctx: &Context,
) -> Result<Added, Refusal> {
    let (normalised, notices) = check(settings, path, confirmed, ctx)?;
    let watch = Watch {
        id: new_id(settings, &normalised),
        path: normalised,
        recursive,
        ..Watch::default()
    };
    settings.watches.push(watch.clone());
    Ok(Added { watch, notices })
}

/// Removes the watch `id`. Rows already recorded stay in the log. The rules
/// that name it lose it, and a rule that named only it is deleted (see
/// [`Affected`]), so the file stays valid.
///
/// # Errors
///
/// [`Refusal::Unknown`] when there is no such watch.
pub fn remove_watch(settings: &mut Settings, id: &str) -> Result<Removed, Refusal> {
    let index = settings
        .watches
        .iter()
        .position(|watch| watch.id == id && watch.derived_from.is_none())
        .ok_or_else(|| Refusal::Unknown(id.to_owned()))?;
    let rules = Affected::of(&settings.rules, id);
    settings.rules.retain_mut(|rule| {
        let named = rule.watches.len();
        rule.watches.retain(|w| w != id);
        named == 0 || !rule.watches.is_empty()
    });
    Ok(Removed {
        watch: settings.watches.remove(index),
        rules,
    })
}

/// How a folder is watched: what the options of a watch change (#651).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchOptions {
    /// With its subfolders.
    pub recursive: bool,
    /// Globs to hide in this watch only.
    pub exclude_globs: Vec<String>,
    /// Presets for this watch only.
    pub presets: Vec<String>,
}

impl WatchOptions {
    /// The options of `watch` as they are.
    #[must_use]
    pub fn of(watch: &Watch) -> Self {
        Self {
            recursive: watch.recursive,
            exclude_globs: watch.exclude_globs.clone(),
            presets: watch.presets.clone(),
        }
    }

    /// What is wrong with them, in words: a glob that does not compile, a
    /// preset that does not exist. Empty when nothing is.
    #[must_use]
    pub fn problems(&self) -> Vec<String> {
        exclude_issues(&self.exclude_globs, &self.presets)
    }
}

/// Changes the options of the watch `id`; returns those it had.
///
/// # Errors
///
/// [`Refusal::Unknown`] when there is no such watch, [`Refusal::Invalid`]
/// for a glob that does not compile or a preset that does not exist; nothing
/// changes then.
pub fn set_watch_options(
    settings: &mut Settings,
    id: &str,
    options: &WatchOptions,
) -> Result<WatchOptions, Refusal> {
    let watch = settings
        .watches
        .iter_mut()
        .find(|watch| watch.id == id && watch.derived_from.is_none())
        .ok_or_else(|| Refusal::Unknown(id.to_owned()))?;
    let problems = options.problems();
    if !problems.is_empty() {
        return Err(Refusal::Invalid(problems.join("; ")));
    }
    let before = WatchOptions::of(watch);
    watch.recursive = options.recursive;
    watch.exclude_globs.clone_from(&options.exclude_globs);
    watch.presets.clone_from(&options.presets);
    Ok(before)
}

/// A stable id for a new root: the folder name in the id alphabet and eight
/// hex digits of the path's hash. The same folder gets the same id when it
/// is added again, so an id never means two different folders; a clash
/// between current watches gets a counter.
#[must_use]
pub fn new_id(settings: &Settings, normalised: &str) -> String {
    let leaf = normalised
        .trim_end_matches('\\')
        .rsplit('\\')
        .next()
        .unwrap_or_default();
    let mut slug: String = leaf
        .chars()
        .map(|c| {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '-'
            }
        })
        .collect();
    // A drive root's leaf is `c:`.
    slug = slug.trim_matches('-').to_owned();
    if slug.is_empty() {
        slug.push_str("root");
    }
    slug.truncate(40);
    let base = format!(
        "{slug}-{:08x}",
        fnv1a(&normalised.to_lowercase()) & 0xffff_ffff
    );
    let taken = |id: &str| settings.watches.iter().any(|watch| watch.id == id);
    if !taken(&base) {
        return base;
    }
    (2..=ID_COUNTER_LIMIT)
        .map(|n| format!("{base}-{n}"))
        .find(|id| !taken(id))
        .unwrap_or(base)
}

fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "tests may panic and index"
)]
mod tests;
