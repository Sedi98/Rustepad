//! Format ▸ Font dialog: pick an installed font family and a size.

use cpui::{Key, Ui};

use crate::document::APP_NAME;
use crate::i18n::{t, tf};
use crate::preferences::{self, DEFAULT_FONT_SIZE};

pub const DIALOG: &str = "font";

/// What the user picked. `family: None` means the theme's font.
pub struct FontChoice {
    pub family: Option<String>,
    pub size: f32,
}

/// State of the dialog.
#[derive(Default)]
pub struct FontDialog {
    /// `(family, shown name)`; the first entry is the theme's own font (empty family).
    options: Vec<(String, String)>,
    family: String,
    size: String,
    error: Option<String>,
    /// The family the editor is using right now.
    applied_family: String,
    fresh: bool,
}

impl FontDialog {
    pub fn open(
        &mut self,
        ui: &mut Ui<'_>,
        current_family: Option<&str>,
        current_size: Option<f32>,
        applied_family: Option<&str>,
    ) {
        if self.options.is_empty() {
            self.options = installed_families();
        }
        let current = current_family.unwrap_or_default();
        // A saved family that is no longer installed falls back to the default.
        self.family = if self.options.iter().any(|(family, _)| family == current) {
            current.to_owned()
        } else {
            String::new()
        };
        self.size = format!("{}", current_size.unwrap_or(DEFAULT_FONT_SIZE));
        self.applied_family = applied_family.unwrap_or_default().to_owned();
        self.error = None;
        self.fresh = true;
        ui.open_dialog(DIALOG);
    }

    /// Declare the dialog. Returns the choice once a valid one is confirmed, and closes then.
    pub fn show(&mut self, ui: &mut Ui<'_>) -> Option<FontChoice> {
        let theme = ui.theme();
        let mut confirmed = false;
        let mut cancelled = false;
        let preview_size = preferences::parse_font_size(&self.size)
            .unwrap_or(DEFAULT_FONT_SIZE)
            .clamp(8.0, 40.0);
        let shown_family = self
            .options
            .iter()
            .find(|(family, _)| *family == self.family)
            .map_or(t("common.default"), |(_, name)| name.as_str())
            .to_owned();
        ui.dialog(DIALOG).title(t("font.title")).children(|ui| {
            ui.column().w_fill().gap(16).children(|ui| {
                ui.row().w_fill().gap(12).children(|ui| {
                    ui.column().w_fill().gap(6).children(|ui| {
                        ui.text(t("font.font")).text_sm().font_medium();
                        ui.combobox(&mut self.family, &self.options)
                            .placeholder(t("common.default"))
                            .w_fill();
                    });
                    ui.column().w(96).gap(6).children(|ui| {
                        ui.text(t("font.size")).text_sm().font_medium();
                        let input = ui
                            .text_input(&mut self.size)
                            .placeholder(t("font.size"))
                            .aria_label(t("font.size"))
                            .w_fill()
                            .response();
                        if self.fresh {
                            ui.focus(&input);
                            ui.select_text(&input, 0..self.size.len());
                            self.fresh = false;
                        }
                        confirmed |= ui.key_pressed_on(&input, Key::Enter);
                    });
                });
                ui.column().w_fill().gap(6).children(|ui| {
                    ui.text(t("font.preview")).text_sm().font_medium();
                    let theme = ui.theme();
                    ui.with_theme(theme.with_font_size(preview_size), |ui| {
                        ui.column()
                            .w_fill()
                            .h(96)
                            .p(14)
                            .bg_muted()
                            .bordered()
                            .rounded_lg()
                            .children(|ui| {
                                ui.text("The quick brown fox jumps").mono();
                                ui.text("over the lazy dog 0123456789").mono();
                            });
                    });
                    ui.text(format!("{shown_family}, {preview_size:.0} px"))
                        .text_sm()
                        .muted();
                });
                if self.family != self.applied_family {
                    ui.text(tf("font.restart_note", &[("app", &APP_NAME)]))
                        .text_sm()
                        .muted();
                }
                if let Some(error) = &self.error {
                    ui.text(error).text_sm().text_color(theme.danger);
                }
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.spacer();
                    cancelled = ui.button(t("common.cancel")).clicked();
                    confirmed |= ui.button(t("common.ok")).primary().clicked();
                });
            });
        });
        if cancelled {
            ui.close_dialog(DIALOG);
            return None;
        }
        if !confirmed {
            return None;
        }
        match preferences::parse_font_size(&self.size) {
            Ok(size) => {
                ui.close_dialog(DIALOG);
                Some(FontChoice {
                    family: (!self.family.is_empty()).then(|| self.family.clone()),
                    size,
                })
            }
            Err(error) => {
                self.error = Some(error.to_string());
                None
            }
        }
    }
}

/// Font families installed on the system, sorted, after the "Default" entry.
fn installed_families() -> Vec<(String, String)> {
    let mut names: Vec<String> = cpui_render::installed_fonts()
        .iter()
        .map(|family| family.name.clone())
        .collect();
    names.sort_unstable_by_key(|name| name.to_lowercase());
    names.dedup();
    std::iter::once((String::new(), t("common.default").to_owned()))
        .chain(names.into_iter().map(|name| (name.clone(), name)))
        .collect()
}
