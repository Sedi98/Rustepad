use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::*;

use crate::actions::{
    ChooseFont, ExitApp, FindNext, FindPrevious, GoToLine, InsertDateTime, NewFile, OpenFile,
    SaveFile, SaveFileAs, ShowAbout, ToggleStatusBar, ToggleWordWrap,
};
use crate::chunked_load;
use crate::document::Document;
use crate::encoding::FileEncoding;
use crate::line_ending::LineEnding;
use crate::preferences::Preferences;
use crate::settings::{self, Settings};
use crate::status_bar::CaretPosition;
use crate::{
    about, datetime, encoding, font_dialog, goto_dialog, line_ending, menu_bar, status_bar,
    window_geometry,
};

/// What to do once unsaved changes have been dealt with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pending {
    New,
    Open,
    Exit,
}

/// A big document that is still being appended to the editor, step by step.
struct Loading {
    loaded: usize,
    total: usize,
    /// Selection to put back when the text is complete (set when a reflow re-feeds the text).
    restore: Option<std::ops::Range<usize>>,
}

/// What one step of a progressive load did.
enum Step {
    Cancelled,
    Appended { end: usize, took: Duration },
    Done,
}

/// Root view of a Rustepad window: owns the document metadata and the editor state handle.
pub struct RustepadView {
    document: Document,
    preferences: Preferences,
    editor: Entity<TextareaState>,
    _editor_subscription: Subscription,
    /// Re-renders the status bar when the caret moves.
    _caret_observer: Subscription,
    /// Set while the rest of a big file is still being appended; the editor is read-only then.
    loading: Option<Loading>,
    /// Bumped whenever a load starts or is cancelled, so a running one knows it is stale.
    load_generation: u64,
}

impl RustepadView {
    pub fn new(
        initial_file: Option<PathBuf>,
        settings: Settings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let preferences = settings.preferences().clone();
        let editor = cx.new(|cx| {
            TextareaState::new(window, cx)
                .soft_wrap(preferences.word_wrap())
                .searchable(true)
        });
        let caret_observer = cx.observe(&editor, |_, _, cx| cx.notify());
        let subscription = cx.subscribe_in(
            &editor,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| {
                // Appending the rest of a big file is not an edit of the document.
                if matches!(event, InputEvent::Change) && this.loading.is_none() {
                    let was_dirty = this.document.is_dirty();
                    this.document.note_edit();
                    if !was_dirty {
                        this.sync_title(window);
                        cx.notify();
                    }
                }
            },
        );

        let view = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            view.update(cx, |this, cx| this.should_close(window, cx))
                .unwrap_or(true)
        });

        let mut this = Self {
            document: Document::default(),
            preferences,
            editor,
            _editor_subscription: subscription,
            _caret_observer: caret_observer,
            loading: None,
            load_generation: 0,
        };
        this.sync_title(window);
        this.focus_editor(window, cx);
        if let Some(path) = initial_file {
            this.open_path(path, window, cx);
        }
        this
    }

    fn sync_title(&self, window: &mut Window) {
        window.set_window_title(&self.document.window_title());
    }

    fn focus_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| state.focus(window, cx));
    }

    // ---- unsaved-changes flow -------------------------------------------------------------

    /// Run `action` now, or after asking what to do with unsaved changes.
    fn request(&mut self, action: Pending, window: &mut Window, cx: &mut Context<Self>) {
        if self.document.is_dirty() {
            self.prompt_unsaved(action, window, cx);
        } else {
            self.perform(action, window, cx);
        }
    }

    fn perform(&mut self, action: Pending, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Pending::New => self.new_document(window, cx),
            Pending::Open => self.pick_and_open(window, cx),
            Pending::Exit => {
                self.persist_settings(window);
                cx.quit()
            }
        }
    }

    /// Called by the window's close button. Returns whether the window may close now.
    fn should_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.document.is_dirty() {
            self.prompt_unsaved(Pending::Exit, window, cx);
            false
        } else {
            self.persist_settings(window);
            true
        }
    }

    fn prompt_unsaved(&mut self, action: Pending, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let name = self.document.display_name();
        window.open_dialog(cx, move |dialog, _, _| {
            let view = view.clone();
            dialog
                .title(format!("Save changes to \"{name}\"?"))
                .child("Your changes will be lost if you don't save them.")
                .footer({
                    let save_view = view.clone();
                    let discard_view = view.clone();
                    DialogFooter::new()
                        .child(
                            Button::new("unsaved-cancel")
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(Button::new("unsaved-discard").label("Don't Save").on_click(
                            move |_, window, cx| {
                                window.close_dialog(cx);
                                discard_view.update(cx, |this, cx| {
                                    this.perform(action, window, cx);
                                });
                            },
                        ))
                        .child(
                            Button::new("unsaved-save")
                                .primary()
                                .label("Save")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    save_view.update(cx, |this, cx| {
                                        this.save(Some(action), window, cx);
                                    });
                                }),
                        )
                })
        });
    }

    fn show_error(&self, title: String, message: String, window: &mut Window, cx: &mut App) {
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.title(title.clone()).child(message.clone()).footer(
                DialogFooter::new().child(
                    Button::new("error-ok")
                        .primary()
                        .label("OK")
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ),
            )
        });
    }

    // ---- New / Open -----------------------------------------------------------------------

    fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_loading(cx);
        self.editor
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.document.reset();
        self.sync_title(window);
        self.focus_editor(window, cx);
        cx.notify();
    }

    fn pick_and_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update_in(cx, |this, window, cx| this.open_path(path, window, cx))
                .ok();
        })
        .detach();
    }

    fn open_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            let read = cx
                .background_spawn({
                    let path = path.clone();
                    async move { std::fs::read(&path) }
                })
                .await;
            this.update_in(cx, |this, window, cx| match read {
                Ok(bytes) => this.load(path, bytes, window, cx),
                Err(error) => this.show_error(
                    format!("Can't open \"{}\"", file_name(&path)),
                    error.to_string(),
                    window,
                    cx,
                ),
            })
            .ok();
        })
        .detach();
    }

    fn load(&mut self, path: PathBuf, bytes: Vec<u8>, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_loading(cx);
        let (text, file_encoding) = encoding::decode_owned(bytes);
        let ending = line_ending::detect(&text);
        let text = line_ending::normalize_owned(text);

        if chunked_load::count_lines(&text) < chunked_load::MIN_LINES_FOR_PROGRESSIVE {
            // `set_value` emits no change event and clears undo history, so the loaded text
            // is neither dirty nor undoable.
            self.editor
                .update(cx, |state, cx| state.set_value(text, window, cx));
            self.document.loaded(path, file_encoding, ending);
            self.sync_title(window);
            self.focus_editor(window, cx);
            cx.notify();
            return;
        }

        // A big file: the first lines now, the rest in short steps (see `chunked_load`). The
        // editor is read-only meanwhile, so nothing can be typed into, or saved from, half a file.
        let first_end = chunked_load::step_end(&text, 0, chunked_load::FIRST_STEP_LINES);
        let started = Instant::now();
        self.editor.update(cx, |state, cx| {
            state.set_readonly(true, cx);
            state.set_value(text[..first_end].to_owned(), window, cx);
        });
        let lines =
            chunked_load::next_step_lines(chunked_load::FIRST_STEP_LINES, started.elapsed());
        self.document.loaded(path, file_encoding, ending);
        self.sync_title(window);
        self.focus_editor(window, cx);
        self.loading = Some(Loading {
            loaded: first_end,
            total: text.len(),
            restore: None,
        });
        cx.notify();
        self.append_rest(text, first_end, lines, false, window, cx);
    }

    /// Append `text[position..]` to the editor in steps of about `lines` lines, adapting the size
    /// so that a step blocks the window for ~20 ms, until done or until the load is cancelled.
    fn append_rest(
        &mut self,
        text: String,
        mut position: usize,
        mut lines: usize,
        wait_for_frame: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let generation = self.load_generation;
        // Set once the window has drawn a frame; see `reflow`.
        let drawn = std::rc::Rc::new(std::cell::Cell::new(!wait_for_frame));
        if wait_for_frame {
            let flag = drawn.clone();
            window.on_next_frame(move |_, _| flag.set(true));
        }
        cx.spawn_in(window, async move |this, cx| {
            // At most ~50 ms: a window without a frame loop (tests) must not wait forever.
            for _ in 0..50 {
                if drawn.get() {
                    break;
                }
                cx.background_executor()
                    .timer(chunked_load::PAUSE_BETWEEN_STEPS)
                    .await;
            }
            loop {
                cx.background_executor()
                    .timer(chunked_load::PAUSE_BETWEEN_STEPS)
                    .await;
                let step = this.update_in(cx, |this, window, cx| {
                    if this.load_generation != generation {
                        return Step::Cancelled;
                    }
                    if position >= text.len() {
                        // One step after the last append, so that its change events have been
                        // delivered (and ignored) while `loading` was still set.
                        this.finish_loading(cx);
                        return Step::Done;
                    }
                    let end = chunked_load::step_end(&text, position, lines);
                    let started = Instant::now();
                    this.append_chunk(&text[position..end], window, cx);
                    if let Some(loading) = this.loading.as_mut() {
                        loading.loaded = end;
                    }
                    cx.notify();
                    Step::Appended {
                        end,
                        took: started.elapsed(),
                    }
                });
                match step {
                    Ok(Step::Appended { end, took }) => {
                        position = end;
                        lines = chunked_load::next_step_lines(lines, took);
                    }
                    Ok(Step::Cancelled | Step::Done) | Err(_) => return,
                }
            }
        })
        .detach();
    }

    /// Add `chunk` at the very end of the text, leaving the caret and selection where they were.
    fn append_chunk(&mut self, chunk: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| {
            let selection = state.selected_range();
            let scroll = state.scroll_offset();
            let end = state.text().len();
            state.set_selected_range(end..end, cx);
            state.insert(chunk.to_owned(), window, cx);
            state.set_selected_range(selection, cx);
            // Moving the caret scrolls to it (first to the end, then back to the top), which
            // would throw away wherever the user has scrolled to while the file loads.
            state.set_scroll_offset(scroll, cx);
        });
    }

    fn finish_loading(&mut self, cx: &mut Context<Self>) {
        if let Some(loading) = self.loading.take() {
            // Becoming editable again starts an empty undo history.
            self.editor.update(cx, |state, cx| {
                state.set_readonly(false, cx);
                if let Some(selection) = loading.restore
                    && selection.end <= state.text().len()
                {
                    state.set_selected_range(selection, cx);
                }
            });
            cx.notify();
        }
    }

    /// Apply a change that makes the editor measure every line again (word wrap, font). Doing
    /// that to a big document blocks the window for as long as loading it did, so the text is
    /// taken out first, the change is made on the empty editor, and the text is put back in
    /// steps. Needs the loaded text, so it is refused while a load is running; the undo history
    /// of a big document does not survive it.
    fn reflow(
        &mut self,
        change: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.refuse_while_loading(window, cx) {
            return;
        }
        let (text, selection) = {
            let state = self.editor.read(cx);
            (state.value().to_string(), state.selected_range())
        };
        let lines = chunked_load::count_lines(&text);
        if lines < chunked_load::MIN_LINES_FOR_PROGRESSIVE {
            change(self, window, cx);
            return;
        }
        self.load_generation += 1;
        self.editor.update(cx, |state, cx| {
            state.set_readonly(true, cx);
            state.set_value(String::new(), window, cx);
        });
        self.loading = Some(Loading {
            loaded: 0,
            total: text.len(),
            restore: Some(selection),
        });
        change(self, window, cx);
        cx.notify();
        self.append_rest(text, 0, chunked_load::FIRST_STEP_LINES, true, window, cx);
    }

    /// Stop appending the rest of a big file (a new document or another file replaces it).
    fn cancel_loading(&mut self, cx: &mut Context<Self>) {
        self.load_generation += 1;
        self.finish_loading(cx);
    }

    /// Tell the user why saving is refused while the file is only partly in the editor.
    fn refuse_while_loading(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.loading.is_none() {
            return false;
        }
        self.show_error(
            "Still loading".to_owned(),
            "The file is still being loaded. Try again in a moment.".to_owned(),
            window,
            cx,
        );
        true
    }

    // ---- Format / View --------------------------------------------------------------------

    fn toggle_word_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reflow(
            |this, window, cx| {
                this.preferences.toggle_word_wrap();
                let wrap = this.preferences.word_wrap();
                this.editor
                    .update(cx, |state, cx| state.set_soft_wrap(wrap, window, cx));
                this.persist_settings(window);
                cx.notify();
            },
            window,
            cx,
        );
    }

    fn toggle_status_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.preferences.toggle_status_bar();
        self.persist_settings(window);
        cx.notify();
    }

    /// Save preferences and the window geometry. The file is tiny, so this is written
    /// synchronously, which also guarantees it is on disk before the app quits. A failure is
    /// reported on stderr and never interrupts editing.
    fn persist_settings(&self, window: &Window) {
        // UI tests must not touch the real user config directory.
        if cfg!(test) {
            return;
        }
        let Some(path) = settings::default_path() else {
            return;
        };
        let settings = Settings::new(
            self.preferences.clone(),
            Some(window_geometry::capture(window)),
        );
        if let Err(error) = settings::save_to(&path, &settings) {
            eprintln!(
                "rustepad: cannot save settings to {}: {error}",
                path.display()
            );
        }
    }

    fn choose_font(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        font_dialog::open(
            self.preferences.font_family().map(str::to_owned),
            self.preferences.font_size(),
            move |choice, window, cx| {
                view.update(cx, |this, cx| {
                    this.reflow(
                        |this, window, cx| {
                            this.preferences.set_font(choice.family, choice.size);
                            this.persist_settings(window);
                            cx.notify();
                        },
                        window,
                        cx,
                    );
                    this.focus_editor(window, cx);
                    cx.notify();
                });
            },
            window,
            cx,
        );
    }

    /// Chosen from the status bar; the next save writes the file in this encoding.
    pub fn set_encoding(
        &mut self,
        encoding: FileEncoding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.document.set_encoding(encoding);
        self.sync_title(window);
        cx.notify();
    }

    /// Chosen from the status bar; the next save writes the file with these line endings.
    pub fn set_line_ending(
        &mut self,
        line_ending: LineEnding,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.document.set_line_ending(line_ending);
        self.sync_title(window);
        cx.notify();
    }

    // ---- Find -----------------------------------------------------------------------------

    /// F3 / Shift+F3. Without a previous search it opens the Find panel, as Notepad does.
    /// Unlike classic Notepad, the framework's search wraps around at the ends.
    fn find(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.editor.update(cx, |state, cx| {
            if state.search_session().query.is_empty() {
                state.open_search(false, cx);
                return;
            }
            let found = if forward {
                state.next_search_match(cx)
            } else {
                state.previous_search_match(cx)
            };
            if let Some(range) = found {
                state.set_selected_range(range, cx);
            }
        });
    }

    // ---- Save -----------------------------------------------------------------------------

    /// Save to the current path, or ask for one. `then` runs only after a successful save.
    fn save(&mut self, then: Option<Pending>, window: &mut Window, cx: &mut Context<Self>) {
        if self.refuse_while_loading(window, cx) {
            return;
        }
        match self.document.path().map(Path::to_path_buf) {
            Some(path) => self.write_to(path, then, window, cx),
            None => self.save_as(then, window, cx),
        }
    }

    fn save_as(&mut self, then: Option<Pending>, window: &mut Window, cx: &mut Context<Self>) {
        if self.refuse_while_loading(window, cx) {
            return;
        }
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
        let picked = cx.prompt_for_new_path(&directory, Some(&suggested));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = picked.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| this.write_to(path, then, window, cx))
                .ok();
        })
        .detach();
    }

    fn write_to(
        &mut self,
        path: PathBuf,
        then: Option<Pending>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let revision = self.document.revision();
        // The editor may hold CRLF pasted from the clipboard, so normalize before applying
        // the document's own line-ending style.
        let text = self.editor.read(cx).value();
        let text = line_ending::apply(&line_ending::normalize(&text), self.document.line_ending());
        let bytes = match encoding::encode(&text, self.document.encoding()) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.show_error(
                    format!("Can't save \"{}\"", file_name(&path)),
                    format!("{error} ({}).", self.document.encoding().label()),
                    window,
                    cx,
                );
                return;
            }
        };
        cx.spawn_in(window, async move |this, cx| {
            let written = cx
                .background_spawn({
                    let path = path.clone();
                    async move { std::fs::write(&path, bytes) }
                })
                .await;
            this.update_in(cx, |this, window, cx| match written {
                Ok(()) => {
                    this.document.mark_saved(path, revision);
                    this.sync_title(window);
                    cx.notify();
                    if let Some(action) = then {
                        this.perform(action, window, cx);
                    }
                }
                Err(error) => this.show_error(
                    format!("Can't save \"{}\"", file_name(&path)),
                    error.to_string(),
                    window,
                    cx,
                ),
            })
            .ok();
        })
        .detach();
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl Render for RustepadView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .on_action(
                cx.listener(|this, _: &NewFile, window, cx| this.request(Pending::New, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &OpenFile, window, cx| {
                    this.request(Pending::Open, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &SaveFile, window, cx| this.save(None, window, cx)))
            .on_action(
                cx.listener(|this, _: &SaveFileAs, window, cx| this.save_as(None, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ExitApp, window, cx| {
                    this.request(Pending::Exit, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &InsertDateTime, window, cx| {
                if this.loading.is_some() {
                    return;
                }
                // One atomic insert, so a single Undo removes the whole stamp.
                this.editor.update(cx, |state, cx| {
                    state.insert(datetime::stamp_now(), window, cx)
                });
            }))
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.find(true, cx)))
            .on_action(cx.listener(|this, _: &FindPrevious, _, cx| this.find(false, cx)))
            .on_action(cx.listener(|this, _: &GoToLine, window, cx| {
                goto_dialog::open(this.editor.clone(), window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &ToggleWordWrap, window, cx| {
                    this.toggle_word_wrap(window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ToggleStatusBar, window, cx| {
                this.toggle_status_bar(window, cx)
            }))
            .on_action(cx.listener(|_, _: &ShowAbout, window, cx| about::open(window, cx)))
            .on_action(cx.listener(|this, _: &ChooseFont, window, cx| this.choose_font(window, cx)))
            .child(menu_bar::menu_bar(&self.editor, &self.preferences, cx))
            .child(div().flex_1().min_h_0().child(self.textarea()))
            .children(self.preferences.show_status_bar().then(|| {
                let position = self.editor.read(cx).cursor_position();
                status_bar::status_bar(
                    &cx.entity(),
                    CaretPosition {
                        line: position.line as usize + 1,
                        column: position.character as usize + 1,
                    },
                    self.document.encoding(),
                    self.document.line_ending(),
                    self.loading
                        .as_ref()
                        .map(|loading| chunked_load::percent(loading.loaded, loading.total)),
                    cx,
                )
            }))
    }
}

#[cfg(test)]
impl RustepadView {
    /// Font currently applied to the editor, for UI tests.
    /// Whether the rest of a big file is still being appended.
    pub(crate) fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// Full editor text (the accessibility value is not exposed for big documents).
    pub(crate) fn text(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    pub(crate) fn font(&self) -> (Option<String>, Option<f32>) {
        (
            self.preferences.font_family().map(str::to_owned),
            self.preferences.font_size(),
        )
    }
}

impl RustepadView {
    fn textarea(&self) -> Textarea {
        let mut textarea = Textarea::new(&self.editor)
            .h(relative(1.))
            .bordered(false)
            .aria_label("Document text")
            // The element applies this on every render, so it must follow `loading` too.
            .readonly(self.loading.is_some());
        if let Some(family) = self.preferences.font_family() {
            textarea = textarea.font_family(family.to_owned());
        }
        if let Some(size) = self.preferences.font_size() {
            textarea = textarea.text_size(px(size));
        }
        textarea
    }
}
