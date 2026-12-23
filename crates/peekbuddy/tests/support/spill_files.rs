//! Whether the spill of an engine is replayed.

use std::path::Path;

/// Whether rows wait in a spill file: there is one per generation, and each is
/// removed once it is replayed.
pub fn is_spilled(data: &Path) -> bool {
    std::fs::read_dir(data.join("spill")).is_ok_and(|mut files| files.next().is_some())
}
