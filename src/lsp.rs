use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::ast::{Block, ExprKind, FuncDecl, Program, Stmt, TopLevel, TypeName};
use crate::diagnostic::{Diagnostics, Severity};
use crate::dev_server::percent_decode;
use crate::fmt;
use crate::lexer;
use crate::loader;
use crate::parser;
use crate::project;
use crate::security;
use crate::sema;
use crate::span::{SourceFile, Span};

struct SymbolInfo {
    display_name: String,
    kind: u32, // LSP CompletionItemKind: 3=Function, 5=Field, 6=Variable, 13=Enum, 21=Constant, 22=Struct
    signature: String,
    span: Span,
    fields: Vec<(String, String)>,
}

/// Servidor LSP completo (JSON-RPC 2.0 sobre stdin/stdout) sin dependencias externas:
/// `publishDiagnostics`, `hover`, `definition`, `completion` y `formatting`.
pub fn run_stdio_lsp() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    let mut docs: HashMap<String, String> = HashMap::new();

    while let Some(msg) = read_lsp_message(&mut reader) {
        let id = extract_json_field(&msg, "id");
        let method = extract_json_string(&msg, "method").unwrap_or_default();

        match method.as_str() {
            "initialize" => {
                if let Some(req_id) = id {
                    let resp = format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"capabilities\":{{\"textDocumentSync\":1,\"hoverProvider\":true,\"definitionProvider\":true,\"documentFormattingProvider\":true,\"completionProvider\":{{\"triggerCharacters\":[\".\",\":\"]}}}}}}}}",
                        req_id
                    );
                    write_lsp_message(&mut writer, &resp);
                }
            }
            "shutdown" => {
                if let Some(req_id) = id {
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":null}}", req_id);
                    write_lsp_message(&mut writer, &resp);
                }
            }
            "exit" => break,
            "textDocument/didOpen" | "textDocument/didChange" => {
                if let Some(uri) = extract_json_string(&msg, "uri") {
                    if let Some(text) = extract_json_string(&msg, "text") {
                        let diags_json = compute_diagnostics_json(&uri, &text);
                        docs.insert(uri.clone(), text);
                        let notif = format!(
                            "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/publishDiagnostics\",\"params\":{{\"uri\":{},\"diagnostics\":[{}]}}}}",
                            json_str(&uri),
                            diags_json
                        );
                        write_lsp_message(&mut writer, &notif);
                    }
                }
            }
            "textDocument/hover" => {
                if let Some(req_id) = id {
                    let result = handle_hover(&msg, &docs);
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                    write_lsp_message(&mut writer, &resp);
                }
            }
            "textDocument/definition" => {
                if let Some(req_id) = id {
                    let result = handle_definition(&msg, &docs);
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                    write_lsp_message(&mut writer, &resp);
                }
            }
            "textDocument/completion" => {
                if let Some(req_id) = id {
                    let result = handle_completion(&msg, &docs);
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                    write_lsp_message(&mut writer, &resp);
                }
            }
            "textDocument/formatting" => {
                if let Some(req_id) = id {
                    let result = handle_formatting(&msg, &docs);
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", req_id, result);
                    write_lsp_message(&mut writer, &resp);
                }
            }
            _ => {
                if let Some(req_id) = id {
                    let resp = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":null}}", req_id);
                    write_lsp_message(&mut writer, &resp);
                }
            }
        }
    }
}

fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file://")?;
    Some(PathBuf::from(percent_decode(raw)?))
}

fn path_to_uri(path: &Path) -> String {
    let canon = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut uri = String::from("file://");
    for b in canon.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            uri.push(b as char);
        } else {
            uri.push_str(&format!("%{:02X}", b));
        }
    }
    uri
}

fn analyze_doc(uri: &str, src: &str) -> (Program, Vec<SourceFile>, Diagnostics) {
    let mut diags = Diagnostics::new();
    let path_opt = uri_to_path(uri);
    let name = path_opt
        .as_ref()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| uri.to_string());
    let base_dir = path_opt
        .as_ref()
        .and_then(|p| p.parent())
        .filter(|p| !p.as_os_str().is_empty());
    let (prog, sources) = loader::load_program_from_str(&name, src, base_dir, &mut diags);
    if !diags.has_errors() {
        let (tmod, _) = sema::check_with_tests(&prog, true, &mut diags);
        // Un `rt.toml` con errores ya lo explican los comandos.
        let options = path_opt.as_deref().and_then(|p| project::options_for(p).ok()).unwrap_or_default();
        security::check_permissions(&tmod, &options, &mut diags);
    }
    (prog, sources, diags)
}

fn compute_diagnostics_json(uri: &str, src: &str) -> String {
    let (_, sources, diags) = analyze_doc(uri, src);
    diags
        .items()
        .iter()
        .map(|d| {
            let (line, col, end_col, msg) = if d.span.file_id == 0 {
                let l = d.span.line.saturating_sub(1);
                let c = d.span.col.saturating_sub(1);
                let ec = c + d.span.end.saturating_sub(d.span.start).max(1) as u32;
                let msg = match &d.hint {
                    Some(hint) => format!("{}\nnota: {}", d.message, hint),
                    None => d.message.clone(),
                };
                (l, c, ec, msg)
            } else {
                let fname = sources
                    .get(d.span.file_id as usize)
                    .map(|s| s.name.as_str())
                    .unwrap_or("<import>");
                (0, 0, 1, format!("{}:{}: {}", fname, d.span.line, d.message))
            };
            format!(
                "{{\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":{},\"source\":\"rtplus\",\"message\":{}}}",
                line,
                col,
                line,
                end_col,
                if d.severity == Severity::Error { 1 } else { 2 },
                json_str(&msg)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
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

fn collect_func_locals(func: &FuncDecl, out: &mut HashMap<String, SymbolInfo>) {
    for p in &func.params {
        let ty = format_type(&p.ty);
        out.insert(
            p.name.clone(),
            SymbolInfo {
                display_name: p.name.clone(),
                kind: 6,
                signature: format!("param {}: {}", p.name, ty),
                span: p.span,
                fields: vec![("__type".to_string(), ty)],
            },
        );
    }
    collect_block_locals(&func.body, out);
}

fn collect_block_locals(block: &Block, out: &mut HashMap<String, SymbolInfo>) {
    for s in &block.stmts {
        match s {
            Stmt::Let {
                name,
                mutable,
                ty,
                span,
                ..
            } => {
                let tstr = ty
                    .as_ref()
                    .map(format_type)
                    .unwrap_or_else(|| "infer".to_string());
                let kw = if *mutable { "let mut" } else { "let" };
                out.insert(
                    name.clone(),
                    SymbolInfo {
                        display_name: name.clone(),
                        kind: 6,
                        signature: format!("{} {}: {}", kw, name, tstr),
                        span: *span,
                        fields: vec![("__type".to_string(), tstr)],
                    },
                );
            }
            Stmt::While { body, .. } | Stmt::For { body, .. } => {
                collect_block_locals(body, out);
            }
            Stmt::Expr(e) => {
                if let ExprKind::If {
                    then_branch,
                    else_branch,
                    ..
                } = &e.kind
                {
                    collect_block_locals(then_branch, out);
                    if let Some(eb) = else_branch {
                        if let ExprKind::Block(b) = &eb.kind {
                            collect_block_locals(b, out);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn find_enclosing_locals(prog: &Program, line_1: u32) -> HashMap<String, SymbolInfo> {
    let mut out = HashMap::new();
    for item in &prog.items {
        if let TopLevel::Func(f) = item {
            if f.span.file_id == 0 && f.span.line <= line_1 {
                // Heurística limpia: la última función en file_id 0 que empieza antes o en line_1
                out.clear();
                collect_func_locals(f, &mut out);
            }
        }
    }
    out
}

fn word_at_position(src: &str, line_0: u32, char_0: u32) -> Option<(Option<String>, String)> {
    let line_str = src.lines().nth(line_0 as usize)?;
    let chars: Vec<char> = line_str.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let mut idx = (char_0 as usize).min(chars.len().saturating_sub(1));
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
    if let Some(alias) = prefix {
        if let Some(mod_syms) = doc_aliases(prog).and_then(|m| m.get(alias)) {
            if let Some((is_pub, mangled)) = mod_syms.get(word) {
                if *is_pub {
                    return index.get(mangled);
                }
            }
            return None;
        }
    }
    if let Some(loc) = locals.get(word) {
        return Some(loc);
    }
    index.get(word)
}

fn handle_hover(msg: &str, docs: &HashMap<String, String>) -> String {
    let Some(uri) = extract_json_string(msg, "uri") else {
        return "null".to_string();
    };
    let Some(src) = docs.get(&uri) else {
        return "null".to_string();
    };
    let Some((line, ch)) = extract_position(msg) else {
        return "null".to_string();
    };
    let Some((prefix, word)) = word_at_position(src, line, ch) else {
        return "null".to_string();
    };
    let (prog, _, _) = analyze_doc(&uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, line + 1);
    let Some(sym) = resolve_symbol(&prog, &index, &locals, prefix.as_deref(), &word) else {
        return "null".to_string();
    };
    let md = format!("```rt\n{}\n```", sym.signature);
    format!(
        "{{\"contents\":{{\"kind\":\"markdown\",\"value\":{}}}}}",
        json_str(&md)
    )
}

fn handle_definition(msg: &str, docs: &HashMap<String, String>) -> String {
    let Some(uri) = extract_json_string(msg, "uri") else {
        return "null".to_string();
    };
    let Some(src) = docs.get(&uri) else {
        return "null".to_string();
    };
    let Some((line, ch)) = extract_position(msg) else {
        return "null".to_string();
    };
    let Some((prefix, word)) = word_at_position(src, line, ch) else {
        return "null".to_string();
    };
    let (prog, sources, _) = analyze_doc(&uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, line + 1);
    let Some(sym) = resolve_symbol(&prog, &index, &locals, prefix.as_deref(), &word) else {
        return "null".to_string();
    };
    if sym.span.line == 0 {
        return "null".to_string();
    }
    let target_uri = if sym.span.file_id == 0 {
        uri.clone()
    } else if let Some(sf) = sources.get(sym.span.file_id as usize) {
        path_to_uri(Path::new(&sf.name))
    } else {
        uri.clone()
    };
    let l = sym.span.line.saturating_sub(1);
    let c = sym.span.col.saturating_sub(1);
    let ec = c + sym.span.end.saturating_sub(sym.span.start).max(1) as u32;
    format!(
        "{{\"uri\":{},\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}}}",
        json_str(&target_uri),
        l,
        c,
        l,
        ec
    )
}

fn handle_completion(msg: &str, docs: &HashMap<String, String>) -> String {
    let Some(uri) = extract_json_string(msg, "uri") else {
        return "[]".to_string();
    };
    let Some(src) = docs.get(&uri) else {
        return "[]".to_string();
    };
    let Some((line, ch)) = extract_position(msg) else {
        return "[]".to_string();
    };
    let (prog, _, _) = analyze_doc(&uri, src);
    let index = build_symbol_index(&prog);
    let locals = find_enclosing_locals(&prog, line + 1);

    let line_str = src.lines().nth(line as usize).unwrap_or("");
    let prefix_text: String = line_str.chars().take(ch as usize).collect();

    let mut items: Vec<String> = Vec::new();

    if let Some(before_dot) = prefix_text.strip_suffix('.') {
        let ident: String = before_dot
            .chars()
            .rev()
            .take_while(|c| lexer::is_ident_continue(*c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        if let Some(mod_syms) = doc_aliases(&prog).and_then(|m| m.get(&ident)) {
            let mut names: Vec<_> = mod_syms
                .iter()
                .filter(|(_, (is_pub, _))| *is_pub)
                .collect();
            names.sort_by(|a, b| a.0.cmp(b.0));
            for (orig, (_, mangled)) in names {
                if let Some(sym) = index.get(mangled) {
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

        if let Some(loc) = locals.get(&ident).or_else(|| index.get(&ident)) {
            if let Some((_, ty_name)) = loc.fields.iter().find(|(k, _)| k == "__type") {
                if let Some(st) = index.get(ty_name) {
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
        }
    }

    for kw in [
        "json", "fn", "let", "mut", "const", "struct", "enum", "match", "if", "else", "while", "for",
        "in", "break", "continue", "return", "pub", "export", "import", "test", "len", "push",
        "pop", "int_to_str", "float_to_str", "str_concat", "assert",
    ] {
        items.push(format!("{{\"label\":{},\"kind\":14}}", json_str(kw)));
    }
    for sym in index.values() {
        if !sym.display_name.contains("__") {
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

fn handle_formatting(msg: &str, docs: &HashMap<String, String>) -> String {
    let Some(uri) = extract_json_string(msg, "uri") else {
        return "[]".to_string();
    };
    let Some(src) = docs.get(&uri) else {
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

fn extract_position(json: &str) -> Option<(u32, u32)> {
    let idx = json.find("\"position\"")?;
    let sub = &json[idx..];
    let line = extract_json_field(sub, "line")?.parse::<u32>().ok()?;
    let ch = extract_json_field(sub, "character")?.parse::<u32>().ok()?;
    Some((line, ch))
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
    if content_len == 0 {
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
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Some(out);
        }
        if c == '\\' {
            match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let mut unit = || {
                        let hex: String = chars.by_ref().take(4).collect();
                        u16::from_str_radix(&hex, 16).ok()
                    };
                    let mut units = vec![unit()?];
                    // Fuera del plano básico van dos `\uXXXX` seguidos.
                    if (0xD800..0xDC00).contains(&units[0]) {
                        let mut ahead = chars.clone();
                        if ahead.next() == Some('\\') && ahead.next() == Some('u') {
                            chars.nth(1);
                            let hex: String = chars.by_ref().take(4).collect();
                            units.push(u16::from_str_radix(&hex, 16).ok()?);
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

fn extract_json_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with('"') {
        extract_json_string(json, key).map(|s| json_str(&s))
    } else {
        let end = after
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .unwrap_or(after.len());
        Some(after[..end].to_string())
    }
}
