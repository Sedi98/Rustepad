//! Go To Line input handling and caret-position arithmetic. No UI types.

use std::fmt;

use crate::i18n::{t, tf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoToError {
    NotANumber,
    OutOfRange { total: usize },
}

impl fmt::Display for GoToError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GoToError::NotANumber => f.write_str(t("goto.not_a_number")),
            GoToError::OutOfRange { total } => {
                f.write_str(&tf("goto.out_of_range", &[("total", total)]))
            }
        }
    }
}

/// Number of lines in `text`; an empty document has one line.
pub fn line_count(text: &str) -> usize {
    text.matches('\n').count() + 1
}

/// Parse the user's 1-based line number into a 0-based line index.
pub fn parse_line(input: &str, total_lines: usize) -> Result<usize, GoToError> {
    let line: usize = input.trim().parse().map_err(|_| GoToError::NotANumber)?;
    if (1..=total_lines).contains(&line) {
        Ok(line - 1)
    } else {
        Err(GoToError::OutOfRange { total: total_lines })
    }
}

/// Byte offset at which the 0-based `line` starts; the end of the text for a line past the last.
pub fn line_start(text: &str, line: usize) -> usize {
    if line == 0 {
        return 0;
    }
    text.match_indices('\n')
        .nth(line - 1)
        .map_or(text.len(), |(at, _)| at + 1)
}

/// 1-based line and column of the byte offset `caret`, as shown in the status bar. The column
/// counts characters, not bytes.
pub fn line_column(text: &str, caret: usize) -> (usize, usize) {
    let mut caret = caret.min(text.len());
    while !text.is_char_boundary(caret) {
        caret -= 1;
    }
    let before = &text[..caret];
    let line = before.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    (line, before[start..].chars().count() + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines() {
        assert_eq!(line_count(""), 1);
        assert_eq!(line_count("a"), 1);
        assert_eq!(line_count("a\nb"), 2);
        assert_eq!(line_count("a\n"), 2);
    }

    #[test]
    fn converts_to_zero_based() {
        assert_eq!(parse_line("1", 3), Ok(0));
        assert_eq!(parse_line(" 3 ", 3), Ok(2));
    }

    #[test]
    fn rejects_out_of_range() {
        assert_eq!(parse_line("0", 3), Err(GoToError::OutOfRange { total: 3 }));
        assert_eq!(parse_line("4", 3), Err(GoToError::OutOfRange { total: 3 }));
    }

    #[test]
    fn rejects_non_numbers() {
        for input in ["", "  ", "x", "-1", "1.5", "99999999999999999999999"] {
            assert_eq!(
                parse_line(input, 3),
                Err(GoToError::NotANumber),
                "{input:?}"
            );
        }
    }

    #[test]
    fn finds_where_a_line_starts() {
        let text = "ab\ncd\n\nef";
        assert_eq!(line_start(text, 0), 0);
        assert_eq!(line_start(text, 1), 3);
        assert_eq!(line_start(text, 2), 6);
        assert_eq!(line_start(text, 3), 7);
        assert_eq!(line_start(text, 9), text.len());
    }

    #[test]
    fn line_and_column_are_one_based_and_count_characters() {
        let text = "ab\nécd\n";
        assert_eq!(line_column(text, 0), (1, 1));
        assert_eq!(line_column(text, 2), (1, 3));
        assert_eq!(line_column(text, 3), (2, 1));
        assert_eq!(line_column(text, 5), (2, 2));
        assert_eq!(line_column(text, 6), (2, 3));
        assert_eq!(line_column(text, text.len()), (3, 1));
        // Inside a character: rounds down to its start.
        assert_eq!(line_column(text, 4), (2, 1));
    }
}
