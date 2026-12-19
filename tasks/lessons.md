# Lessons

Rules distilled from corrections and from mistakes found while building Rustepad.

## From the user

- **Rustepad is cross-platform, never Windows-only.** No native OS menu (in-window gpui-kit menu), no
  Win32-only choices (registry, `GetACP`, ...). Prefer portable crates (`dirs`, `encoding_rs`, `jiff`).
  Use Ctrl on Windows/Linux and Cmd on macOS. Apply this to every design decision.

## From building it

- **Grep the crate source, not the docs.** gpui-kit.com docs differ from the 1.0.0 crate
  (`Dialog::footer` takes an element, not a closure; the dropdown trait is `menu::DropdownMenu`;
  `KeyBinding::new` rejects `secondary-`). Signatures come from `~/.cargo/registry/src/.../gpui-*`.
- **Check whether the framework already ships the feature** before writing it (the Textarea search panel
  replaced a hand-written search engine).
- **Every state change that affects dirtiness must refresh the window title** (`sync_title`). The encoding
  picker forgot this until a live test showed `*` was missing.
- **A `Dialog` handles Enter itself.** Validate in `on_ok` and return `false` to keep it open; do not rely
  on `InputEvent::PressEnter`.
- **Never trust the platform's default window size.** It can exceed the work area and hide the status bar
  behind the taskbar. Set explicit bounds and validate restored ones against the connected displays.
- **Dirtiness is a revision counter**, so edits made while an async save is in flight stay dirty.
- **Verify UI by driving it.** PowerShell (`SendKeys`, `mouse_event`, `CopyFromScreen` after
  `SetProcessDPIAware`) plus reading the PNG caught three bugs that unit tests could not.
- **Test hygiene:** `dirs::config_dir()` on Windows ignores `%APPDATA%`, so live tests touch the real config
  directory; check it did not exist before and remove it afterwards.
- **PowerShell functions leak output.** Use `Write-Host` for messages and return only the object you need.
- **Big text must never be set in one go.** The editor measures each line on the UI thread, so cost grows with
  line count (not bytes). Show the first screenful, append the rest in short timed steps, and keep the editor
  read-only meanwhile - then also gate everything that reads the whole text (save) and cancel on New/Open.
- **`Textarea::readonly` is re-applied by the element on every render**, so toggling `set_readonly` on the state alone is not enough; drive it from the view's state in `render`.
- **The test clock:** `settle` (advances 1 s) finishes a background load instantly; use small clock steps to observe intermediate states.
- **Never leave a mutated source file behind:** a background `cargo test` left running after a timeout can keep an exe locked and silently test the wrong code. Check processes, restore, re-run.
- **A question is not a request.** "Is there another way?" means research and answer; change code only when told to.
- **Moving the caret scrolls the editor to it.** When appending text in the background, save `scroll_offset()` first and restore it with `set_scroll_offset` after moving the caret back, or the user's scrolling is lost. Headless tests have no layout, so this one can only be checked in the real app (a mutation test passed with and without the fix).
- **Anything that makes the editor re-measure every line (word wrap on, font family/size) blocks the UI like a full load**, and only the first time per font/width (measurements are cached, so the second try looked fine). For big documents `RustepadView::reflow` empties the editor, applies the change, then re-feeds the text with the progressive loader (caret restored, dirty flag kept, undo history lost, refused while a load runs).
- **`big.txt`** (200k lines, 14 MB, CRLF) lives in the project root for manual big-file checks. It is a test fixture only.
