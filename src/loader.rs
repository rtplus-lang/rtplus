use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use crate::ast::{
    Block, Expr, ExprKind, Pattern, Program, Stmt, TopLevel, TypeName,
};
use crate::css;
use crate::diagnostic::{Diagnostic, Diagnostics, Fix};
use crate::hints;
use crate::lexer;
use crate::lint;
use crate::parser;
use crate::project::{find_project_root, project_root_from, ProjectConfig};
use crate::sema::Intrinsic;
use crate::span::{SourceFile, Span};

const STD_DOM_SRC: &str = include_str!("std/dom.rt");

const STD_HTTP_SRC: &str = include_str!("std/http.rt");

const STD_STORAGE_SRC: &str = include_str!("std/storage.rt");

const STD_CANVAS_SRC: &str = include_str!("std/canvas.rt");
const STD_WEBGL_SRC: &str = include_str!("std/webgl.rt");

const STD_ROUTER_SRC: &str = include_str!("std/router.rt");
const STD_SHELL_SRC: &str = include_str!("std/shell.rt");

const STD_MAP_SRC: &str = include_str!("std/map.rt");

const STD_UI_SRC: &str = include_str!("std/ui.rt");

const STD_APP_SRC: &str = include_str!("std/app.rt");

const STD_JSON_SRC: &str = include_str!("std/json.rt");

const STD_MATH_SRC: &str = include_str!("std/math.rt");

const STD_TIME_SRC: &str = include_str!("std/time.rt");

const STD_WS_SRC: &str = include_str!("std/ws.rt");

const STD_LIST_SRC: &str = include_str!("std/list.rt");

const STD_TEXT_SRC: &str = include_str!("std/text.rt");

const STD_TEST_SRC: &str = include_str!("std/test.rt");
const STD_FORMAT_SRC: &str = include_str!("std/format.rt");
const STD_DATE_SRC: &str = include_str!("std/date.rt");
const STD_API_SRC: &str = include_str!("std/api.rt");
const STD_AUTH_SRC: &str = include_str!("std/auth.rt");
const STD_FORM_SRC: &str = include_str!("std/form.rt");
const STD_TABLE_SRC: &str = include_str!("std/table.rt");
const STD_DECIMAL_SRC: &str = include_str!("std/decimal.rt");
const STD_I18N_SRC: &str = include_str!("std/i18n.rt");
const STD_CSV_SRC: &str = include_str!("std/csv.rt");
const STD_FILE_SRC: &str = include_str!("std/file.rt");
const STD_GPU_SRC: &str = include_str!("std/gpu.rt");
const STD_TASK_SRC: &str = include_str!("std/task.rt");
const STD_REPORT_SRC: &str = include_str!("std/report.rt");
const STD_REF_SRC: &str = include_str!("std/ref.rt");
const STD_PART_SRC: &str = include_str!("std/part.rt");
const STD_COMBO_SRC: &str = include_str!("std/combo.rt");
const STD_KIT_SRC: &str = include_str!("std/kit.rt");
const STD_KIT_CSS: &str = include_str!("std/kit.css");

/// Módulos de `std`, con los más usados primero.
pub const STD_MODULES: &[&str] = &[
    "std/app",
    "std/ui",
    "std/list",
    "std/text",
    "std/json",
    "std/api",
    "std/storage",
    "std/router",
    "std/shell",
    "std/form",
    "std/table",
    "std/combo",
    "std/kit",
    "std/format",
    "std/date",
    "std/math",
    "std/time",
    "std/ref",
    "std/part",
    "std/map",
    "std/auth",
    "std/decimal",
    "std/i18n",
    "std/csv",
    "std/file",
    "std/gpu",
    "std/task",
    "std/ws",
    "std/canvas",
    "std/webgl",
    "std/http",
    "std/dom",
    "std/report",
    "std/test",
];

/// Cachea los tokens ya lexados de cada módulo de `std` (sin tema dinámico) para evitar
/// re-tokenizar la biblioteca estándar en cada pulsación de `rtplus lsp` o compilación.
fn cached_std_tokens(name: &str, src: &str) -> Option<Vec<lexer::Token>> {
    static CACHE: OnceLock<HashMap<&'static str, Vec<lexer::Token>>> = OnceLock::new();
    let map = CACHE.get_or_init(|| {
        let mut out = HashMap::new();
        let mut diags = Diagnostics::new();
        for &m in STD_MODULES {
            if let Some(s) = std_source(m) {
                out.insert(m, lexer::tokenize_with_file(s, 0, &mut diags));
            }
        }
        out
    });
    let expected = std_source(name)?;
    if std::ptr::eq(src.as_ptr(), expected.as_ptr()) && src.len() == expected.len() {
        map.get(name).cloned()
    } else {
        None
    }
}

/// Código fuente de un módulo de `std`.
pub fn std_source(path: &str) -> Option<&'static str> {
    static KIT: OnceLock<String> = OnceLock::new();
    Some(match path {
        "std/dom" => STD_DOM_SRC,
        "std/http" => STD_HTTP_SRC,
        "std/storage" => STD_STORAGE_SRC,
        "std/canvas" => STD_CANVAS_SRC,
        "std/webgl" => STD_WEBGL_SRC,
        "std/router" => STD_ROUTER_SRC,
        "std/shell" => STD_SHELL_SRC,
        "std/map" => STD_MAP_SRC,
        "std/list" => STD_LIST_SRC,
        "std/text" => STD_TEXT_SRC,
        "std/test" => STD_TEST_SRC,
        "std/format" => STD_FORMAT_SRC,
        "std/date" => STD_DATE_SRC,
        "std/api" => STD_API_SRC,
        "std/auth" => STD_AUTH_SRC,
        "std/form" => STD_FORM_SRC,
        "std/table" => STD_TABLE_SRC,
        "std/combo" => STD_COMBO_SRC,
        "std/decimal" => STD_DECIMAL_SRC,
        "std/i18n" => STD_I18N_SRC,
        "std/csv" => STD_CSV_SRC,
        "std/file" => STD_FILE_SRC,
        "std/gpu" => STD_GPU_SRC,
        "std/task" => STD_TASK_SRC,
        "std/report" => STD_REPORT_SRC,
        "std/ref" => STD_REF_SRC,
        "std/part" => STD_PART_SRC,
        "std/kit" => KIT.get_or_init(|| kit_source("")),
        "std/math" => STD_MATH_SRC,
        "std/time" => STD_TIME_SRC,
        "std/ws" => STD_WS_SRC,
        "std/ui" => STD_UI_SRC,
        "std/app" => STD_APP_SRC,
        "std/json" => STD_JSON_SRC,
        _ => return None,
    })
}

/// `std/kit` con su hoja de estilos dentro, como un texto, y detrás la del tema elegido.
fn kit_source(theme: &str) -> String {
    STD_KIT_SRC.replace("KIT_CSS", &format!("{:?}", STD_KIT_CSS.replace('\n', " ") + theme))
}

/// Clases que `std/kit` tenía sin el prefijo `rt-`.
const OLD_KIT_CLASSES: &[&str] = &[
    "bad", "badge", "btn", "buttons", "card", "card-title", "danger", "dialog", "dialog-title", "empty",
    "empty-title", "failed", "field", "field-check", "field-error", "field-input", "field-label",
    "file-drop", "file-input", "good", "info", "loading", "no-print", "notice", "number", "primary",
    "progress", "selected", "tab", "tab-panel", "table", "table-check", "table-empty", "table-pages",
    "table-range", "table-scroll", "table-sort", "table-step", "tabs", "title", "warn",
];

/// Clases escritas entre comillas en las llamadas a `std/ui` y `std/form`, con el texto que las
/// contiene. Las que se forman uniendo textos no se pueden conocer.
fn written_classes(tokens: &[lexer::Token]) -> Vec<(String, Span)> {
    use lexer::TokenKind as T;
    let mut out = Vec::new();
    for (i, tok) in tokens.iter().enumerate() {
        let T::Ident(name) = &tok.kind else { continue };
        let next = |n: usize| tokens.get(i + n).map(|t| &t.kind);
        // Posición del argumento con la clase, contando desde el nombre.
        let at = match (name.as_str(), next(1)) {
            ("cls", Some(T::Colon)) => 2,
            ("ui_btn" | "ui_link" | "ui_input" | "ui_form" | "ui_checkbox", Some(T::LParen)) => 2,
            ("ui_el" | "ui_el_attrs" | "ui_leaf", Some(T::LParen)) if next(3) == Some(&T::Comma) => 4,
            ("form_view", Some(T::LParen)) => {
                match tokens[i..].iter().take(12).position(|t| t.kind == T::Comma) {
                    Some(comma) => comma + 1,
                    None => continue,
                }
            }
            _ => continue,
        };
        let start = i + at;
        // El argumento acaba en su coma o en el cierre de la llamada.
        let mut depth = 0;
        let end = tokens[start.min(tokens.len())..].iter().position(|t| {
            match t.kind {
                T::LParen | T::LBrace | T::LBracket => depth += 1,
                T::RParen | T::RBrace | T::RBracket => depth -= 1,
                T::Comma => return depth == 0,
                _ => {}
            }
            depth < 0
        });
        for j in start..start + end.unwrap_or(0) {
            // El argumento es el texto, o lo es una rama de su `if` o de su `match`.
            let branch = j > start && matches!(tokens[j - 1].kind, T::LBrace | T::FatArrow);
            let T::Str(classes) = &tokens[j].kind else { continue };
            if j != start && !branch {
                continue;
            }
            let mut names: Vec<&str> = classes.split_whitespace().collect();
            // En `"fila-" + tipo`, la última puede ser solo el principio de una clase.
            if tokens.get(j + 1).is_some_and(|t| t.kind == T::Plus) && !classes.ends_with(char::is_whitespace) {
                names.pop();
            }
            out.extend(names.into_iter().map(|c| (c.to_string(), tokens[j].span)));
        }
    }
    out
}

fn old_class_warning(class: &str, span: Span) -> Diagnostic {
    Diagnostic::warning(crate::trf!("la clase '{}' ya no es del kit: ahora se llama 'rt-{}'", "class '{}' is no longer in the kit: it is now called 'rt-{}'", class, class), span)
        .with_hint(crate::i18n::tr("si es una clase tuya, dale un nombre propio, como el del archivo y la parte: 'gastos-total'", "if it is your own class, give it its own name, such as the file and the part: 'expenses-total'"))
}

/// La clase más parecida. Si comparten el inicio, como en `envios-app` y `envios-top`, solo cuenta
/// el resto: con el nombre entero se parecerían casi todas las de un archivo.
fn closest_class<'a>(class: &str, options: &[&'a str]) -> Option<&'a str> {
    let Some((start, rest)) = class.split_once('-') else {
        return hints::closest(class, options.iter().copied());
    };
    let start = &class[..start.len() + 1];
    let (same, other): (Vec<&str>, Vec<&str>) = options.iter().copied().partition(|o| o.starts_with(start));
    let near = hints::closest(rest, same.iter().map(|o| &o[start.len()..]));
    near.and_then(|n| same.into_iter().find(|o| &o[start.len()..] == n)).or_else(|| hints::closest(class, other))
}

/// Un aviso por cada clase de `written` que no tiene CSS en el proyecto, donde aparece primero.
fn unstyled_warnings(written: &[(String, Span)], styles: &css::ProjectStyles) -> Vec<Diagnostic> {
    let mut known = HashSet::new();
    css::class_selectors(STD_KIT_CSS, &mut known);
    known.extend(OLD_KIT_CLASSES.iter().map(|c| format!("rt-{}", c)));
    let mut out = Vec::new();
    for (class, span) in written {
        if styles.has(class) || !known.insert(class.clone()) {
            continue;
        }
        let kit = OLD_KIT_CLASSES.iter().map(|c| format!("rt-{}", c)).collect::<Vec<_>>();
        let mut options: Vec<&str> = styles.names().chain(kit.iter().map(String::as_str)).collect();
        // El orden de un `HashSet` cambia en cada ejecución.
        options.sort_unstable();
        let hint = match closest_class(class, &options) {
            Some(near) => crate::trf!("¿querías decir '{}'?", "did you mean '{}'?", near),
            None => crate::i18n::tr("dale estilo en un .css, quítala o ponla en `ignore`, en la sección [css] de rt.toml", "style it in a .css, remove it or put it in `ignore`, in the [css] section of rt.toml").to_string(),
        };
        out.push(Diagnostic::warning(crate::trf!("la clase '{}' no está en ningún .css del proyecto", "class '{}' is not in any .css of the project", class), *span).with_hint(hint));
    }
    out
}

fn token_name(kind: &lexer::TokenKind) -> Option<String> {
    use lexer::TokenKind as T;
    Some(match kind {
        T::Ident(s) => s.clone(),
        T::KwModule => "module".into(),
        T::KwImport => "import".into(),
        T::KwExport => "export".into(),
        T::KwPub => "pub".into(),
        T::KwFn => "fn".into(),
        T::KwStruct => "struct".into(),
        T::KwEnum => "enum".into(),
        T::KwMatch => "match".into(),
        T::KwConst => "const".into(),
        T::KwMut => "mut".into(),
        T::KwLet => "let".into(),
        T::KwIf => "if".into(),
        T::KwElse => "else".into(),
        T::KwWhile => "while".into(),
        T::KwFor => "for".into(),
        T::KwIn => "in".into(),
        T::KwBreak => "break".into(),
        T::KwContinue => "continue".into(),
        T::KwReturn => "return".into(),
        T::KwTest => "test".into(),
        T::KwAnd => "and".into(),
        T::KwOr => "or".into(),
        T::KwNot => "not".into(),
        T::KwAs => "as".into(),
        T::KwAssert => "assert".into(),
        T::KwPanic => "panic".into(),
        _ => return None,
    })
}

fn dotted_names(tokens: &[lexer::Token]) -> HashSet<String> {
    let mut out = HashSet::new();
    for pair in tokens.windows(2) {
        if pair[0].kind == lexer::TokenKind::Dot
            && let Some(name) = token_name(&pair[1].kind)
        {
            out.insert(name);
        }
    }
    out
}

/// Carpeta raíz del código fuente (la carpeta de `[build] entry` en `rt.toml`, o `root`).
pub fn project_src_root(root: &Path) -> PathBuf {
    let entry = ProjectConfig::load(root)
        .ok()
        .flatten()
        .map(|(cfg, _)| cfg.entry)
        .unwrap_or_else(|| "src/main.rt".to_string());
    let entry_path = root.join(entry);
    let parent = entry_path.parent().unwrap_or(root);
    if parent.as_os_str().is_empty() {
        root.to_path_buf()
    } else {
        parent.to_path_buf()
    }
}

pub fn load_program_from_file(
    entry_path: &Path,
    diags: &mut Diagnostics,
) -> (Program, Vec<SourceFile>) {
    let mut loader = Loader::new(diags);
    let canonical = crate::paths::canonical(entry_path).unwrap_or_else(|_| entry_path.to_path_buf());
    loader.root = find_project_root(&canonical);
    loader.load_file(&canonical, Span::dummy());
    loader.finish()
}

pub fn load_program_from_str(
    name: &str,
    src: &str,
    base_dir: Option<&Path>,
    diags: &mut Diagnostics,
) -> (Program, Vec<SourceFile>) {
    let mut loader = Loader::new(diags);
    // El archivo puede no estar guardado todavía: cuenta la carpeta.
    loader.root = base_dir.and_then(project_root_from);
    loader.load_source(name, src, base_dir);
    loader.finish()
}

/// Un archivo cargado. Su posición en `Loader::modules` es su `file_id`.
struct Module {
    /// Cómo nombrar el archivo en un mensaje.
    label: String,
    prog: Program,
    /// Un elemento por cada `ModImport` del archivo, en orden.
    imports: Vec<ModuleImport>,
}

impl Module {
    fn is_std(&self) -> bool {
        self.label.starts_with("std/")
    }
}

struct ModuleImport {
    alias: Option<String>,
    /// `None` si el archivo no se pudo cargar.
    target: Option<usize>,
}

/// Carga en dos pasos. Primero lee cada archivo una sola vez y anota quién importa a
/// quién; después decide los nombres finales y une todos los símbolos en un programa.
struct Loader<'a> {
    /// Carpeta del proyecto. Los `import` no salen de ella; sin `rt.toml` no hay ninguna.
    root: Option<PathBuf>,
    loaded: HashMap<String, usize>,
    visiting: HashSet<String>,
    sources: Vec<SourceFile>,
    modules: Vec<Option<Module>>,
    /// Clases escritas en los archivos del proyecto.
    written_classes: Vec<(String, Span)>,
    /// Nombres detrás de un `.` en los archivos del programa.
    dotted: HashSet<String>,
    diags: &'a mut Diagnostics,
}

impl<'a> Loader<'a> {
    fn new(diags: &'a mut Diagnostics) -> Self {
        Self {
            root: None,
            loaded: HashMap::new(),
            visiting: HashSet::new(),
            sources: Vec::new(),
            modules: Vec::new(),
            written_classes: Vec::new(),
            dotted: HashSet::new(),
            diags,
        }
    }

    fn load_file(&mut self, path: &Path, import_span: Span) -> Option<usize> {
        let key = path.to_string_lossy().to_string();
        if let Some(&id) = self.loaded.get(&key) {
            return Some(id);
        }
        if self.visiting.contains(&key) {
            self.diags.error(
                crate::trf!("ciclo de importación detectado en '{}'", "import cycle detected in '{}'", path.display()),
                import_span,
            );
            return None;
        }
        let src = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                self.diags.error(
                    crate::trf!("no se pudo leer el módulo '{}': {}", "could not read module '{}': {}", path.display(), e),
                    import_span,
                );
                return None;
            }
        };
        self.visiting.insert(key.clone());
        let id = self.load_source(&key, &src, path.parent());
        self.visiting.remove(&key);
        self.loaded.insert(key, id);
        Some(id)
    }

    fn load_virtual(&mut self, name: &str, src: &str) -> usize {
        if let Some(&id) = self.loaded.get(name) {
            return id;
        }
        let id = self.load_source(name, src, None);
        self.loaded.insert(name.to_string(), id);
        id
    }

    fn load_source(&mut self, name: &str, src: &str, base_dir: Option<&Path>) -> usize {
        let id = self.sources.len();
        self.sources.push(SourceFile::new(name, src));
        self.modules.push(None);
        let tokens = if let Some(mut cached) = cached_std_tokens(name, src) {
            for t in &mut cached {
                t.span.file_id = id as u32;
            }
            cached
        } else {
            lexer::tokenize_with_file(src, id as u32, self.diags)
        };
        let prog = parser::parse(&tokens, self.diags);
        if !name.starts_with("std/") {
            self.written_classes.extend(written_classes(&tokens));
            self.dotted.extend(dotted_names(&tokens));
        }
        let mut imports: Vec<ModuleImport> = Vec::new();
        for item in &prog.items {
            let TopLevel::ModImport { path, alias, span } = item else {
                continue;
            };
            let target = if (path == "std/tag" || path == "std/html") && alias.is_none() {
                self.missing_html_alias(path, *span);
                None
            } else {
                self.load_import(path, base_dir, *span)
            };
            if let (Some(name), Some(target)) = (alias, target) {
                let clash = imports.iter().any(|i| {
                    i.alias.as_ref() == Some(name) && i.target.is_some_and(|t| t != target)
                });
                if clash {
                    self.diags.error(
                        crate::trf!("el alias '{}' ya se usa para otro módulo en este archivo", "the alias '{}' is already used for another module in this file", name),
                        *span,
                    );
                }
            }
            imports.push(ModuleImport {
                alias: alias.clone(),
                target,
            });
        }
        self.modules[id] = Some(Module {
            label: match Path::new(name).file_name() {
                Some(file) if !name.starts_with("std/") => file.to_string_lossy().to_string(),
                _ => name.to_string(),
            },
            prog,
            imports,
        });
        id
    }

    fn load_import(&mut self, path: &str, base_dir: Option<&Path>, span: Span) -> Option<usize> {
        if path == "std/tag" || path == "std/html" {
            return Some(self.reserve_virtual(path));
        }
        if path == "std/kit"
            && let Some(theme) = self.theme() {
                return Some(self.load_virtual(path, &kit_source(&theme)));
            }
        if let Some(std_src) = std_source(path) {
            return Some(self.load_virtual(path, std_src));
        }
        match self.resolve_import(path, base_dir) {
            Ok(file) => self.load_file(&file, span),
            Err((message, hint)) => {
                self.diags.error_with_hint(message, span, hint);
                None
            }
        }
    }

    /// CSS del tema que elige `rt.toml`. Si el archivo tiene errores, ya los explican los comandos.
    fn theme(&self) -> Option<String> {
        let (config, _) = ProjectConfig::load(self.root.as_ref()?).ok()??;
        crate::themes::embedded(&config.css_theme?).ok()
    }

    /// Archivo real de un `import`, sin enlaces simbólicos, o el error y cómo arreglarlo. Un
    /// proyecto ajeno no debe poder leer con un `import` otros archivos del equipo.
    fn resolve_import(&self, path: &str, base_dir: Option<&Path>) -> Result<PathBuf, (String, String)> {
        // Se comprueba antes de tocar el disco: en Windows, mirar `//servidor/x` ya se conecta a él.
        let absolute = |c| matches!(c, Component::Prefix(_) | Component::RootDir);
        if path.is_empty() || path.contains(char::is_control) {
            return Err((
                crate::i18n::tr("la ruta del import está vacía o tiene caracteres que no se ven", "the import path is empty or has characters that cannot be seen").to_string(),
                crate::i18n::tr("escribe la ruta desde este archivo, como \"./datos.rt\"", "write the path from this file, such as \"./data.rt\"").to_string(),
            ));
        }
        if Path::new(path).components().any(absolute) {
            return Err((
                crate::trf!("el import '{}' usa una ruta absoluta", "the import '{}' uses an absolute path", path),
                crate::i18n::tr("escribe la ruta desde este archivo, como \"./datos.rt\" o \"../comun/datos.rt\"", "write the path from this file, such as \"./data.rt\" or \"../common/data.rt\"").to_string(),
            ));
        }
        if path.contains("://") {
            return Err((
                crate::trf!("el import '{}' es una URL", "the import '{}' is a URL", path),
                crate::i18n::tr("RT+ no descarga código: guarda el archivo en tu proyecto e impórtalo con su ruta", "RT+ does not download code: save the file in your project and import it by its path").to_string(),
            ));
        }
        if path.starts_with("std/") {
            return Err((
                crate::trf!("la biblioteca estándar no tiene el módulo '{}'", "the standard library has no module '{}'", path),
                crate::trf!("`rtplus guide` los lista; si es un archivo tuyo, escribe \"./{}\"", "`rtplus guide` lists them; if it is your own file, write \"./{}\"", path),
            ));
        }
        let mut target = if let Some(rel) = path.strip_prefix("@/") {
            if rel.is_empty() || Path::new(rel).components().any(absolute) {
                return Err((
                    crate::trf!("el import '{}' no es válido", "the import '{}' is invalid", path),
                    crate::i18n::tr("escribe la ruta desde la carpeta de entrada, como \"@/datos.rt\"", "write the path from the source root, such as \"@/data.rt\"").to_string(),
                ));
            }
            let Some(root) = &self.root else {
                return Err((
                    crate::trf!("el import '{}' necesita un archivo rt.toml en el proyecto", "the import '{}' requires an rt.toml file in the project", path),
                    crate::i18n::tr("crea rt.toml en la raíz del proyecto o usa una ruta relativa como \"./datos.rt\"", "create rt.toml at the project root or use a relative path such as \"./data.rt\"").to_string(),
                ));
            };
            project_src_root(root).join(rel)
        } else {
            base_dir.unwrap_or(Path::new("")).join(path)
        };
        if target.extension().is_none() {
            target.set_extension("rt");
        }
        // Si no existe, `load_file` lo explica.
        let Ok(file) = crate::paths::canonical(&target) else {
            return Ok(target);
        };
        if self.root.as_ref().is_some_and(|root| !file.starts_with(root)) {
            return Err((
                crate::trf!("el import '{}' sale de la carpeta del proyecto", "the import '{}' leaves the project folder", path),
                crate::i18n::tr("solo se importa lo que está en la carpeta de rt.toml, también a través de enlaces simbólicos: copia el archivo dentro, o pon rt.toml en una carpeta que contenga los dos", "only what is in the folder of rt.toml can be imported, also through symbolic links: copy the file inside, or put rt.toml in a folder that contains both").to_string(),
            ));
        }
        // Los errores muestran líneas del archivo: uno de claves no debe llegar a leerse. Y leer
        // una tubería o un dispositivo no acabaría nunca.
        if file.extension().is_none_or(|e| e != "rt") || !file.is_file() {
            return Err((
                crate::trf!("el import '{}' no es un archivo .rt", "the import '{}' is not an .rt file", path),
                crate::i18n::tr("solo se importan archivos de código RT+", "only RT+ code files can be imported").to_string(),
            ));
        }
        Ok(file)
    }

    fn missing_html_alias(&mut self, path: &str, span: Span) {
        let alias = path.rsplit('/').next().unwrap_or(path);
        let message = crate::trf!("`{}` necesita un alias", "`{}` needs an alias", path);
        let hint = crate::trf!("escribe `import \"{}\" as {}`", "write `import \"{}\" as {}`", path, alias);
        let insert = format!(" as {alias}");
        let diag = Diagnostic::error(message, span).with_hint(hint).with_fix(Fix {
            title: crate::trf!("Añadir `as {}`", "Add `as {}`", alias).to_string(),
            pending: crate::trf!("falta `as {}`", "`as {}` is missing", alias).to_string(),
            done: crate::trf!("añadido `as {}`", "added `as {}`", alias).to_string(),
            edits: vec![(span.end, span.end, insert)],
            import: None,
        });
        self.diags.push(diag);
    }

    fn reserve_virtual(&mut self, name: &str) -> usize {
        if let Some(&id) = self.loaded.get(name) {
            return id;
        }
        let id = self.sources.len();
        self.sources.push(SourceFile::new(name, ""));
        self.modules.push(None);
        self.loaded.insert(name.to_string(), id);
        id
    }

    fn fill_virtual(&mut self, id: usize, name: &str, src: &str) {
        self.sources[id] = SourceFile::new(name, src);
        let tokens = lexer::tokenize_with_file(src, id as u32, self.diags);
        let prog = parser::parse(&tokens, self.diags);
        let mut imports: Vec<ModuleImport> = Vec::new();
        for item in &prog.items {
            let TopLevel::ModImport { path, alias, span } = item else {
                continue;
            };
            let target = self.load_import(path, None, *span);
            imports.push(ModuleImport {
                alias: alias.clone(),
                target,
            });
        }
        self.modules[id] = Some(Module {
            label: name.to_string(),
            prog,
            imports,
        });
    }

    fn materialize_html(&mut self) {
        let usadas = self.dotted.clone();
        if let Some(&id) = self.loaded.get("std/tag")
            && self.modules[id].is_none()
        {
            let src = crate::html::funciones::tag_source(Some(&usadas));
            self.fill_virtual(id, "std/tag", &src);
        }
        if let Some(&id) = self.loaded.get("std/html")
            && self.modules[id].is_none()
        {
            let src = crate::html::funciones::html_source(Some(&usadas));
            self.fill_virtual(id, "std/html", &src);
        }
    }

    fn finish(mut self) -> (Program, Vec<SourceFile>) {
        self.materialize_html();
        let mut written = self.written_classes;
        if self.loaded.contains_key("std/kit") {
            // El aviso de clase antigua ya dice cómo se llama ahora: basta con ese.
            let (old, rest) = written.into_iter().partition(|(c, _)| OLD_KIT_CLASSES.contains(&c.as_str()));
            written = rest;
            for (class, span) in old {
                self.diags.push(old_class_warning(&class, span));
            }
        }
        let dir = self.sources.first().map(|s| Path::new(&s.name)).filter(|p| p.is_absolute()).and_then(Path::parent);
        if let Some(styles) = dir.filter(|_| !written.is_empty()).and_then(css::ProjectStyles::find) {
            for warning in unstyled_warnings(&written, &styles) {
                self.diags.push(warning);
            }
        }
        let mut modules: Vec<Module> = self.modules.into_iter().flatten().collect();
        // Con errores de sintaxis falta código: los avisos esperan a que se arreglen.
        if !self.diags.has_errors() {
            let sources: Vec<lint::Source> = (0..modules.len()).map(|id| lint_source(&modules, id)).collect();
            for warning in lint::check(&sources) {
                self.diags.push(warning);
            }
        }
        let module_name = modules.first().and_then(|m| m.prog.module_name.clone());

        // Un `import` sin alias trae los nombres tal cual, así que basta con uno para que
        // el módulo los conserve. Si solo se importa con alias, se renombran.
        let mut plain: HashSet<usize> = HashSet::from([0]);
        for m in &modules {
            plain.extend(m.imports.iter().filter(|i| i.alias.is_none()).filter_map(|i| i.target));
        }
        let names = final_names(&modules, &plain);
        let symbols: Vec<HashMap<String, (bool, String)>> = modules
            .iter()
            .zip(&names)
            .map(|(m, names)| {
                module_defs(m)
                    .into_iter()
                    .filter(|d| d.host.is_none())
                    .map(|d| (d.name.to_string(), (d.is_pub, names[&(d.kind, d.name.to_string())].clone())))
                    .collect()
            })
            .collect();
        let mut renames: Vec<HashMap<String, String>> =
            (0..modules.len()).map(|id| module_renames(&modules, &names, id)).collect();
        // Una función llamada como una del lenguaje (`len`) solo la tapa donde se ve.
        for (_, name) in names.iter().flat_map(|n| n.iter()).filter(|((k, n), f)| {
            *k == DefKind::Func && n == *f && Intrinsic::from_name(n).is_some()
        }) {
            for (id, renames) in renames.iter_mut().enumerate() {
                if !sees(&modules, id, name) {
                    renames.entry(name.clone()).or_insert_with(|| format!("{}{}", INTRINSIC_PREFIX, name));
                }
            }
        }

        let mut module_aliases: HashMap<u32, HashMap<String, HashMap<String, (bool, String)>>> =
            HashMap::new();
        for (id, m) in modules.iter().enumerate() {
            for imp in &m.imports {
                if let (Some(alias), Some(target)) = (&imp.alias, imp.target) {
                    module_aliases
                        .entry(id as u32)
                        .or_default()
                        .insert(alias.clone(), symbols[target].clone());
                }
            }
        }

        let std_files = (0..modules.len()).filter(|&id| modules[id].is_std()).map(|id| id as u32).collect();

        let mut merge = Merge {
            renames,
            emitted: HashSet::new(),
            seen_host_imports: HashSet::new(),
            items: Vec::new(),
        };
        if !modules.is_empty() {
            merge.emit(&mut modules, 0);
        }
        (
            Program {
                module_name,
                items: merge.items,
                module_aliases,
                std_files,
            },
            self.sources,
        )
    }
}

/// Los tipos, las variables y las funciones no chocan entre sí aunque se llamen igual.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DefKind {
    Type,
    Global,
    Func,
}

struct Def<'a> {
    kind: DefKind,
    name: &'a str,
    is_pub: bool,
    exported: bool,
    /// Módulo y campo de un `import rt.x(...)`. Dos iguales son la misma función.
    host: Option<(&'a str, &'a str)>,
}

fn module_defs(module: &Module) -> Vec<Def<'_>> {
    let def = |kind, name, is_pub| Def { kind, name, is_pub, exported: false, host: None };
    module
        .prog
        .items
        .iter()
        .filter_map(|item| match item {
            TopLevel::Struct(s) => Some(def(DefKind::Type, &s.name, s.is_pub)),
            TopLevel::Enum(e) => Some(def(DefKind::Type, &e.name, e.is_pub)),
            TopLevel::Global(g) => Some(def(DefKind::Global, &g.name, g.is_pub)),
            TopLevel::Func(f) => Some(Def {
                exported: f.exported,
                ..def(DefKind::Func, &f.name, f.is_pub || f.exported)
            }),
            TopLevel::Import(i) => Some(Def {
                host: Some((&i.module, &i.field)),
                ..def(DefKind::Func, &i.local_name, i.is_pub || !module.is_std())
            }),
            _ => None,
        })
        .collect()
}

type Names = HashMap<(DefKind, String), String>;

/// Nombre final de cada símbolo, por módulo. Los módulos que solo se importan con alias
/// llevan el prefijo higiénico `m<file_id>__`. En los demás solo lo llevan los que chocan
/// con otro archivo: el nombre original se lo queda la función exportada, si la hay, o si
/// no el archivo de entrada, luego el que lo marca `pub` y luego el primero cargado.
fn final_names(modules: &[Module], plain: &HashSet<usize>) -> Vec<Names> {
    let defs: Vec<Vec<Def>> = modules.iter().map(module_defs).collect();
    let mut host_owner: HashMap<(&str, &str, &str), usize> = HashMap::new();
    // Quién define cada nombre original: (preferencia, dueño).
    let mut claims: HashMap<(DefKind, &str), Vec<(u8, usize)>> = HashMap::new();
    for (id, defs) in defs.iter().enumerate() {
        for d in defs {
            let owner = match d.host {
                Some((module, field)) => *host_owner.entry((module, field, d.name)).or_insert(id),
                None if !plain.contains(&id) => continue,
                None => id,
            };
            let rank = match d {
                _ if d.exported => 0,
                _ if owner == 0 => 1,
                _ if d.is_pub => 2,
                _ => 3,
            };
            claims.entry((d.kind, d.name)).or_default().push((rank, owner));
        }
    }
    defs.iter()
        .enumerate()
        .map(|(id, defs)| {
            defs.iter()
                .map(|d| {
                    let owner = d.host.map_or(id, |(m, f)| host_owner[&(m, f, d.name)]);
                    let keeps = (d.host.is_some() || plain.contains(&id)) && {
                        let claims = &claims[&(d.kind, d.name)];
                        let best = claims.iter().min().map(|c| c.1);
                        // Dos exports iguales no se pueden arreglar: queda el error de duplicado.
                        best == Some(owner) || claims.contains(&(0, owner))
                    };
                    let name = if keeps {
                        d.name.to_string()
                    } else {
                        format!("m{}__{}", owner, d.name)
                    };
                    ((d.kind, d.name.to_string()), name)
                })
                .collect()
        })
        .collect()
}

/// Qué nombres hay que cambiar dentro de un módulo: los suyos y los de sus imports sin
/// alias que han recibido otro nombre. Lo propio tapa a lo importado.
/// Marca de una llamada a la función del lenguaje, aunque haya otra con su nombre. El espacio
/// impide que coincida con un nombre del programa.
pub const INTRINSIC_PREFIX: &str = "rt ";

/// Marca de una pieza interna de `std` que un programa intenta usar: detrás van el módulo y el
/// nombre. `sema.rs` la convierte en un error.
const INTERNAL_PREFIX: &str = "interna ";

/// Marca de una pieza interna de `std` en el código que escribe el compilador, que sí la ve.
pub const STD_PREFIX: &str = "std ";

/// Módulo y nombre de una pieza interna de `std`, si `name` lleva su marca.
pub fn internal_item(name: &str) -> Option<(&str, &str)> {
    name.strip_prefix(INTERNAL_PREFIX)?.split_once(' ')
}

/// El módulo `id` como lo miran los avisos: qué función es cada nombre que se puede llamar.
fn lint_source(modules: &[Module], id: usize) -> lint::Source<'_> {
    let mut visible = HashMap::new();
    let mut seen = HashSet::from([id]);
    let mut level = vec![id];
    // Gana lo más cercano: lo propio y luego el import más directo.
    while !level.is_empty() {
        let mut next = Vec::new();
        for &m in &level {
            let hidden = !modules[id].is_std() && modules[m].is_std();
            for d in module_defs(&modules[m]).iter().filter(|d| d.kind == DefKind::Func && (d.is_pub || !hidden)) {
                visible.entry(d.name).or_insert(m);
            }
            let plain = modules[m].imports.iter().filter(|i| i.alias.is_none());
            next.extend(plain.filter_map(|i| i.target).filter(|t| seen.insert(*t)));
        }
        level = next;
    }
    let aliases = modules[id].imports.iter().filter_map(|i| Some((i.alias.as_deref()?, i.target?))).collect();
    lint::Source { label: &modules[id].label, prog: &modules[id].prog, visible, aliases }
}

/// Indica si `name` está definido en el módulo `id` o en los que importa sin alias.
fn sees(modules: &[Module], id: usize, name: &str) -> bool {
    let mut seen = HashSet::from([id]);
    let mut todo = vec![id];
    while let Some(m) = todo.pop() {
        if module_defs(&modules[m]).iter().any(|d| d.kind == DefKind::Func && d.name == name) {
            return true;
        }
        let plain = modules[m].imports.iter().filter(|i| i.alias.is_none());
        todo.extend(plain.filter_map(|i| i.target).filter(|t| seen.insert(*t)));
    }
    false
}

fn module_renames(modules: &[Module], names: &[Names], id: usize) -> HashMap<String, String> {
    let own = &names[id];
    let mut found: HashMap<(DefKind, String), Vec<(usize, usize, String)>> = HashMap::new();
    // Lo interno de `std`: nombre, módulo y nombre final.
    let mut internal: Vec<(String, String, String)> = Vec::new();
    let mut seen = HashSet::from([id]);
    let mut level = vec![id];
    let mut depth = 0;
    while !level.is_empty() {
        let mut next = Vec::new();
        for target in level.iter().flat_map(|&m| &modules[m].imports).filter(|i| i.alias.is_none()) {
            if let Some(t) = target.target.filter(|t| seen.insert(*t)) {
                next.push(t);
            }
        }
        for &m in &next {
            for d in module_defs(&modules[m]) {
                let key = (d.kind, d.name.to_string());
                let from_std = modules[m].is_std();
                if from_std && !d.is_pub && !modules[id].is_std() {
                    internal.push((d.name.to_string(), modules[m].label.clone(), names[m][&key].clone()));
                } else if !own.contains_key(&key) {
                    let final_name = names[m][&key].clone();
                    // Gana lo público del programa y, a igualdad, el import más directo.
                    let rank = if d.is_pub && !from_std { depth } else { depth + modules.len() };
                    found.entry(key).or_default().push((rank, m, final_name));
                }
            }
        }
        level = next;
        depth += 1;
    }

    let mut out: HashMap<String, String> = HashMap::new();
    let visible: HashSet<&String> = found.keys().chain(own.keys()).map(|(_, name)| name).collect();
    for (name, label, final_name) in internal {
        if !visible.contains(&name) {
            out.insert(name.clone(), format!("{}{} {}", INTERNAL_PREFIX, label, name));
        }
        out.insert(format!("{}{}", STD_PREFIX, name), final_name);
    }
    for ((_, name), candidates) in found {
        let best = candidates.iter().map(|c| c.0).min();
        let mut top: Vec<&(usize, usize, String)> =
            candidates.iter().filter(|c| Some(c.0) == best).collect();
        top.sort();
        top.dedup_by(|a, b| a.2 == b.2);
        let target = if let [only] = top[..] {
            only.2.clone()
        } else {
            // No es un identificador válido, así que usarlo da un error que lo explica.
            let files: Vec<String> = top.iter().map(|c| modules[c.1].label.clone()).collect();
            crate::trf!("{} (está en {}; usa un alias para distinguirlos)", "{} (it is in {}; use an alias to tell them apart)", name, files.join(crate::i18n::tr(" y en ", " and in ")))
        };
        if target != name {
            out.insert(name, target);
        }
    }
    for ((_, name), final_name) in own {
        if final_name != name {
            out.insert(name.clone(), final_name.clone());
        }
    }
    out
}

struct Merge {
    /// Por módulo, los nombres que cambian: original -> final.
    renames: Vec<HashMap<String, String>>,
    emitted: HashSet<usize>,
    seen_host_imports: HashSet<(String, String, String)>,
    items: Vec<TopLevel>,
}

impl Merge {
    /// Añade los símbolos del módulo, con los de cada import en el lugar del `import`.
    fn emit(&mut self, modules: &mut [Module], id: usize) {
        if !self.emitted.insert(id) {
            return;
        }
        let rename = std::mem::take(&mut self.renames[id]);
        let items = std::mem::take(&mut modules[id].prog.items);
        let imports = std::mem::take(&mut modules[id].imports);
        let mut targets = imports.into_iter().map(|i| i.target);
        for mut item in items {
            if let TopLevel::ModImport { .. } = item {
                if let Some(target) = targets.next().flatten() {
                    self.emit(modules, target);
                }
                continue;
            }
            if !rename.is_empty() {
                mangle_toplevel(&mut item, &rename);
            }
            self.push_item(item);
        }
    }

    fn push_item(&mut self, item: TopLevel) {
        if let TopLevel::Import(imp) = &item {
            let key = (
                imp.module.clone(),
                imp.field.clone(),
                imp.local_name.clone(),
            );
            if !self.seen_host_imports.insert(key) {
                return;
            }
        }
        self.items.push(item);
    }
}

fn mangle_toplevel(item: &mut TopLevel, map: &HashMap<String, String>) {
    // Un parámetro de tipo tapa al tipo del mismo nombre.
    let type_params = match item {
        TopLevel::Struct(s) => &s.type_params,
        TopLevel::Enum(e) => &e.type_params,
        TopLevel::Func(f) => &f.type_params,
        _ => &Vec::new(),
    };
    let mut without = HashMap::new();
    let map = if type_params.iter().any(|t| map.contains_key(t)) {
        without.extend(map.iter().filter(|(k, _)| !type_params.contains(k)).map(|(k, v)| (k.clone(), v.clone())));
        &without
    } else {
        map
    };
    match item {
        TopLevel::Import(i) => {
            if let Some(m) = map.get(&i.local_name) {
                i.local_name = m.clone();
            }
            for p in &mut i.params {
                mangle_type(&mut p.ty, map);
            }
            mangle_type(&mut i.ret, map);
        }
        TopLevel::Struct(s) => {
            if let Some(m) = map.get(&s.name) {
                s.name = m.clone();
            }
            for f in &mut s.fields {
                mangle_type(&mut f.ty, map);
            }
        }
        TopLevel::Enum(e) => {
            if let Some(m) = map.get(&e.name) {
                e.name = m.clone();
            }
            for v in &mut e.variants {
                for f in &mut v.fields {
                    mangle_type(f, map);
                }
            }
        }
        TopLevel::Global(g) => {
            if let Some(m) = map.get(&g.name) {
                g.name = m.clone();
            }
            mangle_type(&mut g.ty, map);
            mangle_expr(&mut g.init, map, &HashSet::new());
        }
        TopLevel::Func(f) => {
            if let Some(m) = map.get(&f.name) {
                f.name = m.clone();
            }
            for p in &mut f.params {
                mangle_type(&mut p.ty, map);
            }
            mangle_type(&mut f.ret, map);
            let locals = f.params.iter().map(|p| p.name.clone()).collect();
            mangle_block(&mut f.body, map, &locals);
        }
        TopLevel::Export(e) => {
            if let Some(m) = map.get(&e.target) {
                e.target = m.clone();
            }
        }
        TopLevel::Test(t) => mangle_block(&mut t.body, map, &HashSet::new()),
        _ => {}
    }
}

fn mangle_type(ty: &mut TypeName, map: &HashMap<String, String>) {
    match ty {
        TypeName::Named(n) => {
            if let Some(m) = map.get(n) {
                *n = m.clone();
            }
        }
        TypeName::Generic(n, args) => {
            if let Some(m) = map.get(n) {
                *n = m.clone();
            }
            for a in args {
                mangle_type(a, map);
            }
        }
        TypeName::List(inner) | TypeName::Option(inner) => mangle_type(inner, map),
        TypeName::Result(ok, err) => {
            mangle_type(ok, map);
            mangle_type(err, map);
        }
        TypeName::Tuple(elems) => {
            for e in elems {
                mangle_type(e, map);
            }
        }
        TypeName::Fn { params, ret } => {
            for p in params {
                mangle_type(p, map);
            }
            mangle_type(ret, map);
        }
        _ => {}
    }
}

/// Renombra las referencias a símbolos del módulo. `locals` son los nombres ligados
/// en el ámbito actual: ocultan al símbolo del módulo y no se renombran.
fn mangle_block(blk: &mut Block, map: &HashMap<String, String>, locals: &HashSet<String>) {
    let mut locals = locals.clone();
    for s in &mut blk.stmts {
        match s {
            Stmt::Let { name, ty, init, .. } => {
                if let Some(t) = ty {
                    mangle_type(t, map);
                }
                mangle_expr(init, map, &locals);
                locals.insert(name.clone());
            }
            Stmt::LetTuple { names, init, .. } => {
                mangle_expr(init, map, &locals);
                locals.extend(names.iter().cloned());
            }
            Stmt::Assign { name, value, .. } => {
                if !locals.contains(name)
                    && let Some(m) = map.get(name) {
                        *name = m.clone();
                    }
                mangle_expr(value, map, &locals);
            }
            Stmt::Expr(e) => mangle_expr(e, map, &locals),
            Stmt::While { cond, body, .. } => {
                mangle_expr(cond, map, &locals);
                mangle_block(body, map, &locals);
            }
            Stmt::For { var, iter, end, body, .. } => {
                mangle_expr(iter, map, &locals);
                if let Some(end) = end {
                    mangle_expr(end, map, &locals);
                }
                let mut inner = locals.clone();
                inner.insert(var.clone());
                mangle_block(body, map, &inner);
            }
            Stmt::Return { value: Some(v), .. } => mangle_expr(v, map, &locals),
            _ => {}
        }
    }
    if let Some(t) = &mut blk.tail {
        mangle_expr(t, map, &locals);
    }
}

fn mangle_expr(expr: &mut Expr, map: &HashMap<String, String>, locals: &HashSet<String>) {
    match &mut expr.kind {
        ExprKind::Var(n) => {
            if let Some(m) = map.get(n).filter(|_| !locals.contains(n)) {
                *n = m.clone();
            }
        }
        ExprKind::StrInterp(parts) | ExprKind::TupleLit(parts) | ExprKind::ListLit(parts) => {
            for p in parts {
                mangle_expr(p, map, locals);
            }
        }
        ExprKind::Unary(_, e)
        | ExprKind::FieldAccess { target: e, .. }
        | ExprKind::TupleIndex { target: e, .. }
        | ExprKind::Panic { msg: e } => mangle_expr(e, map, locals),
        ExprKind::Cast(e, ty) => {
            mangle_expr(e, map, locals);
            mangle_type(ty, map);
        }
        ExprKind::Binary(_, l, r)
        | ExprKind::Index { target: l, index: r }
        | ExprKind::Assert { cond: l, msg: r } => {
            mangle_expr(l, map, locals);
            mangle_expr(r, map, locals);
        }
        ExprKind::Call {
            callee,
            type_args,
            args,
        } => {
            mangle_expr(callee, map, locals);
            for t in type_args {
                mangle_type(t, map);
            }
            for a in args {
                mangle_expr(a, map, locals);
            }
        }
        ExprKind::StructLit {
            name,
            type_args,
            spread,
            fields,
        } => {
            if let Some(m) = map.get(name) {
                *name = m.clone();
            }
            for t in type_args {
                mangle_type(t, map);
            }
            if let Some(s) = spread {
                mangle_expr(s, map, locals);
            }
            for (_, v) in fields {
                mangle_expr(v, map, locals);
            }
        }
        ExprKind::EnumLit {
            enum_name,
            type_args,
            args,
            ..
        } => {
            if let Some(m) = map.get(enum_name) {
                *enum_name = m.clone();
            }
            for t in type_args {
                mangle_type(t, map);
            }
            for a in args {
                mangle_expr(a, map, locals);
            }
        }
        ExprKind::Match { scrutinee, arms } => {
            mangle_expr(scrutinee, map, locals);
            for arm in arms {
                mangle_pattern(&mut arm.pattern, map);
                let mut inner = locals.clone();
                pattern_names(&arm.pattern, &mut inner);
                if let Some(g) = &mut arm.guard {
                    mangle_expr(g, map, &inner);
                }
                mangle_expr(&mut arm.body, map, &inner);
            }
        }
        ExprKind::Lambda { params, ret, body } => {
            for p in params.iter_mut() {
                mangle_type(&mut p.ty, map);
            }
            if let Some(r) = ret {
                mangle_type(r, map);
            }
            let mut inner = locals.clone();
            inner.extend(params.iter().map(|p| p.name.clone()));
            mangle_expr(body, map, &inner);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            mangle_expr(cond, map, locals);
            mangle_block(then_branch, map, locals);
            if let Some(eb) = else_branch {
                mangle_expr(eb, map, locals);
            }
        }
        ExprKind::Block(b) => mangle_block(b, map, locals),
        _ => {}
    }
}

fn pattern_names(pat: &Pattern, out: &mut HashSet<String>) {
    out.extend(pat.as_loose_name().map(str::to_string));
    match pat {
        Pattern::Bind(name) => {
            out.insert(name.clone());
        }
        Pattern::Enum { subpats, .. } | Pattern::Or(subpats) => {
            for sp in subpats {
                pattern_names(sp, out);
            }
        }
        _ => {}
    }
}

fn mangle_pattern(pat: &mut Pattern, map: &HashMap<String, String>) {
    let subpats = match pat {
        Pattern::Enum { enum_name, subpats, .. } => {
            if let Some(m) = enum_name.as_ref().and_then(|en| map.get(en)) {
                *enum_name = Some(m.clone());
            }
            subpats
        }
        Pattern::Or(alts) => alts,
        _ => return,
    };
    for sp in subpats {
        mangle_pattern(sp, map);
    }
}
