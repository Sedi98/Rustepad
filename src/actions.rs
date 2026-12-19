//! Application-level actions and their key bindings.

use gpui_kit::*;

actions!(
    rustepad,
    [
        NewFile,
        OpenFile,
        SaveFile,
        SaveFileAs,
        ExitApp,
        InsertDateTime,
        FindNext,
        FindPrevious,
        GoToLine,
        ToggleWordWrap,
        ChooseFont,
        ToggleStatusBar,
        ShowAbout
    ]
);

/// Prefixes a key with the platform's primary shortcut modifier: Cmd on macOS, Ctrl elsewhere.
/// (`KeyBinding::new` needs a `'static` string and does not understand `secondary-`.)
macro_rules! primary {
    ($keys:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $keys)
        } else {
            concat!("ctrl-", $keys)
        }
    };
}

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(primary!("n"), NewFile, None),
        KeyBinding::new(primary!("o"), OpenFile, None),
        KeyBinding::new(primary!("s"), SaveFile, None),
        KeyBinding::new(primary!("shift-s"), SaveFileAs, None),
        KeyBinding::new("f5", InsertDateTime, None),
        KeyBinding::new("f3", FindNext, None),
        KeyBinding::new("shift-f3", FindPrevious, None),
        KeyBinding::new(primary!("g"), GoToLine, None),
    ]);
    // Cmd+Q is the macOS convention; Windows and Linux exit through the menu or the window.
    #[cfg(target_os = "macos")]
    cx.bind_keys([KeyBinding::new("cmd-q", ExitApp, None)]);
}
