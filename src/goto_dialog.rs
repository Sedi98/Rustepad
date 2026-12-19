//! Edit ▸ Go To Line dialog.

use cpui::{Key, Ui};

use crate::goto;
use crate::i18n::t;

pub const DIALOG: &str = "goto";

/// State of the dialog: the line-number field and the validation message under it.
#[derive(Default)]
pub struct GoToDialog {
    text: String,
    error: Option<String>,
    /// The field still has to be focused and its prefilled number selected.
    fresh: bool,
}

impl GoToDialog {
    /// Open the dialog prefilled with the current (1-based) line.
    pub fn open(&mut self, ui: &mut Ui<'_>, current_line: usize) {
        self.text = current_line.to_string();
        self.error = None;
        self.fresh = true;
        ui.open_dialog(DIALOG);
    }

    /// Declare the dialog. Returns the 0-based line to go to once a valid one is confirmed, and
    /// closes the dialog then; an invalid number keeps it open with a message.
    pub fn show(&mut self, ui: &mut Ui<'_>, total_lines: usize) -> Option<usize> {
        let danger = ui.theme().danger;
        let mut confirmed = false;
        let mut cancelled = false;
        ui.dialog(DIALOG).title(t("goto.title")).children(|ui| {
            let input = ui
                .text_input(&mut self.text)
                .placeholder(t("goto.line_number"))
                .aria_label(t("goto.line_number"))
                .autofocus()
                .response();
            if self.fresh {
                // Typing replaces the prefilled current line number.
                ui.select_text(&input, 0..self.text.len());
                self.fresh = false;
            }
            // Enter confirms; an invalid line keeps the dialog open with the message shown.
            confirmed |= ui.key_pressed_on(&input, Key::Enter);
            if let Some(error) = &self.error {
                ui.text(error).text_sm().text_color(danger);
            }
            ui.row().w_fill().gap(8).children(|ui| {
                ui.spacer();
                cancelled = ui.button(t("common.cancel")).clicked();
                confirmed |= ui.button(t("goto.go")).primary().clicked();
            });
        });
        if cancelled {
            ui.close_dialog(DIALOG);
            return None;
        }
        if !confirmed {
            return None;
        }
        match goto::parse_line(&self.text, total_lines) {
            Ok(line) => {
                ui.close_dialog(DIALOG);
                Some(line)
            }
            Err(error) => {
                self.error = Some(error.to_string());
                None
            }
        }
    }
}
