//! View settings the user can change (Format and View menus). Independent of GPUI.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::i18n::tf;

pub const MIN_FONT_SIZE: f32 = 6.0;
pub const MAX_FONT_SIZE: f32 = 96.0;
/// Size shown in the Font dialog while the user has not chosen one.
pub const DEFAULT_FONT_SIZE: f32 = 16.0;

/// Missing fields fall back to the defaults, so older settings files keep working.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    word_wrap: bool,
    show_status_bar: bool,
    /// `None` keeps the theme's font.
    font_family: Option<String>,
    /// `None` keeps the theme's size.
    font_size: Option<f32>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            word_wrap: false,
            show_status_bar: true,
            font_family: None,
            font_size: None,
        }
    }
}

impl Preferences {
    pub fn word_wrap(&self) -> bool {
        self.word_wrap
    }

    pub fn toggle_word_wrap(&mut self) {
        self.word_wrap = !self.word_wrap;
    }

    pub fn show_status_bar(&self) -> bool {
        self.show_status_bar
    }

    pub fn toggle_status_bar(&mut self) {
        self.show_status_bar = !self.show_status_bar;
    }

    pub fn font_family(&self) -> Option<&str> {
        self.font_family.as_deref()
    }

    pub fn font_size(&self) -> Option<f32> {
        self.font_size
    }

    /// Repair values read from a hand-edited or corrupt file.
    pub fn sanitize(&mut self) {
        self.font_size = self.font_size.map(clamp_font_size);
        if self
            .font_family
            .as_deref()
            .is_some_and(|family| family.trim().is_empty())
        {
            self.font_family = None;
        }
    }

    /// Choose a font. `family: None` returns to the theme's font. The size is clamped.
    pub fn set_font(&mut self, family: Option<String>, size: f32) {
        self.font_family = family;
        self.font_size = Some(clamp_font_size(size));
    }
}

fn clamp_font_size(size: f32) -> f32 {
    if size.is_nan() {
        DEFAULT_FONT_SIZE
    } else {
        size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontSizeError;

impl fmt::Display for FontSizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&tf(
            "font.size_error",
            &[
                ("min", &(MIN_FONT_SIZE as u32)),
                ("max", &(MAX_FONT_SIZE as u32)),
            ],
        ))
    }
}

/// Parse the Font dialog's size field.
pub fn parse_font_size(input: &str) -> Result<f32, FontSizeError> {
    let size: f32 = input.trim().parse().map_err(|_| FontSizeError)?;
    if size.is_finite() && (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&size) {
        Ok(size)
    } else {
        Err(FontSizeError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_notepad() {
        let prefs = Preferences::default();
        assert!(!prefs.word_wrap());
        assert!(prefs.show_status_bar());
        assert_eq!((prefs.font_family(), prefs.font_size()), (None, None));
    }

    #[test]
    fn toggles_flip_back_and_forth() {
        let mut prefs = Preferences::default();
        prefs.toggle_word_wrap();
        prefs.toggle_status_bar();
        assert!(prefs.word_wrap());
        assert!(!prefs.show_status_bar());
        prefs.toggle_word_wrap();
        assert!(!prefs.word_wrap());
    }

    #[test]
    fn set_font_clamps_the_size() {
        let mut prefs = Preferences::default();
        prefs.set_font(Some("Courier New".into()), 1000.0);
        assert_eq!(prefs.font_family(), Some("Courier New"));
        assert_eq!(prefs.font_size(), Some(MAX_FONT_SIZE));
        prefs.set_font(None, 0.5);
        assert_eq!(prefs.font_family(), None);
        assert_eq!(prefs.font_size(), Some(MIN_FONT_SIZE));
        prefs.set_font(None, f32::NAN);
        assert_eq!(prefs.font_size(), Some(DEFAULT_FONT_SIZE));
    }

    #[test]
    fn sanitize_repairs_out_of_range_values() {
        let mut prefs: Preferences =
            serde_json::from_str(r#"{"font_family":"  ","font_size":9999}"#).unwrap();
        prefs.sanitize();
        assert_eq!(prefs.font_family(), None);
        assert_eq!(prefs.font_size(), Some(MAX_FONT_SIZE));
    }

    #[test]
    fn missing_fields_use_defaults() {
        let prefs: Preferences = serde_json::from_str(r#"{"word_wrap":true}"#).unwrap();
        assert!(prefs.word_wrap());
        assert!(prefs.show_status_bar());
    }

    #[test]
    fn parses_valid_sizes() {
        assert_eq!(parse_font_size("12"), Ok(12.0));
        assert_eq!(parse_font_size(" 10.5 "), Ok(10.5));
        assert_eq!(parse_font_size("6"), Ok(6.0));
        assert_eq!(parse_font_size("96"), Ok(96.0));
    }

    #[test]
    fn rejects_invalid_sizes() {
        for input in ["", "abc", "5", "97", "-3", "NaN", "inf"] {
            assert_eq!(parse_font_size(input), Err(FontSizeError), "{input:?}");
        }
    }
}
