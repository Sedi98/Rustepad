//! UI integration tests: the real `RustepadView` in a headless window, driven by native
//! pointer, keyboard and action events.

use std::path::{Path, PathBuf};

use gpui_kit::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, MouseButton, Role, TestAppContext,
    WindowBounds, WindowOptions, px, size,
};

use crate::actions::{self, GoToLine, NewFile, ToggleStatusBar};
use crate::app::RustepadView;
use crate::settings::Settings;

const EDITOR: &str = "Document text";

fn open(cx: &mut TestAppContext, file: Option<PathBuf>) -> AnyWindowHandle {
    open_with_view(cx, file).0
}

fn open_with_view(
    cx: &mut TestAppContext,
    file: Option<PathBuf>,
) -> (AnyWindowHandle, Entity<RustepadView>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        actions::init(cx);
    });
    let task = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    Default::default(),
                    size(px(900.), px(600.)),
                ))),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| RustepadView::new(file, Settings::default(), window, cx)),
        )
    });
    // The production entry point opens the window on a later turn of the loop.
    cx.run_until_parked();
    let (handle, view) = ready(task).expect("open test window");
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    (handle, view)
}

fn ready<T: 'static>(task: gpui_kit::Task<T>) -> T {
    use std::future::Future as _;
    let mut task = std::pin::pin!(task);
    match task
        .as_mut()
        .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
    {
        std::task::Poll::Ready(output) => output,
        std::task::Poll::Pending => panic!("window did not open"),
    }
}

fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustepad-ui-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("note.txt");
    std::fs::write(&path, contents).unwrap();
    path
}

fn cleanup(path: &Path) {
    if let Some(dir) = path.parent() {
        std::fs::remove_dir_all(dir).ok();
    }
}

fn editor_text(cx: &mut TestAppContext, handle: AnyWindowHandle) -> String {
    cx.update_window(handle, |_, window, _| {
        window
            .find_by_label(EDITOR)
            .value()
            .unwrap_or_default()
            .to_owned()
    })
    .unwrap()
}

fn type_text(cx: &mut TestAppContext, handle: AnyWindowHandle, text: &str) {
    cx.update_window(handle, |_, window, cx| {
        let center = window.find_by_label(EDITOR).bounds().center();
        window.pointer_down(center, MouseButton::Left, cx);
        window.pointer_up(center, MouseButton::Left, cx);
        window.input(text, cx);
    })
    .unwrap();
}

fn dispatch(cx: &mut TestAppContext, handle: AnyWindowHandle, action: impl gpui_kit::Action) {
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(action.boxed_clone(), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

fn click(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) {
    cx.update_window(handle, |_, window, cx| window.click(id, cx))
        .unwrap();
    cx.run_until_parked();
}

fn present(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> bool {
    cx.update_window(handle, |_, window, _| window.try_find(id).is_some())
        .unwrap()
}

#[gpui_kit::test]
fn typing_goes_into_the_editor(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    assert_eq!(editor_text(cx, handle), "");
    type_text(cx, handle, "hello rustepad");
    assert_eq!(editor_text(cx, handle), "hello rustepad");
}

#[gpui_kit::test]
fn toggle_status_bar_hides_and_shows_it(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    assert!(present(cx, handle, "status-encoding"));
    dispatch(cx, handle, ToggleStatusBar);
    assert!(!present(cx, handle, "status-encoding"));
    dispatch(cx, handle, ToggleStatusBar);
    assert!(present(cx, handle, "status-encoding"));
}

#[gpui_kit::test]
fn new_with_unsaved_changes_prompts_and_cancel_keeps_text(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    dispatch(cx, handle, NewFile);
    assert!(present(cx, handle, "unsaved-cancel"));
    click(cx, handle, "unsaved-cancel");
    assert!(!present(cx, handle, "unsaved-cancel"));
    assert_eq!(editor_text(cx, handle), "draft");
}

#[gpui_kit::test]
fn new_with_unsaved_changes_discard_clears_text(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    dispatch(cx, handle, NewFile);
    click(cx, handle, "unsaved-discard");
    assert!(!present(cx, handle, "unsaved-discard"));
    assert_eq!(editor_text(cx, handle), "");
}

#[gpui_kit::test]
fn new_on_clean_document_does_not_prompt(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    dispatch(cx, handle, NewFile);
    assert!(!present(cx, handle, "unsaved-cancel"));
}

#[gpui_kit::test]
fn opens_the_file_given_on_the_command_line(cx: &mut TestAppContext) {
    let path = temp_file("open", b"line one\r\nline two\r\n");
    let handle = open(cx, Some(path.clone()));
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    assert_eq!(editor_text(cx, handle), "line one\nline two\n");
    // A freshly loaded file is clean: starting a new document must not prompt.
    dispatch(cx, handle, NewFile);
    assert!(!present(cx, handle, "unsaved-cancel"));
    cleanup(&path);
}

#[gpui_kit::test]
fn ctrl_s_saves_edits_back_to_the_file(cx: &mut TestAppContext) {
    let path = temp_file("save", b"abc");
    let handle = open(cx, Some(path.clone()));
    cx.run_until_parked();
    type_text(cx, handle, "X");
    cx.update_window(handle, |_, window, cx| window.press("secondary-s", cx))
        .unwrap();
    cx.executor().allow_parking();
    cx.run_until_parked();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains('X'), "file was not rewritten: {saved:?}");
    // Saved: New no longer prompts.
    dispatch(cx, handle, NewFile);
    assert!(!present(cx, handle, "unsaved-cancel"));
    cleanup(&path);
}

#[gpui_kit::test]
fn go_to_line_rejects_out_of_range_and_accepts_valid(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "a\nb\nc");
    dispatch(cx, handle, GoToLine);
    assert!(present(cx, handle, "goto-ok"));
    cx.update_window(handle, |_, window, cx| window.input("99", cx))
        .unwrap();
    click(cx, handle, "goto-ok");
    // Invalid line: the dialog stays open.
    assert!(present(cx, handle, "goto-ok"));
    click(cx, handle, "goto-cancel");
    assert!(!present(cx, handle, "goto-ok"));
}

#[gpui_kit::test]
fn about_dialog_opens_and_closes(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    dispatch(cx, handle, crate::actions::ShowAbout);
    assert!(present(cx, handle, "about-ok"));
    click(cx, handle, "about-ok");
    assert!(!present(cx, handle, "about-ok"));
}

// ---- menu bar -------------------------------------------------------------------------

/// Open the menu behind `button` (a real click on the menu-bar button).
fn open_menu(cx: &mut TestAppContext, handle: AnyWindowHandle, button: &'static str) {
    click(cx, handle, button);
    assert!(
        menu_has_items(cx, handle),
        "clicking {button} did not open a menu"
    );
}

fn menu_has_items(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    cx.update_window(handle, |_, window, _| {
        window.try_find("popup-menu").is_some()
    })
    .unwrap()
}

/// Snapshot facts about the menu item with this accessible label in the open menu.
fn menu_item(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    label: &str,
) -> (Option<bool>, bool) {
    cx.update_window(handle, |_, window, _| {
        let item = window.within("popup-menu").find_by_label(label);
        (item.checked(), item.disabled() == Some(true))
    })
    .unwrap()
}

/// Click the item with this label in the open menu with real pointer events.
fn choose(cx: &mut TestAppContext, handle: AnyWindowHandle, label: &str) {
    cx.update_window(handle, |_, window, cx| {
        let center = window
            .within("popup-menu")
            .find_by_label(label)
            .bounds()
            .center();
        window.pointer_down(center, MouseButton::Left, cx);
        window.pointer_up(center, MouseButton::Left, cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

fn button_label(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> String {
    cx.update_window(handle, |_, window, _| {
        window.find(id).label().unwrap_or_default().to_owned()
    })
    .unwrap()
}

#[gpui_kit::test]
fn menu_bar_buttons_open_their_menus(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    for (button, item) in [
        ("menu-file", "Save As…"),
        ("menu-edit", "Select All"),
        ("menu-format", "Font…"),
        ("menu-view", "Status Bar"),
        ("menu-help", "About Rustepad"),
    ] {
        assert!(!menu_has_items(cx, handle));
        open_menu(cx, handle, button);
        menu_item(cx, handle, item);
        cx.update_window(handle, |_, window, cx| window.press("escape", cx))
            .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .unwrap();
    }
}

#[gpui_kit::test]
fn view_menu_status_bar_item_toggles_and_shows_its_check(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "menu-view");
    assert_eq!(menu_item(cx, handle, "Status Bar").0, Some(true));
    choose(cx, handle, "Status Bar");
    assert!(!menu_has_items(cx, handle), "menu closes after a choice");
    assert!(!present(cx, handle, "status-encoding"));

    open_menu(cx, handle, "menu-view");
    assert_eq!(menu_item(cx, handle, "Status Bar").0, Some(false));
    choose(cx, handle, "Status Bar");
    assert!(present(cx, handle, "status-encoding"));
}

#[gpui_kit::test]
fn format_menu_word_wrap_item_flips_its_check(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "menu-format");
    assert_eq!(menu_item(cx, handle, "Word Wrap").0, Some(false));
    choose(cx, handle, "Word Wrap");

    open_menu(cx, handle, "menu-format");
    assert_eq!(menu_item(cx, handle, "Word Wrap").0, Some(true));
}

#[gpui_kit::test]
fn file_menu_new_prompts_when_dirty_and_discard_clears(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    open_menu(cx, handle, "menu-file");
    choose(cx, handle, "New");
    assert!(present(cx, handle, "unsaved-discard"));
    click(cx, handle, "unsaved-discard");
    assert_eq!(editor_text(cx, handle), "");
}

#[gpui_kit::test]
fn file_menu_exit_with_unsaved_changes_asks_instead_of_quitting(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    open_menu(cx, handle, "menu-file");
    choose(cx, handle, "Exit");
    assert!(present(cx, handle, "unsaved-cancel"));
    click(cx, handle, "unsaved-cancel");
    // Still running, text intact.
    assert_eq!(editor_text(cx, handle), "draft");
}

#[gpui_kit::test]
fn edit_menu_cut_copy_delete_follow_the_selection(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "some text");
    cx.update_window(handle, |_, window, cx| window.press("secondary-home", cx))
        .unwrap();
    open_menu(cx, handle, "menu-edit");
    for item in ["Cut", "Copy", "Delete"] {
        assert!(menu_item(cx, handle, item).1, "{item} should be disabled");
    }
    assert!(!menu_item(cx, handle, "Paste").1);
    cx.update_window(handle, |_, window, cx| window.press("escape", cx))
        .unwrap();
    cx.run_until_parked();

    cx.update_window(handle, |_, window, cx| window.press("secondary-a", cx))
        .unwrap();
    open_menu(cx, handle, "menu-edit");
    for item in ["Cut", "Copy", "Delete"] {
        assert!(!menu_item(cx, handle, item).1, "{item} should be enabled");
    }
    choose(cx, handle, "Delete");
    assert_eq!(editor_text(cx, handle), "");
}

#[gpui_kit::test]
fn edit_menu_select_all_then_cut_empties_the_editor(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "abc");
    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Select All");
    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Cut");
    assert_eq!(editor_text(cx, handle), "");
}

#[gpui_kit::test]
fn edit_menu_time_date_inserts_a_stamp(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "x");
    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Time/Date");
    let text = editor_text(cx, handle);
    assert!(
        text.len() > 1 && (text.starts_with('x') || text.ends_with('x')),
        "{text:?}"
    );
    assert!(text.contains('-') && text.contains(':'), "{text:?}");
}

#[gpui_kit::test]
fn edit_menu_go_to_line_opens_the_dialog(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Go To Line…");
    assert!(present(cx, handle, "goto-ok"));
}

#[gpui_kit::test]
fn help_menu_about_opens_the_dialog(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "menu-help");
    choose(cx, handle, "About Rustepad");
    assert!(present(cx, handle, "about-ok"));
}

#[gpui_kit::test]
fn status_bar_encoding_picker_changes_label_and_marks_dirty(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    assert_eq!(button_label(cx, handle, "status-encoding"), "UTF-8");
    open_menu(cx, handle, "status-encoding");
    assert_eq!(menu_item(cx, handle, "UTF-8").0, Some(true));
    assert_ne!(menu_item(cx, handle, "UTF-16 LE").0, Some(true));
    choose(cx, handle, "UTF-16 LE");
    assert_eq!(button_label(cx, handle, "status-encoding"), "UTF-16 LE");
    // A format change makes the document dirty, so New must ask.
    dispatch(cx, handle, NewFile);
    assert!(present(cx, handle, "unsaved-cancel"));
}

#[gpui_kit::test]
fn status_bar_line_ending_picker_changes_label(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "status-line-ending");
    choose(cx, handle, "Unix (LF)");
    assert_eq!(button_label(cx, handle, "status-line-ending"), "Unix (LF)");
    open_menu(cx, handle, "status-line-ending");
    assert_eq!(menu_item(cx, handle, "Unix (LF)").0, Some(true));
    assert_ne!(menu_item(cx, handle, "Windows (CRLF)").0, Some(true));
}

// ---- font dialog ----------------------------------------------------------------------

fn font_of(cx: &mut TestAppContext, view: &Entity<RustepadView>) -> (Option<String>, Option<f32>) {
    cx.update(|cx| view.read(cx).font())
}

fn open_font_dialog(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    open_menu(cx, handle, "menu-format");
    choose(cx, handle, "Font…");
    assert!(
        present(cx, handle, "font-ok"),
        "Font… did not open the dialog"
    );
}

/// The dialog's size field, found by its accessible label.
fn size_field(cx: &mut TestAppContext, handle: AnyWindowHandle) -> String {
    cx.update_window(handle, |_, window, _| {
        window
            .find_by_label("Size")
            .value()
            .unwrap_or_default()
            .to_owned()
    })
    .unwrap()
}

/// Replace the size field's content with `text`, with real click, select-all and typing.
fn type_size(cx: &mut TestAppContext, handle: AnyWindowHandle, text: &str) {
    cx.update_window(handle, |_, window, cx| {
        let field = window.find_by_label("Size").bounds().center();
        window.pointer_down(field, MouseButton::Left, cx);
        window.pointer_up(field, MouseButton::Left, cx);
        window.press("secondary-a", cx);
        window.input(text, cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn font_dialog_opens_prefilled_and_cancel_changes_nothing(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog(cx, handle);
    assert_eq!(
        size_field(cx, handle),
        crate::preferences::DEFAULT_FONT_SIZE.to_string()
    );
    type_size(cx, handle, "30");
    click_settled(cx, handle, "font-cancel");
    assert!(!present(cx, handle, "font-ok"));
    assert_eq!(font_of(cx, &view), (None, None));
}

#[gpui_kit::test]
fn font_dialog_ok_applies_the_size_and_closes(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog(cx, handle);
    type_size(cx, handle, "24");
    click_settled(cx, handle, "font-ok");
    assert!(!present(cx, handle, "font-ok"));
    // Family stays the theme's font ("Default"); only the size is set.
    assert_eq!(font_of(cx, &view), (None, Some(24.0)));
}

#[gpui_kit::test]
fn font_dialog_remembers_the_applied_size_when_reopened(cx: &mut TestAppContext) {
    let (handle, _view) = open_with_view(cx, None);
    open_font_dialog(cx, handle);
    type_size(cx, handle, "18");
    click_settled(cx, handle, "font-ok");
    open_font_dialog(cx, handle);
    assert_eq!(size_field(cx, handle), "18");
}

#[gpui_kit::test]
fn font_dialog_enter_confirms(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog(cx, handle);
    type_size(cx, handle, "16");
    cx.update_window(handle, |_, window, cx| window.press("enter", cx))
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    assert!(!present(cx, handle, "font-ok"));
    assert_eq!(font_of(cx, &view).1, Some(16.0));
}

#[gpui_kit::test]
fn font_dialog_invalid_size_keeps_it_open_and_applies_nothing(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog(cx, handle);
    for bad in ["abc", "", "0", "-5"] {
        type_size(cx, handle, bad);
        click_settled(cx, handle, "font-ok");
        assert!(present(cx, handle, "font-ok"), "{bad:?} must be rejected");
        assert_eq!(font_of(cx, &view), (None, None), "{bad:?} must not apply");
    }
    // Recovering: a valid size is accepted afterwards.
    type_size(cx, handle, "20");
    click_settled(cx, handle, "font-ok");
    assert!(!present(cx, handle, "font-ok"));
    assert_eq!(font_of(cx, &view).1, Some(20.0));
}

#[gpui_kit::test]
fn font_dialog_does_not_mark_the_document_dirty(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_font_dialog(cx, handle);
    type_size(cx, handle, "22");
    click_settled(cx, handle, "font-ok");
    dispatch(cx, handle, NewFile);
    assert!(!present(cx, handle, "unsaved-cancel"));
}

// ---- find / replace panel -------------------------------------------------------------

fn settle(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

fn press(cx: &mut TestAppContext, handle: AnyWindowHandle, key: &str) {
    cx.update_window(handle, |_, window, cx| window.press(key, cx))
        .unwrap();
    settle(cx, handle);
}

/// Replace shortcut: Cmd+H hides the app on macOS, so Replace is Cmd+Shift+F there.
#[cfg(target_os = "macos")]
const REPLACE_KEY: &str = "secondary-shift-f";
#[cfg(not(target_os = "macos"))]
const REPLACE_KEY: &str = "secondary-h";

/// Open the panel with a real shortcut while the editor has focus.
fn open_find(cx: &mut TestAppContext, handle: AnyWindowHandle, text: &str, replace: bool) {
    type_text(cx, handle, text);
    press(
        cx,
        handle,
        if replace { REPLACE_KEY } else { "secondary-f" },
    );
    assert!(present(cx, handle, "next"), "search panel did not open");
}

/// Click the `index`-th single-line input in the panel (0 = Find, 1 = Replace with),
/// replace its content with `text`.
fn fill(cx: &mut TestAppContext, handle: AnyWindowHandle, index: usize, text: &str) {
    cx.update_window(handle, |_, window, cx| {
        let field = window.find_all_by_role(Role::TextInput)[index]
            .bounds()
            .center();
        window.pointer_down(field, MouseButton::Left, cx);
        window.pointer_up(field, MouseButton::Left, cx);
        window.press("secondary-a", cx);
        window.input(text, cx);
    })
    .unwrap();
    settle(cx, handle);
}

/// The panel's "current/total" counter.
fn counter(cx: &mut TestAppContext, handle: AnyWindowHandle) -> String {
    cx.update_window(handle, |_, window, _| {
        window
            .find_all_by_role(Role::Label)
            .iter()
            .filter_map(|label| label.value())
            .find(|value| value.contains('/'))
            .expect("counter label")
            .to_owned()
    })
    .unwrap()
}

fn click_settled(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) {
    click(cx, handle, id);
    settle(cx, handle);
}

#[gpui_kit::test]
fn find_panel_opens_with_shortcut_and_close_button_hides_it(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    assert!(!present(cx, handle, "next"));
    open_find(cx, handle, "foo", false);
    // Find mode only: no replace row yet.
    assert!(!present(cx, handle, "replace-all"));
    click_settled(cx, handle, "close");
    assert!(!present(cx, handle, "next"));
}

#[gpui_kit::test]
fn replace_shortcut_shows_the_replace_row(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo", true);
    assert!(present(cx, handle, "replace-one"));
    assert!(present(cx, handle, "replace-all"));
}

#[gpui_kit::test]
fn replace_toggle_button_shows_and_hides_the_replace_row(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo", false);
    click_settled(cx, handle, "replace-mode");
    assert!(present(cx, handle, "replace-all"));
    click_settled(cx, handle, "replace-mode");
    assert!(!present(cx, handle, "replace-all"));
}

#[gpui_kit::test]
fn edit_menu_find_and_replace_items_open_the_panel(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Find…");
    assert!(present(cx, handle, "next"));
    assert!(!present(cx, handle, "replace-all"));
    click_settled(cx, handle, "close");

    open_menu(cx, handle, "menu-edit");
    choose(cx, handle, "Replace…");
    assert!(present(cx, handle, "replace-all"));
}

#[gpui_kit::test]
fn typing_a_query_counts_matches(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo bar foo", false);
    assert_eq!(counter(cx, handle), "0/0");
    fill(cx, handle, 0, "foo");
    assert!(
        counter(cx, handle).ends_with("/2"),
        "{}",
        counter(cx, handle)
    );
    fill(cx, handle, 0, "zzz");
    assert_eq!(counter(cx, handle), "0/0");
}

#[gpui_kit::test]
fn next_and_previous_buttons_walk_the_matches_and_wrap(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo bar foo foo", false);
    fill(cx, handle, 0, "foo");
    assert_eq!(counter(cx, handle), "1/3");
    click_settled(cx, handle, "next");
    assert_eq!(counter(cx, handle), "2/3");
    click_settled(cx, handle, "next");
    assert_eq!(counter(cx, handle), "3/3");
    click_settled(cx, handle, "next");
    assert_eq!(
        counter(cx, handle),
        "1/3",
        "next wraps after the last match"
    );
    click_settled(cx, handle, "prev");
    assert_eq!(
        counter(cx, handle),
        "3/3",
        "prev wraps before the first match"
    );
    click_settled(cx, handle, "prev");
    assert_eq!(counter(cx, handle), "2/3");
}

#[gpui_kit::test]
fn match_case_button_narrows_the_matches(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "Foo foo", false);
    fill(cx, handle, 0, "foo");
    assert!(counter(cx, handle).ends_with("/2"));
    click_settled(cx, handle, "case-insensitive");
    assert!(
        counter(cx, handle).ends_with("/1"),
        "{}",
        counter(cx, handle)
    );
    click_settled(cx, handle, "case-insensitive");
    assert!(counter(cx, handle).ends_with("/2"));
}

#[gpui_kit::test]
fn whole_word_button_narrows_the_matches(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo foobar", false);
    fill(cx, handle, 0, "foo");
    assert!(counter(cx, handle).ends_with("/2"));
    click_settled(cx, handle, "whole-word");
    assert!(
        counter(cx, handle).ends_with("/1"),
        "{}",
        counter(cx, handle)
    );
}

#[gpui_kit::test]
fn replace_button_replaces_one_match_at_a_time(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo bar foo", true);
    fill(cx, handle, 0, "foo");
    fill(cx, handle, 1, "baz");
    click_settled(cx, handle, "replace-one");
    let after_one = editor_text(cx, handle);
    assert_eq!(after_one.matches("baz").count(), 1, "{after_one:?}");
    assert_eq!(after_one.matches("foo").count(), 1, "{after_one:?}");
    click_settled(cx, handle, "replace-one");
    assert_eq!(editor_text(cx, handle), "baz bar baz");
}

#[gpui_kit::test]
fn replace_all_button_replaces_every_match_and_marks_dirty(cx: &mut TestAppContext) {
    let path = temp_file("replace-all", b"foo bar foo");
    let handle = open(cx, Some(path.clone()));
    settle(cx, handle);
    // Open the panel without typing so the freshly loaded file is still clean.
    press(cx, handle, REPLACE_KEY);
    fill(cx, handle, 0, "foo");
    fill(cx, handle, 1, "baz");
    click_settled(cx, handle, "replace-all");
    assert_eq!(editor_text(cx, handle), "baz bar baz");
    dispatch(cx, handle, NewFile);
    assert!(
        present(cx, handle, "unsaved-cancel"),
        "replace edits the document"
    );
    cleanup(&path);
}

#[gpui_kit::test]
fn replace_with_no_matches_changes_nothing(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_find(cx, handle, "foo bar", true);
    fill(cx, handle, 0, "zzz");
    fill(cx, handle, 1, "baz");
    click_settled(cx, handle, "replace-all");
    assert_eq!(editor_text(cx, handle), "foo bar");
}

#[gpui_kit::test]
fn f3_without_a_query_opens_the_panel_and_with_one_moves_the_match(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "foo bar foo foo");
    press(cx, handle, "f3");
    assert!(present(cx, handle, "next"), "F3 without a query opens Find");
    fill(cx, handle, 0, "foo");
    assert_eq!(counter(cx, handle), "1/3");
    dispatch(cx, handle, crate::actions::FindNext);
    settle(cx, handle);
    assert_eq!(counter(cx, handle), "2/3", "F3 moves to the next match");
    dispatch(cx, handle, crate::actions::FindPrevious);
    settle(cx, handle);
    assert_eq!(counter(cx, handle), "1/3", "Shift+F3 moves back");
    dispatch(cx, handle, crate::actions::FindPrevious);
    settle(cx, handle);
    assert_eq!(
        counter(cx, handle),
        "3/3",
        "Shift+F3 wraps to the last match"
    );
}

// ---- Open / Save As (native file pickers) ---------------------------------------------

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustepad-ui-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Answer the pending "Open" picker. `None` is the user cancelling.
fn answer_open(cx: &mut TestAppContext, handle: AnyWindowHandle, choice: Option<PathBuf>) {
    assert!(cx.did_prompt_for_paths(), "no Open picker is pending");
    cx.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        choice.map(|path| vec![path])
    });
    settle(cx, handle);
}

/// Answer the pending "Save As" picker. `None` is the user cancelling.
fn answer_save(cx: &mut TestAppContext, handle: AnyWindowHandle, choice: Option<PathBuf>) {
    assert!(cx.did_prompt_for_new_path(), "no Save As picker is pending");
    cx.simulate_new_path_selection(|_directory| choice);
    settle(cx, handle);
}

fn is_dirty(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    dispatch(cx, handle, NewFile);
    let dirty = present(cx, handle, "unsaved-cancel");
    if dirty {
        click(cx, handle, "unsaved-cancel");
    }
    dirty
}

#[gpui_kit::test]
fn file_menu_open_shows_the_picker_and_loads_the_chosen_file(cx: &mut TestAppContext) {
    let path = temp_file("pick-open", b"from disk\r\nsecond");
    let handle = open(cx, None);
    assert!(!cx.did_prompt_for_paths());
    open_menu(cx, handle, "menu-file");
    choose(cx, handle, "Open…");
    answer_open(cx, handle, Some(path.clone()));
    assert_eq!(editor_text(cx, handle), "from disk\nsecond");
    assert!(!is_dirty(cx, handle), "a freshly opened file is clean");
    cleanup(&path);
}

#[gpui_kit::test]
fn ctrl_o_opens_the_picker_and_cancelling_changes_nothing(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    press(cx, handle, "secondary-o");
    answer_open(cx, handle, None);
    assert_eq!(editor_text(cx, handle), "");
    assert!(!present(cx, handle, "error-ok"));
}

#[gpui_kit::test]
fn open_with_unsaved_changes_asks_first_and_cancel_skips_the_picker(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    press(cx, handle, "secondary-o");
    assert!(present(cx, handle, "unsaved-cancel"));
    assert!(
        !cx.did_prompt_for_paths(),
        "picker must wait for the answer"
    );
    click(cx, handle, "unsaved-cancel");
    assert!(!cx.did_prompt_for_paths());
    assert_eq!(editor_text(cx, handle), "draft");
}

#[gpui_kit::test]
fn open_with_unsaved_changes_discard_then_shows_the_picker(cx: &mut TestAppContext) {
    let path = temp_file("discard-open", b"other");
    let handle = open(cx, None);
    type_text(cx, handle, "draft");
    press(cx, handle, "secondary-o");
    click_settled(cx, handle, "unsaved-discard");
    answer_open(cx, handle, Some(path.clone()));
    assert_eq!(editor_text(cx, handle), "other");
    cleanup(&path);
}

#[gpui_kit::test]
fn opening_a_missing_file_reports_an_error_and_keeps_the_document(cx: &mut TestAppContext) {
    let dir = temp_dir("missing");
    let handle = open(cx, None);
    press(cx, handle, "secondary-o");
    answer_open(cx, handle, Some(dir.join("nope.txt")));
    assert!(
        present(cx, handle, "error-ok"),
        "missing file must show an error"
    );
    click_settled(cx, handle, "error-ok");
    assert!(!present(cx, handle, "error-ok"));
    assert_eq!(editor_text(cx, handle), "");
    assert!(!is_dirty(cx, handle));
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn save_as_writes_the_chosen_file_and_makes_the_document_clean(cx: &mut TestAppContext) {
    let dir = temp_dir("save-as");
    let target = dir.join("out.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "hello");
    open_menu(cx, handle, "menu-file");
    choose(cx, handle, "Save As…");
    answer_save(cx, handle, Some(target.clone()));
    let bytes = std::fs::read(&target).unwrap();
    assert!(
        bytes == b"hello",
        "unexpected file contents: {:?}",
        String::from_utf8_lossy(&bytes)
    );
    assert!(!is_dirty(cx, handle));
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn save_as_cancelled_writes_nothing_and_stays_dirty(cx: &mut TestAppContext) {
    let dir = temp_dir("save-as-cancel");
    let handle = open(cx, None);
    type_text(cx, handle, "hello");
    press(cx, handle, "secondary-shift-s");
    answer_save(cx, handle, None);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    assert!(is_dirty(cx, handle));
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn ctrl_s_on_an_untitled_document_asks_for_a_path_then_later_saves_go_there(
    cx: &mut TestAppContext,
) {
    let dir = temp_dir("untitled-save");
    let target = dir.join("first.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "one");
    press(cx, handle, "secondary-s");
    answer_save(cx, handle, Some(target.clone()));
    assert_eq!(std::fs::read(&target).unwrap(), b"one");

    // Now it has a path: Ctrl+S saves silently, no picker.
    type_text(cx, handle, "two");
    press(cx, handle, "secondary-s");
    assert!(!cx.did_prompt_for_new_path());
    let text = String::from_utf8(std::fs::read(&target).unwrap()).unwrap();
    assert!(text.contains("two") && text.contains("one"), "{text:?}");
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn save_as_on_an_existing_file_leaves_the_original_and_switches_target(cx: &mut TestAppContext) {
    let original = temp_file("save-as-copy", b"base");
    let copy = original.with_file_name("copy.txt");
    let handle = open(cx, Some(original.clone()));
    settle(cx, handle);
    press(cx, handle, "secondary-shift-s");
    answer_save(cx, handle, Some(copy.clone()));
    assert_eq!(std::fs::read(&copy).unwrap(), b"base");

    // Later edits go to the copy, not the original.
    type_text(cx, handle, "+");
    press(cx, handle, "secondary-s");
    assert_eq!(std::fs::read(&original).unwrap(), b"base");
    assert!(
        String::from_utf8(std::fs::read(&copy).unwrap())
            .unwrap()
            .contains('+')
    );
    cleanup(&original);
}

#[gpui_kit::test]
fn save_as_keeps_the_chosen_encoding_and_line_ending(cx: &mut TestAppContext) {
    let dir = temp_dir("save-format");
    let target = dir.join("utf16.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "a\nb");
    open_menu(cx, handle, "status-encoding");
    choose(cx, handle, "UTF-16 LE");
    open_menu(cx, handle, "status-line-ending");
    choose(cx, handle, "Unix (LF)");
    press(cx, handle, "secondary-shift-s");
    answer_save(cx, handle, Some(target.clone()));
    let bytes = std::fs::read(&target).unwrap();
    assert_eq!(
        bytes,
        [0xFF, 0xFE, b'a', 0, b'\n', 0, b'b', 0],
        "BOM + UTF-16 LE + LF"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn save_then_new_from_the_unsaved_dialog_saves_and_clears(cx: &mut TestAppContext) {
    let dir = temp_dir("save-then-new");
    let target = dir.join("kept.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "keep");
    dispatch(cx, handle, NewFile);
    click_settled(cx, handle, "unsaved-save");
    // Untitled: the dialog's Save goes through the Save As picker first.
    assert_eq!(editor_text(cx, handle), "keep", "New waits for the save");
    answer_save(cx, handle, Some(target.clone()));
    assert_eq!(std::fs::read(&target).unwrap(), b"keep");
    assert_eq!(
        editor_text(cx, handle),
        "",
        "after the save the pending New runs"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn cancelling_the_picker_after_save_in_the_dialog_does_not_run_new(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    type_text(cx, handle, "keep");
    dispatch(cx, handle, NewFile);
    click_settled(cx, handle, "unsaved-save");
    answer_save(cx, handle, None);
    assert_eq!(editor_text(cx, handle), "keep");
    assert!(is_dirty(cx, handle));
}

#[gpui_kit::test]
fn saving_into_a_missing_directory_reports_an_error_and_stays_dirty(cx: &mut TestAppContext) {
    let dir = temp_dir("save-fail");
    let target = dir.join("no-such-dir").join("x.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "data");
    press(cx, handle, "secondary-s");
    answer_save(cx, handle, Some(target.clone()));
    assert!(
        present(cx, handle, "error-ok"),
        "write failure must be reported"
    );
    click_settled(cx, handle, "error-ok");
    assert!(is_dirty(cx, handle));
    assert!(!target.exists());
    std::fs::remove_dir_all(dir).ok();
}

#[gpui_kit::test]
fn saving_unmappable_text_as_ansi_reports_an_error_and_writes_nothing(cx: &mut TestAppContext) {
    let dir = temp_dir("save-ansi");
    let target = dir.join("ansi.txt");
    let handle = open(cx, None);
    type_text(cx, handle, "日本語");
    open_menu(cx, handle, "status-encoding");
    choose(cx, handle, "ANSI");
    press(cx, handle, "secondary-s");
    answer_save(cx, handle, Some(target.clone()));
    assert!(present(cx, handle, "error-ok"));
    assert!(!target.exists(), "nothing may be written");
    std::fs::remove_dir_all(dir).ok();
}

// Font family selection. The headless platform has no installed fonts, so the dialog is given
// a fixed list through `font_dialog::tests_support`.

const FAMILIES: &[&str] = &["Courier New", "arial", "Consolas"];

fn open_font_dialog_with_families(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    crate::font_dialog::tests_support::set_families(FAMILIES);
    open_font_dialog(cx, handle);
}

fn click_center(cx: &mut TestAppContext, handle: AnyWindowHandle, role: Role, label: Option<&str>) {
    cx.update_window(handle, |_, window, cx| {
        let target = window
            .find_all_by_role(role)
            .into_iter()
            .find(|element| label.is_none() || element.label() == label)
            .unwrap_or_else(|| panic!("no {role:?} {label:?}"))
            .bounds()
            .center();
        window.pointer_down(target, MouseButton::Left, cx);
        window.pointer_up(target, MouseButton::Left, cx);
    })
    .unwrap();
    settle(cx, handle);
}

fn open_family_list(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    click_center(cx, handle, Role::ComboBox, None);
}

/// (label, selected) of every family row currently in the list, top to bottom.
fn family_rows(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Vec<(String, bool)> {
    cx.update_window(handle, |_, window, _| {
        window
            .find_all_by_role(Role::ListItem)
            .iter()
            .map(|row| {
                (
                    row.label().unwrap_or_default().to_owned(),
                    row.selected() == Some(true),
                )
            })
            .collect()
    })
    .unwrap()
}

fn pick_family(cx: &mut TestAppContext, handle: AnyWindowHandle, name: &str) {
    open_family_list(cx, handle);
    click_center(cx, handle, Role::ListItem, Some(name));
}

#[gpui_kit::test]
fn font_family_list_starts_with_default_selected_then_sorted_families(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_font_dialog_with_families(cx, handle);
    open_family_list(cx, handle);
    assert_eq!(
        family_rows(cx, handle),
        [
            ("Default".to_owned(), true),
            ("arial".to_owned(), false),
            ("Consolas".to_owned(), false),
            ("Courier New".to_owned(), false),
        ],
        "Default first, then case-insensitively sorted families"
    );
}

#[gpui_kit::test]
fn picking_a_family_and_ok_applies_it_with_the_size(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog_with_families(cx, handle);
    pick_family(cx, handle, "Courier New");
    type_size(cx, handle, "20");
    click_settled(cx, handle, "font-ok");
    assert!(!present(cx, handle, "font-ok"));
    assert_eq!(font_of(cx, &view), (Some("Courier New".into()), Some(20.0)));
}

#[gpui_kit::test]
fn cancel_after_picking_a_family_applies_nothing(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog_with_families(cx, handle);
    pick_family(cx, handle, "Consolas");
    click_settled(cx, handle, "font-cancel");
    assert_eq!(font_of(cx, &view), (None, None));
}

#[gpui_kit::test]
fn reopening_preselects_the_applied_family(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_font_dialog_with_families(cx, handle);
    pick_family(cx, handle, "Consolas");
    click_settled(cx, handle, "font-ok");

    open_font_dialog(cx, handle);
    open_family_list(cx, handle);
    let selected: Vec<_> = family_rows(cx, handle)
        .into_iter()
        .filter(|(_, selected)| *selected)
        .collect();
    assert_eq!(selected, [("Consolas".to_owned(), true)]);
}

#[gpui_kit::test]
fn choosing_default_returns_to_the_theme_font(cx: &mut TestAppContext) {
    let (handle, view) = open_with_view(cx, None);
    open_font_dialog_with_families(cx, handle);
    pick_family(cx, handle, "arial");
    click_settled(cx, handle, "font-ok");
    assert_eq!(font_of(cx, &view).0.as_deref(), Some("arial"));

    open_font_dialog(cx, handle);
    pick_family(cx, handle, "Default");
    click_settled(cx, handle, "font-ok");
    assert_eq!(font_of(cx, &view).0, None, "Default clears the family");
}

#[gpui_kit::test]
fn a_saved_family_that_is_no_longer_installed_falls_back_to_default(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_font_dialog_with_families(cx, handle);
    pick_family(cx, handle, "Courier New");
    click_settled(cx, handle, "font-ok");

    crate::font_dialog::tests_support::set_families(&["arial"]);
    open_font_dialog(cx, handle);
    open_family_list(cx, handle);
    assert_eq!(
        family_rows(cx, handle)
            .into_iter()
            .find(|(_, selected)| *selected),
        Some(("Default".to_owned(), true))
    );
}

#[gpui_kit::test]
fn typing_in_the_font_search_narrows_the_list(cx: &mut TestAppContext) {
    let handle = open(cx, None);
    open_font_dialog_with_families(cx, handle);
    open_family_list(cx, handle);
    assert_eq!(family_rows(cx, handle).len(), 4);
    cx.update_window(handle, |_, window, cx| {
        let search = window
            .find_all_by_role(Role::TextInput)
            .into_iter()
            .find(|input| input.label() == Some("Search fonts"))
            .expect("search field")
            .bounds()
            .center();
        window.pointer_down(search, MouseButton::Left, cx);
        window.pointer_up(search, MouseButton::Left, cx);
        window.input("cour", cx);
    })
    .unwrap();
    settle(cx, handle);
    let rows: Vec<_> = family_rows(cx, handle)
        .into_iter()
        .map(|row| row.0)
        .collect();
    assert_eq!(rows, ["Courier New"], "only matching families remain");
}

// ---- progressive loading of big files -------------------------------------------------

/// A file big enough to be loaded step by step, with CRLF line breaks.
fn many_lines(name: &str, lines: usize) -> (PathBuf, String) {
    let expected: String = (1..=lines)
        .map(|i| format!("Line {i} : The quick brown fox, Azərbaycan dili.\n"))
        .collect();
    let path = temp_file(name, expected.replace('\n', "\r\n").as_bytes());
    (path, expected)
}

fn view_text(cx: &mut TestAppContext, view: &Entity<RustepadView>) -> String {
    cx.update(|cx| view.read(cx).text(cx))
}

fn is_loading(cx: &mut TestAppContext, view: &Entity<RustepadView>) -> bool {
    cx.update(|cx| view.read(cx).is_loading())
}

/// Let the clock run a little (one pause between steps) and draw.
fn step_clock(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(2));
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

/// Run the remaining steps. (`settle` advances a whole second, which finishes a load at once.)
fn load_to_the_end(cx: &mut TestAppContext, handle: AnyWindowHandle, view: &Entity<RustepadView>) {
    for _ in 0..500 {
        if !is_loading(cx, view) {
            return;
        }
        step_clock(cx, handle);
    }
    panic!("the file never finished loading");
}

/// Press a key without moving the clock, so a load in progress stays where it is.
fn press_now(cx: &mut TestAppContext, handle: AnyWindowHandle, key: &str) {
    cx.update_window(handle, |_, window, cx| window.press(key, cx))
        .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
}

#[gpui_kit::test]
fn a_small_file_is_loaded_in_one_go(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-small", 100);
    let (_handle, view) = open_with_view(cx, Some(path.clone()));
    assert!(!is_loading(cx, &view));
    assert!(view_text(cx, &view) == expected);
    cleanup(&path);
}

#[gpui_kit::test]
fn a_big_file_shows_its_beginning_first_and_the_rest_follows(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-big", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    assert!(
        is_loading(cx, &view),
        "the load continues in the background"
    );
    let partial = view_text(cx, &view);
    assert!(!partial.is_empty() && partial.len() < expected.len());
    assert!(
        expected.starts_with(&partial),
        "the beginning is already there"
    );
    assert!(partial.ends_with('\n'), "steps end on a line break");

    load_to_the_end(cx, handle, &view);
    assert!(
        view_text(cx, &view) == expected,
        "nothing lost, CRLF normalized"
    );
    cleanup(&path);
}

#[gpui_kit::test]
fn the_text_grows_step_by_step(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-grows", 60_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    let mut lengths = vec![view_text(cx, &view).len()];
    while is_loading(cx, &view) && lengths.len() < 500 {
        step_clock(cx, handle);
        lengths.push(view_text(cx, &view).len());
    }
    assert!(
        lengths.windows(2).all(|pair| pair[0] <= pair[1]),
        "never shrinks"
    );
    let mut distinct = lengths.clone();
    distinct.dedup();
    assert!(distinct.len() > 3, "arrived in several steps: {distinct:?}");
    assert_eq!(*lengths.last().unwrap(), expected.len());
    cleanup(&path);
}

#[gpui_kit::test]
fn a_file_loaded_in_steps_has_no_undo_history_and_is_clean(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-clean", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    load_to_the_end(cx, handle, &view);
    settle(cx, handle);
    // Ctrl+Z must not take a loaded step away.
    press_now(cx, handle, "secondary-z");
    assert!(view_text(cx, &view) == expected, "undo removed loaded text");
    assert!(!is_dirty(cx, handle), "appending the rest is not an edit");
    cleanup(&path);
}

#[gpui_kit::test]
fn the_editor_rejects_typing_until_the_file_is_complete(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-readonly", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    let partial = view_text(cx, &view);
    type_text(cx, handle, "XYZ");
    assert!(
        view_text(cx, &view) == partial,
        "typing is ignored while loading"
    );

    load_to_the_end(cx, handle, &view);
    type_text(cx, handle, "XYZ");
    assert_eq!(
        view_text(cx, &view).len(),
        expected.len() + 3,
        "typing works afterwards"
    );
    assert!(is_dirty(cx, handle));
    cleanup(&path);
}

#[gpui_kit::test]
fn ctrl_s_is_refused_while_the_file_is_partly_loaded(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("progressive-save", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    let original = std::fs::read(&path).unwrap();
    press_now(cx, handle, "secondary-s");
    assert!(present(cx, handle, "error-ok"), "the user is told to wait");
    assert!(!cx.did_prompt_for_new_path());
    click_settled(cx, handle, "error-ok");
    assert_eq!(std::fs::read(&path).unwrap(), original, "file untouched");

    load_to_the_end(cx, handle, &view);
    press_now(cx, handle, "secondary-s");
    assert!(!present(cx, handle, "error-ok"), "saving works once loaded");
    assert!(view_text(cx, &view) == expected);
    cleanup(&path);
}

#[gpui_kit::test]
fn save_as_is_refused_while_the_file_is_partly_loaded(cx: &mut TestAppContext) {
    let (path, _) = many_lines("progressive-save-as", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    press_now(cx, handle, "secondary-shift-s");
    assert!(present(cx, handle, "error-ok"));
    assert!(!cx.did_prompt_for_new_path(), "no picker for half a file");
    click_settled(cx, handle, "error-ok");
    load_to_the_end(cx, handle, &view);
    cleanup(&path);
}

#[gpui_kit::test]
fn time_date_is_ignored_while_loading(cx: &mut TestAppContext) {
    let (path, _) = many_lines("progressive-f5", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    let partial = view_text(cx, &view);
    press_now(cx, handle, "f5");
    assert!(view_text(cx, &view) == partial);
    load_to_the_end(cx, handle, &view);
    cleanup(&path);
}

#[gpui_kit::test]
fn new_cancels_a_load_in_progress(cx: &mut TestAppContext) {
    let (path, _) = many_lines("progressive-new", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    assert!(is_loading(cx, &view));
    dispatch(cx, handle, NewFile);
    assert!(!is_loading(cx, &view));
    assert_eq!(view_text(cx, &view), "");
    // No late step may bring the old file back.
    for _ in 0..50 {
        step_clock(cx, handle);
    }
    assert_eq!(view_text(cx, &view), "");
    assert!(!is_dirty(cx, handle));
    cleanup(&path);
}

#[gpui_kit::test]
fn opening_another_file_cancels_a_load_in_progress(cx: &mut TestAppContext) {
    let (big, _) = many_lines("progressive-first", 20_000);
    let small = temp_file("progressive-second", b"second file");
    let (handle, view) = open_with_view(cx, Some(big.clone()));
    assert!(is_loading(cx, &view));
    press_now(cx, handle, "secondary-o");
    answer_open(cx, handle, Some(small.clone()));
    for _ in 0..50 {
        step_clock(cx, handle);
    }
    assert!(!is_loading(cx, &view));
    assert_eq!(view_text(cx, &view), "second file");
    cleanup(&big);
    cleanup(&small);
}

#[gpui_kit::test]
fn opening_a_second_big_file_replaces_the_first_one_completely(cx: &mut TestAppContext) {
    let (first, _) = many_lines("progressive-a", 20_000);
    let second_text: String = (1..=15_000).map(|i| format!("second {i}\n")).collect();
    let second = temp_file("progressive-b", second_text.as_bytes());
    let (handle, view) = open_with_view(cx, Some(first.clone()));
    press_now(cx, handle, "secondary-o");
    answer_open(cx, handle, Some(second.clone()));
    load_to_the_end(cx, handle, &view);
    assert!(view_text(cx, &view) == second_text);
    cleanup(&first);
    cleanup(&second);
}

// ---- word wrap / font on a big document ------------------------------------------------

fn toggle_wrap_from_menu(cx: &mut TestAppContext, handle: AnyWindowHandle) {
    open_menu(cx, handle, "menu-format");
    choose(cx, handle, "Word Wrap");
}

#[gpui_kit::test]
fn word_wrap_on_a_big_document_re_feeds_the_text_in_steps(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("reflow-wrap", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    load_to_the_end(cx, handle, &view);

    toggle_wrap_from_menu(cx, handle);
    assert!(
        is_loading(cx, &view),
        "the text is put back in the background"
    );
    assert!(view_text(cx, &view).len() < expected.len());
    load_to_the_end(cx, handle, &view);
    assert!(
        view_text(cx, &view) == expected,
        "nothing lost by the reflow"
    );
    assert!(!is_dirty(cx, handle), "a reflow is not an edit");

    open_menu(cx, handle, "menu-format");
    assert_eq!(menu_item(cx, handle, "Word Wrap").0, Some(true));
    cleanup(&path);
}

#[gpui_kit::test]
fn a_reflow_keeps_unsaved_edits_and_the_dirty_flag(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("reflow-dirty", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    load_to_the_end(cx, handle, &view);
    type_text(cx, handle, "XYZ");
    assert!(is_dirty(cx, handle));

    toggle_wrap_from_menu(cx, handle);
    load_to_the_end(cx, handle, &view);
    assert_eq!(view_text(cx, &view).len(), expected.len() + 3);
    assert!(view_text(cx, &view).contains("XYZ"));
    assert!(is_dirty(cx, handle), "still unsaved");
    cleanup(&path);
}

#[gpui_kit::test]
fn word_wrap_is_refused_while_the_file_is_still_loading(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("reflow-refused", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    assert!(is_loading(cx, &view));
    let partial = view_text(cx, &view);
    toggle_wrap_from_menu(cx, handle);
    assert!(present(cx, handle, "error-ok"), "the user is told to wait");
    click_settled(cx, handle, "error-ok");
    assert!(
        view_text(cx, &view).len() >= partial.len(),
        "nothing was thrown away"
    );
    load_to_the_end(cx, handle, &view);
    assert!(
        view_text(cx, &view) == expected,
        "the partial text was not lost"
    );
    cleanup(&path);
}

#[gpui_kit::test]
fn word_wrap_on_a_small_document_is_immediate(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("reflow-small", 100);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    toggle_wrap_from_menu(cx, handle);
    assert!(!is_loading(cx, &view));
    assert!(view_text(cx, &view) == expected);
    cleanup(&path);
}

#[gpui_kit::test]
fn a_font_change_on_a_big_document_re_feeds_the_text_in_steps(cx: &mut TestAppContext) {
    let (path, expected) = many_lines("reflow-font", 20_000);
    let (handle, view) = open_with_view(cx, Some(path.clone()));
    load_to_the_end(cx, handle, &view);

    open_font_dialog(cx, handle);
    type_size(cx, handle, "24");
    click_settled(cx, handle, "font-ok");
    assert_eq!(font_of(cx, &view).1, Some(24.0));
    assert!(is_loading(cx, &view) || view_text(cx, &view) == expected);
    load_to_the_end(cx, handle, &view);
    assert!(
        view_text(cx, &view) == expected,
        "nothing lost by the reflow"
    );
    assert!(!is_dirty(cx, handle));
    cleanup(&path);
}
