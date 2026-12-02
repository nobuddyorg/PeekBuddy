# Engine and viewer protocol

The engine (always on) and the viewer (on demand) talk over one local named
pipe. The viewer reads segments from SQLite on its own; the pipe carries
commands, watch state, counters and, later, the live tail. Code: frames and
messages in `peekbuddy-core::ipc` (no Win32), the pipe in
`peekbuddy-win::pipe`, the engine side in `peekbuddy-engine::ipc_server`.

## The pipe

- Name: `\.\pipe\PeekBuddy-<16 hex digits>`, the FNV-1a hash of the user's SID
  string. An engine started with an explicit `--data-dir` (tests, the perf
  harness) uses `\.\pipe\PeekBuddy-test-<hash of the directory>` instead, so
  isolated engines can run side by side.
- Created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`,
  byte mode, overlapped I/O, at most 4 instances (2 are served at a time).
- DACL `D:P(A;;GA;;;<user SID>)(A;;GA;;;SY)`: the current user and SYSTEM, no
  inheritance, no low-integrity label. Low-integrity and other-user processes
  get `ERROR_ACCESS_DENIED`.
- The server also checks the SID of each client process. The client opens with
  `SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION` and checks that the server
  process runs the expected exe.
- If the name is already taken (another engine of the same user in another
  session, or a squatter) the engine does **not** connect to it: it writes the
  reason to `logs\ipc-error.log` and exits, so there is never a second writer.
- Idle cost: the server threads wait on events. No viewer connected means no
  wakeups from the pipe.

## Frames

```text
u32 LE length | u16 LE type | payload
```

`length` counts the type and the payload (so it is at least 2). A frame,
length prefix included, is at most 1 MiB; a length outside 2 to 1 MiB - 4 is
refused from the first four bytes, before any payload is read. Strings are
`u32 LE byte length | UTF-8`. A decode error closes the connection: a broken
stream cannot be resynchronised.

## Messages (protocol version 2)

| Type | Message | Direction | Payload |
| --- | --- | --- | --- |
| 1 | `Hello` | both | `u32 protocol_version`, string `build` |
| 2 | `VersionMismatch` | engine to viewer | `u32 engine_version` |
| 3 | `ShowViewer` | to engine | none; the second launch forwards this |
| 4 | `Shutdown` | to engine | none |
| 5 | `EngineStopping` | engine to viewer | none; sent when the engine stops |
| 6 | `Selftest` | both | bytes; echoed back (tests) |
| 7 | `Counters` | engine to viewer | six `u64`: events received, rows persisted, overflows, gaps, ring high-water, last batch size |
| 8 | `WatchState` | engine to viewer | `u32 index`, `u8 state` (0 live, 1 paused, 2 gap, 3 lost) |
| 9 | `Resync` | engine to viewer | `u64 from_id`: live-tail frames were dropped, re-query from this row |
| 10 | `Command` | viewer to engine | `u8 kind` then fields: 0 pause all, 1 resume all, 2 set watch paused (string id, `u8`), 3 add watch (string path, `u8 recursive`, `u8 confirmed`), 4 remove watch (string id), 5 apply settings (string TOML), 6 mark now (string name), 7 rename marker (`u64` event id, string name), 8 pause all for a while (`u32` seconds), 9 set watch options (string id, options) |
| 11 | `CommandResult` | engine to viewer | `u8 ok`, string message |
| 12 | `ListWatches` | viewer to engine | none |
| 13 | `WatchList` | engine to viewer | `u32 count`, then per watch: string id, string path, options, `u8 state` (index into the F19 states, `WatchState::ALL`), `u8 armed`, `u64 missed_while_paused` |

Options are `u8 recursive`, then the globs and the presets, each as `u32 count`
and that many strings.

Types 7 to 9 are defined and encoded, but the engine does not send them: the
viewer reads counters and states from the store and from `WatchList`.
Types 14 and up are reserved: the live tail (committed rows, at most 30
batches/s and 2000 rows per batch, #52 and #65) and the segment retirement
handshake (#54). Until the engine pushes the tail, the viewer follows the log
by itself with keyset polls of the segments (see [the viewer](viewer.md)), and
its tail code takes batches from either source.

A viewer starts with `Hello`. The engine answers `Hello` when the versions
match and `VersionMismatch` otherwise (an old engine still running after an
update): the viewer then asks the user to restart PeekBuddy.

The engine answers `Hello`, `ShowViewer`, `Shutdown`, `Selftest`,
`ListWatches` and every `Command`, and sends `EngineStopping`.
`Command::ApplySettings` validates the text with
the settings validator, writes it atomically when it is valid and returns the
problems (with line and column) when it is not; the result also says what
autostart looks like after the save. The text replaces everything except the
watches: they change only through `AddWatch`, `RemoveWatch` and the pause
commands, because the running capture depends on their positions. The engine
writes the file from its own state, so a later pause never writes old values
back. Rules are saved with the rest, but a rule that names a watch id the
engine does not have is refused. The engine compiles rules when it starts, so
while the saved rules differ from the running ones the result says "the rules
take effect when PeekBuddy starts again" (#616); the same for the filters,
"the filters take effect when PeekBuddy starts again". Changed retention caps
are applied by the running store, and the result says "the retention caps
apply now" (#625). `PauseAll`, `ResumeAll` and
`SetWatchPaused` pause and resume (#63, ADR 0016) and answer `ok: true`, or
`ok: false` with the reason (an unknown id, a settings file that cannot be
written). `PauseAllFor { seconds }` pauses every watch like `PauseAll` and
resumes them by itself once the time is up, with the usual `Live` rows and
missed counts; it answers "paused for 15 minutes" (#648). A later
`PauseAll`, `ResumeAll` or `PauseAllFor` replaces the end, and like any
global pause it does not survive an engine restart.

Watch management (#68): `AddWatch { path, recursive, confirmed }` validates the path
with `peekbuddy_core::settings::edit` (the data directory, the exports folder
and anything inside them are refused; a root that is watched already is
refused; a whole drive needs `confirmed`), writes `settings.toml` atomically
and answers `ok: true` with the notices (a network folder, a folder that is
covered by another watch). A whole drive without `confirmed` answers
`ok: false` with a message that starts with the word `confirm:`; the viewer
asks the user and sends the same command again with `confirmed: true`. `RemoveWatch`
takes the watch out of the file and, when it is armed, pauses it at once (a
state row says so); the rows already recorded stay. A rule that named only
that watch is deleted with it, and other rules lose its id; the answer names
them (#617). The engine checks every file it writes the way the next start
does and refuses to write one that start would reject. `ListWatches` is answered
with `WatchList`: every watch in settings order with its F19 state, whether
it is armed yet, and what a pause let pass. An added watch is armed at once
(#553) and the answer to `AddWatch` says `it starts capturing now`; its first
reconcile is its baseline, as for a watch armed at start. Only a watch the
running engine cannot take (its folder cannot be opened) reports
`armed: false` and the state `Arming` until the viewer restarts the engine
(`Shutdown`, then a new start).

`SetWatchOptions { id, options }` (#651) changes how a watch watches its
folder: with its subfolders or not, and the globs and presets hidden in views
for this watch only. A glob that does not compile or an unknown preset is
refused and nothing changes. The file is written, and the running capture
follows without a restart; the answer says `it applies now`, or that it applies
with the next engine start when the engine does not watch the folder yet.

- **Subfolders**: the watch goes through `Arming` back to `Live`, two state
  rows. The new handle is armed before the old one is drained and closed, so
  the change is no gap; a file changed in the moment both are armed can be two
  rows. The walk that follows compares what both ways of watching cover. What
  is newly covered is taken as a baseline, without rows, and what is no longer
  covered is forgotten, without rows.
- **Excludes**: the filters are swapped under the running capture. The rows
  already recorded keep their mark. Global filters saved meanwhile still wait
  for the next start (#625).

The file is written with the settings serializer, so comments in it are not
kept.

## Back-pressure (design, applies when the live tail exists)

The writer hands batches to the pipe thread with a bounded try-push. A slow or
stuck viewer loses live-tail frames and gets one `Resync` marker; capture and
the writer never wait for it. A write to a client that does not read times out
after 5 s and drops the client.

## Version history

| Version | Change |
| --- | --- |
| 1 | First version: the messages above. |
| 1 (still, unreleased) | #68 adds `ListWatches`, `WatchList` and the `confirmed` flag of `AddWatch`. The first release is the first shipped protocol version. |
| 1 (still, unreleased) | #82 adds `MarkNow` and `RenameMarker` commands. |
| 1 (still, unreleased) | #648 adds `PauseAllFor`. |
| 2 | #651 adds `SetWatchOptions`, the `recursive` flag of `AddWatch`, and the options of a watch in `WatchList` (in place of its `recursive`). |
