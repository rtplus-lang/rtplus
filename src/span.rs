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
