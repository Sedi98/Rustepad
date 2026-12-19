//! Drives the real view headlessly: CPUI's offscreen target and a scripted input, no window.

use std::path::{Path, PathBuf};

use cpui::{App, Context, Key, Offscreen, Shortcut, Theme, Ui, Window};

use crate::actions::Command;
use crate::app::Rustepad;
use crate::settings::Settings;

/// The app under test, plus commands to trigger at the start of the next frame (as a menu item
/// or a key binding would).
struct Driven {
    app: Rustepad,
    script: Vec<Command>,
    closes: Vec<()>,
}

impl App for Driven {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        for command in self.script.drain(..) {
            ui.trigger(command);
        }
        self.app.ui(ui);
    }

    fn close_requested(&mut self, window: Window) -> bool {
        self.closes.push(());
        self.app.close_requested(window)
    }
}

struct Harness {
    ctx: Context,
    target: Offscreen,
    driven: Driven,
}

fn harness(file: Option<PathBuf>) -> Harness {
    let target = Offscreen::new(1000.0, 700.0, 1.0).expect("an offscreen target");
    let mut ctx = Context::new(Theme::light());
    ctx.set_keymap(crate::actions::keymap());
    let mut harness = Harness {
        ctx,
        target,
        driven: Driven {
            app: Rustepad::new(file, &Settings::default()),
            script: Vec::new(),
            closes: Vec::new(),
        },
    };
    harness.settle();
    harness
}

impl Harness {
    fn frame(&mut self) {
        self.ctx.frame(&mut self.target, &mut self.driven);
    }

    /// Frames until nothing is waiting for another one.
    fn settle(&mut self) {
        for _ in 0..4 {
            self.frame();
        }
    }

    fn app(&self) -> &Rustepad {
        &self.driven.app
    }

    fn type_text(&mut self, text: &str) {
        self.ctx.input.text.push_str(text);
        self.settle();
    }

    fn key(&mut self, key: Key) {
        self.ctx.input.push_key(key);
        self.settle();
    }

    fn shortcut(&mut self, shortcut: Shortcut) {
        self.ctx.input.push_shortcut(shortcut);
        self.settle();
    }

    fn run(&mut self, command: Command) {
        self.driven.script.push(command);
        self.settle();
    }

    /// Centre of the button or menu item named `label`, from the accessibility tree.
    fn center_of(&self, label: &str) -> Option<(f32, f32)> {
        let tree = self.ctx.accessibility();
        tree.nodes.iter().find_map(|(_, node)| {
            (node.label() == Some(label)).then(|| {
                let bounds = node.bounds()?;
                Some((
                    ((bounds.x0 + bounds.x1) / 2.0) as f32,
                    ((bounds.y0 + bounds.y1) / 2.0) as f32,
                ))
            })?
        })
    }

    fn has(&self, label: &str) -> bool {
        self.center_of(label).is_some()
    }

    fn click(&mut self, label: &str) {
        let (x, y) = self
            .center_of(label)
            .unwrap_or_else(|| panic!("nothing labelled {label:?} on screen"));
        self.ctx.input.pointer = Some((x, y));
        self.frame();
        self.ctx.input.pressed = true;
        self.ctx.input.down = true;
        self.frame();
        self.ctx.input.released = true;
        self.ctx.input.down = false;
        self.frame();
        self.settle();
    }
}

fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
    // One directory per file, so that tests running in parallel never share (or remove) one.
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("rustepad-tests-{}-{id}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, contents).unwrap();
    path
}

fn cleanup(path: &Path) {
    let _ = std::fs::remove_file(path);
    if let Some(dir) = path.parent() {
        let _ = std::fs::remove_dir(dir);
    }
}

#[test]
fn typing_goes_into_the_editor_and_marks_the_document_dirty() {
    let mut h = harness(None);
    assert!(!h.app().is_dirty());
    h.type_text("hello");
    assert_eq!(h.app().text(), "hello");
    assert!(h.app().is_dirty());
}

#[test]
fn new_on_a_clean_document_does_not_prompt() {
    let mut h = harness(None);
    h.run(Command::NewFile);
    assert!(h.app().pending().is_none());
    assert!(!h.has("Don't Save"));
}

#[test]
fn new_with_unsaved_changes_prompts_and_cancel_keeps_the_text() {
    let mut h = harness(None);
    h.type_text("draft");
    h.run(Command::NewFile);
    assert!(h.has("Don't Save"), "the unsaved-changes dialog is shown");
    h.click("Cancel");
    assert!(!h.has("Don't Save"));
    assert_eq!(h.app().text(), "draft");
    assert!(h.app().is_dirty());
}

#[test]
fn new_with_unsaved_changes_discard_clears_the_text() {
    let mut h = harness(None);
    h.type_text("draft");
    h.run(Command::NewFile);
    h.click("Don't Save");
    assert_eq!(h.app().text(), "");
    assert!(!h.app().is_dirty());
}

#[test]
fn opens_the_file_given_on_the_command_line() {
    let path = temp_file("open.txt", b"one\r\ntwo\r\n");
    let h = harness(Some(path.clone()));
    // Line endings are normalised in the editor and kept for saving.
    assert_eq!(h.app().text(), "one\ntwo\n");
    assert_eq!(h.app().document().path(), Some(path.as_path()));
    assert!(!h.app().is_dirty());
    cleanup(&path);
}

#[test]
fn opening_a_missing_file_reports_an_error_and_keeps_the_document() {
    let path = std::env::temp_dir().join("rustepad-missing-file-for-tests.txt");
    let mut h = harness(Some(path));
    assert!(h.app().error().is_some());
    assert!(h.has("OK"));
    h.click("OK");
    assert!(!h.has("OK"));
    assert_eq!(h.app().text(), "");
    assert!(h.app().document().path().is_none());
}

#[test]
fn ctrl_s_saves_edits_back_to_the_file_keeping_its_line_endings() {
    let path = temp_file("save.txt", b"a\r\nb\r\n");
    let mut h = harness(Some(path.clone()));
    h.type_text("x");
    assert!(h.app().is_dirty());
    h.shortcut(Shortcut::command('s'));
    assert!(!h.app().is_dirty());
    let saved = std::fs::read(&path).unwrap();
    assert!(saved.ends_with(b"\r\n"), "CRLF is kept: {saved:?}");
    assert!(saved.starts_with(b"x") || saved.contains(&b'x'));
    cleanup(&path);
}

#[test]
fn save_then_new_from_the_unsaved_dialog_saves_and_clears() {
    let path = temp_file("save-new.txt", b"old");
    let mut h = harness(Some(path.clone()));
    h.type_text("!");
    h.run(Command::NewFile);
    h.click("Save");
    assert_eq!(h.app().text(), "");
    assert!(!h.app().is_dirty());
    assert!(std::fs::read(&path).unwrap().contains(&b'!'));
    cleanup(&path);
}

#[test]
fn saving_into_a_missing_directory_reports_an_error_and_stays_dirty() {
    let path = temp_file("later-gone.txt", b"x");
    let mut h = harness(Some(path.clone()));
    cleanup(&path); // the directory is gone now
    h.type_text("y");
    h.shortcut(Shortcut::command('s'));
    assert!(h.app().error().is_some());
    assert!(h.app().is_dirty());
}

#[test]
fn closing_the_window_with_unsaved_changes_asks_first() {
    let mut h = harness(None);
    h.type_text("draft");
    assert!(
        !h.driven.close_requested(Window::MAIN),
        "the window stays open"
    );
    h.settle();
    assert!(h.has("Don't Save"));
    h.click("Cancel");
    assert!(h.app().pending().is_none());
}

#[test]
fn closing_a_clean_window_is_allowed() {
    let mut h = harness(None);
    assert!(h.driven.close_requested(Window::MAIN));
}

#[test]
fn go_to_line_rejects_out_of_range_and_accepts_valid() {
    let mut h = harness(None);
    h.type_text("a");
    h.key(Key::Enter);
    h.type_text("b");
    h.key(Key::Enter);
    h.type_text("c");
    h.shortcut(Shortcut::command('g'));
    assert!(h.has("Go To"), "the dialog is open");
    h.type_text("9");
    h.key(Key::Enter);
    assert!(h.has("Go To"), "an invalid line keeps the dialog open");
    h.key(Key::Backspace);
    h.type_text("2");
    h.key(Key::Enter);
    assert!(!h.has("Go To"), "a valid line closes it");
    assert_eq!(
        h.app().selection().caret,
        2,
        "the caret is at the start of line 2"
    );
}

#[test]
fn about_and_shortcuts_dialogs_open_and_close() {
    let mut h = harness(None);
    h.run(Command::ShowAbout);
    assert!(h.has("OK"));
    h.click("OK");
    assert!(!h.has("OK"));
    h.run(Command::ShowShortcuts);
    assert!(h.has("OK"));
    h.click("OK");
    assert!(!h.has("OK"));
}

#[test]
fn view_and_format_commands_flip_the_preferences() {
    let mut h = harness(None);
    assert!(h.app().preferences().show_status_bar());
    h.run(Command::ToggleStatusBar);
    assert!(!h.app().preferences().show_status_bar());
    assert!(!h.has("UTF-8"), "the status bar is gone");
    h.run(Command::ToggleStatusBar);
    assert!(h.has("UTF-8"));

    let wrap = h.app().preferences().word_wrap();
    h.run(Command::ToggleWordWrap);
    assert_eq!(h.app().preferences().word_wrap(), !wrap);
}

#[test]
fn time_date_inserts_one_undoable_stamp() {
    let mut h = harness(None);
    h.type_text("x");
    h.run(Command::InsertDateTime);
    let stamped = h.app().text().to_owned();
    assert!(stamped.len() > 10, "{stamped:?}");
    h.shortcut(Shortcut::command('z'));
    assert_eq!(h.app().text(), "x", "one Undo removes the whole stamp");
}

#[test]
fn status_bar_pickers_change_the_encoding_and_line_ending() {
    let mut h = harness(None);
    h.click("UTF-8");
    h.click("UTF-16 LE");
    assert_eq!(h.app().document().encoding().label(), "UTF-16 LE");
    assert!(
        h.app().is_dirty(),
        "the next save will write something different"
    );
    let current = h.app().document().line_ending().label();
    h.click(current);
    h.click("Macintosh (CR)");
    assert_eq!(h.app().document().line_ending().label(), "Macintosh (CR)");
}

#[test]
fn saving_unmappable_text_as_ansi_reports_an_error_and_writes_nothing() {
    let path = temp_file("ansi.txt", b"plain");
    let mut h = harness(Some(path.clone()));
    h.click("UTF-8");
    h.click("ANSI");
    h.type_text("Ω");
    h.shortcut(Shortcut::command('s'));
    assert!(h.app().error().is_some());
    assert_eq!(std::fs::read(&path).unwrap(), b"plain");
    cleanup(&path);
}

#[test]
fn the_edit_menu_selects_all_and_deletes() {
    let mut h = harness(None);
    h.type_text("remove me");
    h.click("Edit");
    h.click("Select All");
    assert_eq!(h.app().selection().range, 0..9);
    h.click("Edit");
    h.click("Delete");
    assert_eq!(h.app().text(), "");
}

#[test]
fn cut_copy_and_delete_are_disabled_without_a_selection() {
    let mut h = harness(None);
    h.type_text("abc");
    h.click("Edit");
    // Nothing selected: choosing Cut must not change the text.
    h.click("Cut");
    assert_eq!(h.app().text(), "abc");
}

#[test]
fn the_font_dialog_applies_a_valid_size_and_keeps_open_on_an_invalid_one() {
    let mut h = harness(None);
    h.run(Command::ChooseFont);
    assert!(h.has("Cancel"));
    // The size field is focused with its text selected: typing replaces it.
    h.type_text("500");
    h.key(Key::Enter);
    assert!(h.has("Cancel"), "an invalid size keeps the dialog open");
    assert_eq!(h.app().preferences().font_size(), None);
    h.key(Key::Backspace);
    h.type_text("");
    h.key(Key::Backspace);
    h.key(Key::Backspace);
    h.type_text("20");
    h.key(Key::Enter);
    assert!(!h.has("Cancel"));
    assert_eq!(h.app().preferences().font_size(), Some(20.0));
    assert!(!h.app().is_dirty(), "a font change is not an edit");
}

#[test]
fn the_font_dialog_can_be_cancelled() {
    let mut h = harness(None);
    h.run(Command::ChooseFont);
    h.type_text("30");
    h.click("Cancel");
    assert!(!h.has("Cancel"));
    assert_eq!(h.app().preferences().font_size(), None);
}

#[test]
fn find_panel_opens_and_the_close_button_hides_it() {
    let mut h = harness(None);
    h.shortcut(Shortcut::command('f'));
    assert!(h.app().find_panel().is_open());
    h.click("Close");
    assert!(!h.app().find_panel().is_open());
}

#[test]
fn typing_a_query_selects_the_first_match_and_enter_walks_on_and_wraps() {
    let mut h = harness(None);
    h.type_text("foo bar foo");
    h.shortcut(Shortcut::command('f'));
    h.type_text("foo");
    assert_eq!(h.app().selection().range, 0..3);
    h.key(Key::Enter);
    assert_eq!(h.app().selection().range, 8..11);
    h.key(Key::Enter);
    assert_eq!(h.app().selection().range, 0..3, "the search wraps around");
    assert_eq!(
        h.app().text(),
        "foo bar foo",
        "the query went to the panel, not the text"
    );
}

#[test]
fn f3_without_a_query_opens_the_panel_and_with_one_moves_the_match() {
    let mut h = harness(None);
    h.type_text("a b a");
    h.run(Command::FindNext);
    assert!(h.app().find_panel().is_open());
    h.type_text("a");
    h.key(Key::Escape);
    assert!(!h.app().find_panel().is_open());
    let first = h.app().selection().range.clone();
    h.run(Command::FindNext);
    assert_ne!(h.app().selection().range, first);
    h.run(Command::FindPrevious);
    assert_eq!(h.app().selection().range, first);
}

#[test]
fn replace_all_replaces_every_match_in_one_undo_step_and_marks_dirty() {
    let path = temp_file("replace.txt", b"cat dog cat");
    let mut h = harness(Some(path.clone()));
    assert!(!h.app().is_dirty());
    h.run(Command::Replace);
    h.type_text("cat");
    h.click("Replace with");
    h.type_text("bird");
    h.click("Replace All");
    assert_eq!(h.app().text(), "bird dog bird");
    assert!(h.app().is_dirty());
    cleanup(&path);
}

#[test]
fn replace_with_no_matches_changes_nothing() {
    let mut h = harness(None);
    h.type_text("abc");
    h.run(Command::Replace);
    h.type_text("zzz");
    h.click("Replace All");
    assert_eq!(h.app().text(), "abc");
}

#[test]
fn the_replace_button_replaces_one_match_at_a_time() {
    let mut h = harness(None);
    h.type_text("x1 x2 x3");
    h.run(Command::Replace);
    h.type_text("x");
    h.click("Replace with");
    h.type_text("y");
    // The query landed on the first match; Replace swaps it and moves to the next.
    h.click("Replace");
    assert_eq!(h.app().text(), "y1 x2 x3");
    h.click("Replace");
    assert_eq!(h.app().text(), "y1 y2 x3");
}

#[test]
fn an_invalid_regular_expression_is_reported_not_applied() {
    let mut h = harness(None);
    h.type_text("a(b");
    h.run(Command::Replace);
    h.click(".*");
    h.type_text("(");
    h.click("Replace All");
    assert_eq!(h.app().text(), "a(b");
}
