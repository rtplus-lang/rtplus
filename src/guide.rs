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
    let full = format!("std/{}", module.trim_start_matches("std/"));
    if !STD_MODULES.contains(&full.as_str()) {
        let names = STD_MODULES.iter().map(|m| m.trim_start_matches("std/"));
        let msg = if crate::i18n::is_en() {
            format!("unknown module '{}'. Available: {}", full, names.collect::<Vec<_>>().join(", "))
        } else {
            crate::trf!("no existe el módulo '{}'. Hay: {}", "module '{}' does not exist. Available: {}", full, names.collect::<Vec<_>>().join(", "))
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
