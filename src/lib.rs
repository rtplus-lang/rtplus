// Copyright (c) 2026 RFJ Software. Todos los derechos reservados.

pub mod ast;
pub mod codegen;
pub mod css;
pub mod dev_server;
pub mod diagnostic;
pub mod fmt;
pub mod guide;
pub mod hints;
pub mod html;
pub mod i18n;
pub mod lexer;
pub mod lint;
pub mod loader;
pub mod lsp;
pub mod manifest;
pub mod migrate;
pub mod opt;
pub mod json_derive;
pub mod parser;
pub mod paths;
pub mod prerender;
pub mod project;
pub mod security;
pub mod sema;
pub mod shell;
pub mod span;
pub mod themes;

use std::cell::Cell;
use std::path::Path;

use ast::Program;
use codegen::runtime_wasm::RuntimeNeeds;
use codegen::stops::ErrorCodes;
pub use codegen::text_ops::Features;
pub use codegen::wasm_binary::{CompileOptions, Target, WasmFlags};
use codegen::wasm_binary::{WasmOutput, MAX_LOCALS};
use diagnostic::Diagnostics;
use lexer::Token;
use opt::OptimizeStats;
use sema::TypedModule;
use span::SourceFile;

/// Ejecuta `f` con pila de sobra para programas muy anidados: el parser admite miles de
/// niveles y cada fase recorre el árbol de forma recursiva. La memoria solo se ocupa
/// según se usa.
pub fn with_deep_stack<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    use std::sync::OnceLock;
    static STACK_BYTES: OnceLock<usize> = OnceLock::new();
    thread_local!(static DEEP: Cell<bool> = const { Cell::new(false) });
    if DEEP.get() {
        return f();
    }
    let stack_bytes = *STACK_BYTES.get_or_init(|| {
        for candidate in [1 << 30, 256 << 20, 64 << 20, 16 << 20] {
            if let Ok(h) = std::thread::Builder::new().stack_size(candidate).spawn(|| {}) {
                let _ = h.join();
                return candidate;
            }
        }
        8 << 20
    });
    std::thread::scope(|scope| {
        let run = || {
            DEEP.set(true);
            f()
        };
        std::thread::Builder::new()
            .stack_size(stack_bytes)
            .spawn_scoped(scope, run)
            .expect("no se pudo crear el hilo de compilación")
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

pub struct CompileStats {
    pub opt: OptimizeStats,
    pub needs: RuntimeNeeds,
    pub string_pool_bytes: usize,
    pub wasm_bytes: usize,
    pub js_bytes: usize,
}

pub struct CompileOutput {
    pub module_name: String,
    pub wasm_bytes: Vec<u8>,
    pub wat_text: String,
    pub js_bridge: String,
    /// Función que llama `<modulo>.start.js`; `None` si el programa no tiene ninguna.
    pub start_fn: Option<&'static str>,
    /// Módulos con funciones que el programa espera de JavaScript.
    pub foreign: Vec<String>,
    pub dts_text: String,
    pub wit_text: Option<String>,
    pub component_bytes: Option<Vec<u8>>,
    pub source_map: Option<String>,
    /// Qué significa cada código de error, en la versión para publicar.
    pub error_codes: Option<ErrorCodes>,
    /// Avisos listos para mostrar; vacío si no hay ninguno.
    pub warnings: String,
    pub stats: CompileStats,
}

pub fn lex_source(name: &str, src: &str) -> Result<Vec<Token>, String> {
    let file = SourceFile::new(name, src);
    let mut diags = Diagnostics::new();
    let tokens = lexer::tokenize(src, &mut diags);
    if diags.has_errors() {
        Err(diags.render_all(&file))
    } else {
        Ok(tokens)
    }
}

pub fn parse_source(name: &str, src: &str) -> Result<Program, String> {
    with_deep_stack(|| {
        let file = SourceFile::new(name, src);
        let mut diags = Diagnostics::new();
        let tokens = lexer::tokenize(src, &mut diags);
        let prog = parser::parse(&tokens, &mut diags);
        if diags.has_errors() {
            Err(diags.render_all(&file))
        } else {
            Ok(prog)
        }
    })
}

pub fn check_source(name: &str, src: &str) -> Result<TypedModule, String> {
    with_deep_stack(|| {
        let file = SourceFile::new(name, src);
        let mut diags = Diagnostics::new();
        let (prog, _) = loader::load_program_from_str(name, src, None, &mut diags);
        if diags.has_errors() {
            return Err(diags.render_all(&file));
        }
        let tmod = sema::check(&prog, &mut diags);
        if diags.has_errors() {
            Err(diags.render_all(&file))
        } else {
            Ok(tmod)
        }
    })
}

pub fn format_source(name: &str, src: &str) -> Result<String, String> {
    parse_source(name, src)?;
    fmt::format(src)
}

pub fn compile_source(name: &str, src: &str) -> Result<CompileOutput, String> {
    compile_source_with_options(name, src, &CompileOptions::default())
}

pub fn compile_source_with_options(
    name: &str,
    src: &str,
    options: &CompileOptions,
) -> Result<CompileOutput, String> {
    with_deep_stack(|| {
        let mut diags = Diagnostics::new();
        let (prog, sources) = loader::load_program_from_str(name, src, None, &mut diags);
        if diags.has_errors() {
            return Err(diags.render_all_files(&sources));
        }
        compile_loaded(prog, sources, name, options, diags)
    })
}

pub fn compile_file_with_options(
    path: &Path,
    options: &CompileOptions,
) -> Result<CompileOutput, String> {
    with_deep_stack(|| {
        let mut diags = Diagnostics::new();
        let (prog, sources) = loader::load_program_from_file(path, &mut diags);
        if diags.has_errors() {
            return Err(diags.render_all_files(&sources));
        }
        let wasm_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| format!("{}.wasm", s))
            .unwrap_or_else(|| "module.wasm".to_string());
        let mut out = compile_loaded(prog, sources, &wasm_name, options, diags)?;
        check_project_warnings(path, &mut out);
        Ok(out)
    })
}

fn check_project_warnings(path: &Path, out: &mut CompileOutput) {
    let Some(root) = project::find_project_root(path) else { return };
    let Ok(Some((cfg, _))) = project::ProjectConfig::load(&root) else { return };
    let has_kit_start = out.js_bridge.contains("page_style(");

    if let Some(theme) = &cfg.css_theme
        && !has_kit_start {
            out.warnings.push_str(&crate::trf!(
                "rt.toml: aviso: el tema '{}' está configurado en [css], pero el programa no llama a kit_start() de std/kit\nnota: añade `import \"std/kit\"` y llama a `kit_start()` en `init()`\n",
                "rt.toml: warning: theme '{}' is set in [css], but the program does not call kit_start() from std/kit\nnote: add `import \"std/kit\"` and call `kit_start()` in `init()`\n",
                theme
            ));
        }

    let is_entry = paths::canonical(path).ok() == paths::canonical(root.join(&cfg.entry)).ok();
    if cfg.template != "app" || !is_entry {
        return;
    }

    if out.start_fn.is_some() && cfg.security.csp != security::CspMode::Strict {
        out.warnings.push_str(
            crate::i18n::tr(
                "rt.toml: aviso: la aplicación no tiene `csp = \"strict\"` en [security]\nnota: sin ella el navegador no bloquea scripts ni orígenes no autorizados; añade `csp = \"strict\"` en [security]\n",
                "rt.toml: warning: the application does not have `csp = \"strict\"` under [security]\nnote: without it the browser will not block unauthorized scripts or origins; add `csp = \"strict\"` under [security]\n",
            ),
        );
    }

    if out.start_fn.is_none() {
        out.warnings.push_str(
            crate::i18n::tr("rt.toml: aviso: la aplicación no tiene 'export fn init()' ni 'main()'\nnota: sin ella, la página carga el módulo pero no arranca\n", "rt.toml: warning: the application has no 'export fn init()' or 'main()'\nnote: without it, the page loads the module but does not start\n"),
        );
    }

    let Ok(entry_src) = std::fs::read_to_string(path) else { return };
    if out.start_fn.is_some() && !has_kit_start && entry_src.contains("\"std/kit\"") {
        out.warnings.push_str(&crate::trf!(
            "{}: aviso: el programa importa 'std/kit', pero no llama a 'kit_start()'\nnota: llama a `kit_start()` al principio de `init()` para aplicar sus estilos\n",
            "{}: warning: the program imports 'std/kit', but does not call 'kit_start()'\nnote: call `kit_start()` at the start of `init()` to apply its styles\n",
            cfg.entry
        ));
    }

    if let Ok(index_html) = std::fs::read_to_string(root.join("index.html")) {
        if let Some(id) = find_app_selector(&entry_src) {
            let dq = format!("id=\"{}\"", id);
            let sq = format!("id='{}'", id);
            if !index_html.contains(&dq) && !index_html.contains(&sq) {
                out.warnings.push_str(&crate::trf!(
                    "index.html: aviso: la aplicación busca '#{}', pero no existe id=\"{}\" en index.html\n",
                    "index.html: warning: the application looks for '#{}', but there is no id=\"{}\" in index.html\n",
                    id, id
                ));
            }
        }
        if entry_src.contains("\"std/router\"") && (index_html.contains("\"./dist/") || index_html.contains("'./dist/")) {
            out.warnings.push_str(
                crate::i18n::tr("index.html: aviso: 'index.html' usa './dist/' relativo junto con 'std/router'\nnota: al recargar una subruta como '/nuevo', cambia './dist/' por '/dist/'\n", "index.html: warning: 'index.html' uses the relative './dist/' together with 'std/router'\nnote: so that reloading a subroute such as '/new' works, change './dist/' to '/dist/'\n"),
            );
        }
        for lib in &cfg.css_libs {
            let (linked, suggested) = css_lib_link_status(&root, &cfg, &index_html, lib);
            if !linked {
                out.warnings.push_str(&crate::trf!(
                    "index.html: aviso: rt.toml declara '{}' en [css] libs, pero no está enlazada en index.html\nnota: añade `<link rel=\"stylesheet\" href=\"{}\" />` en `<head>`\n",
                    "index.html: warning: rt.toml declares '{}' in [css] libs, but it is not linked in index.html\nnote: add `<link rel=\"stylesheet\" href=\"{}\" />` in `<head>`\n",
                    lib, suggested
                ));
            }
        }
    }
}

fn strip_html_comments(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start + 4..].find("-->") {
            Some(end) => rest = &rest[start + 4 + end + 3..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn css_lib_link_status(root: &Path, cfg: &project::ProjectConfig, index_html: &str, lib: &str) -> (bool, String) {
    let html = strip_html_comments(index_html);
    if lib.starts_with("http://") || lib.starts_with("https://") {
        return (html.contains(lib), lib.to_string());
    }
    let rel = lib.trim_start_matches("./").trim_start_matches('/');
    let src_lib = root.join(rel);
    let inside_public = cfg.public_dirs(root).into_iter().find_map(|pub_dir| {
        if let (Ok(s), Ok(p)) = (paths::canonical(&src_lib), paths::canonical(&pub_dir))
            && let Ok(rest) = s.strip_prefix(&p)
        {
            return Some(rest.to_string_lossy().replace('\\', "/"));
        }
        None
    });
    let (served_rel, suggested) = match inside_public {
        Some(rest) if !rest.is_empty() => {
            let href = format!("/{rest}");
            (rest, href)
        }
        _ => (rel.to_string(), lib.to_string()),
    };
    let linked = html.contains(lib)
        || html.contains(&format!("/{served_rel}"))
        || html.contains(&format!("./{served_rel}"))
        || html.contains(&format!("\"{served_rel}"))
        || html.contains(&format!("'{served_rel}"));
    (linked, suggested)
}

fn find_app_selector(src: &str) -> Option<String> {
    for fn_name in ["app_run(\"#", "app_run_fx(\"#"] {
        if let Some((_, rest)) = src.split_once(fn_name)
            && let Some((id, _)) = rest.split_once('"')
                && !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                    return Some(id.to_string());
                }
    }
    None
}

/// Rechaza lo que solo sabe hacer el target `wasm`.
pub fn check_target(module: &TypedModule, options: &CompileOptions, diags: &mut Diagnostics) {
    if options.target == Target::WasmGc {
        codegen::wasm_gc::check_module(module, options, diags);
    }
    for imp in module.imports.iter().filter(|i| options.js_modules.contains(&i.module)) {
        let kind = codegen::js_bridge::js_kind;
        let bad = match imp.params.iter().position(|p| kind(p).is_none()) {
            Some(i) => crate::trf!("el parámetro {} de", "parameter {} of", i + 1),
            None if imp.ret != sema::Type::Void && kind(&imp.ret).is_none_or(|k| k.starts_with('(')) => crate::i18n::tr("el resultado de", "the result of").to_string(),
            None => continue,
        };
        diags.error_with_hint(
            crate::trf!("{} '{}.{}' tiene un tipo que no puede pasar a JavaScript", "{} '{}.{}' has a type that cannot be passed to JavaScript", bad, imp.module, imp.field),
            imp.span,
            crate::i18n::tr("usa int, i64, float, bool, str, o una función sin resultado y con un int, bool o str como mucho. Lo demás, envíalo como texto JSON", "use int, i64, float, bool, str, or a function with no result and at most one int, bool or str. Send anything else as JSON text"),
        );
    }
}

/// Genera el `.wasm`, o informa de por qué ningún navegador podría cargarlo.
fn emit_wasm(module: &TypedModule, options: &CompileOptions, diags: &mut Diagnostics) -> WasmOutput {
    let out = codegen::wasm_binary::emit_with_options(module, options);
    for &(func, locals) in &out.too_many_locals {
        let f = &module.funcs[func];
        let name = if f.is_closure_fn { crate::i18n::tr("una función anónima", "an anonymous function").to_string() } else { crate::trf!("la función '{}'", "function '{}'", f.label) };
        diags.error_with_hint(
            crate::trf!("{} tiene {} variables, contando sus parámetros y las que añade el compilador; el máximo es {}", "{} has {} variables, counting its parameters and those added by the compiler; the maximum is {}", name, locals, MAX_LOCALS),
            f.span,
            crate::i18n::tr("divídela en varias funciones o guarda los datos en una lista", "split it into several functions or keep the data in a list"),
        );
    }
    out
}

fn compile_loaded(
    prog: Program,
    sources: Vec<SourceFile>,
    wasm_filename: &str,
    options: &CompileOptions,
    mut diags: Diagnostics,
) -> Result<CompileOutput, String> {
    let mut tmod = sema::check(&prog, &mut diags);
    security::check_permissions(&tmod, options, &mut diags);
    check_target(&tmod, options, &mut diags);
    if options.strict {
        diags.make_strict();
    }
    if diags.has_errors() {
        return Err(diags.render_all_files(&sources));
    }

    tmod.files = span::display_names(&sources);
    tmod.js_modules = options.js_modules.clone();
    html::fundir::fundir(&mut tmod);
    let opt_stats = opt::optimize_module_with_level(&mut tmod, options.dce, options.optimize, |field| {
        options.target == Target::Wasm || codegen::wasm_gc::is_optional_import(field)
    });
    let needs = RuntimeNeeds::analyze(&tmod);
    // La versión para publicar no lleva los textos de `assert` y `panic`.
    if !options.release {
        tmod.place_messages();
    }
    let start_fn = codegen::js_bridge::start_function(&tmod);
    let mut foreign: Vec<String> = Vec::new();
    for imp in tmod.imports.iter().filter(|i| i.module != "rt") {
        if !foreign.contains(&imp.module) {
            foreign.push(imp.module.clone());
        }
    }
    if (options.wit || options.component) && options.target != Target::Wasm {
        return Err(crate::i18n::tr("WIT y Component Model requieren `--target wasm` (memoria lineal)", "WIT and Component Model require `--target wasm` (linear memory)").to_string());
    }
    let dts_text = codegen::dts::generate(&tmod, options);
    let wit_text = if options.wit || options.component {
        Some(codegen::wit::generate(&tmod)?)
    } else {
        None
    };

    let (mut wasm, source_map) = {
        let mut opts = options.clone();
        if opts.source_map && opts.source_map_url.is_none() {
            opts.source_map_url = Some(format!("{}.map", wasm_filename));
        }
        let out = match options.target {
            Target::Wasm => emit_wasm(&tmod, &opts, &mut diags),
            Target::WasmGc => {
                let out = codegen::wasm_gc::emit_with_options(&tmod, &opts);
                for &(func, locals) in &out.too_many_locals {
                    let f = &tmod.funcs[func];
                    let name = if f.is_closure_fn { crate::i18n::tr("una función anónima", "an anonymous function").to_string() } else { crate::trf!("la función '{}'", "function '{}'", f.label) };
                    diags.error_with_hint(
                        crate::trf!("{} tiene {} variables, contando sus parámetros y las que añade el compilador; el máximo es {}", "{} has {} variables, counting its parameters and those added by the compiler; the maximum is {}", name, locals, MAX_LOCALS),
                        f.span,
                        crate::i18n::tr("divídela en varias funciones o guarda los datos en una lista", "split it into several functions or keep the data in a list"),
                    );
                }
                out
            }
        };
        if diags.has_errors() {
            return Err(diags.render_all_files(&sources));
        }
        let sm = options
            .source_map
            .then(|| codegen::sourcemap::generate_v3(wasm_filename, &sources, &tmod.files, &out.source_map));
        (out, sm)
    };
    let js_bridge = codegen::js_bridge::generate_with_calls(&tmod, options, &wasm.calls, &mut wasm.sites);
    let mut js_bridge = codegen::bridge_en::localize(js_bridge);
    // Después del puente, que añade a `sites` los lugares de su tabla de llamadas.
    let error_codes = if options.release {
        ErrorCodes::new(&tmod, &wasm.sites, &wasm.bytes)
    } else {
        None
    };
    if let Some(codes) = &error_codes {
        js_bridge = js_bridge.replace(codegen::js_bridge::BUILD_MARK, &codes.build);
    }
    if options.release {
        js_bridge = codegen::minify::minify(&js_bridge);
        if options.obfuscate {
            js_bridge = codegen::minify::obfuscate_bridge(&js_bridge);
        }
    }
    let wasm_bytes = wasm.bytes;

    let wat_text = codegen::wat::emit(&wasm_bytes, &tmod, wasm.kept.as_deref());
    let stats = CompileStats {
        opt: opt_stats,
        needs,
        string_pool_bytes: tmod.string_pool.bytes.len(),
        wasm_bytes: wasm_bytes.len(),
        js_bytes: js_bridge.len(),
    };

    let component_bytes = if options.component {
        Some(codegen::component::emit_component(
            &tmod,
            &wasm_bytes,
            wit_text.as_deref(),
        )?)
    } else {
        None
    };
    Ok(CompileOutput {
        module_name: tmod.name,
        wasm_bytes,
        wat_text,
        js_bridge,
        start_fn,
        foreign,
        dts_text,
        wit_text,
        component_bytes,
        source_map,
        error_codes,
        warnings: diags.render_all_files(&sources),
        stats,
    })
}
