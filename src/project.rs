use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::codegen::bridge_en;
use crate::codegen::js_bridge::{self, JsFile};
use crate::codegen::stops::content_version;
use crate::codegen::text_ops::Features;
use crate::codegen::wasm_binary::{self, CompileOptions, Target, WasmFlags};
use crate::codegen::wasm_gc;
use crate::diagnostic::Diagnostics;
use crate::lexer::{self, TokenKind};
use crate::loader;
use crate::manifest::{self, Entry};
use crate::opt;
use crate::sema;
use crate::security::{self, DeployTarget, SecurityConfig};
use crate::span::display_names;

/// Rutas que `rtplus dev` reenvía a otro servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyRule {
    /// Inicio de la ruta, como `/api`.
    pub prefix: String,
    /// Dirección y puerto: `127.0.0.1:3000`.
    pub host: String,
    /// Ruta que se antepone a la original; vacía casi siempre.
    pub base: String,
}

impl ProxyRule {
    fn parse(prefix: &str, target: &str) -> Result<Self, String> {
        if !prefix.starts_with('/') {
            return Err(crate::trf!("la ruta '{}' de proxy debe empezar por '/'", "the proxy path '{}' must start with '/'", prefix));
        }
        let Some(rest) = target.strip_prefix("http://") else {
            return Err(crate::trf!("el destino '{}' de proxy debe empezar por 'http://'", "the proxy target '{}' must start with 'http://'", target));
        };
        let (host, base) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let port = host.rsplit_once(':').filter(|(h, _)| !h.is_empty() && !h.ends_with(':'));
        let valid = !host.is_empty()
            && !rest.contains(|c: char| c.is_whitespace() || matches!(c, '@' | '?' | '#'))
            && port.map_or(!host.contains(':') || host.ends_with(']'), |(_, p)| p.parse::<u16>().is_ok());
        if !valid {
            return Err(crate::trf!("destino de proxy inválido '{}'", "invalid proxy target '{}'", target));
        }
        let has_port = port.is_some_and(|(h, _)| !h.contains(':') || h.ends_with(']'));
        Ok(Self {
            prefix: prefix.to_string(),
            host: if has_port { host.to_string() } else { format!("{}:80", host) },
            base: base.trim_end_matches('/').to_string(),
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellConfig {
    pub entry: String,
    pub wit: Option<String>,
    pub events: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleChunkConfig {
    pub name: String,
    pub entry: String,
    pub route: Option<String>,
    pub component: bool,
}

#[derive(Debug, Clone)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub lang: Option<crate::i18n::Lang>,
    pub entry: String,
    pub out_dir: String,
    /// Carpeta de archivos estáticos (por defecto `public`, con respaldo a `static`).
    pub public_dir: Option<String>,
    pub template: String,
    pub port: u16,
    /// `true` obliga a `build` a no incluir datos de depuración, también en `wasm-gc`.
    pub release: Option<bool>,
    pub proxy: Vec<ProxyRule>,
    /// Tope de memoria del programa, en MB, si se ha elegido.
    pub max_memory: Option<u32>,
    /// `bulk_memory` y `simd`.
    pub features: Features,
    /// `wasm-gc` en lugar de `wasm`.
    pub wasm_gc: bool,
    /// Llamadas de cola, que piden navegadores de 2023 o posteriores.
    pub tail_calls: bool,
    /// `build` genera también `.mjs` y `.start.js`.
    pub js: bool,
    /// `build` genera también archivos `.gz` precomprimidos en `dist/`.
    pub gzip: bool,
    /// `build` genera también `.d.mts`.
    pub dts: bool,
    /// `build` genera también interfaz `.wit` (requiere `wasm_gc = false`).
    pub wit: bool,
    /// `build` genera también binario Component Model `.component.wasm` (requiere `wasm_gc = false`).
    pub component: bool,
    /// Emite la sección estándar WebAssembly `producers` (por defecto `true`).
    pub producer: bool,
    /// Renombra identificadores internos del puente `.mjs` en `build` (`--obfuscate`).
    pub obfuscate: bool,
    /// `build` genera también el mapa con el código fuente.
    pub source_map: bool,
    /// Los avisos son errores.
    pub strict: bool,
    /// Perfil de optimización (`standard`, `size`, `speed`, `extreme`).
    pub optimize: crate::opt::OptLevel,
    /// Plantillas de servidor a generar en `build` (`nginx`, `caddy`, `apache`, `netlify`, `all`).
    pub deploy: Vec<DeployTarget>,
    pub security: SecurityConfig,
    /// Clases de las que no se avisa aunque no tengan CSS. Un `*` al final vale por el resto.
    pub css_ignore: Vec<String>,
    /// Tema del kit, de los de `themes.rs`.
    pub css_theme: Option<String>,
    /// Librerías CSS externas (rutas locales o URLs).
    pub css_libs: Vec<String>,
    /// `[js]`: nombre del módulo y su archivo, desde la carpeta del proyecto.
    pub js_files: Vec<(String, String)>,
    /// Configuración del Shell principal para apps modulares (`[shell]`).
    pub shell: Option<ShellConfig>,
    /// Módulos/chunks independientes cargados bajo demanda (`[[modules]]`).
    pub modules: Vec<ModuleChunkConfig>,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "app".to_string(),
            version: "0.1.0".to_string(),
            lang: None,
            entry: "src/main.rt".to_string(),
            out_dir: "dist".to_string(),
            template: "app".to_string(),
            port: 8080,
            release: None,
            proxy: Vec::new(),
            max_memory: None,
            features: Features::default(),
            wasm_gc: true,
            tail_calls: true,
            js: false,
            gzip: false,
            dts: false,
            wit: false,
            component: false,
            producer: true,
            obfuscate: false,
            public_dir: None,
            source_map: false,
            strict: false,
            optimize: crate::opt::OptLevel::Standard,
            deploy: Vec::new(),
            security: SecurityConfig::default(),
            css_ignore: Vec::new(),
            css_theme: None,
            css_libs: Vec::new(),
            js_files: Vec::new(),
            shell: None,
            modules: Vec::new(),
        }
    }
}

/// Lo que admite `rt.toml`. Las claves de `[dev.proxy]` son rutas.
const KNOWN_KEYS: &[(&str, &[&str])] = &[
    ("package", &["name", "version", "lang", "template", "entry"]),
    ("build", &["entry", "out_dir", "port", "max_memory", "bulk_memory", "simd", "wasm_gc", "tail_calls", "js", "gzip", "dts", "wit", "component", "producer", "obfuscate", "public_dir", "source_map", "release", "optimize", "deploy"]),
    ("check", &["strict"]),
    ("dev", &["port", "proxy"]),
    ("dev.proxy", &[]),
    ("security", &["allow", "csp", "csp_add", "headers"]),
    ("css", &["ignore", "theme", "libs"]),
    ("js", &[]),
    ("shell", &["entry", "wit", "events"]),
    ("modules", &["name", "entry", "route", "component"]),
];

impl ProjectConfig {
    pub fn parse(src: &str) -> Result<Self, String> {
        let at_line = |line: usize, e: String| format!("rt.toml:{}: {}", line, e);
        let mut cfg = Self::default();
        let entries = manifest::entries(src).map_err(|(line, e)| at_line(line, e))?;
        for entry in &entries {
            cfg.set(entry).map_err(|e| at_line(entry.line, e))?;
        }
        if !cfg.modules.is_empty() && cfg.shell.is_none() {
            return Err(crate::i18n::tr("rt.toml: `[[modules]]` requiere definir `[shell]`", "rt.toml: `[[modules]]` requires `[shell]` to be defined").into());
        }
        if let Some(shell) = &cfg.shell && shell.entry.trim().is_empty() {
            return Err("rt.toml: `[shell]` requiere `entry`".into());
        }
        let mut seen_mods = std::collections::HashSet::new();
        for (idx, m) in cfg.modules.iter().enumerate() {
            if m.name.trim().is_empty() || m.entry.trim().is_empty() {
                return Err(crate::trf!("rt.toml: `[[modules]]` #{} requiere `name` y `entry`", "rt.toml: `[[modules]]` #{} requires `name` and `entry`", idx + 1));
            }
            if !seen_mods.insert(m.name.as_str()) {
                return Err(crate::trf!("rt.toml: módulo duplicado '{}' en `[[modules]]`", "rt.toml: duplicate module '{}' in `[[modules]]`", m.name));
            }
        }
        // Estas claves admiten también su sección antigua; con las dos, una se ignoraría.
        for (key, home) in [("entry", "build"), ("port", "dev")] {
            let mut places = entries.iter().filter(|e| {
                e.key == key
                    && e.section != "dev.proxy"
                    && e.section != "shell"
                    && !e.section.starts_with("modules#")
            });
            if let (Some(first), Some(second)) = (places.next(), places.next()) {
                return Err(at_line(second.line, crate::trf!("'{}' ya está en la línea {}: deja solo la de [{}]", "'{}' is already on line {}: leave only the one in [{}]", key, first.line, home)));
            }
        }
        Ok(cfg)
    }

    fn set(&mut self, entry: &Entry) -> Result<(), String> {
        let (section, key, value) = (entry.section.as_str(), entry.key.as_str(), entry.value.as_str());
        let text = || manifest::text(value);
        // Los números y los sí o no se admiten también entre comillas.
        let plain = || if value.starts_with(['"', '\'']) { text() } else { Ok(value.to_string()) };
        match (section, key) {
            ("dev", "proxy") => {
                let table = value
                    .strip_prefix('{')
                    .and_then(|v| v.strip_suffix('}'))
                    .ok_or(crate::i18n::tr("proxy debe ser { \"/ruta\" = \"http://servidor\" }", "proxy must be { \"/path\" = \"http://server\" }"))?;
                for item in manifest::split_items(table) {
                    let (prefix, target) = manifest::pair(item)
                        .ok_or_else(|| crate::trf!("se esperaba \"/ruta\" = \"http://servidor\" y hay '{}'", "expected \"/path\" = \"http://server\", found '{}'", item))?;
                    self.add_proxy(&prefix, target)?;
                }
            }
            ("dev.proxy", _) => self.add_proxy(key, value)?,
            ("package", "name") => self.name = text()?,
            ("package", "version") => self.version = text()?,
            ("package", "lang") => {
                let raw = text()?;
                self.lang = Some(
                    crate::i18n::parse_lang(&raw)
                        .ok_or_else(|| crate::trf!("idioma inválido '{}': usa 'es' o 'en'", "invalid language '{}': use 'es' or 'en'", raw))?,
                );
            }
            ("package", "template") => self.template = text()?,
            ("build" | "package", "entry") => self.entry = text()?,
            ("build", "out_dir") => self.out_dir = text()?,
            ("build", "public_dir") => self.public_dir = Some(text()?),
            ("build", "deploy") => {
                let list = value
                    .strip_prefix('[')
                    .and_then(|v| v.strip_suffix(']'))
                    .ok_or(crate::i18n::tr("deploy debe ser una lista, como [\"nginx\", \"caddy\"]", "deploy must be a list, such as [\"nginx\", \"caddy\"]"))?;
                for item in manifest::split_items(list) {
                    for target in DeployTarget::parse_many(&manifest::text(item)?)? {
                        if !self.deploy.contains(&target) {
                            self.deploy.push(target);
                        }
                    }
                }
            }
            ("build", "optimize") => {
                self.optimize = match text()?.as_str() {
                    "standard" => crate::opt::OptLevel::Standard,
                    "size" => crate::opt::OptLevel::Size,
                    "speed" => crate::opt::OptLevel::Speed,
                    "extreme" => crate::opt::OptLevel::Extreme,
                    other => {
                        return Err(crate::trf!(
                            "optimize inválido '{}': usa \"standard\", \"size\", \"speed\" o \"extreme\"",
                            "invalid optimize '{}': use \"standard\", \"size\", \"speed\" or \"extreme\"",
                            other
                        ));
                    }
                };
            }
            ("dev" | "build", "port") => {
                self.port = plain()?.parse().map_err(|_| crate::trf!("puerto inválido '{}'", "invalid port '{}'", value))?;
            }
            ("build", "max_memory") => {
                let mb = plain()?.parse().ok().filter(|mb| (16..=4095).contains(mb));
                self.max_memory = Some(mb.ok_or_else(|| {
                    crate::trf!("max_memory debe ser un número de MB entre 16 y 4095 y hay '{}'", "max_memory must be a number of MB between 16 and 4095, found '{}'", value)
                })?);
            }
            ("build", "bulk_memory" | "simd" | "wasm_gc" | "tail_calls" | "js" | "gzip" | "dts" | "wit" | "component" | "producer" | "obfuscate" | "source_map" | "release")
            | ("check", "strict") => {
                let on = plain()?.parse().map_err(|_| crate::trf!("booleano inválido '{}'", "invalid boolean '{}'", value))?;
                match key {
                    "bulk_memory" => self.features.bulk_memory = on,
                    "simd" => self.features.simd = on,
                    "wasm_gc" => self.wasm_gc = on,
                    "tail_calls" => self.tail_calls = on,
                    "js" => self.js = on,
                    "gzip" => self.gzip = on,
                    "dts" => self.dts = on,
                    "wit" => self.wit = on,
                    "component" => self.component = on,
                    "producer" => self.producer = on,
                    "obfuscate" => self.obfuscate = on,
                    "source_map" => self.source_map = on,
                    "strict" => self.strict = on,
                    _ => self.release = Some(on),
                }
            }
            ("security", "allow") => self.security.set(key, value)?,
            ("security", "headers") => self.security.set(key, &plain()?)?,
            ("security", "csp" | "csp_add") => self.security.set(key, &text()?)?,
            ("js", "rt") => return Err(crate::i18n::tr("'rt' es el módulo de RT+: usa otro nombre en [js]", "'rt' is the RT+ module: use another name in [js]").to_string()),
            ("js", _) => {
                let file = text()?;
                if !file.ends_with(".js") && !file.ends_with(".mjs") {
                    return Err(crate::trf!("'{}' debe ser un archivo .js o .mjs del proyecto", "'{}' must be a .js or .mjs file of the project", file));
                }
                self.js_files.push((key.to_string(), file));
            }
            ("css", "ignore") => {
                let list = value
                    .strip_prefix('[')
                    .and_then(|v| v.strip_suffix(']'))
                    .ok_or(crate::i18n::tr("ignore debe ser una lista de clases, como [\"mi-clase\"]", "ignore must be a list of classes, such as [\"my-class\"]"))?;
                self.css_ignore = manifest::split_items(list).into_iter().map(manifest::text).collect::<Result<_, _>>()?;
            }
            ("css", "theme") => {
                let name = text()?;
                crate::themes::css(&name)?;
                self.css_theme = Some(name);
            }
            ("css", "libs") => {
                let list = value
                    .strip_prefix('[')
                    .and_then(|v| v.strip_suffix(']'))
                    .ok_or(crate::i18n::tr("libs debe ser una lista de rutas o URLs, como [\"/vendor/estilo.css\"]", "libs must be a list of paths or URLs, such as [\"/vendor/style.css\"]"))?;
                for item in manifest::split_items(list).into_iter().map(manifest::text) {
                    let url = item?;
                    if !url.starts_with('/')
                        && !url.starts_with("./")
                        && !url.starts_with("https://")
                        && !url.starts_with("http://")
                    {
                        return Err(crate::trf!(
                            "'{}' en [css] libs debe empezar por '/', './', 'https://' o 'http://'",
                            "'{}' in [css] libs must start with '/', './', 'https://' or 'http://'",
                            url
                        ));
                    }
                    if let Some(origin) = Self::css_origin(&url) {
                        self.security.allow_css_origin(&origin);
                    }
                    self.css_libs.push(url);
                }
            }
            ("shell", "entry" | "wit" | "events") => {
                let shell = self.shell.get_or_insert_with(ShellConfig::default);
                match key {
                    "entry" => shell.entry = text()?,
                    "wit" => shell.wit = Some(text()?),
                    _ => {
                        let list = value
                            .strip_prefix('[')
                            .and_then(|s| s.strip_suffix(']'))
                            .ok_or_else(|| crate::i18n::tr("events debe ser una lista [...]", "events must be a list [...]").to_string())?;
                        for item in manifest::split_items(list) {
                            shell.events.push(manifest::text(item)?);
                        }
                    }
                }
            }
            (sec, "name" | "entry" | "route" | "component") if sec.starts_with("modules#") => {
                let idx: usize = sec["modules#".len()..].parse().map_err(|_| crate::i18n::tr("índice de módulo inválido", "invalid module index").to_string())?;
                while self.modules.len() <= idx {
                    self.modules.push(ModuleChunkConfig::default());
                }
                let m = &mut self.modules[idx];
                match key {
                    "name" => m.name = text()?,
                    "entry" => m.entry = text()?,
                    "route" => m.route = Some(text()?),
                    _ => {
                        m.component = plain()?
                            .parse()
                            .map_err(|_| crate::trf!("booleano inválido '{}'", "invalid boolean '{}'", value))?;
                    }
                }
            }
            _ => return Err(manifest::unknown(section, key, KNOWN_KEYS)),
        }
        Ok(())
    }

    fn add_proxy(&mut self, prefix: &str, target: &str) -> Result<(), String> {
        let rule = ProxyRule::parse(prefix, &manifest::text(target)?)?;
        if self.proxy.iter().any(|r| r.prefix == rule.prefix) {
            return Err(crate::trf!("la ruta '{}' de proxy está repetida", "the proxy path '{}' is repeated", prefix));
        }
        self.proxy.push(rule);
        Ok(())
    }

fn css_origin(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .filter(|h| !h.is_empty() && h.is_ascii() && !h.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, ';' | ',' | '\'' | '"' | '@')))?;
    Some(format!("{}://{}", scheme, host))
}

    pub fn is_modular(&self) -> bool {
        self.shell.is_some() || !self.modules.is_empty()
    }

    /// Archivo de `entry`, con `dir` delante. Un proyecto ajeno no debe hacer que se lea uno de fuera.
    pub fn entry_path(&self, dir: &Path) -> Result<PathBuf, String> {
        let entry = self
            .shell
            .as_ref()
            .filter(|_| self.entry == "src/main.rt")
            .map_or(self.entry.as_str(), |s| s.entry.as_str());
        let path = dir.join(entry);
        let fail = |why: &str| Err(crate::trf!("{}: la entrada '{}' {}", "{}: the entry '{}' {}", dir.join("rt.toml").display(), entry, why));
        let root = crate::paths::canonical(if dir.as_os_str().is_empty() { Path::new(".") } else { dir });
        match (crate::paths::canonical(&path), root) {
            (Ok(file), Ok(root)) if !file.starts_with(&root) => fail(crate::i18n::tr("está fuera de la carpeta del proyecto", "is outside the project folder")),
            (Ok(file), _) if file.is_file() => Ok(path),
            _ => fail(crate::i18n::tr("no existe o no es un archivo: corrige entry en [build]", "does not exist or is not a file: fix entry in [build]")),
        }
    }

    /// Archivos de `[js]` que usa el programa, vistos desde `out_dir`, que ya existe. El error dice
    /// por qué no puede arrancar solo.
    pub fn js_for(&self, dir: &Path, out_dir: &Path, foreign: &[String]) -> Result<Vec<JsFile>, String> {
        let real = |p: &Path| crate::paths::canonical(if p.as_os_str().is_empty() { Path::new(".") } else { p }).map_err(|e| format!("{}: {}", p.display(), e));
        foreign
            .iter()
            .map(|module| {
                let Some((_, file)) = self.js_files.iter().find(|(name, _)| name == module) else {
                    return Err(crate::trf!(
                        "el programa usa funciones de JavaScript de '{module}': di cuál es su archivo en la sección [js] de rt.toml, como {module} = \"js/{module}.js\", o carga la página con loadRtModule y extraImports",
                        "the program uses JavaScript functions from '{module}': say which file it is in the [js] section of rt.toml, such as {module} = \"js/{module}.js\", or load the page with loadRtModule and extraImports"
                    ));
                };
                let fail = |why: &str| crate::trf!("el archivo '{file}' de [js] en rt.toml {why}", "file '{file}' of [js] in rt.toml {why}");
                let path = match crate::paths::canonical(dir.join(file)) {
                    Ok(path) if !path.starts_with(real(dir)?) => return Err(fail(crate::i18n::tr("está fuera de la carpeta del proyecto", "is outside the project folder"))),
                    Ok(path) if path.is_file() => path,
                    _ => return Err(fail(crate::i18n::tr("no existe", "does not exist"))),
                };
                let body = fs::read(&path).map_err(|e| fail(&crate::trf!("no se pudo leer: {e}", "could not be read: {e}")))?;
                let out = real(out_dir)?;
                let shared = path.components().zip(out.components()).take_while(|(a, b)| a == b).count();
                let up = out.components().count() - shared;
                let down: Vec<_> = path.components().skip(shared).map(|c| c.as_os_str().to_string_lossy()).collect();
                let start = if up == 0 { "./".to_string() } else { "../".repeat(up) };
                Ok(JsFile { module: module.clone(), path: start + &down.join("/"), version: content_version(&[&body]) })
            })
            .collect()
    }

    /// Carpetas cuyos archivos se publican tal cual, por orden de preferencia.
    pub fn public_dirs(&self, root: &Path) -> Vec<PathBuf> {
        match &self.public_dir {
            Some(custom) => vec![root.join(custom)],
            None => vec![root.join("public"), root.join("static")],
        }
    }

    /// Como `js_for`, pero copia los módulos `[js]`, y los archivos del proyecto que importan,
    /// dentro de `<out_dir>/js/` para que `dist/` sea autocontenido al publicarlo.
    pub fn bundle_js_for(
        &self,
        dir: &Path,
        out_dir: &Path,
        foreign: &[String],
    ) -> Result<Vec<JsFile>, String> {
        let mut items = self.js_for(dir, out_dir, foreign)?;
        let real = |p: &Path| crate::paths::canonical(p).map_err(|e| format!("{}: {}", p.display(), e));
        let root = real(if dir.as_os_str().is_empty() { Path::new(".") } else { dir })?;
        let out = real(out_dir)?;
        // La ruta canónica de cada módulo que hay que copiar; los que ya están en `out_dir`, no.
        let mut entries = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let Some((_, file)) = self.js_files.iter().find(|(name, _)| name == &item.module) else {
                continue;
            };
            let path = real(&root.join(file))?;
            if !path.starts_with(&out) {
                entries.push((i, path));
            }
        }
        let public = self.public_dirs(&root);
        let in_public = |path: &Path, spec: &str| {
            let folder = path.parent().and_then(|p| p.strip_prefix(&root).ok()).unwrap_or(Path::new(""));
            public.iter().any(|p| [folder, Path::new("js")].iter().any(|f| p.join(without_dots(&f.join(spec))).is_file()))
        };
        let mut files: Vec<PathBuf> = Vec::new();
        let mut pending: Vec<PathBuf> = entries.iter().map(|(_, path)| path.clone()).collect();
        while let Some(path) = pending.pop() {
            if files.contains(&path) {
                continue;
            }
            for spec in imported_files(&path) {
                let target = path.parent().unwrap_or(&root).join(&spec);
                match crate::paths::canonical(&target) {
                    Ok(found) if found.is_file() && found.starts_with(&root) => pending.push(found),
                    // Un archivo de `public/` llega a su sitio por su cuenta.
                    _ if in_public(&path, &spec) => {}
                    _ => eprintln!("{}", crate::trf!(
                        "Aviso: '{}' importa '{}', que no está en la carpeta del proyecto: no se copia a '{}' y la página no podrá cargarlo",
                        "Warning: '{}' imports '{}', which is not in the project folder: it is not copied to '{}' and the page will not be able to load it",
                        slashes(path.strip_prefix(&root).unwrap_or(&path)),
                        spec,
                        out_dir.display()
                    )),
                }
            }
            files.push(path);
        }
        // Se copian desde la carpeta que los contiene a todos: las direcciones relativas entre
        // ellos siguen valiendo, y dos archivos con el mismo nombre no se pisan.
        let Some(mut base) = files.first().and_then(|p| p.parent()).map(Path::to_path_buf) else {
            return Ok(items);
        };
        while !files.iter().all(|p| p.starts_with(&base)) {
            base.pop();
        }
        for path in &files {
            let dst = out_dir.join("js").join(path.strip_prefix(&base).unwrap_or(path));
            let copied = fs::create_dir_all(dst.parent().unwrap_or(out_dir)).and_then(|()| fs::copy(path, &dst));
            copied.map_err(|e| crate::trf!("no se pudo copiar '{}': {}", "could not copy '{}': {}", dst.display(), e))?;
        }
        for (i, path) in entries {
            items[i].path = format!("./js/{}", slashes(path.strip_prefix(&base).unwrap_or(&path)));
        }
        Ok(items)
    }

    /// Lo que `rt.toml` pide y `target` no hace.
    pub fn ignored_by(&self, target: Target) -> Option<&'static str> {
        let _ = target;
        None
    }

    /// Lo que `rt.toml` decide sobre el programa. `release`, `js`, `dts` y `source_map` los aplica solo `build`.
    pub fn compile_options(&self) -> CompileOptions {
        CompileOptions {
            target: if self.wasm_gc { Target::WasmGc } else { Target::Wasm },
            features: self.features,
            tail_calls: self.tail_calls,
            max_memory: self.max_memory.unwrap_or(wasm_binary::DEFAULT_MAX_MEMORY),
            allow_html: self.security.allow_html,
            allow_memory: self.security.allow_memory,
            strict: self.strict,
            optimize: self.optimize,
            producer: self.producer,
            obfuscate: self.obfuscate,
            js_modules: self.js_files.iter().map(|(name, _)| name.clone()).collect(),
            ..CompileOptions::default()
        }
    }

    pub fn load(dir: &Path) -> Result<Option<(Self, PathBuf)>, String> {
        let toml_path = dir.join("rt.toml");
        if !toml_path.exists() {
            return Ok(None);
        }
        let src = fs::read_to_string(&toml_path)
            .map_err(|e| crate::trf!("no se pudo leer '{}': {}", "could not read '{}': {}", toml_path.display(), e))?;
        let cfg = Self::parse(&src).map_err(|e| {
            // `parse` nombra el archivo sin su carpeta.
            e.replacen("rt.toml", &toml_path.display().to_string(), 1)
        })?;
        Ok(Some((cfg, toml_path)))
    }

    /// Configuración del proyecto que contiene `entry` y su carpeta raíz, relativa si es la
    /// actual.
    pub fn for_entry(entry: &Path) -> Result<Option<(Self, PathBuf)>, String> {
        let Some(root) = find_project_root(entry) else {
            return Ok(None);
        };
        let cwd = std::env::current_dir().and_then(crate::paths::canonical).ok();
        let root = if cwd.as_ref() == Some(&root) { PathBuf::new() } else { root };
        Ok(Self::load(&root)?.map(|(cfg, _)| (cfg, root)))
    }
}

/// Una ruta relativa como se escribe en una dirección web.
fn slashes(path: &Path) -> String {
    path.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// Resuelve `.` y `..` sin mirar el disco: la carpeta que se deja con `..` puede no existir.
fn without_dots(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

/// Archivos que un módulo de JavaScript pide con una dirección relativa: `from "./x.js"`,
/// `import "./x.js"`, `import("./x.js")` y `new URL("./x.wasm", import.meta.url)`.
fn imported_files(path: &Path) -> Vec<String> {
    let is_js = path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e, "js" | "mjs"));
    let Some(text) = is_js.then(|| fs::read_to_string(path).ok()).flatten() else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for quote in ['"', '\'', '`'] {
        for (at, _) in text.match_indices(quote) {
            let rest = &text[at + 1..];
            if !rest.starts_with("./") && !rest.starts_with("../") {
                continue;
            }
            let line = text[..at].rsplit('\n').next().unwrap_or_default().trim_start();
            if line.starts_with("//") || line.starts_with('*') || line.starts_with("/*") {
                continue;
            }
            let before = text[..at].trim_end();
            let call = before.strip_suffix('(').map(str::trim_end);
            let asks = match call {
                Some(call) => ends_with_word(call, "import") || ends_with_word(call, "URL"),
                None => ends_with_word(before, "from") || ends_with_word(before, "import"),
            };
            let Some(end) = rest.find([quote, '\n']).filter(|_| asks) else {
                continue;
            };
            let spec = rest[..end].split(['?', '#']).next().unwrap_or_default();
            // `${…}` se decide al ejecutar.
            if !spec.contains("${") && !spec.ends_with('/') && !found.iter().any(|f| f == spec) {
                found.push(spec.to_string());
            }
        }
    }
    found
}

fn ends_with_word(text: &str, word: &str) -> bool {
    text.strip_suffix(word)
        .is_some_and(|head| !head.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '.')))
}

/// Opciones de compilación que da el `rt.toml` del proyecto de `entry`, o las normales.
pub fn options_for(entry: &Path) -> Result<CompileOptions, String> {
    Ok(ProjectConfig::for_entry(entry)?.map(|(c, _)| c).unwrap_or_default().compile_options())
}

/// Raíz del proyecto (directorio con `rt.toml`) más cercana que contiene `entry`.
pub fn find_project_root(entry: &Path) -> Option<PathBuf> {
    project_root_from(crate::paths::canonical(entry).ok()?.parent()?)
}

/// Raíz del proyecto que contiene la carpeta `dir`, o que es ella misma.
pub fn project_root_from(dir: &Path) -> Option<PathBuf> {
    crate::paths::canonical(dir)
        .ok()?
        .ancestors()
        .find(|d| d.join("rt.toml").is_file())
        .map(Path::to_path_buf)
}

/// Convierte un nombre de proyecto en un identificador válido para `module`.
fn module_ident(name: &str) -> String {
    let mut ident: String = name
        .chars()
        .map(|c| if lexer::is_ident_continue(c) { c } else { '_' })
        .collect();
    if !ident.starts_with(lexer::is_ident_start) {
        ident.insert(0, '_');
    }
    // Una palabra reservada o un `_` suelto tampoco valen.
    let tokens = lexer::tokenize(&ident, &mut Diagnostics::new());
    if !matches!(tokens[0].kind, TokenKind::Ident(_)) {
        ident.push_str("_lib");
    }
    ident
}

pub fn create_new_project(base_dir: &Path, name: &str, template: &str) -> Result<PathBuf, String> {
    if template != "app" && template != "lib" {
        return Err(crate::trf!(
            "plantilla desconocida '{}': usa 'app' o 'lib'",
            "unknown template '{}': use 'app' or 'lib'",
            template
        ));
    }
    let proj_dir = base_dir.join(name);
    // `apps/tienda` crea las carpetas, pero el proyecto se llama `tienda`.
    let Some(name) = Path::new(name).file_name().and_then(|n| n.to_str()) else {
        return Err(crate::trf!("'{}' no sirve como nombre de proyecto", "'{}' is not valid as a project name", name));
    };
    if proj_dir.exists() {
        return Err(crate::trf!("el directorio '{}' ya existe", "directory '{}' already exists", proj_dir.display()));
    }
    let src_dir = proj_dir.join("src");
    fs::create_dir_all(&src_dir)
        .map_err(|e| crate::trf!("no se pudo crear '{}': {}", "could not create '{}': {}", src_dir.display(), e))?;

    let entry = if template == "app" {
        "src/main.rt"
    } else {
        "src/lib.rt"
    };
    let app_build_opts = if template == "app" {
        "js = true\n"
    } else {
        "# js = true\n"
    };
    let en = crate::i18n::is_en();
    let app_extra_sections = if template == "app" {
        if en {
            "\
[dev]
port = 8080

# Forward API routes during `rtplus dev` to avoid CORS issues:
# [dev.proxy]
# \"/api\" = \"http://127.0.0.1:3000\"

[css]
# `std/kit` theme (\"light\", \"dark\", \"corporate\" or \"bootstrap\"):
# theme = \"light\"
# External CSS classes that the compiler should not flag as unknown:
# ignore = [\"my-class\"]
# External CSS libraries (local files or CDN URLs; automatically opens their CSP origin):
# libs = [\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css\"]

[security]
# The browser blocks anything not from this origin. To allow another:
# csp_add = \"connect-src https://api.example.com\"
# Special permissions when a module needs them: \"html\", \"memory\".
# allow = [\"html\"]
# Omit generating `dist/_headers` (OWASP security headers for static hosting):
# headers = false
csp = \"strict\"

# External JavaScript libraries imported from RT+:
# [js]
# map = \"js/map.js\"

# Optional modular mode (Micro-Frontends with lazy loading and isolated chunks):
# [shell]
# entry = \"src/shell.rt\"
# events = [\"session:updated\"]
# [[modules]]
# name = \"invoices\"
# entry = \"src/modules/invoices.rt\"
# route = \"/invoices\"
"
        } else {
            "\
[dev]
port = 8080

# Reenvía rutas de API durante `rtplus dev` para evitar problemas de CORS:
# [dev.proxy]
# \"/api\" = \"http://127.0.0.1:3000\"

[css]
# Tema de `std/kit` (\"light\", \"dark\", \"corporate\" o \"bootstrap\"):
# theme = \"light\"
# Clases CSS externas que el compilador no debe marcar como desconocidas:
# ignore = [\"mi-clase\"]
# Librerías CSS externas (locales o URLs CDN; abre automáticamente su origen en CSP):
# libs = [\"https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css\"]

[security]
# El navegador bloquea lo que no venga de este sitio. Para permitir otro:
# csp_add = \"connect-src https://api.ejemplo.com\"
# Permisos especiales cuando un módulo los necesita: \"html\", \"memory\".
# allow = [\"html\"]
# Desactivar la generación de `dist/_headers` (cabeceras OWASP para hosting estático):
# headers = false
csp = \"strict\"

# Bibliotecas JavaScript externas importadas desde RT+:
# [js]
# mapa = \"js/mapa.js\"

# Modo modular opcional (Micro-Frontends con carga bajo demanda y chunks aislados):
# [shell]
# entry = \"src/shell.rt\"
# events = [\"session:updated\"]
# [[modules]]
# name = \"facturas\"
# entry = \"src/modules/facturas.rt\"
# route = \"/facturas\"
"
        }
    } else if en {
        "\
[security]
# Special permissions when the library needs them: \"html\", \"memory\".
# allow = [\"html\"]
"
    } else {
        "\
[security]
# Permisos especiales cuando la biblioteca los necesita: \"html\", \"memory\".
# allow = [\"html\"]
"
    };
    let lang_line = if en { "lang = \"en\"\n" } else { "" };
    let toml = if en {
        format!(
            "\
# RT+ project configuration. Uncomment the options you need.
[package]
name = \"{name}\"
version = \"0.1.0\"
{lang_line}template = \"{template}\"

[build]
entry = \"{entry}\"
out_dir = \"dist\"
{app_build_opts}# Precompress .wasm/.mjs/.start.js to .gz for faster serving:
# gzip = true
# Generate TypeScript definitions (.d.mts) on build:
# dts = true
# Generate WIT contract (.wit) and Component Model (.component.wasm) — requires wasm_gc = false:
# wit = true
# component = true
# Omit the standard WebAssembly `producers` custom section:
# producer = false
# Obfuscate internal `.mjs` bridge identifiers on release builds:
# obfuscate = true
# Static assets directory copied to `dist/` and served at `/` (default `public` or `static`):
# public_dir = \"public\"
# Generate source map (.wasm.map) for debugging:
# source_map = true
# Linear memory limit in MB (16 to 4095, default 512):
# max_memory = 512
# Compatibility with older browsers (equivalent to --no-tail-calls):
# tail_calls = false
# WebAssembly features and backend (wasm_gc = true by default):
# bulk_memory = true
# simd = false
# wasm_gc = false
# Compile in release mode (strips debug names):
# release = true
# Optimization level (\"standard\", \"size\", \"speed\" or \"extreme\"):
# optimize = \"standard\"
# Generate deployment configs for self-hosted/cloud servers (\"nginx\", \"caddy\", \"apache\", \"netlify\", \"all\"):
# deploy = [\"nginx\", \"caddy\", \"apache\"]

[check]
# Treat compiler warnings as errors.
strict = true

{app_extra_sections}",
            name = name.replace('\\', "\\\\").replace('"', "\\\""),
            template = template,
            entry = entry,
            app_build_opts = app_build_opts,
            app_extra_sections = app_extra_sections,
        )
    } else {
        format!(
            "\
# Configuración del proyecto RT+. Descomenta las opciones que necesites.
[package]
name = \"{name}\"
version = \"0.1.0\"
{lang_line}template = \"{template}\"

[build]
entry = \"{entry}\"
out_dir = \"dist\"
{app_build_opts}# Precomprimir .wasm/.mjs/.start.js a .gz para servirlo más rápido:
# gzip = true
# Generar definiciones TypeScript (.d.mts) al compilar:
# dts = true
# Generar contrato WIT (.wit) y Component Model (.component.wasm) — requiere wasm_gc = false:
# wit = true
# component = true
# Omitir la sección estándar WebAssembly `producers` (identificación del compilador):
# producer = false
# Ofuscar identificadores internos del puente `.mjs` al publicar:
# obfuscate = true
# Carpeta de contenido estático copiada a `dist/` y servida en `/` (por defecto `public` o `static`):
# public_dir = \"public\"
# Generar mapa de código fuente (.wasm.map) para depuración:
# source_map = true
# Límite de memoria lineal en MB (16 a 4095, predeterminado 512):
# max_memory = 512
# Compatibilidad con navegadores anteriores (equivale a --no-tail-calls):
# tail_calls = false
# Características WebAssembly y backend (por defecto wasm_gc = true):
# bulk_memory = true
# simd = false
# wasm_gc = false
# Compilar en modo publicación (sin nombres de depuración):
# release = true
# Nivel de optimización (\"standard\", \"size\", \"speed\" o \"extreme\"):
# optimize = \"standard\"
# Generar plantillas de despliegue para servidores propios o nube (\"nginx\", \"caddy\", \"apache\", \"netlify\", \"all\"):
# deploy = [\"nginx\", \"caddy\", \"apache\"]

[check]
# Los avisos del compilador son errores.
strict = true

{app_extra_sections}",
            name = name.replace('\\', "\\\\").replace('"', "\\\""),
            template = template,
            entry = entry,
            app_build_opts = app_build_opts,
            app_extra_sections = app_extra_sections,
        )
    };
    fs::write(proj_dir.join("rt.toml"), toml)
        .map_err(|e| crate::trf!("error escribiendo rt.toml: {}", "error writing rt.toml: {}", e))?;

    if template == "app" {
        let main_rt = if en {
            r##"// Application entry point.
// Dev server: `rtplus dev` · Tests: `rtplus test` · Build: `rtplus build`
module app

import "std/app"
import "std/kit"
import "std/test"

// Every event that can happen on screen.
enum Msg {
    Add,
    Reset,
}

// Computes the next model from the message (pure function).
fn update(count: int, msg: Msg) -> int {
    match msg {
        Msg::Add => count + 1,
        Msg::Reset => 0,
    }
}

// Describes the UI from the current model.
fn view(count: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "rt-title", "My app"),
        ui_leaf("p", "cuenta", "Count: ${count}"),
        kit_button(Kind::Primary, "Add", || send(Msg::Add)),
        kit_button(Kind::Plain, "Reset", || send(Msg::Reset)),
    ])
}

// Exported function that mounts the app in the browser.
export fn init() {
    kit_start()
    app_run("#app", 0, update, view)
}

// Automated tests executed with `rtplus test`.
test "add and reset" {
    init()
    test_click("Add")
    test_click("Add")
    assert(test_text(".cuenta") == "Count: 2", "two clicks")
    test_click("Reset")
    assert(test_text(".cuenta") == "Count: 0", "resets to zero")
}
"##
        } else {
            r##"// Punto de entrada de la aplicación.
// Desarrollo: `rtplus dev` · Pruebas: `rtplus test` · Publicar: `rtplus build`
module app

import "std/app"
import "std/kit"
import "std/test"

// Todo lo que puede pasar en la pantalla.
enum Msg {
    Sumar,
    Reiniciar,
}

// Calcula el nuevo modelo a partir del mensaje (función pura).
fn update(cuenta: int, msg: Msg) -> int {
    match msg {
        Msg::Sumar => cuenta + 1,
        Msg::Reiniciar => 0,
    }
}

// Describe la interfaz a partir del modelo actual.
fn view(cuenta: int, send: fn(Msg)) -> VNode {
    ui_el("main", "", [
        ui_leaf("h1", "rt-title", "Mi app"),
        ui_leaf("p", "cuenta", "Cuenta: ${cuenta}"),
        kit_button(Kind::Primary, "Sumar", || send(Msg::Sumar)),
        kit_button(Kind::Plain, "Reiniciar", || send(Msg::Reiniciar)),
    ])
}

// Función exportada que arranca la aplicación en el navegador.
export fn init() {
    kit_start()
    app_run("#app", 0, update, view)
}

// Pruebas automatizadas ejecutadas con `rtplus test`.
test "sumar y reiniciar" {
    init()
    test_click("Sumar")
    test_click("Sumar")
    assert(test_text(".cuenta") == "Cuenta: 2", "dos clics")
    test_click("Reiniciar")
    assert(test_text(".cuenta") == "Cuenta: 0", "vuelve a cero")
}
"##
        };
        let html_lang = if en { "en" } else { "es" };
        let html_desc = if en { "Web application built with RT+" } else { "Aplicación web hecha con RT+" };
        let html_seo_comment = if en {
            "Optional SEO / GEO: <link rel=\"canonical\" href=\"https://yourdomain.com/\" />"
        } else {
            "SEO / GEO opcional: <link rel=\"canonical\" href=\"https://tudominio.com/\" />"
        };
        let html_css_comment = if en {
            "Add your stylesheet here: <link rel=\"stylesheet\" href=\"./styles.css\" />"
        } else {
            "Añade aquí tu hoja de estilos: <link rel=\"stylesheet\" href=\"./styles.css\" />"
        };
        let html_mount_comment = if en {
            "Container where `app_run(\"#app\", ...)` mounts the UI"
        } else {
            "Contenedor donde `app_run(\"#app\", ...)` monta la interfaz"
        };
        let html_loader_comment = if en {
            "Loader generated by `rtplus dev` / `rtplus build`"
        } else {
            "Cargador generado por `rtplus dev` / `rtplus build`"
        };
        let index_html = format!(
            r##"<!DOCTYPE html>
<html lang="{html_lang}">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{name}</title>
  <meta name="description" content="{html_desc}" />
  <link rel="icon" href="/favicon.ico" />
  <!-- {html_seo_comment} -->
  <!-- Open Graph: <meta property="og:title" content="{name}" /> <meta property="og:type" content="website" /> -->
  <!-- {html_css_comment} -->
</head>
<body>
  <!-- {html_mount_comment} -->
  <div id="app"></div>
  <!-- {html_loader_comment} -->
  <script type="module" src="./dist/main.start.js"></script>
</body>
</html>
"##,
            name = name.replace('&', "&amp;").replace('<', "&lt;")
        );
        let robots_txt = if en {
            "User-agent: *\nAllow: /\n# Sitemap: https://yourdomain.com/sitemap.xml\n"
        } else {
            "User-agent: *\nAllow: /\n# Sitemap: https://tudominio.com/sitemap.xml\n"
        };
        let llms_txt = if en {
            format!("# {name}\n\n> Web application built with RT+.\n\n## Main pages\n- /: Home\n")
        } else {
            format!("# {name}\n\n> Aplicación web construida con RT+.\n\n## Páginas principales\n- /: Inicio\n")
        };
        let public_dir = proj_dir.join("public");
        fs::create_dir_all(&public_dir)
            .map_err(|e| crate::trf!("error creando public/: {}", "error creating public/: {}", e))?;
        const DEFAULT_FAVICON_ICO: &[u8] = include_bytes!("assets/favicon.ico");
        fs::write(src_dir.join("main.rt"), main_rt)
            .map_err(|e| crate::trf!("error escribiendo src/main.rt: {}", "error writing src/main.rt: {}", e))?;
        fs::write(proj_dir.join("index.html"), index_html)
            .map_err(|e| crate::trf!("error escribiendo index.html: {}", "error writing index.html: {}", e))?;
        fs::write(public_dir.join("favicon.ico"), DEFAULT_FAVICON_ICO)
            .map_err(|e| crate::trf!("error escribiendo public/favicon.ico: {}", "error writing public/favicon.ico: {}", e))?;
        fs::write(public_dir.join("robots.txt"), robots_txt)
            .map_err(|e| crate::trf!("error escribiendo public/robots.txt: {}", "error writing public/robots.txt: {}", e))?;
        fs::write(public_dir.join("llms.txt"), llms_txt)
            .map_err(|e| crate::trf!("error escribiendo public/llms.txt: {}", "error writing public/llms.txt: {}", e))?;
    } else {
        let lib_rt = if en {
            format!(
                r#"// Reusable RT+ library.
// Type check: `rtplus check` · Tests: `rtplus test`
module {name}

// Functions marked `pub` are visible when importing this module.
pub fn add(a: i32, b: i32) -> i32 {{
    a + b
}}

pub fn is_even(n: i32) -> bool {{
    n % 2 == 0
}}

// Automated tests executed with `rtplus test`.
test "add and is_even" {{
    assert(add(20, 22) == 42, "20 + 22 == 42")
    assert(is_even(42), "42 is even")
    assert(not is_even(7), "7 is odd")
}}
"#,
                name = module_ident(name)
            )
        } else {
            format!(
                r#"// Biblioteca reutilizable de RT+.
// Comprobar tipos: `rtplus check` · Pruebas: `rtplus test`
module {name}

// Las funciones con `pub` quedan visibles al importar este módulo.
pub fn sumar(a: i32, b: i32) -> i32 {{
    a + b
}}

pub fn es_par(n: i32) -> bool {{
    n % 2 == 0
}}

// Pruebas automatizadas ejecutadas con `rtplus test`.
test "sumar y es_par" {{
    assert(sumar(20, 22) == 42, "20 + 22 == 42")
    assert(es_par(42), "42 es par")
    assert(not es_par(7), "7 es impar")
}}
"#,
                name = module_ident(name)
            )
        };
        fs::write(src_dir.join("lib.rt"), lib_rt)
            .map_err(|e| crate::trf!("error escribiendo src/lib.rt: {}", "error writing src/lib.rt: {}", e))?;
    }

    Ok(proj_dir)
}

pub fn collect_rt_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(fname, "dist" | "target" | ".git" | "node_modules") {
                continue;
            }
            collect_rt_files(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("rt") {
            out.push(p);
        }
    }
}

#[derive(Debug, Clone)]
pub struct TestOptions {
    pub wasm: WasmFlags,
    /// Tiempo máximo de cada bloque `test`.
    pub timeout: Duration,
}

impl Default for TestOptions {
    fn default() -> Self {
        Self {
            wasm: WasmFlags::default(),
            timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestSummary {
    pub passed: usize,
    pub failed: usize,
    /// Archivos que no compilan o cuyas pruebas no se pudieron ejecutar.
    pub broken: usize,
}

pub fn run_tests(path_opt: Option<&Path>, opts: &TestOptions) -> Result<TestSummary, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    match path_opt {
        Some(p) if p.is_file() => files.push(p.to_path_buf()),
        Some(p) if p.is_dir() => {
            if let Some((cfg, _)) = ProjectConfig::load(p)? {
                files.push(cfg.entry_path(p)?);
            }
            if files.is_empty() {
                collect_rt_files(p, &mut files);
            }
        }
        Some(p) => {
            return Err(crate::trf!("no existe la ruta '{}'", "path '{}' does not exist", p.display()));
        }
        None => {
            let cwd = Path::new(".");
            if let Some((cfg, _)) = ProjectConfig::load(cwd)? {
                files.push(cfg.entry_path(cwd)?);
            }
            if files.is_empty() {
                collect_rt_files(cwd, &mut files);
            }
        }
    }

    if files.is_empty() {
        return Err(crate::i18n::tr("no se encontraron archivos .rt para probar", "no .rt files to test were found").to_string());
    }

    let mut summary = TestSummary::default();
    for file in &files {
        if let Err(e) = run_file_tests(file, opts, &mut summary) {
            eprintln!("{}", crate::trf!("Error en {}:\n{}", "Error in {}:\n{}", file.display(), e.trim_end()));
            summary.broken += 1;
        }
    }
    Ok(summary)
}

/// Ejecuta las pruebas con el puente normal y un navegador simulado: sin página, con reloj,
/// red y almacenamiento propios que empiezan de cero en cada prueba. Nada ocurre solo: los
/// temporizadores y las respuestas esperan a `test_wait`.
/// Página simulada que usa `TEST_RUNNER`.
const TEST_DOM: &str = include_str!("test_dom.js");

const TEST_RUNNER: &str = r#"const fs = require("fs");
const START = Date.UTC(2026, 0, 1);
// Las fechas en la zona local no pueden depender del equipo.
process.env.TZ = "UTC";
let instance, now, seq, queue, replies, sent, count, store;
const location = {}, RealDate = Date;
const reset = () => {
  now = START; seq = 0; queue = []; replies = []; sent = ""; count = 0; store = new Map();
  Object.assign(location, { origin: "http://localhost", pathname: "/", search: "", hash: "" });
  resetPage();
};
reset();
const later = (run, ms, every) => { queue.push({ id: ++seq, at: now + Math.max(0, ms), run, every }); return seq; };
const cancel = (id) => { queue = queue.filter((t) => t.id !== id); };
const wait = (ms) => {
  settle();
  const end = now + Math.max(0, ms);
  for (;;) {
    let t = null;
    for (const q of queue) if (q.at <= end && (!t || q.at < t.at)) t = q;
    if (!t) break;
    now = t.at;
    if (t.every) t.at += Math.max(1, t.every); else cancel(t.id);
    t.run();
    settle();
  }
  now = end;
};
const readStr = (ptr) => {
  const m = instance.exports.memory;
  if (!ptr || !m) return "";
  return new TextDecoder("utf-8", { ignoreBOM: true }).decode(new Uint8Array(m.buffer, ptr + 4, new DataView(m.buffer).getUint32(ptr, true)));
};
const writeStr = (s) => {
  const b = new TextEncoder().encode(s), p = instance.exports.__rt_alloc_str(b.length);
  new Uint8Array(instance.exports.memory.buffer, p + 4, b.length).set(b);
  return p;
};
const request = (method, url, body, done, limit = 0) => {
  sent = body; count++;
  // `after` se descuenta desde el envío; `limit` es el tiempo máximo de `std/api`.
  const finish = (r) => {
    const late = limit > 0 && r.after > limit;
    if (!r.after) done(r); else running.set(id, later(() => done(late ? { status: -1, body: "" } : r), late ? limit : r.after));
  };
  const id = later(() => {
    const at = replies.findIndex((r) => r.method === method && r.url === url);
    const r = replies[at] ?? { status: 0, body: "", after: 0 };
    // La última respuesta registrada para una dirección se repite.
    if (at >= 0 && replies.some((o, i) => i > at && o.method === method && o.url === url)) replies.splice(at, 1);
    finish(r);
  }, 0);
  running.set(id, id);
  return id;
};
// Temporizador que representa ahora a cada petición, para poder cancelarla.
const running = new Map();
const reply = (after, m, url, status, body) => { replies.push({ method: readStr(m), url: readStr(url), status, body: readStr(body), after }); };
const simple = (ok, err) => (r) => r.status >= 200 && r.status < 300
  ? instance.exports.__rt_invoke_str(ok, writeStr(r.body))
  : instance.exports.__rt_invoke_i32(err, r.status);
let bridge;
const fake = {
  // El puente ya lo escribe en la consola; aquí basta con el resultado de la prueba.
  __rt_trap(...a) {
    const { error } = env.console;
    env.console.error = () => {};
    try { bridge.rt.__rt_trap(...a); } finally { env.console.error = error; }
  },
  http_get(url, ok, err) { request("GET", readStr(url), "", simple(ok, err)); },
  http_request(m, url, _h, body, ok, err) { request(readStr(m), readStr(url), readStr(body), simple(ok, err)); },
  http_exchange(m, url, _h, body, cb) {
    request(readStr(m), readStr(url), readStr(body), (r) => instance.exports.__rt_invoke_str(cb, writeStr(`${r.status}\n\n\n${r.body}`)));
  },
  http_start(m, url, _h, body, ms, cb) {
    return request(readStr(m), readStr(url), readStr(body), (r) => instance.exports.__rt_invoke_str(cb, writeStr(`${r.status}\n\n\n${r.body}`)), ms);
  },
  file_upload(m, url, _h, _f, _n, extra, ms, prog, cb) {
    return request(readStr(m), readStr(url), readStr(extra), (r) => {
      if (r.status > 0) instance.exports.__rt_invoke_i32(prog, 100);
      instance.exports.__rt_invoke_str(cb, writeStr(`${r.status}\n\n\n${r.body}`));
    }, ms);
  },
  file_save(name, _m, text) { saved = readStr(name) + "\n" + readStr(text); },
  gpu_check(cb) { instance.exports.__rt_invoke_i32(cb, 0); },
  gpu_run(_w, _i, _o, _g, _ok, err) { instance.exports.__rt_invoke_str(err, writeStr("WebGPU no está disponible en rtplus test")); },
  http_abort(id) { cancel(running.get(id)); running.delete(id); },
  test_http: (...a) => reply(0, ...a),
  test_http_after: reply,
  test_wait: wait,
  test_sent_body: () => writeStr(sent),
  test_sent_count: () => count,
  ...page,
};
let bridgeModule, wasmModule;
// `std/task` crea aquí su Worker: la tarea corre con su propia memoria cuando avanza el reloj.
class Worker {
  terminate() { cancel(this.id); }
  postMessage({ code, input, file }) {
    this.id = later(() => {
      const go = (bytes) => this.onmessage({ data: bridgeModule.runRtTask({ module: wasmModule, code, input: bytes }, (p) => this.onmessage({ data: { p } }), env) });
      if (file) file.text().then((s) => go(new TextEncoder().encode(s))); else go(input);
    }, 0);
  }
}
const env = {
  simulated: true,
  Date: class extends RealDate { static now() { return now; } },
  performance: { now: () => now - START },
  setTimeout: (f, ms) => later(f, ms), clearTimeout: cancel,
  setInterval: (f, ms) => later(f, ms, Math.max(1, ms)), clearInterval: cancel,
  localStorage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) },
  // La salida normal es el resultado de las pruebas.
  console: { log: console.error, warn: console.error, error: console.error },
  Worker, location, document, navigator: { languages: ["es-MX", "es"] }, queueMicrotask: (f) => micro.push(f),
  window: { addEventListener: (t, f) => winOn.push([t, f]) },
  history: { pushState: (_s, _t, p) => go(p, false), replaceState: (_s, _t, p) => go(p, false) },
};
globalThis.document = document;
globalThis.setTimeout = env.setTimeout;
globalThis.requestAnimationFrame = (f) => later(f, 16);
delete globalThis.WebSocket;
// Una línea por prueba: vacía si pasa, o `!` y el motivo. Se escribe sin esperar para que
// llegue aunque la siguiente prueba no acabe nunca.
const report = (line) => fs.writeSync(1, line.replace(/[\r\n]+/g, " ") + "\n");
(async () => {
  bridgeModule = await import(BRIDGE);
  const { createRtImports, explain } = bridgeModule;
  // Con más marcos se encuentra la función del programa que hay detrás de las de `std`.
  Error.stackTraceLimit = 100;
  bridge = createRtImports(() => instance, env);
  const { rt: _, ...js } = bridge;
  const rt = new Proxy({ ...bridge.rt, ...fake }, { get: (t, k) => t[k] ?? (() => 0) });
  ({ instance, module: wasmModule } = await WebAssembly.instantiate(fs.readFileSync(WASM), { rt, ...OTHER, ...js }));
  for (const exp of TESTS.slice(Number(process.argv[1]))) {
    reset();
    try {
      instance.exports[exp]();
      settle();
      report("");
    } catch (e) {
      const err = explain?.(e) ?? e;
      report("!" + (err?.rtWhy ? err.rtWhy + (err.rtAt && ` (${err.rtAt})`) : err?.message || err));
    }
    fs.writeSync(1, "RTPLUS_ARBOL " + JSON.stringify(arbolPagina()) + "\n");
  }
})().catch((e) => { console.error(e); process.exit(2); });
"#;

fn run_file_tests(file: &Path, opts: &TestOptions, summary: &mut TestSummary) -> Result<(), String> {
    crate::with_deep_stack(|| run_file_tests_inner(file, opts, summary))
}

fn run_file_tests_inner(file: &Path, opts: &TestOptions, summary: &mut TestSummary) -> Result<(), String> {
    let mut diags = Diagnostics::new();
    let (prog, sources) = loader::load_program_from_file(file, &mut diags);
    if diags.has_errors() {
        return Err(diags.render_all_files(&sources));
    }
    let (mut tmod, tests) = sema::check_with_tests(&prog, true, &mut diags);
    let compile_opts = opts.wasm.apply(options_for(file)?);
    security::check_permissions(&tmod, &compile_opts, &mut diags);
    crate::check_target(&tmod, &compile_opts, &mut diags);
    if compile_opts.strict {
        diags.make_strict();
    }
    if diags.has_errors() {
        return Err(diags.render_all_files(&sources));
    }
    eprint!("{}", diags.render_all_files(&sources));
    if tests.is_empty() {
        return Ok(());
    }

    let mut import_mods: HashSet<String> = HashSet::new();
    for imp in &tmod.imports {
        import_mods.insert(imp.module.clone());
    }

    tmod.files = display_names(&sources);
    tmod.js_modules = compile_opts.js_modules.clone();
    crate::html::fundir::fundir(&mut tmod);
    tmod.place_messages();
    opt::optimize_module(&mut tmod, true, |field| {
        compile_opts.target == Target::Wasm || wasm_gc::is_optional_import(field)
    });
    let mut wasm = match compile_opts.target {
        Target::Wasm => crate::emit_wasm(&tmod, &compile_opts, &mut diags),
        Target::WasmGc => wasm_gc::emit_with_options(&tmod, &compile_opts),
    };
    if diags.has_errors() {
        return Err(diags.render_all_files(&sources));
    }

    let tmp_wasm = std::env::temp_dir().join(format!(
        "rtplus_test_{}_{}.wasm",
        std::process::id(),
        summary.passed + summary.failed
    ));
    fs::write(&tmp_wasm, &wasm.bytes)
        .map_err(|e| crate::trf!("no se pudo escribir wasm temporal: {}", "could not write the temporary wasm: {}", e))?;

    let extra_mods: String = import_mods
        .iter()
        .filter(|m| m.as_str() != "rt")
        .map(|m| format!("{:?}: STUB", m))
        .collect::<Vec<_>>()
        .join(", ");

    let exports: Vec<String> = tests.iter().map(|(_, exp)| format!("{:?}", exp)).collect();
    let tmp_mjs = tmp_wasm.with_extension("mjs");
    let bridge = js_bridge::generate_with_calls(&tmod, &compile_opts, &wasm.calls, &mut wasm.sites);
    fs::write(&tmp_mjs, bridge_en::localize(bridge))
        .map_err(|e| crate::trf!("no se pudo escribir el puente temporal: {}", "could not write the temporary bridge: {}", e))?;

    let runner_js = format!(
        "const STUB = new Proxy({{}}, {{ get: () => () => 0 }});\nconst WASM = {:?}, BRIDGE = {:?}, TESTS = [{}], OTHER = {{ {} }};\n{}{}",
        tmp_wasm.to_string_lossy(),
        crate::paths::to_url(&tmp_mjs),
        exports.join(","),
        extra_mods,
        TEST_DOM,
        TEST_RUNNER
    );

    println!("{}", crate::trf!("Tests en {}:", "Tests in {}:", file.display()));
    let result = run_in_node(&runner_js, &tests, opts.timeout, summary, compile_opts.strict);
    let _ = fs::remove_file(&tmp_wasm);
    let _ = fs::remove_file(&tmp_mjs);
    result
}

/// Ejecuta las pruebas en Node.js. Si una se pasa de tiempo, corta el proceso y sigue con
/// la siguiente en otro.
fn run_in_node(
    runner_js: &str,
    tests: &[(String, String)],
    timeout: Duration,
    summary: &mut TestSummary,
    strict: bool,
) -> Result<(), String> {
    let mut next = 0;
    while next < tests.len() {
        let mut child = Command::new("node")
            .arg("-e")
            .arg(runner_js)
            .arg(next.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| crate::trf!("no se pudo ejecutar node: {}", "could not run node: {}", e))?;

        let (send, lines) = mpsc::channel();
        let stdout = BufReader::new(child.stdout.take().expect("stdout está redirigido"));
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let mut stderr = child.stderr.take().expect("stderr está redirigido");
        let errors = std::thread::spawn(move || {
            let mut text = Vec::new();
            let _ = stderr.read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        });

        let mut timed_out = false;
        while next < tests.len() {
            let name = &tests[next].0;
            match lines.recv_timeout(timeout) {
                Ok(line) => {
                    let arbol = lines.recv_timeout(timeout).ok();
                    let avisos = arbol
                        .as_deref()
                        .and_then(|l| l.strip_prefix(crate::html::arbol::MARCA))
                        .map(|json| crate::html::arbol::avisos_json(json, "/"))
                        .unwrap_or_default();
                    if !avisos.is_empty() {
                        eprint!("{}", crate::html::comprobar::texto_avisos(&avisos));
                    }
                    match line.strip_prefix('!') {
                    None => {
                        if strict && !avisos.is_empty() {
                            println!("  FAIL {}: {}", name, crate::i18n::tr("la página dibujada tiene HTML inválido", "the rendered page has invalid HTML"));
                            summary.failed += 1;
                        } else {
                            println!("  PASS {}", name);
                            summary.passed += 1;
                        }
                    }
                    Some(reason) => {
                        println!("  FAIL {}: {}", name, reason);
                        summary.failed += 1;
                    }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    println!("{}", crate::trf!("  FAIL {}: no terminó en {} s", "  FAIL {}: did not finish in {} s", name, timeout.as_secs_f64()));
                    summary.failed += 1;
                    timed_out = true;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            next += 1;
            if timed_out {
                break;
            }
        }
        if timed_out {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| crate::trf!("error esperando a node: {}", "error waiting for node: {}", e))?;
        if next < tests.len() && !timed_out {
            let text = errors.join().unwrap_or_default();
            return Err(crate::trf!("la ejecución se interrumpió ({}):\n{}", "the run was interrupted ({}):\n{}", status, text));
        }
    }
    Ok(())
}
