//! Multi-language localization engine (id, en, ms, zh, es) for Cleandro.

/// Supported UI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_five_languages() {
        assert_eq!(Language::ALL.len(), 5);
        assert_eq!(Language::Id.code(), "id");
        assert_eq!(Language::En.code(), "en");
        assert_eq!(Language::Ms.code(), "ms");
        assert_eq!(Language::Zh.code(), "zh");
        assert_eq!(Language::Es.code(), "es");
    }
}
