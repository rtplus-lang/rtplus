//! Lo que el puente dice en la consola del navegador, en inglés (`--lang en`).

use crate::codegen::stops::{REASONS, REASONS_EN};

/// Cada texto del puente y su traducción. Una prueba comprueba que siguen en `js_bridge.rs`.
const TEXTS: &[(&str, &str)] = &[
    ("rt+ se detuvo${at ? ` en ${at}`", "rt+ stopped${at ? ` at ${at}`"),
    (
        "sin memoria, el programa llegó a su tope de ",
        "out of memory: the program reached its limit of ",
    ),
    (" MB (max_memory en rt.toml)", " MB (max_memory in rt.toml)"),
    (
        ". Ahí se agotó, pero lo que la ocupa puede estar en otra parte",
        ". It ran out there, but what fills it may be elsewhere",
    ),
    ("`sin memoria${", "`out of memory${"),
    ("`código ${", "`code ${"),
    ("`el índice ${noted[0]} está fuera de la lista, que ${n ? `tiene ${n} elemento${", "`index ${noted[0]} is outside the list, which ${n ? `has ${n} element${"),
    ("está vacía", "is empty"),
    ("; la última, a una función anónima", "; the last one, to an anonymous function"),
    ("; la última, a '", "; the last one, to '"),
    ("demasiadas llamadas anidadas", "too many nested calls"),
    (". Revisa que ninguna función se llame a sí misma sin parar", ". Check that no function calls itself endlessly"),
    (
        "rt+: la página no tiene ningún elemento con id '${id}'; lo que se escribe en él se pierde",
        "rt+: the page has no element with id '${id}'; what is written to it is lost",
    ),
    ("falta un elemento", "an element is missing"),
    ("rt+: no se pudo descargar ", "rt+: could not download "),
    ("rt+: etiqueta ${t} no permitida: puede ejecutar código", "rt+: tag ${t} is not allowed: it can run code"),
    ("rt+: atributo ${k} no permitido: ejecuta código", "rt+: attribute ${k} is not allowed: it runs code"),
    ("el archivo ya no está disponible", "the file is no longer available"),
    (
        "la política de seguridad no lo permite; añade `rt-task` a su directiva trusted-types",
        "the security policy does not allow it; add `rt-task` to its trusted-types directive",
    ),
    ("i: [\"un int\"", "i: [\"an int\""),
    ("l: [\"un bigint\"", "l: [\"a bigint\""),
    ("f: [\"un número\"", "f: [\"a number\""),
    ("b: [\"true o false\"", "b: [\"true or false\""),
    ("s: [\"un texto\"", "s: [\"a string\""),
    ("rt+: ${who} ${name}, no ${", "rt+: ${who} ${name}, not ${"),
    ("la función que recibe ${who} espera", "the function received by ${who} expects"),
    ("${who} debe devolver", "${who} must return"),
    (
        "rt+: falta 'export function ${name}' en el archivo de JavaScript de '${m}'",
        "rt+: missing 'export function ${name}' in the JavaScript file of '${m}'",
    ),
    ("WebGPU no está disponible en este navegador", "WebGPU is not available in this browser"),
    ("error de validación WebGPU", "WebGPU validation error"),
    ("out_len y workgroups_x deben ser mayores que 0", "out_len and workgroups_x must be greater than 0"),
    ("rt+: hay más de un componente '${", "rt+: there is more than one component '${"),
    ("' con la clave '${", "' with the key '${"),
    ("' en el mismo sitio`", "' in the same place`"),
];

/// El puente en el idioma del compilador.
pub fn localize(bridge: String) -> String {
    if !crate::i18n::is_en() {
        return bridge;
    }
    let reasons = REASONS.iter().zip(REASONS_EN).map(|((_, es), (_, en))| (*es, *en));
    TEXTS.iter().copied().chain(reasons).fold(bridge, |out, (es, en)| out.replace(es, en))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_still_in_the_bridge() {
        let source = include_str!("js_bridge.rs").replace("\\\"", "\"");
        for (es, _) in TEXTS {
            assert!(source.contains(es), "ya no está en el puente: {es}");
        }
        for ((code, _), (code_en, _)) in REASONS.iter().zip(REASONS_EN) {
            assert_eq!(code, code_en);
        }
    }
}
