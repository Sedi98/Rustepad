//! Edit ▸ Go To Line dialog.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::input::{Input, InputState, Position, TextareaState};
use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::goto;

/// Content of the dialog: the line-number field and the validation message under it.
struct GoToLine {
    editor: Entity<TextareaState>,
    input: Entity<InputState>,
    error: Option<SharedString>,
}

impl GoToLine {
    fn new(editor: Entity<TextareaState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let current_line = editor.read(cx).cursor_position().line + 1;
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx).placeholder("Line number");
            state.set_value(current_line.to_string(), window, cx);
            state
        });
        input.update(cx, |state, cx| {
            state.focus(window, cx);
            // Typing replaces the prefilled current line number.
            state.select_all(window, cx);
        });
        Self {
            editor,
            input,
            error: None,
        }
    }

    /// Move the caret to the requested line. Returns whether the dialog may close.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let total = goto::line_count(&self.editor.read(cx).value());
        match goto::parse_line(&self.input.read(cx).value(), total) {
            Ok(line) => {
                self.editor.update(cx, |state, cx| {
                    state.set_cursor_position(Position::new(line as u32, 0), window, cx);
                    state.focus(window, cx);
                });
                true
            }
            Err(error) => {
                self.error = Some(error.to_string().into());
                cx.notify();
                false
            }
        }
    }
}

impl Render for GoToLine {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex().gap_2().child(Input::new(&self.input)).children(
            self.error
                .clone()
                .map(|error| div().text_sm().text_color(cx.theme().danger).child(error)),
        )
    }
}

pub fn open(editor: Entity<TextareaState>, window: &mut Window, cx: &mut App) {
    let content = cx.new(|cx| GoToLine::new(editor, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        let button_view = content.clone();
        let enter_view = content.clone();
        dialog
            .title("Go To Line")
            .child(content.clone())
            // Enter confirms the dialog; an invalid line keeps it open with the message shown.
            .on_ok(move |_, window, cx| confirm(&enter_view, window, cx))
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("goto-cancel")
                            .label("Cancel")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(Button::new("goto-ok").primary().label("Go To").on_click(
                        move |_, window, cx| {
                            if confirm(&button_view, window, cx) {
                                window.close_dialog(cx);
                            }
                        },
                    )),
            )
    });
}

fn confirm(view: &Entity<GoToLine>, window: &mut Window, cx: &mut App) -> bool {
    view.update(cx, |this, cx| this.submit(window, cx))
}
