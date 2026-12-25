//! Rutas y direcciones `file://` iguales en Linux, macOS y Windows.

use std::io;
use std::path::{Path, PathBuf};

/// `fs::canonicalize` sin el prefijo `\\?\` de Windows: se vería en los mensajes y no sirve en
/// una dirección. Úsala siempre en su lugar, o dos rutas del mismo archivo no serían iguales.
pub fn canonical(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    let full = std::fs::canonicalize(path)?;
    if !cfg!(windows) {
        return Ok(full);
    }
    let text = full.to_str().and_then(without_prefix);
    Ok(text.map_or(full, PathBuf::from))
}

/// Quita `\\?\` de `\\?\C:\...`. Una ruta larga lo necesita para poder abrirse.
fn without_prefix(path: &str) -> Option<String> {
    let rest = path.strip_prefix(r"\\?\")?;
    (has_drive(rest) && rest.len() < 260).then(|| rest.to_string())
}

fn has_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() > 1 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

/// Dirección `file://` de una ruta absoluta.
pub fn to_url(path: &Path) -> String {
    url_of(&path.to_string_lossy(), cfg!(windows))
}

fn url_of(path: &str, windows: bool) -> String {
    let mut text = path.to_string();
    if windows {
        let plain = path.strip_prefix(r"\\?\UNC\").map(|p| format!(r"\\{}", p));
        text = plain.unwrap_or_else(|| path.trim_start_matches(r"\\?\").to_string()).replace('\\', "/");
    }
    // `C:/x` lleva una barra más; `//servidor/x` ya trae las dos.
    let drive = windows && has_drive(&text);
    let mut url = String::from(if drive { "file:///" } else if text.starts_with("//") { "file:" } else { "file://" });
    for (i, b) in text.bytes().enumerate() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) || (drive && i == 1) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{:02X}", b));
        }
    }
    url
}

/// Ruta de lo que sigue a `file://`, ya sin `%XX`.
pub fn from_url(rest: &str) -> PathBuf {
    PathBuf::from(path_of(rest, cfg!(windows)))
}

fn path_of(rest: &str, windows: bool) -> String {
    match rest.strip_prefix('/') {
        Some(path) if windows && has_drive(path) => path.replace('/', "\\"),
        None if windows => format!(r"\\{}", rest.replace('/', "\\")),
        _ => rest.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_in_each_system() {
        assert_eq!(url_of("/home/añ o/a#b.rt", false), "file:///home/a%C3%B1%20o/a%23b.rt");
        assert_eq!(url_of(r"C:\Mis cosas\a.rt", true), "file:///C:/Mis%20cosas/a.rt");
        assert_eq!(url_of(r"\\?\C:\a.rt", true), "file:///C:/a.rt");
        assert_eq!(url_of(r"\\?\UNC\equipo\x\a.rt", true), "file://equipo/x/a.rt");
        assert_eq!(path_of("/home/a.rt", false), "/home/a.rt");
        assert_eq!(path_of("/c:/Mis cosas/a.rt", true), r"c:\Mis cosas\a.rt");
        assert_eq!(path_of("equipo/x/a.rt", true), r"\\equipo\x\a.rt");
        assert_eq!(without_prefix(r"\\?\D:\a"), Some(r"D:\a".to_string()));
        assert_eq!(without_prefix(r"\\?\UNC\equipo\a"), None);
    }
}
