//! Tabla de HTML: tipos, búsquedas y el código de `std/tag` y `std/html`.

// Lo usa la comprobación de fases posteriores.
#![allow(dead_code)]

pub mod arbol;
pub mod comprobar;
pub mod estandar;
pub mod funciones;
pub mod fundir;

pub struct Elemento {
    pub nombre: &'static str,
    pub categorias: u16,
    /// Atributo que lo vuelve interactivo, `!hidden` en `input`, o vacío.
    pub interactivo_si: &'static str,
    pub vacio: bool,
    pub contenido: Contenido,
    /// Si no está vacío, solo puede ir dentro de estos.
    pub padres: &'static [&'static str],
    /// Tiene que estar dentro de este, a cualquier profundidad.
    pub ancestro: &'static str,
    pub prohibe: u16,
    pub prohibe_etiquetas: &'static [&'static str],
    pub orden: Orden,
    /// De cada grupo hace falta al menos uno.
    pub exige: &'static [&'static [&'static str]],
    pub conviene: &'static [&'static [&'static str]],
    pub atributos: &'static [Atributo],
}

pub struct Contenido {
    pub categorias: u16,
    pub etiquetas: &'static [&'static str],
    pub texto: bool,
    pub transparente: bool,
}

pub struct Atributo {
    pub nombre: &'static str,
    pub tipo: Tipo,
    pub solo_con: &'static [&'static str],
    pub tipos_input: &'static [&'static str],
}

pub enum Orden {
    Libre,
    Primero(&'static str, bool),
    Extremo(&'static str),
    Pasos(&'static [(&'static [&'static str], u8, u8)]),
}

pub enum Tipo {
    Texto,
    Url(bool),
    Id,
    Ids,
    Idioma,
    Destino,
    TextoEntero,
    TextoDecimal,
    Bool,
    VerdaderoFalso,
    SiNo,
    Encendido,
    Entero(i32, i32),
    Decimal,
    Uno(&'static [&'static str]),
    Varios(&'static [&'static str]),
    UnoOPropio(&'static [&'static str]),
}

/// El elemento de la tabla, si existe.
pub fn elemento(nombre: &str) -> Option<&'static Elemento> {
    estandar::ELEMENTOS.iter().find(|e| e.nombre == nombre)
}

/// El atributo global, si existe.
pub fn atributo_global(nombre: &str) -> Option<&'static Atributo> {
    estandar::GLOBALES.iter().find(|a| a.nombre == nombre)
}

/// Nombre de RT+: el de HTML con `_` en lugar de `-`.
pub fn nombre_rt(html: &str) -> String {
    html.replace('-', "_")
}

/// Nombres de `std/tag`: cada elemento y `custom`.
pub fn nombres_tag() -> Vec<String> {
    let mut out: Vec<String> = estandar::ELEMENTOS.iter().map(|e| e.nombre.to_string()).collect();
    out.push("custom".into());
    out
}

/// Tipo de RT+ de un atributo de la tabla.
pub fn tipo_rt(tipo: &Tipo) -> &'static str {
    match tipo {
        Tipo::Bool | Tipo::VerdaderoFalso | Tipo::SiNo | Tipo::Encendido => "bool",
        Tipo::Entero(_, _) => "int",
        Tipo::Decimal => "float",
        _ => "str",
    }
}

/// Firma de una función de `std/tag`.
pub fn firma_tag(nombre: &str) -> String {
    if nombre == "custom" {
        "custom(nombre: str) -> VNode".into()
    } else {
        format!("{nombre}() -> VNode")
    }
}

/// Firma de una función de `std/html`.
pub fn firma_html(nombre: &str) -> String {
    match nombre {
        "text_node" => "text(v: str) -> VNode".into(),
        "text" => "text(n: VNode, v: str) -> VNode".into(),
        "children" => "children(n: VNode, v: [VNode]) -> VNode".into(),
        "dataset" | "css_var" => format!("{nombre}(n: VNode, nombre: str, v: str) -> VNode"),
        "aria" => "aria(n: VNode, nombre: str, v: str) -> VNode".into(),
        "attr" => "attr(n: VNode, nombre: str, v: str) -> VNode".into(),
        "on" => "on(n: VNode, evento: str, cb: fn(str)) -> VNode".into(),
        "on_check" => "on_check(n: VNode, cb: fn(bool)) -> VNode".into(),
        "on_input" | "on_change" | "on_keydown" | "on_keyup" => {
            format!("{nombre}(n: VNode, cb: fn(str)) -> VNode")
        }
        "on_scroll" => "on_scroll(n: VNode, cb: fn(int)) -> VNode".into(),
        other if other.starts_with("on_") => format!("{other}(n: VNode, cb: fn()) -> VNode"),
        other => {
            let html = other.replace('_', "-");
            let tipo = atributo_global(&html)
                .map(|a| &a.tipo)
                .or_else(|| {
                    estandar::ELEMENTOS.iter().find_map(|e| e.atributos.iter().find(|a| a.nombre == html).map(|a| &a.tipo))
                });
            let t = tipo.map(tipo_rt).unwrap_or("str");
            format!("{other}(n: VNode, v: {t}) -> VNode")
        }
    }
}

/// Elementos que tienen el atributo, o vacío si es global.
pub fn elementos_de_attr(rt: &str) -> Vec<&'static str> {
    let html = rt.replace('_', "-");
    if atributo_global(&html).is_some() || html == "class" || html == "id" {
        return Vec::new();
    }
    estandar::ELEMENTOS
        .iter()
        .filter(|e| e.atributos.iter().any(|a| a.nombre == html))
        .map(|e| e.nombre)
        .collect()
}

/// Valores fijos de un atributo, si los tiene. Con `el`, los de ese elemento.
pub fn valores_attr(rt: &str, el: Option<&str>) -> Option<&'static [&'static str]> {
    let html = rt.replace('_', "-");
    let tipo = if let Some(nombre) = el
        && let Some(e) = elemento(nombre)
        && let Some(a) = e.atributos.iter().find(|a| a.nombre == html)
    {
        &a.tipo
    } else {
        atributo_global(&html).map(|a| &a.tipo).or_else(|| {
            estandar::ELEMENTOS.iter().find_map(|e| {
                e.atributos.iter().find(|a| a.nombre == html).and_then(|a| match a.tipo {
                    Tipo::Uno(_) | Tipo::Varios(_) | Tipo::UnoOPropio(_) => Some(&a.tipo),
                    _ => None,
                })
            })
        })?
    };
    match tipo {
        Tipo::Uno(ops) | Tipo::Varios(ops) | Tipo::UnoOPropio(ops) => Some(*ops),
        _ => None,
    }
}

/// Atributos propios de un elemento, en nombre de RT+.
pub fn attrs_de(nombre: &str) -> Vec<String> {
    let Some(el) = elemento(nombre) else { return Vec::new() };
    let mut out: Vec<String> = el.atributos.iter().map(|a| nombre_rt(a.nombre)).collect();
    for a in estandar::GLOBALES {
        let n = nombre_rt(a.nombre);
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// Nombres de `std/html`: atributos, funciones especiales y eventos.
pub fn nombres_html() -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut add = |n: String| {
        if seen.insert(n.clone()) {
            out.push(n);
        }
    };
    for a in estandar::GLOBALES {
        add(nombre_rt(a.nombre));
    }
    for e in estandar::ELEMENTOS {
        for a in e.atributos {
            add(nombre_rt(a.nombre));
        }
    }
    for n in [
        "class", "key", "children", "text", "text_node", "dataset", "aria", "role", "css_var", "attr",
        "on", "on_check",
    ] {
        add(n.into());
    }
    for ev in estandar::EVENTOS {
        add(format!("on_{ev}"));
    }
    out
}
