//! Status bar: caret position on the left, file format pickers on the right.

use cpui::{IconName, Side, Ui};

use crate::encoding::FileEncoding;
use crate::i18n::tf;
use crate::line_ending::LineEnding;

/// What the user picked in a status-bar menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Encoding(FileEncoding),
    LineEnding(LineEnding),
}

/// 1-based position as shown to the user.
pub struct CaretPosition {
    pub line: usize,
    pub column: usize,
}

pub fn show(
    ui: &mut Ui<'_>,
    position: CaretPosition,
    encoding: FileEncoding,
    line_ending: LineEnding,
) -> Option<Change> {
    let mut change = None;
    ui.separator();
    ui.row()
        .w_fill()
        .px(10)
        .py(3)
        .gap(2)
        .bg_muted()
        .children(|ui| {
            ui.text(tf(
                "status.position",
                &[("line", &position.line), ("column", &position.column)],
            ))
            .text_sm()
            .muted();
            ui.spacer();

            let trigger = ui
                .button(line_ending.label())
                .ghost()
                .small()
                .icon_end(IconName::ChevronUp)
                .response();
            ui.dropdown_menu(&trigger).side(Side::Top).children(|ui| {
                for option in LineEnding::ALL {
                    if ui
                        .menu_item(option.label())
                        .checked(option == line_ending)
                        .clicked()
                    {
                        change = Some(Change::LineEnding(option));
                    }
                }
            });

            let trigger = ui
                .button(encoding.label())
                .ghost()
                .small()
                .icon_end(IconName::ChevronUp)
                .response();
            ui.dropdown_menu(&trigger).side(Side::Top).children(|ui| {
                for option in FileEncoding::ALL {
                    if ui
                        .menu_item(option.label())
                        .checked(option == encoding)
                        .clicked()
                    {
                        change = Some(Change::Encoding(option));
                    }
                }
            });
        });
    change
}
