//! Temas del kit: un archivo CSS cada uno, en `src/std/themes`. Van en la capa `rt.theme`, que gana
//! a `rt.kit`, la del kit. Así vale igual dentro del programa (`[css] theme`) que enlazado en la
//! página, y las dos quedan dentro de `rt`, por debajo del CSS de la aplicación.

use crate::hints;

/// Nombre, para qué sirve y contenido.
pub const THEMES: &[(&str, &str, &str)] = &[
    ("light", "el aspecto normal del kit, con todas sus variables", include_str!("std/themes/light.css")),
    ("dark", "oscuro desde el principio", include_str!("std/themes/dark.css")),
    ("corporate", "sobrio y compacto, para pantallas con muchos datos", include_str!("std/themes/corporate.css")),
    ("bootstrap", "imita el aspecto de Bootstrap 5, sin su código", include_str!("std/themes/bootstrap.css")),
];

/// El CSS de un tema, o qué nombres hay.
pub fn css(name: &str) -> Result<&'static str, String> {
    let names = || THEMES.iter().map(|(n, _, _)| *n);
    if let Some((_, _, css)) = THEMES.iter().find(|(n, _, _)| *n == name) {
        return Ok(css);
    }
    Err(match hints::closest(name, names()) {
        Some(near) => format!("no existe el tema '{}': ¿querías decir '{}'?", name, near),
        None => format!("no existe el tema '{}': usa {}", name, names().collect::<Vec<_>>().join(", ")),
    })
}

/// El tema en una línea y sin comentarios, para llevarlo dentro del programa.
pub fn embedded(name: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = css(name)?;
    while let Some((before, after)) = rest.split_once("/*") {
        out.push_str(before);
        rest = after.split_once("*/").map_or("", |(_, r)| r);
    }
    out.push_str(rest);
    Ok(out.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Lo que muestra `rtplus theme`: la lista, o el CSS de un tema.
pub fn text(name: Option<&str>) -> Result<String, String> {
    if let Some(name) = name {
        return css(name).map(str::to_string);
    }
    let list: String = THEMES.iter().map(|(n, about, _)| format!("{:<11}{}\n", n, about)).collect();
    Ok(format!("{list}\nElige uno en rt.toml:\n\n[css]\ntheme = \"bootstrap\"\n"))
}
