use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::thread;
use std::time::{Duration, SystemTime};

use crate::codegen::js_bridge::start_script;
use crate::codegen::wasm_binary::{CompileOptions, WasmFlags};
use crate::project::{ProjectConfig, ProxyRule};
use crate::security::CspMode;

pub fn serve_dev(entry_file: &Path, out_dir: &Path, port: u16, config: &ProjectConfig, wasm: WasmFlags) -> Result<(), String> {
    let serve_root = find_serve_root(entry_file);

    // La instantánea se toma antes de compilar para no perder ediciones simultáneas.
    let mut outside = outside_sources(entry_file, &serve_root);
    let mut last = watch_snapshot(&serve_root, out_dir, entry_file, &outside);
    let options = CompileOptions { source_map: true, ..wasm.apply(config.compile_options()) };
    rebuild(entry_file, out_dir, &options, config);

    let generation = Arc::new(AtomicU64::new(1));
    let gen_watch = Arc::clone(&generation);
    let watch_entry = entry_file.to_path_buf();
    let watch_out = out_dir.to_path_buf();
    let watch_root = serve_root.clone();
    let mut watch_config = config.clone();

    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_millis(400));
            let mut now = watch_snapshot(&watch_root, &watch_out, &watch_entry, &outside);
            if now == last {
                continue;
            }
            if compiled_files(&now).eq(compiled_files(&last)) {
                println!("{}", crate::i18n::tr("[rtplus dev] Cambio en un archivo estático, recargando...", "[rtplus dev] A static file changed, reloading..."));
            } else {
                println!("{}", crate::i18n::tr("[rtplus dev] Cambio detectado, recompilando...", "[rtplus dev] Change detected, rebuilding..."));
                if let Some(root) = crate::project::find_project_root(&watch_entry) {
                    match ProjectConfig::load(&root) {
                        Ok(Some((new_cfg, _))) => {
                            if new_cfg.port != watch_config.port || new_cfg.proxy != watch_config.proxy {
                                println!("{}", crate::i18n::tr("[rtplus dev] rt.toml cambió 'port' o 'proxy': reinicia rtplus dev para aplicarlo", "[rtplus dev] rt.toml changed 'port' or 'proxy': restart rtplus dev to apply it"));
                            }
                            watch_config = new_cfg;
                        }
                        Ok(None) => {}
                        Err(e) => {
                            eprintln!("{}", crate::trf!("[rtplus dev] Error en rt.toml:\n{}", "[rtplus dev] Error in rt.toml:\n{}", e));
                            last = now;
                            continue;
                        }
                    }
                }
                let sources = outside_sources(&watch_entry, &watch_root);
                if sources != outside {
                    // Los que ya estaban conservan la fecha vista, por si cambian ahora mismo.
                    outside = sources;
                    let fresh = watch_snapshot(&watch_root, &watch_out, &watch_entry, &outside);
                    now = fresh
                        .into_iter()
                        .map(|(p, v)| {
                            let v = now.get(&p).cloned().unwrap_or(v);
                            (p, v)
                        })
                        .collect();
                }
                let opts = CompileOptions { source_map: true, ..wasm.apply(watch_config.compile_options()) };
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    rebuild(&watch_entry, &watch_out, &opts, &watch_config);
                }))
                .is_err()
                {
                    eprintln!("{}", crate::i18n::tr("[rtplus dev] Error interno inesperado al recompilar; esperando nuevos cambios...", "[rtplus dev] Unexpected internal error while rebuilding; waiting for new changes..."));
                }
            }
            last = now;
            gen_watch.fetch_add(1, Ordering::SeqCst);
        }
    });

    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr)
        .map_err(|e| crate::trf!("no se pudo iniciar servidor en {}: {}", "could not start the server on {}: {}", addr, e))?;
    println!("{}", crate::trf!(
        "[rtplus dev] Sirviendo {} en http://{}/ (Ctrl+C para salir)",
        "[rtplus dev] Serving {} at http://{}/ (Ctrl+C to stop)",
        serve_root.display(),
        addr
    ));
    if config.security.csp == CspMode::Report {
        println!("{}", crate::i18n::tr("[rtplus dev] La política de seguridad solo avisa en la consola del navegador. Para aplicarla, pon csp = \"strict\" en la sección [security] de rt.toml", "[rtplus dev] The security policy only warns in the browser console. To enforce it, set csp = \"strict\" in the [security] section of rt.toml"));
    }
    for rule in &config.proxy {
        println!("{}", crate::trf!("[rtplus dev] {} se envía a http://{}{}", "[rtplus dev] {} is forwarded to http://{}{}", rule.prefix, rule.host, rule.base));
    }

    serve_loop(listener, serve_root, Some(generation), config)
}

/// Sirve el compilado de producción (`dist/`) con cabeceras OWASP, MIME `application/wasm`,
/// compresión `.gz`, fallback SPA y `[dev.proxy]`, sin recarga automática ni mapas de código.
pub fn serve_preview(out_dir: &Path, port: u16, config: &ProjectConfig) -> Result<(), String> {
    if !out_dir.is_dir() {
        return Err(crate::trf!(
            "no existe la carpeta '{}': ejecuta antes `rtplus build` o usa `rtplus preview --build`",
            "folder '{}' does not exist: run `rtplus build` first or use `rtplus preview --build`",
            out_dir.display()
        ));
    }
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr)
        .map_err(|e| crate::trf!("no se pudo iniciar servidor en {}: {}", "could not start the server on {}: {}", addr, e))?;
    println!("{}", crate::trf!(
        "[rtplus preview] Sirviendo producción {} en http://{}/ (Ctrl+C para salir)",
        "[rtplus preview] Serving production {} at http://{}/ (Ctrl+C to stop)",
        out_dir.display(),
        addr
    ));
    for rule in &config.proxy {
        println!("{}", crate::trf!("[rtplus preview] {} se envía a http://{}{}", "[rtplus preview] {} is forwarded to http://{}{}", rule.prefix, rule.host, rule.base));
    }
    serve_loop(listener, out_dir.to_path_buf(), None, config)
}

fn serve_loop(listener: TcpListener, serve_root: PathBuf, generation: Option<Arc<AtomicU64>>, config: &ProjectConfig) -> Result<(), String> {
    let proxy: Arc<[ProxyRule]> = config.proxy.as_slice().into();
    let headers: Arc<str> = config.security.headers().into();
    let active_conns = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    const MAX_CONCURRENT_CONNS: usize = 128;
    for stream in listener.incoming().flatten() {
        if active_conns.load(Ordering::Relaxed) >= MAX_CONCURRENT_CONNS {
            drop(stream);
            continue;
        }
        active_conns.fetch_add(1, Ordering::Relaxed);
        let root = serve_root.clone();
        let g = generation.clone();
        let proxy = Arc::clone(&proxy);
        let headers = Arc::clone(&headers);
        let conns = Arc::clone(&active_conns);
        thread::spawn(move || {
            struct ConnGuard(Arc<std::sync::atomic::AtomicUsize>);
            impl Drop for ConnGuard {
                fn drop(&mut self) {
                    self.0.fetch_sub(1, Ordering::Relaxed);
                }
            }
            let _guard = ConnGuard(conns);
            handle_client(stream, &root, g, &proxy, &headers);
        });
    }
    Ok(())
}

fn rebuild(entry: &Path, out_dir: &Path, opts: &CompileOptions, config: &ProjectConfig) {
    match crate::compile_file_with_options(entry, opts) {
        Ok(out) => {
            let stem = entry
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(&out.module_name);
            let _ = fs::create_dir_all(out_dir);
            let _ = fs::write(out_dir.join(format!("{}.wasm", stem)), &out.wasm_bytes);
            let _ = fs::write(out_dir.join(format!("{}.mjs", stem)), &out.js_bridge);
            let root = crate::project::find_project_root(entry).unwrap_or_default();
            let js = config.js_for(&root, out_dir, &out.foreign);
            if let Err(why) = &js {
                eprintln!("{}", crate::trf!("[rtplus dev] La página no puede arrancar: {}", "[rtplus dev] The page cannot start: {}", why));
            }
            let js = js.as_deref().map_err(String::as_str);
            let start = start_script(stem, &format!("{}.wasm", stem), out.start_fn, None, js);
            let _ = fs::write(out_dir.join(format!("{}.start.js", stem)), start);
            if let Some(sm) = &out.source_map {
                let _ = fs::write(out_dir.join(format!("{}.wasm.map", stem)), sm);
            }
            println!(
                "[rtplus dev] OK: {}.wasm ({} bytes)",
                stem,
                out.wasm_bytes.len()
            );
            eprint!("{}", out.warnings);
        }
        Err(e) => {
            eprintln!("{}", crate::trf!("[rtplus dev] Error de compilación:\n{}", "[rtplus dev] Build error:\n{}", e));
        }
    }
}

/// Directorio a servir. Dentro de un proyecto con `rt.toml` es el más cercano al
/// archivo de entrada que tenga `index.html`, sin salir de la raíz del proyecto;
/// en otro caso, el directorio del propio archivo.
fn find_serve_root(entry_file: &Path) -> PathBuf {
    if let (Some(project_root), Ok(full)) = (
        crate::project::find_project_root(entry_file),
        crate::paths::canonical(entry_file),
    ) {
        return full
            .ancestors()
            .skip(1)
            .take_while(|d| d.starts_with(&project_root))
            .find(|d| d.join("index.html").is_file())
            .map(Path::to_path_buf)
            .unwrap_or(project_root);
    }
    entry_file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

/// Fecha de modificación y tamaño de cada archivo vigilado.
type Snapshot = BTreeMap<PathBuf, (Option<SystemTime>, u64)>;

/// Módulos `.rt` que usa la aplicación y están fuera de la carpeta que se sirve.
fn outside_sources(entry: &Path, root: &Path) -> Vec<PathBuf> {
    let mut diags = crate::diagnostic::Diagnostics::new();
    let (_, sources) = crate::loader::load_program_from_file(entry, &mut diags);
    let root = crate::paths::canonical(root).unwrap_or_else(|_| root.to_path_buf());
    sources
        .into_iter()
        .map(|s| PathBuf::from(s.name))
        .filter(|p| p.is_absolute() && !p.starts_with(&root))
        .collect()
}

fn watch_snapshot(root: &Path, out_dir: &Path, entry: &Path, outside: &[PathBuf]) -> Snapshot {
    let mut snap = Snapshot::new();
    let skip = crate::paths::canonical(out_dir).ok();
    collect_watched(root, skip.as_deref(), &mut snap);
    for p in outside {
        if let Ok(meta) = fs::metadata(p) {
            snap.insert(p.clone(), (meta.modified().ok(), meta.len()));
        }
    }
    // Lo generado no es una edición, aunque la salida sea la propia carpeta servida.
    if let Some(stem) = entry.file_stem().and_then(|s| s.to_str()) {
        for ext in ["mjs", "start.js", "wasm.map"] {
            let made = out_dir.join(format!("{}.{}", stem, ext));
            let made = crate::paths::canonical(&made).unwrap_or(made);
            snap.retain(|p, _| p.file_name() != made.file_name() || crate::paths::canonical(p).ok().as_ref() != Some(&made));
        }
    }
    snap
}

fn collect_watched(dir: &Path, skip: Option<&Path>, snap: &mut Snapshot) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for ent in entries.flatten() {
        let p = ent.path();
        // `file_type` no sigue enlaces simbólicos, así que no hay ciclos.
        if ent.file_type().is_ok_and(|t| t.is_dir()) {
            let name = ent.file_name();
            let name = name.to_string_lossy();
            let ignored = name.starts_with('.') || matches!(&*name, "target" | "node_modules");
            if !ignored && (skip.is_none() || crate::paths::canonical(&p).ok().as_deref() != skip) {
                collect_watched(&p, skip, snap);
            }
        } else if (p.extension().is_some_and(|e| e == "rt")
            || p.file_name().is_some_and(|n| n == "rt.toml")
            || is_watched_asset(&p))
            && let Ok(meta) = fs::metadata(&p) {
                snap.insert(p, (meta.modified().ok(), meta.len()));
            }
    }
}

fn mime_type(path: &Path) -> &'static str {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" => "text/html; charset=utf-8",
        "mjs" | "js" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "wasm" => "application/wasm",
        "map" | "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// Archivos estáticos cuya edición recarga la página.
fn is_watched_asset(path: &Path) -> bool {
    let mime = mime_type(path);
    ["text/", "image/", "application/javascript", "application/json", "application/manifest"]
        .iter()
        .any(|p| mime.starts_with(p))
}

/// Convierte `mi%20foto.png` en `mi foto.png`. `None` si no es un texto UTF-8 válido.
pub(crate) fn percent_decode(url_path: &str) -> Option<String> {
    let bytes = url_path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).filter(|h| bytes[i] == b'%' && h.iter().all(u8::is_ascii_hexdigit));
        if let Some(hex) = hex {
            let hex = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Lo que lee el compilador: el código, y el CSS para avisar de las clases que no están en él.
fn compiled_files(snap: &Snapshot) -> impl Iterator<Item = (&PathBuf, &(Option<SystemTime>, u64))> {
    snap.iter().filter(|(p, _)| {
        p.extension().is_some_and(|e| e == "rt" || e == "css")
            || p.file_name().is_some_and(|n| n == "rt.toml")
    })
}

/// Archivo que responde a `url_path`, o `None` si la ruta intenta salir de `root` o el archivo
/// no se debe servir.
fn resolve_file(root: &Path, url_path: &str, preview: bool) -> Option<PathBuf> {
    let rel = Path::new(url_path.trim_start_matches('/'));
    if !rel.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
        return None;
    }
    let mut candidates = vec![root.to_path_buf()];
    if !preview {
        let project_root = crate::project::project_root_from(root);
        let base = project_root.as_deref().unwrap_or(root);
        let config = ProjectConfig::load(base).ok().flatten().map(|(config, _)| config).unwrap_or_default();
        candidates.extend(config.public_dirs(base));
    }
    for base in candidates {
        let target = base.join(rel);
        let target = if url_path.ends_with('/') {
            target.join("index.html")
        } else {
            target
        };
        if can_serve(&base, &target) {
            return Some(target);
        }
    }
    None
}

/// Un enlace simbólico no sirve lo que está fuera del proyecto: la página de un proyecto ajeno
/// podría leerlo y enviarlo. Tampoco se sirve lo oculto (`.env`, `.git`), salvo `.well-known`.
fn can_serve(root: &Path, target: &Path) -> bool {
    let (Ok(root), Ok(file)) = (crate::paths::canonical(root), crate::paths::canonical(target)) else {
        return false;
    };
    let project = crate::project::project_root_from(&root);
    let inside = file.strip_prefix(&root).ok().or_else(|| file.strip_prefix(project?).ok());
    let hidden = |c: Component| {
        let name = c.as_os_str().to_string_lossy();
        name.starts_with('.') && name != ".well-known"
    };
    file.is_file() && inside.is_some_and(|rel| !rel.components().any(hidden))
}

/// Rutas del lado del cliente (`/productos`): sin extensión y fuera de `/api`.
/// Los archivos inexistentes y la API siguen respondiendo 404.
fn is_client_route(method: &str, url_path: &str) -> bool {
    let last = url_path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    matches!(method, "GET" | "HEAD")
        && !last.contains('.')
        && url_path != "/api"
        && !url_path.starts_with("/api/")
}

/// En rutas anidadas (`/productos/7`), las URL relativas de `index.html` deben
/// resolverse desde la raíz y no desde `/productos/`.
fn inject_root_base(html: &mut String) {
    let lower = html.to_ascii_lowercase();
    if lower.contains("<base") {
        return;
    }
    if let Some(pos) = lower.find("<head>") {
        html.insert_str(pos + "<head>".len(), "<base href=\"/\">");
    }
}

/// La regla de prefijo más largo que cubre `url_path`.
fn proxy_rule<'a>(proxy: &'a [ProxyRule], url_path: &str) -> Option<&'a ProxyRule> {
    proxy
        .iter()
        .filter(|r| {
            url_path
                .strip_prefix(r.prefix.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/') || r.prefix.ends_with('/'))
        })
        .max_by_key(|r| r.prefix.len())
}

/// Lee las cabeceras hasta la línea vacía. `None` si la conexión se corta antes.
fn read_headers(reader: &mut impl BufRead) -> io::Result<Option<Vec<Vec<u8>>>> {
    const MAX: u64 = 256 * 1024;
    let mut reader = reader.take(MAX);
    let mut headers = Vec::new();
    loop {
        let mut line = Vec::new();
        reader.read_until(b'\n', &mut line)?;
        if !line.ends_with(b"\n") {
            return Ok(None);
        }
        if line == b"\r\n" || line == b"\n" {
            return Ok(Some(headers));
        }
        headers.push(line);
    }
}

fn header_is(line: &[u8], name: &str) -> bool {
    line.iter().position(|b| *b == b':').is_some_and(|i| line[..i].eq_ignore_ascii_case(name.as_bytes()))
}

/// Copia lo que vaya llegando sin esperar a llenar el búfer, para que pasen los SSE.
fn pump(from: &mut impl Read, to: &mut impl Write) -> io::Result<()> {
    let mut buf = [0u8; 16 * 1024];
    loop {
        match from.read(&mut buf) {
            Ok(0) => return Ok(()),
            Ok(n) => to.write_all(&buf[..n])?,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Reenvía la petición a `rule` y devuelve su respuesta tal cual. Cada conexión lleva una sola
/// petición; un WebSocket queda abierto en los dos sentidos.
fn forward(
    mut client: TcpStream,
    mut reader: BufReader<TcpStream>,
    rule: &ProxyRule,
    method: &str,
    target: &str,
) -> io::Result<()> {
    let Some(headers) = read_headers(&mut reader)? else {
        return Ok(());
    };
    let mut server = match TcpStream::connect(rule.host.as_str()) {
        Ok(s) => s,
        Err(e) => {
            let text = crate::trf!("rtplus dev: no se pudo conectar con http://{}: {}\n", "rtplus dev: could not connect to http://{}: {}\n", rule.host, e);
            eprint!("[rtplus dev] {} {}: {}", method, target, text);
            return write!(
                client,
                "HTTP/1.1 502 Bad Gateway\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                text.len(),
                text
            );
        }
    };

    let upgrade = headers.iter().any(|h| header_is(h, "upgrade"));
    let hop = |h: &[u8]| ["connection", "keep-alive", "proxy-connection"].iter().any(|n| header_is(h, n));
    let connection = if upgrade { "Upgrade" } else { "close" };
    let mut head = format!("{} {}{} HTTP/1.1\r\n", method, rule.base, target).into_bytes();
    head.extend(headers.iter().filter(|h| !hop(h)).flatten());
    head.extend(format!("Connection: {}\r\n\r\n", connection).into_bytes());
    server.write_all(&head)?;

    let mut body_to = server.try_clone()?;
    thread::spawn(move || {
        let _ = pump(&mut reader, &mut body_to);
        let _ = body_to.shutdown(Shutdown::Write);
    });

    let result = relay_response(&server, &mut client);
    // Despierta al otro hilo, que puede seguir esperando al navegador.
    let _ = server.shutdown(Shutdown::Both);
    let _ = client.shutdown(Shutdown::Both);
    result
}

fn relay_response(server: &TcpStream, client: &mut TcpStream) -> io::Result<()> {
    let mut reader = BufReader::new(server);
    loop {
        let Some(headers) = read_headers(&mut reader)? else {
            return Ok(());
        };
        let status = headers.first().map(|l| String::from_utf8_lossy(l).into_owned()).unwrap_or_default();
        let status = status.split_whitespace().nth(1).unwrap_or("").to_string();
        let mut head: Vec<u8> = Vec::new();
        for h in &headers {
            if status == "101" || !(header_is(h, "connection") || header_is(h, "keep-alive")) {
                head.extend(h);
            }
        }
        // Las respuestas 1xx van antes de la de verdad, salvo la que abre un WebSocket.
        let interim = status.starts_with('1') && status != "101";
        if !interim && status != "101" {
            head.extend(b"Connection: close\r\n");
        }
        head.extend(b"\r\n");
        client.write_all(&head)?;
        if !interim {
            return pump(&mut reader, client);
        }
    }
}

fn handle_client(mut stream: TcpStream, root: &Path, generation: Option<Arc<AtomicU64>>, proxy: &[ProxyRule], security: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).is_err() {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path_str = parts.next().unwrap_or("/");
    let raw_path = path_str.split('?').next().unwrap_or("/");
    let decoded = percent_decode(raw_path);
    let clean = decoded.as_deref().unwrap_or(raw_path);

    if let Some(rule) = proxy_rule(proxy, raw_path) {
        let _ = forward(stream, reader, rule, method, path_str);
        return;
    }

    if let Some(generation) = &generation {
        if clean == "/__rt_reload" {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n",
            );
            let mut seen = generation.load(Ordering::SeqCst);
            loop {
                thread::sleep(Duration::from_millis(300));
                let cur = generation.load(Ordering::SeqCst);
                if cur != seen {
                    seen = cur;
                    if stream.write_all(b"data: reload\n\n").is_err() {
                        break;
                    }
                    let _ = stream.flush();
                }
            }
            return;
        }

        // En un archivo aparte, porque la política de seguridad bloquea el código escrito en la página.
        if clean == "/__rt_reload.js" {
            let body = "new EventSource('/__rt_reload').onmessage=()=>location.reload();";
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/javascript; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n{}",
                body.len(),
                body
            );
            return;
        }
    }

    let mut accept_gzip = false;
    loop {
        let mut hline = String::new();
        if reader.read_line(&mut hline).is_err() || hline.trim().is_empty() {
            break;
        }
        if let Some((name, val)) = hline.split_once(':')
            && name.trim().eq_ignore_ascii_case("accept-encoding")
            && val.to_ascii_lowercase().contains("gzip")
        {
            accept_gzip = true;
        }
    }

    let preview = generation.is_none();
    let mut found = resolve_file(root, clean, preview).and_then(|t| fs::read(&t).ok().map(|b| (t, b)));
    let mut status_line = "200 OK";
    let mut nested_route = false;
    if found.is_none() && is_client_route(method, clean) {
        if preview && let Some(not_found) = resolve_file(root, "/404.html", true).and_then(|t| fs::read(&t).ok().map(|b| (t, b))) {
            found = Some(not_found);
            status_line = "404 Not Found";
        } else {
            found = resolve_file(root, "/", preview).and_then(|t| fs::read(&t).ok().map(|b| (t, b)));
            nested_route = clean.trim_start_matches('/').contains('/');
        }
    }

    match found {
        Some((target, mut body)) => {
            let mime = mime_type(&target);
            let mut gzip_hdr = "";
            if mime.starts_with("text/html") && !preview {
                // Recarga automática al cambiar un archivo
                if let Ok(mut html) = String::from_utf8(body.clone()) {
                    if nested_route {
                        inject_root_base(&mut html);
                    }
                    let snippet = "<script src=\"/__rt_reload.js\"></script>";
                    if let Some(pos) = html.rfind("</body>") {
                        html.insert_str(pos, snippet);
                    } else {
                        html.push_str(snippet);
                    }
                    body = html.into_bytes();
                }
            } else if accept_gzip {
                let gz_path = PathBuf::from(format!("{}.gz", target.display()));
                if let Ok(gz_bytes) = fs::read(&gz_path) {
                    body = gz_bytes;
                    gzip_hdr = "Content-Encoding: gzip\r\nVary: Accept-Encoding\r\n";
                }
            }
            let hdr = format!(
                "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}Cache-Control: no-store\r\n{}\r\n",
                status_line,
                mime,
                body.len(),
                gzip_hdr,
                security
            );
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(&body);
        }
        None => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\n\r\nNot Found");
        }
    }
}
