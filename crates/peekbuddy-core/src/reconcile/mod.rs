//! The reconciliation walk (#46): compare the real tree with the last known
//! state and log what the live stream missed.
//!
//! It is not polling. It runs after an overflow, a ring-full gap, a lost and
//! restored watch, and at engine start, and it only compares: names, 128-bit
//! file ids, sizes, write and change times, attributes and reparse tags. It
//! never opens file data and never descends into a reparse point.
//!
//! The pieces are traits so everything runs on Linux against fakes
//! ([`memory`]): [`DirSource`] lists a directory, [`Snapshot`] is the last
//! known state, [`RowOut`] takes the rows. [`walk::run`] ties them together.
//!
//! # Rows
//!
//! All rows have `source = Reconcile` and carry the path relative to the
//! root. A walk with a snapshot writes `ReconcileStarted`, one row per
//! difference (`ReconciledCreated`, `ReconciledModified`,
//! `ReconciledDeleted`, `ReconciledRenamed`, `AccessDenied`) and
//! `ReconcileFinished`. The first walk of a root only writes the snapshot and
//! one `BaselineEstablished` row.
//!
//! # What counts as a difference
//!
//! - Same name, same kind: modified when the file id, attributes or reparse
//!   tag differ, or, for files, the size, write time or change time. A
//!   directory's own times and size change with its entries and are not
//!   compared.
//! - Same name, file turned into a directory or the reverse: deleted, then
//!   created.
//! - A name only in the snapshot and a name only on disk with the same file
//!   id and kind: renamed. This pairs moves across directories too, and a
//!   moved directory pairs every entry below it.
//! - Everything else only in the snapshot is deleted (a directory takes its
//!   whole known subtree with it), everything else only on disk is created.
//!
//! Renames pair file ids that are equal in all 128 bits. A file system that
//! reuses ids can produce a false pair; FAT and exFAT ids are not stable, so
//! on those roots a rename degrades to delete and create.

pub mod dirinfo;
pub mod memory;
pub mod walk;

use std::cmp::Ordering;
use std::sync::atomic::AtomicBool;

use crate::event::Event;

/// What is known about one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Meta {
    /// The 128-bit file id.
    pub file_id: u128,
    /// `FileAttributes`.
    pub attributes: u32,
    /// `ReparsePointTag`.
    pub reparse_tag: u32,
    /// `EndOfFile`.
    pub size: u64,
    /// `LastWriteTime`.
    pub write_time: i64,
    /// `ChangeTime`.
    pub change_time: i64,
}

impl Meta {
    /// Whether the entry is a directory.
    #[must_use]
    pub const fn is_dir(&self) -> bool {
        self.attributes & dirinfo::ATTR_DIRECTORY != 0
    }

    /// Whether the entry is a reparse point.
    #[must_use]
    pub const fn is_reparse(&self) -> bool {
        self.attributes & dirinfo::ATTR_REPARSE_POINT != 0
    }

    /// Whether `self` (new) differs from `old` in a way worth a row.
    #[must_use]
    pub const fn differs_from(&self, old: &Self) -> bool {
        if self.file_id != old.file_id
            || self.attributes != old.attributes
            || self.reparse_tag != old.reparse_tag
        {
            return true;
        }
        !self.is_dir()
            && (self.size != old.size
                || self.write_time != old.write_time
                || self.change_time != old.change_time)
    }
}

/// One entry of a [`Listing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    start: usize,
    len: usize,
    /// What is known about the entry.
    pub meta: Meta,
    /// The snapshot's id of the entry (0 for an entry read from disk).
    pub id: i64,
}

/// A directory's entries with their names in one buffer, reused between
/// directories so a walk allocates a constant amount per listing.
#[derive(Debug, Default)]
pub struct Listing {
    items: Vec<Item>,
    units: Vec<u16>,
}

impl Listing {
    /// An empty listing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets the entries; the storage stays.
    pub fn clear(&mut self) {
        self.items.clear();
        self.units.clear();
    }

    /// Adds an entry.
    pub fn push(&mut self, name: &[u16], meta: Meta, id: i64) {
        self.items.push(Item {
            start: self.units.len(),
            len: name.len(),
            meta,
            id,
        });
        self.units.extend_from_slice(name);
    }

    /// Adds an entry whose name is given as an iterator of units.
    pub fn push_units(
        &mut self,
        len: usize,
        units: impl Iterator<Item = u16>,
        meta: Meta,
        id: i64,
    ) {
        let start = self.units.len();
        self.units.extend(units.take(len));
        let len = self.units.len() - start;
        self.items.push(Item {
            start,
            len,
            meta,
            id,
        });
    }

    /// The entries, in the order they were added or sorted.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether there are no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The name of `item`.
    #[must_use]
    pub fn name(&self, item: &Item) -> &[u16] {
        self.units
            .get(item.start..item.start + item.len)
            .unwrap_or_default()
    }

    /// Sorts the entries by name (code unit order).
    pub fn sort(&mut self) {
        let units = &self.units;
        self.items.sort_unstable_by(|a, b| {
            let name = |i: &Item| units.get(i.start..i.start + i.len).unwrap_or_default();
            name(a).cmp(name(b))
        });
    }

    /// Compares the names of two items of this listing and another.
    #[must_use]
    pub fn cmp_names(&self, a: &Item, other: &Self, b: &Item) -> Ordering {
        self.name(a).cmp(other.name(b))
    }
}

/// Why a directory could not be listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListError {
    /// Access was denied: the directory stays as it was in the snapshot.
    AccessDenied,
    /// The directory is gone (deleted since its parent was listed): it counts
    /// as empty.
    Gone,
    /// Any other failure: treated like a denied directory.
    Other,
}

/// Lists directories of a root.
pub trait DirSource {
    /// Fills `out` with the entries of the directory at `path` (relative to
    /// the root, `\` separated, empty for the root itself), without `.` and
    /// `..`.
    ///
    /// # Errors
    ///
    /// Why the directory could not be listed.
    fn list(&mut self, path: &[u16], out: &mut Listing) -> Result<(), ListError>;

    /// Whether an entry exists at `path` (relative to the root, `\`
    /// separated). A reparse point counts as an entry and is not followed.
    fn exists(&mut self, path: &[u16]) -> bool;
}

/// What the live stream logged since the last walk of a root (#290).
///
/// The snapshot is only moved by walks, so an entry that the live stream
/// logged as created and that was deleted during a gap is in neither the
/// snapshot nor on disk: the walk finds nothing to report. This is how the
/// walk learns of such entries.
pub trait LiveLog: std::fmt::Debug {
    /// Calls `each` with the path (relative to the root, `\` separated) of
    /// every entry that live rows of `root` created, renamed to, deleted or
    /// renamed away since the last finished walk of it, with which of the
    /// two it was, oldest first, until `each` returns `false`.
    ///
    /// # Errors
    ///
    /// [`LogUnread`] when a part of the log could not be read: `each` may
    /// have missed entries.
    fn since_last_walk(
        &self,
        root: u16,
        each: &mut dyn FnMut(&[u16], LiveRow) -> bool,
    ) -> Result<(), LogUnread>;
}

/// The live rows could not be read back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogUnread;

/// What a live row did to its path, for [`LiveLog::since_last_walk`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveRow {
    /// Created, or renamed to the path.
    Created,
    /// Deleted, or renamed away from the path: the live stream reported
    /// its end, so a walk must not report it again (#675).
    Gone,
}

/// How much of a root's tree a watch covers, and so how much of it the
/// snapshot knows (#651).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Depth {
    /// The folder itself, not what is below its subfolders.
    Flat,
    /// The whole tree.
    Tree,
}

impl Depth {
    /// The depth of a watch that is `recursive` or not.
    #[must_use]
    pub const fn of(recursive: bool) -> Self {
        if recursive { Self::Tree } else { Self::Flat }
    }
}

/// The last known state of the trees, kept on disk.
///
/// A walk works inside one transaction: [`Snapshot::begin`] first, then
/// reads and writes, then [`Snapshot::commit`] (or [`Snapshot::rollback`]
/// when the walk was cancelled or its rows could not be made durable), so the
/// snapshot never moves ahead of the rows that explain it.
pub trait Snapshot {
    /// The storage error.
    type Error: std::fmt::Display;

    /// How deep the baseline of the root goes; `None` without one.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn baseline(&mut self, root: u16) -> Result<Option<Depth>, Self::Error>;
    /// Makes what is known about `root` be about the folder at `path`: the
    /// snapshot is keyed by the watch's position, and the positions shift
    /// when a watch is removed, so a root whose folder differs from the one
    /// last recorded is forgotten and its next walk is a baseline. The
    /// default keeps everything.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn claim_root(&mut self, root: u16, path: &[u16]) -> Result<(), Self::Error> {
        let _ = (root, path);
        Ok(())
    }
    /// Marks the root as baselined to `depth`.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn set_baselined(&mut self, root: u16, depth: Depth) -> Result<(), Self::Error>;
    /// Starts the transaction.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn begin(&mut self) -> Result<(), Self::Error>;
    /// Makes the transaction durable.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn commit(&mut self) -> Result<(), Self::Error>;
    /// Drops the transaction.
    fn rollback(&mut self);
    /// Fills `out` with the known children of `parent` (0 is the root
    /// directory itself).
    ///
    /// # Errors
    ///
    /// The storage error.
    fn children(&mut self, root: u16, parent: i64, out: &mut Listing) -> Result<(), Self::Error>;
    /// Inserts or updates the entry `name` below `parent`; `existing` is its
    /// id when it is known. Returns the id.
    ///
    /// # Errors
    ///
    /// The storage error.
    fn upsert(
        &mut self,
        root: u16,
        parent: i64,
        name: &[u16],
        meta: &Meta,
        existing: Option<i64>,
    ) -> Result<i64, Self::Error>;
    /// Removes one entry (its children are removed by their own calls).
    ///
    /// # Errors
    ///
    /// The storage error.
    fn remove(&mut self, root: u16, id: i64) -> Result<(), Self::Error>;
}

/// Where the rows of a walk go.
pub trait RowOut {
    /// Takes one row; `name` is the path relative to the root.
    fn row(&mut self, event: &Event, name: &[u16]);
    /// Waits until the rows so far are durable; `false` when they are not, or
    /// when `stop` was set meanwhile (they are still on their way then).
    fn flush(&mut self, stop: &AtomicBool) -> bool;
}

#[cfg(test)]
mod tests {
    use super::{Listing, Meta};

    fn w(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn a_listing_counts_its_entries() {
        let mut listing = Listing::new();
        assert!(listing.is_empty());
        assert_eq!(listing.len(), 0);
        listing.push(&w("a"), Meta::default(), 1);
        assert!(!listing.is_empty());
        assert_eq!(listing.len(), 1);
    }

    #[test]
    fn units_taken_from_an_iterator_are_cut_at_the_length_and_keep_their_place() {
        let mut listing = Listing::new();
        listing.push(&w("first"), Meta::default(), 1);
        // The iterator holds more than the length and, in the next call, less.
        listing.push_units(3, w("second").into_iter(), Meta::default(), 2);
        listing.push_units(9, w("ab").into_iter(), Meta::default(), 3);
        let names: Vec<(String, i64)> = listing
            .items()
            .iter()
            .map(|item| (String::from_utf16_lossy(listing.name(item)), item.id))
            .collect();
        assert_eq!(
            names,
            [
                (String::from("first"), 1),
                (String::from("sec"), 2),
                (String::from("ab"), 3)
            ]
        );
    }
}
