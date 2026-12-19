//! Line-ending detection and conversion. Independent of GPUI.
//!
//! The editor always holds `\n`. On load, the file's style is detected and normalized away;
//! on save, it is restored so an untouched file round-trips.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEnding {
    /// `\r\n` (Windows)
    #[cfg_attr(windows, default)]
    Crlf,
    /// `\n` (Unix, macOS)
    #[cfg_attr(not(windows), default)]
    Lf,
    /// `\r` (classic Mac)
    Cr,
}

impl LineEnding {
    pub const ALL: [LineEnding; 3] = [LineEnding::Crlf, LineEnding::Lf, LineEnding::Cr];

    /// Label shown in the status bar.
    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Crlf => "Windows (CRLF)",
            LineEnding::Lf => "Unix (LF)",
            LineEnding::Cr => "Macintosh (CR)",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            LineEnding::Crlf => "\r\n",
            LineEnding::Lf => "\n",
            LineEnding::Cr => "\r",
        }
    }
}

/// Style of the first line break in `text`; the platform default when there is none.
pub fn detect(text: &str) -> LineEnding {
    match text.find(['\r', '\n']) {
        None => LineEnding::default(),
        Some(i) => match text.as_bytes()[i] {
            b'\n' => LineEnding::Lf,
            _ if text.as_bytes().get(i + 1) == Some(&b'\n') => LineEnding::Crlf,
            _ => LineEnding::Cr,
        },
    }
}

/// Convert every `\r\n`, `\r` and `\n` to `\n`.
pub fn normalize(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_owned();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Same as [`normalize`], but reuses the buffer: a big file is not copied again. `\r\n` and `\r`
/// become `\n` in place (the result is never longer, and only ASCII bytes are touched).
pub fn normalize_owned(text: String) -> String {
    if !text.contains('\r') {
        return text;
    }
    let mut bytes = text.into_bytes();
    let mut write = 0;
    let mut read = 0;
    while read < bytes.len() {
        let byte = bytes[read];
        read += 1;
        if byte == b'\r' {
            if bytes.get(read) == Some(&b'\n') {
                read += 1;
            }
            bytes[write] = b'\n';
        } else {
            bytes[write] = byte;
        }
        write += 1;
    }
    bytes.truncate(write);
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Convert `\n`-only text to `ending`.
pub fn apply(text: &str, ending: LineEnding) -> String {
    match ending {
        LineEnding::Lf => text.to_owned(),
        _ => text.replace('\n', ending.as_str()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_each_style() {
        assert_eq!(detect("a\r\nb"), LineEnding::Crlf);
        assert_eq!(detect("a\nb"), LineEnding::Lf);
        assert_eq!(detect("a\rb"), LineEnding::Cr);
        assert_eq!(detect("one line"), LineEnding::default());
    }

    #[test]
    fn first_break_decides_for_mixed_files() {
        assert_eq!(detect("a\nb\r\nc"), LineEnding::Lf);
        assert_eq!(detect("a\r\nb\nc"), LineEnding::Crlf);
    }

    #[test]
    fn normalize_handles_all_styles() {
        assert_eq!(normalize("a\r\nb\rc\nd"), "a\nb\nc\nd");
        assert_eq!(normalize("a\r\n\r\nb"), "a\n\nb");
    }

    #[test]
    fn normalize_owned_matches_normalize() {
        for text in [
            "a\r\nb\rc\nd",
            "a\r\n\r\nb",
            "\r",
            "\r\r\n",
            "é\r\nü\r",
            "plain",
            "",
        ] {
            assert_eq!(normalize_owned(text.to_owned()), normalize(text));
        }
    }

    #[test]
    fn roundtrip_restores_original() {
        for (text, ending) in [
            ("a\r\nb\r\n", LineEnding::Crlf),
            ("a\nb\n", LineEnding::Lf),
            ("a\rb\r", LineEnding::Cr),
        ] {
            assert_eq!(detect(text), ending);
            assert_eq!(apply(&normalize(text), ending), text);
        }
    }

    #[test]
    fn apply_converts_to_crlf() {
        assert_eq!(apply("a\nb", LineEnding::Crlf), "a\r\nb");
    }
}
