use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Diagnostics};
use crate::json_derive;
use crate::lexer::{self, InterpChunk, Token, TokenKind};
use crate::span::Span;

/// Niveles de anidamiento que admite una expresión, un tipo o un bloque. El resto del
/// compilador recorre el árbol de forma recursiva, así que sin límite agotaría la pila
/// (ver `with_deep_stack` en `lib.rs`).
const MAX_DEPTH: usize = 10_000;

pub fn parse(tokens: &[Token], diags: &mut Diagnostics) -> Program {
    let mut parser = Parser {
        tokens: tokens.to_vec(),
        pos: 0,
        depth: 0,
        too_deep: None,
        json_names: None,
        diags,
    };
    let program = parser.parse_program();
    if let Some(errors) = parser.too_deep {
        // Lo que venga detrás son consecuencias de haber dejado de leer.
        diags.truncate(errors);
    }
    program
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    /// Errores que había al superar `MAX_DEPTH`, contando el que lo explica.
    too_deep: Option<usize>,
    /// Dentro de `json struct` o `json enum`: nombre en JSON de cada campo o variante.
    json_names: Option<Vec<String>>,
    diags: &'a mut Diagnostics,
}

impl<'a> Parser<'a> {
    fn current(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().expect("al menos Eof"))
    }

    fn peek_at(&self, offset: usize) -> &Token {
        self.tokens
            .get(self.pos + offset)
            .unwrap_or_else(|| self.tokens.last().expect("al menos Eof"))
    }

    fn peek_next(&self) -> &Token {
        self.peek_at(1)
    }

    fn is_eof(&self) -> bool {
        matches!(self.current().kind, TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.current().clone();
        if !self.is_eof() {
            self.pos += 1;
        }
        tok
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_ident(&mut self, what: &str) -> Option<(String, Span)> {
        match &self.current().kind {
            TokenKind::Ident(name) => {
                let name = name.clone();
                let span = self.current().span;
                self.advance();
                Some((name, span))
            }
            _ => {
                self.diags.error(
                    format!("se esperaba {} (identificador)", what),
                    self.current().span,
                );
                None
            }
        }
    }

    fn expect_token(&mut self, kind: &TokenKind, label: &str) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            self.diags
                .error(format!("se esperaba '{}'", label), self.current().span);
            false
        }
    }

    /// Ejecuta `f` un nivel más adentro, o avisa si ya hay demasiados.
    fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth >= MAX_DEPTH {
            self.stop_too_deep();
            return None;
        }
        self.depth += 1;
        let out = f(self);
        self.depth -= 1;
        out
    }

    fn stop_too_deep(&mut self) {
        if self.too_deep.is_none() {
            self.diags.error_with_hint(
                "el código está demasiado anidado",
                self.current().span,
                format!("el límite son {} niveles; repártelo en variables o funciones", MAX_DEPTH),
            );
            self.too_deep = Some(self.diags.items().len());
        }
        self.pos = self.tokens.len() - 1;
    }

    /// ¿Empieza aquí el `>` que cierra unos argumentos de tipo? En `Option<Option<int>>`
    /// los dos cierres llegan juntos como `>>`, y en `let x: Option<int>= ...` el cierre y
    /// el `=` llegan como `>=`.
    fn at_type_close(&self) -> bool {
        matches!(self.current().kind, TokenKind::Gt | TokenKind::Shr | TokenKind::GtEq)
    }

    /// Consume un solo `>`, partiendo el token si traía algo más.
    fn expect_type_close(&mut self) {
        let rest = match self.current().kind {
            TokenKind::Shr => TokenKind::Gt,
            TokenKind::GtEq => TokenKind::Eq,
            _ => {
                self.expect_token(&TokenKind::Gt, ">");
                return;
            }
        };
        let tok = &mut self.tokens[self.pos];
        tok.kind = rest;
        tok.span.start += 1;
        tok.span.col += 1;
        tok.preceded_by_newline = false;
    }

    fn reject_duplicates<'n>(&mut self, what: &str, names: impl Iterator<Item = (&'n str, Span)>) {
        let mut seen = HashSet::new();
        for (name, span) in names {
            if !seen.insert(name) {
                self.diags.error(format!("{} '{}' está repetido", what, name), span);
            }
        }
    }

    fn parse_type_params(&mut self) -> Vec<String> {
        let mut params: Vec<String> = Vec::new();
        if !self.eat(&TokenKind::Lt) {
            return params;
        }
        while !self.at_type_close() && !self.is_eof() {
            if let Some((name, span)) = self.expect_ident("el parámetro de tipo") {
                if params.contains(&name) {
                    self.diags
                        .error(format!("el parámetro de tipo '{}' está repetido", name), span);
                }
                params.push(name);
            } else {
                break;
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect_type_close();
        params
    }

    fn parse_type(&mut self) -> Option<TypeName> {
        self.nested(Self::parse_type_inner)
    }

    fn parse_type_inner(&mut self) -> Option<TypeName> {
        let span = self.current().span;
        if self.eat(&TokenKind::LBracket) {
            let inner = self.parse_type()?;
            self.expect_token(&TokenKind::RBracket, "]");
            return Some(TypeName::List(Box::new(inner)));
        }
        if self.eat(&TokenKind::LParen) {
            let mut elems = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.is_eof() {
                elems.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect_token(&TokenKind::RParen, ")");
            if elems.len() == 1 {
                return Some(elems.into_iter().next().unwrap());
            }
            return Some(TypeName::Tuple(elems));
        }
        if self.eat(&TokenKind::KwFn) {
            if !self.expect_token(&TokenKind::LParen, "(") {
                return None;
            }
            let mut params = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.is_eof() {
                params.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect_token(&TokenKind::RParen, ")");
            let ret = if self.eat(&TokenKind::Arrow) {
                self.parse_type()?
            } else {
                TypeName::Void
            };
            return Some(TypeName::Fn {
                params,
                ret: Box::new(ret),
            });
        }
        let mut name = match &self.current().kind {
            TokenKind::Ident(s) => s.clone(),
            _ => {
                self.diags.error("se esperaba un nombre de tipo", span);
                return None;
            }
        };
        self.advance();
        if self.eat(&TokenKind::Dot) {
            let (member, _) = self.expect_ident("el tipo del módulo")?;
            name = format!("{}.{}", name, member);
        }
        if name == "Option" && self.eat(&TokenKind::Lt) {
            let inner = self.parse_type()?;
            self.expect_type_close();
            return Some(TypeName::Option(Box::new(inner)));
        }
        if name == "Result" && self.eat(&TokenKind::Lt) {
            let ok_ty = self.parse_type()?;
            self.expect_token(&TokenKind::Comma, ",");
            let err_ty = self.parse_type()?;
            self.expect_type_close();
            return Some(TypeName::Result(Box::new(ok_ty), Box::new(err_ty)));
        }
        // Un tipo básico no lleva argumentos: en `x as int < y` el `<` es una comparación.
        if let Some(basic) = TypeName::from_ident(&name) {
            return Some(basic);
        }
        if self.eat(&TokenKind::Lt) {
            let mut args = Vec::new();
            while !self.at_type_close() && !self.is_eof() {
                args.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect_type_close();
            return Some(TypeName::Generic(name, args));
        }
        Some(TypeName::Named(name))
    }

    fn synchronize_top(&mut self) {
        while !self.is_eof() {
            if matches!(
                self.current().kind,
                TokenKind::KwImport
                    | TokenKind::KwExport
                    | TokenKind::KwPub
                    | TokenKind::KwFn
                    | TokenKind::KwStruct
                    | TokenKind::KwEnum
                    | TokenKind::KwConst
                    | TokenKind::KwMut
                    | TokenKind::KwTest
            ) {
                return;
            }
            self.advance();
        }
    }

    fn synchronize_stmt(&mut self) {
        while !self.is_eof() {
            if matches!(self.current().kind, TokenKind::RBrace) {
                return;
            }
            if self.eat(&TokenKind::Semi) {
                return;
            }
            if self.current().preceded_by_newline {
                return;
            }
            self.advance();
        }
    }

    fn parse_program(&mut self) -> Program {
        let mut module_name = None;
        if self.eat(&TokenKind::KwModule) {
            if let Some((name, _)) = self.expect_ident("el nombre del módulo") {
                module_name = Some(name);
            }
            self.eat(&TokenKind::Semi);
        }

        let mut items = Vec::new();
        while !self.is_eof() {
            // `json` solo es especial delante de `struct` y `enum`.
            let is_pub = self.check(&TokenKind::KwPub);
            let at = is_pub as usize;
            if matches!(&self.peek_at(at).kind, TokenKind::Ident(n) if n == "json")
                && matches!(self.peek_at(at + 1).kind, TokenKind::KwStruct | TokenKind::KwEnum)
            {
                self.pos += at + 1;
                match self.parse_json_type(is_pub) {
                    Some(new) => items.extend(new),
                    None => self.synchronize_top(),
                }
                continue;
            }
            if self.eat(&TokenKind::KwPub) {
                match self.current().kind {
                    TokenKind::KwStruct => {
                        if let Some(s) = self.parse_struct(true) {
                            items.push(TopLevel::Struct(s));
                        } else {
                            self.synchronize_top();
                        }
                    }
                    TokenKind::KwEnum => {
                        if let Some(e) = self.parse_enum(true) {
                            items.push(TopLevel::Enum(e));
                        } else {
                            self.synchronize_top();
                        }
                    }
                    TokenKind::KwConst | TokenKind::KwMut => {
                        if let Some(g) = self.parse_global(true) {
                            items.push(TopLevel::Global(g));
                        } else {
                            self.synchronize_top();
                        }
                    }
                    TokenKind::KwFn => {
                        if let Some(f) = self.parse_fn(false, true) {
                            items.push(TopLevel::Func(f));
                        } else {
                            self.synchronize_top();
                        }
                    }
                    // Un módulo no se comparte: quien lo necesita lo importa.
                    TokenKind::KwImport if !matches!(self.peek_next().kind, TokenKind::Str(_)) => {
                        if let Some(TopLevel::Import(i)) = self.parse_import_item() {
                            items.push(TopLevel::Import(ImportDecl { is_pub: true, ..i }));
                        } else {
                            self.synchronize_top();
                        }
                    }
                    _ => {
                        self.diags.error(
                            "se esperaba struct, enum, const, mut o fn después de 'pub'",
                            self.current().span,
                        );
                        self.synchronize_top();
                    }
                }
                continue;
            }

            match self.current().kind {
                TokenKind::KwImport => {
                    if let Some(item) = self.parse_import_item() {
                        items.push(item);
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwStruct => {
                    if let Some(s) = self.parse_struct(false) {
                        items.push(TopLevel::Struct(s));
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwEnum => {
                    if let Some(e) = self.parse_enum(false) {
                        items.push(TopLevel::Enum(e));
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwConst | TokenKind::KwMut => {
                    if let Some(g) = self.parse_global(false) {
                        items.push(TopLevel::Global(g));
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwFn => {
                    if let Some(f) = self.parse_fn(false, false) {
                        items.push(TopLevel::Func(f));
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwTest => {
                    if let Some(t) = self.parse_test() {
                        items.push(TopLevel::Test(t));
                    } else {
                        self.synchronize_top();
                    }
                }
                TokenKind::KwExport => {
                    let start = self.current().span;
                    self.advance();
                    if self.check(&TokenKind::KwFn) {
                        if let Some(f) = self.parse_fn(true, true) {
                            items.push(TopLevel::Func(f));
                        } else {
                            self.synchronize_top();
                        }
                    } else if let Some((target, tspan)) =
                        self.expect_ident("el símbolo a exportar")
                    {
                        let alias = if self.eat(&TokenKind::KwAs) {
                            match &self.current().kind {
                                TokenKind::Str(s) => {
                                    let s = s.clone();
                                    self.advance();
                                    s
                                }
                                _ => {
                                    self.diags.error(
                                        "se esperaba una cadena tras 'as' en export",
                                        self.current().span,
                                    );
                                    target.clone()
                                }
                            }
                        } else {
                            target.clone()
                        };
                        self.eat(&TokenKind::Semi);
                        items.push(TopLevel::Export(ExportDecl {
                            target,
                            alias,
                            span: start.merge(tspan),
                        }));
                    } else {
                        self.synchronize_top();
                    }
                }
                _ => {
                    let hint = match &self.current().kind {
                        TokenKind::KwLet => Some("fuera de una función usa `const nombre: tipo = ...`"),
                        TokenKind::Ident(w) if matches!(w.as_str(), "function" | "def" | "func" | "async") => {
                            Some("una función se escribe `fn nombre(x: int) -> int { ... }`")
                        }
                        TokenKind::Ident(w) if matches!(w.as_str(), "class" | "interface" | "type") => {
                            Some("usa `struct Nombre { campo: tipo }`, o `enum` si puede ser varias cosas")
                        }
                        TokenKind::Ident(w) if matches!(w.as_str(), "use" | "from" | "require") => {
                            Some("un módulo se trae con `import \"std/list\"` o `import \"./archivo.rt\"`")
                        }
                        _ => None,
                    };
                    let mut diag = Diagnostic::error(
                        "se esperaba una declaración de nivel superior (import, pub, struct, enum, const, mut, fn, export, test)",
                        self.current().span,
                    );
                    diag.hint = hint.map(str::to_string);
                    self.diags.push(diag);
                    self.advance();
                    self.synchronize_top();
                }
            }
        }

        Program {
            module_name,
            items,
            module_aliases: HashMap::new(),
            std_files: HashSet::new(),
        }
    }

    fn parse_test(&mut self) -> Option<TestDecl> {
        let start = self.advance().span; // test
        let name = match &self.current().kind {
            TokenKind::Str(s) => {
                let s = s.clone();
                self.advance();
                s
            }
            _ => {
                self.diags.error(
                    "se esperaba el nombre del test entre comillas",
                    self.current().span,
                );
                return None;
            }
        };
        let body = self.parse_block()?;
        let end = body.span;
        Some(TestDecl {
            name,
            body,
            span: start.merge(end),
        })
    }

    fn parse_name_part(&mut self, what: &str) -> Option<(String, Span)> {
        match &self.current().kind {
            TokenKind::Ident(s) | TokenKind::Str(s) => {
                let s = s.clone();
                let sp = self.current().span;
                self.advance();
                Some((s, sp))
            }
            _ => {
                self.diags.error(
                    format!("se esperaba {} (identificador o cadena)", what),
                    self.current().span,
                );
                None
            }
        }
    }

    fn parse_import_item(&mut self) -> Option<TopLevel> {
        let start = self.advance().span; // import
        if let TokenKind::Str(path) = &self.current().kind {
            if !matches!(self.peek_next().kind, TokenKind::Dot) {
                let path = path.clone();
                let mut end = self.advance().span;
                let alias = if self.eat(&TokenKind::KwAs) {
                    let (a, asp) = self.expect_ident("el alias del módulo")?;
                    end = asp;
                    Some(a)
                } else {
                    None
                };
                self.eat(&TokenKind::Semi);
                return Some(TopLevel::ModImport {
                    path,
                    alias,
                    span: start.merge(end),
                });
            }
        }

        let (module, _) = self.parse_name_part("el nombre del módulo")?;
        if !self.expect_token(&TokenKind::Dot, ".") {
            return None;
        }
        let (field, fspan) = self.parse_name_part("el nombre de la función importada")?;
        let params = self.parse_param_list()?;
        let ret = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            TypeName::Void
        };
        let local_name = if self.eat(&TokenKind::KwAs) {
            self.expect_ident("el alias local de importación")?.0
        } else {
            field.clone()
        };
        self.eat(&TokenKind::Semi);
        Some(TopLevel::Import(ImportDecl {
            module,
            field,
            local_name,
            is_pub: false,
            params,
            ret,
            span: start.merge(fspan),
        }))
    }

    /// `campo: T as "otroNombre"`, solo en tipos `json`.
    fn parse_json_name(&mut self, name: &str) {
        if self.json_names.is_none() {
            return;
        }
        let mut json = name.to_string();
        if self.eat(&TokenKind::KwAs) {
            match self.current().kind.clone() {
                TokenKind::Str(s) => {
                    self.advance();
                    json = s;
                }
                _ => self.diags.error("se esperaba el nombre en JSON, entre comillas", self.current().span),
            }
        }
        if let Some(names) = &mut self.json_names {
            if names.contains(&json) {
                self.diags.error(format!("el nombre '{}' ya se usa en este JSON", json), self.tokens[self.pos - 1].span);
            }
            names.push(json);
        }
    }

    /// Un `json struct` o `json enum`, con sus funciones `<tipo>_to_json` y `<tipo>_from_json`.
    fn parse_json_type(&mut self, is_pub: bool) -> Option<Vec<TopLevel>> {
        self.json_names = Some(Vec::new());
        let decl = if self.check(&TokenKind::KwStruct) {
            self.parse_struct(is_pub).map(TopLevel::Struct)
        } else {
            self.parse_enum(is_pub).map(TopLevel::Enum)
        };
        let names = self.json_names.take().unwrap_or_default();
        let decl = decl?;
        let tokens = json_derive::functions(&decl, &names, self.diags);
        // Las funciones generadas usan `std/json`, lo importe o no el archivo.
        let import = TopLevel::ModImport {
            path: "std/json".to_string(),
            alias: None,
            span: self.tokens[self.pos - 1].span,
        };
        let mut items = vec![import, decl];
        items.extend(parse(&tokens, self.diags).items);
        Some(items)
    }

    fn parse_struct(&mut self, is_pub: bool) -> Option<StructDecl> {
        let start = self.advance().span; // struct
        let (name, _) = self.expect_ident("el nombre del struct")?;
        let type_params = self.parse_type_params();
        if !self.expect_token(&TokenKind::LBrace, "{") {
            return None;
        }
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let (fname, fspan) = self.expect_ident("el nombre del campo")?;
            if !self.expect_token(&TokenKind::Colon, ":") {
                return None;
            }
            let ty = self.parse_type()?;
            self.parse_json_name(&fname);
            fields.push(FieldDef {
                name: fname,
                ty,
                span: fspan,
            });
            self.eat(&TokenKind::Comma);
        }
        self.reject_duplicates("el campo", fields.iter().map(|f| (f.name.as_str(), f.span)));
        let end = self.current().span;
        self.expect_token(&TokenKind::RBrace, "}");
        Some(StructDecl {
            name,
            is_pub,
            type_params,
            fields,
            span: start.merge(end),
        })
    }

    fn parse_enum(&mut self, is_pub: bool) -> Option<EnumDecl> {
        let start = self.advance().span; // enum
        let (name, _) = self.expect_ident("el nombre del enum")?;
        let type_params = self.parse_type_params();
        if !self.expect_token(&TokenKind::LBrace, "{") {
            return None;
        }
        let mut variants = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let (vname, vspan) = self.expect_ident("el nombre de la variante")?;
            let mut fields = Vec::new();
            if self.eat(&TokenKind::LParen) {
                while !self.check(&TokenKind::RParen) && !self.is_eof() {
                    fields.push(self.parse_type()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect_token(&TokenKind::RParen, ")");
            }
            self.parse_json_name(&vname);
            variants.push(VariantDef {
                name: vname,
                fields,
                span: vspan,
            });
            self.eat(&TokenKind::Comma);
        }
        self.reject_duplicates("la variante", variants.iter().map(|v| (v.name.as_str(), v.span)));
        let end = self.current().span;
        self.expect_token(&TokenKind::RBrace, "}");
        Some(EnumDecl {
            name,
            is_pub,
            type_params,
            variants,
            span: start.merge(end),
        })
    }

    fn parse_global(&mut self, is_pub: bool) -> Option<GlobalDecl> {
        let start_tok = self.advance();
        let mutable = matches!(start_tok.kind, TokenKind::KwMut);
        let (name, _) = self.expect_ident("el nombre de la variable global")?;
        if !self.expect_token(&TokenKind::Colon, ":") {
            return None;
        }
        let ty = self.parse_type()?;
        if !self.expect_token(&TokenKind::Eq, "=") {
            return None;
        }
        let init = self.parse_expr()?;
        let end_span = init.span;
        self.eat(&TokenKind::Semi);
        Some(GlobalDecl {
            name,
            is_pub,
            mutable,
            ty,
            init,
            span: start_tok.span.merge(end_span),
        })
    }

    fn parse_fn(&mut self, exported: bool, is_pub: bool) -> Option<FuncDecl> {
        let start = self.advance().span; // fn
        let (name, _) = self.expect_ident("el nombre de la función")?;
        let type_params = self.parse_type_params();
        let params = self.parse_param_list()?;
        let ret = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            TypeName::Void
        };
        let body = self.parse_block()?;
        let end = body.span;
        Some(FuncDecl {
            name,
            is_pub,
            exported,
            type_params,
            params,
            ret,
            body,
            span: start.merge(end),
        })
    }

    fn parse_param_list(&mut self) -> Option<Vec<Param>> {
        if !self.expect_token(&TokenKind::LParen, "(") {
            return None;
        }
        let mut params = Vec::new();
        while !self.check(&TokenKind::RParen) && !self.is_eof() {
            let (name, pspan) = self.expect_ident("el nombre del parámetro")?;
            if !self.expect_param_type(&name, false) {
                return None;
            }
            let ty = self.parse_type()?;
            params.push(Param {
                name,
                ty,
                span: pspan,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.expect_token(&TokenKind::RParen, ")") {
            return None;
        }
        self.reject_duplicates("el parámetro", params.iter().map(|p| (p.name.as_str(), p.span)));
        Some(params)
    }

    fn parse_block(&mut self) -> Option<Block> {
        self.nested(Self::parse_block_inner)
    }

    fn parse_block_inner(&mut self) -> Option<Block> {
        let start = self.current().span;
        if !self.expect_token(&TokenKind::LBrace, "{") {
            return None;
        }
        let mut stmts = Vec::new();
        let mut tail: Option<Box<Expr>> = None;

        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            if let Some(prev_tail) = tail.take() {
                stmts.push(Stmt::Expr(*prev_tail));
            }
            if self.at_foreign_let() {
                self.diags.error_with_hint(
                    "dentro de una función las variables empiezan por 'let'",
                    self.current().span,
                    "usa `let x = ...`, o `let mut x = ...` si va a cambiar",
                );
                match self.parse_let() {
                    // Como `mut`, para que no dé más errores al cambiarla.
                    Some(Stmt::Let { name, ty, init, span, .. }) => {
                        stmts.push(Stmt::Let { name, mutable: true, ty, init, span });
                    }
                    _ => self.synchronize_stmt(),
                }
                continue;
            }
            if stmts.is_empty()
                && tail.is_none()
                && matches!(self.current().kind, TokenKind::Ident(_))
                && matches!(self.peek_next().kind, TokenKind::Colon)
            {
                self.diags.error_with_hint(
                    "un bloque no es un objeto literal",
                    self.current().span,
                    "para crear un struct escribe su nombre delante: `MiStruct { campo: valor }`",
                );
                self.synchronize_stmt();
                continue;
            }
            match self.current().kind {
                TokenKind::KwLet => {
                    if let Some(s) = self.parse_let() {
                        stmts.push(s);
                    } else {
                        self.synchronize_stmt();
                    }
                }
                TokenKind::KwWhile => {
                    if let Some(s) = self.parse_while() {
                        stmts.push(s);
                    } else {
                        self.synchronize_stmt();
                    }
                }
                TokenKind::KwFor => {
                    if let Some(s) = self.parse_for() {
                        stmts.push(s);
                    } else {
                        self.synchronize_stmt();
                    }
                }
                TokenKind::KwBreak => {
                    let sp = self.advance().span;
                    self.eat(&TokenKind::Semi);
                    stmts.push(Stmt::Break(sp));
                }
                TokenKind::KwContinue => {
                    let sp = self.advance().span;
                    self.eat(&TokenKind::Semi);
                    stmts.push(Stmt::Continue(sp));
                }
                TokenKind::KwReturn => {
                    if let Some(s) = self.parse_return() {
                        stmts.push(s);
                    } else {
                        self.synchronize_stmt();
                    }
                }
                TokenKind::Ident(_) if matches!(self.peek_next().kind, TokenKind::Eq | TokenKind::AssignOp(_)) => {
                    if let Some(s) = self.parse_assign() {
                        stmts.push(s);
                    } else {
                        self.synchronize_stmt();
                    }
                }
                _ => {
                    if let Some(expr) = self.parse_expr() {
                        let had_semi = self.eat(&TokenKind::Semi);
                        if had_semi {
                            stmts.push(Stmt::Expr(expr));
                        } else {
                            tail = Some(Box::new(expr));
                        }
                    } else {
                        self.synchronize_stmt();
                    }
                }
            }
        }

        let end = self.current().span;
        self.expect_token(&TokenKind::RBrace, "}");
        Some(Block {
            stmts,
            tail,
            span: start.merge(end),
        })
    }

    fn parse_let(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // let
        if self.eat(&TokenKind::LParen) {
            let mut names = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.is_eof() {
                if self.eat(&TokenKind::Underscore) {
                    names.push("_".to_string());
                } else {
                    let (n, span) = self.expect_ident("el nombre en desestructuración")?;
                    if names.contains(&n) {
                        self.diags.error(format!("el nombre '{}' está repetido", n), span);
                    }
                    names.push(n);
                }
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect_token(&TokenKind::RParen, ")");
            self.expect_token(&TokenKind::Eq, "=");
            let init = self.parse_expr()?;
            let end = init.span;
            self.eat(&TokenKind::Semi);
            return Some(Stmt::LetTuple {
                names,
                init,
                span: start.merge(end),
            });
        }

        let mutable = self.eat(&TokenKind::KwMut);
        let (name, _) = self.expect_ident("el nombre de la variable")?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        if !self.expect_token(&TokenKind::Eq, "=") {
            return None;
        }
        let init = self.parse_expr()?;
        let end = init.span;
        self.eat(&TokenKind::Semi);
        Some(Stmt::Let {
            name,
            mutable,
            ty,
            init,
            span: start.merge(end),
        })
    }

    fn parse_assign(&mut self) -> Option<Stmt> {
        let (name, start) = self.expect_ident("el nombre de la variable")?;
        let op = match self.current().kind {
            TokenKind::AssignOp(op) => Some(op),
            _ => None,
        };
        if op.is_some() {
            self.advance();
        } else {
            self.expect_token(&TokenKind::Eq, "=");
        }
        let mut value = self.parse_expr()?;
        let span = start.merge(value.span);
        if let Some(op) = op {
            let current = Expr { kind: ExprKind::Var(name.clone()), span: start };
            value = Expr { kind: ExprKind::Binary(op, Box::new(current), Box::new(value)), span };
        }
        self.eat(&TokenKind::Semi);
        Some(Stmt::Assign { name, op, value, span })
    }

    fn parse_while(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // while
        let cond = self.parse_expr_no_struct()?;
        let body = self.parse_block()?;
        let end = body.span;
        Some(Stmt::While {
            cond,
            body,
            span: start.merge(end),
        })
    }

    fn parse_for(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // for
        let (var, _) = self.expect_ident("la variable de iteración")?;
        if !self.expect_token(&TokenKind::KwIn, "in") {
            return None;
        }
        let iter = self.parse_expr_no_struct()?;
        let to = if self.eat(&TokenKind::DotDot) {
            if self.check(&TokenKind::Eq) {
                self.diags.error_with_hint(
                    "no hay rangos con `..=`",
                    self.current().span,
                    "el final de `a..b` no entra: para llegar a `b`, escribe `a..b + 1`",
                );
                self.advance();
            }
            Some(self.parse_expr_no_struct()?)
        } else {
            None
        };
        let body = self.parse_block()?;
        let end = body.span;
        Some(Stmt::For {
            var,
            iter,
            end: to,
            body,
            span: start.merge(end),
        })
    }

    fn parse_return(&mut self) -> Option<Stmt> {
        let start = self.advance().span; // return
        // La coma cierra un brazo de `match`: `None => return,`.
        if self.check(&TokenKind::Semi)
            || self.check(&TokenKind::RBrace)
            || self.check(&TokenKind::Comma)
            || self.current().preceded_by_newline
        {
            self.eat(&TokenKind::Semi);
            return Some(Stmt::Return {
                value: None,
                span: start,
            });
        }
        let val = self.parse_expr()?;
        let end = val.span;
        self.eat(&TokenKind::Semi);
        Some(Stmt::Return {
            value: Some(val),
            span: start.merge(end),
        })
    }

    fn parse_expr(&mut self) -> Option<Expr> {
        self.parse_bp(0, true)
    }

    fn parse_expr_no_struct(&mut self) -> Option<Expr> {
        self.parse_bp(0, false)
    }

    fn parse_bp(&mut self, min_bp: u8, allow_struct_lit: bool) -> Option<Expr> {
        self.nested(|p| p.parse_bp_inner(min_bp, allow_struct_lit))
    }

    fn parse_bp_inner(&mut self, min_bp: u8, allow_struct_lit: bool) -> Option<Expr> {
        let mut lhs = self.parse_prefix(allow_struct_lit)?;

        // Cada vuelta mete `lhs` un nivel más adentro.
        for level in self.depth.. {
            if level > MAX_DEPTH {
                self.stop_too_deep();
                return None;
            }
            if self.eat(&TokenKind::Dot) {
                if let TokenKind::Int(idx, _) = self.current().kind {
                    let sp = self.advance().span;
                    let span = lhs.span.merge(sp);
                    lhs = Expr {
                        kind: ExprKind::TupleIndex {
                            target: Box::new(lhs),
                            index: idx as u32,
                        },
                        span,
                    };
                    continue;
                }
                let (field, fspan) = self.expect_ident("el nombre del campo")?;
                let span = lhs.span.merge(fspan);
                lhs = Expr {
                    kind: ExprKind::FieldAccess {
                        target: Box::new(lhs),
                        field,
                    },
                    span,
                };
                continue;
            }
            if self.check(&TokenKind::LParen) && !self.current().preceded_by_newline {
                self.advance();
                let mut args = Vec::new();
                while !self.check(&TokenKind::RParen) && !self.is_eof() {
                    args.push(self.parse_expr()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.current().span;
                self.expect_token(&TokenKind::RParen, ")");
                let span = lhs.span.merge(end);
                lhs = Expr {
                    kind: ExprKind::Call {
                        callee: Box::new(lhs),
                        type_args: Vec::new(),
                        args,
                    },
                    span,
                };
                continue;
            }
            if self.check(&TokenKind::LBracket) && !self.current().preceded_by_newline {
                self.advance();
                let index = self.parse_expr()?;
                let end = self.current().span;
                self.expect_token(&TokenKind::RBracket, "]");
                let span = lhs.span.merge(end);
                lhs = Expr {
                    kind: ExprKind::Index {
                        target: Box::new(lhs),
                        index: Box::new(index),
                    },
                    span,
                };
                continue;
            }

            if matches!(self.current().kind, TokenKind::KwAs) {
                let l_bp = 21;
                if l_bp < min_bp {
                    break;
                }
                self.advance();
                let ty = self.parse_type()?;
                let span = lhs.span.merge(self.tokens[self.pos.saturating_sub(1)].span);
                lhs = Expr {
                    kind: ExprKind::Cast(Box::new(lhs), ty),
                    span,
                };
                continue;
            }

            if self.current().preceded_by_newline && matches!(self.current().kind, TokenKind::Minus)
            {
                break;
            }

            let Some((l_bp, r_bp, op_kind)) = self.infix_bp() else {
                break;
            };
            if l_bp < min_bp {
                break;
            }

            let op_tok = self.advance();
            if op_tok.kind == TokenKind::Bar && self.check(&TokenKind::Bar) {
                self.diags.error_with_hint("se esperaba una expresión", self.current().span, "la condición «o» se escribe `or`");
                return None;
            }
            if op_kind == InfixKind::Pipe {
                let rhs = self.parse_bp(r_bp, allow_struct_lit)?;
                lhs = self.desugar_pipe(lhs, rhs, op_tok.span)?;
            } else {
                let rhs = self.parse_bp(r_bp, allow_struct_lit)?;
                let span = lhs.span.merge(rhs.span);
                let bin = op_kind.to_binary_op();
                lhs = Expr {
                    kind: ExprKind::Binary(bin, Box::new(lhs), Box::new(rhs)),
                    span,
                };
            }
        }

        Some(lhs)
    }

    fn desugar_pipe(&mut self, lhs: Expr, rhs: Expr, pipe_span: Span) -> Option<Expr> {
        let span = lhs.span.merge(rhs.span);
        match rhs.kind {
            ExprKind::Var(_) | ExprKind::FieldAccess { .. } => Some(Expr {
                kind: ExprKind::Call {
                    callee: Box::new(rhs),
                    type_args: Vec::new(),
                    args: vec![lhs],
                },
                span,
            }),
            ExprKind::Call {
                callee,
                type_args,
                mut args,
            } => {
                let placeholder_positions: Vec<usize> = args
                    .iter()
                    .enumerate()
                    .filter_map(|(i, a)| matches!(a.kind, ExprKind::Placeholder).then_some(i))
                    .collect();
                match placeholder_positions.len() {
                    0 => {
                        args.insert(0, lhs);
                        Some(Expr {
                            kind: ExprKind::Call {
                                callee,
                                type_args,
                                args,
                            },
                            span,
                        })
                    }
                    1 => {
                        args[placeholder_positions[0]] = lhs;
                        Some(Expr {
                            kind: ExprKind::Call {
                                callee,
                                type_args,
                                args,
                            },
                            span,
                        })
                    }
                    _ => {
                        self.diags.error(
                            "el pipeline '|>' solo permite un marcador '_' por llamada",
                            span,
                        );
                        None
                    }
                }
            }
            _ => {
                self.diags.error(
                    "el lado derecho de '|>' debe ser una función o llamada a función",
                    pipe_span.merge(rhs.span),
                );
                None
            }
        }
    }

    fn infix_bp(&self) -> Option<(u8, u8, InfixKind)> {
        let pair = match self.current().kind {
            TokenKind::Pipe => (1, 2, InfixKind::Pipe),
            TokenKind::KwOr => (3, 4, InfixKind::Bin(BinaryOp::Or)),
            TokenKind::KwAnd => (5, 6, InfixKind::Bin(BinaryOp::And)),
            TokenKind::EqEq => (7, 8, InfixKind::Bin(BinaryOp::Eq)),
            TokenKind::NotEq => (7, 8, InfixKind::Bin(BinaryOp::NotEq)),
            TokenKind::Lt => (7, 8, InfixKind::Bin(BinaryOp::Lt)),
            TokenKind::LtEq => (7, 8, InfixKind::Bin(BinaryOp::LtEq)),
            TokenKind::Gt => (7, 8, InfixKind::Bin(BinaryOp::Gt)),
            TokenKind::GtEq => (7, 8, InfixKind::Bin(BinaryOp::GtEq)),
            TokenKind::Bar => (9, 10, InfixKind::Bin(BinaryOp::BitOr)),
            TokenKind::Caret => (11, 12, InfixKind::Bin(BinaryOp::BitXor)),
            TokenKind::Amp => (13, 14, InfixKind::Bin(BinaryOp::BitAnd)),
            TokenKind::Shl => (15, 16, InfixKind::Bin(BinaryOp::Shl)),
            TokenKind::Shr => (15, 16, InfixKind::Bin(BinaryOp::Shr)),
            TokenKind::Plus => (17, 18, InfixKind::Bin(BinaryOp::Add)),
            TokenKind::Minus => (17, 18, InfixKind::Bin(BinaryOp::Sub)),
            TokenKind::Star => (19, 20, InfixKind::Bin(BinaryOp::Mul)),
            TokenKind::Slash => (19, 20, InfixKind::Bin(BinaryOp::Div)),
            TokenKind::Percent => (19, 20, InfixKind::Bin(BinaryOp::Mod)),
            _ => return None,
        };
        Some(pair)
    }

    fn looks_like_struct_lit(&self) -> bool {
        if !matches!(self.current().kind, TokenKind::LBrace) {
            return false;
        }
        match &self.peek_at(1).kind {
            TokenKind::RBrace | TokenKind::DotDot => true,
            TokenKind::Ident(_) => matches!(self.peek_at(2).kind, TokenKind::Colon),
            _ => false,
        }
    }

    fn parse_prefix(&mut self, allow_struct_lit: bool) -> Option<Expr> {
        let tok = self.current().clone();
        match tok.kind {
            TokenKind::Minus => {
                self.advance();
                let rhs = match self.current().kind {
                    // El menor `i64` solo se puede escribir con su signo.
                    TokenKind::Int(i64::MIN, suf) => Expr {
                        span: self.advance().span,
                        kind: ExprKind::Int(i64::MIN, suf),
                    },
                    _ => self.parse_bp(22, allow_struct_lit)?,
                };
                let span = tok.span.merge(rhs.span);
                Some(Expr {
                    kind: ExprKind::Unary(UnaryOp::Neg, Box::new(rhs)),
                    span,
                })
            }
            TokenKind::KwNot => {
                self.advance();
                let rhs = self.parse_bp(22, allow_struct_lit)?;
                let span = tok.span.merge(rhs.span);
                Some(Expr {
                    kind: ExprKind::Unary(UnaryOp::Not, Box::new(rhs)),
                    span,
                })
            }
            TokenKind::Int(v, suf) => {
                self.advance();
                if v == i64::MIN {
                    self.diags.error("literal entero fuera de rango (64 bits)", tok.span);
                }
                Some(Expr {
                    kind: ExprKind::Int(v, suf),
                    span: tok.span,
                })
            }
            TokenKind::Float(v, suf) => {
                self.advance();
                Some(Expr {
                    kind: ExprKind::Float(v, suf),
                    span: tok.span,
                })
            }
            TokenKind::Bool(b) => {
                self.advance();
                Some(Expr {
                    kind: ExprKind::Bool(b),
                    span: tok.span,
                })
            }
            TokenKind::Str(s) => {
                self.advance();
                Some(Expr {
                    kind: ExprKind::Str(s),
                    span: tok.span,
                })
            }
            TokenKind::StrInterp(chunks) => {
                self.advance();
                let mut parts = Vec::new();
                for ch in chunks {
                    match ch {
                        InterpChunk::Lit(s) => parts.push(Expr {
                            kind: ExprKind::Str(s),
                            span: tok.span,
                        }),
                        InterpChunk::Expr(code, sp) => {
                            let mut sub_parser = Parser {
                                tokens: lexer::tokenize_interp(&code, sp, self.diags),
                                pos: 0,
                                depth: self.depth,
                                too_deep: None,
                                json_names: None,
                                diags: self.diags,
                            };
                            let expr = sub_parser.parse_expr();
                            let too_deep = sub_parser.too_deep;
                            if too_deep.is_some() {
                                self.too_deep = too_deep;
                                self.pos = self.tokens.len() - 1;
                                return None;
                            }
                            parts.push(expr.unwrap_or(Expr {
                                kind: ExprKind::Str(String::new()),
                                span: sp,
                            }));
                        }
                    }
                }
                Some(Expr {
                    kind: ExprKind::StrInterp(parts),
                    span: tok.span,
                })
            }
            TokenKind::Underscore => {
                self.advance();
                Some(Expr {
                    kind: ExprKind::Placeholder,
                    span: tok.span,
                })
            }
            TokenKind::LBracket => {
                self.advance();
                let mut elems = Vec::new();
                while !self.check(&TokenKind::RBracket) && !self.is_eof() {
                    elems.push(self.parse_expr()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.current().span;
                self.expect_token(&TokenKind::RBracket, "]");
                Some(Expr {
                    kind: ExprKind::ListLit(elems),
                    span: tok.span.merge(end),
                })
            }
            TokenKind::Bar => self.parse_lambda(),
            TokenKind::KwMatch => self.parse_match(),
            TokenKind::KwAssert => {
                self.advance();
                self.expect_token(&TokenKind::LParen, "(");
                let cond = self.parse_expr()?;
                self.expect_token(&TokenKind::Comma, ",");
                let msg = self.parse_expr()?;
                let end = self.current().span;
                self.expect_token(&TokenKind::RParen, ")");
                Some(Expr {
                    kind: ExprKind::Assert {
                        cond: Box::new(cond),
                        msg: Box::new(msg),
                    },
                    span: tok.span.merge(end),
                })
            }
            TokenKind::KwPanic => {
                self.advance();
                self.expect_token(&TokenKind::LParen, "(");
                let msg = self.parse_expr()?;
                let end = self.current().span;
                self.expect_token(&TokenKind::RParen, ")");
                Some(Expr {
                    kind: ExprKind::Panic { msg: Box::new(msg) },
                    span: tok.span.merge(end),
                })
            }
            TokenKind::Ident(name) => {
                self.advance();

                // Soportar alias.Tipo::Variante o alias.Tipo { ... }
                if matches!(self.current().kind, TokenKind::Dot)
                    && matches!(self.peek_next().kind, TokenKind::Ident(_))
                    && (matches!(self.peek_at(2).kind, TokenKind::ColonColon)
                        || (allow_struct_lit && matches!(self.peek_at(2).kind, TokenKind::LBrace)))
                {
                    self.advance(); // '.'
                    let (member, _) = self.expect_ident("el tipo del módulo")?;
                    let qual = format!("{}.{}", name, member);
                    if self.eat(&TokenKind::ColonColon) {
                        return self.parse_enum_lit(qual, Vec::new(), tok.span);
                    }
                    if allow_struct_lit && self.looks_like_struct_lit() {
                        return self.parse_struct_lit(qual, Vec::new(), tok.span);
                    }
                }

                // Enum::Variant(...)
                if self.eat(&TokenKind::ColonColon) {
                    return self.parse_enum_lit(name, Vec::new(), tok.span);
                }

                // Atajos Some / None / Ok / Err
                if name == "None" && !self.check(&TokenKind::LParen) {
                    return Some(Expr {
                        kind: ExprKind::EnumLit {
                            enum_name: "Option".to_string(),
                            type_args: Vec::new(),
                            variant: "None".to_string(),
                            args: Vec::new(),
                        },
                        span: tok.span,
                    });
                }
                if matches!(name.as_str(), "Some" | "Ok" | "Err")
                    && self.check(&TokenKind::LParen)
                    && !self.current().preceded_by_newline
                {
                    self.advance();
                    let arg = self.parse_expr()?;
                    let end = self.current().span;
                    self.expect_token(&TokenKind::RParen, ")");
                    let enum_name = if name == "Some" { "Option" } else { "Result" };
                    return Some(Expr {
                        kind: ExprKind::EnumLit {
                            enum_name: enum_name.to_string(),
                            type_args: Vec::new(),
                            variant: name,
                            args: vec![arg],
                        },
                        span: tok.span.merge(end),
                    });
                }

                // Struct literal: Name { ..base, field: val }
                if allow_struct_lit && self.looks_like_struct_lit() {
                    return self.parse_struct_lit(name, Vec::new(), tok.span);
                }

                // Generics explícitos solo si es `Name<Types>{...}` o `Name<Types>::Var`
                if self.check(&TokenKind::Lt) && self.looks_like_explicit_type_args() {
                    let type_args = self.parse_explicit_type_args();
                    if self.eat(&TokenKind::ColonColon) {
                        return self.parse_enum_lit(name, type_args, tok.span);
                    }
                    if allow_struct_lit && self.looks_like_struct_lit() {
                        return self.parse_struct_lit(name, type_args, tok.span);
                    }
                    if self.check(&TokenKind::LParen) {
                        self.advance();
                        let mut args = Vec::new();
                        while !self.check(&TokenKind::RParen) && !self.is_eof() {
                            args.push(self.parse_expr()?);
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                        }
                        let end = self.current().span;
                        self.expect_token(&TokenKind::RParen, ")");
                        return Some(Expr {
                            kind: ExprKind::Call {
                                callee: Box::new(Expr {
                                    kind: ExprKind::Var(name),
                                    span: tok.span,
                                }),
                                type_args,
                                args,
                            },
                            span: tok.span.merge(end),
                        });
                    }
                }

                Some(Expr {
                    kind: ExprKind::Var(name),
                    span: tok.span,
                })
            }
            TokenKind::LParen => {
                self.advance();
                let first = self.parse_expr()?;
                if self.eat(&TokenKind::Comma) {
                    let mut elems = vec![first];
                    while !self.check(&TokenKind::RParen) && !self.is_eof() {
                        elems.push(self.parse_expr()?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    let end = self.current().span;
                    self.expect_token(&TokenKind::RParen, ")");
                    Some(Expr {
                        kind: ExprKind::TupleLit(elems),
                        span: tok.span.merge(end),
                    })
                } else {
                    let end = self.current().span;
                    self.expect_token(&TokenKind::RParen, ")");
                    Some(Expr {
                        kind: first.kind,
                        span: tok.span.merge(end),
                    })
                }
            }
            TokenKind::KwIf => self.parse_if(),
            TokenKind::LBrace => {
                let b = self.parse_block()?;
                let sp = b.span;
                Some(Expr {
                    kind: ExprKind::Block(b),
                    span: sp,
                })
            }
            _ => {
                self.expression_error();
                self.advance();
                None
            }
        }
    }

    /// ¿Van pegados los `n` tokens anteriores?
    fn touching(&self, n: usize) -> bool {
        self.tokens[self.pos - n..self.pos].windows(2).all(|t| t[0].span.end == t[1].span.start)
    }

    /// «Se esperaba una expresión», con la forma de RT+ si parece sintaxis de otro lenguaje.
    fn expression_error(&mut self) {
        use TokenKind as T;
        let before = |n: usize| self.pos.checked_sub(n).map(|i| &self.tokens[i].kind);
        let name = |n: usize| match before(n) {
            Some(T::Ident(name)) => name.as_str(),
            _ => "x",
        };
        let hint = match (before(1), &self.current().kind) {
            (Some(T::Ident(field)), T::AssignOp(op)) if before(2) == Some(&T::Dot) => {
                let sign = op.arithmetic_sign().unwrap_or('+');
                Some(format!("un campo no se cambia: crea otro valor con `{0} = Tipo {{ ..{0}, {1}: {0}.{1} {2} ... }}`", name(3), field, sign))
            }
            (Some(T::RBracket), T::AssignOp(op)) => {
                let sign = op.arithmetic_sign().unwrap_or('+');
                Some(format!("una posición no se cambia así: usa `list_set(lista, i, lista[i] {} ...)`, de `std/list`, que devuelve una lista nueva", sign))
            }
            (_, T::AssignOp(op)) => {
                let sign = op.arithmetic_sign().unwrap_or('+');
                Some(format!("`{1} {0}= ...` no da un valor: escríbelo en su propia línea, con el nombre de una variable delante", sign, name(1)))
            }
            (Some(T::Plus), T::Plus) => Some(format!("no hay `++`: escribe `{} += 1`", name(2))),
            (Some(T::Minus), _) if before(2) == Some(&T::Minus) && matches!(before(3), Some(T::Ident(_))) && self.touching(2) => {
                Some(format!("no hay `--`: escribe `{} -= 1`", name(3)))
            }
            (Some(T::Ident(field)), T::Eq) if before(2) == Some(&T::Dot) => {
                Some(format!("un campo no se cambia: crea otro valor con `{0} = Tipo {{ ..{0}, {1}: ... }}`", name(3), field))
            }
            (Some(T::RBracket), T::Eq) => {
                Some("una posición no se cambia así: usa `list_set(lista, i, valor)`, de `std/list`, que devuelve una lista nueva".into())
            }
            (Some(T::Amp), T::Amp) => Some("se escribe `and`".into()),
            (Some(T::LBracket | T::Comma), T::DotDot) => {
                Some("para una copia con un elemento más usa `list_add(lista, valor)`, y para unir dos, `list_concat(a, b)`, de `std/list`".into())
            }
            (_, T::DotDot) => Some("`a..b` solo se escribe en un bucle: `for i in 0..n`".into()),
            (_, T::KwFn) | (_, T::FatArrow) => Some("una función anónima se escribe `|x| x + 1`".into()),
            _ => None,
        };
        let mut diag = Diagnostic::error("se esperaba una expresión", self.current().span);
        diag.hint = hint;
        self.diags.push(diag);
    }

    /// `:` tras el nombre de un parámetro. Sin él, recuerda que el tipo es obligatorio.
    fn expect_param_type(&mut self, name: &str, lambda: bool) -> bool {
        if self.check(&TokenKind::Colon) {
            self.advance();
            return true;
        }
        let bar = if lambda { "|" } else { "" };
        let hint = format!("cada parámetro lleva su tipo: `{0}{1}: int{0}`", bar, name);
        self.diags.error_with_hint("se esperaba ':'", self.current().span, hint);
        false
    }

    /// `var x = 1`, y `const` o `mut` sin `let`, dentro de una función.
    fn at_foreign_let(&self) -> bool {
        let word = match &self.current().kind {
            TokenKind::Ident(name) => matches!(name.as_str(), "var" | "val"),
            TokenKind::KwConst | TokenKind::KwMut => true,
            _ => false,
        };
        word && matches!(self.peek_next().kind, TokenKind::Ident(_)) && !self.peek_next().preceded_by_newline
    }

    /// Decide si `nombre<...>` son argumentos de tipo. Lo de dentro tiene que poder leerse
    /// como tipos y al `>` le debe seguir `::`, `{` o `(`.
    fn looks_like_explicit_type_args(&self) -> bool {
        let mut i = Look::at(self.pos + 1);
        let mut only_names = true;
        let end = loop {
            only_names &= matches!(self.kind_at(i), TokenKind::Ident(n) if TypeName::from_ident(n).is_none())
                && matches!(self.kind_at(i.next()), TokenKind::Comma | TokenKind::Gt);
            let Some(end) = self.skip_type(i) else {
                return false;
            };
            if let Some(after) = self.skip_type_close(end) {
                break after;
            }
            if !matches!(self.kind_at(end), TokenKind::Comma) {
                return false;
            }
            i = end.next();
        };
        if !matches!(
            self.kind_at(end),
            TokenKind::ColonColon | TokenKind::LBrace | TokenKind::LParen
        ) {
            return false;
        }
        // `f(a < b, c > (d))` se puede leer de las dos formas. Con espacios a ambos lados
        // de `<` es una comparación, salvo que el nombre sea un genérico de este archivo.
        let gap = |a: usize| self.tokens[a].span.end < self.tokens[a + 1].span.start;
        !(only_names && self.pos > 0 && gap(self.pos - 1) && gap(self.pos))
            || self.is_declared_generic(self.pos - 1)
    }

    fn kind_at(&self, i: Look) -> &TokenKind {
        if i.half {
            return &TokenKind::Gt;
        }
        self.tokens.get(i.pos).map_or(&TokenKind::Eof, |t| &t.kind)
    }

    /// Posición siguiente al `>` que cierra unos argumentos de tipo, si lo hay en `i`.
    fn skip_type_close(&self, i: Look) -> Option<Look> {
        match self.kind_at(i) {
            TokenKind::Gt => Some(i.next()),
            TokenKind::Shr => Some(Look { half: true, ..i }),
            _ => None,
        }
    }

    fn is_declared_generic(&self, name_pos: usize) -> bool {
        self.tokens.windows(3).any(|w| {
            matches!(w[0].kind, TokenKind::KwFn | TokenKind::KwStruct | TokenKind::KwEnum)
                && w[1].kind == self.tokens[name_pos].kind
                && matches!(w[2].kind, TokenKind::Lt)
        })
    }

    /// Posición siguiente al tipo que empieza en `i`, o `None` si ahí no hay un tipo.
    fn skip_type(&self, i: Look) -> Option<Look> {
        match self.kind_at(i) {
            TokenKind::LBracket => {
                let end = self.skip_type(i.next())?;
                matches!(self.kind_at(end), TokenKind::RBracket).then_some(end.next())
            }
            TokenKind::LParen => self.skip_type_list(i.next(), false),
            TokenKind::KwFn if matches!(self.kind_at(i.next()), TokenKind::LParen) => {
                let end = self.skip_type_list(i.next().next(), false)?;
                if matches!(self.kind_at(end), TokenKind::Arrow) {
                    self.skip_type(end.next())
                } else {
                    Some(end)
                }
            }
            TokenKind::Ident(_) => {
                let mut end = i.next();
                if matches!(self.kind_at(end), TokenKind::Dot) {
                    if !matches!(self.kind_at(end.next()), TokenKind::Ident(_)) {
                        return None;
                    }
                    end = end.next().next();
                }
                if matches!(self.kind_at(end), TokenKind::Lt) {
                    return self.skip_type_list(end.next(), true);
                }
                Some(end)
            }
            _ => None,
        }
    }

    /// Tipos separados por comas hasta su cierre: `>` si `angle`, y si no `)`.
    fn skip_type_list(&self, mut i: Look, angle: bool) -> Option<Look> {
        let close = |i: Look| {
            if angle {
                self.skip_type_close(i)
            } else {
                matches!(self.kind_at(i), TokenKind::RParen).then_some(i.next())
            }
        };
        loop {
            if let Some(end) = close(i) {
                return Some(end);
            }
            i = self.skip_type(i)?;
            if matches!(self.kind_at(i), TokenKind::Comma) {
                i = i.next();
            } else {
                return close(i);
            }
        }
    }

    fn parse_explicit_type_args(&mut self) -> Vec<TypeName> {
        let mut args = Vec::new();
        if !self.eat(&TokenKind::Lt) {
            return args;
        }
        while !self.at_type_close() && !self.is_eof() {
            if let Some(ty) = self.parse_type() {
                args.push(ty);
            } else {
                break;
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect_type_close();
        args
    }

    fn parse_enum_lit(
        &mut self,
        enum_name: String,
        type_args: Vec<TypeName>,
        start: Span,
    ) -> Option<Expr> {
        let (variant, mut end) = self.expect_ident("el nombre de la variante")?;
        let mut args = Vec::new();
        if self.eat(&TokenKind::LParen) {
            while !self.check(&TokenKind::RParen) && !self.is_eof() {
                args.push(self.parse_expr()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            end = self.current().span;
            self.expect_token(&TokenKind::RParen, ")");
        }
        Some(Expr {
            kind: ExprKind::EnumLit {
                enum_name,
                type_args,
                variant,
                args,
            },
            span: start.merge(end),
        })
    }

    fn parse_struct_lit(
        &mut self,
        name: String,
        type_args: Vec<TypeName>,
        start: Span,
    ) -> Option<Expr> {
        self.expect_token(&TokenKind::LBrace, "{");
        let mut spread = None;
        if self.eat(&TokenKind::DotDot) {
            spread = Some(Box::new(self.parse_expr()?));
            self.eat(&TokenKind::Comma);
        }
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let (fname, span) = self.expect_ident("el nombre del campo")?;
            if fields.iter().any(|(n, _)| *n == fname) {
                self.diags.error(format!("el campo '{}' está repetido", fname), span);
            }
            self.expect_token(&TokenKind::Colon, ":");
            let val = self.parse_expr()?;
            fields.push((fname, val));
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let end = self.current().span;
        self.expect_token(&TokenKind::RBrace, "}");
        Some(Expr {
            kind: ExprKind::StructLit {
                name,
                type_args,
                spread,
                fields,
            },
            span: start.merge(end),
        })
    }

    fn parse_lambda(&mut self) -> Option<Expr> {
        let start = self.advance().span; // '|'
        let mut params = Vec::new();
        while !self.check(&TokenKind::Bar) && !self.is_eof() {
            let (pname, pspan) = self.expect_ident("el nombre del parámetro de clausura")?;
            let ty = if matches!(self.current().kind, TokenKind::Comma | TokenKind::Bar) {
                TypeName::Infer
            } else if self.expect_param_type(&pname, true) {
                self.parse_type()?
            } else {
                return None;
            };
            params.push(Param {
                name: pname,
                ty,
                span: pspan,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect_token(&TokenKind::Bar, "|");
        self.reject_duplicates("el parámetro", params.iter().map(|p| (p.name.as_str(), p.span)));
        let ret = if self.eat(&TokenKind::Arrow) {
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = self.parse_expr()?;
        let end = body.span;
        Some(Expr {
            kind: ExprKind::Lambda {
                params,
                ret,
                body: Box::new(body),
            },
            span: start.merge(end),
        })
    }

    fn parse_match(&mut self) -> Option<Expr> {
        let start = self.advance().span; // match
        let scrutinee = self.parse_expr_no_struct()?;
        if !self.expect_token(&TokenKind::LBrace, "{") {
            return None;
        }
        let mut arms = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let p_start = self.current().span;
            let pattern = self.parse_pattern(false)?;
            let guard = if self.eat(&TokenKind::KwIf) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            if !self.expect_token(&TokenKind::FatArrow, "=>") {
                return None;
            }
            let body = self.parse_arm_body()?;
            let p_end = body.span;
            arms.push(MatchArm {
                pattern,
                guard,
                body,
                span: p_start.merge(p_end),
            });
            self.eat(&TokenKind::Comma);
        }
        let end = self.current().span;
        self.expect_token(&TokenKind::RBrace, "}");
        Some(Expr {
            kind: ExprKind::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            },
            span: start.merge(end),
        })
    }

    /// Una expresión, o `return`, `break` o `continue` sin llaves.
    fn parse_arm_body(&mut self) -> Option<Expr> {
        let stmt = match self.current().kind {
            TokenKind::KwReturn => self.parse_return()?,
            TokenKind::KwBreak => Stmt::Break(self.advance().span),
            TokenKind::KwContinue => Stmt::Continue(self.advance().span),
            _ => return self.parse_expr(),
        };
        let (Stmt::Return { span, .. } | Stmt::Break(span) | Stmt::Continue(span)) = stmt else {
            unreachable!("solo se crean las tres de arriba");
        };
        Some(Expr {
            kind: ExprKind::Block(Block {
                stmts: vec![stmt],
                tail: None,
                span,
            }),
            span,
        })
    }

    /// Uno o varios patrones separados por `|`.
    fn parse_pattern(&mut self, inside_enum_args: bool) -> Option<Pattern> {
        let first = self.parse_single_pattern(inside_enum_args)?;
        if !self.check(&TokenKind::Bar) {
            return Some(first);
        }
        let mut alts = vec![first];
        while self.eat(&TokenKind::Bar) {
            alts.push(self.parse_single_pattern(inside_enum_args)?);
        }
        Some(Pattern::Or(alts))
    }

    fn parse_single_pattern(&mut self, inside_enum_args: bool) -> Option<Pattern> {
        self.nested(|p| p.parse_pattern_inner(inside_enum_args))
    }

    fn parse_pattern_inner(&mut self, inside_enum_args: bool) -> Option<Pattern> {
        let tok = self.current().clone();
        match tok.kind {
            TokenKind::Underscore => {
                self.advance();
                Some(Pattern::Wildcard)
            }
            TokenKind::Int(v, _) => {
                self.advance();
                if v == i64::MIN {
                    self.diags.error("literal entero fuera de rango (64 bits)", tok.span);
                }
                Some(Pattern::Int(v))
            }
            TokenKind::Minus => {
                self.advance();
                if let TokenKind::Int(v, _) = self.current().kind {
                    self.advance();
                    Some(Pattern::Int(v.wrapping_neg()))
                } else {
                    self.diags
                        .error("se esperaba entero tras '-' en patrón", tok.span);
                    None
                }
            }
            TokenKind::Bool(b) => {
                self.advance();
                Some(Pattern::Bool(b))
            }
            TokenKind::Str(s) => {
                self.advance();
                Some(Pattern::Str(s))
            }
            TokenKind::Ident(mut first) => {
                self.advance();
                if self.eat(&TokenKind::Dot) {
                    let (member, _) = self.expect_ident("el enum del módulo")?;
                    first = format!("{}.{}", first, member);
                }
                let (enum_name, variant) = if self.eat(&TokenKind::ColonColon) {
                    let (v, _) = self.expect_ident("el nombre de la variante")?;
                    (Some(first), v)
                } else if inside_enum_args
                    && !self.check(&TokenKind::LParen)
                    && first != "None"
                {
                    return Some(Pattern::Bind(first));
                } else {
                    (None, first)
                };
                let mut subpats = Vec::new();
                if self.eat(&TokenKind::LParen) {
                    while !self.check(&TokenKind::RParen) && !self.is_eof() {
                        subpats.push(self.parse_pattern(true)?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect_token(&TokenKind::RParen, ")");
                }
                Some(Pattern::Enum {
                    enum_name,
                    variant,
                    subpats,
                })
            }
            _ => {
                let mut diag = Diagnostic::error("patrón inválido en 'match'", tok.span);
                if matches!(tok.kind, TokenKind::Eq | TokenKind::AssignOp(_)) {
                    diag.hint = Some("un brazo que cambia una variable va entre llaves: `=> { total = ... }`".into());
                }
                self.diags.push(diag);
                None
            }
        }
    }

    fn parse_if(&mut self) -> Option<Expr> {
        let start = self.advance().span; // if
        let cond = self.parse_expr_no_struct()?;
        let then_branch = self.parse_block()?;
        let mut end = then_branch.span;
        let else_branch = if self.eat(&TokenKind::KwElse) {
            if self.check(&TokenKind::KwIf) {
                let nested = self.nested(Self::parse_if)?;
                end = nested.span;
                Some(Box::new(nested))
            } else {
                let blk = self.parse_block()?;
                end = blk.span;
                Some(Box::new(Expr {
                    kind: ExprKind::Block(blk),
                    span: end,
                }))
            }
        } else {
            None
        };
        Some(Expr {
            kind: ExprKind::If {
                cond: Box::new(cond),
                then_branch,
                else_branch,
            },
            span: start.merge(end),
        })
    }
}

/// Posición al mirar hacia delante. `half` indica el segundo `>` de un `>>`.
#[derive(Clone, Copy)]
struct Look {
    pos: usize,
    half: bool,
}

impl Look {
    fn at(pos: usize) -> Self {
        Self { pos, half: false }
    }

    fn next(self) -> Self {
        Self::at(self.pos + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InfixKind {
    Pipe,
    Bin(BinaryOp),
}

impl InfixKind {
    fn to_binary_op(self) -> BinaryOp {
        match self {
            InfixKind::Bin(b) => b,
            InfixKind::Pipe => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    fn parse_ok(src: &str) -> Program {
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        let prog = parse(&toks, &mut diags);
        assert!(!diags.has_errors(), "errores inesperados: {:?}", diags.items());
        prog
    }

    #[test]
    fn parse_pipe_and_placeholder() {
        let prog = parse_ok("fn main() { x |> f |> g(10, _) }");
        let TopLevel::Func(f) = &prog.items[0] else {
            panic!("esperaba fn");
        };
        let tail = f.body.tail.as_ref().unwrap();
        match &tail.kind {
            ExprKind::Call { callee, args, .. } => {
                assert!(matches!(&callee.kind, ExprKind::Var(n) if n == "g"));
                assert_eq!(args.len(), 2);
                assert!(matches!(args[0].kind, ExprKind::Int(10, _)));
                assert!(matches!(&args[1].kind, ExprKind::Call { .. }));
            }
            other => panic!("inesperado: {:?}", other),
        }
    }

    #[test]
    fn parse_newline_does_not_continue_minus_or_call() {
        let prog = parse_ok("fn main() {\n let a = 1\n -2\n}");
        let TopLevel::Func(f) = &prog.items[0] else {
            panic!("esperaba fn");
        };
        assert_eq!(f.body.stmts.len(), 1);
        assert!(matches!(
            f.body.tail.as_ref().unwrap().kind,
            ExprKind::Unary(UnaryOp::Neg, _)
        ));
    }

    #[test]
    fn parse_struct_enum_match_and_lambda() {
        let prog = parse_ok(
            "struct S { x: int }\n\
             enum E { A, B(int) }\n\
             fn main() -> int {\n\
               let s = S { x: 1 }\n\
               let f = |a: int| -> int a + 1\n\
               match E::B(2) {\n\
                 E::A => 0,\n\
                 E::B(v) => f(v) + s.x,\n\
               }\n\
             }",
        );
        assert_eq!(prog.items.len(), 3);
    }

    #[test]
    fn parse_hints_for_frontend_mistakes() {
        let cases = [
            ("fn f() { let x = a && b }", "and"),
            ("fn f() { let g = |x: int| => x }", "|x|"),
            ("fn f() { let o = { a: 1 } }", "MiStruct"),
        ];
        for (src, expected_hint) in cases {
            let mut diags = Diagnostics::new();
            let toks = tokenize(src, &mut diags);
            let _ = parse(&toks, &mut diags);
            assert!(diags.has_errors(), "faltó error en: {src}");
            let has_hint = diags
                .items()
                .iter()
                .filter_map(|d| d.hint.as_deref())
                .any(|h| h.contains(expected_hint));
            assert!(has_hint, "faltó pista '{expected_hint}' en {src}: {:?}", diags.items());
        }
    }
}
