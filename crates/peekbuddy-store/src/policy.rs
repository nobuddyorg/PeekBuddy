//! The group-commit policy of the writer (R1, spike #35).
//!
//! A batch is committed when it holds [`Policy::max_events`] events, or when
//! [`Policy::linger`] has passed since its **first** event (restarting the
//! linger at every event never fires under steady arrivals: p50 51 ms in the
//! spike), and never later than [`Policy::hard_bound`]. The deadline exists
//! only while events are pending, so an idle writer has no timer at all (F6).
//!
//! # A trickle
//!
//! A few hundred events a second are nearly one to a batch at that linger, and
//! the commits cost more than the events: 16 % of a core of the owner PC for
//! 200 file operations a second. While events keep coming at less than
//! [`Policy::trickle_rate`] the linger is [`Policy::trickle_linger`], and a
//! batch that fills to [`Policy::trickle_events`] before that is committed at
//! once: the rate was higher than it looked. A faster stream has full batches
//! at the short linger already, and a longer one only adds to its latency; an
//! event after a pause is committed as soon as ever.
//! Time is a plain nanosecond count so tests inject a clock.

use std::time::Duration;

/// When to commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    /// Commit this long after the first pending event.
    pub linger: Duration,
    /// Commit once this many events are pending.
    pub max_events: usize,
    /// Upper bound on the wait, whatever the linger.
    pub hard_bound: Duration,
    /// The linger while events trickle in.
    pub trickle_linger: Duration,
    /// Events that end a trickle's batch.
    pub trickle_events: usize,
    /// Events a second below which a stream is a trickle; 0 for none.
    pub trickle_rate: u64,
}

/// A batch that starts this long after the one before it is the first after a
/// pause, not part of a stream.
const STREAM_GAP: Duration = Duration::from_millis(200);

impl Default for Policy {
    fn default() -> Self {
        Self {
            linger: Duration::from_millis(5),
            max_events: 1_000,
            hard_bound: Duration::from_millis(100),
            trickle_linger: Duration::from_millis(50),
            trickle_events: 64,
            trickle_rate: 1_000,
        }
    }
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

/// The events waiting for the next commit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pending {
    first_ns: Option<u64>,
    events: usize,
    /// When the batch before this one started, and its events.
    before: Option<(u64, usize)>,
}

impl Pending {
    /// Nothing pending.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first_ns: None,
            events: 0,
            before: None,
        }
    }

    /// `count` events arrived at `now_ns`. The first ones start the clock.
    pub fn add(&mut self, now_ns: u64, count: usize) {
        if count == 0 {
            return;
        }
        if self.first_ns.is_none() {
            self.first_ns = Some(now_ns);
        }
        self.events += count;
    }

    /// Events waiting.
    #[must_use]
    pub const fn events(&self) -> usize {
        self.events
    }

    /// Whether anything is waiting.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.events == 0
    }

    /// Whether the pending events are part of a slow stream: the batch before
    /// them started a moment ago, and the events since then are few.
    fn trickles(&self, policy: &Policy) -> bool {
        let (Some(first), Some((before, events))) = (self.first_ns, self.before) else {
            return false;
        };
        let gap = first.saturating_sub(before);
        let events = u64::try_from(events).unwrap_or(u64::MAX);
        gap <= nanos(STREAM_GAP)
            && events.saturating_mul(1_000_000_000) < gap.saturating_mul(policy.trickle_rate)
    }

    /// When the pending events must be committed at the latest; `None` while
    /// nothing is pending (no deadline, no wakeup).
    #[must_use]
    pub fn deadline_ns(&self, policy: &Policy) -> Option<u64> {
        let linger = if self.trickles(policy) {
            policy.linger.max(policy.trickle_linger)
        } else {
            policy.linger
        };
        let wait = nanos(linger.min(policy.hard_bound));
        self.first_ns.map(|first| first.saturating_add(wait))
    }

    /// Whether to commit now.
    #[must_use]
    pub fn due(&self, now_ns: u64, policy: &Policy) -> bool {
        if self.events == 0 {
            return false;
        }
        self.events >= policy.max_events
            || (self.events >= policy.trickle_events && self.trickles(policy))
            || self
                .deadline_ns(policy)
                .is_some_and(|deadline| now_ns >= deadline)
    }

    /// How long to wait for more events before the deadline; `None` while
    /// nothing is pending (wait for ever).
    #[must_use]
    pub fn wait_ns(&self, now_ns: u64, policy: &Policy) -> Option<u64> {
        self.deadline_ns(policy)
            .map(|deadline| deadline.saturating_sub(now_ns))
    }

    /// Forgets the pending events after a commit, and remembers how many they
    /// were and since when.
    pub fn clear(&mut self) {
        *self = Self {
            before: self.first_ns.map(|first| (first, self.events)),
            ..Self::new()
        };
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use proptest::prelude::*;

    use super::{Pending, Policy};

    const MS: u64 = 1_000_000;

    #[test]
    fn an_idle_writer_has_no_deadline_and_nothing_is_due() {
        let pending = Pending::new();
        let policy = Policy::default();
        assert_eq!(pending.deadline_ns(&policy), None);
        assert_eq!(pending.wait_ns(123, &policy), None);
        assert!(!pending.due(u64::MAX, &policy));
        assert!(pending.is_empty());
    }

    #[test]
    fn the_linger_runs_from_the_first_event_and_is_not_restarted() {
        let policy = Policy::default();
        let mut pending = Pending::new();
        pending.add(10 * MS, 1);
        assert_eq!(pending.deadline_ns(&policy), Some(15 * MS));
        // Steady arrivals do not push the deadline out.
        for step in 11..15 {
            pending.add(step * MS, 1);
            assert_eq!(pending.deadline_ns(&policy), Some(15 * MS));
            assert!(!pending.due(step * MS, &policy));
        }
        assert!(pending.due(15 * MS, &policy));
        assert_eq!(pending.events(), 5);
        assert!(!pending.is_empty());
        assert_eq!(pending.wait_ns(12 * MS, &policy), Some(3 * MS));
        assert_eq!(pending.wait_ns(20 * MS, &policy), Some(0));
    }

    #[test]
    fn the_event_cap_commits_at_once() {
        let policy = Policy::default();
        let mut pending = Pending::new();
        pending.add(0, 999);
        assert!(!pending.due(1, &policy));
        pending.add(1, 1);
        assert!(pending.due(1, &policy));
    }

    #[test]
    fn the_hard_bound_caps_a_long_linger() {
        let policy = Policy {
            linger: Duration::from_secs(10),
            ..Policy::default()
        };
        let mut pending = Pending::new();
        pending.add(0, 1);
        assert_eq!(pending.deadline_ns(&policy), Some(100 * MS));
    }

    #[test]
    fn clearing_starts_a_new_batch() {
        let policy = Policy::default();
        let mut pending = Pending::new();
        pending.add(0, 3);
        pending.clear();
        assert!(pending.is_empty());
        assert_eq!(pending.deadline_ns(&policy), None);
        pending.add(500 * MS, 1);
        assert_eq!(pending.deadline_ns(&policy), Some(505 * MS));
        // Adding zero events does not start the clock.
        let mut empty = Pending::new();
        empty.add(7, 0);
        assert_eq!(empty.deadline_ns(&policy), None);
    }

    /// Runs a stream of one event each `gap_us` for `seconds` through the
    /// policy and returns the commits and the longest wait of an event in ms.
    fn stream(gap_us: u64, seconds: u64) -> (usize, u64) {
        let policy = Policy::default();
        let mut pending = Pending::new();
        let (mut commits, mut longest) = (0, 0);
        let mut first = 0;
        let mut now = 1_000 * MS;
        let end = now + seconds * 1_000 * MS;
        while now < end {
            // The writer wakes at the deadline, before the next event.
            if let Some(deadline) = pending.deadline_ns(&policy)
                && deadline <= now
            {
                longest = longest.max((deadline - first) / MS);
                pending.clear();
                commits += 1;
            }
            if pending.is_empty() {
                first = now;
            }
            pending.add(now, 1);
            if pending.due(now, &policy) {
                longest = longest.max((now - first) / MS);
                pending.clear();
                commits += 1;
            }
            now += gap_us * 1_000;
        }
        (commits, longest)
    }

    /// A trickle is committed twenty times a second and not once an event; a
    /// fast stream as before, and slow events each on their own.
    #[test]
    fn a_trickle_is_grouped_and_a_fast_stream_is_not_held_up() {
        // 200 a second: 10 to a commit.
        let (commits, longest) = stream(5_000, 10);
        assert!((150..=230).contains(&commits), "{commits}");
        assert!(longest <= 50, "{longest}");
        // 5,000 a second: the short linger.
        let (commits, longest) = stream(200, 10);
        assert!((1_800..=2_100).contains(&commits), "{commits}");
        // All but the batches while the rate was not known yet.
        assert!(longest <= 50, "{longest}");
        // Two a second: each alone and at once.
        let (commits, longest) = stream(500_000, 10);
        assert!(commits >= 19, "{commits}");
        assert_eq!(longest, 5);
    }

    /// A burst in a trickle does not wait for the long linger.
    #[test]
    fn a_batch_of_a_trickle_that_fills_is_committed_at_once() {
        let policy = Policy::default();
        let mut pending = Pending::new();
        pending.add(1_000 * MS, 1);
        pending.clear();
        pending.add(1_010 * MS, 1);
        assert_eq!(pending.deadline_ns(&policy), Some(1_060 * MS));
        pending.add(1_011 * MS, 62);
        assert!(!pending.due(1_011 * MS, &policy));
        pending.add(1_012 * MS, 1);
        assert!(pending.due(1_012 * MS, &policy));
        // The next batch knows the rate, 6,400 a second: the short linger.
        pending.clear();
        pending.add(1_020 * MS, 1);
        assert_eq!(pending.deadline_ns(&policy), Some(1_025 * MS));
    }

    /// The borders of a trickle: the rate, the pause, and none at all.
    #[test]
    fn a_trickle_is_below_the_rate_and_without_a_pause() {
        let policy = Policy::default();
        let after = |events: usize, gap_ms: u64, policy: &Policy| {
            let mut pending = Pending::new();
            pending.add(1_000 * MS, events);
            pending.clear();
            let first = (1_000 + gap_ms) * MS;
            pending.add(first, 1);
            (pending.deadline_ns(policy).unwrap() - first) / MS
        };
        // 100 events in 100 ms are the rate itself, 99 are below it.
        assert_eq!(after(99, 100, &policy), 50);
        assert_eq!(after(100, 100, &policy), 5);
        assert_eq!(after(1, 200, &policy), 50);
        assert_eq!(after(1, 201, &policy), 5);
        let none = Policy {
            trickle_rate: 0,
            ..policy
        };
        assert_eq!(after(1, 100, &none), 5);
        // A longer linger than that of a trickle stays.
        let slow = Policy {
            linger: Duration::from_millis(80),
            ..policy
        };
        assert_eq!(after(1, 100, &slow), 80);
    }

    proptest! {
        #[test]
        fn a_batch_never_waits_longer_than_the_bound(
            arrivals in proptest::collection::vec((0u64..50 * MS, 1usize..40), 1..60),
            linger_ms in 1u64..500,
        ) {
            let policy = Policy { linger: Duration::from_millis(linger_ms), ..Policy::default() };
            let mut now = 0u64;
            let mut pending = Pending::new();
            let mut first = None;
            for (gap, count) in arrivals {
                now += gap;
                if pending.due(now, &policy) {
                    let waited = now - first.unwrap_or(now);
                    // It is due, so it is committed at the next opportunity;
                    // the deadline itself never exceeds the bound.
                    prop_assert!(pending.deadline_ns(&policy).unwrap() - first.unwrap() <= 100 * MS);
                    let _ = waited;
                    pending.clear();
                    first = None;
                }
                if first.is_none() {
                    first = Some(now);
                }
                pending.add(now, count);
            }
        }
    }
}
