//! In-window menu bar. Drawn by CPUI itself, so it looks and behaves the same on every platform
//! (no native OS menu).

use cpui::{Shortcut, Ui};

use crate::actions::Command;
use crate::document::APP_NAME;
use crate::i18n::{t, tf};

/// Edit-menu commands that act on the editor's selection and clipboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}

/// What the menus show about the document. Cut, Copy and Delete are disabled without a
/// selection, as in Notepad.
pub struct MenuState {
    pub word_wrap: bool,
    pub status_bar: bool,
    pub has_selection: bool,
}

/// Declares the menu bar. Items with a key binding trigger their [`Command`]; the clipboard
/// items return the [`EditOp`] that was chosen.
pub fn show(ui: &mut Ui<'_>, state: &MenuState) -> Option<EditOp> {
    let mut chosen = None;
    ui.menu_bar().children(|ui| {
        ui.menu(t("menu.file")).children(|ui| {
            ui.menu_item(t("file.new")).action(Command::NewFile);
            ui.menu_item(t("file.open")).action(Command::OpenFile);
            ui.menu_item(t("file.save")).action(Command::SaveFile);
            ui.menu_item(t("file.save_as")).action(Command::SaveFileAs);
            ui.menu_separator();
            ui.menu_item(t("file.exit")).action(Command::ExitApp);
        });
        ui.menu(t("menu.edit")).children(|ui| {
            let mut op = |ui: &mut Ui<'_>, label: &str, key: Option<char>, enabled: bool, op| {
                let mut item = ui.menu_item(label).disabled(!enabled);
                if let Some(key) = key {
                    item = item.shortcut(Shortcut::command(key));
                }
                if item.clicked() {
                    chosen = Some(op);
                }
            };
            op(
                ui,
                t("edit.cut"),
                Some('x'),
                state.has_selection,
                EditOp::Cut,
            );
            op(
                ui,
                t("edit.copy"),
                Some('c'),
                state.has_selection,
                EditOp::Copy,
            );
            op(ui, t("edit.paste"), Some('v'), true, EditOp::Paste);
            op(
                ui,
                t("edit.delete"),
                None,
                state.has_selection,
                EditOp::Delete,
            );
            ui.menu_separator();
            ui.menu_item(t("edit.find")).action(Command::Find);
            ui.menu_item(t("edit.find_next")).action(Command::FindNext);
            ui.menu_item(t("edit.find_previous"))
                .action(Command::FindPrevious);
            ui.menu_item(t("edit.replace")).action(Command::Replace);
            ui.menu_item(t("edit.go_to_line")).action(Command::GoToLine);
            ui.menu_separator();
            op(ui, t("edit.select_all"), Some('a'), true, EditOp::SelectAll);
            ui.menu_item(t("edit.time_date"))
                .action(Command::InsertDateTime);
        });
        ui.menu(t("menu.format")).children(|ui| {
            ui.menu_item(t("format.word_wrap"))
                .checked(state.word_wrap)
                .action(Command::ToggleWordWrap);
            ui.menu_item(t("format.font")).action(Command::ChooseFont);
        });
        ui.menu(t("menu.view")).children(|ui| {
            ui.menu_item(t("view.status_bar"))
                .checked(state.status_bar)
                .action(Command::ToggleStatusBar);
        });
        ui.menu(t("menu.help")).children(|ui| {
            ui.menu_item(t("help.shortcuts"))
                .action(Command::ShowShortcuts);
            ui.menu_separator();
            ui.menu_item(tf("help.about", &[("app", &APP_NAME)]))
                .action(Command::ShowAbout);
        });
    });
    chosen
}
