// SPDX-License-Identifier: GPL-3.0-or-later
//! OpenSound core: MDR v2 framing, protocol parsing/building and the shared state model.
//! Pure code with no I/O, so it is fully unit tested.

pub mod frame;
pub mod protocol;

rust_i18n::i18n!("../../locales", fallback = "en");

/// UI language from the environment (LC_ALL, LC_MESSAGES, LANG), following the
/// system locale; anything unknown (including `C`) falls back to English.
pub fn detect_locale() -> String {
    locale_from(|k| std::env::var(k).ok())
}

fn locale_from(var: impl Fn(&str) -> Option<String>) -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| var(k))
        .find(|v| !v.is_empty()) // POSIX: an empty variable counts as unset
        .map(|v| v.split(['-', '_', '.']).next().unwrap_or("en").to_lowercase())
        .filter(|l| l == "es" || l == "de")
        .unwrap_or_else(|| "en".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_follows_environment() {
        let cases = [
            ("de_DE.UTF-8", "de"),
            ("de-DE", "de"),
            ("es_ES.UTF-8", "es"),
            ("es", "es"),
            ("C", "en"),
            ("POSIX", "en"),
            ("fr_FR.UTF-8", "en"),
            ("", "en"),
        ];
        for (value, expected) in cases {
            assert_eq!(locale_from(|k| (k == "LANG").then(|| value.to_owned())), expected, "input {value:?}");
        }
        let env = |all: &'static str| move |k: &str| Some(if k == "LC_ALL" { all } else { "es_CO.UTF-8" }.to_owned());
        assert_eq!(locale_from(env("de_DE.UTF-8")), "de", "LC_ALL wins");
        assert_eq!(locale_from(env("")), "es", "an empty LC_ALL is ignored");
        assert_eq!(locale_from(|_| None), "en");
    }

    #[test]
    fn labels_translate() {
        // pass the locale explicitly: set_locale is global and the other tests run in parallel
        let tr = |key: &str, locale: &str| rust_i18n::t!(key, locale = locale).to_string();
        let high = protocol::label(protocol::STC_SENSITIVITY, 0x01).unwrap();
        assert_eq!((high.as_str(), tr(&high, "de").as_str(), tr(&high, "es").as_str()), ("High", "Hoch", "Alta"));
        let bass = protocol::label(protocol::EQ_PRESETS, 0x16).unwrap();
        assert_eq!((bass.as_str(), tr(&bass, "es").as_str()), ("Bass boost", "Incremento de graves"));
    }

    #[test]
    fn catalogs_have_the_same_keys() {
        let keys = |json: &str| -> Vec<String> {
            serde_json::from_str::<std::collections::BTreeMap<String, String>>(json).unwrap().into_keys().collect()
        };
        let en = keys(include_str!("../../../locales/en.json"));
        assert_eq!(keys(include_str!("../../../locales/es.json")), en);
        assert_eq!(keys(include_str!("../../../locales/de.json")), en);
    }
}
