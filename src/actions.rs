//! Application-level commands and their key bindings.
//!
//! `mod` is CPUI's modifier that is Cmd on macOS and Ctrl elsewhere.

use cpui::Keymap;

cpui::actions! {
    pub enum Command {
        NewFile = "new-file",
        OpenFile = "open-file",
        SaveFile = "save-file",
        SaveFileAs = "save-file-as",
        ExitApp = "exit-app",
        InsertDateTime = "insert-date-time",
        Find = "find",
        FindNext = "find-next",
        FindPrevious = "find-previous",
        Replace = "replace",
        GoToLine = "go-to-line",
        ToggleWordWrap = "toggle-word-wrap",
        ChooseFont = "choose-font",
        ToggleStatusBar = "toggle-status-bar",
        ShowAbout = "show-about",
        ShowShortcuts = "show-shortcuts",
    }
}

pub fn keymap() -> Keymap {
    let keymap = Keymap::new()
        .bind("mod-n", Command::NewFile)
        .bind("mod-o", Command::OpenFile)
        .bind("mod-s", Command::SaveFile)
        .bind("mod-shift-s", Command::SaveFileAs)
        .bind("f5", Command::InsertDateTime)
        .bind("mod-f", Command::Find)
        .bind("f3", Command::FindNext)
        .bind("shift-f3", Command::FindPrevious)
        .bind("mod-g", Command::GoToLine);
    // Cmd+Shift+F is the macOS convention for Replace; Ctrl+H elsewhere.
    let keymap = if cfg!(target_os = "macos") {
        keymap.bind("mod-shift-f", Command::Replace)
    } else {
        keymap.bind("mod-h", Command::Replace)
    };
    // Cmd+Q is the macOS convention; Windows and Linux exit through the menu or the window.
    if cfg!(target_os = "macos") {
        keymap.bind("mod-q", Command::ExitApp)
    } else {
        keymap
    }
}
