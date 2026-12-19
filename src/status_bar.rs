//! Status bar: caret position on the left, file format pickers on the right.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::*;

use crate::app::RustepadView;
use crate::encoding::FileEncoding;
use crate::line_ending::LineEnding;

/// 1-based position as shown to the user.
pub struct CaretPosition {
    pub line: usize,
    pub column: usize,
}

pub fn status_bar(
    view: &Entity<RustepadView>,
    position: CaretPosition,
    encoding: FileEncoding,
    line_ending: LineEnding,
    loading_percent: Option<u8>,
    cx: &App,
) -> impl IntoElement + use<> {
    let encoding_view = view.clone();
    let line_ending_view = view.clone();
    StatusBar::new()
        .border_t_1()
        .border_color(cx.theme().border)
        .px_2()
        .left(match loading_percent {
            Some(percent) => format!(
                "Ln {}, Col {}  ·  Loading {percent}%",
                position.line, position.column
            ),
            None => format!("Ln {}, Col {}", position.line, position.column),
        })
        .right(
            Button::new("status-line-ending")
                .ghost()
                .xsmall()
                .label(line_ending.label())
                .dropdown_menu(move |menu, _, _| {
                    let mut menu = menu.accessibility_label("Line endings");
                    for option in LineEnding::ALL {
                        let view = line_ending_view.clone();
                        menu = menu.item(
                            PopupMenuItem::new(option.label())
                                .checked(option == line_ending)
                                .on_click(move |_, window, cx| {
                                    view.update(cx, |this, cx| {
                                        this.set_line_ending(option, window, cx)
                                    });
                                }),
                        );
                    }
                    menu
                }),
        )
        .right(
            Button::new("status-encoding")
                .ghost()
                .xsmall()
                .label(encoding.label())
                .dropdown_menu(move |menu, _, _| {
                    let mut menu = menu.accessibility_label("Encoding");
                    for option in FileEncoding::ALL {
                        let view = encoding_view.clone();
                        menu = menu.item(
                            PopupMenuItem::new(option.label())
                                .checked(option == encoding)
                                .on_click(move |_, window, cx| {
                                    view.update(cx, |this, cx| {
                                        this.set_encoding(option, window, cx)
                                    });
                                }),
                        );
                    }
                    menu
                }),
        )
}
