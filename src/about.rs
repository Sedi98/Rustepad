//! Help ▸ About Rustepad.

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::document::APP_NAME;

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, _| {
        dialog
            .title(format!("About {APP_NAME}"))
            .child(
                v_flex()
                    .gap_1()
                    .child(format!("{APP_NAME} {}", env!("CARGO_PKG_VERSION")))
                    .child("A cross-platform text editor written in Rust with GPUI Kit.")
                    .child("Inspired by Windows Notepad."),
            )
            .footer(
                DialogFooter::new().child(
                    Button::new("about-ok")
                        .primary()
                        .label("OK")
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ),
            )
    });
}
