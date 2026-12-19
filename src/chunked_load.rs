//! Progressive loading of big documents.
//!
//! Replacing the editor's text costs about 55 µs per line on Windows (the editor measures every
//! line with DirectWrite on the UI thread). `set_value` on a 200k-line file therefore froze the
//! window for 12 s and peaked at 1.2 GB. Putting the first lines in at once and appending the
//! rest in short steps shows the beginning of the file immediately and keeps the window
//! responsive; the cost per line is the same, only it no longer blocks.
//!
//! This module holds the pure parts: where to cut the text and how big the next step is.

use std::time::Duration;

/// Documents with fewer lines than this are loaded in one go (≈ 0.3 s at worst).
pub const MIN_LINES_FOR_PROGRESSIVE: usize = 5_000;

/// Lines in the first step, the part the user sees straight away.
pub const FIRST_STEP_LINES: usize = 500;

/// How long one step should block the UI. Short enough for typing and scrolling to feel live.
const TARGET_STEP: Duration = Duration::from_millis(20);

const MIN_STEP_LINES: usize = 100;
const MAX_STEP_LINES: usize = 100_000;

/// A step may grow by at most this factor, so one fast step (a cached or monospace font) cannot
/// lead to a huge, blocking next one.
const MAX_GROWTH: usize = 4;

/// Pause between two steps, so the window can paint and handle input.
pub const PAUSE_BETWEEN_STEPS: Duration = Duration::from_millis(1);

/// Number of lines in `text`, counting a last line without a line break.
pub fn count_lines(text: &str) -> usize {
    let breaks = text.bytes().filter(|&byte| byte == b'\n').count();
    breaks + usize::from(!text.is_empty() && !text.ends_with('\n'))
}

/// End (byte offset) of the step that starts at `start` and holds at most `lines` lines. A step
/// always ends after a line break or at the end of the text, never inside a line.
pub fn step_end(text: &str, start: usize, lines: usize) -> usize {
    let rest = &text.as_bytes()[start..];
    let mut end = 0;
    for _ in 0..lines.max(1) {
        match rest[end..].iter().position(|&byte| byte == b'\n') {
            Some(offset) => end += offset + 1,
            None => return text.len(),
        }
    }
    start + end
}

/// Size of the next step, given the size of the last one and how long it took.
pub fn next_step_lines(last_lines: usize, took: Duration) -> usize {
    let took = took.as_secs_f64().max(0.000_1);
    let wanted = (last_lines as f64 * TARGET_STEP.as_secs_f64() / took) as usize;
    wanted
        .min(last_lines.saturating_mul(MAX_GROWTH))
        .clamp(MIN_STEP_LINES, MAX_STEP_LINES)
}

/// Percentage of `total` that `loaded` covers, for the status bar.
pub fn percent(loaded: usize, total: usize) -> u8 {
    if total == 0 {
        return 100;
    }
    (loaded.min(total) as u128 * 100 / total as u128) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_with_and_without_a_final_break() {
        assert_eq!(count_lines(""), 0);
        assert_eq!(count_lines("a"), 1);
        assert_eq!(count_lines("a\n"), 1);
        assert_eq!(count_lines("a\nb"), 2);
        assert_eq!(count_lines("a\n\nb\n"), 3);
    }

    #[test]
    fn steps_end_after_a_line_break() {
        let text = "one\ntwo\nthree\nfour";
        assert_eq!(&text[..step_end(text, 0, 1)], "one\n");
        assert_eq!(&text[..step_end(text, 0, 2)], "one\ntwo\n");
        assert_eq!(step_end(text, 0, 3), "one\ntwo\nthree\n".len());
    }

    #[test]
    fn the_last_step_ends_at_the_end_of_the_text() {
        let text = "one\ntwo\nthree";
        assert_eq!(step_end(text, 0, 10), text.len());
        assert_eq!(step_end(text, 8, 1), text.len());
        assert_eq!(step_end("a\n", 0, 5), 2);
    }

    #[test]
    fn a_step_holds_at_least_one_line() {
        assert_eq!(step_end("a\nb\n", 0, 0), 2);
    }

    #[test]
    fn steps_cover_the_text_exactly_once() {
        let text: String = (0..1234).map(|i| format!("line {i}\n")).collect();
        let (mut start, mut joined) = (0, String::new());
        while start < text.len() {
            let end = step_end(&text, start, 77);
            assert!(end > start);
            joined.push_str(&text[start..end]);
            start = end;
        }
        assert_eq!(joined, text);
    }

    #[test]
    fn multibyte_text_is_never_cut_inside_a_character() {
        let text = "Azərbaycan\nüğşiöç\n日本語\n";
        let mut start = 0;
        while start < text.len() {
            start = step_end(text, start, 1);
            assert!(text.is_char_boundary(start));
        }
    }

    #[test]
    fn a_slow_step_shrinks_the_next_and_a_fast_one_grows_it() {
        assert!(next_step_lines(500, Duration::from_millis(80)) < 500);
        assert!(next_step_lines(500, Duration::from_millis(5)) > 500);
    }

    #[test]
    fn growth_and_size_are_bounded() {
        assert_eq!(next_step_lines(500, Duration::ZERO), 2_000);
        assert_eq!(
            next_step_lines(MAX_STEP_LINES, Duration::ZERO),
            MAX_STEP_LINES
        );
        assert_eq!(
            next_step_lines(500, Duration::from_secs(60)),
            MIN_STEP_LINES
        );
    }

    #[test]
    fn percent_is_clamped() {
        assert_eq!(percent(0, 100), 0);
        assert_eq!(percent(50, 100), 50);
        assert_eq!(percent(150, 100), 100);
        assert_eq!(percent(0, 0), 100);
    }
}
