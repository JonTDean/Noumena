//! Compile-time localisation catalog (`en-US`, `es-ES`, `fr-FR`, `de-DE`) with `en-US` fallback.

mod en;
mod es;
mod fr_de;

pub use en::CORE_KEYS;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocaleId {
    #[default]
    EnUs,
    EsEs,
    FrFr,
    DeDe,
}

impl LocaleId {
    pub const ALL: [Self; 4] = [Self::EnUs, Self::EsEs, Self::FrFr, Self::DeDe];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::EsEs => "es-ES",
            Self::FrFr => "fr-FR",
            Self::DeDe => "de-DE",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EnUs => "English (US)",
            Self::EsEs => "Español (ES)",
            Self::FrFr => "Français (FR)",
            Self::DeDe => "Deutsch (DE)",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::EnUs => Self::EsEs,
            Self::EsEs => Self::FrFr,
            Self::FrFr => Self::DeDe,
            Self::DeDe => Self::EnUs,
        }
    }

    /// Resolves `key` in this locale, deterministically falling back to `en-US` and then `key`.
    #[must_use]
    pub fn t(self, key: &'static str) -> &'static str {
        let hit = match self {
            Self::EnUs => en::lookup(key),
            Self::EsEs => es::lookup(key),
            Self::FrFr => fr_de::lookup_fr(key),
            Self::DeDe => fr_de::lookup_de(key),
        };
        hit.or_else(|| en::lookup(key)).unwrap_or(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_locales_translate_every_core_ui_key_and_fallback_cleanly() {
        for &key in en::CORE_KEYS {
            for locale in LocaleId::ALL {
                let text = locale.t(key);
                assert!(!text.is_empty(), "empty text for {locale:?} {key}");
                assert_ne!(text, key, "untranslated core key {key} in {locale:?}");
            }
        }
        assert_eq!(LocaleId::EsEs.t("ui.unknown_mod_key"), "ui.unknown_mod_key");
    }
}
