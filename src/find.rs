//! Search logic of the Find/Replace panel: plain text or regular expressions, match case, whole
//! word, wrap-around. No UI types, so it is unit-tested on its own.

use std::borrow::Cow;
use std::ops::Range;

use regex::{NoExpand, Regex, RegexBuilder};

/// What the user ticked next to the search field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchOptions {
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
}

/// A compiled search. Created with [`Matcher::new`].
#[derive(Debug, Clone)]
pub struct Matcher {
    regex: Regex,
    literal: bool,
}

impl Matcher {
    /// `Ok(None)` for an empty query (nothing to search for), `Err` with a short message for a
    /// regular expression that does not compile.
    pub fn new(query: &str, options: SearchOptions) -> Result<Option<Matcher>, String> {
        if query.is_empty() {
            return Ok(None);
        }
        let mut pattern = if options.regex {
            query.to_owned()
        } else {
            regex::escape(query)
        };
        if options.whole_word {
            pattern = format!(r"\b(?:{pattern})\b");
        }
        RegexBuilder::new(&pattern)
            .case_insensitive(!options.match_case)
            .multi_line(true)
            .build()
            .map(|regex| {
                Some(Matcher {
                    regex,
                    literal: !options.regex,
                })
            })
            .map_err(|error| short_error(&error.to_string()))
    }

    /// First non-empty match starting at or after `from`, wrapping around to the start of the
    /// text. `None` when there is no match at all.
    pub fn find_from(&self, text: &str, from: usize) -> Option<Range<usize>> {
        let from = floor_boundary(text, from);
        self.first_at(text, from).or_else(|| {
            if from > 0 {
                self.first_at(text, 0)
            } else {
                None
            }
        })
    }

    /// Last non-empty match that starts before `before`, wrapping around to the end of the text.
    pub fn find_before(&self, text: &str, before: usize) -> Option<Range<usize>> {
        let before = floor_boundary(text, before);
        let mut last_before = None;
        let mut last = None;
        for found in self.regex.find_iter(text) {
            if found.is_empty() {
                continue;
            }
            let range = found.range();
            if range.start < before {
                last_before = Some(range.clone());
            }
            last = Some(range);
        }
        last_before.or(last)
    }

    /// The matches in order, at most `limit` of them.
    pub fn matches(&self, text: &str, limit: usize) -> Vec<Range<usize>> {
        self.regex
            .find_iter(text)
            .filter(|found| !found.is_empty())
            .take(limit)
            .map(|found| found.range())
            .collect()
    }

    /// The text that replaces the match `range` (which must come from this matcher). In regular
    /// expression mode `$1` and `${name}` refer to capture groups.
    pub fn replacement_for(&self, text: &str, range: &Range<usize>, replacement: &str) -> String {
        if self.literal {
            return replacement.to_owned();
        }
        match self.regex.captures_at(text, range.start) {
            Some(captures) if captures.get(0).is_some_and(|m| m.range() == *range) => {
                let mut expanded = String::new();
                captures.expand(replacement, &mut expanded);
                expanded
            }
            _ => replacement.to_owned(),
        }
    }

    /// `text` with every match replaced, and how many there were.
    pub fn replace_all(&self, text: &str, replacement: &str) -> (String, usize) {
        let count = self
            .regex
            .find_iter(text)
            .filter(|found| !found.is_empty())
            .count();
        if count == 0 {
            return (text.to_owned(), 0);
        }
        let replaced = if self.literal {
            self.regex.replace_all(text, NoExpand(replacement))
        } else {
            self.regex.replace_all(text, replacement)
        };
        let replaced = match replaced {
            Cow::Borrowed(same) => same.to_owned(),
            Cow::Owned(new) => new,
        };
        (replaced, count)
    }

    fn first_at(&self, text: &str, from: usize) -> Option<Range<usize>> {
        let mut at = from;
        while at <= text.len() {
            let found = self.regex.find_at(text, at)?;
            if !found.is_empty() {
                return Some(found.range());
            }
            at = next_boundary(text, found.end().max(at));
        }
        None
    }
}

fn floor_boundary(text: &str, mut at: usize) -> usize {
    at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

fn next_boundary(text: &str, at: usize) -> usize {
    let mut next = at + 1;
    while next < text.len() && !text.is_char_boundary(next) {
        next += 1;
    }
    next
}

/// The first line of a regex error is the useful one.
fn short_error(message: &str) -> String {
    message
        .lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("error: "))
        .unwrap_or_else(|| {
            message
                .lines()
                .next()
                .unwrap_or(crate::i18n::t("error.invalid_expression"))
        })
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(query: &str) -> Matcher {
        Matcher::new(query, SearchOptions::default())
            .unwrap()
            .unwrap()
    }

    #[test]
    fn empty_query_is_no_search() {
        assert!(
            Matcher::new("", SearchOptions::default())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn ignores_case_unless_asked() {
        let text = "Foo foo FOO";
        assert_eq!(plain("foo").matches(text, 10).len(), 3);
        let strict = Matcher::new(
            "foo",
            SearchOptions {
                match_case: true,
                ..Default::default()
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(strict.matches(text, 10), vec![4..7]);
    }

    #[test]
    fn plain_text_is_not_a_pattern() {
        assert_eq!(plain("a.c").matches("abc a.c", 10), vec![4..7]);
    }

    #[test]
    fn whole_word_skips_longer_words() {
        let words = Matcher::new(
            "cat",
            SearchOptions {
                whole_word: true,
                ..Default::default()
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(words.matches("cat concat cat.", 10), vec![0..3, 11..14]);
    }

    #[test]
    fn regex_mode_and_errors() {
        let options = SearchOptions {
            regex: true,
            ..Default::default()
        };
        let digits = Matcher::new(r"\d+", options).unwrap().unwrap();
        assert_eq!(digits.matches("a12 b3", 10), vec![1..3, 5..6]);
        assert!(Matcher::new("(", options).is_err());
    }

    #[test]
    fn caret_and_dollar_match_per_line() {
        let options = SearchOptions {
            regex: true,
            ..Default::default()
        };
        let starts = Matcher::new("^x", options).unwrap().unwrap();
        assert_eq!(starts.matches("x\nx\ny", 10), vec![0..1, 2..3]);
    }

    #[test]
    fn find_from_wraps_around() {
        let m = plain("ab");
        let text = "ab..ab";
        assert_eq!(m.find_from(text, 0), Some(0..2));
        assert_eq!(m.find_from(text, 1), Some(4..6));
        assert_eq!(m.find_from(text, 5), Some(0..2));
        assert_eq!(plain("zz").find_from(text, 0), None);
    }

    #[test]
    fn find_before_wraps_around() {
        let m = plain("ab");
        let text = "ab..ab";
        assert_eq!(m.find_before(text, 6), Some(4..6));
        assert_eq!(m.find_before(text, 4), Some(0..2));
        assert_eq!(m.find_before(text, 0), Some(4..6));
    }

    #[test]
    fn empty_regex_matches_are_skipped() {
        let options = SearchOptions {
            regex: true,
            ..Default::default()
        };
        let m = Matcher::new("x*", options).unwrap().unwrap();
        assert_eq!(m.find_from("abxxc", 0), Some(2..4));
        assert_eq!(m.matches("abxxc", 10), vec![2..4]);
    }

    #[test]
    fn works_on_multibyte_text() {
        let m = plain("é");
        let text = "aéb é";
        assert_eq!(m.find_from(text, 3), Some(5..7));
        assert_eq!(m.find_from(text, 1), Some(1..3));
    }

    #[test]
    fn replace_all_counts_and_expands_groups() {
        let (replaced, count) = plain("a").replace_all("banana", "$0$0");
        assert_eq!((replaced.as_str(), count), ("b$0$0n$0$0n$0$0", 3));

        let options = SearchOptions {
            regex: true,
            ..Default::default()
        };
        let m = Matcher::new(r"(\w+)@(\w+)", options).unwrap().unwrap();
        let (replaced, count) = m.replace_all("me@host you@there", "$2:$1");
        assert_eq!((replaced.as_str(), count), ("host:me there:you", 2));
    }

    #[test]
    fn replacement_for_one_match_expands_groups_in_regex_mode() {
        let options = SearchOptions {
            regex: true,
            ..Default::default()
        };
        let m = Matcher::new(r"(\d)(\d)", options).unwrap().unwrap();
        let text = "x12";
        let range = m.find_from(text, 0).unwrap();
        assert_eq!(m.replacement_for(text, &range, "$2$1"), "21");
        assert_eq!(plain("x").replacement_for("x", &(0..1), "$1"), "$1");
    }

    #[test]
    fn no_match_replaces_nothing() {
        assert_eq!(plain("z").replace_all("abc", "y"), ("abc".to_owned(), 0));
    }
}
