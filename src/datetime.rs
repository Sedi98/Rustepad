//! Text inserted by Edit ▸ Time/Date (F5). Independent of GPUI.

use jiff::civil::DateTime;

/// `HH:MM YYYY-MM-DD`: time first, then date, like Notepad. The date is ISO 8601 because a
/// portable, locale-aware short date is not available on every platform.
pub fn stamp(now: DateTime) -> String {
    now.strftime("%H:%M %Y-%m-%d").to_string()
}

/// The stamp for the current local time.
pub fn stamp_now() -> String {
    stamp(jiff::ZonedDateTime::now().datetime())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn time_comes_first_then_date() {
        assert_eq!(
            stamp(date(2026, 12, 19).at(14, 5, 59, 0)),
            "14:05 2026-12-19"
        );
    }

    #[test]
    fn midnight_and_single_digits_are_zero_padded() {
        assert_eq!(stamp(date(2026, 1, 2).at(0, 0, 0, 0)), "00:00 2026-01-02");
    }
}
