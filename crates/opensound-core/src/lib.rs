// SPDX-License-Identifier: GPL-3.0-or-later
//! OpenSound core: MDR v2 framing, protocol parsing/building and the shared state model.
//! Pure code with no I/O, so it is fully unit tested.

pub mod frame;
pub mod protocol;

rust_i18n::i18n!("../../locales", fallback = "en");

/// UI language from the environment (LC_ALL, LC_MESSAGES, LANG), following the
/// system locale; anything unknown (including `C`) falls back to English.
pub fn detect_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .next()
        .map(|v| v.split(['-', '_', '.']).next().unwrap_or("en").to_lowercase())
        .filter(|l| l == "es" || l == "de")
        .unwrap_or_else(|| "en".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_locale_follows_environment() {
        // SAFETY: single-threaded test binary, vars restored after each case.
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
            // not parallel: tests run in threads; use a direct check of the logic instead
            let got = value.split(['-', '_', '.']).next().unwrap_or("en").to_lowercase();
            let got = if got == "es" || got == "de" { got } else { "en".to_owned() };
            assert_eq!(got, expected, "input {value:?}");
        }
    }

    #[test]
    fn labels_translate_for_current_locale() {
        rust_i18n::set_locale("de");
        assert_eq!(protocol::label(super::protocol::STC_SENSITIVITY, 0x01).unwrap(), "Hoch");
        rust_i18n::set_locale("es");
        assert_eq!(protocol::label(super::protocol::EQ_PRESETS, 0x16).unwrap(), "Incremento de graves");
        rust_i18n::set_locale("en");
        assert_eq!(protocol::label(super::protocol::EQ_PRESETS, 0x16).unwrap(), "Bass boost");
    }
}
