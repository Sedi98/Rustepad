//! Help ▸ Shortcuts: every keyboard shortcut with a short description.

use cpui::Ui;

use crate::i18n::t;

/// Modifier name shown for the primary shortcut key (Cmd on macOS, Ctrl elsewhere).
const fn primary() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    }
}

/// (group, [(keys, description)]). Pure data, so it is testable without GPUI.
pub fn sections() -> Vec<(&'static str, Vec<(String, &'static str)>)> {
    let p = primary();
    let k = |s: &str| format!("{p}+{s}");
    let replace = if cfg!(target_os = "macos") {
        "Cmd+Shift+F".to_string()
    } else {
        "Ctrl+H".to_string()
    };
    let redo = if cfg!(target_os = "macos") {
        "Cmd+Shift+Z".to_string()
    } else {
        "Ctrl+Y".to_string()
    };
    vec![
        (
            t("shortcuts.group.file"),
            vec![
                (k("N"), t("shortcuts.new_file")),
                (k("O"), t("shortcuts.open_file")),
                (k("S"), t("shortcuts.save")),
                (k("Shift+S"), t("shortcuts.save_as")),
            ],
        ),
        (
            t("shortcuts.group.edit"),
            vec![
                (k("Z"), t("shortcuts.undo")),
                (redo, t("shortcuts.redo")),
                (k("X"), t("shortcuts.cut")),
                (k("C"), t("shortcuts.copy")),
                (k("V"), t("shortcuts.paste")),
                (k("A"), t("shortcuts.select_all")),
                ("F5".into(), t("shortcuts.insert_time_date")),
            ],
        ),
        (
            t("shortcuts.group.find"),
            vec![
                (k("F"), t("shortcuts.find")),
                (replace, t("shortcuts.replace")),
                ("F3".into(), t("shortcuts.find_next")),
                ("Shift+F3".into(), t("shortcuts.find_previous")),
                (k("G"), t("shortcuts.go_to_line")),
            ],
        ),
        (
            t("shortcuts.group.navigation"),
            vec![
                ("Home / End".into(), t("shortcuts.line_start_end")),
                (k("Home"), t("shortcuts.document_start")),
                (k("End"), t("shortcuts.document_end")),
                (k("Left / Right"), t("shortcuts.move_by_word")),
                ("PageUp / PageDown".into(), t("shortcuts.scroll_page")),
                ("Shift+Arrows".into(), t("shortcuts.extend_selection")),
                (k("Shift+Left / Right"), t("shortcuts.select_by_word")),
            ],
        ),
        (
            t("shortcuts.group.text"),
            vec![
                ("Tab".into(), t("shortcuts.indent")),
                ("Shift+Tab".into(), t("shortcuts.outdent")),
                (k("Backspace"), t("shortcuts.delete_previous_word")),
                (k("Delete"), t("shortcuts.delete_next_word")),
            ],
        ),
    ]
}

pub const DIALOG: &str = "shortcuts";

/// Help ▸ Shortcuts. A flat, scrollable list: one heading per group, key caps on the left of
/// each row and what they do on the right, hairlines between rows.
pub fn show(ui: &mut Ui<'_>) {
    let closed = ui
        .dialog(DIALOG)
        .title(t("shortcuts.title"))
        .children(|ui| {
            ui.scroll().w_fill().max_h(440).children(|ui| {
                ui.column().w_fill().gap(18).children(|ui| {
                    for (group, rows) in sections() {
                        ui.column().w_fill().gap(2).children(|ui| {
                            ui.text(group.to_uppercase())
                                .text_sm()
                                .muted()
                                .font_semibold();
                            ui.separator();
                            for (keys, what) in rows {
                                ui.row().w_fill().py(5).gap(12).children(|ui| {
                                    ui.text(what).text_sm().w_fill();
                                    ui.row().gap(4).children(|ui| {
                                        for (i, key) in keys.split(" / ").enumerate() {
                                            if i > 0 {
                                                ui.text(t("shortcuts.or")).text_sm().muted();
                                            }
                                            for cap in key.split('+') {
                                                ui.kbd(cap.trim());
                                            }
                                        }
                                    });
                                });
                            }
                        });
                    }
                });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn every_row_has_keys_and_description() {
        let s = sections();
        assert!(s.len() >= 4);
        for (_, rows) in s {
            for (keys, what) in rows {
                assert!(!keys.is_empty() && !what.is_empty());
            }
        }
    }
}
