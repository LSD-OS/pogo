use std::env;

/// Detects the system locale from LC_ALL, LC_MESSAGES, LANGUAGE, or LANG,
/// normalizing it to match our embedded rust-i18n locale keys.
pub fn init_locale() {
    let lc_all = env::var("LC_ALL").ok().filter(|s| !s.is_empty());
    let lc_messages = env::var("LC_MESSAGES").ok().filter(|s| !s.is_empty());
    let lang = env::var("LANG").ok().filter(|s| !s.is_empty());

    let primary = lc_all.or(lc_messages).or(lang).unwrap_or_else(|| "en".to_string());

    // Per GNU gettext rules, LANGUAGE (colon-separated) takes precedence unless primary is C/POSIX
    if !is_c_or_posix(&primary) {
        if let Ok(language_list) = env::var("LANGUAGE") {
            for entry in language_list.split(':') {
                if let Some(matched) = match_locale(entry) {
                    rust_i18n::set_locale(&matched);
                    return;
                }
            }
        }
    }

    let locale = normalize_locale(&primary);
    rust_i18n::set_locale(&locale);
}

fn is_c_or_posix(raw: &str) -> bool {
    let base = raw.trim().split('.').next().unwrap_or("");
    base.eq_ignore_ascii_case("C") || base.eq_ignore_ascii_case("POSIX")
}

fn match_locale(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() || is_c_or_posix(raw) {
        return None;
    }

    let (without_encoding, modifier) = if let Some((base, mod_part)) = raw.split_once('@') {
        let base_no_enc = base.split('.').next().unwrap_or(base);
        (base_no_enc, Some(mod_part))
    } else {
        let base_no_enc = raw.split('.').next().unwrap_or(raw);
        (base_no_enc, None)
    };

    let available = rust_i18n::available_locales!();

    // 1. Exact match with modifier (e.g. sr_latin, sr_RS_latin)
    if let Some(m) = modifier {
        let full = format!("{}_{}", without_encoding, m);
        if available.contains(&full.as_str()) {
            return Some(full);
        }
        // Try base language + modifier (e.g. sr_RS@latin -> sr_latin)
        if let Some(lang) = without_encoding.split('_').next() {
            let lang_mod = format!("{}_{}", lang, m);
            if available.contains(&lang_mod.as_str()) {
                return Some(lang_mod);
            }
        }
    }

    // 2. Exact match without modifier (e.g. pt_BR, zh_CN, en_GB, es_419)
    if available.contains(&without_encoding) {
        return Some(without_encoding.to_string());
    }

    let hyphen = without_encoding.replace('_', "-");
    if available.contains(&hyphen.as_str()) {
        return Some(hyphen);
    }

    // 3. Fallback to base language code (e.g. pt_PT -> pt, fr_FR -> fr)
    if let Some(lang) = without_encoding.split(['_', '-']).next() {
        if available.contains(&lang) {
            return Some(lang.to_string());
        }
    }

    None
}

pub fn normalize_locale(raw: &str) -> String {
    match_locale(raw).unwrap_or_else(|| "en".to_string())
}

#[cfg(test)]
mod tests {
    use super::normalize_locale;

    #[test]
    fn test_locale_normalization() {
        assert_eq!(normalize_locale("pt_BR.UTF-8"), "pt_BR");
        assert_eq!(normalize_locale("pt_PT.UTF-8"), "pt");
        assert_eq!(normalize_locale("es_419.UTF-8"), "es_419");
        assert_eq!(normalize_locale("sr@latin"), "sr_latin");
        assert_eq!(normalize_locale("sr_RS@latin"), "sr_latin");
        assert_eq!(normalize_locale("sr_RS.UTF-8@latin"), "sr_latin");
        assert_eq!(normalize_locale("C.UTF-8"), "en");
        assert_eq!(normalize_locale("POSIX"), "en");
        assert_eq!(normalize_locale("ja_JP.UTF-8"), "ja");
        assert_eq!(normalize_locale("zh_CN.UTF-8"), "zh_CN");
        assert_eq!(normalize_locale("xx_XX.UTF-8"), "en");
    }
}
