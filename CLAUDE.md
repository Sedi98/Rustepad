# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Rustepad is a cross-platform Notepad-style text editor in Rust on CPUI (`cpui` 0.4.0, a CPU-rendered immediate-mode UI). See `README.md` for features and differences from Windows Notepad; `tasks/todo.md` has the plan, the GPUI→CPUI parity table and what was verified; `tasks/lessons.md` has hard-won rules (read it first).

## Commands

```sh
cargo run --release [-- path/to/file.txt]
cargo test                       # all tests, headless (CPUI offscreen target)
cargo test <name>                # single test
cargo clippy --all-targets
cargo fmt --check
```

- Stable Rust (`rust-toolchain.toml`). The old nightly pin existed only for `gpui-macros`.
- Release builds are GUI-subsystem on Windows (no console), so use debug builds or file logging to see output.
- `big.txt` (200k lines, 14 MB, CRLF) in the root is a fixture for manual big-file checks only; use a release build (debug is far too slow).

## Architecture

- `main.rs` loads `Settings`, builds CPUI `Options` (restored geometry only if reachable on a connected display, keymap, mono font) and runs `Rustepad`.
- `app.rs` (`Rustepad`, `impl cpui::App`) owns the text `String`, document state, dialogs and the title; `ui()` declares everything each frame. `menu_bar.rs` and `status_bar.rs` build the in-window chrome (no native OS menu, by design); `actions.rs` has the `Command` enum and keymap; `find_panel.rs` + `find.rs` (matching, regex crate) are Find/Replace; `goto_dialog.rs`, `font_dialog.rs`, `shortcuts.rs`, `about.rs` are dialogs.
- UI-free, unit-tested logic: `encoding`, `line_ending`, `document`, `goto`, `preferences`, `settings`, `datetime`, `find`, `window_geometry` (partly). Keep new non-visual logic out of CPUI types.
- `ui_tests.rs` drives the real app headlessly with `cpui::Context` + `Offscreen`; controls are found by accessibility label (`aria_label`).

## Non-obvious rules (details in `tasks/lessons.md`)

- Cross-platform always: Ctrl on Windows/Linux, Cmd on macOS (`mod-` in keymaps); portable crates only.
- `ui()` runs in several passes per frame. State changed after the UI was declared needs `ui.request_repaint()`. Widget ids are positional: wrap variable parts in `ui.key(..)` or the editor's `.autofocus()` fires again.
- Dirtiness is a revision counter. Any change affecting dirtiness must go through `note_edit`/`sync_title`.
- No Undo menu item (cannot be triggered programmatically) and the font family only changes on restart: both are CPUI limits, documented in the README.
- Live UI tests touch the real config dir (`dirs::config_dir()` ignores `%APPDATA%` on Windows); back it up and restore it. Don't leave background `cargo test` runs locking the exe.
- Per `tasks/lessons.md`: a question is not a request to change code.
