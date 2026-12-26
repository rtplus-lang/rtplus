//! Los motivos por los que un programa se detiene y el archivo privado que los traduce.
//!
//! En la versión para publicar, el programa solo conoce un número por cada comprobación. El
//! texto, el archivo y la línea van a `<modulo>.<compilación>.errores.txt`, que lee `rtplus error`.

use std::path::Path;

use crate::sema::TypedModule;
use crate::span::Span;

/// Motivos fijos, con el código que recibe `__rt_trap`. El de memoria no está: `TRAP_BRIDGE`
/// le añade el tope.
pub const REASONS: &[(i32, &str)] = &[
    (-1, "el resultado no cabe en 'int' (de -2147483648 a 2147483647)"),
    (INDEX, "índice fuera de la lista"),
    (-5, "división entre cero"),
    (-6, "el resultado no cabe en 'i64'"),
    (-7, "el decimal no cabe en 'int' o no es un número (NaN)"),
    (-8, "el decimal no cabe en 'i64' o no es un número (NaN)"),
];
pub const INDEX: i32 = -3;

pub const REASONS_EN: &[(i32, &str)] = &[
    (-1, "integer overflow (must fit in 32-bit 'int')"),
    (INDEX, "list index out of bounds"),
    (-5, "division by zero"),
    (-6, "integer overflow (must fit in 64-bit 'i64')"),
    (-7, "float cannot be converted to 'int' or is NaN"),
    (-8, "float cannot be converted to 'i64' or is NaN"),
];

pub fn reason_text(code: i32) -> &'static str {
    let table = if crate::i18n::is_en() { REASONS_EN } else { REASONS };
    table.iter().find(|(c, _)| *c == code).map_or("", |(_, t)| t)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Uno de `REASONS`.
    Code(i32),
    /// Texto de un `assert` o `panic`: posición en `TypedModule.messages`.
    Text(u32),
}

/// Comprobaciones del programa; el número de cada una es su posición más uno.
#[derive(Debug, Default)]
pub struct Sites {
    list: Vec<(Reason, Span)>,
    /// Lugares y funciones de la tabla de llamadas del puente, numerados detrás de `list`: archivo,
    /// línea y nombre de la función, o vacío.
    calls: Vec<(u32, u32, String)>,
}

impl Sites {
    /// Dos copias de la misma función, como las de un genérico, comparten número.
    pub fn number(&mut self, reason: Reason, span: Span) -> i32 {
        let same = |(r, s): &(Reason, Span)| *r == reason && (s.file_id, s.line, s.col) == (span.file_id, span.line, span.col);
        let at = self.list.iter().position(same).unwrap_or_else(|| {
            self.list.push((reason, span));
            self.list.len() - 1
        });
        at as i32 + 1
    }

    /// Número que recibirá el siguiente `add_call`. Desde el primero ya no se puede usar `number`.
    pub fn next_call(&self) -> usize {
        self.list.len() + self.calls.len() + 1
    }

    pub fn add_call(&mut self, file: u32, line: u32, name: &str) {
        self.calls.push((file, line, name.to_string()));
    }
}

/// Lo que hay que guardar para entender los códigos de una versión publicada.
pub struct ErrorCodes {
    /// Seis cifras que distinguen esta compilación de las demás.
    pub build: String,
    pub text: String,
}

impl ErrorCodes {
    /// `None` si el programa no se detiene nunca con un código.
    pub fn new(module: &TypedModule, sites: &Sites, wasm: &[u8]) -> Option<Self> {
        if sites.list.is_empty() && sites.calls.is_empty() {
            return None;
        }
        let mut lines = String::new();
        for (i, (reason, span)) in sites.list.iter().enumerate() {
            let why = match reason {
                Reason::Code(code) => reason_text(*code),
                Reason::Text(at) => &module.messages[*at as usize],
            };
            let file = module.files.get(span.file_id as usize).map_or("?", String::as_str);
            let place = if span.line == 0 { "-".to_string() } else { format!("{}:{}:{}", file, span.line, span.col) };
            let why = why.replace(['\n', '\r', '\t'], " ");
            lines.push_str(&format!("{:X}\t{}\t{}\n", i + 1, place, why));
        }
        for (i, (file, line, name)) in sites.calls.iter().enumerate() {
            let file = module.files.get(*file as usize).map_or("?", String::as_str);
            lines.push_str(&format!("{:X}\t{}:{}\t{}\n", sites.list.len() + i + 1, file, line, name));
        }
        let build = format!("{:06X}", fnv1a(&[wasm, lines.as_bytes()]) & 0xFF_FFFF);
        let text = if crate::i18n::is_en() {
            format!(
                "# Diagnostic map for '{}', build {}. Not actual errors: private lookup table for 'rtplus error'. Do not publish.\n{}",
                module.name, build, lines
            )
        } else {
            format!(
                "# Mapa de diagnóstico de '{}', compilación {}. No son errores ocurridos: es la tabla privada para traducir códigos con 'rtplus error'. No lo publiques.\n{}",
                module.name, build, lines
            )
        };
        Some(Self { build, text })
    }

    pub fn file_name(&self, stem: &str) -> String {
        format!("{}.{}.errores.txt", stem, self.build)
    }
}

/// Huella del contenido de unos archivos, para su dirección.
pub fn content_version(parts: &[&[u8]]) -> String {
    format!("{:016x}", fnv1a(parts))[..10].to_string()
}

fn fnv1a(parts: &[&[u8]]) -> u64 {
    parts.iter().flat_map(|p| p.iter()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

/// Explica un código como `4F2-A91C3F` con los archivos de `dir`. Puede llevar detrás un detalle:
/// `:9/3` (índice y tamaño), `:M512` (sin memoria, con el tope en MB), `:R1B` (recursión, con el
/// número de la función) o `:E` (falta un elemento de la página).
pub fn explain(dir: &Path, code: &str) -> Result<String, String> {
    let bad = || crate::trf!("'{}' no es un código de error: debe ser como '4F2-A91C3F'", "'{}' is not an error code: it must look like '4F2-A91C3F'", code);
    let (id, detail) = code.trim().split_once(':').map_or((code.trim(), None), |(a, b)| (a, Some(b)));
    let id = id.to_uppercase();
    let (site, build) = id.split_once('-').ok_or_else(bad)?;
    let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit());
    if !hex(site) || !hex(build) {
        return Err(bad());
    }
    let ending = format!(".{}.errores.txt", build);
    let entries = std::fs::read_dir(dir).map_err(|e| crate::trf!("no se pudo leer '{}': {}", "could not read '{}': {}", dir.display(), e))?;
    let path = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(&ending)))
        .ok_or_else(|| {
            crate::trf!("en '{}' no están los errores de la compilación {}. Usa '--dir' con la carpeta que guardaste al publicarla", "'{}' does not have the errors of build {}. Use '--dir' with the folder you kept when you published it", dir.display(), build)
        })?;
    let text = std::fs::read_to_string(&path).map_err(|e| crate::trf!("no se pudo leer '{}': {}", "could not read '{}': {}", path.display(), e))?;
    let find = |id: &str| {
        text.lines()
            .map(|l| l.splitn(3, '\t').collect::<Vec<_>>())
            .find(|r| r.len() == 3 && r[0] == id)
            .ok_or_else(|| crate::trf!("'{}' no tiene el error {}", "'{}' does not have error {}", path.display(), id))
    };
    let row = find(site)?;
    let detail = detail.unwrap_or("").to_uppercase();
    let why = if let Some((index, len)) = detail.split_once('/') {
        match len {
            "0" => crate::trf!("el índice {} está fuera de la lista, que está vacía", "index {} is outside the list, which is empty", index),
            _ => crate::trf!("el índice {} está fuera de la lista, que tiene {} elemento{}", "index {} is outside the list, which has {} element{}", index, len, if len == "1" { "" } else { "s" }),
        }
    } else if let Some(max) = detail.strip_prefix('M') {
        crate::trf!("sin memoria, el programa llegó a su tope de {} MB (max_memory en rt.toml). Ahí se agotó, pero lo que la ocupa puede estar en otra parte", "out of memory: the program reached its limit of {} MB (max_memory in rt.toml). It ran out there, but what fills it may be elsewhere", max)
    } else if let Some(func) = detail.strip_prefix('R') {
        let last = match func {
            "" => String::new(),
            _ => match find(func)?[2] {
                "" => crate::i18n::tr("; la última, a una función anónima", "; the last one, to an anonymous function").to_string(),
                name => crate::trf!("; la última, a '{}'", "; the last one, to '{}'", name),
            },
        };
        crate::trf!("demasiadas llamadas anidadas{}. Revisa que ninguna función se llame a sí misma sin parar", "too many nested calls{}. Check that no function calls itself endlessly", last)
    } else if detail == "E" {
        crate::i18n::tr("la página no tiene el elemento que se quiere cambiar; lo que se escribe en él se pierde", "the page does not have the element to change; what is written to it is lost").to_string()
    } else {
        row[2].to_string()
    };
    Ok(if row[1] == "-" { why } else { format!("{}: {}", row[1], why) })
}
