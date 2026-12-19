// Release builds on Windows are GUI apps: no console window behind the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod actions;
mod app;
mod chunked_load;
mod datetime;
mod document;
mod encoding;
mod font_dialog;
mod goto;
mod goto_dialog;
mod line_ending;
mod menu_bar;
mod preferences;
mod settings;
mod status_bar;
#[cfg(test)]
mod ui_tests;
mod window_geometry;

use gpui_kit::*;

use crate::app::RustepadView;
use crate::settings::Settings;

const DEFAULT_WINDOW_SIZE: (f32, f32) = (1000., 700.);
const MIN_WINDOW_SIZE: (f32, f32) = (320., 200.);

fn main() {
    // `rustepad [file]` opens the file, like `notepad file.txt`.
    let initial_file = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let settings = settings::default_path()
        .map(|path| settings::load_from(&path))
        .unwrap_or_default();

    application().with_assets(assets::Assets).run(move |cx| {
        init(cx);
        actions::init(cx);

        let options = window_options(&settings, cx);
        open_window(options, cx, move |window, cx| {
            cx.new(|cx| RustepadView::new(initial_file.clone(), settings.clone(), window, cx))
        })
        .detach_and_log_err(cx);
    });
}

/// Restore the saved window if it is still reachable on a connected display; otherwise open a
/// centered default. The size is always explicit: the platform default can be larger than the
/// screen's work area, which would hide the status bar under the taskbar.
fn window_options(settings: &Settings, cx: &App) -> WindowOptions {
    let (min_width, min_height) = MIN_WINDOW_SIZE;
    let screens = window_geometry::screens(cx);
    let window_bounds = match settings
        .window()
        .filter(|geometry| geometry.is_reachable_on(&screens))
    {
        Some(geometry) => window_geometry::to_window_bounds(geometry),
        None => {
            let (width, height) = DEFAULT_WINDOW_SIZE;
            WindowBounds::Windowed(Bounds::centered(None, size(px(width), px(height)), cx))
        }
    };
    WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(size(px(min_width), px(min_height))),
        ..Default::default()
    }
}
