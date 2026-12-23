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
        if sites.list.is_empty() {
            return None;
        }
        let mut lines = String::new();
        for (i, (reason, span)) in sites.list.iter().enumerate() {
            let why = match reason {
                Reason::Code(code) => REASONS.iter().find(|(c, _)| c == code).map_or("", |(_, t)| t),
                Reason::Text(at) => &module.messages[*at as usize],
            };
            let file = module.files.get(span.file_id as usize).map_or("?", String::as_str);
            let place = if span.line == 0 { "-".to_string() } else { format!("{}:{}:{}", file, span.line, span.col) };
            let why = why.replace(['\n', '\r', '\t'], " ");
            lines.push_str(&format!("{:X}\t{}\t{}\n", i + 1, place, why));
        }
        let build = format!("{:06X}", fnv1a(&[wasm, lines.as_bytes()]) & 0xFF_FFFF);
        let text = format!(
            "# Errores de '{}', compilación {}. Privado: no lo publiques. Se lee con 'rtplus error'.\n{}",
            module.name, build, lines
        );
        Some(Self { build, text })
    }

    pub fn file_name(&self, stem: &str) -> String {
        format!("{}.{}.errores.txt", stem, self.build)
    }
}

fn fnv1a(parts: &[&[u8]]) -> u64 {
    parts.iter().flat_map(|p| p.iter()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

/// Explica un código como `4F2-A91C3F` o `4F2-A91C3F:9/3` con los archivos de `dir`.
pub fn explain(dir: &Path, code: &str) -> Result<String, String> {
    let bad = || format!("'{}' no es un código de error: debe ser como '4F2-A91C3F'", code);
    let (id, detail) = code.trim().split_once(':').map_or((code.trim(), None), |(a, b)| (a, Some(b)));
    let id = id.to_uppercase();
    let (site, build) = id.split_once('-').ok_or_else(bad)?;
    let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit());
    if !hex(site) || !hex(build) {
        return Err(bad());
    }
    let ending = format!(".{}.errores.txt", build);
    let entries = std::fs::read_dir(dir).map_err(|e| format!("no se pudo leer '{}': {}", dir.display(), e))?;
    let path = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(&ending)))
        .ok_or_else(|| {
            format!("en '{}' no están los errores de la compilación {}. Usa '--dir' con la carpeta que guardaste al publicarla", dir.display(), build)
        })?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("no se pudo leer '{}': {}", path.display(), e))?;
    let row = text
        .lines()
        .map(|l| l.splitn(3, '\t').collect::<Vec<_>>())
        .find(|r| r.len() == 3 && r[0] == site)
        .ok_or_else(|| format!("'{}' no tiene el error {}", path.display(), site))?;
    let why = match detail.and_then(|d| d.split_once('/')) {
        Some((index, "0")) => format!("el índice {} está fuera de la lista, que está vacía", index),
        Some((index, len)) => format!("el índice {} está fuera de la lista, que tiene {} elemento{}", index, len, if len == "1" { "" } else { "s" }),
        None => row[2].to_string(),
    };
    Ok(if row[1] == "-" { why } else { format!("{}: {}", row[1], why) })
}
