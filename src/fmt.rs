//! Formateador de código `rt+`.
//!
//! Trabaja sobre los tokens del archivo original, no sobre el AST: cada token y
//! cada comentario se copia tal cual y solo cambian los espacios. Así no puede
//! perder paréntesis, argumentos de tipo, `|>` ni comentarios. Respeta los
//! saltos de línea del autor (deja como máximo una línea en blanco).

use crate::diagnostic::Diagnostics;
use crate::lexer::{self, Token, TokenKind};

const INDENT: &str = "    ";

/// Formatea `src`, que ya debe haber pasado el análisis sintáctico.
pub fn format(src: &str) -> Result<String, String> {
    let src = src.replace("\r\n", "\n");
    let tokens = lex(&src)?;
    let out = layout(&src, &tokens);
    // Red de seguridad: ante cualquier diferencia no se devuelve nada.
    if signature(&out, &lex(&out)?) != signature(&src, &tokens) {
        return Err(crate::i18n::tr("fmt: el resultado cambiaría el programa; no se modificó nada\n", "fmt: the result would change the program; nothing was modified\n").to_string());
    }
    Ok(out)
}

fn lex(src: &str) -> Result<Vec<Token>, String> {
    let mut diags = Diagnostics::new();
    let tokens = lexer::tokenize(src, &mut diags);
    if diags.has_errors() {
        return Err(crate::i18n::tr("fmt: el archivo tiene errores léxicos\n", "fmt: the file has lexical errors\n").to_string());
    }
    Ok(tokens)
}

fn text<'a>(src: &'a str, t: &Token) -> &'a str {
    &src[t.span.start..t.span.end]
}

fn signature<'a>(src: &'a str, tokens: &[Token]) -> Vec<(&'a str, bool)> {
    tokens
        .iter()
        .filter(|t| t.kind != TokenKind::Eof)
        .map(|t| (text(src, t), t.preceded_by_newline))
        .collect()
}

/// Un comentario y el espacio en blanco que lo precede.
struct Comment<'a> {
    space: &'a str,
    text: &'a str,
}

/// Separa el hueco entre dos tokens en comentarios y el espacio final.
fn split_gap(gap: &str) -> (Vec<Comment<'_>>, &str) {
    let bytes = gap.as_bytes();
    let mut comments = Vec::new();
    let mut space_start = 0;
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] != b'/' || (bytes[i + 1] != b'/' && bytes[i + 1] != b'*') {
            i += 1;
            continue;
        }
        let start = i;
        if bytes[i + 1] == b'/' {
            i = gap[i..].find('\n').map_or(gap.len(), |n| i + n);
        } else {
            let mut depth = 0;
            while i < bytes.len() {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        }
        comments.push(Comment {
            space: &gap[space_start..start],
            text: gap[start..i].trim_end(),
        });
        space_start = i;
    }
    (comments, &gap[space_start..])
}

/// Espacio entre dos tokens de la misma línea.
fn spacing(prev: &str, next: &str, had_space: bool) -> &'static str {
    const BINARY: &[&str] = &[
        "=", "+=", "-=", "*=", "/=", "%=", "==", "!=", "=>", "->", "+", "*", "/", "%", "<=", ">=", "|>", "&", "^", "and", "or",
        "as",
    ];
    if matches!(next, "," | ";" | ")" | "]" | ":") || matches!(prev, "(" | "[") {
        ""
    } else if prev == "{" && next == "}" {
        ""
    } else if matches!(prev, "," | ";" | ":" | "{")
        || matches!(next, "{" | "}")
        || BINARY.contains(&prev)
        || BINARY.contains(&next)
        || had_space
    {
        " "
    } else {
        ""
    }
}

struct Printer {
    out: String,
    /// Línea de salida donde se abrió cada `{`, `(` o `[` sin cerrar.
    open: Vec<usize>,
    line: usize,
}

impl Printer {
    fn newline(&mut self, blank: bool) {
        if self.out.is_empty() {
            return;
        }
        self.out.push('\n');
        self.line += 1;
        if blank {
            self.out.push('\n');
            self.line += 1;
        }
    }

    /// Un nivel por cada línea que dejó algo abierto, no por cada paréntesis.
    fn indent(&mut self, extra: usize) {
        let mut lines = self.open.clone();
        lines.dedup();
        for _ in 0..lines.len() + extra {
            self.out.push_str(INDENT);
        }
    }
}

fn layout(src: &str, tokens: &[Token]) -> String {
    let mut p = Printer {
        out: String::new(),
        open: Vec::new(),
        line: 0,
    };
    let mut prev = "";
    let mut prev_end = 0;
    for (i, t) in tokens.iter().enumerate() {
        let tok = if t.kind == TokenKind::Eof {
            ""
        } else {
            text(src, t)
        };
        let gap = &src[prev_end..t.span.start];
        let (comments, space) = split_gap(gap);

        for c in &comments {
            let newlines = c.space.matches('\n').count();
            if newlines > 0 || p.out.is_empty() {
                p.newline(newlines > 1);
                p.indent(0);
            } else if c.space.is_empty() && c.text.starts_with("//") {
                p.out.push(' ');
            } else {
                p.out.push_str(c.space);
            }
            p.line += c.text.matches('\n').count();
            p.out.push_str(c.text);
        }

        if tok.is_empty() {
            break;
        }

        // Los cierres al principio de una línea se sangran como su apertura.
        let newlines = space.matches('\n').count();
        let starts_line = newlines > 0 || (i == 0 && !comments.is_empty());
        if starts_line {
            for closer in &tokens[i..] {
                if !matches!(text(src, closer), ")" | "]" | "}")
                    || (closer.preceded_by_newline && closer.span != t.span)
                {
                    break;
                }
                p.open.pop();
            }
            p.newline(newlines > 1);
            let continuation = matches!(tok, "|>" | "." | "+" | "*" | "/" | "and" | "or")
                || matches!(prev, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "+" | "->" | "|>" | "and" | "or");
            p.indent(usize::from(continuation));
            p.out.push_str(tok);
        } else {
            if matches!(tok, ")" | "]" | "}") && !closed_at_line_start(src, tokens, i) {
                p.open.pop();
            }
            if !comments.is_empty() {
                p.out.push_str(space);
            } else if i > 0 {
                p.out.push_str(spacing(prev, tok, !space.is_empty()));
            }
            p.out.push_str(tok);
        }

        if matches!(tok, "(" | "[" | "{") {
            p.open.push(p.line);
        }
        prev = tok;
        prev_end = t.span.end;
    }
    if !p.out.is_empty() {
        p.out.push('\n');
    }
    p.out
}

/// ¿Forma este cierre parte de la serie de cierres que empieza su línea?
/// Si es así ya se descontó al sangrarla.
fn closed_at_line_start(src: &str, tokens: &[Token], i: usize) -> bool {
    let mut j = i;
    while matches!(text(src, &tokens[j]), ")" | "]" | "}") {
        if tokens[j].preceded_by_newline {
            return true;
        }
        if j == 0 {
            break;
        }
        j -= 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn keeps_comments_parens_and_type_args() {
        let src = "// cabecera\nmodule d\n\n\n\n/* bloque\n   dos */\nfn f(a:int)->int{ // cola\n// dentro\nlet b=(a+1)*2\nlet c = -(a) |> id<int>(_)\nb+c\n// antes del cierre\n}\n";
        let want = "// cabecera\nmodule d\n\n/* bloque\n   dos */\nfn f(a: int) -> int { // cola\n    // dentro\n    let b = (a + 1) * 2\n    let c = -(a) |> id<int>(_)\n    b + c\n    // antes del cierre\n}\n";
        assert_eq!(format(src).unwrap(), want);
        assert_eq!(format(want).unwrap(), want);
    }

    #[test]
    fn indents_one_level_per_opening_line() {
        let src = "fn v() {\nel(\"a\", [\nb(1, || {\nc()\n}),\n])\n}\n";
        let want = "fn v() {\n    el(\"a\", [\n        b(1, || {\n            c()\n        }),\n    ])\n}\n";
        assert_eq!(format(src).unwrap(), want);
    }
}
