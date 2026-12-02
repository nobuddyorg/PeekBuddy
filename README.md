<img src="docs/assets/peek.svg" alt="" width="96" height="96">

# PeekBuddy

Silently watches your folders and logs every change in real time 👀

[![CI](https://github.com/nobuddyorg/PeekBuddy/actions/workflows/ci.yml/badge.svg)](https://github.com/nobuddyorg/PeekBuddy/actions/workflows/ci.yml)
[![codecov](https://img.shields.io/codecov/c/github/nobuddyorg/PeekBuddy?logo=codecov&logoColor=white)](https://codecov.io/gh/nobuddyorg/PeekBuddy)
[![CodeQL](https://img.shields.io/badge/security-CodeQL-blue?logo=github)](https://github.com/nobuddyorg/PeekBuddy/security/code-scanning)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/nobuddyorg/PeekBuddy/badge)](https://scorecard.dev/viewer/?uri=github.com/nobuddyorg/PeekBuddy)
![cargo-deny](https://img.shields.io/badge/supply%20chain-cargo--deny-orange)
![cargo-mutants](https://img.shields.io/badge/mutation%20testing-cargo--mutants-8A2BE2)
![Rust 1.100.0](https://img.shields.io/badge/rust-1.100.0-b7410e?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/platform-Windows%2011%20x64%20%7C%20arm64-0078D4?logo=windows&logoColor=white)
[![License: MIT](https://img.shields.io/github/license/nobuddyorg/PeekBuddy)](LICENSE)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screenshot-log-dark.png">
  <img src="docs/assets/screenshot-log-light.png" alt="The PeekBuddy viewer showing the log of a demo folder: file names, the kind of each change and its time, newest first." width="900">
</picture>

## Motivation

Something rewrote your config file overnight, a build tool keeps touching a
folder it should not, or you simply want to know what an installer did.
Windows does not keep a readable history of file changes. PeekBuddy sits in
the tray, watches the folders you pick and keeps an ordered, searchable log of
every change, without admin rights and without sending anything anywhere.

## Features

- Watch any number of folders, recursive or not, on local volumes. Network
  shares (UNC paths) are not supported.
- Zero undetected loss: when Windows drops notifications, PeekBuddy logs a
  visible gap and rescans the affected subtree.
- One row per raw change, with derived views for renames, atomic saves and
  coalescing that always show the raw count.
- Include and exclude filters with gitignore-style globs and regex.
- Pause and resume, globally and per watch.
- A fast viewer that stays smooth at millions of rows, with live tail and
  export to CSV and JSON Lines.
- Tray-first, opt-in autostart, light and dark theme, keyboard accessible.

## How it works

One `peekbuddy.exe` runs as a small tray engine that captures changes with
ReadDirectoryChangesExW and writes them to daily SQLite files. The viewer
window is the same exe started with `--viewer`, only while you look.
[Architecture](docs/architecture.md) says what exists, the
[ADRs](docs/adr/README.md) say why.

## Using PeekBuddy

Download the latest release from the
[releases page](https://github.com/nobuddyorg/PeekBuddy/releases), then
follow [Getting started](docs/tutorials/getting-started.md): the first ten
minutes, from the welcome screens to the first search. The
[how-to guides](docs/how-to/index.md) cover filtering, rules, "what changed
since", export, portable mode and uninstalling.

## System requirements

Windows 11 x64 or arm64; Windows 10 22H2 best-effort. See
[SUPPORT.md](SUPPORT.md).

## Performance

Performance budgets are enforced in CI. See [PERFORMANCE.md](PERFORMANCE.md).

## Privacy

No login, no server, no tracking; the log never leaves your disk. PeekBuddy
makes no network connections. See [PRIVACY.md](PRIVACY.md). To report a
vulnerability, see [SECURITY.md](SECURITY.md) and the
[threat model](docs/explanation/threat-model.md).

## Unsigned builds

v1 ships unsigned ([ADR 0012](docs/adr/0012-code-signing.md)). Smart App
Control blocks unsigned executables where it is on, and SmartScreen warns on
first start. Every release ships `SHA256SUMS` and GitHub attestations so you
can verify the download:

- [Verify a download](docs/how-to/verify-download.md): the checksum and
  `gh attestation verify`, in two commands.
- [SmartScreen and Smart App Control](docs/explanation/smartscreen-and-smart-app-control.md):
  what Windows shows, how to continue, and what each choice costs. Where Smart
  App Control is on, the exe is blocked outright; turning it off is your
  decision for the whole PC.

Never turn off Microsoft Defender to run PeekBuddy.

## Documentation

Docs live in [`docs/`](docs/index.md), organised by [Diátaxis](https://diataxis.fr):

- **Tutorials**: [Getting started](docs/tutorials/getting-started.md)
- **How-to**: [Filter and search](docs/how-to/filter-and-search.md) · [Rules and notifications](docs/how-to/rules.md) · [What changed since](docs/how-to/what-changed-since.md) · [Export](docs/how-to/export.md) · [Portable mode](docs/how-to/portable.md) · [Uninstall](docs/how-to/uninstall.md) · [Verify a download](docs/how-to/verify-download.md) · [Release](docs/how-to/release.md)
- **Reference**: [Supported Windows versions](SUPPORT.md) · [Command line](docs/reference/cli.md) · [Settings](docs/reference/settings.md) · [Event kinds](docs/reference/event-kinds.md) · [Filters](docs/reference/filters.md) · [Viewer](docs/reference/viewer.md)
- **Explanation**: [Architecture](docs/architecture.md) · [Decisions](docs/adr/README.md) · [Threat model](docs/explanation/threat-model.md)

## Contributing

PeekBuddy is a personal hobby project and doesn't accept outside pull requests, issues or feature requests; they are closed without review. Want to change something? Fork it: [CONTRIBUTING.md](CONTRIBUTING.md) has why, local setup, and the checks CI runs.

## License

This project is licensed under the MIT License.
