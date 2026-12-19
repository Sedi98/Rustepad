# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Rustepad is a cross-platform Notepad-style text editor in Rust on GPUI Kit (`gpui-kit` 1.0.0). See `README.md` for features and differences from Windows Notepad; `tasks/todo.md` has the plan and what was verified; `tasks/lessons.md` has hard-won rules (read it first).

## Commands

```sh
cargo run --release [-- path/to/file.txt]
cargo test                       # all tests, headless (gpui-kit `test-support`)
cargo test <name>                # single test, e.g. cargo test chunked_load
cargo clippy --all-targets
cargo fmt --check
```

- `rust-toolchain.toml` pins **nightly** (`gpui-macros 0.3.0` needs `str::trim_prefix`). Don't switch to stable until that's stabilised.
- Release builds are GUI-subsystem on Windows (no console), so use debug builds or file logging to see output.
- `big.txt` (200k lines, 14 MB, CRLF) in the root is a fixture for manual big-file checks only.

## Architecture

- `main.rs` loads `Settings`, builds window options (restored geometry only if reachable on a connected display, always with explicit size), and opens `RustepadView`.
- `app.rs` (`RustepadView`) is the root view and owns the editor (gpui-kit `Textarea`), document state, dialogs and the title. `menu_bar.rs` and `status_bar.rs` build the in-window chrome (no native OS menu, by design); `actions.rs` registers actions and key bindings; `goto_dialog.rs`, `font_dialog.rs`, `about.rs` are dialogs.
- GPUI-free, unit-tested logic: `encoding`, `line_ending`, `document`, `goto`, `preferences`, `settings`, `datetime`, `chunked_load`, `window_geometry`. Keep new non-visual logic out of GPUI types so it stays testable.
- `ui_tests.rs` (largest file) drives the real view headlessly with the GPUI test clock.

## Non-obvious rules (details in `tasks/lessons.md`)

- Cross-platform always: Ctrl on Windows/Linux, Cmd on macOS; portable crates only (`dirs`, `encoding_rs`, `jiff`); no registry/Win32-only APIs.
- gpui-kit docs differ from the 1.0.0 crate. Read signatures in `~/.cargo/registry/src/.../gpui-*` instead of the website.
- Dirtiness is a revision counter (edits during an async save stay dirty). Any change affecting dirtiness must call `sync_title`.
- Big text is never set in one go: `chunked_load` shows the first screen, appends the rest in timed steps, keeps the editor read-only meanwhile (`readonly` is re-applied on every render, so drive it from view state), and save/New/Open must be gated or cancel the load. Anything forcing a full re-measure (word wrap, font change) goes through `RustepadView::reflow`, which reloads progressively (undo history is lost).
- When appending in the background, save and restore `scroll_offset()` around caret moves.
- `Dialog` handles Enter itself: validate in `on_ok` and return `false` to stay open.
- Encodings: plain ASCII opens as UTF-8; "ANSI" is always windows-1252.
- Live UI tests touch the real config dir (`dirs::config_dir()` ignores `%APPDATA%` on Windows); clean up afterwards. Don't leave background `cargo test` runs locking the exe.
- Per `tasks/lessons.md`: a question is not a request to change code.
