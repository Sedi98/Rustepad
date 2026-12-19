//! The Find/Replace panel between the menu bar and the editor: state, search cache and widgets.

use std::ops::Range;

use cpui::{IconName, Key, Ui};

use crate::find::{Matcher, SearchOptions};
use crate::i18n::t;

/// Matches highlighted in the editor at most; counting stops there too.
pub const MAX_MATCHES: usize = 5000;

/// What the user asked for in the panel this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelEvent {
    Next,
    Previous,
    /// The query or an option changed: select the first match after the caret.
    Refresh,
    Replace,
    ReplaceAll,
    Close,
}

#[derive(Default)]
pub struct FindPanel {
    open: bool,
    replace_mode: bool,
    query: String,
    replacement: String,
    options: SearchOptions,
    /// Which field to focus in the next frame.
    focus: Option<Field>,
    compiled: Option<Compiled>,
    cache: Option<MatchCache>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Query,
    Replacement,
}

struct Compiled {
    query: String,
    options: SearchOptions,
    matcher: Result<Option<Matcher>, String>,
}

struct MatchCache {
    revision: u64,
    len: usize,
    query: String,
    options: SearchOptions,
    matches: Vec<Range<usize>>,
}

impl FindPanel {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn has_query(&self) -> bool {
        !self.query.is_empty()
    }

    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// Show the panel (Ctrl+F / Ctrl+H), optionally with the replace row, and put the caret in
    /// the search field. A short single-line selection becomes the query.
    pub fn open(&mut self, replace: bool, selected: Option<&str>) {
        self.open = true;
        self.replace_mode |= replace;
        if let Some(text) = selected
            && !text.is_empty()
            && !text.contains('\n')
        {
            self.query = text.to_owned();
        }
        self.focus = Some(Field::Query);
    }

    pub fn close(&mut self) {
        self.open = false;
        self.cache = None;
    }

    /// The compiled search, or the message about an invalid regular expression.
    pub fn matcher(&mut self) -> Result<Option<&Matcher>, &str> {
        let stale = self
            .compiled
            .as_ref()
            .is_none_or(|c| c.query != self.query || c.options != self.options);
        if stale {
            self.compiled = Some(Compiled {
                query: self.query.clone(),
                options: self.options,
                matcher: Matcher::new(&self.query, self.options),
            });
        }
        match &self.compiled.as_ref().expect("compiled above").matcher {
            Ok(matcher) => Ok(matcher.as_ref()),
            Err(message) => Err(message),
        }
    }

    /// The matches in `text` (at most [`MAX_MATCHES`]), recomputed only when the text, the query
    /// or an option changed. Empty while the panel is closed.
    pub fn matches(&mut self, text: &str, revision: u64) -> &[Range<usize>] {
        if !self.open {
            return &[];
        }
        let fresh = self.cache.as_ref().is_some_and(|cache| {
            cache.revision == revision
                && cache.len == text.len()
                && cache.query == self.query
                && cache.options == self.options
        });
        if !fresh {
            let matches = match self.matcher() {
                Ok(Some(matcher)) => matcher.matches(text, MAX_MATCHES),
                _ => Vec::new(),
            };
            self.cache = Some(MatchCache {
                revision,
                len: text.len(),
                query: self.query.clone(),
                options: self.options,
                matches,
            });
        }
        &self.cache.as_ref().expect("cached above").matches
    }

    /// Declare the panel. `counter` is the "3 of 12" text; returns what was asked for.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        counter: &str,
        invalid: Option<&str>,
    ) -> Vec<PanelEvent> {
        let mut events = Vec::new();
        if !self.open {
            return events;
        }
        let danger = ui.theme().danger;
        ui.column().px(8).py(4).gap(4).children(|ui| {
            ui.row().gap(6).children(|ui| {
                let mut replace = self.replace_mode;
                let icon = if replace {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                };
                if ui
                    .button(t("find.toggle_replace"))
                    .icon(icon)
                    .ghost()
                    .icon_only()
                    .small()
                    .tooltip(t("find.toggle_replace"))
                    .clicked()
                {
                    replace = !replace;
                }
                self.replace_mode = replace;

                let query = ui
                    .text_input(&mut self.query)
                    .placeholder(t("find.find"))
                    .aria_label(t("find.find"))
                    .w(260)
                    .small()
                    .autofocus()
                    .response();
                if self.focus == Some(Field::Query) {
                    ui.focus(&query);
                    ui.select_text(&query, 0..self.query.len());
                    self.focus = None;
                }
                if query.changed() {
                    events.push(PanelEvent::Refresh);
                }
                if ui.key_pressed_on(&query, Key::Enter) {
                    events.push(if ui.input().shift {
                        PanelEvent::Previous
                    } else {
                        PanelEvent::Next
                    });
                }
                if ui.key_pressed_on(&query, Key::Escape) {
                    events.push(PanelEvent::Close);
                }

                let mut changed = false;
                changed |= ui
                    .toggle(&mut self.options.match_case, "Aa")
                    .small()
                    .changed();
                changed |= ui
                    .toggle(&mut self.options.whole_word, "ab")
                    .small()
                    .changed();
                changed |= ui.toggle(&mut self.options.regex, ".*").small().changed();
                if changed {
                    events.push(PanelEvent::Refresh);
                }

                if let Some(message) = invalid {
                    ui.text(message).text_sm().text_color(danger);
                } else if !counter.is_empty() {
                    ui.text(counter).text_sm().muted();
                }
                ui.spacer();
                if ui
                    .button(t("find.previous"))
                    .icon(IconName::ChevronUp)
                    .ghost()
                    .icon_only()
                    .small()
                    .tooltip(t("find.previous"))
                    .clicked()
                {
                    events.push(PanelEvent::Previous);
                }
                if ui
                    .button(t("find.next"))
                    .icon(IconName::ChevronDown)
                    .ghost()
                    .icon_only()
                    .small()
                    .tooltip(t("find.next"))
                    .clicked()
                {
                    events.push(PanelEvent::Next);
                }
                if ui
                    .button(t("common.close"))
                    .icon(IconName::Close)
                    .ghost()
                    .icon_only()
                    .small()
                    .tooltip(t("common.close"))
                    .clicked()
                {
                    events.push(PanelEvent::Close);
                }
            });
            if self.replace_mode {
                ui.row().gap(6).children(|ui| {
                    // Lines up with the search field, below the chevron button.
                    ui.row().w(28).children(|_| {});
                    let replacement = ui
                        .text_input(&mut self.replacement)
                        .placeholder(t("find.replace"))
                        .aria_label(t("find.replace_with"))
                        .w(260)
                        .small()
                        .response();
                    if self.focus == Some(Field::Replacement) {
                        ui.focus(&replacement);
                        self.focus = None;
                    }
                    if ui.key_pressed_on(&replacement, Key::Enter) {
                        events.push(PanelEvent::Replace);
                    }
                    if ui.key_pressed_on(&replacement, Key::Escape) {
                        events.push(PanelEvent::Close);
                    }
                    if ui.button(t("find.replace")).small().clicked() {
                        events.push(PanelEvent::Replace);
                    }
                    if ui.button(t("find.replace_all")).small().clicked() {
                        events.push(PanelEvent::ReplaceAll);
                    }
                });
            }
        });
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_are_cached_until_the_text_changes() {
        let mut panel = FindPanel::default();
        panel.open(false, None);
        panel.query = "a".into();
        assert_eq!(panel.matches("banana", 1).len(), 3);
        // Same revision and length: the cached list is returned even for other text.
        assert_eq!(panel.matches("bbbbbb", 1).len(), 3);
        assert_eq!(panel.matches("bbbbbb", 2).len(), 0);
    }

    #[test]
    fn closed_panel_has_no_matches() {
        let mut panel = FindPanel {
            query: "a".into(),
            ..Default::default()
        };
        assert!(panel.matches("banana", 1).is_empty());
    }

    #[test]
    fn selection_becomes_the_query_only_when_it_is_one_line() {
        let mut panel = FindPanel::default();
        panel.open(false, Some("word"));
        assert_eq!(panel.query, "word");
        panel.open(false, Some("two\nlines"));
        assert_eq!(panel.query, "word");
        panel.open(false, Some(""));
        assert_eq!(panel.query, "word");
    }

    #[test]
    fn an_invalid_regex_reports_a_message() {
        let mut panel = FindPanel::default();
        panel.options.regex = true;
        panel.query = "(".into();
        assert!(panel.matcher().is_err());
        panel.query = "a".into();
        assert!(matches!(panel.matcher(), Ok(Some(_))));
        panel.query.clear();
        assert!(matches!(panel.matcher(), Ok(None)));
    }
}
