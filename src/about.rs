//! Help ▸ About Rustepad.

use cpui::Ui;

use crate::document::APP_NAME;

pub const DIALOG: &str = "about";

pub fn show(ui: &mut Ui<'_>) {
    let closed = ui
        .dialog(DIALOG)
        .title(format!("About {APP_NAME}"))
        .children(|ui| {
            ui.column().gap(4).children(|ui| {
                ui.text(format_args!("{APP_NAME} {}", env!("CARGO_PKG_VERSION")));
                ui.text("A cross-platform text editor written in Rust with CPUI.");
                ui.text("Inspired by Windows Notepad.");
            });
            ui.row().w_fill().children(|ui| {
                ui.spacer();
                ui.button("OK").primary().clicked()
            })
        })
        .unwrap_or(false);
    if closed {
        ui.close_dialog(DIALOG);
    }
}
