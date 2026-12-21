// Release builds on Windows are GUI apps: no console window behind the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod actions;
mod app;
mod datetime;
mod document;
mod encoding;
mod find;
mod find_panel;
mod font_dialog;
mod goto;
mod goto_dialog;
mod i18n;
mod line_ending;
mod menu_bar;
mod preferences;
mod settings;
mod shortcuts;
mod status_bar;
#[cfg(test)]
mod ui_tests;
mod window_geometry;

use cpui::{Bitmap, FontSpec, Options};

use crate::app::Rustepad;
use crate::document::APP_NAME;
use crate::settings::Settings;

const DEFAULT_WINDOW_SIZE: (f32, f32) = (1000., 700.);
const MIN_WINDOW_SIZE: (f32, f32) = (320., 200.);

fn main() -> Result<(), cpui::Error> {
    // `rustepad [file]` opens the file, like `notepad file.txt`.
    let initial_file = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let settings = settings::default_path()
        .map(|path| settings::load_from(&path))
        .unwrap_or_default();
    let options = window_options(&settings);
    cpui::run(options, Rustepad::new(initial_file, &settings))
}

/// The window as it was left. Whether a saved position is still on a connected display is only
/// known once the window exists, so the app checks it in its first frame. The size is always
/// explicit and never below the minimum.
fn window_options(settings: &Settings) -> Options {
    let (min_width, min_height) = MIN_WINDOW_SIZE;
    let mut options = Options::new(APP_NAME)
        .app_id("io.github.sedi98.Rustepad")
        .min_size(min_width, min_height)
        .keymap(actions::keymap());
    // Title bar and taskbar icon on Windows and Linux (macOS uses the bundle's).
    if let Ok(icon) = Bitmap::from_png(include_bytes!("../packaging/icon-128.png")) {
        options = options.icon(icon);
    }
    match settings.window() {
        Some(geometry) => {
            options = options
                .size(
                    geometry.width().max(min_width),
                    geometry.height().max(min_height),
                )
                .position(geometry.x(), geometry.y());
            if geometry.maximized() {
                options = options.maximized(true);
            }
        }
        None => {
            let (width, height) = DEFAULT_WINDOW_SIZE;
            options = options.size(width, height).centered();
        }
    }
    // CPUI loads fonts when the window opens, so the chosen family is used from the next start.
    if let Some(family) = settings.preferences().font_family() {
        options = options.mono_font(FontSpec::Name(family.to_owned()));
    }
    options
}
