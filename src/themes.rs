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
        Some(near) => crate::trf!("no existe el tema '{}': ¿querías decir '{}'?", "theme '{}' does not exist: did you mean '{}'?", name, near),
        None => crate::trf!("no existe el tema '{}': usa {}", "theme '{}' does not exist: use {}", name, names().collect::<Vec<_>>().join(", ")),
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

/// Para qué sirve un tema, en el idioma del compilador.
fn about_in(about: &'static str) -> &'static str {
    let en = match about {
        "el aspecto normal del kit, con todas sus variables" => "the normal look of the kit, with all its variables",
        "oscuro desde el principio" => "dark from the start",
        "sobrio y compacto, para pantallas con muchos datos" => "plain and compact, for screens with a lot of data",
        "imita el aspecto de Bootstrap 5, sin su código" => "imitates the look of Bootstrap 5, without its code",
        _ => about,
    };
    crate::i18n::tr(about, en)
}

/// Lo que muestra `rtplus theme`: la lista, o el CSS de un tema.
pub fn text(name: Option<&str>) -> Result<String, String> {
    if let Some(name) = name {
        return css(name).map(str::to_string);
    }
    let list: String = THEMES.iter().map(|(n, about, _)| format!("{:<11}{}\n", n, about_in(about))).collect();
    Ok(crate::trf!("{list}\nElige uno en rt.toml:\n\n[css]\ntheme = \"bootstrap\"\n", "{list}\nChoose one in rt.toml:\n\n[css]\ntheme = \"bootstrap\"\n"))
}
