use crate::ast::BinaryOp;
use crate::diagnostic::{Diagnostic, Diagnostics};
use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntSuffix {
    Default,
    I32,
    I64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatSuffix {
    Default,
    F32,
    F64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InterpChunk {
    Lit(String),
    Expr(String, Span),
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Palabras reservadas
    KwModule,
    KwImport,
    KwExport,
    KwPub,
    KwFn,
    KwStruct,
    KwEnum,
    KwMatch,
    KwConst,
    KwMut,
    KwLet,
    KwIf,
    KwElse,
    KwWhile,
    KwFor,
    KwIn,
    KwBreak,
    KwContinue,
    KwReturn,
    KwTest,
    KwAnd,
    KwOr,
    KwNot,
    KwAs,
    KwAssert,
    KwPanic,

    // Identificadores y placeholder
    Ident(String),
    Underscore,

    // Literales
    Int(i64, IntSuffix),
    Float(f64, FloatSuffix),
    Bool(bool),
    Str(String),
    StrInterp(Vec<InterpChunk>),

    // Delimitadores
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    ColonColon,
    Semi,
    Dot,
    DotDot,

    // Operadores
    Pipe,       // |>
    Arrow,      // ->
    FatArrow,   // =>
    Eq,         // =
    EqEq,       // ==
    NotEq,      // !=
    Lt,         // <
    LtEq,       // <=
    Gt,         // >
    GtEq,       // >=
    Plus,       // +
    Minus,      // -
    Star,       // *
    Slash,      // /
    Percent,    // %
    /// `+=`, `-=`, `*=`, `/=` y `%=`
    AssignOp(BinaryOp),
    Amp,        // &
    Bar,        // |
    Caret,      // ^
    Shl,        // <<
    Shr,        // >>

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub preceded_by_newline: bool,
}

pub fn tokenize(src: &str, diags: &mut Diagnostics) -> Vec<Token> {
    tokenize_with_file(src, 0, diags)
}

pub fn tokenize_with_file(src: &str, file_id: u32, diags: &mut Diagnostics) -> Vec<Token> {
    let mut lexer = Lexer::new(src, file_id, diags);
    lexer.lex_all();
    lexer.tokens
}

/// Tokeniza el código de un `${...}`, que empieza en `at` dentro de su archivo.
pub fn tokenize_interp(code: &str, at: Span, diags: &mut Diagnostics) -> Vec<Token> {
    let mut lexer = Lexer::new(code, at.file_id, diags);
    lexer.base = at.start;
    lexer.line = at.line;
    lexer.col = at.col;
    lexer.lex_all();
    lexer.tokens
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    file_id: u32,
    /// Posición de `src` dentro del archivo: 0 salvo en una interpolación.
    base: usize,
    pos: usize,
    line: u32,
    col: u32,
    saw_newline: bool,
    tokens: Vec<Token>,
    diags: &'a mut Diagnostics,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str, file_id: u32, diags: &'a mut Diagnostics) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            file_id,
            base: 0,
            pos: 0,
            line: 1,
            col: 1,
            saw_newline: false,
            tokens: Vec::new(),
            diags,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<u8> {
        self.bytes.get(self.pos + 1).copied()
    }

    fn peek_char(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn skip_ident(&mut self) {
        while self.peek_char().is_some_and(is_ident_continue) {
            self.advance_char();
        }
    }

    /// Consume un `=` pegado al signo anterior, como en `+=`.
    fn eat_eq(&mut self) -> bool {
        let found = self.peek() == Some(b'=');
        if found {
            self.advance_ascii();
        }
        found
    }

    fn advance_ascii(&mut self) -> u8 {
        let b = self.bytes[self.pos];
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
            self.saw_newline = true;
        } else {
            self.col += 1;
        }
        b
    }

    fn advance_char(&mut self) -> char {
        let ch = self.src[self.pos..].chars().next().unwrap();
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
            self.saw_newline = true;
        } else {
            self.col += 1;
        }
        ch
    }

    fn span(&self, start: usize, line: u32, col: u32) -> Span {
        Span::new_in(self.file_id, self.base + start, self.base + self.pos, line, col)
    }

    fn push_token(&mut self, kind: TokenKind, start: usize, line: u32, col: u32) {
        let preceded = self.saw_newline;
        self.saw_newline = false;
        self.tokens.push(Token {
            kind,
            span: self.span(start, line, col),
            preceded_by_newline: preceded,
        });
    }

    fn skip_ws_and_comments(&mut self) {
        loop {
            while let Some(b) = self.peek() {
                if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
                    self.advance_ascii();
                } else {
                    break;
                }
            }

            if self.peek() == Some(b'/') && self.peek_next() == Some(b'/') {
                self.advance_ascii();
                self.advance_ascii();
                while let Some(b) = self.peek() {
                    if b == b'\n' {
                        break;
                    }
                    self.advance_char();
                }
                continue;
            }

            if self.peek() == Some(b'/') && self.peek_next() == Some(b'*') {
                let start = self.pos;
                let line = self.line;
                let col = self.col;
                self.advance_ascii();
                self.advance_ascii();
                let mut depth = 1usize;
                while depth > 0 && !self.is_eof() {
                    if self.peek() == Some(b'/') && self.peek_next() == Some(b'*') {
                        self.advance_ascii();
                        self.advance_ascii();
                        depth += 1;
                    } else if self.peek() == Some(b'*') && self.peek_next() == Some(b'/') {
                        self.advance_ascii();
                        self.advance_ascii();
                        depth -= 1;
                    } else {
                        self.advance_char();
                    }
                }
                if depth > 0 {
                    self.diags.error(
                        crate::i18n::tr("comentario de bloque '/*' sin cerrar", "unclosed block comment '/*'"),
                        self.span(start, line, col),
                    );
                }
                continue;
            }

            break;
        }
    }

    fn lex_all(&mut self) {
        loop {
            self.skip_ws_and_comments();
            if self.is_eof() {
                let preceded = self.saw_newline;
                self.saw_newline = false;
                self.tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: self.span(self.pos, self.line, self.col),
                    preceded_by_newline: preceded,
                });
                break;
            }

            let start = self.pos;
            let line = self.line;
            let col = self.col;
            let b = self.peek().unwrap();

            match b {
                b'(' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::LParen, start, line, col);
                }
                b')' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::RParen, start, line, col);
                }
                b'{' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::LBrace, start, line, col);
                }
                b'}' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::RBrace, start, line, col);
                }
                b'[' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::LBracket, start, line, col);
                }
                b']' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::RBracket, start, line, col);
                }
                b',' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::Comma, start, line, col);
                }
                b':' => {
                    self.advance_ascii();
                    if self.peek() == Some(b':') {
                        self.advance_ascii();
                        self.push_token(TokenKind::ColonColon, start, line, col);
                    } else {
                        self.push_token(TokenKind::Colon, start, line, col);
                    }
                }
                b';' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::Semi, start, line, col);
                }
                b'.' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'.') {
                        self.advance_ascii();
                        self.push_token(TokenKind::DotDot, start, line, col);
                    } else {
                        self.push_token(TokenKind::Dot, start, line, col);
                    }
                }
                b'+' => {
                    self.advance_ascii();
                    let kind = if self.eat_eq() { TokenKind::AssignOp(BinaryOp::Add) } else { TokenKind::Plus };
                    self.push_token(kind, start, line, col);
                }
                b'*' => {
                    self.advance_ascii();
                    let kind = if self.eat_eq() { TokenKind::AssignOp(BinaryOp::Mul) } else { TokenKind::Star };
                    self.push_token(kind, start, line, col);
                }
                b'/' => {
                    self.advance_ascii();
                    let kind = if self.eat_eq() { TokenKind::AssignOp(BinaryOp::Div) } else { TokenKind::Slash };
                    self.push_token(kind, start, line, col);
                }
                b'%' => {
                    self.advance_ascii();
                    let kind = if self.eat_eq() { TokenKind::AssignOp(BinaryOp::Mod) } else { TokenKind::Percent };
                    self.push_token(kind, start, line, col);
                }
                b'&' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::Amp, start, line, col);
                }
                b'^' => {
                    self.advance_ascii();
                    self.push_token(TokenKind::Caret, start, line, col);
                }
                b'-' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'>') {
                        self.advance_ascii();
                        self.push_token(TokenKind::Arrow, start, line, col);
                    } else if self.eat_eq() {
                        self.push_token(TokenKind::AssignOp(BinaryOp::Sub), start, line, col);
                    } else {
                        self.push_token(TokenKind::Minus, start, line, col);
                    }
                }
                b'|' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'>') {
                        self.advance_ascii();
                        self.push_token(TokenKind::Pipe, start, line, col);
                    } else {
                        self.push_token(TokenKind::Bar, start, line, col);
                    }
                }
                b'=' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'=') {
                        self.advance_ascii();
                        if self.peek() == Some(b'=') {
                            self.advance_ascii();
                            self.diags.error_with_hint(
                                crate::i18n::tr("operador inválido '==='", "invalid operator '==='"),
                                self.span(start, line, col),
                                crate::i18n::tr("usa `==` (no hay `===`)", "use `==` (there is no `===`)"),
                            );
                        }
                        self.push_token(TokenKind::EqEq, start, line, col);
                    } else if self.peek() == Some(b'>') {
                        self.advance_ascii();
                        self.push_token(TokenKind::FatArrow, start, line, col);
                    } else {
                        self.push_token(TokenKind::Eq, start, line, col);
                    }
                }
                b'!' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'=') {
                        self.advance_ascii();
                        if self.peek() == Some(b'=') {
                            self.advance_ascii();
                            self.diags.error_with_hint(
                                crate::i18n::tr("operador inválido '!=='", "invalid operator '!=='"),
                                self.span(start, line, col),
                                crate::i18n::tr("usa `!=` (no hay `!==`)", "use `!=` (there is no `!==`)"),
                            );
                        }
                        self.push_token(TokenKind::NotEq, start, line, col);
                    } else {
                        self.diags.error_with_hint(
                            crate::i18n::tr("carácter inesperado '!'", "unexpected character '!'"),
                            self.span(start, line, col),
                            crate::i18n::tr("usa 'not' para negación lógica o '!=' para desigualdad", "use 'not' for logical negation or '!=' for inequality"),
                        );
                    }
                }
                b'<' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'=') {
                        self.advance_ascii();
                        self.push_token(TokenKind::LtEq, start, line, col);
                    } else if self.peek() == Some(b'<') {
                        self.advance_ascii();
                        self.push_token(TokenKind::Shl, start, line, col);
                    } else {
                        self.push_token(TokenKind::Lt, start, line, col);
                    }
                }
                b'>' => {
                    self.advance_ascii();
                    if self.peek() == Some(b'=') {
                        self.advance_ascii();
                        self.push_token(TokenKind::GtEq, start, line, col);
                    } else if self.peek() == Some(b'>') {
                        self.advance_ascii();
                        self.push_token(TokenKind::Shr, start, line, col);
                    } else {
                        self.push_token(TokenKind::Gt, start, line, col);
                    }
                }
                b'"' => self.lex_string(start, line, col),
                b'0'..=b'9' => self.lex_number(start, line, col),
                _ if self.peek_char().is_some_and(is_ident_start) => self.lex_ident_or_kw(start, line, col),
                _ => {
                    let ch = self.advance_char();
                    let hint = match ch {
                        '\'' | '`' => Some(crate::i18n::tr("los textos van entre comillas dobles: \"Hola ${nombre}\"", "texts go in double quotes: \"Hello ${name}\"")),
                        '?' => Some(crate::i18n::tr("no hay operador `?`: usa `if a { b } else { c }`, y `match` para leer un `Option` o un `Result`", "there is no `?` operator: use `if a { b } else { c }`, and `match` to read an `Option` or a `Result`")),
                        '#' | '@' => Some(crate::i18n::tr("los comentarios empiezan por `//` y no hay anotaciones", "comments start with `//` and there are no annotations")),
                        _ => None,
                    };
                    let mut diag = Diagnostic::error(
                        crate::trf!("carácter inesperado '{}'", "unexpected character '{}'", ch),
                        self.span(start, line, col),
                    );
                    diag.hint = hint.map(str::to_string);
                    self.diags.push(diag);
                }
            }
        }
    }

    fn lex_string(&mut self, start: usize, line: u32, col: u32) {
        self.advance_ascii(); // '"'
        let mut out = String::new();
        let mut chunks: Vec<InterpChunk> = Vec::new();
        let mut has_interp = false;
        while let Some(b) = self.peek() {
            if b == b'"' {
                self.advance_ascii();
                if has_interp {
                    if !out.is_empty() {
                        chunks.push(InterpChunk::Lit(out));
                    }
                    self.push_token(TokenKind::StrInterp(chunks), start, line, col);
                } else {
                    self.push_token(TokenKind::Str(out), start, line, col);
                }
                return;
            }
            if b == b'\n' {
                self.diags.error(
                    crate::i18n::tr("literal de cadena sin cerrar antes del fin de línea", "string literal not closed before the end of the line"),
                    self.span(start, line, col),
                );
                self.push_token(TokenKind::Str(out), start, line, col);
                return;
            }
            if b == b'$' && self.peek_next() == Some(b'{') {
                has_interp = true;
                if !out.is_empty() {
                    chunks.push(InterpChunk::Lit(std::mem::take(&mut out)));
                }
                self.advance_ascii(); // '$'
                self.advance_ascii(); // '{'
                let e_start = self.pos;
                let e_line = self.line;
                let e_col = self.col;
                let mut depth = 1usize;
                let mut in_str = false;
                while depth > 0 && !self.is_eof() {
                    let ch = self.peek().unwrap();
                    if in_str {
                        if ch == b'\\' {
                            self.advance_ascii();
                            if !self.is_eof() {
                                self.advance_char();
                            }
                            continue;
                        } else if ch == b'"' {
                            in_str = false;
                        }
                        self.advance_char();
                    } else if ch == b'"' {
                        in_str = true;
                        self.advance_ascii();
                    } else if ch == b'{' {
                        depth += 1;
                        self.advance_ascii();
                    } else if ch == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            let e_end = self.pos;
                            let code = self.src[e_start..e_end].to_string();
                            let sp = self.span(e_start, e_line, e_col);
                            self.advance_ascii(); // '}'
                            chunks.push(InterpChunk::Expr(code, sp));
                            break;
                        }
                        self.advance_ascii();
                    } else if ch == b'\n' {
                        self.diags.error(
                            crate::i18n::tr("interpolación '${...}' sin cerrar antes del fin de línea", "interpolation '${...}' not closed before the end of the line"),
                            self.span(e_start, e_line, e_col),
                        );
                        break;
                    } else {
                        self.advance_char();
                    }
                }
                continue;
            }
            if b == b'\\' {
                let esc_start = self.pos;
                let esc_line = self.line;
                let esc_col = self.col;
                self.advance_ascii();
                match self.peek() {
                    Some(b'$') => {
                        self.advance_ascii();
                        out.push('$');
                    }
                    Some(b'n') => {
                        self.advance_ascii();
                        out.push('\n');
                    }
                    Some(b'r') => {
                        self.advance_ascii();
                        out.push('\r');
                    }
                    Some(b't') => {
                        self.advance_ascii();
                        out.push('\t');
                    }
                    Some(b'\\') => {
                        self.advance_ascii();
                        out.push('\\');
                    }
                    Some(b'"') => {
                        self.advance_ascii();
                        out.push('"');
                    }
                    Some(b'0') => {
                        self.advance_ascii();
                        out.push('\0');
                    }
                    Some(b'u') => {
                        self.advance_ascii();
                        if self.peek() != Some(b'{') {
                            self.diags.error(
                                crate::i18n::tr("se esperaba '{' tras '\\u' en escape Unicode", "expected '{' after '\\u' in Unicode escape"),
                                self.span(esc_start, esc_line, esc_col),
                            );
                            continue;
                        }
                        self.advance_ascii();
                        let hex_start = self.pos;
                        while let Some(h) = self.peek() {
                            if h == b'}' || h == b'\n' || h == b'"' {
                                break;
                            }
                            self.advance_ascii();
                        }
                        let hex = &self.src[hex_start..self.pos];
                        if self.peek() == Some(b'}') {
                            self.advance_ascii();
                        } else {
                            self.diags.error(
                                crate::i18n::tr("escape Unicode '\\u{...}' sin cerrar", "unclosed Unicode escape '\\u{...}'"),
                                self.span(esc_start, esc_line, esc_col),
                            );
                            continue;
                        }
                        if hex.is_empty() || hex.len() > 6 {
                            self.diags.error(
                                crate::i18n::tr("escape Unicode debe tener entre 1 y 6 dígitos hexadecimales", "a Unicode escape must have between 1 and 6 hexadecimal digits"),
                                self.span(esc_start, esc_line, esc_col),
                            );
                            continue;
                        }
                        match u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) {
                            Some(ch) => out.push(ch),
                            None => self.diags.error(
                                crate::trf!("código Unicode inválido '\\u{{{}}}'", "invalid Unicode code '\\u{{{}}}'", hex),
                                self.span(esc_start, esc_line, esc_col),
                            ),
                        }
                    }
                    Some(_) => {
                        let ch = self.advance_char();
                        self.diags.error(
                            crate::trf!("secuencia de escape desconocida '\\{}'", "unknown escape sequence '\\{}'", ch),
                            self.span(esc_start, esc_line, esc_col),
                        );
                    }
                    None => break,
                }
            } else {
                out.push(self.advance_char());
            }
        }
        self.diags.error(
            crate::i18n::tr("literal de cadena sin cerrar al final del archivo", "string literal not closed at the end of the file"),
            self.span(start, line, col),
        );
        self.push_token(TokenKind::Str(out), start, line, col);
    }

    fn lex_number(&mut self, start: usize, line: u32, col: u32) {
        // Hexadecimal o binario
        if self.peek() == Some(b'0') && matches!(self.peek_next(), Some(b'x' | b'X' | b'b' | b'B')) {
            self.advance_ascii();
            let prefix = self.advance_ascii();
            let radix = if prefix == b'x' || prefix == b'X' { 16 } else { 2 };
            let mut digits = String::new();
            while let Some(b) = self.peek() {
                if b == b'_' {
                    self.advance_ascii();
                } else if (radix == 16 && b.is_ascii_hexdigit())
                    || (radix == 2 && (b == b'0' || b == b'1'))
                {
                    digits.push(b as char);
                    self.advance_ascii();
                } else {
                    break;
                }
            }
            let suffix = self.lex_int_suffix(start, line, col);
            if digits.is_empty() {
                self.diags.error(
                    crate::i18n::tr("literal numérico sin dígitos después del prefijo", "numeric literal without digits after the prefix"),
                    self.span(start, line, col),
                );
                self.push_token(TokenKind::Int(0, suffix), start, line, col);
                return;
            }
            match i64::from_str_radix(&digits, radix) {
                Ok(v) => self.push_token(TokenKind::Int(v, suffix), start, line, col),
                Err(_) => {
                    self.diags.error(
                        crate::i18n::tr("literal entero fuera de rango (64 bits)", "integer literal out of range (64 bits)"),
                        self.span(start, line, col),
                    );
                    self.push_token(TokenKind::Int(0, suffix), start, line, col);
                }
            }
            return;
        }

        // En `x.1.0` cada número es un índice de tupla, no el flotante `1.0`.
        let after_dot = self
            .tokens
            .last()
            .is_some_and(|t| t.kind == TokenKind::Dot && t.span.end == self.base + start);

        // Decimal o flotante
        let mut num_buf = String::new();
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                num_buf.push(b as char);
                self.advance_ascii();
            } else if b == b'_' {
                self.advance_ascii();
            } else {
                break;
            }
        }

        let mut is_float = false;
        if !after_dot && self.peek() == Some(b'.') && self.peek_next().is_some_and(|c| c.is_ascii_digit()) {
            is_float = true;
            num_buf.push('.');
            self.advance_ascii();
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    num_buf.push(b as char);
                    self.advance_ascii();
                } else if b == b'_' {
                    self.advance_ascii();
                } else {
                    break;
                }
            }
        }

        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            num_buf.push(self.advance_ascii() as char);
            if matches!(self.peek(), Some(b'+' | b'-')) {
                num_buf.push(self.advance_ascii() as char);
            }
            let exp_start = num_buf.len();
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    num_buf.push(b as char);
                    self.advance_ascii();
                } else if b == b'_' {
                    self.advance_ascii();
                } else {
                    break;
                }
            }
            if num_buf.len() == exp_start {
                self.diags.error(
                    crate::i18n::tr("exponente vacío en literal flotante", "empty exponent in float literal"),
                    self.span(start, line, col),
                );
                self.push_token(
                    TokenKind::Float(0.0, FloatSuffix::Default),
                    start,
                    line,
                    col,
                );
                return;
            }
        }

        if is_float {
            let suffix = self.lex_float_suffix(start, line, col);
            match num_buf.parse::<f64>() {
                Ok(v) if v.is_finite() => {
                    self.push_token(TokenKind::Float(v, suffix), start, line, col);
                }
                _ => {
                    self.diags.error(
                        crate::i18n::tr("literal flotante inválido o fuera de rango", "invalid or out-of-range float literal"),
                        self.span(start, line, col),
                    );
                    self.push_token(TokenKind::Float(0.0, suffix), start, line, col);
                }
            }
        } else {
            let suffix = self.lex_int_suffix(start, line, col);
            match num_buf.parse::<i64>() {
                Ok(v) => self.push_token(TokenKind::Int(v, suffix), start, line, col),
                // 2^63 solo cabe con el signo menos delante: lo comprueba el parser.
                Err(_) if num_buf.parse() == Ok(i64::MIN.unsigned_abs()) => {
                    self.push_token(TokenKind::Int(i64::MIN, suffix), start, line, col);
                }
                Err(_) => {
                    self.diags.error(
                        crate::i18n::tr("literal entero fuera de rango (64 bits)", "integer literal out of range (64 bits)"),
                        self.span(start, line, col),
                    );
                    self.push_token(TokenKind::Int(0, suffix), start, line, col);
                }
            }
        }
    }

    fn lex_int_suffix(&mut self, start: usize, line: u32, col: u32) -> IntSuffix {
        if !self.peek_char().is_some_and(is_ident_start) {
            return IntSuffix::Default;
        }
        let suf_start = self.pos;
        self.skip_ident();
        match &self.src[suf_start..self.pos] {
            "i32" => IntSuffix::I32,
            "i64" => IntSuffix::I64,
            other => {
                self.diags.error(
                    crate::trf!("sufijo entero inválido '{}'; se esperaba 'i32' o 'i64'", "invalid integer suffix '{}'; expected 'i32' or 'i64'", other),
                    self.span(start, line, col),
                );
                IntSuffix::Default
            }
        }
    }

    fn lex_float_suffix(&mut self, start: usize, line: u32, col: u32) -> FloatSuffix {
        if !self.peek_char().is_some_and(is_ident_start) {
            return FloatSuffix::Default;
        }
        let suf_start = self.pos;
        self.skip_ident();
        match &self.src[suf_start..self.pos] {
            "f32" => FloatSuffix::F32,
            "f64" => FloatSuffix::F64,
            other => {
                self.diags.error(
                    crate::trf!("sufijo flotante inválido '{}'; se esperaba 'f32' o 'f64'", "invalid float suffix '{}'; expected 'f32' or 'f64'", other),
                    self.span(start, line, col),
                );
                FloatSuffix::Default
            }
        }
    }

    fn lex_ident_or_kw(&mut self, start: usize, line: u32, col: u32) {
        self.skip_ident();
        let text = &self.src[start..self.pos];
        let kind = match text {
            "module" => TokenKind::KwModule,
            "import" => TokenKind::KwImport,
            "export" => TokenKind::KwExport,
            "pub" => TokenKind::KwPub,
            "fn" => TokenKind::KwFn,
            "struct" => TokenKind::KwStruct,
            "enum" => TokenKind::KwEnum,
            "match" => TokenKind::KwMatch,
            "const" => TokenKind::KwConst,
            "mut" => TokenKind::KwMut,
            "let" => TokenKind::KwLet,
            "if" => TokenKind::KwIf,
            "else" => TokenKind::KwElse,
            "while" => TokenKind::KwWhile,
            "for" => TokenKind::KwFor,
            "in" => TokenKind::KwIn,
            "break" => TokenKind::KwBreak,
            "continue" => TokenKind::KwContinue,
            "return" => TokenKind::KwReturn,
            "test" => TokenKind::KwTest,
            "and" => TokenKind::KwAnd,
            "or" => TokenKind::KwOr,
            "not" => TokenKind::KwNot,
            "as" => TokenKind::KwAs,
            "assert" => TokenKind::KwAssert,
            "panic" => TokenKind::KwPanic,
            "true" => TokenKind::Bool(true),
            "false" => TokenKind::Bool(false),
            "_" => TokenKind::Underscore,
            _ => TokenKind::Ident(text.to_string()),
        };
        self.push_token(kind, start, line, col);
    }
}

pub fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

pub fn is_ident_continue(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_keywords_pipes_and_numbers() {
        let src = "fn f(x: int) -> int {\n  x |> g(_, 0xFF_00) + 1.5e2\n}";
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        assert!(!diags.has_errors());
        assert_eq!(toks[0].kind, TokenKind::KwFn);
        assert!(toks.iter().any(|t| t.kind == TokenKind::Pipe));
        assert!(toks.iter().any(|t| t.kind == TokenKind::Underscore));
        assert!(toks.iter().any(|t| t.kind == TokenKind::Int(0xFF00, IntSuffix::Default)));
        assert!(toks.iter().any(|t| t.kind == TokenKind::Float(150.0, FloatSuffix::Default)));
    }

    #[test]
    fn lex_nested_comments_and_newlines() {
        let src = "let a = 1 /* outer /* inner\n */ still comment */ let b = 2";
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        assert!(!diags.has_errors());
        let second_let = toks.iter().filter(|t| t.kind == TokenKind::KwLet).nth(1).unwrap();
        assert!(second_let.preceded_by_newline);
    }

    #[test]
    fn lex_string_escapes_and_unicode() {
        let src = r#""hola\n\t\"rt+\"\u{1F680}""#;
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        assert!(!diags.has_errors());
        assert_eq!(toks[0].kind, TokenKind::Str("hola\n\t\"rt+\"🚀".to_string()));
    }

    #[test]
    fn lex_reports_unterminated_string() {
        let src = "let s = \"abc\nlet x = 1";
        let mut diags = Diagnostics::new();
        let _ = tokenize(src, &mut diags);
        assert!(diags.has_errors());
    }

    #[test]
    fn lex_hints_for_triple_equality() {
        let src = "let a = 1 === 1\nlet b = 1 !== 2";
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        assert_eq!(diags.error_count(), 2);
        assert!(diags.items()[0].hint.as_deref().unwrap_or("").contains("=="));
        assert!(diags.items()[1].hint.as_deref().unwrap_or("").contains("!="));
        assert!(toks.iter().any(|t| t.kind == TokenKind::EqEq));
        assert!(toks.iter().any(|t| t.kind == TokenKind::NotEq));
    }
}
