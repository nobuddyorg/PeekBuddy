//! The compiled filters of the settings, replaceable while the engine runs
//! (#651): the excludes of a watch change without a restart.
//!
//! A reader ([`FiltersInUse`]) keeps the set it read last and looks at one
//! atomic number per event; only a change takes the lock. So the capture path
//! neither locks nor allocates for it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use peekbuddy_core::event::Event;
use peekbuddy_core::filter::{FilterSet, Scratch};
use peekbuddy_core::name::WideStr;

/// The filters in force; `None` inside when nothing is filtered.
#[derive(Debug, Default)]
pub struct LiveFilters {
    generation: AtomicU64,
    set: Mutex<Option<Arc<FilterSet>>>,
}

impl LiveFilters {
    /// Filters that start as `set`.
    #[must_use]
    pub fn new(set: Option<FilterSet>) -> Arc<Self> {
        Arc::new(Self {
            generation: AtomicU64::new(0),
            set: Mutex::new(set.map(Arc::new)),
        })
    }

    /// Replaces the filters; every reader uses the new ones from its next
    /// event on.
    pub fn replace(&self, set: Option<FilterSet>) {
        let mut current = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        *current = set.map(Arc::new);
        // Under the lock, so a reader that sees the new number reads the new
        // set.
        self.generation.fetch_add(1, Ordering::Release);
    }

    fn read(&self) -> (u64, Option<Arc<FilterSet>>) {
        let current = self.set.lock().unwrap_or_else(PoisonError::into_inner);
        (self.generation.load(Ordering::Acquire), current.clone())
    }
}

/// One reader's copy of the filters, with the memory an evaluation needs.
#[derive(Debug)]
pub struct FiltersInUse {
    live: Arc<LiveFilters>,
    generation: u64,
    set: Option<Arc<FilterSet>>,
    scratch: Scratch,
}

impl FiltersInUse {
    /// A reader of `live`.
    #[must_use]
    pub fn new(live: &Arc<LiveFilters>) -> Self {
        let (generation, set) = live.read();
        Self {
            live: Arc::clone(live),
            generation,
            set,
            scratch: Scratch::new(),
        }
    }

    /// [`FilterSet::mark`] with the filters in force now: whether the event
    /// is recorded, flagged when a rule hides it in views.
    pub fn mark(&mut self, event: &mut Event, name: WideStr<'_>) -> bool {
        if self.live.generation.load(Ordering::Acquire) != self.generation {
            (self.generation, self.set) = self.live.read();
        }
        self.set
            .as_ref()
            .is_none_or(|set| set.mark(event, name, &mut self.scratch))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use peekbuddy_core::event::{Event, Flags, Kind, NameKind, NameRef, RootIdx, Source, VolIdx};
    use peekbuddy_core::filter::{FilterSet, Pattern, Rule, Scope};
    use peekbuddy_core::name::WideStr;

    use super::{FiltersInUse, LiveFilters};

    fn hides(filters: &mut FiltersInUse, root: u16, name: &str) -> bool {
        let units: Vec<u16> = name.encode_utf16().collect();
        let mut event = Event {
            ts: 1,
            qpc: 1,
            src_ts: 0,
            source: Source::System,
            kind: Kind::Created,
            raw_mask: 0,
            source_info: 0,
            is_dir: false,
            size: 0,
            attrs: 0,
            reparse_tag: 0,
            file_id: 0,
            parent_file_id: 0,
            usn: 0,
            vol: VolIdx(0),
            root: RootIdx(root),
            name: NameRef::EMPTY,
            name_kind: NameKind::Unknown,
            flags: Flags::NONE,
        };
        assert!(filters.mark(&mut event, WideStr::new(&units)));
        event.flags.contains(Flags::EXCLUDED)
    }

    /// #651: a reader that is already running uses new excludes from its
    /// next event on, for the watch they belong to.
    #[test]
    fn a_running_reader_uses_replaced_filters_at_once() {
        let live = LiveFilters::new(None);
        let mut reader = FiltersInUse::new(&live);
        assert!(!hides(&mut reader, 1, "a.tmp"));
        let rule = Rule {
            scope: Scope::Watch(RootIdx(1)),
            ..Rule::exclude(Pattern::Glob(String::from("*.tmp")))
        };
        live.replace(FilterSet::compile(&[rule]).ok());
        assert!(hides(&mut reader, 1, "a.tmp"));
        assert!(!hides(&mut reader, 0, "a.tmp"));
        assert!(!hides(&mut reader, 1, "a.txt"));
        // A reader made now starts with them; taking them away reaches both.
        let mut later = FiltersInUse::new(&Arc::clone(&live));
        assert!(hides(&mut later, 1, "a.tmp"));
        live.replace(None);
        assert!(!hides(&mut reader, 1, "a.tmp"));
        assert!(!hides(&mut later, 1, "a.tmp"));
    }
}
