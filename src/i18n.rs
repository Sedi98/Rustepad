//! Interface language: picks the system's language and looks up translated texts. No UI types.
//!
//! The texts live in `locales/<code>.json` (flat `"key": "text"` objects, `{name}` marks a
//! value filled in at run time). Editing them needs no code change:
//!
//! * the files in `locales/` are embedded at build time, so editing one and rebuilding is enough;
//! * without rebuilding, a file with the same name in `<config dir>/Rustepad/locales/` is read
//!   at start-up and wins over the built-in text. It may hold only the keys that changed, and a
//!   new file (say `sv.json`) adds a language;
//! * `RUSTEPAD_LANG=de` forces a language, whatever the system uses.
//!
//! Anything missing falls back to English, then to the key itself.

use std::collections::HashMap;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const DIR_NAME: &str = "Rustepad";
const LOCALES_DIR: &str = "locales";
const FALLBACK: &str = "en";

/// Environment variable that forces the language (for testing a translation, or by choice).
pub const LANG_ENV: &str = "RUSTEPAD_LANG";

/// `(code, file contents)` of every built-in language, English first. To add a built-in
/// language, drop its file into `locales/` and list it here.
const BUILT_IN: &[(&str, &str)] = &[
    ("en", include_str!("../locales/en.json")),
    ("ar", include_str!("../locales/ar.json")),
    ("az", include_str!("../locales/az.json")),
    ("de", include_str!("../locales/de.json")),
    ("es", include_str!("../locales/es.json")),
    ("fr", include_str!("../locales/fr.json")),
    ("hi", include_str!("../locales/hi.json")),
    ("id", include_str!("../locales/id.json")),
    ("it", include_str!("../locales/it.json")),
    ("ja", include_str!("../locales/ja.json")),
    ("ko", include_str!("../locales/ko.json")),
    ("nl", include_str!("../locales/nl.json")),
    ("pl", include_str!("../locales/pl.json")),
    ("pt", include_str!("../locales/pt.json")),
    ("ru", include_str!("../locales/ru.json")),
    ("th", include_str!("../locales/th.json")),
    ("tr", include_str!("../locales/tr.json")),
    ("uk", include_str!("../locales/uk.json")),
    ("vi", include_str!("../locales/vi.json")),
    ("zh-CN", include_str!("../locales/zh-CN.json")),
    ("zh-TW", include_str!("../locales/zh-TW.json")),
];

type Strings = HashMap<String, String>;

/// The texts of the chosen language, over the English ones.
struct Catalog {
    chosen: Strings,
    english: Strings,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        // Tests assert on the English texts, so they never follow the machine's language.
        if cfg!(test) {
            return Catalog::load(&[FALLBACK.to_owned()], None);
        }
        let tags = match std::env::var(LANG_ENV) {
            Ok(tag) if !tag.trim().is_empty() => vec![tag],
            _ => sys_locale::get_locales().collect(),
        };
        Catalog::load(&tags, user_dir().as_deref())
    })
}

/// Where a user's own translation files go.
pub fn user_dir() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join(DIR_NAME).join(LOCALES_DIR))
}

/// The text for `key` in the interface language.
pub fn t(key: &'static str) -> &'static str {
    let catalog = catalog();
    catalog
        .chosen
        .get(key)
        .or_else(|| catalog.english.get(key))
        .map_or(key, String::as_str)
}

/// The text for `key` with every `{name}` replaced by its value from `args`.
pub fn tf(key: &'static str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(key), args)
}

fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut text = template.to_owned();
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), &value.to_string());
    }
    text
}

impl Catalog {
    /// Choose the first of the system's `tags` (most preferred first) that a built-in language
    /// or a file in `user_dir` covers; English if none does.
    fn load(tags: &[String], user_dir: Option<&Path>) -> Self {
        let english = parse(built_in(FALLBACK).unwrap_or("{}"), "en");
        for tag in tags {
            let codes = file_codes(tag);
            let built_in = built_in_for(tag);
            let user_files: Vec<PathBuf> = user_dir
                .into_iter()
                .flat_map(|dir| {
                    codes
                        .iter()
                        .map(move |code| dir.join(format!("{code}.json")))
                })
                .filter(|path| path.is_file())
                .collect();
            if built_in.is_none() && user_files.is_empty() {
                continue;
            }
            let mut chosen = Strings::new();
            if let Some(code) = built_in {
                chosen.extend(parse(built_in_text(code), code));
            }
            // Least specific first, so `de-AT.json` wins over `de.json`.
            for path in user_files.iter().rev() {
                chosen.extend(read_user_file(path));
            }
            return Self { chosen, english };
        }
        // English, with the user's `en.json` still honoured.
        let mut chosen = english.clone();
        if let Some(path) = user_dir.map(|dir| dir.join(format!("{FALLBACK}.json")))
            && path.is_file()
        {
            chosen.extend(read_user_file(&path));
        }
        Self { chosen, english }
    }
}

fn built_in(code: &str) -> Option<&'static str> {
    BUILT_IN
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, text)| *text)
}

fn built_in_text(code: &str) -> &'static str {
    built_in(code).unwrap_or("{}")
}

/// Parse a locale file; a broken file is reported and treated as empty.
fn parse(text: &str, origin: &str) -> Strings {
    match serde_json::from_str::<HashMap<String, serde_json::Value>>(text) {
        Ok(map) => map
            .into_iter()
            // Keys starting with `_` are notes for translators, and non-text values are ignored.
            .filter(|(key, _)| !key.starts_with('_'))
            .filter_map(|(key, value)| Some((key, value.as_str()?.to_owned())))
            .collect(),
        Err(error) => {
            eprintln!("rustepad: bad translation file {origin}: {error}");
            Strings::new()
        }
    }
}

fn read_user_file(path: &Path) -> Strings {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text, &path.display().to_string()),
        Err(error) => {
            eprintln!("rustepad: cannot read {}: {error}", path.display());
            Strings::new()
        }
    }
}

/// Split a locale tag such as `zh_Hant_TW.UTF-8`, `az-Latn-AZ` or `pt-BR` into lower-case
/// `(language, script, region)`. Encoding (`.UTF-8`) and modifier (`@euro`) suffixes are dropped.
fn split(tag: &str) -> (String, Option<String>, Option<String>) {
    let tag = tag.split(['.', '@']).next().unwrap_or_default();
    let mut parts = tag.split(['-', '_']).filter(|part| !part.is_empty());
    let language = parts.next().unwrap_or_default().to_ascii_lowercase();
    let (mut script, mut region) = (None, None);
    for part in parts {
        match part.len() {
            4 if part.chars().all(|c| c.is_ascii_alphabetic()) => {
                script = Some(part.to_ascii_lowercase());
            }
            2 | 3 if region.is_none() && part.chars().all(|c| c.is_ascii_alphanumeric()) => {
                region = Some(part.to_ascii_lowercase())
            }
            _ => {}
        }
    }
    (language, script, region)
}

/// The built-in language that serves `tag`, if any.
fn built_in_for(tag: &str) -> Option<&'static str> {
    let (language, script, region) = split(tag);
    let code = match language.as_str() {
        // Chinese is chosen by script, or by region when the tag has none.
        "zh" => {
            let traditional = match (script.as_deref(), region.as_deref()) {
                (Some(script), _) => script == "hant",
                (None, Some(region)) => matches!(region, "tw" | "hk" | "mo"),
                (None, None) => false,
            };
            if traditional { "zh-TW" } else { "zh-CN" }
        }
        // Windows and some Unix systems still report the old code for Indonesian.
        "in" => "id",
        other => BUILT_IN
            .iter()
            .map(|(code, _)| *code)
            .find(|code| code.eq_ignore_ascii_case(other))?,
    };
    Some(code)
}

/// File names (without `.json`) a user may use for `tag`, most specific first: `de-AT`, `de`.
fn file_codes(tag: &str) -> Vec<String> {
    let (language, script, region) = split(tag);
    if language.is_empty() || !language.chars().all(|c| c.is_ascii_alphabetic()) {
        return Vec::new();
    }
    let mut codes = Vec::new();
    if let Some(region) = &region {
        codes.push(format!("{language}-{}", region.to_ascii_uppercase()));
    }
    if let Some(script) = &script {
        let mut script = script.clone();
        script[..1].make_ascii_uppercase();
        codes.push(format!("{language}-{script}"));
    }
    codes.push(language);
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> Vec<String> {
        let mut keys: Vec<String> = parse(text, "test").into_keys().collect();
        keys.sort();
        keys
    }

    fn placeholders(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            let Some(end) = rest[start..].find('}') else {
                break;
            };
            found.push(rest[start..start + end + 1].to_owned());
            rest = &rest[start + end + 1..];
        }
        found.sort();
        found
    }

    #[test]
    fn english_is_the_first_built_in_language() {
        assert_eq!(BUILT_IN[0].0, "en");
    }

    #[test]
    fn every_language_has_exactly_the_english_keys() {
        let english = keys(built_in_text("en"));
        assert!(!english.is_empty());
        for (code, text) in BUILT_IN {
            assert_eq!(
                keys(text),
                english,
                "keys of {code}.json differ from en.json"
            );
        }
    }

    #[test]
    fn every_language_keeps_the_placeholders_of_english() {
        let english = parse(built_in_text("en"), "en");
        for (code, text) in BUILT_IN {
            let translated = parse(text, code);
            for (key, value) in &english {
                assert_eq!(
                    placeholders(&translated[key]),
                    placeholders(value),
                    "{code}.json: placeholders of {key:?}"
                );
            }
        }
    }

    #[test]
    fn no_translation_is_empty() {
        for (code, text) in BUILT_IN {
            for (key, value) in parse(text, code) {
                assert!(!value.trim().is_empty(), "{code}.json: {key:?} is empty");
            }
        }
    }

    #[test]
    fn system_tags_map_to_built_in_languages() {
        let cases = [
            ("en-US", Some("en")),
            ("en_GB.UTF-8", Some("en")),
            ("de-DE", Some("de")),
            ("de_AT@euro", Some("de")),
            ("az-Latn-AZ", Some("az")),
            ("AZ", Some("az")),
            ("pt-BR", Some("pt")),
            ("pt-PT", Some("pt")),
            ("zh-CN", Some("zh-CN")),
            ("zh-Hans-CN", Some("zh-CN")),
            ("zh", Some("zh-CN")),
            ("zh-TW", Some("zh-TW")),
            ("zh-HK", Some("zh-TW")),
            ("zh-Hant", Some("zh-TW")),
            ("zh_Hant_TW.UTF-8", Some("zh-TW")),
            ("zh-Hant-CN", Some("zh-TW")),
            ("in-ID", Some("id")),
            ("ja-JP", Some("ja")),
            ("sv-SE", None),
            ("C", None),
            ("POSIX", None),
            ("", None),
        ];
        for (tag, expected) in cases {
            assert_eq!(built_in_for(tag), expected, "{tag:?}");
        }
    }

    #[test]
    fn user_file_names_go_from_specific_to_general() {
        assert_eq!(file_codes("de-AT"), ["de-AT", "de"]);
        assert_eq!(file_codes("sr_Latn_RS.UTF-8"), ["sr-RS", "sr-Latn", "sr"]);
        assert_eq!(file_codes("en"), ["en"]);
        assert!(file_codes("").is_empty());
        // A tag must not climb out of the locales directory.
        assert!(file_codes("../../x").is_empty());
    }

    #[test]
    fn the_first_supported_system_language_wins() {
        let tags = ["sv-SE".to_owned(), "tr-TR".to_owned(), "de-DE".to_owned()];
        let catalog = Catalog::load(&tags, None);
        assert_eq!(
            catalog.chosen["file.save"],
            parse(built_in_text("tr"), "tr")["file.save"]
        );
    }

    #[test]
    fn unsupported_languages_fall_back_to_english() {
        let catalog = Catalog::load(&["sv-SE".to_owned()], None);
        assert_eq!(catalog.chosen, catalog.english);
    }

    #[test]
    fn user_files_override_and_add_languages() {
        let dir = std::env::temp_dir().join(format!("rustepad-i18n-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Overrides one text of a built-in language, and a note key is ignored.
        std::fs::write(
            dir.join("de.json"),
            r#"{"_note": "mine", "file.save": "Sichern"}"#,
        )
        .unwrap();
        // Adds a language that is not built in; unlisted keys fall back to English.
        std::fs::write(dir.join("sv.json"), r#"{"file.save": "Spara"}"#).unwrap();
        // A broken file is skipped, not fatal.
        std::fs::write(dir.join("fi.json"), "{ not json").unwrap();

        let german = Catalog::load(&["de-DE".to_owned()], Some(&dir));
        assert_eq!(german.chosen["file.save"], "Sichern");
        assert_eq!(
            german.chosen["file.new"],
            parse(built_in_text("de"), "de")["file.new"]
        );

        let swedish = Catalog::load(&["sv-SE".to_owned()], Some(&dir));
        assert_eq!(swedish.chosen["file.save"], "Spara");
        assert_eq!(swedish.chosen.get("file.new"), None);
        assert_eq!(swedish.english["file.new"], "New");

        let finnish = Catalog::load(&["fi".to_owned()], Some(&dir));
        assert!(finnish.chosen.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn placeholders_are_filled_in() {
        assert_eq!(
            fill("Ln {line}, Col {column}", &[("line", &3), ("column", &"7")]),
            "Ln 3, Col 7"
        );
        assert_eq!(fill("no values", &[("x", &1)]), "no values");
    }

    #[test]
    fn lookup_falls_back_to_the_key() {
        assert_eq!(t("file.save"), "Save");
        assert_eq!(t("no.such.key"), "no.such.key");
    }
}
