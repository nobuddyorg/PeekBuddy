# 0008. Keep data in LOCALAPPDATA and never watch it

- Status: Accepted
- Date: 2026-10-22
- Implemented or verified by: #59, #62, #40, #85

## Context and problem statement

PeekBuddy writes its log constantly. If a watched root contains the data
directory, every write produces an event, which produces a write: a feedback
loop. Search indexers reading the segments cost I/O too.

## Decision drivers

- No feedback loops, ever.
- Per-user data, not shared between accounts.

## Considered options

1. Data next to the exe.
2. `%LOCALAPPDATA%\nobuddy\PeekBuddy`, plus an opt-in portable mode (F16).

## Decision outcome

Chosen option 2.

- Data lives in `%LOCALAPPDATA%\nobuddy\PeekBuddy\`.
- The directory is created with `FILE_ATTRIBUTE_NOT_CONTENT_INDEXED`.
- The data directory is always excluded from every watch, by a rule that
  cannot be turned off, matched on the final path after resolving the root.
- **Portable mode** only when a marker file `peekbuddy.portable` (name is a
  best guess; #62 may rename it) sits next to the exe; data then lives in a `data` folder next to the exe. A portable data
  dir is excluded the same way. Without the marker, the exe's folder is never
  used.

## Consequences

- Good: no feedback loop; per-user isolation by Windows ACLs.
- Bad: two locations to document.

## Amendment: a drive that goes away (#85, 2026-11-28)

A portable copy runs from, and writes to, a removable drive. While it runs,
its exe image, its database and its log are open on that drive, so "Safely
Remove Hardware" could not finish. The engine and the viewer now register for
the volumes of the exe's folder and of the data directory
(`peekbuddy_win::pnp::stop_with_volumes`). On a query remove, a remove or a
dismount of either volume the engine closes its hidden window, which runs the
normal shutdown (flush, commit, close the database) and ends the process; the
viewer closes its window. The callbacks only post, as every Plug and Play
callback here does: the removal goes on at once or, while the processes are
still ending, on a second try. A lock or a refused query leaves PeekBuddy
running. The registrations live until the process ends, so no callback can
wait for its own unregistration. FAT and exFAT roots already fall back to the
plain `ReadDirectoryChangesW` class (F4, `rdcw.rs`).

## Evidence

- Known folders (LocalAppData), checked 2026-10-22: <https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid>
- File attribute constants, checked 2026-10-22: <https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants>
