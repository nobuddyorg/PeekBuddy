//! Reads the `NtQuerySystemInformation(SystemProcessInformation)` buffer.
//!
//! Pure byte parsing, so it builds and tests on Linux and under Miri. The
//! layout is the 64-bit one (x64 and arm64); `metrics::context_switches`
//! checks these offsets against the `windows-sys` structs at compile time.
//! `windows-sys` names the per-thread context-switch count `Reserved3`.

/// Size of `SYSTEM_PROCESS_INFORMATION`; its thread array follows it.
pub const PROCESS_ENTRY_SIZE: usize = 0x100;
/// Offset of `SYSTEM_PROCESS_INFORMATION.NumberOfThreads`.
pub const PROCESS_THREADS_OFFSET: usize = 0x04;
/// Offset of `SYSTEM_PROCESS_INFORMATION.UniqueProcessId`.
pub const PROCESS_ID_OFFSET: usize = 0x50;
/// Size of `SYSTEM_THREAD_INFORMATION`.
pub const THREAD_ENTRY_SIZE: usize = 0x50;
/// Offset of `SYSTEM_THREAD_INFORMATION.CreateTime` (`Reserved1[2]`).
pub const THREAD_CREATED_OFFSET: usize = 0x10;
/// Offset of `SYSTEM_THREAD_INFORMATION.ClientId.UniqueThread`.
pub const THREAD_ID_OFFSET: usize = 0x30;
/// Offset of `SYSTEM_THREAD_INFORMATION.ContextSwitches` (`Reserved3`).
pub const THREAD_CONTEXT_SWITCHES_OFFSET: usize = 0x40;

fn u32_at(buffer: &[u8], offset: usize) -> Option<u32> {
    let bytes = buffer.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn u64_at(buffer: &[u8], offset: usize) -> Option<u64> {
    let bytes = buffer.get(offset..offset.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

/// Calls `each` with the offset of every thread of process `pid`. `None` when
/// the process is not in the buffer, the buffer is truncated or `each` says so.
fn each_thread(buffer: &[u8], pid: u32, mut each: impl FnMut(usize) -> Option<()>) -> Option<()> {
    let mut entry = 0usize;
    loop {
        let next = u32_at(buffer, entry)?;
        if u64_at(buffer, entry.checked_add(PROCESS_ID_OFFSET)?)? == u64::from(pid) {
            let threads = u32_at(buffer, entry.checked_add(PROCESS_THREADS_OFFSET)?)?;
            let first = entry.checked_add(PROCESS_ENTRY_SIZE)?;
            for thread in 0..usize::try_from(threads).ok()? {
                each(thread.checked_mul(THREAD_ENTRY_SIZE)?.checked_add(first)?)?;
            }
            return Some(());
        }
        if next == 0 {
            return None;
        }
        entry = entry.checked_add(usize::try_from(next).ok()?)?;
    }
}

/// Sums the context switches of every thread of process `pid`.
///
/// Returns `None` when the process is not in the buffer or the buffer is
/// truncated.
#[must_use]
pub fn context_switches(buffer: &[u8], pid: u32) -> Option<u64> {
    let mut total = 0u64;
    each_thread(buffer, pid, |thread| {
        let at = thread.checked_add(THREAD_CONTEXT_SWITCHES_OFFSET)?;
        total = total.saturating_add(u64::from(u32_at(buffer, at)?));
        Some(())
    })?;
    Some(total)
}

/// The context switches of one thread. Windows uses thread ids again, so a
/// thread is its id and its creation time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadSwitches {
    /// Thread id.
    pub id: u64,
    /// Creation time, `FILETIME` ticks.
    pub created: u64,
    /// Context switches since then; the OS counts in 32 bits.
    pub switches: u32,
}

/// The threads of process `pid` with their context switches; `None` as for
/// [`context_switches`].
#[must_use]
pub fn threads(buffer: &[u8], pid: u32) -> Option<Vec<ThreadSwitches>> {
    let mut found = Vec::new();
    each_thread(buffer, pid, |thread| {
        found.push(ThreadSwitches {
            id: u64_at(buffer, thread.checked_add(THREAD_ID_OFFSET)?)?,
            created: u64_at(buffer, thread.checked_add(THREAD_CREATED_OFFSET)?)?,
            switches: u32_at(buffer, thread.checked_add(THREAD_CONTEXT_SWITCHES_OFFSET)?)?,
        });
        Some(())
    })?;
    Some(found)
}

/// The threads of `last` with their context switches since `first`; a thread
/// that is not in `first` is new and has all of its own. One that is only in
/// `first` ended: what it did in between is not known, but it takes nothing
/// from the others, as it does from a difference of two sums.
#[must_use]
pub fn switches_since(first: &[ThreadSwitches], last: &[ThreadSwitches]) -> Vec<ThreadSwitches> {
    last.iter()
        .map(|thread| {
            let before = first
                .iter()
                .find(|other| (other.id, other.created) == (thread.id, thread.created))
                .map_or(0, |other| other.switches);
            ThreadSwitches {
                switches: thread.switches.wrapping_sub(before),
                ..*thread
            }
        })
        .collect()
}

#[cfg(test)]
#[expect(
    clippy::indexing_slicing,
    reason = "tests build buffers of known size; a panic is a test failure"
)]
mod tests {
    use super::{
        PROCESS_ENTRY_SIZE, PROCESS_ID_OFFSET, PROCESS_THREADS_OFFSET,
        THREAD_CONTEXT_SWITCHES_OFFSET, THREAD_CREATED_OFFSET, THREAD_ENTRY_SIZE, THREAD_ID_OFFSET,
        ThreadSwitches, context_switches, switches_since, threads,
    };

    /// Builds a buffer of processes `(pid, per-thread switches)`.
    fn buffer(processes: &[(u32, &[u32])]) -> Vec<u8> {
        let mut out = Vec::new();
        for (index, (pid, threads)) in processes.iter().enumerate() {
            let start = out.len();
            let size = PROCESS_ENTRY_SIZE + threads.len() * THREAD_ENTRY_SIZE;
            out.resize(start + size, 0xAA);
            let next = if index + 1 == processes.len() {
                0
            } else {
                size
            };
            out[start..start + 4].copy_from_slice(&u32::try_from(next).unwrap().to_le_bytes());
            let count = u32::try_from(threads.len()).unwrap().to_le_bytes();
            out[start + PROCESS_THREADS_OFFSET..][..4].copy_from_slice(&count);
            out[start + PROCESS_ID_OFFSET..][..8].copy_from_slice(&u64::from(*pid).to_le_bytes());
            for (thread, switches) in threads.iter().enumerate() {
                let at = start
                    + PROCESS_ENTRY_SIZE
                    + thread * THREAD_ENTRY_SIZE
                    + THREAD_CONTEXT_SWITCHES_OFFSET;
                out[at..at + 4].copy_from_slice(&switches.to_le_bytes());
            }
        }
        out
    }

    #[test]
    fn sums_the_threads_of_the_wanted_process() {
        let list = buffer(&[(0, &[]), (4, &[10, 20]), (1234, &[1, 2, 3]), (99, &[7])]);
        assert_eq!(context_switches(&list, 1234), Some(6));
        assert_eq!(context_switches(&list, 4), Some(30));
        assert_eq!(context_switches(&list, 99), Some(7));
        assert_eq!(context_switches(&list, 0), Some(0));
    }

    #[test]
    fn the_threads_are_listed_with_their_id_and_creation() {
        let mut list = buffer(&[(4, &[10]), (8, &[2, 3])]);
        let second = list.len() - THREAD_ENTRY_SIZE;
        for (at, id, created) in [(second - THREAD_ENTRY_SIZE, 70u64, 1u64), (second, 71, 2)] {
            list[at + THREAD_ID_OFFSET..][..8].copy_from_slice(&id.to_le_bytes());
            list[at + THREAD_CREATED_OFFSET..][..8].copy_from_slice(&created.to_le_bytes());
        }
        assert_eq!(
            threads(&list, 8).unwrap(),
            [thread(70, 1, 2), thread(71, 2, 3)]
        );
        assert_eq!(threads(&list, 5), None);
        assert_eq!(threads(&list[..second + 8], 8), None);
    }

    fn thread(id: u64, created: u64, switches: u32) -> ThreadSwitches {
        ThreadSwitches {
            id,
            created,
            switches,
        }
    }

    #[test]
    fn a_thread_that_ended_does_not_hide_the_switches_of_another() {
        let first = [thread(1, 1, 100), thread(2, 1, 5), thread(3, 1, u32::MAX)];
        // 1 ended, 2 went on, 3 wrapped around, 1 is used again, 4 is new.
        let last = [
            thread(2, 1, 60),
            thread(3, 1, 1),
            thread(1, 9, 7),
            thread(4, 9, 3),
        ];
        let since: Vec<u32> = switches_since(&first, &last)
            .iter()
            .map(|thread| thread.switches)
            .collect();
        assert_eq!(since, [55, 2, 7, 3]);
        assert_eq!(switches_since(&first, &[]).len(), 0);
    }

    #[test]
    fn a_missing_process_is_none() {
        let list = buffer(&[(4, &[1]), (8, &[2])]);
        assert_eq!(context_switches(&list, 5), None);
    }

    #[test]
    fn a_truncated_buffer_is_none() {
        let list = buffer(&[(4, &[1]), (8, &[2, 3])]);
        // Cut into the last thread's counter (the bytes after it are padding).
        let cut = list.len() - (THREAD_ENTRY_SIZE - THREAD_CONTEXT_SWITCHES_OFFSET) + 3;
        assert_eq!(context_switches(&list[..cut], 8), None);
        assert_eq!(context_switches(&list[..=cut], 8), Some(5));
        assert_eq!(context_switches(&[], 8), None);
        assert_eq!(context_switches(&list[..3], 4), None);
    }

    #[test]
    fn large_counts_do_not_overflow() {
        let list = buffer(&[(4, &[u32::MAX, u32::MAX])]);
        assert_eq!(context_switches(&list, 4), Some(2 * u64::from(u32::MAX)));
    }
}
