//! Conversions between the CPUI window and the persisted [`WindowGeometry`].

use cpui::Ui;

use crate::settings::WindowGeometry;

/// The window's current geometry, or `None` where the system does not tell a window's position
/// (Wayland).
pub fn capture(ui: &Ui<'_>) -> Option<WindowGeometry> {
    let (x, y) = ui.window_position()?;
    let (width, height) = ui.window_size();
    Some(WindowGeometry::new(
        x,
        y,
        width,
        height,
        ui.window_maximized(),
    ))
}

/// Every connected display's work area, as a geometry covering it. Empty where the system does
/// not tell.
pub fn screens(ui: &Ui<'_>) -> Vec<WindowGeometry> {
    ui.monitors()
        .iter()
        .map(|monitor| {
            let area = monitor.work_area;
            WindowGeometry::new(area.x, area.y, area.w, area.h, false)
        })
        .collect()
}
