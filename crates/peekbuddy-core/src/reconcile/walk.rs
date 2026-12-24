//! The walk itself (#46); see the [module docs](super) for the rules.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{Depth, DirSource, Item, ListError, Listing, LiveLog, LiveRow, Meta, RowOut, Snapshot};
use crate::event::{Event, Flags, GapReason, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};

/// The separator of the relative paths in rows and listings.
const SEPARATOR: u16 = b'\\' as u16;

/// What a walk needs to know.
#[derive(Debug, Clone, Copy)]
pub struct Config<'a> {
    /// The root being reconciled.
    pub root: RootIdx,
    /// Its volume.
    pub vol: VolIdx,
    /// How much of the tree the watch covers: a [`Depth::Flat`] walk lists
    /// the root folder only (#651).
    pub depth: Depth,
    /// The gap that asked for the walk, if any.
    pub reason: Option<GapReason>,
    /// Checked once per directory; the walk stops and rolls back when set.
    pub cancel: &'a AtomicBool,
    /// Wall time (FILETIME ticks) and a monotonic count, now.
    pub clock: fn() -> (u64, u64),
    /// What the live stream created since the last walk, to find the entries
    /// that were created and deleted inside a gap (#290). `None` skips that.
    pub live: Option<&'a dyn LiveLog>,
    /// A log that cannot be read ends the walk as one to be repeated;
    /// otherwise it goes on with what was read.
    pub live_required: bool,
}

/// What a walk found.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about one walk, not a state"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary {
    /// Entries seen on disk.
    pub scanned: u64,
    /// Files among them.
    pub files: u64,
    /// Directories among them.
    pub dirs: u64,
    /// Difference rows written (not counting the state rows).
    pub changed: u64,
    /// Directories that could not be listed.
    pub denied: u64,
    /// This was the first walk of the root: only the snapshot was written.
    pub baseline: bool,
    /// The walk was cancelled; the snapshot is as it was before.
    pub cancelled: bool,
    /// The rows could not be made durable, or the live log not be read; the
    /// snapshot is as it was before, and the walk has to run again.
    pub not_durable: bool,
    /// The live log could not be read.
    pub log_unread: bool,
}

/// A directory still to list.
struct Frame {
    /// The snapshot id of the directory (0 for the root).
    id: i64,
    /// The path relative to the root.
    path: Vec<u16>,
    /// The snapshot does not know this directory: it is listed as a
    /// baseline, without rows.
    fresh: bool,
}

/// An entry that is only on one side, waiting for a rename partner.
struct Pending {
    path: Vec<u16>,
    meta: Meta,
    /// The snapshot id (0 for an entry that is only on disk).
    id: i64,
}

fn join(dir: &[u16], name: &[u16]) -> Vec<u16> {
    let mut path = Vec::with_capacity(dir.len() + 1 + name.len());
    path.extend_from_slice(dir);
    if !dir.is_empty() {
        path.push(SEPARATOR);
    }
    path.extend_from_slice(name);
    path
}

struct Walk<'a, R> {
    cfg: &'a Config<'a>,
    out: &'a mut R,
    summary: Summary,
}

impl<R: RowOut> Walk<'_, R> {
    fn event(&self, kind: Kind, meta: Option<&Meta>, name_len: usize) -> Event {
        let (ts, qpc) = (self.cfg.clock)();
        let meta = meta.copied().unwrap_or_default();
        Event {
            ts,
            qpc,
            src_ts: 0,
            source: Source::Reconcile,
            kind,
            raw_mask: 0,
            source_info: 0,
            is_dir: meta.is_dir(),
            size: meta.size,
            attrs: meta.attributes,
            reparse_tag: meta.reparse_tag,
            file_id: meta.file_id,
            parent_file_id: 0,
            usn: 0,
            vol: self.cfg.vol,
            root: self.cfg.root,
            name: NameRef {
                offset: 0,
                len: u16::try_from(name_len).unwrap_or(0),
            },
            name_kind: NameKind::Unknown,
            flags: Flags::NONE,
        }
    }

    fn row(&mut self, kind: Kind, path: &[u16], meta: &Meta) {
        let event = self.event(kind, Some(meta), path.len());
        self.out.row(&event, path);
        self.summary.changed += 1;
    }

    fn state_row(&mut self, kind: Kind, raw_mask: u32, counts: (u64, u64, u64)) {
        let mut event = self.event(kind, None, 0);
        event.raw_mask = raw_mask;
        event.size = counts.0;
        event.file_id = u128::from(counts.1);
        event.src_ts = counts.2;
        self.out.row(&event, &[]);
    }

    /// Ends a walk that has to run again: its finish row says it was not
    /// finished. The row is only queued, as the store may be behind.
    fn abandon<N: Snapshot>(mut self, snapshot: &mut N) -> Summary {
        snapshot.rollback();
        self.summary.not_durable = true;
        let counts = (self.summary.scanned, self.summary.changed, 0);
        self.state_row(Kind::ReconcileFinished, 1, counts);
        self.summary
    }
}

/// Walks the root and reports what differs from the snapshot.
///
/// # Errors
///
/// The snapshot's storage error; the transaction is rolled back.
pub fn run<S, N, R>(
    cfg: &Config<'_>,
    source: &mut S,
    snapshot: &mut N,
    out: &mut R,
) -> Result<Summary, N::Error>
where
    S: DirSource,
    N: Snapshot,
    R: RowOut,
{
    let root = cfg.root.0;
    let known = snapshot.baseline(root)?;
    snapshot.begin()?;
    match walk(cfg, source, snapshot, out, known) {
        Ok(summary) => Ok(summary),
        Err(error) => {
            if known.is_some() {
                let summary = Summary::default();
                Walk { cfg, out, summary }.abandon(snapshot);
            } else {
                snapshot.rollback();
            }
            Err(error)
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one pass over the tree; the steps read top to bottom"
)]
fn walk<S, N, R>(
    cfg: &Config<'_>,
    source: &mut S,
    snapshot: &mut N,
    out: &mut R,
    known_depth: Option<Depth>,
) -> Result<Summary, N::Error>
where
    S: DirSource,
    N: Snapshot,
    R: RowOut,
{
    let root = cfg.root.0;
    let baseline = known_depth.is_none();
    // The watch covers more than the snapshot knows: what is below the root
    // folder is new to it, and is taken as a baseline (#651).
    let deepening = known_depth == Some(Depth::Flat) && cfg.depth == Depth::Tree;
    let started = (cfg.clock)().1;
    let mut walk = Walk {
        cfg,
        out,
        summary: Summary {
            baseline,
            ..Summary::default()
        },
    };
    if !baseline {
        let reason = cfg.reason.map_or(0, |reason| {
            u32::from(Kind::Overflow(reason).to_wire().1) + 1
        });
        if cfg.reason == Some(GapReason::EngineNotRunning) {
            // Nothing watched the tree while the engine was down: the log
            // shows the gap, and the walk that follows closes it. The
            // decoder writes the gap rows of every other reason itself.
            walk.state_row(Kind::Overflow(GapReason::EngineNotRunning), 0, (0, 0, 0));
        }
        walk.state_row(Kind::ReconcileStarted, reason, (0, 0, 0));
    }
    if known_depth == Some(Depth::Tree) && cfg.depth == Depth::Flat {
        prune_below(snapshot, root)?;
    }
    let mut listing = Listing::new();
    let mut known = Listing::new();
    let mut created: Vec<Pending> = Vec::new();
    let mut deleted: Vec<Pending> = Vec::new();
    let mut root_listed = false;
    let mut stack = vec![Frame {
        id: 0,
        path: Vec::new(),
        fresh: baseline,
    }];
    let below = |item: &Item, id: i64, path: Vec<u16>| {
        // Links, mount points and placeholders are entries, not trees.
        (cfg.depth == Depth::Tree && item.meta.is_dir() && !item.meta.is_reparse()).then_some(
            Frame {
                id,
                path,
                fresh: baseline || deepening,
            },
        )
    };
    while let Some(frame) = stack.pop() {
        if cfg.cancel.load(Ordering::Acquire) {
            walk.summary.cancelled = true;
            break;
        }
        listing.clear();
        let listed = source.list(&frame.path, &mut listing);
        match listed {
            Ok(()) => root_listed |= frame.path.is_empty(),
            Err(ListError::Gone) => listing.clear(),
            Err(ListError::AccessDenied | ListError::Other) => {
                walk.summary.denied += 1;
                if !frame.fresh {
                    let meta = Meta::default();
                    walk.row(Kind::AccessDenied, &frame.path, &meta);
                }
                continue;
            }
        }
        known.clear();
        if !frame.fresh {
            snapshot.children(root, frame.id, &mut known)?;
        }
        listing.sort();
        known.sort();
        walk.summary.scanned += u64::try_from(listing.len()).unwrap_or(u64::MAX);
        let (mut i, mut j) = (0, 0);
        loop {
            let new = listing.items().get(i).copied();
            let old = known.items().get(j).copied();
            let order = match (&new, &old) {
                (None, None) => break,
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(n), Some(o)) => listing.cmp_names(n, &known, o),
            };
            match (order, new, old) {
                (std::cmp::Ordering::Equal, Some(n), Some(o)) => {
                    i += 1;
                    j += 1;
                    let name = listing.name(&n);
                    if n.meta.is_dir() == o.meta.is_dir() {
                        count(&mut walk.summary, &n);
                        let changed = n.meta.differs_from(&o.meta);
                        // The same metadata under the same spelling: the
                        // snapshot row is right as it is (#676).
                        let id = if n.meta == o.meta && name == known.name(&o) {
                            o.id
                        } else {
                            snapshot.upsert(root, frame.id, name, &n.meta, Some(o.id))?
                        };
                        // A path only for a row or a folder to go into.
                        if changed || (n.meta.is_dir() && !n.meta.is_reparse()) {
                            let path = join(&frame.path, name);
                            if changed {
                                walk.row(Kind::ReconciledModified, &path, &n.meta);
                            }
                            stack.extend(below(&n, id, path));
                        }
                    } else {
                        let path = join(&frame.path, name);
                        // A file became a directory or the reverse.
                        snapshot.remove(root, o.id)?;
                        deleted.push(Pending {
                            path: path.clone(),
                            meta: o.meta,
                            id: o.id,
                        });
                        count(&mut walk.summary, &n);
                        let id = snapshot.upsert(root, frame.id, name, &n.meta, None)?;
                        created.push(Pending {
                            path: path.clone(),
                            meta: n.meta,
                            id,
                        });
                        stack.extend(below(&n, id, path));
                    }
                }
                (std::cmp::Ordering::Less, Some(n), _) => {
                    i += 1;
                    let name = listing.name(&n);
                    let path = join(&frame.path, name);
                    count(&mut walk.summary, &n);
                    let id = snapshot.upsert(root, frame.id, name, &n.meta, None)?;
                    if !frame.fresh {
                        created.push(Pending {
                            path: path.clone(),
                            meta: n.meta,
                            id,
                        });
                    }
                    stack.extend(below(&n, id, path));
                }
                (_, _, Some(o)) => {
                    j += 1;
                    deleted.push(Pending {
                        path: join(&frame.path, known.name(&o)),
                        meta: o.meta,
                        id: o.id,
                    });
                }
                _ => break,
            }
        }
    }
    if walk.summary.cancelled {
        snapshot.rollback();
        let counts = (walk.summary.scanned, walk.summary.changed, 0);
        if !baseline {
            walk.state_row(Kind::ReconcileFinished, 1, counts);
        }
        walk.out.flush(cfg.cancel);
        return Ok(walk.summary);
    }
    if !baseline {
        settle(&mut walk, snapshot, root, &created, deleted)?;
        if let Some(live) = cfg.live {
            // The rows of the live stream must be durable to be read back:
            // what is missing in the log is missing in the lookup (#594).
            if !walk.out.flush(cfg.cancel) {
                return Ok(walk.abandon(snapshot));
            }
            // A path that is gone and that the walk did not already report as
            // deleted: created live, then deleted during the gap. A second
            // row for one that was reported is harmless (the derived view
            // folds it). Memory and probes stay bounded (#675): a path seen
            // a moment ago is not probed again, a gone path waits in a short
            // queue in case the live stream reports its delete, and the rows
            // are written as the queue moves on.
            let mut gone = GoneQueue::default();
            let mut cancelled = false;
            let read = live.since_last_walk(root, &mut |path, row| {
                if cfg.cancel.load(Ordering::Acquire) {
                    cancelled = true;
                    return false;
                }
                // What a wider watch recorded below the folder is not this
                // watch's business any more.
                if cfg.depth == Depth::Flat && path.contains(&SEPARATOR) {
                    return true;
                }
                match row {
                    LiveRow::Gone => gone.ended(path),
                    LiveRow::Created => {
                        if gone.seen(path) && !source.exists(path) {
                            gone.push(path, |path| {
                                walk.row(Kind::ReconciledDeleted, path, &Meta::default());
                            });
                        }
                    }
                }
                true
            });
            walk.summary.cancelled |= cancelled;
            walk.summary.log_unread = read.is_err();
            if !walk.summary.cancelled {
                gone.drain(|path| {
                    walk.row(Kind::ReconciledDeleted, path, &Meta::default());
                });
            }
            if walk.summary.cancelled {
                snapshot.rollback();
                let counts = (walk.summary.scanned, walk.summary.changed, 0);
                walk.state_row(Kind::ReconcileFinished, 1, counts);
                walk.out.flush(cfg.cancel);
                return Ok(walk.summary);
            }
            if walk.summary.log_unread && cfg.live_required {
                return Ok(walk.abandon(snapshot));
            }
        }
    }
    if baseline && root_listed {
        let counts = (walk.summary.files, walk.summary.dirs, 0);
        walk.state_row(Kind::BaselineEstablished, 0, counts);
    }
    if !walk.out.flush(cfg.cancel) {
        if baseline {
            snapshot.rollback();
            walk.summary.not_durable = true;
            return Ok(walk.summary);
        }
        return Ok(walk.abandon(snapshot));
    }
    if root_listed && known_depth != Some(cfg.depth) {
        snapshot.set_baselined(root, cfg.depth)?;
    }
    snapshot.commit()?;
    if !baseline {
        // Last of all: the next walk looks for live rows from the newest
        // finished walk on, so this row must never be in the log for a walk
        // that was rolled back, or without the rows before it. If it is lost
        // itself, the next walk only looks further back.
        let elapsed = (cfg.clock)().1.saturating_sub(started) / 100;
        let counts = (walk.summary.scanned, walk.summary.changed, elapsed);
        // 2: what came and went inside the gap may be missing.
        let mask = if walk.summary.log_unread { 2 } else { 0 };
        walk.state_row(Kind::ReconcileFinished, mask, counts);
        walk.out.flush(cfg.cancel);
    }
    Ok(walk.summary)
}

fn count(summary: &mut Summary, item: &Item) {
    if item.meta.is_dir() {
        summary.dirs += 1;
    } else {
        summary.files += 1;
    }
}

/// Forgets what is known below the subfolders of the root: the watch covers
/// the folder only, so a later change down there is no difference to report
/// (#651). No rows: nothing happened to those files.
fn prune_below<N: Snapshot>(snapshot: &mut N, root: u16) -> Result<(), N::Error> {
    let mut items = Listing::new();
    snapshot.children(root, 0, &mut items)?;
    let mut dirs: Vec<i64> = items
        .items()
        .iter()
        .filter(|item| item.meta.is_dir())
        .map(|item| item.id)
        .collect();
    while let Some(dir) = dirs.pop() {
        items.clear();
        snapshot.children(root, dir, &mut items)?;
        for item in items.items() {
            if item.meta.is_dir() {
                dirs.push(item.id);
            }
            snapshot.remove(root, item.id)?;
        }
    }
    Ok(())
}

/// Pairs renames, writes the creates and deletes, and drops what is gone
/// from the snapshot.
fn settle<R, N>(
    walk: &mut Walk<'_, R>,
    snapshot: &mut N,
    root: u16,
    created: &[Pending],
    mut deleted: Vec<Pending>,
) -> Result<(), N::Error>
where
    R: RowOut,
    N: Snapshot,
{
    // A deleted directory takes its known subtree with it.
    let mut subtree = Listing::new();
    let mut at = 0;
    while let Some(entry) = deleted.get(at) {
        at += 1;
        if !entry.meta.is_dir() || entry.meta.is_reparse() {
            continue;
        }
        let (parent_id, parent_path) = (entry.id, entry.path.clone());
        subtree.clear();
        snapshot.children(root, parent_id, &mut subtree)?;
        for item in subtree.items() {
            deleted.push(Pending {
                path: join(&parent_path, subtree.name(item)),
                meta: item.meta,
                id: item.id,
            });
        }
    }
    let mut by_id: HashMap<u128, usize> = HashMap::with_capacity(deleted.len());
    for (index, entry) in deleted.iter().enumerate() {
        if entry.meta.file_id != 0 {
            by_id.insert(entry.meta.file_id, index);
        }
    }
    let mut paired = vec![false; deleted.len()];
    for entry in created {
        let partner = by_id.get(&entry.meta.file_id).copied().filter(|&index| {
            deleted
                .get(index)
                .is_some_and(|d| d.meta.is_dir() == entry.meta.is_dir())
        });
        match partner {
            Some(index) if entry.meta.file_id != 0 => {
                by_id.remove(&entry.meta.file_id);
                if let Some(flag) = paired.get_mut(index) {
                    *flag = true;
                }
                walk.row(Kind::ReconciledRenamed, &entry.path, &entry.meta);
            }
            _ => walk.row(Kind::ReconciledCreated, &entry.path, &entry.meta),
        }
    }
    for (entry, was_paired) in deleted.iter().zip(&paired) {
        if !was_paired {
            walk.row(Kind::ReconciledDeleted, &entry.path, &entry.meta);
        }
        snapshot.remove(root, entry.id)?;
    }
    Ok(())
}

/// Paths of the live log a walk holds at once (#675).
const GONE_QUEUE: usize = 1_024;

/// The paths of the live log that are gone, waiting a little in case the
/// live stream reports their delete, and the hashes of the paths probed a
/// moment ago, so a path created a thousand times is probed once.
#[derive(Default)]
struct GoneQueue {
    waiting: std::collections::VecDeque<Vec<u16>>,
    probed: std::collections::VecDeque<u64>,
}

fn path_hash(path: &[u16]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &unit in path {
        for byte in unit.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

impl GoneQueue {
    /// Whether `path` is new to the recent probes (and notes it).
    fn seen(&mut self, path: &[u16]) -> bool {
        let hash = path_hash(path);
        if self.probed.contains(&hash) || self.waiting.iter().any(|waiting| waiting == path) {
            return false;
        }
        if self.probed.len() == GONE_QUEUE {
            self.probed.pop_front();
        }
        self.probed.push_back(hash);
        true
    }

    /// The live stream reported the end of `path`: no row for it, and a
    /// later create of it is probed again.
    fn ended(&mut self, path: &[u16]) {
        self.waiting.retain(|waiting| waiting != path);
        let hash = path_hash(path);
        self.probed.retain(|probed| *probed != hash);
    }

    /// Queues a gone path; the oldest one leaves through `report` when the
    /// queue is full.
    fn push(&mut self, path: &[u16], mut report: impl FnMut(&[u16])) {
        if self.waiting.len() == GONE_QUEUE
            && let Some(oldest) = self.waiting.pop_front()
        {
            report(&oldest);
        }
        self.waiting.push_back(path.to_vec());
    }

    /// Reports every path still waiting.
    fn drain(&mut self, mut report: impl FnMut(&[u16])) {
        while let Some(path) = self.waiting.pop_front() {
            report(&path);
        }
    }
}

#[cfg(test)]
mod tests;
