//! Conversions between GPUI window bounds and the persisted [`WindowGeometry`].

use gpui_kit::*;

use crate::settings::WindowGeometry;

fn geometry_of(bounds: Bounds<Pixels>, maximized: bool) -> WindowGeometry {
    WindowGeometry::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
        maximized,
    )
}

/// The window's current geometry. Fullscreen is stored as maximized.
pub fn capture(window: &Window) -> WindowGeometry {
    match window.window_bounds() {
        WindowBounds::Windowed(bounds) => geometry_of(bounds, false),
        WindowBounds::Maximized(bounds) | WindowBounds::Fullscreen(bounds) => {
            geometry_of(bounds, true)
        }
    }
}

/// The bounds to open a window with.
pub fn to_window_bounds(geometry: WindowGeometry) -> WindowBounds {
    let bounds = Bounds::new(
        point(px(geometry.x()), px(geometry.y())),
        size(px(geometry.width()), px(geometry.height())),
    );
    if geometry.maximized() {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    }
}

/// Every connected display, as a geometry covering it.
pub fn screens(cx: &App) -> Vec<WindowGeometry> {
    cx.displays()
        .iter()
        .map(|display| geometry_of(display.bounds(), false))
        .collect()
}
