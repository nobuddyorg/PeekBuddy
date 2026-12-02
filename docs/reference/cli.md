# Command line

`peekbuddy.exe` is one program with several roles. The role is chosen by the
flags; a plain start runs the engine with its tray icon. Flags of different
roles exclude each other, and an unknown flag is an error: the program prints
the reason and the usage to the console it was started from (or to its
redirected output) and exits with code 2.

## Roles

| Command | What it does |
| --- | --- |
| `peekbuddy.exe` | The tray-resident engine: watches the folders of the settings and records changes. |
| `peekbuddy.exe --viewer` | Opens the viewer window on the log. A second launch raises the open window and exits with 0. |
| `peekbuddy.exe --diagnostics [--full]` | Prints the diagnostics text and exits; the lines are listed below. `--full` adds the watched paths and the user's folder names, which are left out by default so the text can be shared. |
| `peekbuddy.exe --ipc-ping [--data-dir <dir>]` | Connects to the running engine's pipe, says hello and exits: 0 when the engine answered, 4 when no engine runs, otherwise the Windows error code (5 is "access denied") or 1. |
| `peekbuddy.exe --mark [name]` | Asks the running engine to write a marker row now, as Ctrl+M in the viewer does; without a name the engine names it. Prints the engine's answer. |
| `peekbuddy.exe --pause [id]` / `--resume [id]` | Pauses or resumes the watch with that id, or every watch without one, and prints the engine's answer. |
| `peekbuddy.exe --quit` | Ends the running engine the way **Quit** in the tray does, and returns once its shutdown is done. |
| `peekbuddy.exe --export csv\|jsonl --out <file> [--filter <text>] [--bom] [--excel-safe]` | Writes the rows of a filter to `<file>`, the same bytes the viewer's export of that filter writes ([export](../how-to/export.md)). `--filter` takes the viewer's filter text (see [filters](filters.md)); without it the export has the viewer's default filter. Needs no engine and opens no window. |
| `peekbuddy.exe --help` (`-h`, `/?`) | Prints the usage and exits with 0. |
| `peekbuddy.exe --version` | Prints `peekbuddy <version> (<commit>)` and exits with 0. |

## Flags

| Flag | Applies to | Meaning |
| --- | --- | --- |
| `--headless` | engine | Runs without a tray icon and never touches the autostart value in the registry; used by tests and the harness. |
| `--tray` | engine, with `--headless` | Shows the tray icon of a headless engine. |
| `--data-dir <dir>` | engine, viewer, ping, diagnostics, engine commands, export | Uses `<dir>` for settings, logs and segments instead of the user's data directory, and gives the engine and viewer of that directory their own pipe and window title. Only accepted with `--headless`, `--perf-probe`, `--viewer`, `--ipc-ping`, `--diagnostics`, an engine command or `--export`: a normal engine never takes another directory. |
| `--perf-probe <seconds>` | engine | Starts the engine, leaves it idle for the given seconds and writes the milestones (process start, settings loaded, store opened, engine ready) and counters as one JSON line. |
| `--viewer-probe <seconds>` | viewer | Opens the viewer, leaves it alone for the given seconds and writes the first frame time, the idle frame count and the renderer as one JSON line ([viewer](viewer.md#measuring---viewer-probe)). |
| `--viewer-probe-scroll` | viewer, with `--viewer-probe` | Scrolls the log with the wheel for the probe's seconds instead of leaving it alone, and reports the frame times ([viewer](viewer.md#scrolling---viewer-probe-scroll)). |
| `--perf-probe-out <file>` | either probe | Writes the probe's JSON to `<file>` instead of standard output. |
| `--full` | `--diagnostics` | See above. |
| `--tab <name>` | viewer | Opens the viewer on the tab `log`, `watches`, `changes`, `stats` or `settings`. With a viewer already open, `settings` switches it to its Settings tab; the tray's **Settings** does that (#629). |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The role ran and ended normally. |
| 1 | The role failed (the reason is in `logs\engine.log` for the engine, which also shows it in a message box unless it runs `--headless`; in `logs\viewer.log` for the viewer; or, for a pipe that is taken, in `logs\ipc-error.log`). |
| 2 | The command line was refused, the engine refused an engine command (an unknown watch id), or `--export` got a filter it cannot use; the reason is printed. |
| 3 | A viewer probe never saw a window (no desktop). |
| 4 | `--ipc-ping` or an engine command found no running engine. |
| other | A failure with a Windows error code, that code clamped to a byte (`--ipc-ping` says 5 for access denied). A Windows code of 2, 3 or 4 is reported as 1, so it is never read as one of the codes above. |

## The diagnostics text

One `key: value` line per fact:

| Key | What it says |
| --- | --- |
| `PeekBuddy` | version and commit |
| `rustc`, `dependency <name>` | the compiler and the key dependencies of the build |
| `bundled SQLite` | the SQLite version linked into the exe |
| `Windows`, `architecture` | the build with its update revision; the process and machine architecture |
| `viewer renderer` | the renderer and adapter the viewer recorded last |
| `data directory`, `data mode` | where the data is (redacted unless `--full`) and why |
| `settings` | whether `settings.toml` loads, with the problems when it does not |
| `engine` | whether an engine runs in this session |
| `watches` | the running engine's watches, asked on its pipe: the count and each state in settings order, for example `1 (live)` |
| `watch` | with `--full` only: one line per watch, `id: path (state)` |
| `store` | the segments the catalog knows: count, size, rows; then the size of `snapshot.db` with its WAL |
| `retention` | the caps of the settings (age, size, rows) |
| `logs` | how many crash logs there are, and whether `segments.log` (a skipped segment) exists |
| `Defender real-time protection` | on, off or unknown |

The probes and `--data-dir` exist for the tests and the performance harness
([perf harness](../../PERFORMANCE.md)); a user never needs them.
