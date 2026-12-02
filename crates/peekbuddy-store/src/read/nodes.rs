//! The nodes a subtree or name filter matches in one segment (#657).
//!
//! The id walk of a node filter used to test `node_id IN (subquery)`, and
//! SQLite built that whole set again at every execution: a recursive CTE for
//! a subtree, the trigram index or a `LIKE` scan for a name. A broad filter
//! paid hundreds of milliseconds to seconds per page call, on every scroll
//! page and every idle tail poll.
//!
//! A [`NodeSet`] is that set as a bitmap over the segment's node ids, built
//! in steps that stop with the scan budget and kept in the reader's cache of
//! the segment between calls. A step is one of:
//!
//! - a subtree's nodes through the recursive CTE, capped at [`STEP_HITS`]
//!   nodes: a small subtree is complete in one step;
//! - for a larger subtree, [`STEP_NODES`] node ids in order, each node in the
//!   subtree when its parent is (a parent is always written before its
//!   children);
//! - [`STEP_HITS`] hits of the trigram index for a name of three characters
//!   or more, so a rare name is complete in one step;
//! - [`STEP_NODES`] node ids through `LIKE` for a shorter name.
//!
//! Nodes are never changed once written, so the set only grows: the nodes
//! the writer adds to the open segment later are classified when a call
//! first sees them. The name test stays the database's (the trigram index
//! folds case and diacritics, `LIKE` only ASCII case), so a row matches the
//! same nodes on either statement.
//!
//! While the matched nodes are at most [`SELECTIVE_EVENTS`], the build also
//! counts their events up to that number: few events take the index
//! statement and a sort instead of the id walk, decided once per segment and
//! filter instead of once per call.

use rusqlite::Connection;

use super::SELECTIVE_EVENTS;

/// Node ids one ordered step of the build looks at.
pub const STEP_NODES: i64 = 8_192;
/// Nodes one step takes from the recursive CTE or the trigram index.
pub const STEP_HITS: i64 = 2_048;

/// The node tests of a filter, resolved against one segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeSpec {
    /// The node of the subtree's directory.
    pub subtree: Option<i64>,
    /// The name test.
    pub name: Option<NameTest>,
}

/// How a name is tested, with the text the statement binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameTest {
    /// An FTS5 phrase for the trigram index (three characters or more).
    Trigram(String),
    /// A `LIKE ... ESCAPE '\'` pattern (shorter names).
    Like(String),
}

/// A set of node ids from `base` on, one bit each.
#[derive(Debug, Default)]
struct Bits {
    base: i64,
    words: Vec<u64>,
}

impl Bits {
    const fn new(base: i64) -> Self {
        Self {
            base,
            words: Vec::new(),
        }
    }

    fn slot(&self, id: i64) -> Option<(usize, u64)> {
        let offset = usize::try_from(id.checked_sub(self.base)?).ok()?;
        Some((offset / 64, 1 << (offset % 64)))
    }

    fn insert(&mut self, id: i64) {
        let Some((word, bit)) = self.slot(id) else {
            return;
        };
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        if let Some(slot) = self.words.get_mut(word) {
            *slot |= bit;
        }
    }

    fn contains(&self, id: i64) -> bool {
        self.slot(id)
            .and_then(|(word, bit)| self.words.get(word).map(|slot| slot & bit != 0))
            .unwrap_or(false)
    }
}

/// The nodes of one segment that pass a [`NodeSpec`], so far.
#[derive(Debug)]
pub struct NodeSet {
    spec: NodeSpec,
    /// The subtree's nodes; without a name test, also the matches.
    subtree: Bits,
    /// Node ids up to this one are classified for the subtree.
    subtree_covered: i64,
    /// The nodes that pass the name test and the subtree.
    matched: Bits,
    /// Node ids up to this one are classified for every test.
    covered: i64,
    /// The matched nodes while there are at most `SELECTIVE_EVENTS` of them
    /// and their events are no more; `None` once either is passed.
    few: Option<Vec<i64>>,
    /// The events of the nodes in `few`.
    events: i64,
}

impl NodeSet {
    /// An empty set for `spec`: nothing classified yet.
    #[must_use]
    pub fn new(spec: NodeSpec) -> Self {
        // A node of the subtree has a higher id than its directory.
        let base = spec.subtree.unwrap_or(0);
        Self {
            subtree: Bits::new(base),
            subtree_covered: base.saturating_sub(1),
            matched: Bits::new(base),
            covered: base.saturating_sub(1),
            few: Some(Vec::new()),
            events: 0,
            spec,
        }
    }

    /// Whether this set answers `spec`.
    #[must_use]
    pub fn is_for(&self, spec: &NodeSpec) -> bool {
        self.spec == *spec
    }

    /// Whether `node` passes. A node newer than the set is unknown; callers
    /// extend the set first (see [`NodeSet::knows`]).
    #[must_use]
    pub fn contains(&self, node: i64) -> bool {
        if self.spec.name.is_some() {
            self.matched.contains(node)
        } else {
            self.subtree.contains(node)
        }
    }

    /// Whether `node` is classified.
    #[must_use]
    pub const fn knows(&self, node: i64) -> bool {
        node <= self.covered
    }

    /// Whether the events of the matched nodes are few enough for the index
    /// statement; meaningful once the set is complete.
    #[must_use]
    pub const fn selective(&self) -> bool {
        self.few.is_some()
    }

    /// Classifies the nodes up to the segment's newest, a step at a time,
    /// until `stop` says the time is up; at least one step runs. `Ok(true)`
    /// when every node is classified.
    ///
    /// # Errors
    ///
    /// SQLite's error.
    pub fn extend(
        &mut self,
        conn: &Connection,
        stop: &mut dyn FnMut() -> bool,
    ) -> rusqlite::Result<bool> {
        let newest: i64 = conn
            .prepare_cached("SELECT coalesce(max(id), 0) FROM node")?
            .query_row([], |row| row.get(0))?;
        while self.covered < newest {
            self.step(conn, newest)?;
            if self.covered < newest && stop() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// One step of the build towards `newest`.
    fn step(&mut self, conn: &Connection, newest: i64) -> rusqlite::Result<()> {
        if let Some(top) = self.spec.subtree
            && self.subtree_covered < newest
        {
            let first = self.subtree_covered < top;
            if !(first && self.small_subtree(conn, top, newest)?) {
                let end = self.subtree_covered.saturating_add(STEP_NODES).min(newest);
                self.subtree_range(conn, top, end)?;
            }
            if self.spec.name.is_none() {
                self.covered = self.subtree_covered;
            }
            return Ok(());
        }
        match self.spec.name.clone() {
            Some(NameTest::Trigram(phrase)) => self.trigram_step(conn, &phrase, newest),
            Some(NameTest::Like(pattern)) => self.like_step(conn, &pattern, newest),
            None => {
                self.covered = newest;
                Ok(())
            }
        }
    }

    /// The whole subtree through the recursive CTE when it has at most
    /// [`STEP_HITS`] nodes; `false` (and nothing kept) when it has more.
    fn small_subtree(
        &mut self,
        conn: &Connection,
        top: i64,
        newest: i64,
    ) -> rusqlite::Result<bool> {
        let mut statement = conn.prepare_cached(
            "WITH RECURSIVE sub(id) AS (SELECT ?1 UNION ALL \
             SELECT n.id FROM node n JOIN sub ON n.parent_id = sub.id LIMIT ?2) \
             SELECT id FROM sub",
        )?;
        let ids = statement.query_map([top, STEP_HITS + 1], |row| row.get::<_, i64>(0))?;
        let mut found = Vec::new();
        for id in ids {
            found.push(id?);
        }
        if found.len() > usize::try_from(STEP_HITS).unwrap_or(usize::MAX) {
            return Ok(false);
        }
        // Nodes written after `newest` may be among them: the next ordered
        // step looks at them again, and a second insert changes nothing.
        found.retain(|id| *id <= newest);
        for &id in &found {
            self.subtree.insert(id);
        }
        self.subtree_covered = newest;
        if self.spec.name.is_none() {
            self.matched_nodes(conn, &found)?;
        }
        Ok(true)
    }

    /// The subtree's nodes among the ids after `subtree_covered` up to `end`.
    fn subtree_range(&mut self, conn: &Connection, top: i64, end: i64) -> rusqlite::Result<()> {
        let mut statement = conn.prepare_cached(
            "SELECT id, parent_id FROM node WHERE id > ?1 AND id <= ?2 ORDER BY id",
        )?;
        let mut rows = statement.query([self.subtree_covered, end])?;
        let mut found = Vec::new();
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let parent: i64 = row.get(1)?;
            if id == top || self.subtree.contains(parent) {
                self.subtree.insert(id);
                found.push(id);
            }
        }
        drop(rows);
        self.subtree_covered = end;
        if self.spec.name.is_none() {
            self.matched_nodes(conn, &found)?;
        }
        Ok(())
    }

    /// The next [`STEP_HITS`] hits of the trigram index.
    fn trigram_step(
        &mut self,
        conn: &Connection,
        phrase: &str,
        newest: i64,
    ) -> rusqlite::Result<()> {
        let mut statement = conn.prepare_cached(
            "SELECT rowid FROM node_fts WHERE node_fts MATCH ?1 \
             AND rowid > ?2 AND rowid <= ?3 ORDER BY rowid LIMIT ?4",
        )?;
        let ids = statement.query_map(
            rusqlite::params![phrase, self.covered, newest, STEP_HITS],
            |row| row.get::<_, i64>(0),
        )?;
        let mut found = Vec::new();
        for id in ids {
            found.push(id?);
        }
        let full = found.len() >= usize::try_from(STEP_HITS).unwrap_or(usize::MAX);
        let end = match found.last() {
            Some(&last) if full => last,
            _ => newest,
        };
        self.name_hits(conn, found)?;
        self.covered = end;
        Ok(())
    }

    /// The next [`STEP_NODES`] node ids through `LIKE`.
    fn like_step(&mut self, conn: &Connection, pattern: &str, newest: i64) -> rusqlite::Result<()> {
        let end = self.covered.saturating_add(STEP_NODES).min(newest);
        let mut statement = conn.prepare_cached(
            "SELECT id FROM node WHERE id > ?1 AND id <= ?2 AND name LIKE ?3 ESCAPE '\\'",
        )?;
        let ids = statement.query_map(rusqlite::params![self.covered, end, pattern], |row| {
            row.get::<_, i64>(0)
        })?;
        let mut found = Vec::new();
        for id in ids {
            found.push(id?);
        }
        self.name_hits(conn, found)?;
        self.covered = end;
        Ok(())
    }

    /// Keeps the name hits that are in the subtree, if there is one.
    fn name_hits(&mut self, conn: &Connection, mut found: Vec<i64>) -> rusqlite::Result<()> {
        if self.spec.subtree.is_some() {
            found.retain(|id| self.subtree.contains(*id));
        }
        for &id in &found {
            self.matched.insert(id);
        }
        self.matched_nodes(conn, &found)
    }

    /// Counts the events of newly matched nodes while they are few.
    fn matched_nodes(&mut self, conn: &Connection, found: &[i64]) -> rusqlite::Result<()> {
        let Some(few) = self.few.as_mut() else {
            return Ok(());
        };
        few.extend_from_slice(found);
        if few.len() > usize::try_from(SELECTIVE_EVENTS).unwrap_or(usize::MAX) {
            self.few = None;
            return Ok(());
        }
        let mut count = conn.prepare_cached(
            "SELECT count(*) FROM (SELECT 1 FROM event WHERE node_id = ?1 LIMIT ?2)",
        )?;
        for &id in found {
            let left = SELECTIVE_EVENTS + 1 - self.events;
            let events: i64 = count.query_row([id, left], |row| row.get(0))?;
            self.events = self.events.saturating_add(events);
            if self.events > SELECTIVE_EVENTS {
                self.few = None;
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_hold_what_was_inserted_from_their_base_on() {
        let mut bits = Bits::new(10);
        for id in [10, 11, 74, 75, 1_000] {
            bits.insert(id);
        }
        bits.insert(3);
        for id in [10, 11, 74, 75, 1_000] {
            assert!(bits.contains(id), "{id}");
        }
        for id in [3, 9, 12, 73, 76, 999, 1_001, i64::MAX, i64::MIN] {
            assert!(!bits.contains(id), "{id}");
        }
        assert_eq!(bits.words.len(), (1_000 - 10) / 64 + 1);
    }
}
