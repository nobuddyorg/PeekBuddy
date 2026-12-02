# Portable mode

By default PeekBuddy keeps its log, settings and logs in
`%LOCALAPPDATA%\nobuddy\PeekBuddy`. Portable mode keeps them next to the
exe instead, for a copy that runs from a USB stick or a tools folder.

## Turn it on

1. Put `peekbuddy.exe` in a folder of its own that you can write to.
2. Create an empty file named `peekbuddy.portable` next to it.
3. Start `peekbuddy.exe`.

The data then lives in a `data` folder next to the exe. Like the normal data
folder, it is never watched, even when a watch covers the exe's folder.

## When the marker is ignored

PeekBuddy falls back to `%LOCALAPPDATA%` and leaves the exe's folder alone
when:

- the exe is under Program Files, Desktop, Documents or Downloads, folders
  that are shared with other programs or synced, or
- the exe's folder is not writable.

`peekbuddy.exe --diagnostics` says which one happened, in the `data mode`
line, for example
`installed (portable marker ignored: the exe's folder is not writable)`.

## Removing the drive

While PeekBuddy runs from a removable drive, its exe and its log are open
there. When you use **Safely Remove Hardware**, the engine finishes its
writes and quits, and the viewer closes, so the removal can go on.

## Turn it off

Quit PeekBuddy, delete `peekbuddy.portable` and, if you no longer need the
history, the `data` folder. The next start uses `%LOCALAPPDATA%` and starts
with an empty log; nothing is moved between the two places.

The reasons are in [ADR 0008](../adr/0008-data-dir-and-self-exclusion.md).
