// Copyright (c) 2026 RFJ Software. Todos los derechos reservados.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::Duration;

use rtplus::codegen::js_bridge::start_script;
use rtplus::codegen::stops::content_version;
use rtplus::project::{ProjectConfig, TestOptions};
use rtplus::{CompileOptions, Target, WasmFlags};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    if rtplus::i18n::is_en() {
        println!(
            "RTPLUS {} — RT+ Compiler to WebAssembly (https://rtplus.dev)

USAGE:
  rtplus <command> [file.rt] [options]

COMMANDS:
  lex <file.rt>              Show lexical tokens with line and column
  parse <file.rt>            Show parsed AST
  check <file.rt>            Verify syntax and types without emitting binaries
  emit-wat <file.rt>         Generate WebAssembly text format (.wat)
  build <file.rt>            Compile to .wasm (and optionally .wat, .mjs, .map)
  stats <file.rt>            Show size, DCE, and subsystem statistics
  fmt <file.rt> [--write]    Format rt+ source code
  migrate <path> [--write]   Add 'mut' to mutated lists and report remaining items
  dev [file.rt]              Start local dev server with live reload (SSE)
  preview [--build]          Serve the production build (dist/) locally
  new <name>                 Create a new project with rt.toml (--template app|lib)
  test [path]                Run 'test \"...\" {{ ... }}' blocks in Node.js/V8
  guide [module]             Summarize the language, or a std module's functions
  theme [name]               List kit themes, or print a theme's CSS
  error <code>               Explain an error code from a published build
  prerender [file.rt]        Pre-render an app to static HTML via Node.js
  lsp                        Start the Language Server Protocol server (stdio)

BUILD OPTIONS:
  -o <path>                  Exact output file path
  --out-dir <dir>            Output directory
  --wat                      Also emit <module>.wat
  --js                       Also emit <module>.mjs bridge and <module>.start.js
  --gzip                     Precompress generated assets (.gz) in dist/
  --dts                      Also emit TypeScript definitions <module>.d.mts
  --wit                      Emit WebAssembly Component Model interface <module>.wit
  --component                Emit Component Model binary <module>.component.wasm (--target wasm)
  --no-producer              Omit standard WebAssembly `producers` section from .wasm
  --obfuscate                Mangle internal symbols in the published .mjs bridge
  --debug                    Include debug names (do not publish)
  --release                  Strip debug info (default for build)
  --no-dce                   Disable Dead Code Elimination
  --source-map               Emit Source Map v3 (<module>.wasm.map)
  --target wasm|wasm-gc      Backend: wasm-gc (default) or wasm

GENERAL OPTIONS:
  --lang es|en               Compiler language (Spanish default, or RTPLUS_LANG)
  -h, --help                 Show this help
  -V, --version              Show version",
            VERSION
        );
        return;
    }
    println!(
        "RTPLUS {} — RT+ Compiler to WebAssembly (https://rtplus.dev)

USO:
  rtplus <comando> [archivo.rt] [opciones]

COMANDOS:
  lex <archivo.rt>           Muestra los tokens léxicos con línea y columna
  parse <archivo.rt>         Muestra el AST parseado
  check <archivo.rt>         Verifica sintaxis y tipos sin emitir binarios
  emit-wat <archivo.rt>      Genera código textual WebAssembly (.wat)
  build <archivo.rt>         Compila a .wasm (y opcionalmente .wat, .mjs, .map)
  stats <archivo.rt>         Muestra estadísticas de tamaño, DCE y subsistemas
  fmt <archivo.rt> [--write] Formatea código fuente rt+
  migrate <ruta> [--write]   Declara con 'mut' las listas que cambian y dice qué queda
  dev [archivo.rt]           Inicia servidor local con recarga automática (SSE)
  preview [--build]          Sirve localmente el compilado de producción (dist/)
  new <nombre>               Crea un proyecto nuevo con rt.toml (--template app|lib)
  test [ruta]                Ejecuta bloques 'test \"...\" {{ ... }}' en Node.js/V8
  guide [módulo]             Resume el lenguaje, o las funciones de un módulo de std
  theme [nombre]             Lista los temas del kit, o muestra el CSS de uno
  error <código>             Explica un código de error de una versión publicada
  prerender [archivo.rt]     Pre-renderiza SSR una app a HTML estático vía Node.js
  lsp                        Inicia el servidor Language Server Protocol (stdio)

OPCIONES DE COMPILACIÓN (build):
  -o <ruta>                  Archivo de salida exacto
  --out-dir <dir>            Directorio de salida
  --wat                      Emitir también <modulo>.wat
  --js                       Emitir también el micro-puente <modulo>.mjs y
                             <modulo>.start.js, que carga la página
  --gzip                     Precomprimir los archivos generados (.gz) en dist/
  --deploy <lista>           Genera plantillas de servidor (nginx, caddy, apache, netlify, all)
  --dts                      Emitir también definiciones TypeScript <modulo>.d.mts
  --wit                      Emitir interfaz WebAssembly Component Model <modulo>.wit
  --component                Emitir binario Component Model <modulo>.component.wasm (requiere --target wasm)
  --no-producer              Omitir la sección estándar WebAssembly `producers` del .wasm
  --obfuscate                Ofuscar identificadores internos del puente .mjs publicado
  --debug                    Con datos de depuración, que revelan tu código. No lo publiques
  --release                  Sin datos de depuración. Es lo normal con --target wasm
  --no-dce                   Desactiva Dead Code Elimination
  --source-map               Emite Source Map v3 (<modulo>.wasm.map). Sin --debug va a
                             logs/, porque contiene tu código fuente
  --no-js, --no-gzip, --no-dts, --no-wit, --no-component, --no-source-map
                             Lo contrario, si rt.toml dice otra cosa. Vale la última
  --target wasm|wasm-gc      Backend: wasm-gc (por defecto) o wasm

INSTRUCCIONES DE WEBASSEMBLY (build, check, dev, test, emit-wat, stats y prerender):
  --simd                     Compara y busca textos de 16 en 16 bytes
  --no-bulk-memory           No usar memory.copy ni memory.fill
  --wasm-gc                  Lo mismo que --target wasm-gc (por defecto)
  --no-tail-calls            No emitir return_call (para navegadores antiguos)
  --no-simd, --bulk-memory, --no-wasm-gc, --tail-calls
                             Lo contrario, si rt.toml dice otra cosa. Vale la última

MODO ESTRICTO (los mismos comandos):
  --strict, --no-strict      Los avisos son errores, o solo avisos. Manda sobre
                             'strict' de [check] en rt.toml

OTRAS OPCIONES:
  --dir <carpeta>            Dónde buscar los errores en 'error' (por defecto logs)
  --lang es|en               Idioma del compilador (español por defecto, o RTPLUS_LANG)
  --port <num>               Puerto para 'dev' (por defecto 8080)
  --timeout <segundos>       Tiempo máximo de cada bloque en 'test' (por defecto 30)
  -h, --help                 Mostrar esta ayuda
  -V, --version              Mostrar la versión",
        VERSION
    );
}

/// Opciones cuyo siguiente argumento es un valor y no el archivo de entrada.
const VALUE_OPTIONS: &[&str] = &[
    "-o",
    "--out-dir",
    "--target",
    "--port",
    "--entry",
    "--root",
    "--route",
    "--template",
    "--timeout",
    "--dir",
    "--deploy",
];

/// Opciones que elige `wasm_flags`: las de WebAssembly y el modo estricto.
const WASM_OPTIONS: &[&str] = &[
    "--target",
    "--simd",
    "--no-simd",
    "--bulk-memory",
    "--no-bulk-memory",
    "--wasm-gc",
    "--no-wasm-gc",
    "--tail-calls",
    "--no-tail-calls",
    "--strict",
    "--no-strict",
];

/// Comandos que admiten `WASM_OPTIONS`.
const WASM_COMMANDS: &[&str] = &["build", "check", "dev", "emit-wat", "prerender", "stats", "test"];

/// Opciones de cada comando que se lee con `check_args`; `None` si el comando no existe.
fn known_options(cmd: &str) -> Option<&'static [&'static str]> {
    Some(match cmd {
        "lex" | "parse" | "check" | "stats" => &[],
        "fmt" | "migrate" => &["--write"],
        "emit-wat" => &["-o"],
        "dev" => &["--port", "--out-dir"],
        "preview" => &["--port", "--dir", "--build"],
        "test" => &["--timeout"],
        "error" => &["--dir"],
        "guide" | "theme" => &[],
        "prerender" => &["--entry", "--root", "--route", "--template", "-o"],
        "build" => &[
            "-o",
            "--out-dir",
            "--deploy",
            "--wat",
            "--js",
            "--gzip",
            "--dts",
            "--wit",
            "--component",
            "--producer",
            "--no-producer",
            "--obfuscate",
            "--no-obfuscate",
            "--debug",
            "--release",
            "--no-dce",
            "--source-map",
            "--no-js",
            "--no-gzip",
            "--no-dts",
            "--no-wit",
            "--no-component",
            "--no-source-map",
        ],
        _ => return None,
    })
}

/// Comprueba las opciones y devuelve el archivo o carpeta de entrada, si lo hay.
fn check_args(cmd: &str, args: &[String]) -> Option<String> {
    let Some(known) = known_options(cmd) else {
        fail(rtplus::trf!(
            "comando desconocido '{}'\nUsa 'rtplus --help' para ver los comandos.",
            "unknown command '{}'\nUse 'rtplus --help' to see the commands.",
            cmd
        ));
    };
    let mut input = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg.starts_with('-') {
            let wasm = WASM_COMMANDS.contains(&cmd) && WASM_OPTIONS.contains(&arg.as_str());
            if !wasm && !known.contains(&arg.as_str()) {
                fail(rtplus::trf!("opción desconocida '{}' en '{}'", "unknown option '{}' in '{}'", arg, cmd));
            }
            if VALUE_OPTIONS.contains(&arg.as_str()) && args.next().is_none() {
                fail(rtplus::trf!("falta el valor de '{}'", "missing value for '{}'", arg));
            }
        } else if input.is_none() {
            input = Some(arg.clone());
        } else {
            fail(rtplus::trf!("argumento inesperado '{}'", "unexpected argument '{}'", arg));
        }
    }
    input
}

/// Valor de una opción ya comprobada con `check_args`; si se repite vale la última.
fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let mut found = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if VALUE_OPTIONS.contains(&arg.as_str()) {
            let value = args.next();
            if arg == name {
                found = value.map(String::as_str);
            }
        }
    }
    found
}

/// `WASM_OPTIONS` ya comprobadas con `check_args`; si se contradicen vale la última.
fn wasm_flags(args: &[String]) -> WasmFlags {
    let mut flags = WasmFlags::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--simd" => flags.simd = Some(true),
            "--no-simd" => flags.simd = Some(false),
            "--bulk-memory" => flags.bulk_memory = Some(true),
            "--no-bulk-memory" => flags.bulk_memory = Some(false),
            "--wasm-gc" => flags.target = Some(Target::WasmGc),
            "--no-wasm-gc" => flags.target = Some(Target::Wasm),
            "--tail-calls" => flags.tail_calls = Some(true),
            "--no-tail-calls" => flags.tail_calls = Some(false),
            "--strict" => flags.strict = Some(true),
            "--no-strict" => flags.strict = Some(false),
            "--target" => {
                flags.target = Some(match args.next().map(String::as_str) {
                    Some("wasm") => Target::Wasm,
                    Some("wasm-gc") => Target::WasmGc,
                    other => fail(rtplus::trf!(
                        "target desconocido '{}': usa 'wasm' o 'wasm-gc'",
                        "unknown target '{}': use 'wasm' or 'wasm-gc'",
                        other.unwrap_or_default()
                    )),
                });
            }
            other if VALUE_OPTIONS.contains(&other) => {
                args.next();
            }
            _ => {}
        }
    }
    flags
}

/// `--js` y `--no-js` mandan sobre `configured`, lo que dice `rt.toml`; vale la última.
fn switch(args: &[String], name: &str, configured: bool) -> bool {
    args.iter()
        .rev()
        .find_map(|a| match a.strip_prefix("--")? {
            a if a == name => Some(true),
            a if a.strip_prefix("no-") == Some(name) => Some(false),
            _ => None,
        })
        .unwrap_or(configured)
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("error: {}", message);
    process::exit(1);
}

fn read_input(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}", rtplus::trf!("error: no se pudo leer '{}': {}", "error: could not read '{}': {}", path, e));
            process::exit(1);
        }
    }
}

/// Los errores de compilación ya traen su archivo y su línea; los demás son una frase.
fn print_error(e: &str) {
    if e.ends_with('\n') { eprint!("{e}") } else { eprintln!("error: {}", e.strip_prefix("error: ").unwrap_or(e)) }
}

fn write_output(path: &Path, data: &[u8]) {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
            && let Err(e) = fs::create_dir_all(parent) {
                eprintln!("{}", rtplus::trf!(
                    "error: no se pudo crear el directorio '{}': {}",
                    "error: could not create directory '{}': {}",
                    parent.display(),
                    e
                ));
                process::exit(1);
            }
    if let Err(e) = fs::write(path, data) {
        eprintln!("{}", rtplus::trf!("error: no se pudo escribir '{}': {}", "error: could not write '{}': {}", path.display(), e));
        process::exit(1);
    }
}

/// Carpeta para lo que no se debe publicar: `logs` junto a la carpeta de salida.
fn private_dir(out_dir: &Path) -> PathBuf {
    if out_dir.file_name().is_some() {
        out_dir.with_file_name("logs")
    } else {
        out_dir.join("logs")
    }
}

/// `dev` y `build --debug` dejan el mapa, con todo el código fuente, junto al `.wasm`.
fn remove_public_map(path: &Path) {
    if !path.is_file() {
        return;
    }
    match fs::remove_file(path) {
        Ok(()) => println!("{}", rtplus::trf!("Borrado {}: contenía tu código fuente", "Deleted {}: it contained your source code", path.display())),
        Err(e) => fail(rtplus::trf!("no se pudo borrar '{}', que contiene tu código fuente: {}", "could not delete '{}', which contains your source code: {}", path.display(), e)),
    }
}

fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if std::env::var_os("RUST_BACKTRACE").is_some() {
            default_hook(info);
            return;
        }
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            *s
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.as_str()
        } else {
            rtplus::i18n::tr("fallo inesperado", "unexpected failure")
        };
        let loc = info
            .location()
            .map(|l| format!(" ({}:{})", l.file(), l.line()))
            .unwrap_or_default();
        eprintln!("{}", rtplus::trf!(
            "error interno del compilador rtplus {}{}: {}\nPor favor reporta este fallo con el fragmento mínimo que lo produce.",
            "internal error in the rtplus compiler {}{}: {}\nPlease report this bug with the smallest snippet that causes it.",
            VERSION, loc, msg
        ));
    }));
}

fn main() {
    install_panic_hook();
    rtplus::with_deep_stack(run);
}

fn run() {
    rtplus::i18n::init_from_env();
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let mut args = Vec::with_capacity(raw_args.len());
    let mut i = 0;
    while i < raw_args.len() {
        if raw_args[i] == "--lang" {
            i += 1;
            let Some(val) = raw_args.get(i) else {
                fail(rtplus::i18n::tr("falta el idioma tras '--lang' (usa 'es' o 'en')", "missing language after '--lang' (use 'es' or 'en')"));
            };
            let Some(lang) = rtplus::i18n::parse_lang(val) else {
                fail(rtplus::trf!("idioma desconocido '{}': usa 'es' o 'en'", "unknown language '{}': use 'es' or 'en'", val));
            };
            rtplus::i18n::set_lang(lang, true);
        } else if let Some(val) = raw_args[i].strip_prefix("--lang=") {
            let Some(lang) = rtplus::i18n::parse_lang(val) else {
                fail(rtplus::trf!("idioma desconocido '{}': usa 'es' o 'en'", "unknown language '{}': use 'es' or 'en'", val));
            };
            rtplus::i18n::set_lang(lang, true);
        } else {
            args.push(raw_args[i].clone());
        }
        i += 1;
    }
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        print_help();
        return;
    }
    if matches!(args[0].as_str(), "-V" | "--version") {
        println!(
            "rtplus {} ({} — https://rtplus.dev)",
            VERSION,
            rtplus::i18n::tr("Construido por RFJ Software", "Built by RFJ Software")
        );
        return;
    }

    let cmd = args[0].as_str();
    if cmd == "lsp" {
        rtplus::lsp::run_stdio_lsp();
        return;
    }

    let rest = &args[1..];
    if cmd == "new" {
        let mut name_arg: Option<String> = None;
        let mut template = "app".to_string();
        let mut i = 0;
        while i < rest.len() {
            match rest[i].as_str() {
                "--template" => {
                    i += 1;
                    if let Some(t) = rest.get(i) {
                        template = t.clone();
                    }
                }
                arg if !arg.starts_with('-') && name_arg.is_none() => {
                    name_arg = Some(arg.to_string());
                }
                other => {
                    eprintln!("error: {} '{}'", rtplus::i18n::tr("argumento inesperado", "unexpected argument"), other);
                    process::exit(1);
                }
            }
            i += 1;
        }
        let Some(proj_name) = name_arg else {
            eprintln!("{}", rtplus::i18n::tr("error: falta el nombre del proyecto\nUso: rtplus new <nombre> [--template app|lib]", "error: missing project name\nUsage: rtplus new <name> [--template app|lib]"));
            process::exit(1);
        };
        match rtplus::project::create_new_project(Path::new("."), &proj_name, &template) {
            Ok(dir) => {
                println!("{}", rtplus::trf!("Proyecto creado en {}", "Project created in {}", dir.display()));
                return;
            }
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        }
    }

    let positional = check_args(cmd, rest);
    if cmd == "migrate" {
        let Some(path) = positional else { fail(rtplus::i18n::tr("falta el archivo o la carpeta\nUso: rtplus migrate <ruta> [--write]", "missing file or folder\nUsage: rtplus migrate <path> [--write]")) };
        match rtplus::migrate::run(Path::new(&path), rest.iter().any(|a| a == "--write")) {
            Ok(report) => print!("{}", report),
            Err(e) => {
                print_error(&e);
                process::exit(1);
            }
        }
        return;
    }
    if cmd == "guide" || cmd == "theme" {
        let text = if cmd == "guide" { rtplus::guide::text } else { rtplus::themes::text };
        match text(positional.as_deref()) {
            Ok(text) => print!("{}", text),
            Err(e) => fail(e),
        }
        return;
    }
    if cmd == "test" {
        let mut opts = TestOptions {
            wasm: wasm_flags(rest),
            ..TestOptions::default()
        };
        if let Some(raw) = option(rest, "--timeout") {
            opts.timeout = raw
                .parse()
                .ok()
                .filter(|s| *s > 0.0)
                .and_then(|s| Duration::try_from_secs_f64(s).ok())
                .unwrap_or_else(|| fail(rtplus::trf!("tiempo inválido '{}' en --timeout", "invalid time '{}' in --timeout", raw)));
        }
        match rtplus::project::run_tests(positional.as_deref().map(Path::new), &opts) {
            Ok(sum) => {
                print!("{}", rtplus::trf!("Resumen: {} pasaron, {} fallaron", "Summary: {} passed, {} failed", sum.passed, sum.failed));
                if sum.broken > 0 {
                    print!("{}", rtplus::trf!(", {} archivo(s) con errores", ", {} file(s) with errors", sum.broken));
                }
                println!();
                if sum.failed + sum.broken > 0 {
                    process::exit(1);
                }
                return;
            }
            Err(e) => fail(e),
        }
    }

    if cmd == "error" {
        let Some(code) = positional else {
            fail(rtplus::i18n::tr("falta el código\nUso: rtplus error 4F2-A91C3F [--dir carpeta]", "missing code\nUsage: rtplus error 4F2-A91C3F [--dir folder]"));
        };
        let dir = option(rest, "--dir").map(PathBuf::from).unwrap_or_else(|| {
            let cfg = ProjectConfig::load(Path::new("")).unwrap_or_else(|e| fail(e));
            private_dir(Path::new(&cfg.map(|(c, _)| c).unwrap_or_default().out_dir))
        });
        match rtplus::codegen::stops::explain(&dir, &code) {
            Ok(text) => println!("{}", text),
            Err(e) => fail(e),
        }
        return;
    }

    if cmd == "preview" {
        let loaded = ProjectConfig::load(Path::new(".")).unwrap_or_else(|e| fail(e));
        let (config, root) = match loaded {
            Some((cfg, toml_path)) => {
                let dir = toml_path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."))
                    .to_path_buf();
                (cfg, dir)
            }
            None => (ProjectConfig::default(), PathBuf::from(".")),
        };
        if let Some(lang) = config.lang {
            rtplus::i18n::set_lang(lang, false);
        }
        let out_dir = option(rest, "--dir")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(&config.out_dir));
        let port = option(rest, "--port")
            .map(|p| {
                p.parse::<u16>().unwrap_or_else(|_| {
                    fail(rtplus::trf!("puerto inválido '{}'", "invalid port '{}'", p));
                })
            })
            .unwrap_or(4173);
        if rest.iter().any(|a| a == "--build") {
            let exe = env::current_exe().unwrap_or_else(|e| fail(e.to_string()));
            let mut cmd_build = process::Command::new(exe);
            cmd_build.arg("build");
            if let Some(dir) = option(rest, "--dir") {
                cmd_build.args(["--out-dir", dir]);
            }
            let status = cmd_build.status().unwrap_or_else(|e| fail(e.to_string()));
            if !status.success() {
                process::exit(status.code().unwrap_or(1));
            }
        }
        if let Err(e) = rtplus::dev_server::serve_preview(&out_dir, port, &config) {
            fail(e);
        }
        return;
    }

    let uses_project = matches!(cmd, "check" | "build" | "dev" | "stats" | "emit-wat" | "prerender");
    // Sin archivo, el que diga el `rt.toml` de esta carpeta.
    let owned_input = positional.or_else(|| {
        if !uses_project {
            return None;
        }
        let cfg = ProjectConfig::load(Path::new("")).unwrap_or_else(|e| fail(e));
        cfg.map(|(c, _)| c.entry_path(Path::new("")).unwrap_or_else(|e| fail(e)).to_string_lossy().into_owned())
    });
    let Some(ref input_path_str) = owned_input else {
        fail(rtplus::i18n::tr("falta el archivo de entrada .rt\nUsa 'rtplus --help' para más información.", "missing input .rt file\nUse 'rtplus --help' for more information."));
    };
    let input_path = input_path_str.as_str();
    // La configuración es la del proyecto que contiene el archivo de entrada.
    let project = if uses_project {
        ProjectConfig::for_entry(Path::new(input_path)).unwrap_or_else(|e| fail(e))
    } else {
        None
    };
    let config = project.as_ref().map(|(c, _)| c.clone()).unwrap_or_default();
    if let Some(lang) = config.lang {
        rtplus::i18n::set_lang(lang, false);
    }
    let compile_options = wasm_flags(rest).apply(config.compile_options());
    if let Some(why) = config.ignored_by(compile_options.target) {
        eprintln!("Aviso: {}", why);
    }
    let project_out_dir = project.as_ref().map(|(c, root)| root.join(&c.out_dir));

    match cmd {
        "lex" => {
            let src = read_input(input_path);
            match rtplus::lex_source(input_path, &src) {
                Ok(tokens) => {
                    for tok in tokens {
                        println!("{}:{}: {:?}", tok.span.line, tok.span.col, tok.kind);
                    }
                }
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            }
        }
        "parse" => {
            let src = read_input(input_path);
            match rtplus::parse_source(input_path, &src) {
                Ok(prog) => println!("{:#?}", prog),
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            }
        }
        "check" => {
            let mut diags = rtplus::diagnostic::Diagnostics::new();
            let (prog, sources) = rtplus::loader::load_program_from_file(Path::new(input_path), &mut diags);
            if diags.has_errors() {
                eprint!("{}", diags.render_all_files(&sources));
                process::exit(1);
            }
            // Los bloques `test` también se comprueban, pero no cuentan en el resumen.
            let (tested, _) = rtplus::sema::check_with_tests(&prog, true, &mut diags);
            rtplus::security::check_permissions(&tested, &compile_options, &mut diags);
            rtplus::check_target(&tested, &compile_options, &mut diags);
            if compile_options.strict {
                diags.make_strict();
            }
            if diags.has_errors() {
                eprint!("{}", diags.render_all_files(&sources));
                process::exit(1);
            }
            eprint!("{}", diags.render_all_files(&sources));
            let tmod = rtplus::sema::check(&prog, &mut diags);
            println!("{}", rtplus::trf!(
                "OK: módulo '{}' ({} funciones, {} structs, {} enums, {} globales, {} imports, {} exports)",
                "OK: module '{}' ({} functions, {} structs, {} enums, {} globals, {} imports, {} exports)",
                tmod.name,
                tmod.funcs.len(),
                tmod.structs.len(),
                tmod.enums.len(),
                tmod.globals.len(),
                tmod.imports.len(),
                tmod.exports.len()
            ));
        }
        "fmt" => {
            let src = read_input(input_path);
            let write_in_place = rest.iter().any(|a| a == "--write");
            match rtplus::format_source(input_path, &src) {
                Ok(formatted) => {
                    if write_in_place {
                        write_output(Path::new(input_path), formatted.as_bytes());
                        println!("Formateado {}", input_path);
                    } else {
                        print!("{}", formatted);
                    }
                }
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            }
        }
        "stats" => {
            let debug_out = match rtplus::compile_file_with_options(
                Path::new(input_path),
                &compile_options,
            ) {
                Ok(o) => o,
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            };
            let rel_opts = CompileOptions {
                release: true,
                ..compile_options
            };
            let rel_out = match rtplus::compile_file_with_options(Path::new(input_path), &rel_opts) {
                Ok(o) => o,
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            };

            println!("=== rt+ stats: {} ===", debug_out.module_name);
            let line = rtplus::trf!(
                "Funciones:   {} antes DCE -> {} vivas ({} expresiones plegadas, {} llamadas inlined)",
                "Functions:   {} before DCE -> {} live ({} folded expressions, {} inlined calls)",
                debug_out.stats.opt.funcs_before,
                debug_out.stats.opt.funcs_after,
                debug_out.stats.opt.folded_exprs,
                debug_out.stats.opt.inlined_calls
            );
            println!("{line}");
            println!(
                "WASM debug:  {} bytes | release: {} bytes",
                debug_out.stats.wasm_bytes, rel_out.stats.wasm_bytes
            );
            println!(
                "JS debug:    {} bytes | release: {} bytes",
                debug_out.stats.js_bytes, rel_out.stats.js_bytes
            );
            println!("StringPool:  {} bytes", debug_out.stats.string_pool_bytes);
            println!(
                "{}: arena={}, str_concat={}, str_eq={}, cmd_buf={}, trap={}",
                rtplus::i18n::tr("Subsistemas", "Subsystems"),
                debug_out.stats.needs.arena,
                debug_out.stats.needs.str_concat,
                debug_out.stats.needs.str_eq,
                debug_out.stats.needs.cmd_buf,
                debug_out.stats.needs.trap
            );
        }
        "emit-wat" => {
            let out_file = option(rest, "-o").map(PathBuf::from);
            match rtplus::compile_file_with_options(Path::new(input_path), &compile_options) {
                Ok(out) => {
                    if let Some(path) = out_file {
                        write_output(&path, out.wat_text.as_bytes());
                        println!("Emitido {}", path.display());
                    } else {
                        print!("{}", out.wat_text);
                    }
                }
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            }
        }
        "dev" => {
            let entry = Path::new(input_path);
            let port = match option(rest, "--port") {
                Some(raw) => raw
                    .parse()
                    .unwrap_or_else(|_| fail(rtplus::trf!("puerto inválido '{}' en --port", "invalid port '{}' in --port", raw))),
                None => project.as_ref().map_or(8080, |(c, _)| c.port),
            };
            let out_dir = option(rest, "--out-dir").map(PathBuf::from).or(project_out_dir);
            let dist = out_dir.unwrap_or_else(|| {
                entry
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| Path::new("."))
                    .join("dist")
            });
            if let Err(e) = rtplus::dev_server::serve_dev(entry, &dist, port, &config, wasm_flags(rest)) {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        }
        "prerender" => {
            let mut opts = rtplus::prerender::PrerenderOptions {
                wasm: wasm_flags(rest),
                ..Default::default()
            };
            if let Some(v) = option(rest, "--entry") {
                opts.entry_fn = v.to_string();
            }
            if let Some(v) = option(rest, "--root") {
                opts.root_selector = v.to_string();
            }
            if let Some(v) = option(rest, "--route") {
                opts.route = v.to_string();
            }
            let template_path = option(rest, "--template").map(PathBuf::from);
            let out_file = option(rest, "-o").map(PathBuf::from);
            match rtplus::prerender::prerender_with_head(Path::new(input_path), &opts) {
                Ok(rendered) => {
                    let final_html = if let Some(tp) = template_path {
                        let tpl = read_input(&tp.to_string_lossy());
                        rtplus::prerender::inject_into_template_with_head(
                            &tpl,
                            &opts.root_selector,
                            &rendered,
                        )
                    } else {
                        rendered.html
                    };
                    if let Some(op) = out_file {
                        write_output(&op, final_html.as_bytes());
                        println!("SSR:  {}", op.display());
                    } else {
                        println!("{}", final_html);
                    }
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    process::exit(1);
                }
            }
        }
        "build" => {
            let out_file = option(rest, "-o").map(PathBuf::from);
            let has_out_file = out_file.is_some();
            let flag = |name: &str| rest.iter().any(|a| a == name);
            if flag("--debug") && flag("--release") {
                fail(rtplus::i18n::tr("usa '--debug' o '--release', no las dos", "use '--debug' or '--release', not both"));
            }
            let configured = project.as_ref().and_then(|(c, _)| c.release);
            let release = !flag("--debug");
            if release && configured == Some(false) && !flag("--release") {
                eprintln!("{}", rtplus::i18n::tr("Aviso: 'release = false' de rt.toml ya no cambia 'build'. Bórralo, y usa '--debug' si necesitas datos de depuración", "Warning: 'release = false' in rt.toml no longer changes 'build'. Delete it, and use '--debug' if you need debug data"));
            }
            let opts = CompileOptions {
                release,
                dce: !flag("--no-dce"),
                source_map: switch(rest, "source-map", config.source_map),
                ..compile_options
            };
            let (emit_wat, emit_js, emit_gzip, emit_dts, emit_wit, emit_component) = (
                flag("--wat"),
                switch(rest, "js", config.js),
                switch(rest, "gzip", config.gzip),
                switch(rest, "dts", config.dts),
                switch(rest, "wit", config.wit),
                switch(rest, "component", config.component),
            );
            let mut opts = opts;
            opts.wit = emit_wit;
            opts.component = emit_component;
            opts.producer = switch(rest, "producer", config.producer);
            opts.obfuscate = switch(rest, "obfuscate", config.obfuscate);

            match rtplus::compile_file_with_options(Path::new(input_path), &opts) {
                Ok(out) => {
                    let parent_of = |p: &Path| {
                        p.parent()
                            .filter(|p| !p.as_os_str().is_empty())
                            .map(Path::to_path_buf)
                    };
                    let base_dir = option(rest, "--out-dir")
                        .map(PathBuf::from)
                        .or_else(|| out_file.as_deref().and_then(parent_of))
                        .or(project_out_dir)
                        .or_else(|| parent_of(Path::new(input_path)))
                        .unwrap_or_else(|| PathBuf::from("."));

                    let stem = Path::new(input_path)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&out.module_name);

                    let wasm_path = out_file
                        .unwrap_or_else(|| base_dir.join(format!("{}.wasm", stem)));
                    eprint!("{}", out.warnings);
                    let write_gz = |path: &Path, bytes: &[u8]| {
                        if emit_gzip {
                            let gz_path = PathBuf::from(format!("{}.gz", path.display()));
                            let gz = rtplus::codegen::gzip::compress(bytes);
                            write_output(&gz_path, &gz);
                            println!("GZ:   {} ({} bytes)", gz_path.display(), gz.len());
                        }
                    };
                    write_output(&wasm_path, &out.wasm_bytes);
                    println!(
                        "WASM: {} ({} bytes)",
                        wasm_path.display(),
                        out.wasm_bytes.len()
                    );
                    write_gz(&wasm_path, &out.wasm_bytes);

                    if emit_wat {
                        let wat_path = base_dir.join(format!("{}.wat", stem));
                        write_output(&wat_path, out.wat_text.as_bytes());
                        println!("WAT:  {}", wat_path.display());
                    }
                    if emit_js {
                        let js_path = base_dir.join(format!("{}.mjs", stem));
                        write_output(&js_path, out.js_bridge.as_bytes());
                        println!("JS:   {}", js_path.display());
                        write_gz(&js_path, out.js_bridge.as_bytes());
                        // Una biblioteca no arranca nada, pero un archivo anterior no debe
                        // seguir llamando a una función que ya no existe.
                        let start_path = base_dir.join(format!("{}.start.js", stem));
                        if out.start_fn.is_some() || start_path.exists() {
                            let wasm_dir = parent_of(&wasm_path).unwrap_or_else(|| PathBuf::from("."));
                            let same_dir = rtplus::paths::canonical(wasm_dir).ok() == rtplus::paths::canonical(&base_dir).ok();
                            match wasm_path.file_name().and_then(|f| f.to_str()).filter(|_| same_dir) {
                                Some(wasm_file) => {
                                    let version = release.then(|| content_version(&[&out.wasm_bytes, out.js_bridge.as_bytes()]));
                                    let root = project.as_ref().map(|(_, root)| root.as_path()).unwrap_or(Path::new(""));
                                    let js = config.bundle_js_for(root, &base_dir, &out.foreign);
                                    if let Err(why) = &js {
                                        eprintln!("{}", rtplus::trf!("Aviso: {} no puede arrancar la página: {}", "Warning: {} cannot start the page: {}", start_path.display(), why));
                                    }
                                    let js = js.as_deref().map_err(String::as_str);
                                    let mut text = start_script(stem, wasm_file, out.start_fn, version.as_deref(), js);
                                    if release {
                                        text = rtplus::codegen::minify::minify(&text);
                                    }
                                    write_output(&start_path, text.as_bytes());
                                    println!("INIT: {}", start_path.display());
                                    write_gz(&start_path, text.as_bytes());
                                }
                                None => println!("{}", rtplus::trf!(
                                    "Aviso: no se genera {}.start.js porque el .wasm está en otra carpeta",
                                    "Warning: {}.start.js is not generated because the .wasm is in another folder",
                                    stem
                                )),
                            }
                        }
                    }
                    let old_bridge = base_dir.join(format!("{}.mjs", stem));
                    if !emit_js && old_bridge.is_file() {
                        eprintln!("{}", rtplus::trf!(
                            "Aviso: {} es de otra compilación y la página seguiría usándolo. Compila con --js, o pon js = true en [build] de rt.toml",
                            "Warning: {} is from another build and the page would keep using it. Build with --js, or set js = true in [build] of rt.toml",
                            old_bridge.display()
                        ));
                    }
                    if emit_dts {
                        let dts_path = base_dir.join(format!("{}.d.mts", stem));
                        write_output(&dts_path, out.dts_text.as_bytes());
                        println!("DTS:  {}", dts_path.display());
                    }
                    if emit_wit && let Some(wit) = &out.wit_text {
                        let wit_path = base_dir.join(format!("{}.wit", stem));
                        write_output(&wit_path, wit.as_bytes());
                        println!("WIT:  {}", wit_path.display());
                    }
                    if emit_component && let Some(comp) = &out.component_bytes {
                        let comp_path = base_dir.join(format!("{}.component.wasm", stem));
                        write_output(&comp_path, comp);
                        println!("COMP: {} ({} bytes)", comp_path.display(), comp.len());
                    }
                    if let Some((cfg, root)) = &project && cfg.is_modular() {
                        match rtplus::shell::build_modular_chunks(root, &base_dir, cfg, &opts) {
                            Ok(chunks) => {
                                for c in &chunks {
                                    println!("CHUNK: {} -> chunks/{}", c.name, c.wasm_rel);
                                }
                                println!("SHELL: {}/chunks/rt-shell.mjs", base_dir.display());
                            }
                            Err(e) => {
                                eprintln!("error: {}", e);
                                process::exit(1);
                            }
                        }
                    }
                    if let Some((cfg, root)) = &project {
                        let public = cfg.public_dirs(root).into_iter().find(|p| p.is_dir());
                        if let Some(src_pub) = &public {
                            let same = rtplus::paths::canonical(src_pub).ok()
                                == rtplus::paths::canonical(&base_dir).ok();
                            if !same {
                                copy_public_dir(src_pub, &base_dir);
                            }
                        }
                        // Lo que está en `public/` gana a lo que se copia de la raíz del proyecto.
                        let in_public = |rel: &str| public.as_ref().is_some_and(|p| p.join(rel).is_file());
                        if cfg.security.should_emit_headers_file() {
                            let hdr_path = base_dir.join("_headers");
                            write_output(&hdr_path, cfg.security.static_headers_file().as_bytes());
                            println!("HDR:  {}", hdr_path.display());
                        }
                        let mut deploy_targets = cfg.deploy.clone();
                        if let Some(raw_deploy) = option(rest, "--deploy") {
                            for item in raw_deploy.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                                match rtplus::security::DeployTarget::parse_many(item) {
                                    Ok(list) => {
                                        for t in list {
                                            if !deploy_targets.contains(&t) {
                                                deploy_targets.push(t);
                                            }
                                        }
                                    }
                                    Err(e) => fail(e),
                                }
                            }
                        }
                        if !deploy_targets.is_empty() {
                            let spa = out.js_bridge.contains("router_push")
                                || out.js_bridge.contains("router_get_hash")
                                || cfg.is_modular();
                            let srv_dir = if base_dir.file_name().is_some() {
                                base_dir.with_file_name("deploy")
                            } else {
                                base_dir.join("deploy")
                            };
                            for target in deploy_targets {
                                match target {
                                    rtplus::security::DeployTarget::Nginx => {
                                        let p = srv_dir.join("nginx.conf");
                                        write_output(&p, cfg.security.nginx_conf(spa).as_bytes());
                                        println!("CONF: {}", p.display());
                                    }
                                    rtplus::security::DeployTarget::Caddy => {
                                        let p = srv_dir.join("Caddyfile");
                                        write_output(&p, cfg.security.caddyfile(spa).as_bytes());
                                        println!("CONF: {}", p.display());
                                    }
                                    rtplus::security::DeployTarget::Apache => {
                                        let p = base_dir.join(".htaccess");
                                        write_output(&p, cfg.security.htaccess(spa).as_bytes());
                                        println!("CONF: {}", p.display());
                                    }
                                    rtplus::security::DeployTarget::Netlify => {
                                        let p = base_dir.join("_redirects");
                                        write_output(&p, rtplus::security::SecurityConfig::netlify_redirects().as_bytes());
                                        println!("CONF: {}", p.display());
                                    }
                                }
                            }
                        }
                        if emit_js {
                            let dist_html = base_dir.join("index.html");
                            let same_dir = rtplus::paths::canonical(root).ok()
                                == rtplus::paths::canonical(&base_dir).ok();
                            if !same_dir && !in_public("index.html")
                                && let Some(html) = build_dist_index_html(root, &cfg.out_dir, release, cfg.security.meta_policy().as_deref()) {
                                    write_output(&dist_html, html.as_bytes());
                                    println!("HTML: {}", dist_html.display());
                                    write_gz(&dist_html, html.as_bytes());
                                }
                            let root_css = root.join("styles.css");
                            let dist_css = base_dir.join("styles.css");
                            if !same_dir && root_css.is_file() && !in_public("styles.css") {
                                let _ = std::fs::copy(&root_css, &dist_css);
                            }
                            for lib in &cfg.css_libs {
                                if !lib.starts_with("http://") && !lib.starts_with("https://") {
                                    let rel = lib.trim_start_matches("./").trim_start_matches('/');
                                    let src_lib = root.join(rel);
                                    let dst_lib = base_dir.join(rel);
                                    let already_in_public = public.as_ref().is_some_and(|p| {
                                        matches!(
                                            (rtplus::paths::canonical(&src_lib), rtplus::paths::canonical(p)),
                                            (Ok(s), Ok(pub_dir)) if s.starts_with(&pub_dir)
                                        )
                                    });
                                    if !same_dir && src_lib.is_file() && !in_public(rel) && !already_in_public {
                                        if let Some(p) = dst_lib.parent() {
                                            let _ = std::fs::create_dir_all(p);
                                        }
                                        let _ = std::fs::copy(&src_lib, &dst_lib);
                                    }
                                }
                            }
                        }
                    }
                    let map_name = format!("{}.wasm.map", stem);
                    if release {
                        remove_public_map(&base_dir.join(&map_name));
                    }
                    let logs_dir = if project.is_none() && has_out_file {
                        base_dir.join("logs")
                    } else {
                        private_dir(&base_dir)
                    };
                    if let Some(codes) = &out.error_codes {
                        let path = logs_dir.join(codes.file_name(stem));
                        write_output(&path, codes.text.as_bytes());
                        println!("{}", rtplus::trf!("MAPA: {} (privado para 'rtplus error': guárdalo, no lo publiques)", "MAP:  {} (private, for 'rtplus error': keep it, do not publish it)", path.display()));
                    }
                    if let Some(sm) = &out.source_map {
                        let map_dir = if release { logs_dir.clone() } else { base_dir.clone() };
                        let map_path = map_dir.join(map_name);
                        write_output(&map_path, sm.as_bytes());
                        println!("MAP:  {}", map_path.display());
                    }
                }
                Err(e) => {
                    print_error(&e);
                    process::exit(1);
                }
            }
        }
        _ => unreachable!("check_args rechaza los comandos desconocidos"),
    }
}

/// El `index.html` de la raíz, con las direcciones de `dist/` vistas desde dentro de ella.
/// Si `csp_meta` está presente, añade `<meta http-equiv="Content-Security-Policy">` en `<head>`
/// para que servidores propios sin `_headers` también apliquen la política.
fn build_dist_index_html(root: &Path, out_dir: &str, release: bool, csp_meta: Option<&str>) -> Option<String> {
    let html = std::fs::read_to_string(root.join("index.html")).ok()?;
    let mut html = drop_out_dir(&html, out_dir);
    if let Some(policy) = csp_meta {
        html = inject_csp_meta(&html, policy);
    }
    Some(if release { rtplus::codegen::minify::minify_html(&html) } else { html })
}

fn inject_csp_meta(html: &str, policy: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if lower.contains("content-security-policy") {
        return html.to_string();
    }
    let Some(head_at) = lower.find("<head") else {
        return html.to_string();
    };
    let Some(rel_end) = html[head_at..].find('>') else {
        return html.to_string();
    };
    let insert_at = head_at + rel_end + 1;
    let escaped = policy
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "{}<meta http-equiv=\"Content-Security-Policy\" content=\"{}\" />{}",
        &html[..insert_at],
        escaped,
        &html[insert_at..]
    )
}

/// `/dist/x` pasa a `/x`, y `./dist/x` y `dist/x`, a `./x`. Una dirección que empieza por `/` lo
/// sigue haciendo: así la página arranca también al recargar en una ruta como `/envios/7`.
fn drop_out_dir(html: &str, out_dir: &str) -> String {
    let out_dir = out_dir.trim_start_matches("./").trim_matches(['/', '\\']).replace('\\', "/");
    if out_dir.is_empty() || out_dir == "." {
        return html.to_string();
    }
    let folder = format!("{out_dir}/");
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(&folder) {
        let before = &rest[..at];
        let (head, start) = match before.strip_suffix("./") {
            Some(head) => (head, "./"),
            None => match before.strip_suffix('/') {
                Some(head) => (head, "/"),
                None => (before, "./"),
            },
        };
        // Solo al principio de una dirección: `https://otro.com/dist/x` se queda igual.
        if head.ends_with(['"', '\'', '`', '=', '(']) {
            out.push_str(head);
            out.push_str(start);
        } else {
            out.push_str(&rest[..at + folder.len()]);
        }
        rest = &rest[at + folder.len()..];
    }
    out + rest
}

fn copy_public_dir(src: &Path, dst: &Path) {
    let Ok(entries) = std::fs::read_dir(src) else {
        return;
    };
    let _ = std::fs::create_dir_all(dst);
    for ent in entries.flatten() {
        let name = ent.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') && name_str != ".well-known" {
            continue;
        }
        let from = ent.path();
        let to = dst.join(&name);
        if ent.file_type().is_ok_and(|t| t.is_dir()) {
            copy_public_dir(&from, &to);
        } else if ent.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::copy(&from, &to);
        }
    }
}
