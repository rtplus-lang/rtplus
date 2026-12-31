//! Sugerencias para los errores más comunes de quien viene de otro lenguaje.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::html;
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
    /// No es exactamente lo mismo: lo que hay que revisar, en español y en inglés.
    ByHand(&'static str, &'static str),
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
        Change::ByHand("devuelve el número del temporizador: `let _id = time_set_timeout(ms, f)`", "it returns the timer number: `let _id = time_set_timeout(ms, f)`"),
    ),
    renamed(
        "std/router",
        "router_query_param",
        "std/router",
        "router_query",
        Change::ByHand("ya da el valor descodificado: si lo pasabas por `url_decode`, quítalo", "it already returns the decoded value: if you passed it through `url_decode`, remove that"),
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
    (found == params).then(|| crate::trf!("se usa así: `{}`", "it is used like this: `{}`", item.signature))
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
            ("null", crate::i18n::tr("no hay `null`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`", "there is no `null`: a value that may be missing is `Option<T>`, written `None` or `Some(value)`")),
            ("nil", crate::i18n::tr("no hay `nil`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`", "there is no `nil`: a value that may be missing is `Option<T>`, written `None` or `Some(value)`")),
            ("undefined", crate::i18n::tr("no hay `undefined`: un valor que puede faltar es `Option<T>`, y se escribe `None` o `Some(valor)`", "there is no `undefined`: a value that may be missing is `Option<T>`, written `None` or `Some(value)`")),
            ("True", crate::i18n::tr("se escribe `true`", "it is written `true`")),
            ("False", crate::i18n::tr("se escribe `false`", "it is written `false`")),
            ("this", crate::i18n::tr("no hay `this`: pasa el valor como parámetro", "there is no `this`: pass the value as a parameter")),
            ("self", crate::i18n::tr("no hay `self`: pasa el valor como parámetro", "there is no `self`: pass the value as a parameter")),
            ("print", crate::i18n::tr("declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`", "declare `import rt.console_log(text: str)` and use `console_log(\"...\")`")),
            ("println", crate::i18n::tr("declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`", "declare `import rt.console_log(text: str)` and use `console_log(\"...\")`")),
            ("console", crate::i18n::tr("declara `import rt.console_log(texto: str)` y usa `console_log(\"...\")`", "declare `import rt.console_log(text: str)` and use `console_log(\"...\")`")),
            ("console_log", crate::i18n::tr("declara antes `import rt.console_log(texto: str)`", "first declare `import rt.console_log(text: str)`")),
            ("map", crate::i18n::tr("usa `list_map(lista, |x| ...)`, de `std/list`", "use `list_map(list, |x| ...)`, from `std/list`")),
            ("filter", crate::i18n::tr("usa `list_filter(lista, |x| ...)`, de `std/list`", "use `list_filter(list, |x| ...)`, from `std/list`")),
            ("reduce", crate::i18n::tr("usa `list_fold(lista, inicial, |total: A, x: T| ...)`, de `std/list`", "use `list_fold(list, initial, |total: A, x: T| ...)`, from `std/list`")),
            ("fold", crate::i18n::tr("usa `list_fold(lista, inicial, |total: A, x: T| ...)`, de `std/list`", "use `list_fold(list, initial, |total: A, x: T| ...)`, from `std/list`")),
            ("sum", crate::i18n::tr("usa `list_fold(lista, 0, |total: int, x: int| total + x)`, de `std/list`", "use `list_fold(list, 0, |total: int, x: int| total + x)`, from `std/list`")),
            ("find", crate::i18n::tr("usa `list_find(lista, |x| ...)`, de `std/list`", "use `list_find(list, |x| ...)`, from `std/list`")),
            ("sorted", crate::i18n::tr("usa `list_sort(lista, |a, b| a < b)`, de `std/list`", "use `list_sort(list, |a, b| a < b)`, from `std/list`")),
            ("sort", crate::i18n::tr("usa `list_sort(lista, |a, b| a < b)`, de `std/list`", "use `list_sort(list, |a, b| a < b)`, from `std/list`")),
            ("append", crate::i18n::tr("usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva", "use `list_add(list, value)`, from `std/list`: it returns a new list")),
            ("list_append", crate::i18n::tr("usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva", "use `list_add(list, value)`, from `std/list`: it returns a new list")),
            ("list_push", crate::i18n::tr("usa `list_add(lista, valor)`, de `std/list`: devuelve una lista nueva", "use `list_add(list, value)`, from `std/list`: it returns a new list")),
            ("concat", crate::i18n::tr("usa `list_concat(a, b)`, de `std/list`", "use `list_concat(a, b)`, from `std/list`")),
            ("list_len", crate::i18n::tr("usa `len(lista)`", "use `len(list)`")),
            ("range", crate::i18n::tr("para contar escribe `for i in 0..n`, y para recorrer una lista, `for x in lista`", "to count write `for i in 0..n`, and to go through a list, `for x in list`")),
            ("str", crate::i18n::tr("para pasar un valor a texto escribe `\"${valor}\"`", "to turn a value into text write `\"${value}\"`")),
            ("String", crate::i18n::tr("para pasar un valor a texto escribe `\"${valor}\"`", "to turn a value into text write `\"${value}\"`")),
            ("to_string", crate::i18n::tr("para pasar un valor a texto escribe `\"${valor}\"`", "to turn a value into text write `\"${value}\"`")),
            ("int", crate::i18n::tr("usa `x as int`, o `str_to_int(texto)`, que da un `Option`", "use `x as int`, or `str_to_int(text)`, which returns an `Option`")),
            ("float", crate::i18n::tr("usa `x as float`, o `str_to_float(texto)`, que da un `Option`", "use `x as float`, or `str_to_float(text)`, which returns an `Option`")),
            ("parseInt", crate::i18n::tr("usa `str_to_int(texto)`, que da un `Option`", "use `str_to_int(text)`, which returns an `Option`")),
            ("parseFloat", crate::i18n::tr("usa `str_to_float(texto)`, que da un `Option`", "use `str_to_float(text)`, which returns an `Option`")),
            ("fetch", crate::i18n::tr("usa `api_get(api_new(\"/api\"), ruta, al_acabar)`, de `std/api`", "use `api_get(api_new(\"/api\"), path, on_done)`, from `std/api`")),
            ("localStorage", crate::i18n::tr("usa `storage_get(clave)` y `storage_set(clave, valor)`, de `std/storage`", "use `storage_get(key)` and `storage_set(key, value)`, from `std/storage`")),
            ("JSON", crate::i18n::tr("usa `json_parse(texto)`, de `std/json`", "use `json_parse(text)`, from `std/json`")),
            ("document", crate::i18n::tr("usa `std/app` para dibujar la página, o `std/dom` para tocarla", "use `std/app` to draw the page, or `std/dom` to touch it")),
            ("window", crate::i18n::tr("usa `std/router` para la dirección, `std/storage` para el almacenamiento y `std/time` para el reloj", "use `std/router` for the address, `std/storage` for storage and `std/time` for the clock")),
            ("elif", crate::i18n::tr("se escribe `else if`", "it is written `else if`")),
            ("panic", crate::i18n::tr("usa `assert(condición, \"mensaje\")`, o devuelve `Err(...)`", "use `assert(condition, \"message\")`, or return `Err(...)`")),
            ("throw", crate::i18n::tr("no hay excepciones: devuelve `Result<T, E>` con `Err(...)`", "there are no exceptions: return `Result<T, E>` with `Err(...)`")),
            ("try", crate::i18n::tr("no hay excepciones: una función que puede fallar devuelve `Result<T, E>`, que se lee con `match`", "there are no exceptions: a function that can fail returns `Result<T, E>`, which is read with `match`")),
            ("async", crate::i18n::tr("no hay `async`/`await`: usa callbacks en `api_get` o `std/task`", "there is no `async`/`await`: use callbacks in `api_get` or `std/task`")),
            ("await", crate::i18n::tr("no hay `async`/`await`: usa callbacks en `api_get` o `std/task`", "there is no `async`/`await`: use callbacks in `api_get` or `std/task`")),
            ("Promise", crate::i18n::tr("no hay promesas: usa callbacks en `api_get` o `std/task`", "there are no promises: use callbacks in `api_get` or `std/task`")),
            ("setTimeout", crate::i18n::tr("usa `time_set_timeout(ms, f)`, de `std/time`", "use `time_set_timeout(ms, f)`, from `std/time`")),
            ("useState", crate::i18n::tr("el estado vive en `Model` y cambia en `update` (`std/app`)", "the state lives in `Model` and changes in `update` (`std/app`)")),
            ("stringify", crate::i18n::tr("usa `json_encode` o `json struct`, de `std/json`", "use `json_encode` or `json struct`, from `std/json`")),
        ])
    });
    known.get(name).copied()
}

/// Ayuda para un nombre que no existe. `visible` son los que sí se pueden usar ahí.
pub fn unknown_name<'n>(name: &str, visible: impl IntoIterator<Item = &'n str>) -> Option<String> {
    if let Some(item) = std_fn(name) {
        return Some(crate::trf!("está en `{0}`: añade `import \"{0}\"`", "it is in `{0}`: add `import \"{0}\"`", item.module));
    }
    if let Some(near) = closest(name, visible) {
        return Some(crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", near));
    }
    if let Some(text) = other_languages(name) {
        return Some(text.to_string());
    }
    let offered = std_items().iter().filter(|i| !i.is_type && is_offered(i));
    let near = closest(name, offered.map(|i| i.name.as_str()))?;
    let item = std_fn(near)?;
    Some(crate::trf!("¿querías decir `{}`, de `{}`?", "did you mean `{}`, from `{}`?", near, item.module))
}

/// Ayuda para un tipo que no existe.
pub fn unknown_type<'n>(name: &str, visible: impl IntoIterator<Item = &'n str>) -> Option<String> {
    let known = match name {
        "string" | "String" | "Str" | "text" => crate::i18n::tr("el tipo de los textos es `str`", "the text type is `str`"),
        "boolean" | "Bool" | "Boolean" => crate::i18n::tr("se escribe `bool`", "it is written `bool`"),
        "number" | "Number" | "Int" | "integer" => crate::i18n::tr("usa `int` para enteros y `float` para decimales", "use `int` for integers and `float` for decimals"),
        "double" | "Float" | "real" => crate::i18n::tr("se escribe `float`", "it is written `float`"),
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "usize" | "long" => crate::i18n::tr("los enteros son `int` (32 bits) e `i64`", "the integers are `int` (32 bits) and `i64`"),
        "char" | "Char" => crate::i18n::tr("no hay tipo para un carácter: usa `str`", "there is no type for a character: use `str`"),
        "Array" | "Vec" | "List" | "list" | "array" => crate::i18n::tr("una lista de `T` se escribe `[T]`", "a list of `T` is written `[T]`"),
        "Map" | "HashMap" | "Dict" | "dict" => crate::i18n::tr("usa `StrMap`, de `std/map`, que va de texto a texto, o una lista de structs", "use `StrMap`, from `std/map`, which maps text to text, or a list of structs"),
        "Maybe" | "Optional" => crate::i18n::tr("se escribe `Option<T>`", "it is written `Option<T>`"),
        "any" | "object" | "Object" | "unknown" => crate::i18n::tr("no hay un tipo para cualquier cosa: declara un `struct` o un `enum`", "there is no type for just anything: declare a `struct` or an `enum`"),
        _ => "",
    };
    if let Some(item) = std_items().iter().find(|i| i.is_type && i.name == name) {
        return Some(crate::trf!("está en `{0}`: añade `import \"{0}\"`", "it is in `{0}`: add `import \"{0}\"`", item.module));
    }
    if !known.is_empty() {
        return Some(known.to_string());
    }
    closest(name, visible).map(|near| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", near))
}

/// Qué escribir en vez de `valor.nombre` cuando `valor` es una lista (`"list"`) o un texto (`"str"`).
pub fn method(kind: &str, target: &str, name: &str) -> String {
    let direct = match (kind, name) {
        ("list", "len" | "length" | "size" | "count") => format!("`len({})`", target),
        ("str", "len" | "length" | "size") => format!("`str_len({})`", target),
        ("list", "push" | "append" | "add") => {
            crate::trf!("`list_add({}, valor)`, de `std/list`, que devuelve una lista nueva", "`list_add({}, value)`, from `std/list`, which returns a new list", target)
        }
        ("list", "reduce") => crate::trf!("`list_fold({}, inicial, |total: A, x: T| ...)`, de `std/list`", "`list_fold({}, initial, |total: A, x: T| ...)`, from `std/list`", target),
        ("list", "some" | "includes" | "contains") => crate::trf!("`list_any({}, |x| ...)`, de `std/list`", "`list_any({}, |x| ...)`, from `std/list`", target),
        ("list", "remove" | "removeAt") => crate::trf!("`list_remove({}, i)`, de `std/list`", "`list_remove({}, i)`, from `std/list`", target),
        ("list", "extend") => crate::trf!("`list_concat({}, otra)`, de `std/list`", "`list_concat({}, other)`, from `std/list`", target),
        ("list", "join") => crate::trf!("`str_join({}, separador)`, de `std/text`", "`str_join({}, separator)`, from `std/text`", target),
        ("str", "toUpperCase" | "to_uppercase") => crate::trf!("`str_upper({})`, de `std/text`", "`str_upper({})`, from `std/text`", target),
        ("str", "toLowerCase" | "to_lowercase") => crate::trf!("`str_lower({})`, de `std/text`", "`str_lower({})`, from `std/text`", target),
        ("str", "startsWith" | "startswith") => format!("`str_starts_with({}, inicio)`", target),
        ("str", "includes") => format!("`str_contains({}, buscado)`", target),
        ("str", "indexOf" | "find") => format!("`str_index_of({}, buscado)`", target),
        ("str", "strip") => format!("`str_trim({})`", target),
        ("str", "substring" | "substr") => format!("`str_slice({}, desde, hasta)`", target),
        _ => {
            let full = format!("{}_{}", kind, name);
            match std_fn(&full) {
                Some(item) => crate::trf!("`{}({}, ...)`, de `{}`", "`{}({}, ...)`, from `{}`", full, target, item.module),
                None if crate::sema::Intrinsic::from_name(&full).is_some() => format!("`{}({}, ...)`", full, target),
                None => crate::trf!("una función: `nombre({}, ...)`", "a function: `name({}, ...)`", target),
            }
        }
    };
    crate::trf!("no hay métodos; usa {}", "there are no methods; use {}", direct)
}

/// Sugerencia si `name` se parece a una función de `std/html` o `std/tag`.
/// `html` es verdadero para `std/html`. Se mira toda la tabla, no solo lo generado.
pub fn html_alias_name(html_mod: bool, name: &str) -> Option<String> {
    let names = if html_mod { html::nombres_html() } else { html::nombres_tag() };
    closest(name, names.iter().map(String::as_str))
        .map(|near| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", near))
}
