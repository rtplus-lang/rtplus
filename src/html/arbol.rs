//! La página dibujada: del JSON del DOM a la misma `Forma` que `comprobar.rs`.

use std::rc::Rc;

use crate::html::comprobar::{self, AttrPuesto, AvisoPagina, Forma, Nodo};
use crate::html::elemento;
use crate::span::Span;

/// Prefijo de la línea que Node escribe con el árbol.
pub const MARCA: &str = "RTPLUS_ARBOL ";

/// Convierte el JSON del árbol dibujado y aplica E1 a E10, E12 y E14.
pub fn avisos_json(json: &str, http: &str) -> Vec<AvisoPagina> {
    let formas = formas_json(json);
    comprobar::comprobar_pagina(&formas, http)
}

/// Árbol JSON → formas. Un objeto o una lista de raíces.
pub(crate) fn formas_json(json: &str) -> Vec<Forma> {
    let v = parse_json(json.trim()).unwrap_or(Json::Nulo);
    let mut n = 0usize;
    match v {
        Json::Lista(xs) => xs.iter().filter_map(|x| forma_de(x, &mut n, &mut Vec::new())).collect(),
        other => forma_de(&other, &mut n, &mut Vec::new()).into_iter().collect(),
    }
}

fn forma_de(v: &Json, n: &mut usize, ruta: &mut Vec<String>) -> Option<Forma> {
    let Json::Obj(campos) = v else { return None };
    let tag = campo_str(campos, "tag").unwrap_or_default();
    if tag.is_empty() {
        let text = campo_str(campos, "text").unwrap_or_default();
        return Some(Forma::Texto(Some(text)));
    }
    if tag == "svg" || tag == "math" || tag == "html" || tag == "body" {
        if tag == "html" || tag == "body" {
            let mut out = Vec::new();
            if let Some(Json::Lista(hijos)) = campo(campos, "children") {
                for h in hijos {
                    if let Some(f) = forma_de(h, n, ruta) {
                        out.push(f);
                    }
                }
            }
            return Some(Forma::Lista(out, true));
        }
        return None;
    }
    ruta.push(tag.clone());
    *n += 1;
    let span = Span::new(*n, *n, 1, 1);
    let custom = tag.contains('-') || elemento(&tag).is_none();
    let mut nodo = Nodo::nuevo(tag, custom, span);
    nodo.ruta = ruta.join(" > ");
    nodo.hijos_puestos = true;
    nodo.hijos_completos = true;
    if let Some(Json::Obj(attrs)) = campo(campos, "attrs") {
        for (k, val) in attrs {
            let valor = match val {
                Json::Str(s) => s.clone(),
                Json::Num(x) => x.to_string(),
                Json::Bool(b) => b.to_string(),
                _ => String::new(),
            };
            *n += 1;
            nodo.attrs.push(AttrPuesto {
                nombre: k.clone(),
                entero: valor.parse().ok(),
                valor: Some(valor),
                dinamico: false,
                span: Span::new(*n, *n, 1, 1),
            });
        }
    }
    let text = campo_str(campos, "text").unwrap_or_default();
    if !text.is_empty() {
        nodo.texto = true;
        nodo.texto_val = Some(text);
    }
    if let Some(Json::Lista(hijos)) = campo(campos, "children") {
        for h in hijos {
            if let Some(f) = forma_de(h, n, ruta) {
                nodo.hijos.push(f);
            }
        }
    }
    ruta.pop();
    Some(Forma::Elemento(Rc::new(nodo)))
}

fn campo<'a>(campos: &'a [(String, Json)], nombre: &str) -> Option<&'a Json> {
    campos.iter().find(|(k, _)| k == nombre).map(|(_, v)| v)
}

fn campo_str(campos: &[(String, Json)], nombre: &str) -> Option<String> {
    match campo(campos, nombre) {
        Some(Json::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

#[derive(Clone, Debug)]
enum Json {
    Nulo,
    Bool(bool),
    Num(f64),
    Str(String),
    Lista(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

fn parse_json(s: &str) -> Option<Json> {
    let mut p = Parser { s: s.as_bytes(), i: 0 };
    let v = p.valor()?;
    p.saltar();
    Some(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn saltar(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn valor(&mut self) -> Option<Json> {
        self.saltar();
        match self.s.get(self.i).copied()? {
            b'n' => self.lit(b"null", Json::Nulo),
            b't' => self.lit(b"true", Json::Bool(true)),
            b'f' => self.lit(b"false", Json::Bool(false)),
            b'"' => self.cadena().map(Json::Str),
            b'[' => self.lista(),
            b'{' => self.objeto(),
            b'-' | b'0'..=b'9' => self.numero(),
            _ => None,
        }
    }

    fn lit(&mut self, w: &[u8], v: Json) -> Option<Json> {
        if self.s.get(self.i..self.i + w.len()) == Some(w) {
            self.i += w.len();
            Some(v)
        } else {
            None
        }
    }

    fn cadena(&mut self) -> Option<String> {
        self.i += 1;
        let mut out = String::new();
        while self.i < self.s.len() {
            match self.s[self.i] {
                b'"' => {
                    self.i += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.i += 1;
                    match self.s.get(self.i).copied()? {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.s.get(self.i + 1..self.i + 5)?).ok()?;
                            let cp = u16::from_str_radix(hex, 16).ok()?;
                            out.push(char::from_u32(u32::from(cp))?);
                            self.i += 4;
                        }
                        _ => return None,
                    }
                    self.i += 1;
                }
                c => {
                    let rest = std::str::from_utf8(&self.s[self.i..]).ok()?;
                    let ch = rest.chars().next()?;
                    out.push(ch);
                    self.i += ch.len_utf8();
                    let _ = c;
                }
            }
        }
        None
    }

    fn numero(&mut self) -> Option<Json> {
        let start = self.i;
        if self.s.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == b'.' || *c == b'e' || *c == b'E' || *c == b'+' || *c == b'-') {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.s[start..self.i]).ok()?;
        t.parse().ok().map(Json::Num)
    }

    fn lista(&mut self) -> Option<Json> {
        self.i += 1;
        let mut out = Vec::new();
        self.saltar();
        if self.s.get(self.i) == Some(&b']') {
            self.i += 1;
            return Some(Json::Lista(out));
        }
        loop {
            out.push(self.valor()?);
            self.saltar();
            match self.s.get(self.i).copied()? {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    return Some(Json::Lista(out));
                }
                _ => return None,
            }
        }
    }

    fn objeto(&mut self) -> Option<Json> {
        self.i += 1;
        let mut out = Vec::new();
        self.saltar();
        if self.s.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Some(Json::Obj(out));
        }
        loop {
            self.saltar();
            let k = self.cadena()?;
            self.saltar();
            if self.s.get(self.i) != Some(&b':') {
                return None;
            }
            self.i += 1;
            let v = self.valor()?;
            out.push((k, v));
            self.saltar();
            match self.s.get(self.i).copied()? {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    return Some(Json::Obj(out));
                }
                _ => return None,
            }
        }
    }
}

/// Saca las líneas `RTPLUS_ARBOL` de `stderr` y deja el resto.
pub fn partir_stderr(stderr: &str) -> (String, Vec<String>) {
    let mut resto = String::new();
    let mut arboles = Vec::new();
    for line in stderr.lines() {
        if let Some(json) = line.strip_prefix(MARCA) {
            arboles.push(json.to_string());
        } else {
            resto.push_str(line);
            resto.push('\n');
        }
    }
    (resto, arboles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convierte_el_arbol_y_halla_el_div_en_el_p() {
        let json = r#"[{"tag":"main","attrs":{},"text":"","children":[{"tag":"p","attrs":{},"text":"","children":[{"tag":"div","attrs":{},"text":"","children":[]}]}]}]"#;
        let formas = formas_json(json);
        match &formas[0] {
            Forma::Elemento(n) => {
                assert_eq!(n.nombre, "main");
                assert_eq!(n.ruta, "main");
                match &n.hijos[0] {
                    Forma::Elemento(p) => {
                        assert_eq!(p.ruta, "main > p");
                        match &p.hijos[0] {
                            Forma::Elemento(d) => assert_eq!(d.ruta, "main > p > div"),
                            other => panic!("{other:?}"),
                        }
                    }
                    other => panic!("{other:?}"),
                }
            }
            other => panic!("{other:?}"),
        }
        let avisos = avisos_json(json, "/");
        assert!(avisos.iter().any(|a| a.mensaje.contains("no puede ir dentro de `p`") && a.nota.contains("main > p > div")), "{avisos:?}");
    }

    #[test]
    fn svg_y_atributo_fuera_de_tabla_no_avisan() {
        let json = r#"[{"tag":"div","attrs":{"foo":"x"},"text":"","children":[{"tag":"svg","attrs":{},"text":"","children":[{"tag":"div","attrs":{},"text":"","children":[]}]}]}]"#;
        let avisos = avisos_json(json, "/");
        assert!(avisos.is_empty(), "{avisos:?}");
    }

    #[test]
    fn entero_fuera_de_rango_en_texto() {
        let json = r#"[{"tag":"td","attrs":{"colspan":"0"},"text":"","children":[]}]"#;
        let avisos = avisos_json(json, "/");
        assert!(avisos.iter().any(|a| a.mensaje.contains("tiene que estar entre")), "{avisos:?}");
        let bien = r#"[{"tag":"td","attrs":{"colspan":"2"},"text":"","children":[]}]"#;
        assert!(avisos_json(bien, "/").is_empty());
    }

    #[test]
    fn href_en_span_es_e1() {
        let json = r#"[{"tag":"span","attrs":{"href":"/"},"text":"x","children":[]}]"#;
        let avisos = avisos_json(json, "/");
        assert!(avisos.iter().any(|a| a.mensaje.contains("no es un atributo de `span`")), "{avisos:?}");
    }
}
