use std::path::Path;

/// Posición exacta de un fragmento en el código fuente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub file_id: u32,
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
}

impl Span {
    pub fn new(start: usize, end: usize, line: u32, col: u32) -> Self {
        Self {
            file_id: 0,
            start,
            end,
            line,
            col,
        }
    }

    pub fn new_in(file_id: u32, start: usize, end: usize, line: u32, col: u32) -> Self {
        Self {
            file_id,
            start,
            end,
            line,
            col,
        }
    }

    pub fn dummy() -> Self {
        Self {
            file_id: 0,
            start: 0,
            end: 0,
            line: 1,
            col: 1,
        }
    }

    /// Para código que añade el compilador y no está en ningún archivo.
    pub fn nowhere() -> Self {
        Self { line: 0, ..Self::dummy() }
    }

    pub fn merge(self, other: Span) -> Span {
        if self.start <= other.start {
            Span {
                file_id: self.file_id,
                start: self.start,
                end: self.end.max(other.end),
                line: self.line,
                col: self.col,
            }
        } else {
            Span {
                file_id: self.file_id,
                start: other.start,
                end: other.end.max(self.end),
                line: other.line,
                col: other.col,
            }
        }
    }
}

/// Nombres de los archivos para los mensajes de ejecución: relativos a la carpeta del
/// principal, para no publicar rutas del equipo donde se compila.
pub fn display_names(sources: &[SourceFile]) -> Vec<String> {
    let base = sources
        .first()
        .and_then(|s| Path::new(&s.name).parent())
        .unwrap_or(Path::new(""));
    sources
        .iter()
        .map(|s| {
            let path = Path::new(&s.name);
            if s.name.starts_with("std/") {
                return s.name.clone();
            }
            let mut up = String::new();
            for dir in base.ancestors() {
                if let Ok(rest) = path.strip_prefix(dir) {
                    return up + &rest.to_string_lossy().replace('\\', "/");
                }
                up.push_str("../");
            }
            path.file_name().unwrap_or_default().to_string_lossy().to_string()
        })
        .collect()
}

/// Representa un archivo fuente cargado en memoria para diagnósticos.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub name: String,
    pub src: String,
}

impl SourceFile {
    pub fn new(name: impl Into<String>, src: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            src: src.into(),
        }
    }

    /// Devuelve el texto de una línea 1-indexada (sin el `\n` final).
    pub fn line_text(&self, line: u32) -> &str {
        if line == 0 {
            return "";
        }
        let target = (line - 1) as usize;
        self.src
            .split('\n')
            .nth(target)
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .unwrap_or("")
    }
}
