# Rustepad

[![CI](https://github.com/Sedi98/Rustepad/actions/workflows/ci.yml/badge.svg)](https://github.com/Sedi98/Rustepad/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A cross-platform text editor in the spirit of classic Windows Notepad, written in Rust with
[GPUI Kit](https://gpui-kit.com). The menu bar lives inside the window, so the app looks and behaves the
same on Windows, macOS and Linux.

> Status: version 0.1. Developed and tested on Windows. macOS and Linux are expected to work (nothing
> Windows-specific is used) but have not been run yet.

## Build and run

```sh
cargo run --release            # optionally: cargo run --release -- path/to/file.txt
```

The project pins the **nightly** toolchain (`rust-toolchain.toml`): `gpui-macros 0.3.0` uses
`str::trim_prefix`, which is not stable yet. Switch back to `stable` once it is. The first build takes a
few minutes.

## Features

| Menu   | Items |
| ------ | ----- |
| File   | New, Open…, Save, Save As…, Exit. Asks `Save changes to "name"?` before discarding edits. |
| Edit   | Undo, Cut, Copy, Paste, Delete, Find…, Find Next, Find Previous, Replace…, Go To Line…, Select All, Time/Date |
| Format | Word Wrap, Font… |
| View   | Status Bar |
| Help   | About Rustepad |

Shortcuts use **Ctrl** on Windows/Linux and **Cmd** on macOS: `N` new, `O` open, `S` save, `Shift+S` save
as, `F` find, `H` replace (`Cmd+Shift+F` on macOS), `G` go to line, `A` select all, `Z` undo. `F3` /
`Shift+F3` find next/previous, `F5` inserts the time and date.

- **Encodings:** UTF-8 (with or without BOM), UTF-16 LE/BE and ANSI (windows-1252). The encoding is
  detected on open and shown in the status bar; click it to change what the next save writes.
- **Line endings:** CRLF, LF and CR are detected and preserved. Click the status bar to change them.
- **Find/Replace:** the built-in panel, with match case, whole word and regular expressions.
- **Settings:** word wrap, status bar, font and window position/size are remembered in
  `settings.json` in the platform config directory (`%APPDATA%\Rustepad`, `~/Library/Application
  Support/Rustepad`, `~/.config/Rustepad`).

## Differences from Windows Notepad

- Plain ASCII files are treated as UTF-8, not ANSI, so typing a non-ASCII character never silently turns
  into a lossy ANSI save. "ANSI" is always windows-1252, not the system code page.
- Search wraps around at the ends of the document and supports regular expressions.
- Go To Line also works while word wrap is on.
- Time/Date is inserted as `HH:MM YYYY-MM-DD` (a portable locale short date is not available).
- Opening a file that does not exist shows an error instead of offering to create it.
- No printing or Page Setup, and no Help Topics.

## Development

```sh
cargo test      # unit tests for encoding, line endings, settings, go-to-line, preferences, document
cargo clippy --all-targets
cargo fmt --check
```

Logic that does not need a window (`encoding`, `line_ending`, `document`, `goto`, `preferences`,
`settings`, `datetime`) is kept free of GPUI and unit-tested. `app.rs` is the root view, `menu_bar.rs` and
`status_bar.rs` build the chrome, and `goto_dialog.rs`, `font_dialog.rs` and `about.rs` are the dialogs.
`tasks/todo.md` holds the plan, the milestone log and what was verified (and what was not).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md). Release notes are in [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE) © 2026 Sedi98
