//! Sugerencias para los errores más comunes de quien viene de otro lenguaje.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::loader::{std_source, STD_MODULES};

/// Algo que ofrece un módulo de `std`: una función o un tipo.
pub struct StdItem {
    pub module: &'static str,
    pub name: String,
    /// `nombre(a: T) -> R` en una función; la declaración entera en un tipo.
    pub signature: String,
    pub is_type: bool,
    /// Lleva `pub`: lo pueden usar los programas.
    pub is_pub: bool,
}

/// Cómo se pasa de un nombre anterior al actual.
#[derive(Clone, Copy, PartialEq)]
pub enum Change {
    /// Basta con cambiar el nombre.
    Name,
    /// `int_to_str(n)` pasa a `"${n}"`.
    Text,
    /// No es exactamente lo mismo: lo que hay que revisar.
    ByHand(&'static str),
}

/// Un nombre que sigue funcionando y tiene un sustituto.
pub struct Renamed {
    /// Módulo de `std`; vacío si es del lenguaje.
    pub old_module: &'static str,
    pub old: &'static str,
    pub module: &'static str,
    pub new: &'static str,
    pub change: Change,
}

const fn renamed(old_module: &'static str, old: &'static str, module: &'static str, new: &'static str, change: Change) -> Renamed {
    Renamed { old_module, old, module, new, change }
}

/// Para cada tarea hay una sola forma recomendada. Las demás compilan con un aviso.
pub const RENAMED: &[Renamed] = &[
    renamed("", "int_to_str", "", "\"${n}\"", Change::Text),
    renamed("", "float_to_str", "", "\"${n}\"", Change::Text),
    renamed("", "abs_f64", "std/math", "math_abs", Change::Name),
    renamed("", "sqrt_f64", "std/math", "math_sqrt", Change::Name),
    renamed("", "floor_f64", "std/math", "math_floor", Change::Name),
    renamed("", "ceil_f64", "std/math", "math_ceil", Change::Name),
    renamed("", "round_f64", "std/math", "math_round", Change::Name),
    renamed("", "trunc_f64", "std/math", "math_trunc", Change::Name),
    renamed("", "min_f64", "std/math", "math_min", Change::Name),
    renamed("", "max_f64", "std/math", "math_max", Change::Name),
    renamed("std/auth", "can", "std/auth", "auth_can", Change::Name),
    renamed("std/time", "perf_now", "std/time", "time_perf_ms", Change::Name),
    renamed(
        "std/http",
        "timer_timeout",
        "std/time",
        "time_set_timeout",
        Change::ByHand("devuelve el número del temporizador: `let _id = time_set_timeout(ms, f)`"),
    ),
    renamed(
        "std/router",
        "router_query_param",
        "std/router",
        "router_query",
        Change::ByHand("ya da el valor descodificado: si lo pasabas por `url_decode`, quítalo"),
    ),
];

/// El sustituto de `name`, si es un nombre anterior de `module`.
pub fn renamed_from(module: &str, name: &str) -> Option<&'static Renamed> {
    RENAMED.iter().find(|r| r.old == name && r.old_module == module)
}

/// Todo lo que definen los módulos de `std`, en el orden de `STD_MODULES`.
pub fn std_items() -> &'static [StdItem] {
    static ITEMS: OnceLock<Vec<StdItem>> = OnceLock::new();
    ITEMS.get_or_init(|| STD_MODULES.iter().flat_map(|m| items_of(m)).collect())
}

fn items_of(module: &'static str) -> Vec<StdItem> {
    let src = std_source(module).unwrap_or_default();
    let mut out = Vec::new();
    let mut offset = 0;
    for line in src.split_inclusive('\n') {
        let rest = &src[offset..];
        offset += line.len();
        let is_pub = rest.starts_with("pub ");
        let decl = rest.strip_prefix("pub ").unwrap_or(rest);
        let (signature, is_type) = if let Some(f) = decl.strip_prefix("fn ") {
            (f.split(" {").next().unwrap_or(f), false)
        } else if let Some(f) = decl.strip_prefix("import rt.") {
            (f.lines().next().unwrap_or(f), false)
        } else if ["struct ", "enum ", "json struct ", "json enum "].iter().any(|k| decl.starts_with(k)) {
            (decl.split_inclusive('}').next().unwrap_or(decl), true)
        } else {
            continue;
        };
        let head = if is_type {
            signature.split(['{', '<']).next().unwrap_or_default().split_whitespace().last().unwrap_or_default()
        } else {
            signature.split(['(', '<']).next().unwrap_or_default()
        };
        out.push(StdItem {
            module,
            name: head.trim().to_string(),
            signature: one_line(signature),
            is_type,
            is_pub,
        });
    }
    out
}

/// Junta en una línea una declaración repartida en varias, sin sus comentarios.
fn one_line(text: &str) -> String {
    let lines = text.lines().map(|l| l.split("//").next().unwrap_or_default());
    let joined = lines.flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ");
    joined.replace("( ", "(").replace(", )", ")").replace(", }", " }")
}

/// Lo que `std/http` conserva para los programas anteriores y ahora está en otro módulo.
const MOVED: &[&str] = &["storage_get", "storage_set", "raf_request"];

/// Lo que `std` ofrece: ni lo interno ni los nombres anteriores.
pub fn is_offered(item: &StdItem) -> bool {
    let moved = item.module == "std/http" && MOVED.contains(&item.name.as_str());
    item.is_pub && !moved && renamed_from(item.module, &item.name).is_none()
}

/// La función de `std` con ese nombre, si la puede usar un programa.
fn std_fn(name: &str) -> Option<&'static StdItem> {
    std_items().iter().find(|i| !i.is_type && i.name == name && i.is_pub)
}

/// ¿Es una pieza de `std` que un programa no puede usar?
pub fn is_internal(name: &str) -> bool {
    std_items().iter().any(|i| i.name == name) && !std_items().iter().any(|i| i.name == name && i.is_pub)
}

/// Cómo se llama una función de `std`, si tiene `params` parámetros.
pub fn usage(name: &str, params: usize) -> Option<String> {
    let item = std_fn(name)?;
    let list = item.signature.split_once('(')?.1;
    let mut depth = 0;
    let mut found = usize::from(!list.starts_with(')'));
    for c in list.chars() {
        match c {
            '(' | '[' | '<' => depth += 1,
            ')' if depth == 0 => break,
            ')' | ']' | '>' => depth -= i32::from(depth > 0),
            ',' if depth == 0 => found += 1,
            _ => {}
        }
    }
    (found == params).then(|| format!("se usa así: `{}`", item.signature))
}

/// Distancia de edición, con los cambios de orden entre vecinas como un solo paso.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let change = rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = change.min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

/// El nombre más parecido, si se parece lo bastante para ser una errata.
pub fn closest<'n>(name: &str, options: impl IntoIterator<Item = &'n str>) -> Option<&'n str> {
    let len = name.chars().count();
    let limit = match len {
        0..=2 => 0,
        3..=5 => 1,
        6..=9 => 2,
        _ => 3,
    };
    options
        .into_iter()
        .filter(|o| *o != name)
        .map(|o| (distance(&name.to_lowercase(), &o.to_lowercase()), o))
        .filter(|(d, _)| *d <= limit)
        .min()
        .map(|(_, o)| o)
}

/// Lo que en RT+ se llama o se escribe de otra manera.
fn other_languages(name: &str) -> Option<&'static str> {
    static KNOWN: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        HashMap::from([
            ("null", "no hay `null`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`"),
            ("nil", "no hay `nil`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`"),
            ("undefined", "no hay `undefined`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`"),
            ("True", "se escribe `true`"),
            ("False", "se escribe `false`"),
            ("this", "no hay `this`: pasa el valor como parámetro"),
            ("self", "no hay `self`: pasa el valor como parámetro"),
            ("print", "declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`"),
            ("println", "declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`"),
            ("console", "declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`"),
            ("console_log", "declara antes `import rt.console_log(texto: str)`"),
            ("map", "usa `list_map(lista, |x| ...)`, de `std/list`"),
            ("filter", "usa `list_filter(lista, |x| ...)`, de `std/list`"),
            ("reduce", "usa `list_fold(lista, inicial, |total: A, x: T| ...)`, de `std/list`"),
            ("fold", "usa `list_fold(lista, inicial, |total: A, x: T| ...)`, de `std/list`"),
            ("sum", "usa `list_fold(lista, 0, |total: int, x: int| total + x)`, de `std/list`"),
            ("find", "usa `list_find(lista, |x| ...)`, de `std/list`"),
            ("sorted", "usa `list_sort(lista, |a, b| a < b)`, de `std/list`"),
            ("sort", "usa `list_sort(lista, |a, b| a < b)`, de `std/list`"),
            ("append", "usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva"),
            ("list_append", "usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva"),
            ("list_push", "usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva"),
            ("concat", "usa `list_concat(a, b)`, de `std/list`"),
            ("list_len", "usa `len(lista)`"),
            ("range", "para contar escribe `for i in 0..n`, y para recorrer una lista, `for x in lista`"),
            ("str", "para pasar un valor a texto escribe `\"${valor}\"`"),
            ("String", "para pasar un valor a texto escribe `\"${valor}\"`"),
            ("to_string", "para pasar un valor a texto escribe `\"${valor}\"`"),
            ("int", "usa `x as int`, o `str_to_int(texto)`, que da un `Option`"),
            ("float", "usa `x as float`, o `str_to_float(texto)`, que da un `Option`"),
            ("parseInt", "usa `str_to_int(texto)`, que da un `Option`"),
            ("parseFloat", "usa `str_to_float(texto)`, que da un `Option`"),
            ("fetch", "usa `api_get(api_new(\"/api\"), ruta, al_acabar)`, de `std/api`"),
            ("localStorage", "usa `storage_get(clave)` y `storage_set(clave, valor)`, de `std/storage`"),
            ("JSON", "usa `json_parse(texto)`, de `std/json`"),
            ("document", "usa `std/app` para dibujar la página, o `std/dom` para tocarla"),
            ("window", "usa `std/router` para la dirección, `std/storage` para el almacenamiento y `std/time` para el reloj"),
            ("elif", "se escribe `else if`"),
            ("panic", "usa `assert(condición, \"mensaje\")`, o devuelve `Err(...)`"),
            ("throw", "no hay excepciones: devuelve `Result<T, E>` con `Err(...)`"),
            ("try", "no hay excepciones: una función que puede fallar devuelve `Result<T, E>`, que se lee con `match`"),
            ("async", "no hay `async`/`await`: usa callbacks en `api_get` o `std/task`"),
            ("await", "no hay `async`/`await`: usa callbacks en `api_get` o `std/task`"),
            ("Promise", "no hay promesas: usa callbacks en `api_get` o `std/task`"),
            ("setTimeout", "usa `time_set_timeout(ms, f)`, de `std/time`"),
            ("useState", "el estado vive en `Model` y cambia en `update` (`std/app`)"),
            ("stringify", "usa `json_encode` o `json struct`, de `std/json`"),
        ])
    });
    known.get(name).copied()
}

/// Ayuda para un nombre que no existe. `visible` son los que sí se pueden usar ahí.
pub fn unknown_name<'n>(name: &str, visible: impl IntoIterator<Item = &'n str>) -> Option<String> {
    if let Some(item) = std_fn(name) {
        return Some(format!("está en `{0}`: añade `import \"{0}\"`", item.module));
    }
    if let Some(near) = closest(name, visible) {
        return Some(format!("¿querías decir `{}`?", near));
    }
    if let Some(text) = other_languages(name) {
        return Some(text.to_string());
    }
    let offered = std_items().iter().filter(|i| !i.is_type && is_offered(i));
    let near = closest(name, offered.map(|i| i.name.as_str()))?;
    let item = std_fn(near)?;
    Some(format!("¿querías decir `{}`, de `{}`?", near, item.module))
}

/// Ayuda para un tipo que no existe.
pub fn unknown_type<'n>(name: &str, visible: impl IntoIterator<Item = &'n str>) -> Option<String> {
    let known = match name {
        "string" | "String" | "Str" | "text" => "el tipo de los textos es `str`",
        "boolean" | "Bool" | "Boolean" => "se escribe `bool`",
        "number" | "Number" | "Int" | "integer" => "usa `int` para enteros y `float` para decimales",
        "double" | "Float" | "real" => "se escribe `float`",
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "usize" | "long" => "los enteros son `int` (32 bits) e `i64`",
        "char" | "Char" => "no hay tipo para un carácter: usa `str`",
        "Array" | "Vec" | "List" | "list" | "array" => "una lista de `T` se escribe `[T]`",
        "Map" | "HashMap" | "Dict" | "dict" => "usa `StrMap`, de `std/map`, que va de texto a texto, o una lista de structs",
        "Maybe" | "Optional" => "se escribe `Option<T>`",
        "any" | "object" | "Object" | "unknown" => "no hay un tipo para cualquier cosa: declara un `struct` o un `enum`",
        _ => "",
    };
    if let Some(item) = std_items().iter().find(|i| i.is_type && i.name == name) {
        return Some(format!("está en `{0}`: añade `import \"{0}\"`", item.module));
    }
    if !known.is_empty() {
        return Some(known.to_string());
    }
    closest(name, visible).map(|near| format!("¿querías decir `{}`?", near))
}

/// Qué escribir en vez de `valor.nombre` cuando `valor` es una lista (`"list"`) o un texto (`"str"`).
pub fn method(kind: &str, target: &str, name: &str) -> String {
    let direct = match (kind, name) {
        ("list", "len" | "length" | "size" | "count") => format!("`len({})`", target),
        ("str", "len" | "length" | "size") => format!("`str_len({})`", target),
        ("list", "push" | "append" | "add") => {
            format!("`list_add({}, valor)`, de `std/list`, que devuelve una lista nueva", target)
        }
        ("list", "reduce") => format!("`list_fold({}, inicial, |total: A, x: T| ...)`, de `std/list`", target),
        ("list", "some" | "includes" | "contains") => format!("`list_any({}, |x| ...)`, de `std/list`", target),
        ("list", "remove" | "removeAt") => format!("`list_remove({}, i)`, de `std/list`", target),
        ("list", "extend") => format!("`list_concat({}, otra)`, de `std/list`", target),
        ("list", "join") => format!("`str_join({}, separador)`, de `std/text`", target),
        ("str", "toUpperCase" | "to_uppercase") => format!("`str_upper({})`, de `std/text`", target),
        ("str", "toLowerCase" | "to_lowercase") => format!("`str_lower({})`, de `std/text`", target),
        ("str", "startsWith" | "startswith") => format!("`str_starts_with({}, inicio)`", target),
        ("str", "includes") => format!("`str_contains({}, buscado)`", target),
        ("str", "indexOf" | "find") => format!("`str_index_of({}, buscado)`", target),
        ("str", "strip") => format!("`str_trim({})`", target),
        ("str", "substring" | "substr") => format!("`str_slice({}, desde, hasta)`", target),
        _ => {
            let full = format!("{}_{}", kind, name);
            match std_fn(&full) {
                Some(item) => format!("`{}({}, ...)`, de `{}`", full, target, item.module),
                None if crate::sema::Intrinsic::from_name(&full).is_some() => format!("`{}({}, ...)`", full, target),
                None => format!("una función: `nombre({}, ...)`", target),
            }
        }
    };
    format!("no hay métodos; usa {}", direct)
}
