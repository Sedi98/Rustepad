//! Document metadata, independent of GPUI. The text itself lives in the editor state.
//!
//! Dirtiness is tracked as a revision counter instead of a flag: every edit bumps `revision`,
//! and a save records the revision it wrote. An edit made while an asynchronous save is in
//! flight therefore leaves the document dirty instead of being silently marked as saved.

use std::path::{Path, PathBuf};

use crate::encoding::FileEncoding;
use crate::line_ending::LineEnding;

pub const APP_NAME: &str = "Rustepad";
const UNTITLED: &str = "Untitled";

#[derive(Debug, Default)]
pub struct Document {
    path: Option<PathBuf>,
    encoding: FileEncoding,
    line_ending: LineEnding,
    revision: u64,
    saved_revision: u64,
}

impl Document {
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn encoding(&self) -> FileEncoding {
        self.encoding
    }

    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    /// Record one user edit.
    pub fn note_edit(&mut self) {
        self.revision += 1;
    }

    /// The text of `revision` was written to `path`.
    pub fn mark_saved(&mut self, path: PathBuf, revision: u64) {
        self.path = Some(path);
        self.saved_revision = revision;
    }

    /// Change the encoding the next save will use. The file on disk no longer matches, so this
    /// counts as an edit.
    pub fn set_encoding(&mut self, encoding: FileEncoding) {
        if self.encoding != encoding {
            self.encoding = encoding;
            self.revision += 1;
        }
    }

    /// Change the line endings the next save will use; counts as an edit like `set_encoding`.
    pub fn set_line_ending(&mut self, line_ending: LineEnding) {
        if self.line_ending != line_ending {
            self.line_ending = line_ending;
            self.revision += 1;
        }
    }

    /// A file was loaded into the editor.
    pub fn loaded(&mut self, path: PathBuf, encoding: FileEncoding, line_ending: LineEnding) {
        self.path = Some(path);
        self.encoding = encoding;
        self.line_ending = line_ending;
        self.revision += 1;
        self.saved_revision = self.revision;
    }

    /// Back to a new, empty, unsaved document.
    pub fn reset(&mut self) {
        self.path = None;
        self.encoding = FileEncoding::default();
        self.line_ending = LineEnding::default();
        self.revision += 1;
        self.saved_revision = self.revision;
    }

    pub fn display_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| UNTITLED.to_owned())
    }

    /// Window title, e.g. `*notes.txt - Rustepad` (the `*` marks unsaved changes, as in Notepad).
    pub fn window_title(&self) -> String {
        let marker = if self.is_dirty() { "*" } else { "" };
        format!("{marker}{} - {APP_NAME}", self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_is_untitled_and_clean() {
        let doc = Document::default();
        assert_eq!(doc.window_title(), "Untitled - Rustepad");
        assert!(!doc.is_dirty());
    }

    #[test]
    fn editing_marks_dirty_in_title() {
        let mut doc = Document::default();
        doc.note_edit();
        assert!(doc.is_dirty());
        assert_eq!(doc.window_title(), "*Untitled - Rustepad");
    }

    #[test]
    fn saving_sets_name_and_clears_dirty() {
        let mut doc = Document::default();
        doc.note_edit();
        doc.mark_saved(PathBuf::from("dir").join("notes.txt"), doc.revision());
        assert!(!doc.is_dirty());
        assert_eq!(doc.window_title(), "notes.txt - Rustepad");
    }

    #[test]
    fn edit_during_save_keeps_document_dirty() {
        let mut doc = Document::default();
        doc.note_edit();
        let written = doc.revision();
        doc.note_edit(); // typed while the write was in flight
        doc.mark_saved(PathBuf::from("a.txt"), written);
        assert!(doc.is_dirty());
    }

    #[test]
    fn loading_a_file_is_clean_and_keeps_its_format() {
        let mut doc = Document::default();
        doc.note_edit();
        doc.loaded(
            PathBuf::from("a.txt"),
            FileEncoding::Utf16Le,
            LineEnding::Crlf,
        );
        assert!(!doc.is_dirty());
        assert_eq!(doc.encoding(), FileEncoding::Utf16Le);
        assert_eq!(doc.line_ending(), LineEnding::Crlf);
    }

    #[test]
    fn changing_format_makes_the_document_dirty_only_when_it_differs() {
        let mut doc = Document::default();
        doc.set_encoding(doc.encoding());
        doc.set_line_ending(doc.line_ending());
        assert!(!doc.is_dirty());
        doc.set_encoding(FileEncoding::Utf16Le);
        assert!(doc.is_dirty());
        assert_eq!(doc.encoding(), FileEncoding::Utf16Le);

        let mut doc = Document::default();
        doc.set_line_ending(LineEnding::Cr);
        assert!(doc.is_dirty());
    }

    #[test]
    fn reset_returns_to_clean_untitled() {
        let mut doc = Document::default();
        doc.loaded(PathBuf::from("a.txt"), FileEncoding::Ansi, LineEnding::Cr);
        doc.note_edit();
        doc.reset();
        assert!(!doc.is_dirty());
        assert!(doc.path().is_none());
        assert_eq!(doc.encoding(), FileEncoding::default());
        assert_eq!(doc.window_title(), "Untitled - Rustepad");
    }
}
