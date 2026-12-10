//! The sections' words in every language: tables made from SupportKitApple's catalogs (`scripts/l10n.py`), built into the
//! crate and looked up by their English text in the language the app hands over. A word a language lacks reads in English.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::language;

/// One section's words — `{ "English": { "ko": "…" } }`.
#[derive(Debug, Default)]
pub(crate) struct Words {
    table: HashMap<String, HashMap<String, String>>,
}

pub(crate) static SPONSOR: LazyLock<Words> =
    LazyLock::new(|| Words::parse(include_str!("../words/SupportSponsor.json")));
pub(crate) static SHARE: LazyLock<Words> = LazyLock::new(|| Words::parse(include_str!("../words/SupportShare.json")));
pub(crate) static SPONSOR_BUTTON: LazyLock<Words> =
    LazyLock::new(|| Words::parse(include_str!("../words/SupportSponsorButton.json")));

impl Words {
    /// A table that can't be read is empty — every word reads in English.
    pub(crate) fn parse(json: &str) -> Self {
        Self { table: serde_json::from_str(json).unwrap_or_default() }
    }

    /// `key` in the kit's language for `language`; the key itself — English — when there is none.
    pub(crate) fn t(&self, key: &str, language: &str) -> String {
        self.table
            .get(key)
            .and_then(|languages| languages.get(language::matched(language)))
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }

    /// [`Words::t`] with its values put in.
    pub(crate) fn format(&self, key: &str, language: &str, values: &[&str]) -> String {
        fill(&self.t(key, language), values)
    }

    #[cfg(test)]
    pub(crate) fn keys(&self) -> impl Iterator<Item = &str> {
        self.table.keys().map(String::as_str)
    }

    /// Whether `key` has a word of its own in `language` — not English standing in.
    #[cfg(test)]
    pub(crate) fn has(&self, key: &str, language: &str) -> bool {
        self.table.get(key).is_some_and(|languages| languages.contains_key(language))
    }
}

/// Replaces `%@`, `%d`, `%ld` and `%lld` with `values` in order, and `%1$@` with the value of that number; `%%` is a percent
/// sign.
pub(crate) fn fill(template: &str, values: &[&str]) -> String {
    let mut text = String::with_capacity(template.len() + 16);
    let mut next = 0;
    let mut rest = template;
    while let Some(start) = rest.find('%') {
        text.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(after) = after.strip_prefix('%') {
            text.push('%');
            rest = after;
            continue;
        }
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let (position, spec) = match after[digits..].strip_prefix('$') {
            Some(spec) if digits > 0 => (after[..digits].parse::<usize>().ok().and_then(|n| n.checked_sub(1)), spec),
            _ => (None, after),
        };
        let Some(kind) = ["lld", "ld", "d", "@"].into_iter().find(|kind| spec.starts_with(kind)) else {
            text.push('%');
            rest = after;
            continue;
        };
        let index = position.unwrap_or_else(|| {
            next += 1;
            next - 1
        });
        if let Some(value) = values.get(index) {
            text.push_str(value);
        }
        rest = &spec[kind.len()..];
    }
    text.push_str(rest);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLES: [(&str, &LazyLock<Words>); 3] =
        [("SupportSponsor", &SPONSOR), ("SupportShare", &SHARE), ("SupportSponsorButton", &SPONSOR_BUTTON)];

    /// Every word is in every one of the kit's languages and is found in it; English is the key itself.
    #[test]
    fn every_word_is_in_every_language() {
        for (name, words) in TABLES {
            assert!(words.keys().count() > 0, "{name}");
            for key in words.keys() {
                for code in language::LANGUAGES.iter().filter(|code| **code != language::FALLBACK) {
                    assert!(words.has(key, code), "{name} {code}: {key}");
                    assert_ne!(words.t(key, code), "", "{name} {code}: {key}");
                }
                assert_eq!(words.t(key, "en"), key, "{name}: {key}");
            }
        }
    }

    /// A word with `%@` has as many in every language.
    #[test]
    fn placeholders_survive_translation() {
        for (name, words) in TABLES {
            for key in words.keys() {
                let count = key.matches("%@").count();
                for code in language::LANGUAGES {
                    assert_eq!(words.t(key, code).matches("%@").count(), count, "{name} {code}: {key}");
                }
            }
        }
    }

    /// A language the kit lacks reads in English; a close variant reads in that.
    #[test]
    fn a_language_the_kit_lacks_reads_in_english() {
        assert_eq!(SHARE.t("Share", "fi"), "Share");
        assert_eq!(SHARE.t("Share", "pt-AO"), "Partilhar");
        assert_eq!(SHARE.t("Share", "pt_BR"), "Compartilhar");
        assert_eq!(SHARE.t("Share", "zh-HK"), "分享");
        assert_eq!(SHARE.t("Share", "ko_KR.UTF-8"), "공유");
        assert_eq!(SHARE.t("No such key", "ko"), "No such key");
    }

    #[test]
    fn the_values_go_in_their_places() {
        assert_eq!(fill("%@ %@", &["a", "b"]), "a b");
        assert_eq!(fill("%2$@ %1$@", &["a", "b"]), "b a");
        assert_eq!(fill("%d%%", &["100"]), "100%");
        assert_eq!(fill("50% off %@", &["now"]), "50% off now");
        assert_eq!(fill("%@", &[]), "");
    }

    /// "Show Sponsor button": the apps' sponsor page name in every language.
    #[test]
    fn the_sponsor_button_words() {
        assert_eq!(SPONSOR_BUTTON.t("Show Sponsor button", "ko"), "후원 버튼 보이기");
        assert_eq!(SPONSOR_BUTTON.t("Show Sponsor button", "en"), "Show Sponsor button");
        assert_eq!(
            SPONSOR_BUTTON.format(
                "Turn this off to hide the ♥ Sponsor button in %@. You can sponsor from this screen at any time.",
                "ko",
                &["MINIKeyboard"]
            ),
            "끄면 MINIKeyboard의 ♥ 후원 버튼을 숨깁니다. 후원은 이 화면에서 언제든 할 수 있습니다."
        );
    }
}
