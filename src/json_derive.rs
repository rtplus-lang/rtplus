//! Funciones que acompañan a un `json struct` o `json enum`: `<tipo>_to_json` y
//! `<tipo>_from_json`. Se escriben en RT+ y se apoyan en las de `std/json`.

use crate::ast::{TopLevel, TypeName};
use crate::diagnostic::Diagnostics;
use crate::lexer::{self, Token, TokenKind};
use crate::loader::STD_PREFIX;
use crate::span::Span;

/// `ClienteNuevo` -> `cliente_nuevo`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    let mut low = false;
    for c in name.chars() {
        if c.is_uppercase() && low {
            out.push('_');
        }
        low = c.is_lowercase() || c.is_ascii_digit();
        out.extend(c.to_lowercase());
    }
    out
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' | '$' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Función de otro tipo `json`, también si viene de un módulo con alias.
fn of_type(name: &str, suffix: &str) -> String {
    match name.rsplit_once('.') {
        Some((alias, n)) => format!("{}.{}_{}", alias, snake(n), suffix),
        None => format!("{}_{}", snake(name), suffix),
    }
}

/// El tipo escrito en RT+, o `None` si no se puede pasar a JSON.
fn written(ty: &TypeName) -> Option<String> {
    Some(match ty {
        TypeName::I32 => "int".into(),
        TypeName::I64 => "i64".into(),
        TypeName::F64 => "float".into(),
        TypeName::Bool => "bool".into(),
        TypeName::Str => "str".into(),
        TypeName::Named(n) => n.clone(),
        TypeName::List(t) => format!("[{}]", written(t)?),
        // `null` no distingue `None` de `Some(None)`.
        TypeName::Option(t) if !matches!(**t, TypeName::Option(_)) => format!("Option<{}>", written(t)?),
        _ => return None,
    })
}

/// Expresión que lee la variable `x` de tipo `Json`, o que la escribe si es del tipo `ty`.
fn convert(ty: &TypeName, x: &str, read: bool, depth: usize) -> String {
    let simple = |r: &str, w: &str| if read { format!("json_read_{r}({x})") } else { format!("Json::{w}({x})") };
    match ty {
        TypeName::I32 => simple("int", "Num"),
        TypeName::I64 => simple("i64", "Big"),
        TypeName::F64 => simple("float", "Float"),
        TypeName::Bool => simple("bool", "Bool"),
        TypeName::Str => simple("str", "Str"),
        TypeName::Named(n) if n == "Json" => if read { format!("json_read_json({x})") } else { x.to_string() },
        TypeName::Named(n) => format!("{}({x})", of_type(n, if read { "from_json" } else { "to_json" })),
        TypeName::List(t) | TypeName::Option(t) => {
            let kind = if matches!(ty, TypeName::List(_)) { "list" } else { "option" };
            let inner = written(t).unwrap_or_default();
            let y = format!("y{depth}");
            let body = convert(t, &y, read, depth + 1);
            if read {
                format!("json_read_{kind}<{inner}>({x}, |{y}: Json| -> Result<{inner}, str> {{ {body} }})")
            } else {
                format!("json_write_{kind}<{inner}>({x}, |{y}: {inner}| -> Json {{ {body} }})")
            }
        }
        _ => String::new(),
    }
}

/// Código fuente por trozos. Los errores de cada trozo señalan el sitio que lo originó.
struct Out {
    tokens: Vec<Token>,
}

impl Out {
    fn add(&mut self, src: &str, at: Span, diags: &mut Diagnostics) {
        let mut toks = lexer::tokenize_with_file(src, at.file_id, diags);
        toks.pop(); // Eof
        for t in &mut toks {
            t.span = at;
            // Piezas internas de `std/json`: el programa no las ve, y puede tener otra igual.
            if let TokenKind::Ident(n) = &mut t.kind
                && (n == "json_field" || n.starts_with("json_read_") || n.starts_with("json_write_")) {
                    n.insert_str(0, STD_PREFIX);
                }
        }
        if let Some(t) = toks.first_mut() {
            t.preceded_by_newline = true;
        }
        self.tokens.append(&mut toks);
    }
}

/// `names` lleva el nombre en JSON de cada campo o variante, en orden.
pub fn functions(decl: &TopLevel, names: &[String], diags: &mut Diagnostics) -> Vec<Token> {
    let (name, is_pub, params, span) = match decl {
        TopLevel::Struct(s) => (&s.name, s.is_pub, &s.type_params, s.span),
        TopLevel::Enum(e) => (&e.name, e.is_pub, &e.type_params, e.span),
        _ => return lexer::tokenize("", diags),
    };
    let mut out = Out { tokens: Vec::new() };
    let before = diags.error_count();
    if !params.is_empty() {
        diags.error(crate::i18n::tr("un tipo 'json' no puede ser genérico", "a 'json' type cannot be generic"), span);
    }
    let vis = if is_pub { "pub " } else { "" };
    let fname = snake(name);
    let mut head = span;
    head.end = head.start + 1;
    match decl {
        TopLevel::Struct(s) => {
            for f in &s.fields {
                if written(&f.ty).is_none() {
                    let hint = if matches!(&f.ty, TypeName::Generic(n, _) if n.rsplit('.').next() == Some("Ref")) {
                        crate::i18n::tr("guarda el valor en lugar de la caja: 'ref_get' lo lee", "store the value instead of the box: 'ref_get' reads it")
                    } else {
                        crate::i18n::tr("usa int, i64, float, bool, str, Json, listas, Option u otro tipo 'json'", "use int, i64, float, bool, str, Json, lists, Option or another 'json' type")
                    };
                    diags.error_with_hint(
                        crate::trf!("el campo '{}' tiene un tipo que no se puede pasar a JSON", "field '{}' has a type that cannot be turned into JSON", f.name),
                        f.span,
                        hint,
                    );
                }
            }
            if diags.error_count() == before {
                out.add(&format!("{vis}fn {fname}_to_json(v: {name}) -> Json {{ let mut out: [JsonEntry] = []"), head, diags);
                for (f, key) in s.fields.iter().zip(names) {
                    let val = convert(&f.ty, &format!("v.{}", f.name), false, 0);
                    out.add(&format!("push(out, JsonEntry {{ key: {}, val: {val} }})", quoted(key)), f.span, diags);
                }
                out.add("Json::Obj(out) }", head, diags);
                out.add(&format!("{vis}fn {fname}_from_json(j: Json) -> Result<{name}, str> {{"), head, diags);
                for (i, (f, key)) in s.fields.iter().zip(names).enumerate() {
                    let ty = written(&f.ty).unwrap_or_default();
                    let read = convert(&f.ty, "x", true, 0);
                    out.add(
                        &format!("let f{i} = match json_field<{ty}>(j, {}, |x: Json| -> Result<{ty}, str> {{ {read} }}) {{ Ok(v) => v, Err(e) => {{ return Err(e) }}, }}", quoted(key)),
                        f.span,
                        diags,
                    );
                }
                let fields: Vec<String> = s.fields.iter().enumerate().map(|(i, f)| format!("{}: f{i}", f.name)).collect();
                out.add(&format!("Ok({name} {{ {} }}) }}", fields.join(", ")), head, diags);
            }
        }
        TopLevel::Enum(e) => {
            for v in e.variants.iter().filter(|v| !v.fields.is_empty()) {
                diags.error(crate::trf!("la variante '{}' lleva datos y no se puede pasar a JSON", "variant '{}' carries data and cannot be turned into JSON", v.name), v.span);
            }
            if diags.error_count() == before {
                let arms = |f: &dyn Fn(&str, &str) -> String| -> String {
                    e.variants.iter().zip(names).map(|(v, key)| f(&v.name, &quoted(key))).collect()
                };
                let to = arms(&|v, key| format!("{name}::{v} => {key}, "));
                out.add(&format!("{vis}fn {fname}_to_json(v: {name}) -> Json {{ Json::Str(match v {{ {to} }}) }}"), head, diags);
                let from = arms(&|v, key| format!("if s == {key} {{ return Ok({name}::{v}) }} "));
                out.add(
                    &format!("{vis}fn {fname}_from_json(j: Json) -> Result<{name}, str> {{ match j {{ Json::Str(s) => {{ {from} Err(\": valor desconocido \" + s) }}, _ => Err(\": se esperaba un texto\"), }} }}"),
                    head,
                    diags,
                );
            }
        }
        _ => {}
    }
    let mut eof = lexer::tokenize("", diags);
    out.tokens.append(&mut eof);
    out.tokens
}
