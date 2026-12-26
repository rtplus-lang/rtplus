//! Lectura de `rt.toml`: la parte de TOML que usa RT+, sin dar por bueno nada que no entienda.

use crate::hints;

/// Una clave con su valor tal como está escrito.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// Línea donde empieza, desde 1.
    pub line: usize,
    pub section: String,
    pub key: String,
    pub value: String,
}

/// Lo que hay fuera y dentro de las comillas, carácter a carácter.
#[derive(Default)]
struct Quotes {
    open: Option<char>,
    escaped: bool,
}

impl Quotes {
    /// Avanza un carácter y dice si está fuera de un texto. Las comillas cuentan como dentro.
    fn outside(&mut self, c: char) -> bool {
        match self.open {
            // Entre comillas simples, `\` es un carácter más.
            Some('"') if self.escaped => self.escaped = false,
            Some('"') if c == '\\' => self.escaped = true,
            Some(q) if c == q => self.open = None,
            Some(_) => {}
            None if matches!(c, '"' | '\'') => self.open = Some(c),
            None => return true,
        }
        false
    }
}

/// Quita el comentario final y cuenta los corchetes y llaves que quedan abiertos.
fn scan(line: &str) -> (&str, i32) {
    let mut quotes = Quotes::default();
    let mut depth = 0;
    for (i, c) in line.char_indices() {
        if quotes.outside(c) {
            match c {
                '#' => return (&line[..i], depth),
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
        }
    }
    (line, depth)
}

/// Byte del primer `wanted` que no está en un texto.
fn find_outside(s: &str, wanted: char) -> Option<usize> {
    let mut quotes = Quotes::default();
    s.char_indices().find(|&(_, c)| quotes.outside(c) && c == wanted).map(|(i, _)| i)
}

/// Contenido de un texto entre comillas dobles o simples.
pub fn text(value: &str) -> Result<String, String> {
    let quote = match value.chars().next() {
        Some(q @ ('"' | '\'')) => q,
        _ => return Err(crate::trf!("falta poner entre comillas el texto: \"{}\"", "the text must be in quotes: \"{}\"", value)),
    };
    let unclosed = || crate::trf!("texto mal cerrado {}", "badly closed text {}", value);
    let mut out = String::new();
    let mut chars = value[1..].chars();
    loop {
        match chars.next().ok_or_else(unclosed)? {
            c if c == quote => {
                return if chars.next().is_none() { Ok(out) } else { Err(unclosed()) };
            }
            '\\' if quote == '"' => out.push(match chars.next().ok_or_else(unclosed)? {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                c @ ('"' | '\\') => c,
                c => return Err(crate::trf!("'\\{}' no vale en {}: para una barra, escribe '\\\\'", "'\\{}' is not valid in {}: for a backslash, write '\\\\'", c, value)),
            }),
            c => out.push(c),
        }
    }
}

/// Parte `a, b` por las comas que no están en un texto.
pub fn split_items(list: &str) -> Vec<&str> {
    let mut quotes = Quotes::default();
    list.split(|c| quotes.outside(c) && c == ',').map(str::trim).filter(|p| !p.is_empty()).collect()
}

/// `clave = valor`, sin comillas en la clave.
pub fn pair(src: &str) -> Option<(String, &str)> {
    let (key, value) = src.split_at(find_outside(src, '=')?);
    let (key, value) = (key.trim(), value[1..].trim());
    let key = if key.starts_with(['"', '\'']) { text(key).ok()? } else { key.to_string() };
    (!key.is_empty() && !value.is_empty()).then_some((key, value))
}

/// Las claves del archivo, en orden. Una lista o tabla puede ocupar varias líneas.
pub fn entries(src: &str) -> Result<Vec<Entry>, (usize, String)> {
    let mut out: Vec<Entry> = Vec::new();
    let mut section = String::new();
    let mut array_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    // Algunos editores de Windows empiezan el archivo con esta marca.
    let mut lines = src.trim_start_matches('\u{feff}').lines().enumerate();
    while let Some((idx, raw)) = lines.next() {
        let (first, mut depth) = scan(raw);
        let first = first.trim();
        if first.is_empty() {
            continue;
        }
        let at = |message: String| (idx + 1, message);
        if first.starts_with("[[") {
            let Some(name) = first.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) else {
                return Err(at(crate::trf!("línea inválida '{}': una lista de secciones se escribe [[modules]]", "invalid line '{}': a list of sections is written [[modules]]", first)));
            };
            let base = name.trim().to_string();
            let count = array_counts.entry(base.clone()).or_insert(0);
            section = format!("{}#{}", base, *count);
            *count += 1;
            continue;
        }
        if first.starts_with('[') {
            let Some(name) = first.strip_prefix('[').and_then(|l| l.strip_suffix(']')) else {
                return Err(at(crate::trf!("línea inválida '{}': una sección se escribe [build]", "invalid line '{}': a section is written [build]", first)));
            };
            section = name.trim().to_string();
            continue;
        }
        let mut whole = first.to_string();
        while depth > 0 {
            let Some((_, raw)) = lines.next() else {
                return Err(at(crate::trf!("no se cierra la lista o tabla que empieza en '{}'", "the list or table that starts at '{}' is not closed", first)));
            };
            let (more, change) = scan(raw);
            depth += change;
            whole.push(' ');
            whole.push_str(more.trim());
        }
        let Some((key, value)) = pair(&whole) else {
            return Err(at(crate::trf!("línea inválida '{}': se esperaba clave = valor", "invalid line '{}': expected key = value", first)));
        };
        if let Some(old) = out.iter().find(|e| e.section == section && e.key == key) {
            return Err(at(crate::trf!("'{}' ya está en la línea {}: deja solo una", "'{}' is already on line {}: leave only one", key, old.line)));
        }
        out.push(Entry { line: idx + 1, section: section.clone(), key, value: value.to_string() });
    }
    Ok(out)
}

/// Explica una sección o clave que no existe. `known` son las secciones con sus claves.
pub fn unknown(section: &str, key: &str, known: &[(&str, &[&str])]) -> String {
    let base_section = section.split('#').next().unwrap_or(section);
    let own = known.iter().find(|(name, _)| *name == base_section).map(|(_, keys)| *keys);
    let home = known.iter().find(|(_, keys)| keys.contains(&key)).map(|(name, _)| *name);
    if own.is_none() && !base_section.is_empty() {
        let names = known.iter().map(|(name, _)| *name);
        return match hints::closest(base_section, names.clone()) {
            Some(name) => crate::trf!("sección desconocida [{}]: ¿querías decir [{}]?", "unknown section [{}]: did you mean [{}]?", base_section, name),
            None => crate::trf!("sección desconocida [{}]: usa {}", "unknown section [{}]: use {}", base_section, names.map(|n| format!("[{}]", n)).collect::<Vec<_>>().join(", ")),
        };
    }
    let place = if base_section.is_empty() { crate::i18n::tr("fuera de una sección", "outside a section").to_string() } else { crate::trf!("en [{}]", "in [{}]", base_section) };
    let help = match (home, own) {
        (Some(home), _) => crate::trf!("va en [{}]", "it goes in [{}]", home),
        (None, Some(keys)) => match hints::closest(key, keys.iter().copied()) {
            Some(name) => crate::trf!("¿querías decir '{}'?", "did you mean '{}'?", name),
            None => crate::trf!("usa {}", "use {}", keys.join(", ")),
        },
        (None, None) => crate::i18n::tr("pon encima su sección, como [build]", "put its section above it, such as [build]").to_string(),
    };
    crate::trf!("clave desconocida '{}' {}: {}", "unknown key '{}' {}: {}", key, place, help)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_editors_write() {
        let src = "\u{feff}[a] # uno\r\nx = 'c:\\d#1' # dos\r\nlist = [\r\n  \"p,q\", # tres\r\n  'r',\r\n]\r\n\"/k\" = \"a\\\\b\\\"\"\r\n";
        let got = entries(src).unwrap();
        let shown: Vec<_> = got.iter().map(|e| (e.line, e.key.as_str(), e.value.as_str())).collect();
        assert_eq!(shown, [(2, "x", "'c:\\d#1'"), (3, "list", "[ \"p,q\", 'r', ]"), (7, "/k", "\"a\\\\b\\\"\"")]);
        assert_eq!(text(&got[0].value).unwrap(), "c:\\d#1");
        assert_eq!(text(&got[2].value).unwrap(), "a\\b\"");
        assert_eq!(split_items("\"p,q\", 'r',"), ["\"p,q\"", "'r'"]);
    }

    #[test]
    fn rejects_what_it_does_not_understand() {
        for (src, line, expected) in [
            ("[a]\nx = 1\nx = 2", 3, "ya está en la línea 2"),
            ("[a\nx = 1", 1, "línea inválida '[a'"),
            ("[a]\n\nx", 3, "clave = valor"),
            ("x =", 1, "clave = valor"),
            ("[a]\nx = [\n1,\n", 2, "no se cierra"),
        ] {
            let (at, message) = entries(src).unwrap_err();
            assert!(at == line && message.contains(expected), "{:?}: {} {}", src, at, message);
        }
        for bad in ["dist", "\"a", "\"a\" \"b\"", "\"\"\"a\"\"\"", "\"C:\\dist\"", "'"] {
            assert!(text(bad).is_err(), "{}", bad);
        }
    }
}
