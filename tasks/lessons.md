# Lessons

Rules distilled from corrections and from mistakes found while building Rustepad.

## From the user

- **Rustepad is cross-platform, never Windows-only.** No native OS menu (in-window menu), no
  Win32-only choices (registry, `GetACP`, ...). Prefer portable crates (`dirs`, `encoding_rs`, `jiff`).
  Use Ctrl on Windows/Linux and Cmd on macOS. Apply this to every design decision.

## From the CPUI port
- **Read the crate source** in `~/.cargo/registry/src/.../cpui-*`; check whether CPUI already ships the widget before hand-building it (the Find panel had to be hand-built; the editor, dialogs, menus, dropdowns and file pickers are built in).
- **`ui()` runs in several passes per frame**; one-shot input is cleared between passes. `ui.action(cmd)` is true in the pass after a menu item or shortcut fires.
- **Repaint after late state changes** (`ui.request_repaint()`), otherwise the frame is stale until the next input.
- **Widget ids are positional.** A panel appearing above the editor shifted its id, and `.autofocus()` stole focus so typed text went into the document. Wrap variable parts in `ui.key("name", ..)`.
- **Dialogs have fixed width (512)** and `ui.dialog_dismissed` is Esc; validate on confirm and simply do not close to stay open. Rows that need a right-aligned spacer need `.w_fill()`.
- **Font size is scoped** with `ui.with_theme(theme.with_font_size(n), ..)`; the font family is startup-only (`Options::mono_font`).
- **Undo/Redo live inside the textarea** (Ctrl+Z / Y); nothing can trigger them from a menu.
- **Checked menu items stay open when chosen** (documented cpui behaviour); plain items close the menu.
- **Headless tests find controls by accessibility label**; give inputs an `aria_label`. Use one temp directory per test (tests run in parallel).
- **Big text is set in one go**: ~0.5 s startup for 14 MB / 200k lines in release; word wrap OFF ~2.3 s, ON ~0.5 s. The old progressive loader and `reflow` are gone.

## Kept from the GPUI version
- **Every state change that affects dirtiness must refresh the window title** (`sync_title`).
- **Dirtiness is a revision counter**, so edits made while an async save is in flight stay dirty.
- **Verify UI by driving it.** PowerShell (`SendKeys`, `mouse_event`, `CopyFromScreen` after `SetProcessDPIAware`) plus reading the PNG caught bugs that unit tests could not.
- **Test hygiene:** `dirs::config_dir()` on Windows ignores `%APPDATA%`, so live tests touch the real config directory; back it up first and restore it afterwards (it is rewritten on every normal exit).
- **PowerShell functions leak output.** Use `Write-Host` for messages and return only the object you need.
- **Never leave a mutated source file behind:** a background `cargo test` left running after a timeout can keep an exe locked and silently test the wrong code.
- **A question is not a request.** "Is there another way?" means research and answer; change code only when told to.
- **`big.txt`** (200k lines, 14 MB, CRLF) lives in the project root for manual big-file checks (release build only).

## Localization
- **Every user-visible text goes through `i18n::t`/`tf`** with a key in `locales/en.json`; never add a literal. Add the key to all 21 files (a test fails otherwise). `t` needs a `'static` key, so use a literal, not a computed string.
- **Tests run in English** (`cfg!(test)` ignores the system language), so UI tests may keep finding controls by their English label. Technical names (UTF-8, ANSI, `Windows (CRLF)`, `Aa`, key names) are deliberately not translated.
