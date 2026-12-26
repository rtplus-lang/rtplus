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

fn starts_with_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.len() >= needle.len() && haystack[..needle.len()].eq_ignore_ascii_case(needle)
}

fn find_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
}

/// Minifica HTML de producción: elimina comentarios `<!-- ... -->` y colapsa espacios entre
/// etiquetas, conservando intacto el contenido de `<script>`, `<style>`, `<pre>` y `<textarea>`.
pub fn minify_html(html: &str) -> String {
    let bytes = html.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    let mut in_raw: Option<&'static [u8]> = None;
    while i < bytes.len() {
        if let Some(end_tag) = in_raw {
            if let Some(pos) = find_ignore_ascii_case(&bytes[i..], end_tag) {
                let end = i + pos + end_tag.len();
                out.push_str(&html[i..end]);
                i = end;
                in_raw = None;
                continue;
            }
            out.push_str(&html[i..]);
            break;
        }
        if html[i..].starts_with("<!--") {
            if let Some(end) = html[i + 4..].find("-->") {
                i += 4 + end + 3;
                continue;
            }
            break;
        }
        if bytes[i] == b'<' {
            for (open, close) in [
                (b"<script".as_slice(), b"</script>".as_slice()),
                (b"<style".as_slice(), b"</style>".as_slice()),
                (b"<pre".as_slice(), b"</pre>".as_slice()),
                (b"<textarea".as_slice(), b"</textarea>".as_slice()),
            ] {
                if starts_with_ignore_ascii_case(&bytes[i..], open)
                    && bytes
                        .get(i + open.len())
                        .is_some_and(|b| b.is_ascii_whitespace() || *b == b'>')
                    && let Some(gt) = html[i..].find('>') {
                        let end = i + gt + 1;
                        out.push_str(&html[i..end]);
                        i = end;
                        in_raw = Some(close);
                        break;
                    }
            }
            if in_raw.is_some() {
                continue;
            }
            if let Some(gt) = html[i..].find('>') {
                out.push_str(&html[i..=i + gt]);
                i += gt + 1;
                continue;
            }
        }
        if bytes[i].is_ascii_whitespace() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let prev_gt = out.ends_with('>');
            let next_lt = bytes.get(i) == Some(&b'<');
            if !(prev_gt && next_lt) && !out.is_empty() && i < bytes.len() {
                out.push(' ');
            }
            continue;
        }
        let ch = html[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out.trim().to_string()
}

const BRIDGE_PRIVATES: &[(&str, &str)] = &[
    ("getInstance", "_a"),
    ("writeStr", "_b"),
    ("handles", "_d"),
    ("safeTag", "_e"),
    ("evValue", "_f"),
    ("showModal", "_g"),
    ("onEvent", "_h"),
    ("httpDone", "_i"),
    ("httpStart", "_j"),
    ("routerHashFn", "_k"),
    ("routerPopFn", "_l"),
    ("routerHashK", "_m"),
    ("routerPopK", "_n"),
    ("themeQuery", "_o"),
    ("still", "_p"),
    ("edit", "_q"),
    ("inApp", "_r"),
    ("hold", "_s"),
    ("unpin", "_t"),
    ("pinned", "_u"),
];

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

/// Renombra símbolos privados internos del puente `.mjs` manteniendo intactos
/// `loadRtModule`, `rt.readStr`, propiedades del DOM y nombres de imports WASM.
pub fn obfuscate_bridge(js: &str) -> String {
    let src = js.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    let mut templates: Vec<u32> = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        match c {
            b'"' | b'\'' => {
                let end = quoted_end(src, i, c);
                out.extend_from_slice(&src[i..end]);
                i = end;
                continue;
            }
            b'/' if starts_regex(&out) => {
                let end = regex_end(src, i);
                out.extend_from_slice(&src[i..end]);
                i = end;
                continue;
            }
            b'`' => {
                let end = template_end(src, i + 1, &mut templates);
                out.extend_from_slice(&src[i..end]);
                i = end;
                continue;
            }
            b'}' if templates.last() == Some(&0) => {
                templates.pop();
                let end = template_end(src, i + 1, &mut templates);
                out.extend_from_slice(&src[i..end]);
                i = end;
                continue;
            }
            _ => {}
        }
        if is_ident_byte(c) && !c.is_ascii_digit() {
            let start = i;
            while i < src.len() && is_ident_byte(src[i]) {
                i += 1;
            }
            let ident = &js[start..i];
            let prev = out.iter().rev().find(|b| !b.is_ascii_whitespace()).copied();
            let next = src[i..].iter().find(|b| !b.is_ascii_whitespace()).copied();
            let is_prop_access = prev == Some(b'.');
            let is_obj_key = matches!(prev, Some(b'{') | Some(b',')) && next == Some(b':');
            let mapped = if !is_prop_access && !is_obj_key {
                BRIDGE_PRIVATES.iter().find(|(k, _)| *k == ident).map(|(_, v)| *v)
            } else {
                None
            };
            out.extend_from_slice(mapped.unwrap_or(ident).as_bytes());
            continue;
        }
        match (c, templates.last_mut()) {
            (b'{', Some(open)) => *open += 1,
            (b'}', Some(open)) => *open -= 1,
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| js.to_string())
}

#[cfg(test)]
mod tests {
    use super::{minify, minify_html, obfuscate_bridge};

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

    #[test]
    fn minifies_html_preserving_json_ld_and_spaces_in_text() {
        let raw = "<!DOCTYPE html>\n<html>\n  <!-- comentario -->\n  <head>\n    <script type=\"application/ld+json\">{\n  \"name\": \"App\"\n}</script>\n  </head>\n  <body>\n    <p>Hola   mundo</p>\n  </body>\n</html>\n";
        let min = minify_html(raw);
        assert!(!min.contains("comentario"));
        assert!(min.contains("<p>Hola mundo</p>"));
        assert!(min.contains("{\n  \"name\": \"App\"\n}"));
    }

    #[test]
    fn obfuscates_private_bridge_symbols_without_breaking_api() {
        let js = "const writeStr=(m,p)=>m;export function readStr(m,p){return m;}export async function loadRtModule(){return{readStr:(p)=>readStr(mem,p),writeStr:(s)=>writeStr(mem,s),x:obj.writeStr};}";
        let obf = obfuscate_bridge(js);
        assert!(obf.contains("const _b=(m,p)=>m;"), "{obf}");
        assert!(obf.contains("export function readStr(m,p)"), "{obf}");
        assert!(obf.contains("writeStr:(s)=>_b(mem,s)"), "{obf}");
        assert!(obf.contains("obj.writeStr"), "{obf}");
    }

    #[test]
    fn minifies_large_html_linearly() {
        let big = format!("<div>{}</div>", "<span>x</span>\n  ".repeat(20_000));
        let min = minify_html(&big);
        assert!(min.starts_with("<div><span>x</span>"));
        assert!(min.ends_with("<span>x</span></div>"));
    }
}
