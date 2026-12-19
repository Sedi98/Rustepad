//! Help ▸ Shortcuts: every keyboard shortcut with a short description.

use cpui::Ui;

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
            "File",
            vec![
                (k("N"), "New file"),
                (k("O"), "Open file"),
                (k("S"), "Save"),
                (k("Shift+S"), "Save As"),
            ],
        ),
        (
            "Edit",
            vec![
                (k("Z"), "Undo"),
                (redo, "Redo"),
                (k("X"), "Cut"),
                (k("C"), "Copy"),
                (k("V"), "Paste"),
                (k("A"), "Select all"),
                ("F5".into(), "Insert time and date"),
            ],
        ),
        (
            "Find",
            vec![
                (k("F"), "Find"),
                (replace, "Replace"),
                ("F3".into(), "Find next"),
                ("Shift+F3".into(), "Find previous"),
                (k("G"), "Go to line"),
            ],
        ),
        (
            "Navigation and selection",
            vec![
                ("Home / End".into(), "Start / end of line"),
                (k("Home"), "Start of document"),
                (k("End"), "End of document"),
                (k("Left / Right"), "Move by word"),
                ("PageUp / PageDown".into(), "Scroll by page"),
                ("Shift+Arrows".into(), "Extend selection"),
                (k("Shift+Left / Right"), "Select by word"),
            ],
        ),
        (
            "Text",
            vec![
                ("Tab".into(), "Indent"),
                ("Shift+Tab".into(), "Outdent"),
                (k("Backspace"), "Delete previous word"),
                (k("Delete"), "Delete next word"),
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
        .title("Keyboard Shortcuts")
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
                                                ui.text("or").text_sm().muted();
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
                ui.button("OK").primary().clicked()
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
