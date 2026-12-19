//! Persistent settings: preferences plus the last window geometry. Independent of GPUI.
//!
//! Stored as JSON in the platform's config directory (`dirs::config_dir()/Rustepad`).
//! Loading never fails: a missing file gives defaults, and a corrupt one is moved aside to
//! `settings.json.bak` so the next save does not destroy it silently.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::preferences::Preferences;

const DIR_NAME: &str = "Rustepad";
const FILE_NAME: &str = "settings.json";

/// The title-bar strip that must stay reachable for a restored window to count as visible.
const TITLE_STRIP_HEIGHT: f32 = 40.0;
const MIN_VISIBLE_WIDTH: f32 = 100.0;
const MIN_WINDOW_WIDTH: f32 = 200.0;
const MIN_WINDOW_HEIGHT: f32 = 100.0;

/// Window position and size in logical pixels. When `maximized`, the rectangle is the size to
/// restore to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowGeometry {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    maximized: bool,
}

impl WindowGeometry {
    pub fn new(x: f32, y: f32, width: f32, height: f32, maximized: bool) -> Self {
        Self {
            x,
            y,
            width,
            height,
            maximized,
        }
    }

    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn y(&self) -> f32 {
        self.y
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn maximized(&self) -> bool {
        self.maximized
    }

    fn is_sane(&self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|value| value.is_finite())
            && self.width >= MIN_WINDOW_WIDTH
            && self.height >= MIN_WINDOW_HEIGHT
    }

    /// Whether the window's title bar can be reached on at least one of `screens` (each given
    /// as a geometry covering that screen). Protects against restoring onto a monitor that
    /// has since been unplugged.
    pub fn is_reachable_on(&self, screens: &[WindowGeometry]) -> bool {
        screens.iter().any(|screen| {
            let visible_width =
                (self.x + self.width).min(screen.x + screen.width) - self.x.max(screen.x);
            let strip_top = self.y.max(screen.y);
            let strip_bottom = (self.y + TITLE_STRIP_HEIGHT).min(screen.y + screen.height);
            visible_width >= MIN_VISIBLE_WIDTH.min(self.width)
                && strip_bottom - strip_top >= TITLE_STRIP_HEIGHT
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    preferences: Preferences,
    window: Option<WindowGeometry>,
}

impl Settings {
    pub fn new(preferences: Preferences, window: Option<WindowGeometry>) -> Self {
        Self {
            preferences,
            window,
        }
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn window(&self) -> Option<WindowGeometry> {
        self.window
    }

    fn sanitize(&mut self) {
        self.preferences.sanitize();
        if self.window.is_some_and(|window| !window.is_sane()) {
            self.window = None;
        }
    }
}

/// `…/Rustepad/settings.json` in the platform's config directory.
pub fn default_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join(DIR_NAME).join(FILE_NAME))
}

/// Load settings from `path`; any problem yields defaults.
pub fn load_from(path: &Path) -> Settings {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("rustepad: cannot read {}: {error}", path.display());
            }
            return Settings::default();
        }
    };
    match serde_json::from_str::<Settings>(&text) {
        Ok(mut settings) => {
            settings.sanitize();
            settings
        }
        Err(error) => {
            let backup = path.with_extension("json.bak");
            eprintln!(
                "rustepad: {} is not valid ({error}); keeping it as {}",
                path.display(),
                backup.display()
            );
            let _ = std::fs::rename(path, backup);
            Settings::default()
        }
    }
}

/// Write settings to `path` atomically (temporary file, then rename).
pub fn save_to(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, json)?;
    std::fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty directory under the system temp dir, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "rustepad-test-{label}-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("nested").join(FILE_NAME)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sample() -> Settings {
        let mut preferences = Preferences::default();
        preferences.toggle_word_wrap();
        preferences.toggle_status_bar();
        preferences.set_font(Some("Courier New".into()), 20.0);
        Settings::new(
            preferences,
            Some(WindowGeometry::new(10.0, 20.0, 900.0, 600.0, true)),
        )
    }

    #[test]
    fn roundtrips_through_a_file_and_creates_the_directory() {
        let dir = TempDir::new("roundtrip");
        save_to(&dir.file(), &sample()).unwrap();
        assert_eq!(load_from(&dir.file()), sample());
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = TempDir::new("missing");
        assert_eq!(load_from(&dir.file()), Settings::default());
    }

    #[test]
    fn corrupt_file_gives_defaults_and_is_kept_as_backup() {
        let dir = TempDir::new("corrupt");
        let path = dir.file();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(load_from(&path), Settings::default());
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(path.with_extension("json.bak")).unwrap(),
            "{ not json"
        );
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let dir = TempDir::new("replace");
        save_to(&dir.file(), &Settings::default()).unwrap();
        save_to(&dir.file(), &sample()).unwrap();
        assert_eq!(load_from(&dir.file()), sample());
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated() {
        let settings: Settings =
            serde_json::from_str(r#"{"future_option": 1, "preferences": {"word_wrap": true}}"#)
                .unwrap();
        assert!(settings.preferences().word_wrap());
        assert_eq!(settings.window(), None);
    }

    #[test]
    fn insane_window_geometry_is_dropped_on_load() {
        let dir = TempDir::new("insane");
        let path = dir.file();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"window":{"x":0,"y":0,"width":3,"height":2,"maximized":false}}"#,
        )
        .unwrap();
        assert_eq!(load_from(&path).window(), None);
    }

    fn screen(x: f32, y: f32, width: f32, height: f32) -> WindowGeometry {
        WindowGeometry::new(x, y, width, height, false)
    }

    #[test]
    fn window_on_a_screen_is_reachable() {
        let window = screen(100.0, 100.0, 800.0, 600.0);
        assert!(window.is_reachable_on(&[screen(0.0, 0.0, 1920.0, 1080.0)]));
    }

    #[test]
    fn window_on_a_missing_monitor_is_not_reachable() {
        let window = screen(2500.0, 100.0, 800.0, 600.0);
        assert!(!window.is_reachable_on(&[screen(0.0, 0.0, 1920.0, 1080.0)]));
    }

    #[test]
    fn window_whose_title_bar_is_above_the_screen_is_not_reachable() {
        let window = screen(100.0, -300.0, 800.0, 600.0);
        assert!(!window.is_reachable_on(&[screen(0.0, 0.0, 1920.0, 1080.0)]));
    }

    #[test]
    fn window_on_a_second_monitor_is_reachable_when_it_exists() {
        let window = screen(2000.0, 50.0, 800.0, 600.0);
        let screens = [
            screen(0.0, 0.0, 1920.0, 1080.0),
            screen(1920.0, 0.0, 1920.0, 1080.0),
        ];
        assert!(window.is_reachable_on(&screens));
    }

    #[test]
    fn window_mostly_off_the_side_is_not_reachable() {
        let window = screen(1900.0, 100.0, 800.0, 600.0);
        assert!(!window.is_reachable_on(&[screen(0.0, 0.0, 1920.0, 1080.0)]));
    }

    #[test]
    fn default_path_ends_with_app_dir_and_file() {
        if let Some(path) = default_path() {
            assert!(path.ends_with(Path::new(DIR_NAME).join(FILE_NAME)));
        }
    }
}
