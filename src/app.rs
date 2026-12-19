use std::ops::Range;
use std::path::{Path, PathBuf};

use cpui::{App, FileDialog, FileDialogOutcome, Key, Response, Ui, Window};

use crate::actions::Command;
use crate::document::Document;
use crate::encoding::{self, FileEncoding};
use crate::find_panel::{FindPanel, PanelEvent};
use crate::font_dialog::FontDialog;
use crate::goto_dialog::GoToDialog;
use crate::i18n::{t, tf};
use crate::line_ending::{self, LineEnding};
use crate::menu_bar::{self, EditOp, MenuState};
use crate::preferences::{DEFAULT_FONT_SIZE, Preferences};
use crate::settings::{self, Settings, WindowGeometry};
use crate::status_bar::{self, CaretPosition};
use crate::{about, datetime, goto, shortcuts, window_geometry};

const UNSAVED_DIALOG: &str = "unsaved";
const ERROR_DIALOG: &str = "error";
const OPEN_PICKER: &str = "open";
const SAVE_PICKER: &str = "save-as";

/// What to do once unsaved changes have been dealt with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pending {
    New,
    Open,
    Exit,
}

/// The editor's caret and selection as of the last frame, in bytes of the text.
#[derive(Debug, Clone, Default)]
pub(crate) struct Selection {
    pub caret: usize,
    pub range: Range<usize>,
}

/// Root of the application: owns the text, the document metadata and every dialog's state.
pub struct Rustepad {
    text: String,
    document: Document,
    preferences: Preferences,
    /// The font family the editor was started with; CPUI loads fonts when the window opens, so
    /// another family applies from the next start.
    applied_family: Option<String>,
    geometry: Option<WindowGeometry>,
    selection: Selection,
    /// Waiting in the "Save changes?" dialog.
    pending: Option<Pending>,
    /// Run once the picker and the write of a Save As have succeeded.
    after_save: Option<Pending>,
    error: Option<(String, String)>,
    goto: GoToDialog,
    font: FontDialog,
    find: FindPanel,
    /// The window's close button was pressed with unsaved changes.
    close_asked: bool,
    /// Put the caret here (in the next frame's editor) after text was replaced from outside.
    pending_selection: Option<Range<usize>>,
    initial_file: Option<PathBuf>,
    placed: bool,
}

impl Rustepad {
    pub fn new(initial_file: Option<PathBuf>, settings: &Settings) -> Self {
        let preferences = settings.preferences().clone();
        Self {
            text: String::new(),
            document: Document::default(),
            applied_family: preferences.font_family().map(str::to_owned),
            preferences,
            geometry: settings.window(),
            selection: Selection::default(),
            pending: None,
            after_save: None,
            error: None,
            goto: GoToDialog::default(),
            font: FontDialog::default(),
            find: FindPanel::default(),
            close_asked: false,
            pending_selection: None,
            initial_file,
            placed: false,
        }
    }

    // ---- unsaved-changes flow -------------------------------------------------------------

    /// Run `action` now, or after asking what to do with unsaved changes.
    fn request(&mut self, ui: &mut Ui<'_>, action: Pending) {
        if self.document.is_dirty() {
            self.pending = Some(action);
            ui.open_dialog(UNSAVED_DIALOG);
        } else {
            self.perform(ui, action);
        }
    }

    fn perform(&mut self, ui: &mut Ui<'_>, action: Pending) {
        match action {
            Pending::New => self.new_document(),
            Pending::Open => ui.show_file_dialog(OPEN_PICKER, FileDialog::open_file()),
            Pending::Exit => {
                self.persist_settings();
                ui.quit();
            }
        }
    }

    fn unsaved_dialog(&mut self, ui: &mut Ui<'_>) -> bool {
        #[derive(PartialEq)]
        enum Choice {
            Cancel,
            Discard,
            Save,
        }
        let name = self.document.display_name();
        let choice = ui
            .dialog(UNSAVED_DIALOG)
            .title(tf("unsaved.title", &[("name", &name)]))
            .children(|ui| {
                ui.text(t("unsaved.message"));
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.spacer();
                    let mut choice = None;
                    if ui.button(t("common.cancel")).clicked() {
                        choice = Some(Choice::Cancel);
                    }
                    if ui.button(t("unsaved.discard")).clicked() {
                        choice = Some(Choice::Discard);
                    }
                    if ui.button(t("file.save")).primary().clicked() {
                        choice = Some(Choice::Save);
                    }
                    choice
                })
            })
            .flatten();
        if ui.dialog_dismissed(UNSAVED_DIALOG) {
            self.pending = None;
        }
        let Some(choice) = choice else { return false };
        ui.close_dialog(UNSAVED_DIALOG);
        if let Some(action) = self.pending.take() {
            match choice {
                Choice::Cancel => {}
                Choice::Discard => self.perform(ui, action),
                Choice::Save => self.save(ui, Some(action)),
            }
        }
        true
    }

    fn show_error(&mut self, ui: &mut Ui<'_>, title: String, message: String) {
        self.error = Some((title, message));
        ui.open_dialog(ERROR_DIALOG);
    }

    fn error_dialog(&mut self, ui: &mut Ui<'_>) {
        let Some((title, message)) = self.error.clone() else {
            return;
        };
        let closed = ui
            .dialog(ERROR_DIALOG)
            .title(title)
            .children(|ui| {
                ui.text(message);
                ui.row().w_fill().children(|ui| {
                    ui.spacer();
                    ui.button(t("common.ok")).primary().clicked()
                })
            })
            .unwrap_or(false);
        if closed {
            ui.close_dialog(ERROR_DIALOG);
        }
    }

    // ---- New / Open -----------------------------------------------------------------------

    fn new_document(&mut self) {
        self.text.clear();
        self.document.reset();
        self.pending_selection = Some(0..0);
    }

    fn open_path(&mut self, ui: &mut Ui<'_>, path: PathBuf) {
        match std::fs::read(&path) {
            Ok(bytes) => self.load(path, bytes),
            Err(error) => self.show_error(
                ui,
                tf("error.open_title", &[("name", &file_name(&path))]),
                error.to_string(),
            ),
        }
    }

    fn load(&mut self, path: PathBuf, bytes: Vec<u8>) {
        let (text, file_encoding) = encoding::decode_owned(bytes);
        let ending = line_ending::detect(&text);
        // Replacing the text here is neither an edit (the document stays clean) nor undoable.
        self.text = line_ending::normalize_owned(text);
        self.document.loaded(path, file_encoding, ending);
        self.pending_selection = Some(0..0);
    }

    // ---- Format / View --------------------------------------------------------------------

    fn toggle_word_wrap(&mut self) {
        self.preferences.toggle_word_wrap();
        self.persist_settings();
    }

    fn toggle_status_bar(&mut self) {
        self.preferences.toggle_status_bar();
        self.persist_settings();
    }

    /// Save preferences and the window geometry. The file is tiny, so this is written
    /// synchronously, which also guarantees it is on disk before the app quits. A failure is
    /// reported on stderr and never interrupts editing.
    fn persist_settings(&self) {
        // UI tests must not touch the real user config directory.
        if cfg!(test) {
            return;
        }
        let Some(path) = settings::default_path() else {
            return;
        };
        let settings = Settings::new(self.preferences.clone(), self.geometry);
        if let Err(error) = settings::save_to(&path, &settings) {
            eprintln!(
                "rustepad: cannot save settings to {}: {error}",
                path.display()
            );
        }
    }

    fn font_dialog(&mut self, ui: &mut Ui<'_>) -> bool {
        let Some(choice) = self.font.show(ui) else {
            return false;
        };
        self.preferences.set_font(choice.family, choice.size);
        self.persist_settings();
        true
    }

    fn set_encoding(&mut self, encoding: FileEncoding) {
        self.document.set_encoding(encoding);
    }

    fn set_line_ending(&mut self, line_ending: LineEnding) {
        self.document.set_line_ending(line_ending);
    }

    // ---- Save -----------------------------------------------------------------------------

    /// Save to the current path, or ask for one. `then` runs only after a successful save.
    fn save(&mut self, ui: &mut Ui<'_>, then: Option<Pending>) {
        match self.document.path().map(Path::to_path_buf) {
            Some(path) => self.write_to(ui, path, then),
            None => self.save_as(ui, then),
        }
    }

    fn save_as(&mut self, ui: &mut Ui<'_>, then: Option<Pending>) {
        let directory = self
            .document
            .path()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let suggested = match self.document.path() {
            Some(_) => self.document.display_name(),
            None => format!("{}.txt", self.document.display_name()),
        };
        self.after_save = then;
        ui.show_file_dialog(
            SAVE_PICKER,
            FileDialog::save_file()
                .directory(directory)
                .file_name(suggested),
        );
    }

    fn write_to(&mut self, ui: &mut Ui<'_>, path: PathBuf, then: Option<Pending>) {
        let revision = self.document.revision();
        // The editor may hold CRLF pasted from the clipboard, so normalize before applying
        // the document's own line-ending style.
        let text = line_ending::apply(
            &line_ending::normalize(&self.text),
            self.document.line_ending(),
        );
        let bytes = match encoding::encode(&text, self.document.encoding()) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.show_error(
                    ui,
                    tf("error.save_title", &[("name", &file_name(&path))]),
                    format!("{error} ({}).", self.document.encoding().label()),
                );
                return;
            }
        };
        match std::fs::write(&path, bytes) {
            Ok(()) => {
                self.document.mark_saved(path, revision);
                if let Some(action) = then {
                    self.perform(ui, action);
                }
            }
            Err(error) => self.show_error(
                ui,
                tf("error.save_title", &[("name", &file_name(&path))]),
                error.to_string(),
            ),
        }
    }

    // ---- Find -----------------------------------------------------------------------------

    /// F3 / Shift+F3. Without a previous search it opens the Find panel, as Notepad does.
    /// Unlike classic Notepad, the search wraps around at the ends.
    fn find_step(&mut self, ui: &mut Ui<'_>, input: &Response, forward: bool) {
        if !self.find.has_query() {
            self.open_find(false);
            return;
        }
        let Selection { range, .. } = self.selection.clone();
        let found = match self.find.matcher() {
            Ok(Some(matcher)) if forward => matcher.find_from(&self.text, range.end),
            Ok(Some(matcher)) => matcher.find_before(&self.text, range.start),
            _ => None,
        };
        if let Some(range) = found {
            self.select(ui, input, range);
        }
    }

    fn open_find(&mut self, replace: bool) {
        let range = self.selection.range.clone();
        let selected = self.text.get(range);
        self.find.open(replace, selected);
    }

    fn select(&mut self, ui: &mut Ui<'_>, input: &Response, range: Range<usize>) {
        ui.select_text(input, range.clone());
        self.selection = Selection {
            caret: range.end,
            range,
        };
    }

    /// Replace the match that is selected (or move to the next one if none is selected).
    fn replace_current(&mut self, ui: &mut Ui<'_>, input: &Response) {
        let range = self.selection.range.clone();
        let replacement = self.find.replacement().to_owned();
        let current = match self.find.matcher() {
            Ok(Some(matcher)) => matcher
                .find_from(&self.text, range.start)
                .filter(|found| *found == range)
                .map(|found| matcher.replacement_for(&self.text, &found, &replacement)),
            _ => None,
        };
        match current {
            Some(new_text) => {
                let end = range.start + new_text.len();
                let text_after = splice(&self.text, &range, &new_text);
                ui.replace_text(input, range, &new_text);
                self.document.note_edit();
                self.selection = Selection {
                    caret: end,
                    range: end..end,
                };
                // Move on to the next match, as the replaced one is gone.
                if let Ok(Some(matcher)) = self.find.matcher()
                    && let Some(next) = matcher.find_from(&text_after, end)
                {
                    ui.select_text(input, next);
                }
            }
            None => self.find_step(ui, input, true),
        }
    }

    fn replace_all(&mut self, ui: &mut Ui<'_>, input: &Response) {
        let replacement = self.find.replacement().to_owned();
        let replaced = match self.find.matcher() {
            Ok(Some(matcher)) => Some(matcher.replace_all(&self.text, &replacement)),
            _ => None,
        };
        let Some((new_text, count)) = replaced else {
            return;
        };
        if count == 0 {
            return;
        }
        let keep = self.selection.caret.min(new_text.len());
        let keep = floor_boundary(&new_text, keep);
        ui.replace_text(input, 0..self.text.len(), &new_text);
        ui.select_text(input, keep..keep);
        self.document.note_edit();
    }

    fn handle_find(&mut self, ui: &mut Ui<'_>, input: &Response, events: Vec<PanelEvent>) {
        for event in events {
            match event {
                PanelEvent::Next => self.find_step(ui, input, true),
                PanelEvent::Previous => self.find_step(ui, input, false),
                PanelEvent::Refresh => {
                    // Incremental search: land on the first match at or after the selection.
                    let from = self.selection.range.start;
                    let found = match self.find.matcher() {
                        Ok(Some(matcher)) => matcher.find_from(&self.text, from),
                        _ => None,
                    };
                    if let Some(range) = found {
                        self.select(ui, input, range);
                    }
                }
                PanelEvent::Replace => self.replace_current(ui, input),
                PanelEvent::ReplaceAll => self.replace_all(ui, input),
                PanelEvent::Close => {
                    self.find.close();
                    ui.focus(input);
                }
            }
        }
    }

    // ---- Edit menu ------------------------------------------------------------------------

    fn edit(&mut self, ui: &mut Ui<'_>, input: &Response, op: EditOp) {
        let range = self.selection.range.clone();
        match op {
            EditOp::Copy => {
                if let Some(selected) = self.text.get(range) {
                    ui.copy_text(selected);
                }
            }
            EditOp::Cut => {
                if let Some(selected) = self.text.get(range.clone()) {
                    ui.copy_text(selected);
                    ui.replace_text(input, range, "");
                    self.document.note_edit();
                }
            }
            EditOp::Delete => {
                ui.replace_text(input, range, "");
                self.document.note_edit();
            }
            EditOp::Paste => {
                if let Some(clip) = ui.clipboard_text() {
                    ui.replace_text(input, range, &line_ending::normalize(&clip));
                    self.document.note_edit();
                }
            }
            EditOp::SelectAll => ui.select_text(input, 0..self.text.len()),
        }
        ui.focus(input);
    }

    // ---- Commands -------------------------------------------------------------------------

    /// Runs the commands asked for this frame (keys and menus); whether there were any.
    fn commands(&mut self, ui: &mut Ui<'_>, input: &Response) -> bool {
        let mut acted = false;
        if ui.action(Command::NewFile) {
            acted = true;
            self.request(ui, Pending::New);
        }
        if ui.action(Command::OpenFile) {
            acted = true;
            self.request(ui, Pending::Open);
        }
        if ui.action(Command::SaveFile) {
            acted = true;
            self.save(ui, None);
        }
        if ui.action(Command::SaveFileAs) {
            acted = true;
            self.save_as(ui, None);
        }
        if ui.action(Command::ExitApp) {
            acted = true;
            self.request(ui, Pending::Exit);
        }
        if ui.action(Command::InsertDateTime) {
            acted = true;
            // One atomic insert, so a single Undo removes the whole stamp.
            let range = self.selection.range.clone();
            ui.replace_text(input, range, &datetime::stamp_now());
            self.document.note_edit();
            ui.focus(input);
        }
        if ui.action(Command::Find) {
            acted = true;
            self.open_find(false);
        }
        if ui.action(Command::Replace) {
            acted = true;
            self.open_find(true);
        }
        if ui.action(Command::FindNext) {
            acted = true;
            self.find_step(ui, input, true);
        }
        if ui.action(Command::FindPrevious) {
            acted = true;
            self.find_step(ui, input, false);
        }
        if ui.action(Command::GoToLine) {
            acted = true;
            let (line, _) = goto::line_column(&self.text, self.selection.caret);
            self.goto.open(ui, line);
        }
        if ui.action(Command::ToggleWordWrap) {
            acted = true;
            self.toggle_word_wrap();
        }
        if ui.action(Command::ToggleStatusBar) {
            acted = true;
            self.toggle_status_bar();
        }
        if ui.action(Command::ChooseFont) {
            acted = true;
            self.font.open(
                ui,
                self.preferences.font_family(),
                self.preferences.font_size(),
                self.applied_family.as_deref(),
            );
        }
        if ui.action(Command::ShowShortcuts) {
            acted = true;
            ui.open_dialog(shortcuts::DIALOG);
        }
        if ui.action(Command::ShowAbout) {
            acted = true;
            ui.open_dialog(about::DIALOG);
        }
        acted
    }

    /// Results of the file pickers, which arrive in the frame they close.
    fn pickers(&mut self, ui: &mut Ui<'_>) -> bool {
        let mut acted = false;
        if let Some(outcome) = ui.file_dialog_outcome(OPEN_PICKER) {
            acted = true;
            match outcome {
                FileDialogOutcome::Chosen(paths) => {
                    if let Some(path) = paths.first().cloned() {
                        self.open_path(ui, path);
                    }
                }
                FileDialogOutcome::Unavailable => self.show_error(
                    ui,
                    t("error.no_dialog_open_title").to_owned(),
                    t("error.no_dialog").to_owned(),
                ),
                _ => {}
            }
        }
        if let Some(outcome) = ui.file_dialog_outcome(SAVE_PICKER) {
            acted = true;
            let then = self.after_save.take();
            match outcome {
                FileDialogOutcome::Chosen(paths) => {
                    if let Some(path) = paths.first().cloned() {
                        self.write_to(ui, path, then);
                    }
                }
                FileDialogOutcome::Unavailable => self.show_error(
                    ui,
                    t("error.no_dialog_save_title").to_owned(),
                    t("error.no_dialog").to_owned(),
                ),
                _ => {}
            }
        }
        acted
    }

    /// Frame bookkeeping before anything is declared.
    fn begin_frame(&mut self, ui: &mut Ui<'_>) {
        ui.set_title(self.document.window_title());
        if !self.placed {
            self.placed = true;
            // A window restored on a screen that is no longer connected would be out of reach.
            let screens = window_geometry::screens(ui);
            if let Some(saved) = self.geometry
                && !screens.is_empty()
                && !saved.is_reachable_on(&screens)
            {
                ui.set_window_position(64, 64);
            }
            if let Some(path) = self.initial_file.take() {
                self.open_path(ui, path);
            }
        }
        if self.close_asked {
            self.close_asked = false;
            self.request(ui, Pending::Exit);
        }
    }

    fn show_editor(&mut self, ui: &mut Ui<'_>) -> Response {
        let theme = ui.theme();
        let revision = self.document.revision();
        let current = self.selection.range.clone();
        let matches: Vec<Range<usize>> = self.find.matches(&self.text, revision).to_vec();
        let wrap = self.preferences.word_wrap();
        let monospaced = self.preferences.font_family().is_some();
        let found = theme.warning.alpha(0.35);
        let chosen = theme.accent.alpha(0.45);
        let text = &mut self.text;
        let editor = move |ui: &mut Ui<'_>| {
            let mut editor = ui
                .textarea(text)
                .unframed()
                .h_fill()
                .autofocus()
                .aria_label(t("editor.aria"));
            if monospaced {
                editor = editor.mono();
            }
            if !wrap {
                editor = editor.no_wrap();
            }
            for range in matches {
                let color = if range == current { chosen } else { found };
                editor = editor.highlight(range, color);
            }
            editor.response()
        };
        // The size applies to the editor only; the menus keep the interface's size.
        let size = Some(self.preferences.font_size().unwrap_or(DEFAULT_FONT_SIZE));
        ui.column().fill().px(6).py(2).children(|ui| match size {
            Some(size) => ui.with_theme(theme.with_font_size(size), editor),
            None => editor(ui),
        })
    }

    fn counter(&mut self) -> (String, Option<String>) {
        if !self.find.is_open() {
            return (String::new(), None);
        }
        if let Err(message) = self.find.matcher() {
            return (String::new(), Some(message.to_owned()));
        }
        if !self.find.has_query() {
            return (String::new(), None);
        }
        let revision = self.document.revision();
        let start = self.selection.range.start;
        let matches = self.find.matches(&self.text, revision);
        let text = match matches.binary_search_by_key(&start, |m| m.start) {
            _ if matches.is_empty() => t("find.no_results").to_owned(),
            Ok(index) if matches[index] == self.selection.range => tf(
                "find.n_of_m",
                &[
                    ("index", &(index + 1)),
                    ("total", &matches.len()),
                    ("more", &plus(matches.len())),
                ],
            ),
            _ => tf(
                "find.n_found",
                &[("total", &matches.len()), ("more", &plus(matches.len()))],
            ),
        };
        (text, None)
    }
}

fn plus(count: usize) -> &'static str {
    if count >= crate::find_panel::MAX_MATCHES {
        "+"
    } else {
        ""
    }
}

/// What `text` looks like with `range` replaced by `with`.
fn splice(text: &str, range: &Range<usize>, with: &str) -> String {
    let mut copy = text.to_owned();
    copy.replace_range(range.clone(), with);
    copy
}

fn floor_boundary(text: &str, mut at: usize) -> usize {
    at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl App for Rustepad {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.begin_frame(ui);
        if let Some(geometry) = window_geometry::capture(ui) {
            self.geometry = Some(geometry);
        }

        let menu = MenuState {
            word_wrap: self.preferences.word_wrap(),
            status_bar: self.preferences.show_status_bar(),
            has_selection: !self.selection.range.is_empty(),
        };
        let (counter, invalid) = self.counter();
        let mut edit_op = None;
        let mut find_events = Vec::new();
        let mut format_change = None;
        let mut input = None;
        ui.column().fill().children(|ui| {
            edit_op = menu_bar::show(ui, &menu);
            ui.separator();
            // Keyed, because widgets are identified by their position: the panel appearing
            // must not give the editor another identity (it would take the focus as new).
            find_events = ui.key("find-panel", |ui| {
                self.find.show(ui, &counter, invalid.as_deref())
            });
            input = Some(ui.key("editor", |ui| self.show_editor(ui)));
            if self.preferences.show_status_bar() {
                let (line, column) = goto::line_column(&self.text, self.selection.caret);
                format_change = status_bar::show(
                    ui,
                    CaretPosition { line, column },
                    self.document.encoding(),
                    self.document.line_ending(),
                );
            }
        });
        let input = input.expect("the editor is always declared");

        if let Some(selection) = ui.text_selection(&input) {
            self.selection = Selection {
                caret: selection.caret,
                range: selection.range(),
            };
        }
        if input.changed() {
            self.document.note_edit();
        }
        if let Some(range) = self.pending_selection.take() {
            ui.select_text(&input, range.clone());
            self.selection = Selection {
                caret: range.end,
                range,
            };
        }

        // Whatever changes state after the interface was declared needs one more frame to show.
        let mut acted = false;
        match format_change {
            Some(status_bar::Change::Encoding(encoding)) => self.set_encoding(encoding),
            Some(status_bar::Change::LineEnding(ending)) => self.set_line_ending(ending),
            None => {}
        }
        if format_change.is_some() {
            acted = true;
            ui.focus(&input);
        }
        if let Some(op) = edit_op {
            self.edit(ui, &input, op);
            acted = true;
        }
        acted |= !find_events.is_empty();
        self.handle_find(ui, &input, find_events);
        if self.find.is_open() && ui.key_pressed(Key::Escape) {
            self.find.close();
            ui.focus(&input);
            acted = true;
        }
        acted |= self.commands(ui, &input);
        acted |= self.pickers(ui);

        acted |= self.unsaved_dialog(ui);
        self.error_dialog(ui);
        about::show(ui);
        shortcuts::show(ui);
        acted |= self.font_dialog(ui);
        let total = goto::line_count(&self.text);
        if let Some(line) = self.goto.show(ui, total) {
            let at = goto::line_start(&self.text, line);
            self.select(ui, &input, at..at);
            ui.focus(&input);
            acted = true;
        }
        if acted {
            ui.request_repaint();
        }
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        if self.document.is_dirty() {
            self.close_asked = true;
            false
        } else {
            self.persist_settings();
            true
        }
    }
}

#[cfg(test)]
impl Rustepad {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.document.is_dirty()
    }

    pub(crate) fn document(&self) -> &Document {
        &self.document
    }

    pub(crate) fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub(crate) fn pending(&self) -> Option<Pending> {
        self.pending
    }

    pub(crate) fn error(&self) -> Option<&(String, String)> {
        self.error.as_ref()
    }

    pub(crate) fn selection(&self) -> &Selection {
        &self.selection
    }

    pub(crate) fn find_panel(&self) -> &FindPanel {
        &self.find
    }
}
