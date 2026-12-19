//! File encoding detection, decoding and encoding. Independent of GPUI.
//!
//! Mirrors MS Notepad (`notepad.c fDetermineFileType`, `nputf.c`) with two deliberate,
//! cross-platform differences:
//! - "ANSI" is always windows-1252 (Notepad uses the machine's `GetACP()` code page).
//! - Pure-ASCII data is detected as UTF-8 (Notepad: ANSI), so typing a non-ASCII character
//!   later does not silently turn into a lossy ANSI save. UTF-8 with and without BOM are
//!   separate encodings so a file round-trips byte for byte.

use std::fmt;

use encoding_rs::{UTF_16BE, UTF_16LE, WINDOWS_1252};

const BOM_UTF8: [u8; 3] = [0xEF, 0xBB, 0xBF];
const BOM_UTF16_LE: [u8; 2] = [0xFF, 0xFE];
const BOM_UTF16_BE: [u8; 2] = [0xFE, 0xFF];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FileEncoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    /// windows-1252
    Ansi,
}

impl FileEncoding {
    pub const ALL: [FileEncoding; 5] = [
        FileEncoding::Utf8,
        FileEncoding::Utf8Bom,
        FileEncoding::Utf16Le,
        FileEncoding::Utf16Be,
        FileEncoding::Ansi,
    ];

    /// Label shown in the status bar and the Save As encoding picker.
    pub fn label(self) -> &'static str {
        match self {
            FileEncoding::Utf8 => "UTF-8",
            FileEncoding::Utf8Bom => "UTF-8 with BOM",
            FileEncoding::Utf16Le => "UTF-16 LE",
            FileEncoding::Utf16Be => "UTF-16 BE",
            FileEncoding::Ansi => "ANSI",
        }
    }
}

/// Text that cannot be represented in the chosen encoding (only possible for `Ansi`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnmappableChars;

impl fmt::Display for UnmappableChars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the text contains characters that the chosen encoding cannot store")
    }
}

impl std::error::Error for UnmappableChars {}

/// Guess the encoding of `bytes`: BOM first, then BOM-less UTF-16, then UTF-8, else ANSI.
pub fn detect(bytes: &[u8]) -> FileEncoding {
    if bytes.starts_with(&BOM_UTF8) {
        FileEncoding::Utf8Bom
    } else if bytes.starts_with(&BOM_UTF16_LE) {
        FileEncoding::Utf16Le
    } else if bytes.starts_with(&BOM_UTF16_BE) {
        FileEncoding::Utf16Be
    } else if let Some(utf16) = sniff_utf16_without_bom(bytes) {
        utf16
    } else if std::str::from_utf8(bytes).is_ok() {
        FileEncoding::Utf8
    } else {
        FileEncoding::Ansi
    }
}

/// BOM-less UTF-16 heuristic. Like Notepad, require NUL bytes (Latin-script UTF-16 always has
/// them); then every NUL must sit on the same byte parity: odd offsets = LE, even offsets = BE.
/// Valid UTF-8/ANSI text virtually never contains NULs, so this does not misfire on plain text.
fn sniff_utf16_without_bom(bytes: &[u8]) -> Option<FileEncoding> {
    if bytes.len() < 2 {
        return None;
    }
    let (mut even, mut odd) = (0usize, 0usize);
    for (i, _) in bytes.iter().enumerate().filter(|(_, b)| **b == 0) {
        if i % 2 == 0 {
            even += 1;
        } else {
            odd += 1;
        }
    }
    match (even, odd) {
        (0, odd) if odd > 0 => Some(FileEncoding::Utf16Le),
        (even, 0) if even > 0 => Some(FileEncoding::Utf16Be),
        _ => None,
    }
}

/// Detect the encoding and decode. Malformed sequences become U+FFFD. The app loads through
/// [`decode_owned`]; this borrowing form is the reference the tests compare it with.
#[cfg(test)]
pub fn decode(bytes: &[u8]) -> (String, FileEncoding) {
    let encoding = detect(bytes);
    (decode_as(bytes, encoding), encoding)
}

/// Like [`decode`], but takes the bytes: valid UTF-8 (the common case) becomes the `String`
/// without a second copy of a big file.
pub fn decode_owned(mut bytes: Vec<u8>) -> (String, FileEncoding) {
    let encoding = detect(&bytes);
    if matches!(encoding, FileEncoding::Utf8 | FileEncoding::Utf8Bom) {
        if bytes.starts_with(&BOM_UTF8) {
            bytes.drain(..BOM_UTF8.len());
        }
        let text = String::from_utf8(bytes)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
        return (text, encoding);
    }
    (decode_as(&bytes, encoding), encoding)
}

/// Decode `bytes` as `encoding`, dropping a leading BOM that belongs to that encoding.
pub fn decode_as(bytes: &[u8], encoding: FileEncoding) -> String {
    match encoding {
        FileEncoding::Utf8 | FileEncoding::Utf8Bom => {
            let body = bytes.strip_prefix(&BOM_UTF8).unwrap_or(bytes);
            String::from_utf8_lossy(body).into_owned()
        }
        FileEncoding::Utf16Le => {
            let body = bytes.strip_prefix(&BOM_UTF16_LE).unwrap_or(bytes);
            UTF_16LE.decode_without_bom_handling(body).0.into_owned()
        }
        FileEncoding::Utf16Be => {
            let body = bytes.strip_prefix(&BOM_UTF16_BE).unwrap_or(bytes);
            UTF_16BE.decode_without_bom_handling(body).0.into_owned()
        }
        FileEncoding::Ansi => WINDOWS_1252
            .decode_without_bom_handling(bytes)
            .0
            .into_owned(),
    }
}

/// Encode `text`, writing the BOM that belongs to `encoding`.
pub fn encode(text: &str, encoding: FileEncoding) -> Result<Vec<u8>, UnmappableChars> {
    match encoding {
        FileEncoding::Utf8 => Ok(text.as_bytes().to_vec()),
        FileEncoding::Utf8Bom => Ok([&BOM_UTF8[..], text.as_bytes()].concat()),
        FileEncoding::Utf16Le => {
            let mut out = BOM_UTF16_LE.to_vec();
            out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
            Ok(out)
        }
        FileEncoding::Utf16Be => {
            let mut out = BOM_UTF16_BE.to_vec();
            out.extend(text.encode_utf16().flat_map(u16::to_be_bytes));
            Ok(out)
        }
        FileEncoding::Ansi => {
            let (bytes, _, had_unmappable) = WINDOWS_1252.encode(text);
            if had_unmappable {
                Err(UnmappableChars)
            } else {
                Ok(bytes.into_owned())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(text: &str, encoding: FileEncoding) {
        let bytes = encode(text, encoding).unwrap();
        assert_eq!(
            detect(&bytes),
            encoding,
            "detect after encode as {encoding:?}"
        );
        assert_eq!(decode(&bytes), (text.to_owned(), encoding));
    }

    #[test]
    fn decode_owned_matches_decode() {
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("Hi!".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        for bytes in [
            b"plain".to_vec(),
            vec![0xEF, 0xBB, 0xBF, b'h', b'i'],
            "café".as_bytes().to_vec(),
            vec![b'a', 0xE9, b'b'],
            le,
            vec![],
        ] {
            assert_eq!(decode_owned(bytes.clone()), decode(&bytes));
        }
    }

    #[test]
    fn roundtrips_with_bom_encodings() {
        for encoding in [
            FileEncoding::Utf8Bom,
            FileEncoding::Utf16Le,
            FileEncoding::Utf16Be,
        ] {
            roundtrip("Salam, dünya! ə ğ ş 😀", encoding);
        }
    }

    #[test]
    fn roundtrips_non_ascii_utf8_without_bom() {
        roundtrip("Salam, dünya! ə ğ ş 😀", FileEncoding::Utf8);
    }

    #[test]
    fn ascii_is_detected_as_utf8_not_ansi() {
        assert_eq!(detect(b"plain text"), FileEncoding::Utf8);
        assert_eq!(detect(b""), FileEncoding::Utf8);
        assert_eq!(detect(b"x"), FileEncoding::Utf8);
    }

    #[test]
    fn invalid_utf8_falls_back_to_ansi() {
        // 0xE9 = 'é' in windows-1252, a lone lead byte in UTF-8.
        let bytes = b"caf\xE9";
        assert_eq!(decode(bytes), ("café".to_owned(), FileEncoding::Ansi));
    }

    #[test]
    fn truncated_utf8_sequence_is_not_utf8() {
        // Same check as nputf.c IsTextUTF8: a sequence cut short is an error.
        assert_eq!(detect(&[b'a', 0xE2, 0x82]), FileEncoding::Ansi);
    }

    #[test]
    fn bare_continuation_byte_is_not_utf8() {
        assert_eq!(detect(&[0x80, b'a']), FileEncoding::Ansi);
    }

    #[test]
    fn utf16_without_bom_is_sniffed_by_nul_parity() {
        let le: Vec<u8> = "Hi!".encode_utf16().flat_map(u16::to_le_bytes).collect();
        let be: Vec<u8> = "Hi!".encode_utf16().flat_map(u16::to_be_bytes).collect();
        assert_eq!(decode(&le), ("Hi!".to_owned(), FileEncoding::Utf16Le));
        assert_eq!(decode(&be), ("Hi!".to_owned(), FileEncoding::Utf16Be));
    }

    #[test]
    fn plain_ascii_is_never_mistaken_for_utf16() {
        // The classic IsTextUnicode false positive that Notepad guards against.
        assert_eq!(detect(b"Bush hid the facts"), FileEncoding::Utf8);
    }

    #[test]
    fn mixed_nul_parity_is_not_utf16() {
        assert_eq!(detect(&[0, b'a', b'b', 0, 0]), FileEncoding::Utf8);
    }

    #[test]
    fn bom_is_stripped_from_decoded_text() {
        let (text, encoding) = decode(&[0xEF, 0xBB, 0xBF, b'h', b'i']);
        assert_eq!((text.as_str(), encoding), ("hi", FileEncoding::Utf8Bom));
        let (text, encoding) = decode(&[0xFF, 0xFE, b'h', 0, b'i', 0]);
        assert_eq!((text.as_str(), encoding), ("hi", FileEncoding::Utf16Le));
    }

    #[test]
    fn encode_writes_expected_boms() {
        assert_eq!(encode("a", FileEncoding::Utf8).unwrap(), b"a");
        assert_eq!(
            encode("a", FileEncoding::Utf8Bom).unwrap(),
            [0xEF, 0xBB, 0xBF, b'a']
        );
        assert_eq!(
            encode("a", FileEncoding::Utf16Le).unwrap(),
            [0xFF, 0xFE, b'a', 0]
        );
        assert_eq!(
            encode("a", FileEncoding::Utf16Be).unwrap(),
            [0xFE, 0xFF, 0, b'a']
        );
    }

    #[test]
    fn ansi_roundtrips_windows_1252_text() {
        let bytes = encode("café €", FileEncoding::Ansi).unwrap();
        assert_eq!(bytes, b"caf\xE9 \x80");
        assert_eq!(decode_as(&bytes, FileEncoding::Ansi), "café €");
    }

    #[test]
    fn ansi_rejects_unmappable_characters() {
        assert_eq!(encode("ə", FileEncoding::Ansi), Err(UnmappableChars));
    }

    #[test]
    fn odd_length_utf16_does_not_panic() {
        let (text, _) = decode(&[0xFF, 0xFE, b'a', 0, b'b']);
        assert!(text.starts_with('a'));
    }
}
