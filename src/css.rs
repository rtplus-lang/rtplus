//! Aviso de clases sin CSS: compara las clases escritas en los `.rt` con las de los `.css` del
//! proyecto. No entiende CSS entero; ante la duda da la clase por buena, para no avisar de más.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::project::ProjectConfig;

/// Clases con estilo en un proyecto y las que `rt.toml` pide no comprobar.
pub struct ProjectStyles {
    classes: HashSet<String>,
    /// Las que busca el código, como `test_text(".total")`, en cualquier archivo del proyecto:
    /// sirven para encontrar el elemento, así que pueden no tener CSS.
    selected: HashSet<String>,
    ignore: Vec<String>,
    tailwind: bool,
}

impl ProjectStyles {
    /// Los estilos del proyecto que contiene `dir`. `None` si no hay nada con qué comparar: sin
    /// `rt.toml`, sin ningún `.css` o si falta el CSS que genera Tailwind.
    pub fn find(dir: &Path) -> Option<Self> {
        let dir = crate::paths::canonical(dir).ok()?;
        let root = dir.ancestors().find(|d| d.join("rt.toml").is_file())?;
        // Un `rt.toml` con errores ya lo explican los comandos.
        let cfg = ProjectConfig::load(root).ok()??.0;
        if cfg.css_libs.iter().any(|u| u.starts_with("https://") || u.starts_with("http://")) {
            return None;
        }
        let ignore = cfg.css_ignore;
        let mut found = Found::default();
        found.read_dir(root);
        if found.sheets == 0 || (found.tailwind_source && !found.tailwind_output) {
            return None;
        }
        Some(Self { classes: found.classes, selected: found.selected, ignore, tailwind: found.tailwind_output })
    }

    pub fn has(&self, class: &str) -> bool {
        self.classes.contains(class)
            || self.selected.contains(class)
            || self.ignore.iter().any(|rule| match rule.strip_suffix('*') {
                Some(start) => class.starts_with(start),
                None => rule == class,
            })
            // Marcas de Tailwind: solo las usan otras clases, como `group-hover:underline`.
            || (self.tailwind && matches!(class.split('/').next(), Some("group" | "peer")))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.classes.iter().map(String::as_str)
    }
}

#[derive(Default)]
struct Found {
    classes: HashSet<String>,
    selected: HashSet<String>,
    sheets: usize,
    tailwind_source: bool,
    tailwind_output: bool,
}

impl Found {
    fn read_dir(&mut self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            // `file_type` no sigue enlaces simbólicos: no hay ciclos ni se sale del proyecto.
            let Ok(kind) = entry.file_type() else { continue };
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_dir() {
                if !name.starts_with('.') && !matches!(&*name, "target" | "node_modules") {
                    self.read_dir(&path);
                }
            } else if kind.is_file() {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if ext == "css" {
                    if let Ok(css) = fs::read_to_string(&path) {
                        self.sheets += 1;
                        self.tailwind_output |= css.contains("tailwindcss v");
                        self.tailwind_source |= css.contains("@import \"tailwindcss") || css.contains("@import 'tailwindcss");
                        class_selectors(&css, &mut self.classes);
                    }
                } else if ext == "rt" {
                    selected_classes(&fs::read_to_string(&path).unwrap_or_default(), &mut self.selected);
                } else if ext == "html" {
                    // Los `<style>` de la página también cuentan.
                    let html = fs::read_to_string(&path).unwrap_or_default();
                    for block in html.split("<style").skip(1) {
                        class_selectors(block.split("</style").next().unwrap_or(""), &mut self.classes);
                    }
                }
            }
        }
    }
}

/// Añade a `out` las clases de los selectores de `test_*` y `dom_query` en el código `src`.
fn selected_classes(src: &str, out: &mut HashSet<String>) {
    for (at, _) in src.match_indices("(\"") {
        let name = src[..at].rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        if name.starts_with("test_") || name == "dom_query" {
            class_selectors(src[at + 2..].split('"').next().unwrap_or(""), out);
        }
    }
}

/// Añade a `out` cada `.nombre` de `css`, sin los comentarios y con los escapes resueltos:
/// `.hover\:w-1\/2` es la clase `hover:w-1/2`.
pub fn class_selectors(css: &str, out: &mut HashSet<String>) {
    let mut chars = css.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut last = ' ';
            for c in chars.by_ref() {
                if last == '*' && c == '/' {
                    break;
                }
                last = c;
            }
        } else if c == '\\' {
            // Un punto escapado es parte de un nombre: `w-1\.5`.
            chars.next();
        } else if c == '.' {
            let mut name = String::new();
            while let Some(&c) = chars.peek() {
                if c == '\\' {
                    chars.next();
                    let mut hex = String::new();
                    while let Some(&d) = chars.peek().filter(|d| d.is_ascii_hexdigit() && hex.len() < 6) {
                        hex.push(d);
                        chars.next();
                    }
                    if hex.is_empty() {
                        name.extend(chars.next());
                    } else {
                        name.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
                        // El espacio que cierra un escape numérico no es parte del nombre.
                        chars.next_if(|c| c.is_ascii_whitespace());
                    }
                } else if c.is_ascii_alphanumeric() || c == '-' || c == '_' || !c.is_ascii() {
                    // `.5rem` es un número.
                    if name.is_empty() && c.is_ascii_digit() {
                        break;
                    }
                    name.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            if !name.is_empty() {
                out.insert(name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes(css: &str) -> Vec<String> {
        let mut out = HashSet::new();
        class_selectors(css, &mut out);
        let mut out: Vec<String> = out.into_iter().collect();
        out.sort();
        out
    }

    #[test]
    fn finds_class_selectors() {
        assert_eq!(classes(".a.b > .c:hover, p.d::after { margin: .5rem }"), ["a", "b", "c", "d"]);
        assert_eq!(classes("/* .no */ .a { & .b { } &.c { } } /**/ .d {}"), ["a", "b", "c", "d"]);
        assert_eq!(classes(".año-1 {} ._x {} .--y {}"), ["--y", "_x", "año-1"]);
        assert_eq!(classes(""), Vec::<String>::new());
        assert_eq!(classes(".a { } /* sin cerrar .b"), ["a"]);
    }

    #[test]
    fn finds_classes_used_to_look_up_elements() {
        let mut out = HashSet::new();
        selected_classes("test_text(\".a .b\") ui_el(\"p\", \".c\") mi_test_x(\".d\") dom_query(\"#e\") test_count(\".f", &mut out);
        let mut out: Vec<_> = out.into_iter().collect();
        out.sort();
        assert_eq!(out, ["a", "b", "f"]);
    }

    #[test]
    fn resolves_escapes() {
        assert_eq!(classes(r".hover\:w-1\/2:hover {}"), ["hover:w-1/2"]);
        assert_eq!(classes(r".p-1\.5 {}"), ["p-1.5"]);
        assert_eq!(classes(r".\32 xl\:p-1 {}"), ["2xl:p-1"]);
        assert_eq!(classes(r".max-w-\[26rem\] {}"), ["max-w-[26rem]"]);
        assert_eq!(classes(r".a\"), ["a"]);
    }
}
