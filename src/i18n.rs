use std::str::FromStr;

use serde::Serialize;

/// Supported website languages.
///
/// `En` is the safe default whenever the requested language cannot be resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub enum Lang {
    #[default]
    En,
    Ms,
}

impl Lang {
    /// Return the canonical lowercase ISO-like code for this language.
    #[must_use]
    pub const fn as_code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ms => "ms",
        }
    }
}

impl std::fmt::Display for Lang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_code())
    }
}

impl FromStr for Lang {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "en" => Ok(Lang::En),
            "ms" => Ok(Lang::Ms),
            _ => Err(()),
        }
    }
}

/// Resolve the active language from an optional URL query value and an optional
/// Cookie header. Invalid or unknown values safely fall back to `Lang::En`.
pub fn resolve_lang(lang_param: Option<&str>, cookie_header: Option<&str>) -> Lang {
    if let Some(value) = lang_param.filter(|v| !v.is_empty()) {
        if let Ok(lang) = Lang::from_str(value) {
            return lang;
        }
    }

    if let Some(cookie) = cookie_header {
        for part in cookie.split(';') {
            let part = part.trim();
            if let Some(rest) = part.strip_prefix("lang=") {
                if let Ok(lang) = Lang::from_str(rest) {
                    return lang;
                }
            }
        }
    }

    Lang::En
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_en_on_empty_query() {
        assert_eq!(resolve_lang(None, None), Lang::En);
        assert_eq!(resolve_lang(Some(""), None), Lang::En);
    }

    #[test]
    fn defaults_to_en_on_invalid_query() {
        assert_eq!(resolve_lang(Some("fr"), None), Lang::En);
        assert_eq!(resolve_lang(Some("id"), None), Lang::En);
    }

    #[test]
    fn defaults_to_en_on_invalid_cookie() {
        assert_eq!(resolve_lang(None, Some("lang=de")), Lang::En);
        assert_eq!(resolve_lang(None, Some("other=1")), Lang::En);
    }

    #[test]
    fn cookie_lang_wins_over_default() {
        assert_eq!(resolve_lang(None, Some("foo=bar; lang=ms")), Lang::Ms);
    }

    #[test]
    fn query_param_wins_over_cookie() {
        assert_eq!(resolve_lang(Some("en"), Some("lang=ms")), Lang::En);
        assert_eq!(resolve_lang(Some("ms"), Some("lang=en")), Lang::Ms);
    }
}
