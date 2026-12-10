//! Which of the kit's languages the sections speak. They take the language the app's interface runs in as a parameter —
//! the app's, not the system's: the kit has more languages than most apps, and an app that runs in English because it has
//! no German must not show German sections. An app that follows the system finds its language with [`from_environment`],
//! the way gettext finds it.

/// The kit's languages — SupportKitApple's 22, English included.
pub const LANGUAGES: [&str; 22] = [
    "ar", "de", "en", "es", "es-419", "fr", "hi", "id", "it", "ja", "ko", "nl", "pl", "pt-BR", "pt-PT", "ru", "sv",
    "th", "tr", "vi", "zh-Hans", "zh-Hant",
];

/// The words' source language, and the one used when the app's isn't here.
pub const FALLBACK: &str = "en";

/// The regions whose Spanish is Latin America's: Latin America itself (419), its countries and the US.
const LATIN_AMERICAN_SPANISH: [&str; 23] = [
    "419", "AR", "BO", "BR", "BZ", "CL", "CO", "CR", "CU", "DO", "EC", "GT", "HN", "MX", "NI", "PA", "PE", "PR", "PY",
    "SV", "US", "UY", "VE",
];

/// The languages written right to left — of the kit's, Arabic; Hebrew, Persian and Urdu would join it.
const RIGHT_TO_LEFT: [&str; 4] = ["ar", "he", "fa", "ur"];

/// The kit's language for `tag` — as apps write it (`ko`, `pt-BR`, `zh-Hant`) or as gettext does (`ko_KR.UTF-8`, `pt_BR`,
/// `zh_TW`, `es_419`): Chinese by its script or region, Portuguese as Brazil's in Brazil and Portugal's anywhere else (a bare
/// `pt` is Portugal's, as gettext names it), Spanish as Latin America's there and in the US and Spain's anywhere else, any
/// other by its language. English when the kit doesn't have it.
pub fn matched(tag: &str) -> &'static str {
    let name = tag.split(['.', '@']).next().unwrap_or_default();
    let mut parts = name.split(['-', '_']);
    let language = parts.next().unwrap_or_default().to_ascii_lowercase();
    let rest: Vec<String> = parts.map(str::to_ascii_uppercase).collect();
    let has = |wanted: &[&str]| rest.iter().any(|part| wanted.contains(&part.as_str()));
    let wanted = match language.as_str() {
        "zh" if has(&["HANT", "TW", "HK", "MO"]) => "zh-Hant",
        "zh" => "zh-Hans",
        "pt" if has(&["BR"]) => "pt-BR",
        "pt" => "pt-PT",
        "es" if has(&LATIN_AMERICAN_SPANISH) => "es-419",
        other => other,
    };
    LANGUAGES.iter().find(|code| code.eq_ignore_ascii_case(wanted)).copied().unwrap_or(FALLBACK)
}

/// The right-to-left mark (U+200F) — invisible, and a strong right-to-left letter.
pub const RIGHT_TO_LEFT_MARK: char = '\u{200F}';

/// `text` as a paragraph of `language`: in a language written right to left it starts with a right-to-left mark. An app's own
/// sentences — its default share message, the thank-you note — often begin with its Latin name, and GTK takes a paragraph's
/// direction from its first letter, so they would read left to right. Unchanged in the other languages, and when the mark is
/// already there. The sections do it for what they are handed; an app can do it for its own labels.
pub fn directed(text: &str, language: &str) -> String {
    if is_right_to_left(matched(language)) && !text.starts_with(RIGHT_TO_LEFT_MARK) {
        format!("{RIGHT_TO_LEFT_MARK}{text}")
    } else {
        text.to_owned()
    }
}

/// Whether `language` is written right to left.
pub fn is_right_to_left(language: &str) -> bool {
    let base = language.split(['-', '_', '.', '@']).next().unwrap_or_default().to_ascii_lowercase();
    RIGHT_TO_LEFT.contains(&base.as_str())
}

/// gettext's name for the catalog of one of the kit's languages, as GNOME names them: `pt-PT` → `pt`, `pt-BR` → `pt_BR`,
/// `zh-Hans` → `zh_CN`, `zh-Hant` → `zh_TW`, `es-419` → `es_419`, any other as it is (`ko`).
pub fn gettext_name(code: &str) -> String {
    match matched(code) {
        "pt-PT" => "pt".to_owned(),
        "zh-Hans" => "zh_CN".to_owned(),
        "zh-Hant" => "zh_TW".to_owned(),
        code => code.replace('-', "_"),
    }
}

/// The language a gettext app shows when it follows the system, of `app_languages` — the languages it has translations
/// for, as the kit writes them (`ko`, `pt-PT`, `zh-Hans`; English needs none). gettext reads `LANGUAGE` — unless the locale
/// of messages is `C` — else that locale (`LC_ALL`, `LC_MESSAGES`, `LANG`), and takes the first entry it has a catalog for,
/// trying each with its region and without (`es_MX`, then `es`). The app's catalogs are taken to have GNOME's names
/// ([`gettext_name`]). English when there is none — and at an `en` entry, where gettext stops looking.
pub fn from_environment(app_languages: &[&str]) -> &'static str {
    let variable = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let locale = variable("LC_ALL").or_else(|| variable("LC_MESSAGES")).or_else(|| variable("LANG"));
    from_lists(variable("LANGUAGE").as_deref(), locale.as_deref(), app_languages)
}

/// [`from_environment`] with `LANGUAGE` and the locale of messages given.
pub fn from_lists(language: Option<&str>, locale: Option<&str>, app_languages: &[&str]) -> &'static str {
    let locale = locale.filter(|locale| !locale.is_empty()).unwrap_or("C");
    let list = match language.filter(|list| !list.is_empty()) {
        Some(list) if locale != "C" && locale != "POSIX" => list,
        _ => locale,
    };
    let catalogs: Vec<(String, &str)> = app_languages.iter().map(|code| (gettext_name(code), matched(code))).collect();
    for entry in list.split(':').filter(|entry| !entry.is_empty()) {
        let name = entry.split(['.', '@']).next().unwrap_or_default();
        let base = name.split('_').next().unwrap_or_default();
        if base == "en" {
            return FALLBACK;
        }
        for candidate in [name, base] {
            if let Some((_, code)) = catalogs.iter().find(|(catalog, _)| catalog == candidate) {
                return code;
            }
        }
    }
    FALLBACK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 18 languages of MINIKeyboard's Linux app.
    const APP: [&str; 18] = [
        "en", "ko", "ja", "zh-Hans", "zh-Hant", "es", "es-419", "pt-BR", "pt-PT", "fr", "de", "it", "pl", "ru", "id",
        "vi", "th", "ar",
    ];

    #[test]
    fn a_language_finds_the_closest_or_english() {
        for (tag, expected) in [
            ("ko", "ko"),
            ("ko-KR", "ko"),
            ("ko_KR.UTF-8", "ko"),
            ("zh-TW", "zh-Hant"),
            ("zh_HK", "zh-Hant"),
            ("zh-Hant", "zh-Hant"),
            ("zh_CN", "zh-Hans"),
            ("zh", "zh-Hans"),
            ("pt", "pt-PT"),
            ("pt_BR", "pt-BR"),
            ("pt-BR", "pt-BR"),
            ("pt-AO", "pt-PT"),
            ("es", "es"),
            ("es_ES", "es"),
            ("es-MX", "es-419"),
            ("es_419", "es-419"),
            ("es-US", "es-419"),
            ("sr@latin", "en"),
            ("fi-FI", "en"),
            ("C", "en"),
            ("", "en"),
        ] {
            assert_eq!(matched(tag), expected, "{tag}");
        }
    }

    #[test]
    fn arabic_reads_right_to_left() {
        assert!(is_right_to_left("ar"));
        assert!(is_right_to_left("ar_SA.UTF-8"));
        assert!(!is_right_to_left("ko"));
        assert!(!is_right_to_left("en"));
    }

    /// An app's sentence starts with a right-to-left mark in Arabic, so it reads right to left from its first word, the app's
    /// Latin name too; never twice, and nothing in the other languages.
    #[test]
    fn an_apps_sentence_reads_right_to_left_in_arabic() {
        let line = "MINIKeyboard — مفاتيح";
        assert_eq!(directed(line, "ar"), format!("\u{200F}{line}"));
        assert_eq!(directed(&format!("\u{200F}{line}"), "ar"), format!("\u{200F}{line}"));
        assert_eq!(directed(line, "ar_SA.UTF-8"), format!("\u{200F}{line}"));
        assert_eq!(directed(line, "ko"), line);
        assert_eq!(directed(line, "en"), line);
    }

    #[test]
    fn each_language_has_gnomes_catalog_name() {
        assert_eq!(gettext_name("pt-BR"), "pt_BR");
        assert_eq!(gettext_name("pt-PT"), "pt");
        assert_eq!(gettext_name("zh-Hans"), "zh_CN");
        assert_eq!(gettext_name("zh-Hant"), "zh_TW");
        assert_eq!(gettext_name("es-419"), "es_419");
        assert_eq!(gettext_name("ko"), "ko");
    }

    /// As gettext picks: from the first entry of LANGUAGE, with its region and without, the first the app has a catalog for.
    #[test]
    fn the_system_language_is_the_one_gettext_picks() {
        assert_eq!(from_lists(None, Some("ko_KR.UTF-8"), &APP), "ko");
        assert_eq!(from_lists(Some(""), Some("ar_SA.UTF-8"), &APP), "ar");
        assert_eq!(from_lists(Some("ja:ko"), Some("ko_KR.UTF-8"), &APP), "ja");
        // An entry the app has no catalog for falls through to the next.
        assert_eq!(from_lists(Some("fi:de"), Some("fi_FI.UTF-8"), &APP), "de");
        // zh_HK has no catalog — neither zh_HK nor zh; gettext doesn't take zh_TW for it.
        assert_eq!(from_lists(None, Some("zh_HK.UTF-8"), &APP), "en");
        assert_eq!(from_lists(None, Some("zh_TW.UTF-8"), &APP), "zh-Hant");
        // es_MX is Spain's es to gettext; the app puts es_419 first when it wants Latin America's (MINIKeyboard does).
        assert_eq!(from_lists(None, Some("es_MX.UTF-8"), &APP), "es");
        assert_eq!(from_lists(Some("es_419:es_MX"), Some("es_MX.UTF-8"), &APP), "es-419");
        assert_eq!(from_lists(None, Some("pt_PT.UTF-8"), &APP), "pt-PT");
        assert_eq!(from_lists(None, Some("pt_BR.UTF-8"), &APP), "pt-BR");
        // English stops the search; the C locale reads no LANGUAGE.
        assert_eq!(from_lists(Some("en_US:ko"), Some("ko_KR.UTF-8"), &APP), "en");
        assert_eq!(from_lists(Some("ko"), Some("C"), &APP), "en");
        assert_eq!(from_lists(Some("ko"), None, &APP), "en");
        assert_eq!(from_lists(Some("ko"), Some("C.UTF-8"), &APP), "ko");
        // A language the app doesn't have stays out even when the kit has it.
        assert_eq!(from_lists(None, Some("nl_NL.UTF-8"), &APP), "en");
        assert_eq!(from_lists(None, Some("nl_NL.UTF-8"), &["nl"]), "nl");
    }
}
