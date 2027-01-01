//! The texts of VIctory Suspect's own interface: the F9 monitor, the F10 menu and the benchmark.
//!
//! A catalog of its own (`locales/suspect`), because some of its keys are also the engine's with other texts.
//! It is in English, Spanish and Simplified Chinese. The language is the engine's ([`super::language`]); in one
//! this catalog does not have, its texts are in English.

use std::fmt::Display;

use super::{Catalog, format_template};

include!(concat!(env!("OUT_DIR"), "/own_locales.rs"));

fn lookup_in(tag: &str, key: &str) -> Option<&'static str> {
    let selected = CATALOGS.iter().find(|catalog| catalog.tag == tag);
    selected.and_then(|catalog| catalog.message(key)).or_else(|| CATALOGS[ENGLISH].message(key))
}

/// Whether this catalog has texts of its own in `tag`, one of the engine's languages.
pub fn has(tag: &str) -> bool {
    CATALOGS.iter().any(|catalog| catalog.tag == tag)
}

pub fn lookup(key: &str) -> Option<&'static str> {
    lookup_in(super::language(), key)
}

pub fn text(key: &str) -> &str {
    lookup(key).unwrap_or(key)
}

/// `key`'s English text, for where the selected language's letters cannot be drawn.
pub fn english(key: &'static str) -> &'static str {
    CATALOGS[ENGLISH].message(key).unwrap_or(key)
}

pub fn format(key: &str, args: &[&dyn Display]) -> String {
    format_template(text(key), args)
}

/// `text`'s key: its ASCII letters and digits in lower case, the rest one `_`.
pub fn slug(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    out.truncate(out.trim_end_matches('_').len());
    out
}

/// A text of the program itself in the selected language, where the catalog
/// has it under `prefix` ([`slug`]); as it is where it does not (a driver's
/// message, a number, a name).
pub fn known<'a>(prefix: &str, text: &'a str) -> &'a str {
    lookup(&format!("{prefix}.{}", slug(text))).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, tests::placeholders};

    #[test]
    fn a_language_the_catalog_does_not_have_reads_in_english() {
        let key = "overlay.settings";
        assert_eq!(lookup_in("en", key), Some("Settings"));
        assert_eq!(lookup_in("es", key), Some("Ajustes"));
        assert_ne!(lookup_in("zh-CN", key), Some("Settings"));
        for (tag, _) in i18n::languages().filter(|(tag, _)| !has(tag)) {
            assert_eq!(lookup_in(tag, key), Some("Settings"), "{tag}");
        }
        assert_eq!(lookup_in("es", "overlay.no_such_text"), None);
        assert_eq!(text("overlay.no_such_text"), "overlay.no_such_text");
    }

    #[test]
    fn switching_languages_reads_the_current_catalog_or_english() {
        let key = "overlay.settings";
        let zh = lookup_in("zh-CN", key).unwrap_or_default();
        assert!(!zh.is_empty() && zh != "Settings");
        // French -> Simplified Chinese -> English, twice: each read resolves the asked tag's own catalog (or
        // its English fallback), never the previous language's, whether or not a French own catalog is present.
        let fr = if has("fr") { "Réglages" } else { "Settings" };
        for (tag, expected) in [
            ("fr", Some(fr)),
            ("zh-CN", Some(zh)),
            ("en", Some("Settings")),
            ("fr", Some(fr)),
            ("zh-CN", Some(zh)),
            ("en", Some("Settings")),
        ] {
            assert_eq!(lookup_in(tag, key), expected, "{tag}");
        }
        for tag in ["fr", "zh-CN", "en"] {
            assert_eq!(lookup_in(tag, "overlay.no_such_text"), None, "{tag}");
        }
    }

    #[test]
    fn known_texts_are_found_by_their_words_and_others_stay() {
        assert_eq!(slug("auto (1.5s)"), "auto_1_5s");
        assert_eq!(slug("  -- "), "");
        assert_eq!(known("menu.choice", "3/4"), "3/4");
        assert_eq!(known("status.why", "result -5 (sl_result.h)"), "result -5 (sl_result.h)");
    }

    #[test]
    fn every_language_has_every_text_with_the_same_arguments() {
        let tags: Vec<_> = CATALOGS.iter().map(|catalog| catalog.tag).collect();
        assert_eq!(CATALOGS[ENGLISH].tag, "en");
        for required in ["en", "es", "zh-CN"] {
            assert!(tags.contains(&required), "missing catalog {required}");
        }
        let english = &CATALOGS[ENGLISH];
        for catalog in CATALOGS {
            assert!(i18n::language_tag(catalog.tag) == Some(catalog.tag), "{} is one of the engine's", catalog.tag);
            assert_eq!(catalog.messages.len(), english.messages.len(), "{}", catalog.tag);
            assert!(catalog.messages.windows(2).all(|pair| pair[0].0 < pair[1].0), "{}: unsorted", catalog.tag);
            for &(key, text) in catalog.messages {
                let base = english.message(key).unwrap_or_else(|| panic!("{key} has no English text"));
                assert_eq!(placeholders(text), placeholders(base), "{}: {key}", catalog.tag);
            }
        }
    }
}
