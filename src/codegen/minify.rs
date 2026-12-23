//! Quita comentarios y espacios del puente `.mjs` publicado. No cambia nombres ni expresiones.
//!
//! Solo procesa el JavaScript que genera `js_bridge`. Una expresión regular justo después de
//! `)`, `]` o `}` se tomaría por una división.

/// Palabras tras las que `/` empieza una expresión regular.
const BEFORE_REGEX: [&str; 8] = ["return", "typeof", "case", "in", "of", "delete", "void", "await"];

pub fn minify(js: &str) -> String {
    let src = js.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    // Por cada `${` abierto, cuántas llaves faltan por cerrar dentro.
    let mut templates: Vec<u32> = Vec::new();
    let mut gap = Gap::None;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        let from = i;
        match c {
            b'\n' => {
                gap = Gap::Line;
                i += 1;
                continue;
            }
            b' ' | b'\t' | b'\r' => {
                gap = gap.max(Gap::Space);
                i += 1;
                continue;
            }
            b'/' if src.get(i + 1) == Some(&b'/') => {
                while i < src.len() && src[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'/' if src.get(i + 1) == Some(&b'*') => {
                let len = js[i + 2..].find("*/").map_or(src.len() - i, |n| n + 4);
                gap = gap.max(if js[i..i + len].contains('\n') { Gap::Line } else { Gap::Space });
                i += len;
                continue;
            }
            b'"' | b'\'' => i = quoted_end(src, i, c),
            b'/' if starts_regex(&out) => i = regex_end(src, i),
            b'`' => i = template_end(src, i + 1, &mut templates),
            b'}' if templates.last() == Some(&0) => {
                templates.pop();
                i = template_end(src, i + 1, &mut templates);
            }
            _ => {
                match (c, templates.last_mut()) {
                    (b'{', Some(open)) => *open += 1,
                    (b'}', Some(open)) => *open -= 1,
                    _ => {}
                }
                i += 1;
            }
        }
        if let Some(&last) = out.last() {
            match gap {
                Gap::Line if !joins(last, c) => out.push(b'\n'),
                Gap::Space if must_separate(last, c) => out.push(b' '),
                _ => {}
            }
        }
        gap = Gap::None;
        out.extend_from_slice(&src[from..i]);
    }
    out.push(b'\n');
    String::from_utf8(out).unwrap_or_else(|_| js.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Gap {
    None,
    Space,
    Line,
}

/// Un salto de línea que no separa dos instrucciones.
fn joins(last: u8, next: u8) -> bool {
    b"{([,;:?&|=<*.".contains(&last) || b"})],;:?.&|=".contains(&next)
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'\\' | b'#') || c >= 0x80
}

fn must_separate(last: u8, next: u8) -> bool {
    (is_word(last) && is_word(next))
        || (last == next && matches!(last, b'+' | b'-' | b'/'))
        || (last.is_ascii_digit() && next == b'.')
}

fn starts_regex(out: &[u8]) -> bool {
    let Some(&last) = out.last() else { return true };
    if !is_word(last) {
        return !matches!(last, b')' | b']' | b'}' | b'"' | b'\'' | b'`');
    }
    let from = out.iter().rposition(|&c| !is_word(c)).map_or(0, |p| p + 1);
    BEFORE_REGEX.iter().any(|w| w.as_bytes() == &out[from..])
}

/// Posición tras las comillas que cierran el texto que empieza en `i`.
fn quoted_end(src: &[u8], mut i: usize, quote: u8) -> usize {
    i += 1;
    while i < src.len() && src[i] != quote {
        i += if src[i] == b'\\' { 2 } else { 1 };
    }
    (i + 1).min(src.len())
}

fn regex_end(src: &[u8], mut i: usize) -> usize {
    let mut in_class = false;
    i += 1;
    while i < src.len() && (in_class || src[i] != b'/') {
        match src[i] {
            b'\\' => i += 1,
            b'[' => in_class = true,
            b']' => in_class = false,
            _ => {}
        }
        i += 1;
    }
    (i + 1).min(src.len())
}

/// Posición tras el texto de una plantilla: su comilla final o el `${` que abre una expresión.
fn template_end(src: &[u8], mut i: usize, templates: &mut Vec<u32>) -> usize {
    while i < src.len() {
        match src[i] {
            b'\\' => i += 1,
            b'`' => return i + 1,
            b'$' if src.get(i + 1) == Some(&b'{') => {
                templates.push(0);
                return i + 2;
            }
            _ => {}
        }
        i += 1;
    }
    src.len()
}

#[cfg(test)]
mod tests {
    use super::minify;

    #[test]
    fn keeps_strings_templates_and_regexes() {
        let js = "const a = \"x  // y\"; // fin\n  let b = `  ${ a + `/* ${ { c: 1 }.c } */` }  `;\n/* dos\nlíneas */\nreturn /[/ ]  \\/ /.test(b) ? 4 / 2 / 1 : a  +  +b;\n";
        assert_eq!(
            minify(js),
            "const a=\"x  // y\";let b=`  ${a+`/* ${{c:1}.c} */`}  `;return/[/ ]  \\/ /.test(b)?4/2/1:a+ +b;\n"
        );
    }

    #[test]
    fn keeps_line_breaks_that_end_a_statement() {
        assert_eq!(minify("const f = () => {\n  a()\n  b++\n  c\n}\n(d)\n"), "const f=()=>{a()\nb++\nc}\n(d)\n");
    }
}
