//! Código RT+ de `std/tag` y `std/html`, generado a partir de la tabla.

use std::collections::{BTreeMap, HashSet};

use super::estandar::{ELEMENTOS, EVENTOS, GLOBALES};
use super::{nombre_rt, Tipo};

fn quiere(usadas: Option<&HashSet<String>>, nombre: &str) -> bool {
    usadas.is_none_or(|u| u.contains(nombre))
}

fn atributos() -> BTreeMap<String, &'static Tipo> {
    let mut out = BTreeMap::new();
    let mut poner = |nombre: &'static str, tipo: &'static Tipo| {
        let rt = nombre_rt(nombre);
        if rt == "class" || rt == "value" {
            return;
        }
        out.entry(rt).or_insert(tipo);
    };
    for a in GLOBALES {
        poner(a.nombre, &a.tipo);
    }
    for e in ELEMENTOS {
        for a in e.atributos {
            poner(a.nombre, &a.tipo);
        }
    }
    out
}

/// Fuente de `std/tag`. Con `None`, todas las funciones.
pub fn tag_source(usadas: Option<&HashSet<String>>) -> String {
    let mut out = String::from("import \"std/ui\"\n\nfn std_tag_crear(nombre: str) -> VNode { ui_el(nombre, \"\", []) }\n\n");
    for e in ELEMENTOS {
        if quiere(usadas, e.nombre) {
            out.push_str(&format!(
                "pub fn {}() -> VNode {{ std_tag_crear(\"{}\") }}\n",
                e.nombre, e.nombre
            ));
        }
    }
    if quiere(usadas, "custom") {
        out.push_str(
            "pub fn custom(nombre: str) -> VNode {\n    if not str_contains(nombre, \"-\") {\n        panic(\"el nombre de un elemento propio lleva un guion\")\n    }\n    std_tag_crear(nombre)\n}\n",
        );
    }
    out
}

fn helpers() -> &'static str {
    r#"
fn std_html_poner(n: VNode, nombre: str, valor: str) -> VNode {
    let attrs: [Attr] = []
    let mut puesto = false
    for a in n.attrs {
        if a.name == nombre {
            push(attrs, ui_attr(nombre, valor))
            puesto = true
        } else {
            push(attrs, a)
        }
    }
    if not puesto {
        push(attrs, ui_attr(nombre, valor))
    }
    VNode { ..n, attrs: attrs }
}

fn quitar(n: VNode, nombre: str) -> VNode {
    let attrs: [Attr] = []
    for a in n.attrs {
        if a.name != nombre {
            push(attrs, a)
        }
    }
    VNode { ..n, attrs: attrs }
}

fn poner_si(n: VNode, nombre: str, v: bool) -> VNode {
    if v { std_html_poner(n, nombre, "") } else { quitar(n, nombre) }
}

fn hoja_attrs(tag: str, clase: str, texto: str, attrs: [Attr]) -> VNode {
    let ec: [VNode] = []
    VNode { tag: tag, key: "", cls: clase, text: texto, value: "", attrs: attrs, children: ec, on_click: None, on_input: None, on_keydown: None, on_submit: None, events: None }
}

fn control(tag: str, clase: str, valor: str, attrs: [Attr]) -> VNode {
    let ec: [VNode] = []
    VNode { tag: tag, key: "", cls: clase, text: "", value: valor, attrs: attrs, children: ec, on_click: None, on_input: None, on_keydown: None, on_submit: None, events: None }
}

fn con_mandos(n: VNode, click: Option<fn()>, input: Option<fn(str)>, keydown: Option<fn(str)>, submit: Option<fn()>, events: Option<[UiEvent]>) -> VNode {
    VNode { ..n, on_click: click, on_input: input, on_keydown: keydown, on_submit: submit, events: events }
}
"#
}

/// Solo se escriben si algo los usa: sus textos ocupan sitio aunque no se llame a la función.
const DE_BOOL: &[(&str, &str)] = &[
    ("poner_vf(", r#"fn poner_vf(n: VNode, nombre: str, v: bool) -> VNode {
    std_html_poner(n, nombre, if v { "true" } else { "false" })
}"#),
    ("poner_sino(", r#"fn poner_sino(n: VNode, nombre: str, v: bool) -> VNode {
    std_html_poner(n, nombre, if v { "yes" } else { "no" })
}"#),
    ("poner_onoff(", r#"fn poner_onoff(n: VNode, nombre: str, v: bool) -> VNode {
    std_html_poner(n, nombre, if v { "on" } else { "off" })
}"#),
];

fn attr_fn(nombre: &str, html: &str, tipo: &Tipo) -> String {
    match tipo {
        Tipo::Bool => format!("pub fn {nombre}(n: VNode, v: bool) -> VNode {{ poner_si(n, \"{html}\", v) }}\n"),
        Tipo::VerdaderoFalso => {
            format!("pub fn {nombre}(n: VNode, v: bool) -> VNode {{ poner_vf(n, \"{html}\", v) }}\n")
        }
        Tipo::SiNo => format!("pub fn {nombre}(n: VNode, v: bool) -> VNode {{ poner_sino(n, \"{html}\", v) }}\n"),
        Tipo::Encendido => {
            format!("pub fn {nombre}(n: VNode, v: bool) -> VNode {{ poner_onoff(n, \"{html}\", v) }}\n")
        }
        Tipo::Entero(_, _) => {
            format!("pub fn {nombre}(n: VNode, v: int) -> VNode {{ std_html_poner(n, \"{html}\", \"${{v}}\") }}\n")
        }
        Tipo::Decimal => {
            format!("pub fn {nombre}(n: VNode, v: float) -> VNode {{ std_html_poner(n, \"{html}\", \"${{v}}\") }}\n")
        }
        _ => format!("pub fn {nombre}(n: VNode, v: str) -> VNode {{ std_html_poner(n, \"{html}\", v) }}\n"),
    }
}

fn evento_fn(ev: &str) -> String {
    let nombre = format!("on_{ev}");
    match ev {
        "click" => format!("pub fn {nombre}(n: VNode, cb: fn()) -> VNode {{ VNode {{ ..n, on_click: Some(cb) }} }}\n"),
        "input" => format!("pub fn {nombre}(n: VNode, cb: fn(str)) -> VNode {{ VNode {{ ..n, on_input: Some(cb) }} }}\n"),
        "keydown" => {
            format!("pub fn {nombre}(n: VNode, cb: fn(str)) -> VNode {{ VNode {{ ..n, on_keydown: Some(cb) }} }}\n")
        }
        "submit" => {
            format!("pub fn {nombre}(n: VNode, cb: fn()) -> VNode {{ VNode {{ ..n, on_submit: Some(cb) }} }}\n")
        }
        "change" => format!("pub fn {nombre}(n: VNode, cb: fn(str)) -> VNode {{ ui_on_change(n, cb) }}\n"),
        "keyup" => format!("pub fn {nombre}(n: VNode, cb: fn(str)) -> VNode {{ ui_on(n, \"keyup\", cb) }}\n"),
        "scroll" => format!("pub fn {nombre}(n: VNode, cb: fn(int)) -> VNode {{ ui_on_scroll(n, cb) }}\n"),
        "focus" => format!("pub fn {nombre}(n: VNode, cb: fn()) -> VNode {{ ui_on_focus(n, cb) }}\n"),
        "blur" => format!("pub fn {nombre}(n: VNode, cb: fn()) -> VNode {{ ui_on_blur(n, cb) }}\n"),
        _ => format!(
            "pub fn {nombre}(n: VNode, cb: fn()) -> VNode {{ ui_on(n, \"{ev}\", |_v: str| cb()) }}\n"
        ),
    }
}

fn especiales(usadas: Option<&HashSet<String>>, out: &mut String) {
    if quiere(usadas, "class") {
        out.push_str("pub fn class(n: VNode, v: str) -> VNode { VNode { ..n, cls: v } }\n");
    }
    if quiere(usadas, "key") {
        out.push_str("pub fn key(n: VNode, v: str) -> VNode { VNode { ..n, key: v } }\n");
    }
    if quiere(usadas, "children") {
        out.push_str("pub fn children(n: VNode, v: [VNode]) -> VNode { VNode { ..n, children: v, text: \"\" } }\n");
    }
    if quiere(usadas, "text") || quiere(usadas, "text_node") {
        if quiere(usadas, "text") {
            out.push_str(
                "pub fn text(n: VNode, v: str) -> VNode {\n    let vacio: [VNode] = []\n    VNode { ..n, text: v, children: vacio }\n}\n",
            );
        }
        out.push_str("pub fn text_node(v: str) -> VNode { ui_text(v) }\n");
    }
    if quiere(usadas, "dataset") {
        out.push_str("pub fn dataset(n: VNode, nombre: str, v: str) -> VNode { std_html_poner(n, \"data-\" + nombre, v) }\n");
    }
    if quiere(usadas, "aria") {
        out.push_str("pub fn aria(n: VNode, nombre: str, v: str) -> VNode { std_html_poner(n, \"aria-\" + nombre, v) }\n");
    }
    if quiere(usadas, "role") {
        out.push_str("pub fn role(n: VNode, v: str) -> VNode { std_html_poner(n, \"role\", v) }\n");
    }
    if quiere(usadas, "css_var") {
        out.push_str("pub fn css_var(n: VNode, nombre: str, v: str) -> VNode { ui_var(n, nombre, v) }\n");
    }
    if quiere(usadas, "attr") {
        out.push_str("pub fn attr(n: VNode, nombre: str, v: str) -> VNode { std_html_poner(n, nombre, v) }\n");
    }
    if quiere(usadas, "value") {
        out.push_str(
            "pub fn value(n: VNode, v: str) -> VNode {\n    if n.tag == \"input\" or n.tag == \"textarea\" or n.tag == \"select\" {\n        VNode { ..n, value: v }\n    } else {\n        std_html_poner(n, \"value\", v)\n    }\n}\n",
        );
    }
    if quiere(usadas, "on_check") {
        out.push_str("pub fn on_check(n: VNode, cb: fn(bool)) -> VNode { ui_on_check(n, cb) }\n");
    }
    if quiere(usadas, "on") {
        out.push_str("pub fn on(n: VNode, evento: str, cb: fn(str)) -> VNode { ui_on(n, evento, cb) }\n");
    }
}

/// Fuente de `std/html`. Con `None`, todas las funciones.
pub fn html_source(usadas: Option<&HashSet<String>>) -> String {
    let mut out = String::from("import \"std/ui\"\n");
    out.push_str(helpers());
    especiales(usadas, &mut out);
    // El nombre HTML original, para escribir el atributo con guiones.
    let mut html_de: BTreeMap<String, &'static str> = BTreeMap::new();
    for a in GLOBALES {
        html_de.entry(nombre_rt(a.nombre)).or_insert(a.nombre);
    }
    for e in ELEMENTOS {
        for a in e.atributos {
            html_de.entry(nombre_rt(a.nombre)).or_insert(a.nombre);
        }
    }
    for (rt, tipo) in atributos() {
        if quiere(usadas, &rt) {
            let html = html_de.get(&rt).copied().unwrap_or(rt.as_str());
            out.push_str(&attr_fn(&rt, html, tipo));
        }
    }
    for ev in EVENTOS {
        let nombre = format!("on_{ev}");
        if quiere(usadas, &nombre) {
            out.push_str(&evento_fn(ev));
        }
    }
    for (llamada, codigo) in DE_BOOL {
        if out.contains(llamada) {
            out.push_str(codigo);
            out.push('\n');
        }
    }
    out
}
