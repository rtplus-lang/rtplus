//! Selección de idioma del compilador (`es` por defecto, `en` con `--lang en` o `RTPLUS_LANG=en`).

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Lang {
    #[default]
    Es = 0,
    En = 1,
}

static LANG: AtomicU8 = AtomicU8::new(0);
static EXPLICIT: AtomicU8 = AtomicU8::new(0);

pub fn parse_lang(s: &str) -> Option<Lang> {
    let lower = s.trim().to_ascii_lowercase();
    if lower == "es" || lower.starts_with("es-") || lower.starts_with("es_") {
        Some(Lang::Es)
    } else if lower == "en" || lower.starts_with("en-") || lower.starts_with("en_") {
        Some(Lang::En)
    } else {
        None
    }
}

pub fn init_from_env() {
    if EXPLICIT.load(Ordering::Relaxed) == 0
        && let Ok(val) = std::env::var("RTPLUS_LANG")
        && let Some(lang) = parse_lang(&val)
    {
        LANG.store(lang as u8, Ordering::Relaxed);
    }
}

pub fn set_lang(lang: Lang, explicit: bool) {
    if explicit {
        EXPLICIT.store(1, Ordering::Relaxed);
    } else if EXPLICIT.load(Ordering::Relaxed) != 0 {
        return;
    }
    LANG.store(lang as u8, Ordering::Relaxed);
}

pub fn current_lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Es,
    }
}

pub fn is_en() -> bool {
    current_lang() == Lang::En
}

pub fn tr<'a>(es: &'a str, en: &'a str) -> &'a str {
    if is_en() { en } else { es }
}

/// Como `format!`, con el texto en cada idioma y los mismos datos para los dos.
#[macro_export]
macro_rules! trf {
    ($es:literal, $en:literal $($args:tt)*) => {
        if $crate::i18n::is_en() { format!($en $($args)*) } else { format!($es $($args)*) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_es_and_en_codes() {
        assert_eq!(parse_lang("es"), Some(Lang::Es));
        assert_eq!(parse_lang("es-MX"), Some(Lang::Es));
        assert_eq!(parse_lang("en"), Some(Lang::En));
        assert_eq!(parse_lang("en_US"), Some(Lang::En));
        assert_eq!(parse_lang("fr"), None);
    }
}
