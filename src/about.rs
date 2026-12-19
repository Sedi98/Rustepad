//! Help ▸ About Rustepad.

use cpui::Ui;

use crate::document::APP_NAME;
use crate::i18n::{t, tf};

pub const DIALOG: &str = "about";

pub fn show(ui: &mut Ui<'_>) {
    let closed = ui
        .dialog(DIALOG)
        .title(tf("about.title", &[("app", &APP_NAME)]))
        .children(|ui| {
            ui.column().gap(4).children(|ui| {
                ui.text(format_args!("{APP_NAME} {}", env!("CARGO_PKG_VERSION")));
                ui.text(t("about.description"));
                ui.text(t("about.inspired"));
            });
            ui.row().w_fill().children(|ui| {
                ui.spacer();
                ui.button(t("common.ok")).primary().clicked()
            })
        })
        .unwrap_or(false);
    if closed {
        ui.close_dialog(DIALOG);
    }
}
