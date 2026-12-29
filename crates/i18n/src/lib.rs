//! 5-language localization engine (`id`, `en`, `ms`, `zh`, `es`) for Cleandro.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Supported UI languages.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Id,
    En,
    Ms,
    Zh,
    Es,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::Id,
        Language::En,
        Language::Ms,
        Language::Zh,
        Language::Es,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::Id => "id",
            Language::En => "en",
            Language::Ms => "ms",
            Language::Zh => "zh",
            Language::Es => "es",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Language::Id => "Bahasa Indonesia",
            Language::En => "English",
            Language::Ms => "Bahasa Melayu",
            Language::Zh => "简体中文",
            Language::Es => "Español",
        }
    }
}

#[derive(Debug, Error)]
pub enum I18nError {
    #[error("Failed to parse locale JSON for '{lang}': {source}")]
    Parse {
        lang: String,
        source: serde_json::Error,
    },
}

/// Embedded localization catalog loaded from `locales/*.json` at compile time.
#[derive(Debug, Clone)]
pub struct Catalog {
    maps: BTreeMap<Language, BTreeMap<String, String>>,
}

impl Catalog {
    /// Loads all 5 embedded locales (`id`, `en`, `ms`, `zh`, `es`).
    pub fn embedded() -> Result<Self, I18nError> {
        let mut maps = BTreeMap::new();
        for (lang, raw) in [
            (Language::Id, include_str!("../../../locales/id.json")),
            (Language::En, include_str!("../../../locales/en.json")),
            (Language::Ms, include_str!("../../../locales/ms.json")),
            (Language::Zh, include_str!("../../../locales/zh.json")),
            (Language::Es, include_str!("../../../locales/es.json")),
        ] {
            let map: BTreeMap<String, String> =
                serde_json::from_str(raw).map_err(|source| I18nError::Parse {
                    lang: lang.code().to_string(),
                    source,
                })?;
            maps.insert(lang, map);
        }
        Ok(Self { maps })
    }

    /// Translates `key` with fallback: requested language -> `en` -> `id` -> `key`.
    pub fn t<'a>(&'a self, lang: Language, key: &'a str) -> &'a str {
        self.maps
            .get(&lang)
            .and_then(|m| m.get(key))
            .or_else(|| self.maps.get(&Language::En).and_then(|m| m.get(key)))
            .or_else(|| self.maps.get(&Language::Id).and_then(|m| m.get(key)))
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Returns all keys defined for a given language (used by parity tests).
    pub fn keys(&self, lang: Language) -> Vec<&str> {
        self.maps
            .get(&lang)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_languages_have_identical_keys() {
        let catalog = Catalog::embedded().expect("embedded locales must parse");
        let base_keys = catalog.keys(Language::En);
        assert!(base_keys.len() >= 30);

        for lang in Language::ALL {
            let lang_keys = catalog.keys(lang);
            assert_eq!(
                lang_keys,
                base_keys,
                "locale '{}' key set does not match 'en'",
                lang.code()
            );
        }
    }

    #[test]
    fn translates_and_falls_back_cleanly() {
        let catalog = Catalog::embedded().unwrap();
        assert_eq!(catalog.t(Language::Id, "risk.safe"), "Aman");
        assert_eq!(catalog.t(Language::En, "risk.safe"), "Safe");
        assert_eq!(catalog.t(Language::Ms, "risk.safe"), "Selamat");
        assert_eq!(catalog.t(Language::Zh, "risk.safe"), "安全");
        assert_eq!(catalog.t(Language::Es, "risk.safe"), "Seguro");
        assert_eq!(catalog.t(Language::Id, "missing.key"), "missing.key");
    }
}
