//! In-window menu bar. Drawn by CPUI itself, so it looks and behaves the same on every platform
//! (no native OS menu).

use cpui::{Shortcut, Ui};

use crate::actions::Command;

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
        ui.menu("File").children(|ui| {
            ui.menu_item("New").action(Command::NewFile);
            ui.menu_item("Open…").action(Command::OpenFile);
            ui.menu_item("Save").action(Command::SaveFile);
            ui.menu_item("Save As…").action(Command::SaveFileAs);
            ui.menu_separator();
            ui.menu_item("Exit").action(Command::ExitApp);
        });
        ui.menu("Edit").children(|ui| {
            let mut op = |ui: &mut Ui<'_>, label: &str, key: Option<char>, enabled: bool, op| {
                let mut item = ui.menu_item(label).disabled(!enabled);
                if let Some(key) = key {
                    item = item.shortcut(Shortcut::command(key));
                }
                if item.clicked() {
                    chosen = Some(op);
                }
            };
            op(ui, "Cut", Some('x'), state.has_selection, EditOp::Cut);
            op(ui, "Copy", Some('c'), state.has_selection, EditOp::Copy);
            op(ui, "Paste", Some('v'), true, EditOp::Paste);
            op(ui, "Delete", None, state.has_selection, EditOp::Delete);
            ui.menu_separator();
            ui.menu_item("Find…").action(Command::Find);
            ui.menu_item("Find Next").action(Command::FindNext);
            ui.menu_item("Find Previous").action(Command::FindPrevious);
            ui.menu_item("Replace…").action(Command::Replace);
            ui.menu_item("Go To Line…").action(Command::GoToLine);
            ui.menu_separator();
            op(ui, "Select All", Some('a'), true, EditOp::SelectAll);
            ui.menu_item("Time/Date").action(Command::InsertDateTime);
        });
        ui.menu("Format").children(|ui| {
            ui.menu_item("Word Wrap")
                .checked(state.word_wrap)
                .action(Command::ToggleWordWrap);
            ui.menu_item("Font…").action(Command::ChooseFont);
        });
        ui.menu("View").children(|ui| {
            ui.menu_item("Status Bar")
                .checked(state.status_bar)
                .action(Command::ToggleStatusBar);
        });
        ui.menu("Help").children(|ui| {
            ui.menu_item("Shortcuts").action(Command::ShowShortcuts);
            ui.menu_separator();
            ui.menu_item("About Rustepad").action(Command::ShowAbout);
        });
    });
    chosen
}
