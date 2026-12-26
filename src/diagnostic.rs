use crate::span::{SourceFile, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub hint: Option<String>,
    /// Cómo lo arreglan `rtplus migrate` y el editor.
    pub fix: Option<Fix>,
}

/// Cambio que arregla un aviso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// Título en el editor.
    pub title: String,
    /// Lo que dice `rtplus migrate` antes y después de hacerlo.
    pub pending: String,
    pub done: String,
    /// Bytes que se sustituyen, por su texto nuevo.
    pub edits: Vec<(usize, usize, String)>,
    /// Módulo que además hay que importar.
    pub import: Option<&'static str>,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            span,
            hint: None,
            fix: None,
        }
    }

    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
            span,
            hint: None,
            fix: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn with_fix(mut self, fix: Fix) -> Self {
        self.fix = Some(fix);
        self
    }

    /// Renderiza el diagnóstico en formato estilo GNU con línea fuente y subrayado.
    pub fn render(&self, file: &SourceFile) -> String {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => crate::i18n::tr("aviso", "warning"),
        };
        let mut out = format!(
            "{}:{}:{}: {}: {}\n",
            file.name, self.span.line, self.span.col, sev, self.message
        );

        let line_str = file.line_text(self.span.line);
        if !line_str.is_empty() {
            let line_num = self.span.line.to_string();
            let pad = " ".repeat(line_num.len());
            out.push_str(&format!(" {} | {}\n", line_num, line_str));

            let col_offset = self.span.col.saturating_sub(1) as usize;
            let caret_pad = " ".repeat(col_offset.min(line_str.len()));
            let span_len = self.span.end.saturating_sub(self.span.start).max(1);
            let max_len = line_str.len().saturating_sub(col_offset).max(1);
            let tilde_count = span_len.min(max_len).saturating_sub(1);
            let marker = format!("^{}", "~".repeat(tilde_count));
            out.push_str(&format!(" {} | {}{}\n", pad, caret_pad, marker));
        }

        if let Some(hint) = &self.hint {
            out.push_str(&format!("{}: {}\n", crate::i18n::tr("nota", "note"), hint));
        }

        out
    }
}

/// Así se escribe en un mensaje un tipo que no se conoce por culpa de otro error (`Type::Unknown`).
/// Es un carácter que Unicode reserva para uso interno.
pub const UNKNOWN_TYPE: &str = "\u{FDD0}";

#[derive(Debug, Clone, Default)]
pub struct Diagnostics {
    items: Vec<Diagnostic>,
    /// Hay avisos que cuentan como errores.
    strict: bool,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade un diagnóstico, salvo que ya esté o sea consecuencia de otro anterior.
    pub fn push(&mut self, diag: Diagnostic) {
        let derived = diag.message.contains(UNKNOWN_TYPE) && self.has_errors();
        if !derived && !self.items.contains(&diag) {
            self.items.push(diag);
        }
    }

    pub fn error(&mut self, message: impl Into<String>, span: Span) {
        self.push(Diagnostic::error(message, span));
    }

    pub fn error_with_hint(
        &mut self,
        message: impl Into<String>,
        span: Span,
        hint: impl Into<String>,
    ) {
        self.push(Diagnostic::error(message, span).with_hint(hint));
    }

    pub fn error_count(&self) -> usize {
        self.items.iter().filter(|d| d.severity == Severity::Error).count()
    }

    pub fn has_errors(&self) -> bool {
        self.items
            .iter()
            .any(|d| d.severity == Severity::Error)
    }

    /// Modo estricto: los avisos pasan a ser errores.
    pub fn make_strict(&mut self) {
        for d in self.items.iter_mut().filter(|d| d.severity == Severity::Warning) {
            d.severity = Severity::Error;
            self.strict = true;
        }
    }

    pub fn items(&self) -> &[Diagnostic] {
        &self.items
    }

    pub fn truncate(&mut self, len: usize) {
        self.items.truncate(len);
    }

    pub fn into_items(self) -> Vec<Diagnostic> {
        self.items
    }

    pub fn render_all(&self, file: &SourceFile) -> String {
        let mut out = String::new();
        for d in &self.items {
            out.push_str(&d.render(file));
        }
        out
    }

    pub fn render_all_files(&self, files: &[SourceFile]) -> String {
        let fallback = SourceFile::new("<input>", "");
        let mut out = String::new();
        for d in &self.items {
            let f = files
                .get(d.span.file_id as usize)
                .or_else(|| files.first())
                .unwrap_or(&fallback);
            out.push_str(&d.render(f));
        }
        if self.strict {
            out.push_str(crate::i18n::tr("nota: en modo estricto los avisos son errores; con `--no-strict` compila esta vez sin él\n", "note: in strict mode warnings are errors; with `--no-strict` it compiles this time without it\n"));
        }
        out
    }
}
