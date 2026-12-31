use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::ast::{Block, Expr, ExprKind, Param, Program, Stmt, TopLevel, TypeName};
use crate::diagnostic::{Diagnostic, Diagnostics, Severity};
use crate::dev_server::percent_decode;
use crate::fmt;
use crate::guide;
use crate::hints;
use crate::lexer::{self, TokenKind};
use crate::loader;
use crate::parser;
use crate::paths;
use crate::project;
use crate::security;
use crate::sema::{self, Intrinsic};
use crate::span::{display_names, SourceFile, Span};

/// Palabras y tipos del lenguaje, para el autocompletado.
const WORDS: &[&str] = &[
    "module", "import", "export", "pub", "fn", "struct", "enum", "json", "const", "let", "mut", "test", "if", "else",
    "match", "while", "for", "in", "break", "continue", "return", "and", "or", "not", "as", "assert", "panic", "true",
    "false", "Some", "None", "Ok", "Err", "int", "i64", "f32", "float", "bool", "str", "Option", "Result",
];

struct SymbolInfo {
    display_name: String,
    kind: u32, // LSP CompletionItemKind: 3=Function, 5=Field, 6=Variable, 13=Enum, 21=Constant, 22=Struct
    signature: String,
    span: Span,
    fields: Vec<(String, String)>,
}

/// Servidor LSP completo (JSON-RPC 2.0 sobre stdin/stdout) sin dependencias externas:
/// `publishDiagnostics`, `hover`, `definition`, `completion`, `codeAction` y `formatting`.
pub fn run_stdio_lsp() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    let mut docs: HashMap<String, String> = HashMap::new();

    while let Some(msg) = read_lsp_message(&mut reader) {
        let Some(root) = parse_json(&msg) else {
            continue;
        };
        let id = root.get_deep("id").and_then(JsonVal::raw_scalar);
        let method = root.str_deep("method").unwrap_or_default().to_string();

        if method == "exit" {
            break;
        }
        let handled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            dispatch_lsp_message(&method, &root, id.as_deref(), &mut docs, &mut writer);
        }));
        if handled.is_err()
            && let Some(req_id) = id {
                let resp = format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32603,\"message\":\"error interno en rtplus lsp\"}}}}",
                    req_id
                );
                write_lsp_message(&mut writer, &resp);
            }
    }
}

fn dispatch_lsp_message(
    method: &str,
    msg: &JsonVal,
    id: Option<&str>,
    docs: &mut HashMap<String, String>,
    writer: &mut impl Write,
) {
    match method {
        "initialize" => {
            if let Some(req_id) = id {
                let resp = format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"capabilities\":{{\"textDocumentSync\":1,\"hoverProvider\":true,\"definitionProvider\":true,\"documentFormattingProvider\":true,\"codeActionProvider\":{{\"codeActionKinds\":[\"quickfix\"]}},\"completionProvider\":{{\"triggerCharacters\":[\".\",\":\"]}}}}}}}}",
                    req_id
                );
                write_lsp_message(writer, &resp);
            }
        }
        "shutdown" => {
            if let Some(req_id) = id {
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":null}}", req_id);
                write_lsp_message(writer, &resp);
            }
        }
        "textDocument/didOpen" | "textDocument/didChange" => {
            if let Some(uri) = msg.str_deep("uri")
                && let Some(text) = msg.str_deep("text") {
                    let uri = uri.to_string();
                    let text = text.to_string();
                    let diags_json = compute_diagnostics_json(&uri, &text);
                    docs.insert(uri.clone(), text);
                    let notif = format!(
                        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/publishDiagnostics\",\"params\":{{\"uri\":{},\"diagnostics\":[{}]}}}}",
                        json_str(&uri),
                        diags_json
                    );
                    write_lsp_message(writer, &notif);
                }
        }
        "textDocument/hover" => {
            if let Some(req_id) = id {
                let result = handle_hover(msg, docs);
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                write_lsp_message(writer, &resp);
            }
        }
        "textDocument/definition" => {
            if let Some(req_id) = id {
                let result = handle_definition(msg, docs);
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                write_lsp_message(writer, &resp);
            }
        }
        "textDocument/completion" => {
            if let Some(req_id) = id {
                let result = handle_completion(msg, docs);
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                write_lsp_message(writer, &resp);
            }
        }
        "textDocument/codeAction" => {
            if let Some(req_id) = id {
                let result = handle_code_action(msg, docs);
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                write_lsp_message(writer, &resp);
            }
        }
        "textDocument/formatting" => {
            if let Some(req_id) = id {
                let result = handle_formatting(msg, docs);
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                write_lsp_message(writer, &resp);
            }
        }
        _ => {
            if let Some(req_id) = id {
                let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":null}}", req_id);
                write_lsp_message(writer, &resp);
            }
        }
    }
}

fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file://")?;
    Some(paths::from_url(&percent_decode(raw)?))
}

fn path_to_uri(path: &Path) -> String {
    paths::to_url(&paths::canonical(path).unwrap_or_else(|_| path.to_path_buf()))
}

fn analyze_doc(uri: &str, src: &str) -> (Program, Vec<SourceFile>, Diagnostics) {
    let uri = uri.to_string();
    let src = src.to_string();
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        analyze_doc_inner(&uri, &src)
    })) {
        Ok(res) => res,
        Err(_) => {
            let mut diags = Diagnostics::new();
            diags.error(
                crate::i18n::tr("error interno del compilador al analizar el documento", "internal compiler error while analyzing the document"),
                Span::default(),
            );
            (
                Program {
                    module_name: None,
                    items: Vec::new(),
                    module_aliases: std::collections::HashMap::new(),
                    std_files: std::collections::HashSet::new(),
                },
                Vec::new(),
                diags,
            )
        }
    }
}

fn analyze_doc_inner(uri: &str, src: &str) -> (Program, Vec<SourceFile>, Diagnostics) {
    crate::with_deep_stack(|| {
        let mut diags = Diagnostics::new();
        let path_opt = uri_to_path(uri);
        // Los importados llevan su ruta real: sin ella, los errores darían un rodeo por `../..`.
        let real = |p: &PathBuf| Some(paths::canonical(p.parent()?).ok()?.join(p.file_name()?));
        let name = path_opt
            .as_ref()
            .map(|p| real(p).unwrap_or_else(|| p.clone()).to_string_lossy().to_string())
            .unwrap_or_else(|| uri.to_string());
        let base_dir = path_opt
            .as_ref()
            .and_then(|p| p.parent())
            .filter(|p| !p.as_os_str().is_empty());
        let (prog, sources) = loader::load_program_from_str(&name, src, base_dir, &mut diags);
        if !diags.has_errors() {
            let (tmod, _) = sema::check_with_tests(&prog, true, &mut diags);
            match path_opt.as_deref().map_or_else(|| Ok(Default::default()), project::options_for) {
                Ok(options) => {
                    security::check_permissions(&tmod, &options, &mut diags);
                    crate::check_target(&tmod, &options, &mut diags);
                    if options.strict {
                        diags.make_strict();
                    }
                }
                // Sin las opciones, los permisos que falten no serían errores del programa.
                Err(e) => diags.error(e, Span::default()),
            }
        }
        (prog, sources, diags)
    })
}

/// Línea y columna de un byte de `src`, desde 0. LSP cuenta las columnas en unidades UTF-16.
fn position_at(src: &str, offset: usize) -> (u32, u32) {
    let before = src.get(..offset).unwrap_or(src);
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (before.matches('\n').count() as u32, before[line_start..].encode_utf16().count() as u32)
}

/// Caracteres que hay antes de la columna UTF-16 `utf16` de una línea.
fn char_index(line: &str, utf16: u32) -> usize {
    let mut units = 0;
    line.chars()
        .take_while(|c| {
            units += c.len_utf16() as u32;
            units <= utf16
        })
        .count()
}

fn range_json(src: &str, start: usize, end: usize) -> String {
    let (line, col) = position_at(src, start);
    let (end_line, end_col) = position_at(src, end.max(start));
    format!(
        "{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}",
        line, col, end_line, end_col
    )
}

/// `import` del documento que trae directamente el archivo `target`.
fn import_of(uri: &str, src: &str, target: &str) -> Option<Span> {
    let dir = uri_to_path(uri)?.parent()?.to_path_buf();
    let src_root = crate::project::project_root_from(&dir)
        .map(|r| crate::loader::project_src_root(&r));
    let target = paths::canonical(target).ok()?;
    file_imports(src)
        .into_iter()
        .find(|(path, _, _)| {
            let mut candidate = if let Some(rel) = path.strip_prefix("@/") {
                let Some(sr) = &src_root else { return false };
                sr.join(rel)
            } else {
                dir.join(path)
            };
            if candidate.extension().is_none() {
                candidate.set_extension("rt");
            }
            paths::canonical(candidate).is_ok_and(|p| p == target)
        })
        .map(|(_, _, span)| span)
}

/// Ruta, si lleva alias y sitio de cada `import` de un módulo.
fn file_imports(src: &str) -> Vec<(String, bool, Span)> {
    let mut diags = Diagnostics::new();
    let toks = lexer::tokenize(src, &mut diags);
    let prog = parser::parse(&toks, &mut diags);
    let imports = prog.items.into_iter().filter_map(|item| match item {
        TopLevel::ModImport { path, alias, span } => Some((path, alias.is_some(), span)),
        _ => None,
    });
    imports.collect()
}

fn compute_diagnostics_json(uri: &str, src: &str) -> String {
    let (_, sources, diags) = analyze_doc(uri, src);
    let names = display_names(&sources);
    diags
        .items()
        .iter()
        // Los avisos de un archivo importado salen al abrirlo; aquí no hay nada que cambiar.
        .filter(|d| d.span.file_id == 0 || d.severity == Severity::Error)
        .map(|d| {
            let file = d.span.file_id as usize;
            if file == 0 {
                return diagnostic_json(src, d.span, d, "");
            }
            let at = sources.get(file).and_then(|s| import_of(uri, src, &s.name)).unwrap_or_default();
            let name = names.get(file).map_or("<import>", String::as_str);
            diagnostic_json(src, at, d, &format!("{}:{}: ", name, d.span.line))
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn diagnostic_json(src: &str, span: Span, d: &Diagnostic, prefix: &str) -> String {
    let hint = d.hint.as_ref().map(|h| format!("\n{}: {}", crate::i18n::tr("nota", "note"), h)).unwrap_or_default();
    format!(
        "{{\"range\":{},\"severity\":{},\"source\":\"rtplus\",\"message\":{}}}",
        range_json(src, span.start, span.end),
        if d.severity == Severity::Error { 1 } else { 2 },
        json_str(&format!("{}{}{}", prefix, d.message, hint))
    )
}

/// Cambio que añade los `import` que falten de `modules`.
pub fn import_edit(src: &str, modules: &[&str]) -> Option<(usize, usize, String)> {
    let present = file_imports(src);
    let lines: Vec<String> = modules
        .iter()
        .filter(|m| !present.iter().any(|(path, has_alias, _)| path == *m && !has_alias))
        .map(|m| format!("import \"{}\"", m))
        .collect();
    if lines.is_empty() {
        return None;
    }
    let text = lines.join("\n");
    let (at, text) = match present.last() {
        Some((_, _, span)) => (line_end(src, span.start), format!("\n{}", text)),
        None => match lexer::tokenize(src, &mut Diagnostics::new()).first() {
            Some(t) if t.kind == TokenKind::KwModule => (line_end(src, t.span.start), format!("\n\n{}", text)),
            _ => (0, format!("{}\n\n", text)),
        },
    };
    Some((at, at, text))
}

/// Cambio que arregla un diagnóstico: título, y bytes que sustituye por su texto nuevo.
fn quick_fix(src: &str, d: &Diagnostic) -> Option<(String, Vec<(usize, usize, String)>)> {
    if let Some(fix) = &d.fix {
        let import = fix.import.and_then(|m| import_edit(src, &[m]));
        return Some((fix.title.clone(), fix.edits.iter().cloned().chain(import).collect()));
    }
    let hint = d.hint.as_deref()?;
    // Las dos ayudas de `hints` que dicen exactamente qué escribir.
    if let Some((_, rest)) = hint.split_once(crate::i18n::tr("añade `import \"", "add `import \"")) {
        let module = rest.split_once("\"`")?.0;
        return Some((crate::trf!("Añadir `import \"{}\"`", "Add `import \"{}\"`", module), vec![import_edit(src, &[module])?]));
    }
    let name = hint.strip_prefix(crate::i18n::tr("¿querías decir `", "did you mean `"))?.strip_suffix("`?")?;
    let wrong = src.get(d.span.start..d.span.end)?;
    // El subrayado puede abarcar más que el nombre equivocado.
    let exact = wrong.chars().all(lexer::is_ident_continue) && d.message.contains(&format!("'{}'", wrong));
    exact.then(|| (crate::trf!("Cambiar por `{}`", "Change to `{}`", name), vec![(d.span.start, d.span.end, name.to_string())]))
}

/// Byte donde acaba la línea que contiene `at`, sin su salto.
fn line_end(src: &str, at: usize) -> usize {
    let end = src[at..].find('\n').map_or(src.len(), |i| at + i);
    if src[..end].ends_with('\r') { end - 1 } else { end }
}

fn handle_code_action(msg: &JsonVal, docs: &HashMap<String, String>) -> String {
    let asked = || {
        let uri = msg.str_deep("uri")?;
        let src = docs.get(uri)?;
        let range = msg.get_deep("range")?;
        Some((uri, src, range.pos_deep("start")?, range.pos_deep("end")?))
    };
    let Some((uri, src, from, to)) = asked() else {
        return "[]".to_string();
    };
    let (_, _, diags) = analyze_doc(uri, src);
    let actions: Vec<String> = diags
        .items()
        .iter()
        .filter(|d| d.span.file_id == 0)
        .filter(|d| position_at(src, d.span.start) <= to && from <= position_at(src, d.span.end))
        .filter_map(|d| {
            let (title, edits) = quick_fix(src, d)?;
            let edits: Vec<String> = edits
                .iter()
                .map(|(start, end, text)| format!("{{\"range\":{},\"newText\":{}}}", range_json(src, *start, *end), json_str(text)))
                .collect();
            Some(format!(
                "{{\"title\":{},\"kind\":\"quickfix\",\"isPreferred\":true,\"diagnostics\":[{}],\"edit\":{{\"changes\":{{{}:[{}]}}}}}}",
                json_str(&title),
                diagnostic_json(src, d.span, d, ""),
                json_str(uri),
                edits.join(",")
            ))
        })
        .collect();
    format!("[{}]", actions.join(","))
}

fn format_type(ty: &TypeName) -> String {
    match ty {
        TypeName::I32 => "int".to_string(),
        TypeName::I64 => "i64".to_string(),
        TypeName::F32 => "f32".to_string(),
        TypeName::F64 => "float".to_string(),
        TypeName::Bool => "bool".to_string(),
        TypeName::Str => "str".to_string(),
        TypeName::Void => "void".to_string(),
        TypeName::Infer => "_".to_string(),
        TypeName::Named(n) => n.clone(),
        TypeName::Generic(n, args) => {
            let ps: Vec<String> = args.iter().map(format_type).collect();
            format!("{}<{}>", n, ps.join(", "))
        }
        TypeName::List(inner) => format!("[{}]", format_type(inner)),
        TypeName::Option(inner) => format!("Option<{}>", format_type(inner)),
        TypeName::Result(ok, err) => format!("Result<{}, {}>", format_type(ok), format_type(err)),
        TypeName::Tuple(elems) => {
            let ps: Vec<String> = elems.iter().map(format_type).collect();
            format!("({})", ps.join(", "))
        }
        TypeName::Fn { params, ret } => {
            let ps: Vec<String> = params.iter().map(format_type).collect();
            if matches!(ret.as_ref(), TypeName::Void) {
                format!("fn({})", ps.join(", "))
            } else {
                format!("fn({}) -> {}", ps.join(", "), format_type(ret))
            }
        }
    }
}

fn build_symbol_index(prog: &Program) -> HashMap<String, SymbolInfo> {
    let mut map = HashMap::new();
    for item in &prog.items {
        match item {
            TopLevel::Func(f) => {
                let ps: Vec<String> = f
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, format_type(&p.ty)))
                    .collect();
                let ret = if matches!(f.ret, TypeName::Void) {
                    String::new()
                } else {
                    format!(" -> {}", format_type(&f.ret))
                };
                let tparams = if f.type_params.is_empty() {
                    String::new()
                } else {
                    format!("<{}>", f.type_params.join(", "))
                };
                let disp = sema::source_name(&f.name);
                let sig = format!(
                    "{}fn {}{}({}){}",
                    if f.is_pub { "pub " } else { "" },
                    disp,
                    tparams,
                    ps.join(", "),
                    ret
                );
                map.insert(
                    f.name.clone(),
                    SymbolInfo {
                        display_name: disp.to_string(),
                        kind: 3,
                        signature: sig,
                        span: f.span,
                        fields: Vec::new(),
                    },
                );
            }
            TopLevel::Struct(s) => {
                let fields: Vec<(String, String)> = s
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), format_type(&f.ty)))
                    .collect();
                let fstr: Vec<String> = fields
                    .iter()
                    .map(|(n, t)| format!("{}: {}", n, t))
                    .collect();
                let disp = sema::source_name(&s.name);
                let sig = format!("struct {} {{ {} }}", disp, fstr.join(", "));
                map.insert(
                    s.name.clone(),
                    SymbolInfo {
                        display_name: disp.to_string(),
                        kind: 22,
                        signature: sig,
                        span: s.span,
                        fields,
                    },
                );
            }
            TopLevel::Enum(e) => {
                let vs: Vec<String> = e.variants.iter().map(|v| v.name.clone()).collect();
                let disp = sema::source_name(&e.name);
                let sig = format!("enum {} {{ {} }}", disp, vs.join(", "));
                map.insert(
                    e.name.clone(),
                    SymbolInfo {
                        display_name: disp.to_string(),
                        kind: 13,
                        signature: sig,
                        span: e.span,
                        fields: Vec::new(),
                    },
                );
            }
            TopLevel::Global(g) => {
                let kw = if g.mutable { "mut" } else { "const" };
                let ty = format_type(&g.ty);
                let disp = sema::source_name(&g.name);
                let sig = format!("{} {}: {}", kw, disp, ty);
                map.insert(
                    g.name.clone(),
                    SymbolInfo {
                        display_name: disp.to_string(),
                        kind: 21,
                        signature: sig,
                        span: g.span,
                        fields: Vec::new(),
                    },
                );
            }
            TopLevel::Import(imp) => {
                let ps: Vec<String> = imp.params.iter().map(|p| format_type(&p.ty)).collect();
                let ret = if matches!(imp.ret, TypeName::Void) {
                    String::new()
                } else {
                    format!(" -> {}", format_type(&imp.ret))
                };
                let sig = format!("import {}.{}({}){}", imp.module, imp.field, ps.join(", "), ret);
                map.insert(
                    imp.local_name.clone(),
                    SymbolInfo {
                        display_name: imp.local_name.clone(),
                        kind: 3,
                        signature: sig,
                        span: imp.span,
                        fields: Vec::new(),
                    },
                );
            }
            _ => {}
        }
    }
    map
}

/// Lo que se puede nombrar en una función, visto desde el byte `at` del documento.
struct Locals {
    at: usize,
    found: HashMap<String, SymbolInfo>,
    /// Variables de los `for` y parámetros de las funciones anónimas que rodean a `at`, de fuera
    /// adentro. Fuera de ahí no existen, y dentro tapan a otras del mismo nombre.
    around: Vec<SymbolInfo>,
}

fn local_symbol(name: &str, word: &str, ty: Option<String>, span: Span) -> SymbolInfo {
    let shown = ty.as_ref().map(|t| format!(": {}", t)).unwrap_or_default();
    SymbolInfo {
        display_name: name.to_string(),
        kind: 6,
        signature: format!("{} {}{}", word, name, shown),
        span,
        fields: ty.map(|t| ("__type".to_string(), t)).into_iter().collect(),
    }
}

fn param_symbol(p: &Param) -> SymbolInfo {
    let ty = (p.ty != TypeName::Infer).then(|| format_type(&p.ty));
    local_symbol(&p.name, "param", ty, p.span)
}

impl Locals {
    fn covers(&self, span: Span) -> bool {
        span.start <= self.at && self.at <= span.end
    }

    fn block(&mut self, block: &Block) {
        for s in &block.stmts {
            match s {
                Stmt::Let { name, mutable, ty, init, span } => {
                    let word = if *mutable { "let mut" } else { "let" };
                    let symbol = local_symbol(name, word, ty.as_ref().map(format_type), *span);
                    self.found.insert(name.clone(), symbol);
                    self.expr(init);
                }
                Stmt::LetTuple { names, init, span } => {
                    for name in names {
                        self.found.insert(name.clone(), local_symbol(name, "let", None, *span));
                    }
                    self.expr(init);
                }
                Stmt::While { cond, body, .. } => {
                    self.expr(cond);
                    self.block(body);
                }
                Stmt::For { var, iter, end, body, span } => {
                    self.expr(iter);
                    if let Some(end) = end {
                        self.expr(end);
                    }
                    if self.covers(*span) {
                        let ty = end.is_some().then(|| "int".to_string());
                        self.around.push(local_symbol(var, "for", ty, *span));
                    }
                    self.block(body);
                }
                Stmt::Expr(e) | Stmt::Return { value: Some(e), .. } => self.expr(e),
                Stmt::Assign { value, .. } => self.expr(value),
                _ => {}
            }
        }
        if let Some(tail) = &block.tail {
            self.expr(tail);
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Lambda { params, body, .. } => {
                if self.covers(e.span) {
                    self.around.extend(params.iter().map(param_symbol));
                    self.expr(body);
                }
            }
            ExprKind::Block(b) => self.block(b),
            ExprKind::If { cond, then_branch, else_branch } => {
                self.expr(cond);
                self.block(then_branch);
                if let Some(e) = else_branch {
                    self.expr(e);
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                for arm in arms {
                    if let Some(guard) = &arm.guard {
                        self.expr(guard);
                    }
                    self.expr(&arm.body);
                }
            }
            ExprKind::Call { callee, args, .. } => {
                self.expr(callee);
                self.all(args);
            }
            ExprKind::StructLit { spread, fields, .. } => {
                if let Some(e) = spread {
                    self.expr(e);
                }
                for (_, e) in fields {
                    self.expr(e);
                }
            }
            ExprKind::StrInterp(es) | ExprKind::TupleLit(es) | ExprKind::ListLit(es) => self.all(es),
            ExprKind::EnumLit { args, .. } => self.all(args),
            ExprKind::Binary(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Index { target, index } => {
                self.expr(target);
                self.expr(index);
            }
            ExprKind::Assert { cond, msg } => {
                self.expr(cond);
                self.expr(msg);
            }
            ExprKind::Unary(_, e)
            | ExprKind::Cast(e, _)
            | ExprKind::FieldAccess { target: e, .. }
            | ExprKind::TupleIndex { target: e, .. }
            | ExprKind::Panic { msg: e } => self.expr(e),
            ExprKind::Int(..)
            | ExprKind::Float(..)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::Var(_)
            | ExprKind::Placeholder => {}
        }
    }

    fn all(&mut self, es: &[Expr]) {
        for e in es {
            self.expr(e);
        }
    }
}

/// Lo que se puede nombrar en la línea y columna UTF-16 `line_0` y `char_0` de `src`.
fn find_enclosing_locals(prog: &Program, src: &str, line_0: u32, char_0: u32) -> HashMap<String, SymbolInfo> {
    let line_start: usize = src.split_inclusive('\n').take(line_0 as usize).map(str::len).sum();
    let line = src[line_start..].lines().next().unwrap_or("");
    let column: usize = line.chars().take(char_index(line, char_0)).map(char::len_utf8).sum();
    // La última que empieza antes: vale también para una a medio escribir.
    let around = prog.items.iter().rev().find_map(|item| {
        let (params, body, span) = match item {
            TopLevel::Func(f) => (f.params.as_slice(), &f.body, f.span),
            TopLevel::Test(t) => (&[][..], &t.body, t.span),
            _ => return None,
        };
        (span.file_id == 0 && span.line <= line_0 + 1).then_some((params, body))
    });
    let Some((params, body)) = around else {
        return HashMap::new();
    };
    let found = params.iter().map(|p| (p.name.clone(), param_symbol(p))).collect();
    let mut locals = Locals { at: line_start + column, found, around: Vec::new() };
    locals.block(body);
    let Locals { mut found, around, .. } = locals;
    found.extend(around.into_iter().map(|s| (s.display_name.clone(), s)));
    found
}

fn word_at_position(src: &str, line_0: u32, char_0: u32) -> Option<(Option<String>, String)> {
    let line_str = src.lines().nth(line_0 as usize)?;
    let chars: Vec<char> = line_str.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let mut idx = char_index(line_str, char_0).min(chars.len().saturating_sub(1));
    let is_ident = |c: char| lexer::is_ident_continue(c);
    if !is_ident(chars[idx]) && idx > 0 && is_ident(chars[idx - 1]) {
        idx -= 1;
    }
    if !is_ident(chars[idx]) {
        return None;
    }
    let mut start = idx;
    while start > 0 && is_ident(chars[start - 1]) {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < chars.len() && is_ident(chars[end]) {
        end += 1;
    }
    let word: String = chars[start..end].iter().collect();

    let prefix = if start >= 2 && chars[start - 1] == '.' {
        let mut pstart = start - 1;
        while pstart > 0 && is_ident(chars[pstart - 1]) {
            pstart -= 1;
        }
        if pstart < start - 1 {
            Some(chars[pstart..start - 1].iter().collect())
        } else {
            None
        }
    } else {
        None
    };

    Some((prefix, word))
}

/// Alias de `import` del documento abierto, que siempre se carga primero (`file_id` 0).
fn doc_aliases(prog: &Program) -> Option<&HashMap<String, HashMap<String, (bool, String)>>> {
    prog.module_aliases.get(&0)
}

fn resolve_symbol<'a>(
    prog: &'a Program,
    index: &'a HashMap<String, SymbolInfo>,
    locals: &'a HashMap<String, SymbolInfo>,
    prefix: Option<&str>,
    word: &str,
) -> Option<&'a SymbolInfo> {
    if let Some(alias) = prefix
        && let Some(mod_syms) = doc_aliases(prog).and_then(|m| m.get(alias)) {
            if let Some((is_pub, mangled)) = mod_syms.get(word)
                && *is_pub {
                    return index.get(mangled);
                }
            return None;
        }
    if let Some(loc) = locals.get(word) {
        return Some(loc);
    }
    index
        .values()
        .find(|s| s.span.file_id == 0 && s.display_name == word)
        .or_else(|| index.get(word))
}

fn is_std(sources: &[SourceFile], span: Span) -> bool {
    sources.get(span.file_id as usize).is_some_and(|s| s.name.starts_with("std/"))
}

fn alias_html(syms: &HashMap<String, (bool, String)>) -> Option<bool> {
    if syms.values().any(|(_, m)| m.contains("std_html_poner")) {
        Some(true)
    } else if syms.values().any(|(_, m)| m.contains("std_tag_crear")) {
        Some(false)
    } else {
        None
    }
}

fn hover_html(prog: &Program, alias: &str, word: &str) -> Option<(String, Option<String>)> {
    let syms = doc_aliases(prog)?.get(alias)?;
    match alias_html(syms)? {
        false if crate::html::nombres_tag().iter().any(|n| n == word) => {
            Some((crate::html::firma_tag(word), None))
        }
        true if crate::html::nombres_html().iter().any(|n| n == word) => {
            let els = crate::html::elementos_de_attr(word);
            let extra = if els.is_empty() {
                None
            } else {
                Some(els.join(", "))
            };
            Some((crate::html::firma_html(word), extra))
        }
        _ => None,
    }
}

fn offset_at(src: &str, line: u32, ch: u32) -> usize {
    let mut off = 0;
    for (i, l) in src.lines().enumerate() {
        if i == line as usize {
            return off + char_index(l, ch);
        }
        off += l.len() + 1;
    }
    src.len()
}

fn alias_tag(prog: &Program) -> Option<String> {
    let als = doc_aliases(prog)?;
    als.iter().find(|(_, s)| alias_html(s) == Some(false)).map(|(a, _)| a.clone())
}

fn alias_de_html(prog: &Program) -> Option<String> {
    let als = doc_aliases(prog)?;
    als.iter().find(|(_, s)| alias_html(s) == Some(true)).map(|(a, _)| a.clone())
}

fn elemento_de_cadena(src: &str, line: u32, ch: u32, prog: &Program) -> Option<String> {
    let tag = alias_tag(prog)?;
    let before = &src[..offset_at(src, line, ch)];
    let pat = format!("{tag}.");
    let mut last = None;
    let mut rest = before;
    while let Some(i) = rest.find(&pat) {
        let after = &rest[i + pat.len()..];
        let name: String = after.chars().take_while(|c| lexer::is_ident_continue(*c)).collect();
        if crate::html::elemento(&name).is_some() {
            last = Some(name);
        }
        rest = &rest[i + pat.len()..];
    }
    last
}

fn completar_valores(src: &str, line: u32, ch: u32, prog: &Program) -> Option<String> {
    let html = alias_de_html(prog)?;
    let before = &src[..offset_at(src, line, ch)];
    let q = before.rfind('"')?;
    if before[q + 1..].contains('"') {
        return None;
    }
    let pat = format!("{html}.");
    let call = before[..q].rfind(&pat)?;
    let after = &before[call + pat.len()..q];
    let name = after.split('(').next()?.trim();
    if name.is_empty() || !name.chars().all(lexer::is_ident_continue) {
        return None;
    }
    let el = elemento_de_cadena(src, line, ch, prog);
    let vals = crate::html::valores_attr(name, el.as_deref())?;
    let items: Vec<String> = vals
        .iter()
        .map(|v| format!("{{\"label\":{},\"kind\":12}}", json_str(v)))
        .collect();
    Some(format!("[{}]", items.join(",")))
}

fn handle_hover(msg: &JsonVal, docs: &HashMap<String, String>) -> String {
    let Some(uri) = msg.str_deep("uri") else {
        return "null".to_string();
    };
    let Some(src) = docs.get(uri) else {
        return "null".to_string();
    };
    let Some((line, ch)) = msg.pos_deep("position") else {
        return "null".to_string();
    };
    let Some((prefix, word)) = word_at_position(src, line, ch) else {
        return "null".to_string();
    };
    let (prog, sources, _) = analyze_doc(uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, src, line, ch);
    let html_hover = prefix.as_deref().and_then(|alias| hover_html(&prog, alias, &word));
    let owned;
    let (code, about) = if let Some((sig, extra)) = html_hover {
        owned = sig;
        (owned.as_str(), extra)
    } else {
        match resolve_symbol(&prog, &index, &locals, prefix.as_deref(), &word) {
            Some(sym) => (sym.signature.as_str(), is_std(&sources, sym.span).then(|| guide::about(&word)).flatten()),
            None if prefix.is_none() && Intrinsic::NAMES.contains(&word.as_str()) => match guide::about(&word) {
                Some(about) => (word.as_str(), Some(about)),
                None => return "null".to_string(),
            },
            None => return "null".to_string(),
        }
    };
    let mut md = format!("```rt\n{}\n```", code);
    if let Some(about) = about {
        md.push_str(&format!("\n{}", about));
    }
    format!(
        "{{\"contents\":{{\"kind\":\"markdown\",\"value\":{}}}}}",
        json_str(&md)
    )
}

fn handle_definition(msg: &JsonVal, docs: &HashMap<String, String>) -> String {
    let Some(uri) = msg.str_deep("uri") else {
        return "null".to_string();
    };
    let Some(src) = docs.get(uri) else {
        return "null".to_string();
    };
    let Some((line, ch)) = msg.pos_deep("position") else {
        return "null".to_string();
    };
    let Some((prefix, word)) = word_at_position(src, line, ch) else {
        return "null".to_string();
    };
    let (prog, sources, _) = analyze_doc(uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, src, line, ch);
    let Some(sym) = resolve_symbol(&prog, &index, &locals, prefix.as_deref(), &word) else {
        return "null".to_string();
    };
    // Los módulos `std/*` van dentro del compilador: no hay archivo que abrir.
    if sym.span.line == 0 || is_std(&sources, sym.span) {
        return "null".to_string();
    }
    let (target_uri, text) = match sources.get(sym.span.file_id as usize) {
        Some(sf) if sym.span.file_id != 0 => (path_to_uri(Path::new(&sf.name)), &sf.src),
        _ => (uri.to_string(), src),
    };
    format!(
        "{{\"uri\":{},\"range\":{}}}",
        json_str(&target_uri),
        range_json(text, sym.span.start, sym.span.end)
    )
}

fn handle_completion(msg: &JsonVal, docs: &HashMap<String, String>) -> String {
    let Some(uri) = msg.str_deep("uri") else {
        return "[]".to_string();
    };
    let Some(src) = docs.get(uri) else {
        return "[]".to_string();
    };
    let Some((line, ch)) = msg.pos_deep("position") else {
        return "[]".to_string();
    };
    let (prog, sources, _) = analyze_doc(uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, src, line, ch);
    let offered = |sym: &SymbolInfo| {
        !is_std(&sources, sym.span)
            || hints::std_items().iter().any(|i| i.name == sym.display_name && hints::is_offered(i))
    };

    let line_str = src.lines().nth(line as usize).unwrap_or("");
    let prefix_text: String = line_str.chars().take(char_index(line_str, ch)).collect();

    let mut items: Vec<String> = Vec::new();

    if let Some(vals) = completar_valores(src, line, ch, &prog) {
        return vals;
    }

    // Con el nombre a medio escribir, `html.hr`, se ofrece lo mismo que justo detrás del punto.
    let to_dot = prefix_text.trim_end_matches(lexer::is_ident_continue);
    if let Some(before_dot) = to_dot.strip_suffix('.') {
        let ident: String = before_dot
            .chars()
            .rev()
            .take_while(|c| lexer::is_ident_continue(*c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        if let Some(mod_syms) = doc_aliases(&prog).and_then(|m| m.get(&ident)) {
            if alias_html(mod_syms) == Some(false) {
                for n in crate::html::nombres_tag() {
                    items.push(format!(
                        "{{\"label\":{},\"kind\":3,\"detail\":{}}}",
                        json_str(&n),
                        json_str(&crate::html::firma_tag(&n))
                    ));
                }
                return format!("[{}]", items.join(","));
            }
            if alias_html(mod_syms) == Some(true) {
                let dot = ch - prefix_text[to_dot.len()..].encode_utf16().count() as u32;
                let primero = elemento_de_cadena(src, line, dot, &prog);
                let mut names = crate::html::nombres_html();
                let propios = primero.as_deref().map(crate::html::attrs_de).unwrap_or_default();
                let lugar = |n: &String| propios.iter().position(|p| p == n).unwrap_or(999);
                names.sort_by_key(|n| (lugar(n), n.clone()));
                // Los editores ordenan por `sortText`, no por el orden de la lista.
                for n in names {
                    items.push(format!(
                        "{{\"label\":{},\"kind\":3,\"sortText\":{},\"detail\":{}}}",
                        json_str(&n),
                        json_str(&format!("{:03}{n}", lugar(&n))),
                        json_str(&crate::html::firma_html(&n))
                    ));
                }
                return format!("[{}]", items.join(","));
            }
            let mut names: Vec<_> = mod_syms
                .iter()
                .filter(|(_, (is_pub, _))| *is_pub)
                .collect();
            names.sort_by(|a, b| a.0.cmp(b.0));
            for (orig, (_, mangled)) in names {
                if let Some(sym) = index.get(mangled).filter(|s| offered(s)) {
                    items.push(format!(
                        "{{\"label\":{},\"kind\":{},\"detail\":{}}}",
                        json_str(orig),
                        sym.kind,
                        json_str(&sym.signature)
                    ));
                }
            }
            return format!("[{}]", items.join(","));
        }

        if let Some(loc) = locals.get(&ident).or_else(|| index.get(&ident))
            && let Some((_, ty_name)) = loc.fields.iter().find(|(k, _)| k == "__type")
                && let Some(st) = index.get(ty_name) {
                    for (fn_name, fty) in &st.fields {
                        items.push(format!(
                            "{{\"label\":{},\"kind\":5,\"detail\":{}}}",
                            json_str(fn_name),
                            json_str(fty)
                        ));
                    }
                    return format!("[{}]", items.join(","));
                }
    }

    for word in WORDS {
        items.push(format!("{{\"label\":{},\"kind\":14}}", json_str(word)));
    }
    for name in Intrinsic::NAMES.iter().filter(|n| !index.contains_key(**n)) {
        items.push(format!("{{\"label\":{},\"kind\":3}}", json_str(name)));
    }
    for alias in doc_aliases(&prog).into_iter().flat_map(|m| m.keys()) {
        items.push(format!("{{\"label\":{},\"kind\":9}}", json_str(alias)));
    }
    for (name, sym) in &index {
        // Un nombre cambiado es de un módulo que solo se importa con alias: se escribe `alias.nombre`.
        if (sym.span.file_id == 0 || *name == sym.display_name) && offered(sym) {
            items.push(format!(
                "{{\"label\":{},\"kind\":{},\"detail\":{}}}",
                json_str(&sym.display_name),
                sym.kind,
                json_str(&sym.signature)
            ));
        }
    }
    for loc in locals.values() {
        items.push(format!(
            "{{\"label\":{},\"kind\":{},\"detail\":{}}}",
            json_str(&loc.display_name),
            loc.kind,
            json_str(&loc.signature)
        ));
    }

    format!("[{}]", items.join(","))
}

fn handle_formatting(msg: &JsonVal, docs: &HashMap<String, String>) -> String {
    let Some(uri) = msg.str_deep("uri") else {
        return "[]".to_string();
    };
    let Some(src) = docs.get(uri) else {
        return "[]".to_string();
    };
    let mut diags = Diagnostics::new();
    let toks = lexer::tokenize(src, &mut diags);
    parser::parse(&toks, &mut diags);
    if diags.has_errors() {
        return "[]".to_string();
    }
    let Ok(formatted) = fmt::format(src) else {
        return "[]".to_string();
    };
    let end_line = src.lines().count() as u32 + 1;
    format!(
        "[{{\"range\":{{\"start\":{{\"line\":0,\"character\":0}},\"end\":{{\"line\":{},\"character\":0}}}},\"newText\":{}}}]",
        end_line,
        json_str(&formatted)
    )
}

enum JsonVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(Vec<(String, JsonVal)>),
}

impl JsonVal {
    fn get(&self, key: &str) -> Option<&JsonVal> {
        match self {
            JsonVal::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn get_deep(&self, key: &str) -> Option<&JsonVal> {
        match self {
            JsonVal::Obj(entries) => {
                if let Some((_, v)) = entries.iter().find(|(k, _)| k == key) {
                    return Some(v);
                }
                entries.iter().find_map(|(_, v)| v.get_deep(key))
            }
            JsonVal::Arr(items) => items.iter().find_map(|v| v.get_deep(key)),
            _ => None,
        }
    }

    fn str_deep(&self, key: &str) -> Option<&str> {
        match self.get_deep(key)? {
            JsonVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn u32(&self) -> Option<u32> {
        match self {
            JsonVal::Num(n) => n.parse::<u32>().ok(),
            _ => None,
        }
    }

    fn pos_deep(&self, key: &str) -> Option<(u32, u32)> {
        let obj = self.get_deep(key)?;
        Some((obj.get("line")?.u32()?, obj.get("character")?.u32()?))
    }

    fn raw_scalar(&self) -> Option<String> {
        match self {
            JsonVal::Str(s) => Some(json_str(s)),
            JsonVal::Num(n) => Some(n.clone()),
            JsonVal::Bool(true) => Some("true".to_string()),
            JsonVal::Bool(false) => Some("false".to_string()),
            JsonVal::Null => Some("null".to_string()),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_val(&mut self) -> Option<JsonVal> {
        const MAX_JSON_DEPTH: usize = 128;
        if self.depth >= MAX_JSON_DEPTH {
            return None;
        }
        self.skip_ws();
        let b = *self.bytes.get(self.pos)?;
        match b {
            b'"' => self.parse_str().map(JsonVal::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' if self.bytes[self.pos..].starts_with(b"true") => {
                self.pos += 4;
                Some(JsonVal::Bool(true))
            }
            b'f' if self.bytes[self.pos..].starts_with(b"false") => {
                self.pos += 5;
                Some(JsonVal::Bool(false))
            }
            b'n' if self.bytes[self.pos..].starts_with(b"null") => {
                self.pos += 4;
                Some(JsonVal::Null)
            }
            b'-' | b'0'..=b'9' => {
                let start = self.pos;
                if self.bytes[self.pos] == b'-' {
                    self.pos += 1;
                }
                while self.pos < self.bytes.len()
                    && matches!(self.bytes[self.pos], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    self.pos += 1;
                }
                std::str::from_utf8(&self.bytes[start..self.pos])
                    .ok()
                    .map(|s| JsonVal::Num(s.to_string()))
            }
            _ => None,
        }
    }

    fn parse_str(&mut self) -> Option<String> {
        if *self.bytes.get(self.pos)? != b'"' {
            return None;
        }
        self.pos += 1;
        let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
        let mut out = String::new();
        let mut chars = rest.char_indices();
        while let Some((idx, c)) = chars.next() {
            if c == '"' {
                self.pos += idx + 1;
                return Some(out);
            }
            if c == '\\' {
                let (_, esc) = chars.next()?;
                match esc {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let first = read_hex_u16(&mut chars)?;
                        let mut units = vec![first];
                        if (0xD800..0xDC00).contains(&first) {
                            let mut ahead = chars.clone();
                            if ahead.next().map(|x| x.1) == Some('\\') && ahead.next().map(|x| x.1) == Some('u') {
                                chars.next();
                                chars.next();
                                units.push(read_hex_u16(&mut chars)?);
                            }
                        }
                        out.push_str(&String::from_utf16_lossy(&units));
                    }
                    other => out.push(other),
                }
            } else {
                out.push(c);
            }
        }
        None
    }

    fn parse_arr(&mut self) -> Option<JsonVal> {
        self.pos += 1; // '['
        self.depth += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            self.depth -= 1;
            return Some(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_val()?);
            self.skip_ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Some(JsonVal::Arr(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_obj(&mut self) -> Option<JsonVal> {
        self.pos += 1; // '{'
        self.depth += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Some(JsonVal::Obj(entries));
        }
        loop {
            self.skip_ws();
            let k = self.parse_str()?;
            self.skip_ws();
            if *self.bytes.get(self.pos)? != b':' {
                return None;
            }
            self.pos += 1;
            let v = self.parse_val()?;
            entries.push((k, v));
            self.skip_ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Some(JsonVal::Obj(entries));
                }
                _ => return None,
            }
        }
    }
}

fn read_hex_u16(chars: &mut std::str::CharIndices<'_>) -> Option<u16> {
    let mut hex = String::with_capacity(4);
    for _ in 0..4 {
        hex.push(chars.next()?.1);
    }
    u16::from_str_radix(&hex, 16).ok()
}

fn parse_json(input: &str) -> Option<JsonVal> {
    let mut p = JsonParser { bytes: input.as_bytes(), pos: 0, depth: 0 };
    p.parse_val()
}

fn read_lsp_message(reader: &mut impl BufRead) -> Option<String> {
    let mut content_len = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_len = rest.trim().parse().unwrap_or(0);
        }
    }
    const MAX_LSP_BYTES: usize = 32 * 1024 * 1024;
    if content_len == 0 || content_len > MAX_LSP_BYTES {
        return None;
    }
    let mut buf = vec![0u8; content_len];
    reader.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn write_lsp_message(writer: &mut impl Write, body: &str) {
    let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = writer.write_all(msg.as_bytes());
    let _ = writer.flush();
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn completar(src: &str, line: u32, ch: u32) -> String {
        let uri = "file:///t.rt";
        let mut docs = HashMap::new();
        docs.insert(uri.to_string(), src.to_string());
        let msg = parse_json(&format!(
            "{{\"params\":{{\"textDocument\":{{\"uri\":\"{uri}\"}},\"position\":{{\"line\":{line},\"character\":{ch}}}}}}}"
        ))
        .unwrap();
        handle_completion(&msg, &docs)
    }

    #[test]
    fn completa_toda_la_tabla_tras_el_alias() {
        let src = "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nfn f() -> VNode {\n    tag.div()\n}\n";
        let line = src.lines().nth(4).unwrap();
        let ch = line.find("tag.").unwrap() as u32 + 4;
        let out = completar(src, 4, ch);
        assert!(out.contains("\"label\":\"div\""), "{out}");
        assert!(out.contains("\"label\":\"table\""), "{out}");
        let src = "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nfn f() -> VNode {\n    html.href(_, \"/\")\n}\n";
        let line = src.lines().nth(4).unwrap();
        let ch = line.find("html.").unwrap() as u32 + 5;
        let out = completar(src, 4, ch);
        assert!(out.contains("\"label\":\"href\""), "{out}");
        assert!(out.contains("\"label\":\"colspan\""), "{out}");
        let src = "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nfn f() -> VNode {\n    tag.input() |> html.href(_, \"/\")\n}\n";
        let line = src.lines().nth(4).unwrap();
        let ch = line.find("html.").unwrap() as u32 + 5;
        let out = completar(src, 4, ch);
        let href = out.find("\"label\":\"href\"");
        let typ = out.find("\"label\":\"type\"");
        assert!(typ.is_some() && (href.is_none() || typ < href), "{out}");
        assert!(out.contains("\"label\":\"accept\",\"kind\":3,\"sortText\":\"000accept\""), "{out}");
        // A medio escribir se ofrece lo mismo.
        assert_eq!(completar(src, 4, ch + 2), out);
        let src = "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nfn f() -> VNode {\n    tag.input() |> html.type(_, \"email\")\n}\n";
        let line = src.lines().nth(4).unwrap();
        let ch = line.find("\"email\"").unwrap() as u32 + 1;
        let out = completar(src, 4, ch);
        assert!(out.contains("\"label\":\"email\""), "{out}");
    }

    #[test]
    fn json_parser_ignores_keys_inside_string_values() {
        let msg = r#"{"jsonrpc":"2.0","id":7,"method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///real.rt"},"contentChanges":[{"text":"\"uri\": \"file:///falso.rt\", \"line\": 99"}]}}"#;
        let val = parse_json(msg).unwrap();
        assert_eq!(val.get_deep("id").and_then(JsonVal::raw_scalar).as_deref(), Some("7"));
        assert_eq!(val.str_deep("uri"), Some("file:///real.rt"));
        assert_eq!(val.str_deep("method"), Some("textDocument/didChange"));
        assert!(val.pos_deep("position").is_none());
    }
}


