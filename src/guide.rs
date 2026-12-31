//! `rtplus guide`: lo que necesita saber quien escribe RT+, sin leer el manual entero.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::hints::{is_offered, std_items};
use crate::loader::STD_MODULES;

const CORE: &str = include_str!("../docs/ia/nucleo.md");
const CORE_EN: &str = include_str!("../docs/ia/core.en.md");
const REFERENCES: &[&str] = &[
    include_str!("../docs/manual/04-referencia-std.md"),
    include_str!("../docs/manual/07-aplicaciones-de-gestion.md"),
    include_str!("../docs/manual/18-uso-avanzado.md"),
];

/// Nombres que el manual escribe como código, con la explicación de su fila si está en una tabla.
fn documented() -> &'static HashMap<&'static str, &'static str> {
    static NAMES: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut out = HashMap::new();
        for line in REFERENCES.iter().flat_map(|text| text.lines()) {
            // `| código | explicación |`; dentro del código también puede haber barras.
            let row = line.strip_prefix("| `").and_then(|r| r.rsplit_once("` | "));
            if let Some((code, about)) = row {
                let about = about.trim_end_matches('|').trim();
                for name in code.split('`').step_by(2).filter_map(leading_name) {
                    // La primera fila es la que la explica; las siguientes solo la citan.
                    out.entry(name).or_insert(about);
                }
            }
        }
        for line in REFERENCES.iter().flat_map(|text| text.lines()) {
            for name in line.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()) {
                out.entry(name).or_insert("");
            }
        }
        out
    })
}

fn leading_name(code: &str) -> Option<&str> {
    let end = code.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(code.len());
    (end > 0).then(|| &code[..end])
}

/// `[texto](dirección)` queda en `texto`: en la terminal la dirección no lleva a ningún sitio.
fn without_links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("](") {
        let (Some(open), Some(close)) = (before.rfind('['), after.find(')')) else { break };
        out.push_str(&before[..open]);
        out.push_str(&before[open + 1..]);
        rest = &after[close + 1..];
    }
    out + rest
}

/// Lo que dice el manual de una función, si su fila lo explica.
pub fn about(name: &str) -> Option<String> {
    documented().get(name).filter(|a| !a.is_empty()).map(|a| without_links(a))
}

/// La guía corta, o la de un módulo de `std`: `table` y `std/table` valen lo mismo.
pub fn text(module: Option<&str>) -> Result<String, String> {
    let Some(module) = module else {
        return Ok(if crate::i18n::is_en() { CORE_EN } else { CORE }.to_string());
    };
    let short = module.trim_start_matches("std/");
    if short == "tag" {
        return Ok(guia_tag());
    }
    if short == "html" {
        return Ok(guia_html());
    }
    let full = format!("std/{}", short);
    if !STD_MODULES.contains(&full.as_str()) {
        let mut names: Vec<&str> = STD_MODULES.iter().map(|m| m.trim_start_matches("std/")).collect();
        names.push("tag");
        names.push("html");
        let msg = if crate::i18n::is_en() {
            format!("unknown module '{}'. Available: {}", full, names.join(", "))
        } else {
            crate::trf!("no existe el módulo '{}'. Hay: {}", "module '{}' does not exist. Available: {}", full, names.join(", "))
        };
        return Err(msg);
    }
    let mut out = format!("import \"{}\"\n", full);
    for item in std_items().iter().filter(|i| i.module == full && is_offered(i)) {
        // Un tipo que el manual no nombra solo aparece dentro de otros.
        let Some(about) = documented().get(item.name.as_str()) else { continue };
        out.push('\n');
        out.push_str(&item.signature);
        if !about.is_empty() {
            out.push_str("\n    ");
            out.push_str(&without_links(about));
        }
    }
    out.push('\n');
    Ok(out)
}

fn guia_tag() -> String {
    let en = crate::i18n::is_en();
    let mut out = String::from("import \"std/tag\" as tag\n");
    for e in crate::html::estandar::ELEMENTOS {
        out.push('\n');
        out.push_str(&crate::html::firma_tag(e.nombre));
        out.push_str("\n    ");
        out.push_str(&admite(e, en));
    }
    out.push('\n');
    out.push('\n');
    out.push_str(&crate::html::firma_tag("custom"));
    out.push('\n');
    out.push_str(if en {
        "    Custom element; the name needs a hyphen.\n"
    } else {
        "    Elemento propio; el nombre lleva un guion.\n"
    });
    out
}

fn admite(e: &crate::html::Elemento, en: bool) -> String {
    if e.vacio {
        return if en { "Nothing inside.".into() } else { "Nada dentro.".into() };
    }
    let mut partes = Vec::new();
    if e.contenido.transparente {
        partes.push(if en { "what its parent admits" } else { "lo que admita su padre" }.to_string());
    }
    if e.contenido.categorias & crate::html::estandar::FLUJO != 0 {
        partes.push(if en { "flow" } else { "flujo" }.into());
    }
    if e.contenido.categorias & crate::html::estandar::FRASE != 0 {
        partes.push(if en { "phrasing" } else { "frase" }.into());
    }
    for t in e.contenido.etiquetas {
        partes.push(format!("`{t}`"));
    }
    if e.contenido.texto {
        partes.push(if en { "text" } else { "texto" }.into());
    }
    if partes.is_empty() {
        if en { "Nothing inside.".into() } else { "Nada dentro.".into() }
    } else if en {
        format!("Inside: {}.", partes.join(", "))
    } else {
        format!("Dentro: {}.", partes.join(", "))
    }
}

fn guia_html() -> String {
    let en = crate::i18n::is_en();
    let mut out = String::from("import \"std/html\" as html\n");
    let especiales: &[(&str, &str, &str)] = &[
        ("class", "Clase del elemento.", "Element class."),
        ("key", "Clave para las listas.", "Key for lists."),
        ("children", "Hijos del elemento.", "Children of the element."),
        ("text", "Texto dentro del elemento.", "Text inside the element."),
        ("text_node", "Un texto suelto entre hijos.", "A text node among children."),
        ("dataset", "`data-` más el nombre.", "`data-` plus the name."),
        ("aria", "Atributo `aria-` más el nombre.", "`aria-` attribute plus the name."),
        ("role", "Rol de accesibilidad.", "Accessibility role."),
        ("css_var", "Variable de CSS.", "CSS variable."),
        ("attr", "Cualquier otro atributo.", "Any other attribute."),
        ("value", "Valor del campo o del elemento.", "Value of the field or element."),
        ("on", "Evento propio.", "Custom event."),
        ("on_check", "Al marcar o desmarcar una casilla.", "When a checkbox is toggled."),
    ];
    for (n, es, eng) in especiales {
        out.push('\n');
        out.push_str(&crate::html::firma_html(n));
        out.push_str("\n    ");
        out.push_str(if en { eng } else { es });
    }
    let mut vistos = std::collections::HashSet::new();
    let mut attrs: Vec<(&str, &crate::html::Tipo)> = Vec::new();
    for a in crate::html::estandar::GLOBALES {
        if vistos.insert(a.nombre) {
            attrs.push((a.nombre, &a.tipo));
        }
    }
    for e in crate::html::estandar::ELEMENTOS {
        for a in e.atributos {
            if vistos.insert(a.nombre) {
                attrs.push((a.nombre, &a.tipo));
            }
        }
    }
    attrs.sort_by(|a, b| a.0.cmp(b.0));
    for (nombre, tipo) in attrs {
        let rt = crate::html::nombre_rt(nombre);
        if rt == "class" {
            continue;
        }
        out.push('\n');
        out.push_str(&crate::html::firma_html(&rt));
        out.push_str("\n    ");
        out.push_str(crate::html::tipo_rt(tipo));
        let els = crate::html::elementos_de_attr(&rt);
        if els.is_empty() {
            out.push_str(if en { "; every element" } else { "; todos los elementos" });
        } else {
            out.push_str(if en { "; on " } else { "; en " });
            out.push_str(&els.join(", "));
        }
    }
    for ev in crate::html::estandar::EVENTOS {
        let n = format!("on_{ev}");
        out.push('\n');
        out.push_str(&crate::html::firma_html(&n));
        out.push_str("\n    ");
        out.push_str(if en { "HTML event." } else { "Evento de HTML." });
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guia_tag_lista_cada_elemento() {
        let t = text(Some("tag")).unwrap();
        assert!(t.contains("div() -> VNode"), "{t}");
        assert!(t.contains("Dentro:") || t.contains("Inside:"), "{t}");
        assert!(t.contains("custom(nombre: str)"), "{t}");
        let err = text(Some("nada")).unwrap_err();
        assert!(err.contains("tag") && err.contains("html"), "{err}");
    }

    #[test]
    fn guia_html_firmas_atributos_y_eventos() {
        let t = text(Some("html")).unwrap();
        assert!(t.contains("href(n: VNode, v: str) -> VNode"), "{t}");
        assert!(t.contains("colspan(n: VNode, v: int) -> VNode"), "{t}");
        assert!(t.contains("children(n: VNode, v: [VNode])"), "{t}");
        assert!(t.contains("on_click(n: VNode, cb: fn())"), "{t}");
        assert!(t.contains("en a") || t.contains("on a") || t.contains("; en a"), "{t}");
    }
}
