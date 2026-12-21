# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1]

### Added
- App icon in the Windows executable (Explorer, taskbar, shortcuts) and in the window title bar on Windows and Linux.

## [0.3.0]

### Added
- README: memory-use comparison with Windows Notepad on a 14 MB file (about a third of the memory).
- The interface follows the system language automatically (21 languages: English, Arabic, Azerbaijani, Chinese Simplified/Traditional, Dutch, French, German, Hindi, Indonesian, Italian, Japanese, Korean, Polish, Portuguese, Russian, Spanish, Thai, Turkish, Ukrainian, Vietnamese). Texts live in `locales/*.json` and can be edited without touching the code; see the README.
- Windows installer: optional "Open with Rustepad" file context-menu entry and optional "Add to PATH" so `rustepad` runs from a terminal.
- macOS `.pkg` installer with an optional `rustepad` terminal command; Finder's "Open With" now lists Rustepad for any file. Linux packages already install `/usr/bin/rustepad`; the desktop entry now also lists Rustepad under "Open With" for any file.

## [0.2.0]

### Changed
- The UI is now built on [CPUI](https://github.com/DEEIX-AI/cpui) (CPU-rendered, immediate mode) instead of GPUI Kit.
- Redesigned Font dialog (with preview), status bar and Keyboard Shortcuts dialog.
- Builds on stable Rust (the nightly pin is gone).
- The Find/Replace bar is now Rustepad's own (same options: match case, whole word, regex).

### Removed
- Edit ▸ Undo/Redo menu items (Ctrl+Z / Ctrl+Y still work); CPUI cannot trigger them from a menu.
- Progressive loading of large files: they now load in one go (14 MB opens in about half a second).

### Known differences
- A newly chosen font family is applied the next time Rustepad starts; the size applies immediately.


## [0.1.0]

### Added
- Release packages for Windows (installer, portable ZIP), macOS (DMG, ZIP; Intel and Apple silicon) and Linux
  (AppImage, deb, rpm, Flatpak, Snap, archive; x64 and ARM64).
- Open-source project files: MIT license, contributing guide, code of conduct, security policy,
  support guide, issue/PR templates, CI and release workflows.
- Notepad-style editor on GPUI Kit with in-window menu bar and status bar.
- File New/Open/Save/Save As with unsaved-changes prompt.
- Encodings: UTF-8 (with/without BOM), UTF-16 LE/BE, ANSI (windows-1252); line endings CRLF/LF/CR.
- Find, Find Next/Previous, Replace (match case, whole word, regex), Go To Line, Time/Date.
- Word wrap, font dialog, persistent settings and window geometry.
- Progressive loading of large files.

[Unreleased]: https://github.com/Sedi98/Rustepad/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/Sedi98/Rustepad/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Sedi98/Rustepad/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Sedi98/Rustepad/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Sedi98/Rustepad/releases/tag/v0.1.0
