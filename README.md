# Rustepad

[![CI](https://github.com/Sedi98/Rustepad/actions/workflows/ci.yml/badge.svg)](https://github.com/Sedi98/Rustepad/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A cross-platform text editor in the spirit of classic Windows Notepad, written in Rust with
[CPUI](https://github.com/DEEIX-AI/cpui), a CPU-rendered immediate-mode UI crate (no GPU needed). The menu bar lives inside the window, so the app looks and behaves the
same on Windows, macOS and Linux.

> Status: version 0.3. Developed and tested on Windows. macOS and Linux are expected to work (nothing
> Windows-specific is used) but have not been run yet.

## Download

Prebuilt packages are on the [Releases page](https://github.com/Sedi98/Rustepad/releases) (checksums in `SHA256SUMS.txt`).

| Package | x64 | ARM64 |
| --- | --- | --- |
| Windows installer | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-windows-x64-setup.exe) | — |
| Windows portable ZIP | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-windows-x64-portable.zip) | — |
| macOS DMG | [Intel](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-macos-x64.dmg) | [Apple silicon](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-macos-arm64.dmg) |
| macOS ZIP | [Intel](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-macos-x64.zip) | [Apple silicon](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-macos-arm64.zip) |
| Linux AppImage | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.AppImage) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.AppImage) |
| Linux AppImage update metadata | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.AppImage.zsync) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.AppImage.zsync) |
| Linux Debian | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.deb) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.deb) |
| Linux RPM | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.rpm) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.rpm) |
| Linux Flatpak | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.flatpak) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.flatpak) |
| Linux Snap | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.snap) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.snap) |
| Linux archive | [x64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-x64.tar.gz) | [ARM64](https://github.com/Sedi98/Rustepad/releases/latest/download/Rustepad-linux-arm64.tar.gz) |

macOS builds are ad-hoc signed but not notarized (right-click → Open on first launch); Windows builds are unsigned, so SmartScreen may warn. Linux packages are unverified on real desktops so far; please report problems.

## Build and run

```sh
cargo run --release            # optionally: cargo run --release -- path/to/file.txt
```

Stable Rust is enough (`rust-toolchain.toml` pins `stable`).

### Differences caused by CPUI

- **Undo / Redo** work with Ctrl+Z / Ctrl+Y (Cmd on macOS) only; CPUI offers no way to trigger them from a
  menu item, so Edit has no Undo entry.
- **Font family** is applied on the next start (CPUI fixes the monospace font at startup); **font size**
  applies immediately.
- Very large files are loaded in one go (about half a second for 14 MB / 200k lines) instead of
  progressively. Turning word wrap off on such a file takes a couple of seconds.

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

## Languages

Rustepad shows its menus, dialogs and messages in the system language, on Windows, macOS and Linux. Built in:
English, Arabic, Azerbaijani, Chinese (Simplified and Traditional), Dutch, French, German, Hindi,
Indonesian, Italian, Japanese, Korean, Polish, Portuguese, Russian, Spanish, Thai, Turkish, Ukrainian and
Vietnamese. Any other system language falls back to English. Text the toolkit draws itself (the
file picker, the editor's right-click menu) is not translated.

The texts are plain JSON files in [`locales/`](locales), one `"key": "text"` pair each; `{name}` marks a
value the program fills in and must stay. Editing them needs no code change:

- **Fix or improve a built-in translation:** edit `locales/<code>.json` and rebuild.
- **Without rebuilding:** put a file of the same name in `<config dir>/Rustepad/locales/` (next to
  `settings.json`). It is read at start-up and may hold only the keys you want to change.
- **Add a language:** copy `locales/en.json` to `<config dir>/Rustepad/locales/<code>.json` (for
  example `sv.json`, or `pt-BR.json` for one region only) and translate it. Missing keys use English.
  To ship it built in, add the file to `locales/` and one line to `BUILT_IN` in `src/i18n.rs`.
- **Try a language:** `RUSTEPAD_LANG=de rustepad` (or `$env:RUSTEPAD_LANG="de"` in PowerShell).

A test checks that every built-in file has exactly the keys and `{placeholders}` of `en.json`.

## Differences from Windows Notepad

- Plain ASCII files are treated as UTF-8, not ANSI, so typing a non-ASCII character never silently turns
  into a lossy ANSI save. "ANSI" is always windows-1252, not the system code page.
- Search wraps around at the ends of the document and supports regular expressions.
- Go To Line also works while word wrap is on.
- Time/Date is inserted as `HH:MM YYYY-MM-DD` (a portable locale short date is not available).
- Opening a file that does not exist shows an error instead of offering to create it.
- No printing or Page Setup, and no Help Topics.

### Memory use

Opening `big.txt` (14 MB, 200,000 lines, CRLF) in a release build, measured 15 seconds after launch on
Windows 11 against Windows Notepad 11.2609.11.0:

| | Windows Notepad | Rustepad | Difference |
| --- | --- | --- | --- |
| Working set | 232 MB | 75 MB | 3.1× less |
| Private memory | 165 MB | 71 MB | 2.3× less |
| Peak working set | 248 MB | 81 MB | 3.1× less |
| Processes | 2 | 1 | 1 fewer |
| Window visible after | 0.36 s | 0.10 s | 3.6× faster |
| CPU time (launch + 15 s) | 1.16 s | 1.27 s | about the same (1.1× more) |

Rustepad uses 2.3× (private memory) to 3.1× (working set) less memory than Notepad for the same file; CPU time is about the same. This is one
measurement of the open-file state: scrolling, search and typing speed were not measured. An empty
document uses about 27 MB (8 MB private).

## Development

```sh
cargo test      # unit tests for encoding, line endings, settings, go-to-line, preferences, document
cargo clippy --all-targets
cargo fmt --check
```

Logic that does not need a window (`encoding`, `line_ending`, `document`, `goto`, `preferences`,
`settings`, `datetime`) is kept free of UI types and unit-tested. `app.rs` is the root view, `menu_bar.rs` and
`status_bar.rs` build the chrome, `find_panel.rs` is the Find/Replace bar (matching lives in `find.rs`), and `goto_dialog.rs`, `font_dialog.rs`, `shortcuts.rs` and `about.rs` are the dialogs.
`tasks/todo.md` holds the plan, the milestone log and what was verified (and what was not).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md). Release notes are in [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE) © 2026 Sedi98
