//! Go To Line input handling. Independent of GPUI.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoToError {
    NotANumber,
    OutOfRange { total: usize },
}

impl fmt::Display for GoToError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GoToError::NotANumber => f.write_str("Enter a line number."),
            GoToError::OutOfRange { total } => {
                write!(f, "The line number must be between 1 and {total}.")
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
}
