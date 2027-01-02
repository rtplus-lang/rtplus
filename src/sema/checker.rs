use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Diagnostics, UNKNOWN_TYPE};
use crate::hints;
use crate::loader;
use crate::span::Span;

use super::types::*;
use super::match_lower::*;
use super::FuncChecker;

pub(super) struct Checker<'a> {
    pub(super) module_name: String,
    pub(super) module_aliases: HashMap<u32, HashMap<String, HashMap<String, (bool, String)>>>,
    pub(super) std_files: HashSet<u32>,
    /// Los que declara `std`, por su posición en `structs`.
    pub(super) std_structs: HashSet<u32>,
    pub(super) struct_map: HashMap<String, u32>,
    pub(super) structs: Vec<StructLayout>,
    pub(super) enum_map: HashMap<String, u32>,
    pub(super) enums: Vec<EnumLayout>,
    pub(super) generic_structs: HashMap<String, StructDecl>,
    pub(super) generic_enums: HashMap<String, EnumDecl>,
    pub(super) generic_funcs: HashMap<String, FuncDecl>,
    pub(super) mono_struct_cache: HashMap<(String, Vec<Type>), u32>,
    pub(super) mono_enum_cache: HashMap<(String, Vec<Type>), u32>,
    pub(super) mono_func_cache: HashMap<(String, Vec<Type>), (u32, FuncSig)>,
    /// `__rt_eq_*` ya generadas, por tipo comparado.
    pub(super) eq_func_cache: HashMap<Type, u32>,
    pub(super) type_env: HashMap<String, Type>,
    /// Genéricos que se están generando ahora, del más externo al más interno.
    pub(super) generic_stack: Vec<String>,
    pub(super) generic_overflow: bool,
    pub(super) func_sigs: HashMap<String, FuncSig>,
    pub(super) globals_map: HashMap<String, GlobalInfo>,
    /// Lista estática de `app_slot<T>()` para cada `T`.
    pub(super) type_slots: HashMap<Type, u32>,
    pub(super) imports: Vec<TypedImport>,
    pub(super) globals: Vec<TypedGlobal>,
    pub(super) exports: Vec<TypedExport>,
    pub(super) extra_funcs: Vec<TypedFunc>,
    pub(super) extra_base_idx: u32,
    pub(super) fn_table: Vec<u32>,
    pub(super) wrapped_fn_cache: HashMap<u32, u32>,
    pub(super) string_pool: StringPool,
    pub(super) messages: Vec<String>,
    pub(super) restricted: Vec<RestrictedUse>,
    pub(super) diags: &'a mut Diagnostics,
}

/// Archivo ficticio de las funciones de `Checker::builtin`.
pub(super) const BUILTIN_FILE: u32 = u32::MAX;

/// `"${n}"` con `n: i64`. Parte el número en trozos que caben en un `int`.
pub(super) const I64_TO_STR: &str = r#"fn __rt_i64_to_str(n: i64) -> str {
    let high = n / 1000000000
    if high == 0 {
        int_to_str(n as int)
    } else {
        let rest = (n % 1000000000) as int
        let low = int_to_str(if rest < 0 { 0 - rest } else { rest })
        "${high}" + str_slice("000000000", str_len(low), 9) + low
    }
}"#;

/// Une todos los textos con una sola reserva de memoria. Con `+` cada paso copia lo anterior.
pub(super) const STR_CONCAT: &str = r#"fn __rt_str_concat(parts: [str]) -> str {
    let mut n = 0
    for p in parts { n = n + str_len(p) }
    let out = __rt_str_new(n)
    let mut at = 0
    for p in parts {
        __rt_str_put(out, at, p)
        at = at + str_len(p)
    }
    out
}"#;

/// Orden de dos textos por sus bytes, que en UTF-8 es el de sus caracteres.
pub(super) const STR_CMP: &str = r#"fn __rt_str_cmp(a: str, b: str) -> int {
    let mut i = 0
    while i < str_len(a) and i < str_len(b) {
        let d = str_byte(a, i) - str_byte(b, i)
        if d != 0 { return d }
        i = i + 1
    }
    str_len(a) - str_len(b)
}"#;

/// Junta las cifras en un entero y aplica al final la potencia de diez: con hasta 15 cifras
/// y exponentes normales el resultado es el `float` más cercano.
pub(super) const STR_TO_FLOAT: &str = r#"fn __rt_str_to_float(s: str) -> Option<float> {
    let n = str_len(s)
    let first = if n > 0 { str_byte(s, 0) } else { 0 }
    let mut i = if first == 45 or first == 43 { 1 } else { 0 }
    let mut digits: i64 = 0
    let mut exp = 0
    let mut seen = false
    let mut dot = false
    while i < n {
        let b = str_byte(s, i)
        if b >= 48 and b <= 57 {
            seen = true
            if digits < 100000000000000000 {
                digits = digits * 10 + ((b - 48) as i64)
                if dot { exp = exp - 1 }
            } else if not dot {
                exp = exp + 1
            }
        } else if b == 46 and not dot {
            dot = true
        } else if seen and (b == 101 or b == 69) {
            break
        } else {
            return None
        }
        i = i + 1
    }
    if not seen { return None }
    if i < n {
        i = i + 1
        let sign = if i < n { str_byte(s, i) } else { 0 }
        if sign == 45 or sign == 43 { i = i + 1 }
        if i >= n { return None }
        let mut e = 0
        while i < n {
            let b = str_byte(s, i)
            if b < 48 or b > 57 { return None }
            if e < 100000 { e = e * 10 + b - 48 }
            i = i + 1
        }
        exp = if sign == 45 { exp - e } else { exp + e }
    }
    let mut x = digits as float
    let down = exp < 0
    let mut left = if down { -exp } else { exp }
    if digits == 0 { left = 0 }
    if left > 400 { left = 400 }
    // Por tramos, para no salirse del rango antes de tiempo. 1e22 es la mayor potencia exacta.
    while left > 0 {
        let mut p = 1.0
        if left >= 256 {
            p = 1e256
            left = left - 256
        } else if left >= 128 {
            p = 1e128
            left = left - 128
        } else if left >= 64 {
            p = 1e64
            left = left - 64
        } else {
            let mut k = if left > 22 { 22 } else { left }
            left = left - k
            while k > 0 {
                p = p * 10.0
                k = k - 1
            }
        }
        x = if down { x / p } else { x * p }
    }
    Some(if first == 45 { -x } else { x })
}"#;

impl<'a> Checker<'a> {
    /// Posición de un texto de `assert` o `panic` en `messages`.
    pub(super) fn message(&mut self, text: &str) -> u32 {
        let at = self.messages.iter().position(|m| m == text).unwrap_or_else(|| {
            self.messages.push(text.to_string());
            self.messages.len() - 1
        });
        at as u32
    }

    pub(super) fn add_export(&mut self, alias: &str, kind: ExportKind, span: Span) {
        // El módulo siempre exporta su memoria con ese nombre.
        if alias == "memory" {
            self.diags.error_with_hint(
                crate::i18n::tr("no se puede exportar con el nombre 'memory': lo usa la memoria del módulo", "cannot export with the name 'memory': it is used by the module's memory"),
                span,
                crate::i18n::tr("elige otro nombre con 'export nombre as \"otro\"'", "choose another name with 'export name as \"other\"'"),
            );
        } else if alias.starts_with("__rt_") && !alias.starts_with("__rt_test_") {
            // Los backends añaden exportaciones como `__rt_invoke_void`. Las `__rt_test_` son
            // los bloques `test`, que llegan aquí como funciones.
            self.diags.error(
                crate::trf!("no se puede exportar con el nombre '{}': '__rt_' está reservado", "cannot export with the name '{}': '__rt_' is reserved", alias),
                span,
            );
        } else if self.exports.iter().any(|e| e.alias == alias) {
            self.diags
                .error(crate::trf!("ya hay una exportación llamada '{}'", "there is already an export named '{}'", alias), span);
        }
        self.exports.push(TypedExport {
            alias: alias.to_string(),
            kind,
        });
    }

    /// Función auxiliar escrita en RT+, que se añade al módulo la primera vez que se usa.
    pub(super) fn builtin(&mut self, src: &str) -> FuncSig {
        let mut toks = crate::lexer::tokenize_with_file(src, BUILTIN_FILE, self.diags);
        for t in &mut toks {
            // Sin línea: no tiene sitio en los archivos del programa ni en el source map.
            t.span.line = 0;
        }
        let mut program = crate::parser::parse(&toks, self.diags);
        let Some(TopLevel::Func(decl)) = program.items.pop() else {
            unreachable!("el código auxiliar es una función");
        };
        let name = decl.name.clone();
        self.generic_funcs.entry(name.clone()).or_insert(decl);
        self.instantiate_func(&name, Vec::new(), Span::dummy())
            .expect("la función auxiliar es correcta")
    }

    /// Un `struct N { next: N }` compila pero no se puede construir ningún valor.
    pub(super) fn reject_infinite_types(&mut self, struct_spans: &[(u32, Span)], enum_spans: &[(u32, Span)]) {
        let mut open: HashSet<Type> = (0..self.structs.len() as u32)
            .map(Type::Struct)
            .chain((0..self.enums.len() as u32).map(Type::Enum))
            .collect();
        // Va quitando los tipos que sí se pueden construir hasta que no cambie nada.
        loop {
            let done: Vec<Type> = open.iter().filter(|t| self.is_buildable(t, &open)).cloned().collect();
            if done.is_empty() {
                break;
            }
            for t in done {
                open.remove(&t);
            }
        }
        let generic = |cache: &HashMap<(String, Vec<Type>), u32>, name: &dyn Fn(&str) -> Option<Span>| {
            cache
                .iter()
                .filter_map(|((n, _), id)| Some((*id, name(n)?)))
                .collect::<Vec<_>>()
        };
        let gs = generic(&self.mono_struct_cache, &|n| self.generic_structs.get(n).map(|d| d.span));
        let ge = generic(&self.mono_enum_cache, &|n| self.generic_enums.get(n).map(|d| d.span));
        let mut found: Vec<(Type, Span)> = (struct_spans.iter().chain(&gs))
            .map(|(id, sp)| (Type::Struct(*id), *sp))
            .chain(enum_spans.iter().chain(&ge).map(|(id, sp)| (Type::Enum(*id), *sp)))
            .filter(|(t, _)| open.contains(t))
            .collect();
        found.sort_by_key(|(_, sp)| (sp.file_id, sp.start));
        // Los que solo contienen a otro así no tienen la culpa.
        let culprit = found.iter().find(|(t, _)| {
            let mut seen = Vec::new();
            self.parts(t).iter().any(|p| self.leads_to(p, t, &open, &mut seen))
        });
        if let Some((ty, span)) = culprit {
            let name = self.type_label(ty);
            self.diags.error_with_hint(
                crate::trf!("no se puede construir ningún valor de '{}': siempre contiene otro '{}'", "no value of '{}' can ever be built: it always contains another '{}'", name, name),
                *span,
                crate::trf!("usa 'Option<{}>' o '[{}]' en el campo que lo repite", "use 'Option<{}>' or '[{}]' in the field that repeats it", name, name),
            );
        }
    }

    /// Tipos que contiene directamente un valor de `ty`.
    pub(super) fn parts(&self, ty: &Type) -> Vec<Type> {
        match ty {
            Type::Struct(id) => self.structs[*id as usize].fields.iter().map(|f| f.1.clone()).collect(),
            Type::Enum(id) => (self.enums[*id as usize].variants.iter())
                .flat_map(|v| v.fields.iter().map(|f| f.0.clone()))
                .collect(),
            Type::Tuple(elems) => elems.clone(),
            Type::Result(ok, err) => vec![(**ok).clone(), (**err).clone()],
            _ => Vec::new(),
        }
    }

    pub(super) fn is_buildable(&self, ty: &Type, open: &HashSet<Type>) -> bool {
        let ready = |t: &Type| match t {
            Type::Struct(_) | Type::Enum(_) => !open.contains(t),
            _ => self.is_buildable(t, open),
        };
        match ty {
            Type::Enum(id) => {
                let variants = &self.enums[*id as usize].variants;
                variants.is_empty() || variants.iter().any(|v| v.fields.iter().all(|f| ready(&f.0)))
            }
            Type::Result(ok, err) => ready(ok) || ready(err),
            _ => self.parts(ty).iter().all(ready),
        }
    }

    pub(super) fn leads_to(&self, from: &Type, to: &Type, open: &HashSet<Type>, seen: &mut Vec<Type>) -> bool {
        if from == to {
            return true;
        }
        if self.is_buildable(from, open) && !open.contains(from) || seen.contains(from) {
            return false;
        }
        seen.push(from.clone());
        self.parts(from).iter().any(|p| self.leads_to(p, to, open, seen))
    }

    /// Los alias de `import` solo existen en el archivo que los declara.
    pub(super) fn is_module_alias(&self, name: &str, span: Span) -> bool {
        self.module_aliases
            .get(&span.file_id)
            .is_some_and(|m| m.contains_key(name))
    }

    /// Nombre real de `alias.nombre`. Con `None` ya se informó del motivo.
    pub(super) fn resolve_qualified_name(&mut self, name: &str, span: Span) -> Option<String> {
        let Some((alias, member)) = name.split_once('.') else {
            return Some(name.to_string());
        };
        let Some(syms) = self.module_aliases.get(&span.file_id).and_then(|m| m.get(alias)) else {
            return Some(name.to_string());
        };
        match syms.get(member) {
            Some((true, mangled)) => Some(mangled.clone()),
            Some((false, _)) => {
                let hint = if hints::is_internal(member) {
                    crate::i18n::tr("es una pieza interna de `std`: `rtplus guide` muestra lo que puedes usar", "it is an internal part of `std`: `rtplus guide` shows what you can use").to_string()
                } else {
                    crate::trf!("añade 'pub' delante de la definición de '{}' para exportarlo", "add 'pub' before the definition of '{}' to export it", member)
                };
                self.diags.error_with_hint(
                    crate::trf!("el símbolo '{}' en el módulo '{}' es privado", "symbol '{}' in module '{}' is private", member, alias),
                    span,
                    hint,
                );
                None
            }
            None => {
                self.diags.error(
                    crate::trf!("el módulo '{}' no contiene '{}'", "module '{}' does not contain '{}'", alias, member),
                    span,
                );
                None
            }
        }
    }

    pub(super) fn build_struct_layout(&mut self, name: &str, label: &str, field_defs: &[FieldDef]) -> StructLayout {
        let mut offset = 0u32;
        let mut fields = Vec::with_capacity(field_defs.len());
        for f in field_defs {
            let ty = self.resolve_type(&f.ty, f.span);
            let align = if ty.is_64bit() { 8 } else { 4 };
            offset = (offset + align - 1) & !(align - 1);
            fields.push((f.name.clone(), ty.clone(), offset));
            offset += ty.byte_size().max(4);
        }
        let size = ((offset.max(8)) + 7) & !7;
        StructLayout {
            name: name.to_string(),
            label: label.to_string(),
            fields,
            size,
        }
    }

    pub(super) fn build_enum_layout(&mut self, name: &str, label: &str, var_defs: &[VariantDef]) -> EnumLayout {
        let mut variants = Vec::with_capacity(var_defs.len());
        for (tag, v) in var_defs.iter().enumerate() {
            let mut offset = 8u32;
            let mut fields = Vec::with_capacity(v.fields.len());
            for fty in &v.fields {
                let ty = self.resolve_type(fty, v.span);
                let align = if ty.is_64bit() { 8 } else { 4 };
                offset = (offset + align - 1) & !(align - 1);
                fields.push((ty.clone(), offset));
                offset += ty.byte_size().max(4);
            }
            let size = ((offset.max(8)) + 7) & !7;
            variants.push(VariantLayout {
                name: v.name.clone(),
                tag: tag as u32,
                fields,
                size,
            });
        }
        EnumLayout {
            name: name.to_string(),
            label: label.to_string(),
            variants,
        }
    }

    /// Anota que empieza a generarse un genérico. Si se llega a él una y otra vez desde sí
    /// mismo con tipos cada vez mayores no acabaría nunca: se informa y se deja de generar.
    pub(super) fn enter_generic(&mut self, name: &str, span: Span) -> bool {
        const MAX_NESTED: usize = 16;
        const MAX_TOTAL_GENERIC_DEPTH: usize = 64;
        if self.generic_overflow {
            return false;
        }
        if self.generic_stack.len() >= MAX_TOTAL_GENERIC_DEPTH
            || self.generic_stack.iter().filter(|n| *n == name).count() >= MAX_NESTED
        {
            self.generic_overflow = true;
            self.diags.error_with_hint(
                crate::trf!("'{}' se usa a sí mismo con un tipo cada vez mayor", "'{}' uses itself with an ever-growing type", source_name(name)),
                span,
                crate::i18n::tr("un genérico recursivo debe volver a usarse con los mismos tipos", "a recursive generic must be used again with the same types").to_string(),
            );
            return false;
        }
        self.generic_stack.push(name.to_string());
        true
    }

    /// Tipos con los que se creó `actual`, si es una versión concreta del genérico `name`.
    pub(super) fn generic_args(&self, name: &str, actual: &Type, span: Span) -> Option<Vec<Type>> {
        let (cache, id) = match actual {
            Type::Struct(id) => (&self.mono_struct_cache, id),
            Type::Enum(id) => (&self.mono_enum_cache, id),
            _ => return None,
        };
        // `alias.Tipo` se busca sin avisar de errores: de eso se encarga `resolve_type`.
        let full = name
            .split_once('.')
            .and_then(|(alias, member)| {
                self.module_aliases.get(&span.file_id)?.get(alias)?.get(member)
            })
            .map_or(name, |(_, full)| full);
        cache
            .iter()
            .find(|((n, _), i)| *i == id && n == full)
            .map(|((_, args), _)| args.clone())
    }

    /// Deduce parámetros de tipo comparando `pat`, escrito en `span`, con el tipo real.
    pub(super) fn unify_type_pattern(
        &self,
        pat: &TypeName,
        actual: &Type,
        span: Span,
        type_params: &[String],
        bindings: &mut HashMap<String, Type>,
    ) {
        if *actual == Type::Unknown {
            for tp in type_params {
                if mentions_unbound(pat, std::slice::from_ref(tp), bindings) {
                    bindings.insert(tp.clone(), Type::Unknown);
                }
            }
            return;
        }
        match pat {
            TypeName::Named(n) if type_params.contains(n) => {
                bindings.entry(n.clone()).or_insert_with(|| actual.clone());
            }
            TypeName::List(inner_p) => {
                if let Type::List(inner_a) = actual {
                    self.unify_type_pattern(inner_p, inner_a, span, type_params, bindings);
                }
            }
            TypeName::Option(inner_p) => {
                if let Type::Option(inner_a) = actual {
                    self.unify_type_pattern(inner_p, inner_a, span, type_params, bindings);
                }
            }
            TypeName::Result(ok_p, err_p) => {
                if let Type::Result(ok_a, err_a) = actual {
                    self.unify_type_pattern(ok_p, ok_a, span, type_params, bindings);
                    self.unify_type_pattern(err_p, err_a, span, type_params, bindings);
                }
            }
            TypeName::Tuple(ps) => {
                if let Type::Tuple(acs) = actual {
                    for (p, a) in ps.iter().zip(acs) {
                        self.unify_type_pattern(p, a, span, type_params, bindings);
                    }
                }
            }
            TypeName::Fn { params, ret } => {
                if let Type::Fn {
                    params: ap,
                    ret: ar,
                } = actual
                {
                    for (p, a) in params.iter().zip(ap) {
                        self.unify_type_pattern(p, a, span, type_params, bindings);
                    }
                    self.unify_type_pattern(ret, ar, span, type_params, bindings);
                }
            }
            TypeName::Generic(name, ps) => {
                if let Some(args) = self.generic_args(name, actual, span) {
                    for (p, a) in ps.iter().zip(&args) {
                        self.unify_type_pattern(p, a, span, type_params, bindings);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn instantiate_struct(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<u32> {
        let name = name.to_string();
        let key = (name.clone(), args.clone());
        if let Some(&id) = self.mono_struct_cache.get(&key) {
            return Some(id);
        }
        let Some(decl) = self.generic_structs.get(&name).cloned() else {
            self.diags
                .error(crate::trf!("struct genérico desconocido '{}'", "unknown generic struct '{}'", name), span);
            return None;
        };
        if decl.type_params.len() != args.len() {
            self.diags.error(
                crate::trf!(
                    "'{}' espera {} parámetro(s) de tipo, se recibieron {}",
                    "'{}' expects {} type parameter(s), got {}",
                    source_name(&name),
                    decl.type_params.len(),
                    args.len()
                ),
                span,
            );
            return None;
        }
        if !self.enter_generic(&name, span) {
            return None;
        }
        let id = self.structs.len() as u32;
        if self.std_files.contains(&decl.span.file_id) {
            self.std_structs.insert(id);
        }
        let mangled = format!("{}__{}", name, mangle_types(&args));
        let label = self.generic_label(&name, &args);
        self.mono_struct_cache.insert(key, id);
        self.structs.push(StructLayout {
            name: mangled.clone(),
            label: label.clone(),
            fields: Vec::new(),
            size: 8,
        });
        let saved_env = std::mem::take(&mut self.type_env);
        for (tp, concrete) in decl.type_params.iter().zip(&args) {
            self.type_env.insert(tp.clone(), concrete.clone());
        }
        let layout = self.build_struct_layout(&mangled, &label, &decl.fields);
        self.type_env = saved_env;
        self.generic_stack.pop();
        self.structs[id as usize] = layout;
        Some(id)
    }

    pub(super) fn instantiate_enum(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<u32> {
        let name = name.to_string();
        let key = (name.clone(), args.clone());
        if let Some(&id) = self.mono_enum_cache.get(&key) {
            return Some(id);
        }
        let Some(decl) = self.generic_enums.get(&name).cloned() else {
            self.diags
                .error(crate::trf!("enum genérico desconocido '{}'", "unknown generic enum '{}'", name), span);
            return None;
        };
        if decl.type_params.len() != args.len() {
            self.diags.error(
                crate::trf!(
                    "'{}' espera {} parámetro(s) de tipo, se recibieron {}",
                    "'{}' expects {} type parameter(s), got {}",
                    source_name(&name),
                    decl.type_params.len(),
                    args.len()
                ),
                span,
            );
            return None;
        }
        if !self.enter_generic(&name, span) {
            return None;
        }
        let id = self.enums.len() as u32;
        let mangled = format!("{}__{}", name, mangle_types(&args));
        let label = self.generic_label(&name, &args);
        self.mono_enum_cache.insert(key, id);
        self.enums.push(EnumLayout {
            name: mangled.clone(),
            label: label.clone(),
            variants: Vec::new(),
        });
        let saved_env = std::mem::take(&mut self.type_env);
        for (tp, concrete) in decl.type_params.iter().zip(&args) {
            self.type_env.insert(tp.clone(), concrete.clone());
        }
        let layout = self.build_enum_layout(&mangled, &label, &decl.variants);
        self.type_env = saved_env;
        self.generic_stack.pop();
        self.enums[id as usize] = layout;
        Some(id)
    }

    /// La función de `std/part` que sustituye a `app_run_fx`, si el programa carga ese módulo.
    pub(super) fn run_with_parts(&self) -> Option<&str> {
        let std = |f: &&FuncDecl| self.std_files.contains(&f.span.file_id);
        self.generic_funcs.values().filter(std).map(|f| f.name.as_str()).find(|n| source_name(n) == "app_run_parts")
    }

    pub(super) fn instantiate_func(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<FuncSig> {
        let key = (name.to_string(), args.clone());
        if let Some((_, sig)) = self.mono_func_cache.get(&key) {
            return Some(sig.clone());
        }
        let decl = self.generic_funcs.get(name)?.clone();
        if decl.type_params.len() != args.len() {
            self.diags.error(
                crate::trf!(
                    "la función '{}' espera {} argumento(s) de tipo, se recibieron {}",
                    "function '{}' expects {} type argument(s), got {}",
                    source_name(name),
                    decl.type_params.len(),
                    args.len()
                ),
                span,
            );
            return None;
        }
        if !self.enter_generic(name, span) {
            return None;
        }

        let saved_env = std::mem::take(&mut self.type_env);
        for (tp, concrete) in decl.type_params.iter().zip(&args) {
            self.type_env.insert(tp.clone(), concrete.clone());
        }
        let params: Vec<Type> = decl
            .params
            .iter()
            .map(|p| self.resolve_type(&p.ty, p.span))
            .collect();
        let ret = self.resolve_type(&decl.ret, decl.span);
        let func_idx = self.extra_base_idx + self.extra_funcs.len() as u32;
        let sig = FuncSig {
            func_idx,
            params: params.clone(),
            ret: ret.clone(),
        };
        let slot = self.extra_funcs.len();
        let mangled = if args.is_empty() {
            name.to_string()
        } else {
            format!("{}__{}", name, mangle_types(&args))
        };
        self.mono_func_cache.insert(key, (func_idx, sig.clone()));
        self.extra_funcs.push(TypedFunc {
            name: mangled.clone(),
            label: source_name(&decl.name).to_string(),
            span: decl.span,
            param_names: Vec::new(),
            params: params.clone(),
            local_names: Vec::new(),
            locals: Vec::new(),
            ret: ret.clone(),
            body: TypedBlock {
                stmts: Vec::new(),
                tail: None,
                ty: ret,
            },
            is_closure_fn: false,
            closure_env_types: Vec::new(),
        });

        let mut concrete_decl = decl;
        concrete_decl.name = mangled;
        let checked = self.check_func(&concrete_decl);
        self.extra_funcs[slot] = checked;
        self.type_env = saved_env;
        self.generic_stack.pop();
        Some(sig)
    }

    pub(super) fn resolve_type(&mut self, ty: &TypeName, span: Span) -> Type {
        match ty {
            TypeName::I32 => Type::I32,
            TypeName::I64 => Type::I64,
            TypeName::F32 => Type::F32,
            TypeName::F64 => Type::F64,
            TypeName::Bool => Type::Bool,
            TypeName::Str => Type::Str,
            TypeName::Void => Type::Void,
            // `check_lambda` lo sustituye por el tipo deducido.
            TypeName::Infer => Type::Unknown,
            TypeName::Named(raw_name) => {
                if let Some(bound) = self.type_env.get(raw_name) {
                    return bound.clone();
                }
                let Some(name) = self.resolve_qualified_name(raw_name, span) else {
                    return Type::Unknown;
                };
                if let Some(&id) = self.struct_map.get(&name) {
                    Type::Struct(id)
                } else if let Some(&id) = self.enum_map.get(&name) {
                    Type::Enum(id)
                } else {
                    let hint = hints::unknown_type(raw_name, self.type_names());
                    self.error_unknown(crate::i18n::tr("tipo desconocido", "unknown type"), raw_name, span, hint);
                    Type::Unknown
                }
            }
            TypeName::Generic(name, args) => {
                let resolved_args: Vec<Type> =
                    args.iter().map(|a| self.resolve_type(a, span)).collect();
                let Some(qname) = self.resolve_qualified_name(name, span) else {
                    return Type::Unknown;
                };
                if self.generic_structs.contains_key(&qname) {
                    self.instantiate_struct(&qname, resolved_args, span).map_or(Type::Unknown, Type::Struct)
                } else if self.generic_enums.contains_key(&qname) {
                    self.instantiate_enum(&qname, resolved_args, span).map_or(Type::Unknown, Type::Enum)
                } else {
                    let hint = hints::unknown_type(name, self.type_names());
                    self.error_unknown(crate::i18n::tr("tipo genérico desconocido", "unknown generic type"), name, span, hint);
                    Type::Unknown
                }
            }
            TypeName::List(inner) => Type::List(Box::new(self.resolve_type(inner, span))),
            TypeName::Option(inner) => Type::Option(Box::new(self.resolve_type(inner, span))),
            TypeName::Result(ok, err) => Type::Result(
                Box::new(self.resolve_type(ok, span)),
                Box::new(self.resolve_type(err, span)),
            ),
            TypeName::Tuple(elems) => {
                Type::Tuple(elems.iter().map(|e| self.resolve_type(e, span)).collect())
            }
            TypeName::Fn { params, ret } => Type::Fn {
                params: params.iter().map(|p| self.resolve_type(p, span)).collect(),
                ret: Box::new(self.resolve_type(ret, span)),
            },
        }
    }

    pub(super) fn eval_global_init(&mut self, g: &GlobalDecl, ty: &Type) -> ConstValue {
        match (&g.init.kind, ty) {
            (ExprKind::EnumLit { enum_name, variant, args, .. }, Type::Option(_))
                if enum_name == "Option" && variant == "None" && args.is_empty() =>
            {
                return ConstValue::I32(self.string_pool.intern_none_sentinel() as i32);
            }
            (ExprKind::ListLit(elems), Type::List(_)) if elems.is_empty() => {
                return ConstValue::I32(self.string_pool.alloc_empty_list() as i32);
            }
            _ => {}
        }
        let errors = self.diags.items().len();
        let mut fctx = FuncChecker {
            checker: self,
            ret_type: Type::Void,
            scopes: vec![HashMap::new()],
            locals: Vec::new(),
            local_names: Vec::new(),
            param_count: 0,
            loop_depth: 0,
            infer_ret: false,
        };
        let init = fctx.check_expr(&g.init, Some(ty));
        let value = if self.diags.items().len() > errors {
            None
        } else if !types_compatible(ty, &init.ty) {
            self.diags.error(
                crate::trf!(
                    "incompatibilidad de tipos en la global '{}': se esperaba '{}', se encontró '{}'",
                    "type mismatch in global '{}': expected '{}', found '{}'",
                    source_name(&g.name),
                    self.type_label(ty),
                    self.type_label(&init.ty)
                ),
                g.init.span,
            );
            None
        } else {
            let value = self.eval_const(&init);
            if let Err((message, span)) = &value {
                self.diags.error(
                    crate::trf!("inicializador global inválido para '{}': {}", "invalid initializer for global '{}': {}", self.type_label(ty), message),
                    *span,
                );
            }
            value.ok()
        };
        match value {
            Some(Const::Num(v)) => v,
            Some(Const::Str(s)) => ConstValue::I32(self.string_pool.intern(&s) as i32),
            None => match ty {
                Type::I64 => ConstValue::I64(0),
                Type::F32 => ConstValue::F32(0.0),
                Type::F64 => ConstValue::F64(0.0),
                _ => ConstValue::I32(0),
            },
        }
    }

    /// Calcula una expresión hecha de literales, operadores y constantes ya declaradas.
    pub(super) fn eval_const(&self, e: &TypedExpr) -> Result<Const, (String, Span)> {
        use ConstValue::{F32, F64, I32, I64};
        let fail = |message: &str| Err((message.to_string(), e.span));
        let num = |v: ConstValue| Ok(Const::Num(v));
        let whole = |v: Option<ConstValue>| match v {
            Some(v) => num(v),
            None => fail(crate::i18n::tr("el resultado se sale del rango", "the result is out of range")),
        };
        let flag = |b: bool| Ok(Const::Num(I32(i32::from(b))));
        match &e.kind {
            TypedExprKind::I32Const(_) if !matches!(e.ty, Type::I32 | Type::Bool) => {
                fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required"))
            }
            TypedExprKind::I32Const(v) => num(I32(*v)),
            TypedExprKind::I64Const(v) => num(I64(*v)),
            TypedExprKind::F32Const(v) => num(F32(*v)),
            TypedExprKind::F64Const(v) => num(F64(*v)),
            TypedExprKind::StrPtr(ptr) => Ok(Const::Str(self.string_pool.read(*ptr))),
            TypedExprKind::GlobalGet(idx) => match self.globals.get(*idx as usize) {
                None => fail(crate::i18n::tr("usa una constante que se declara más abajo", "it uses a constant declared further down")),
                Some(g) if g.mutable => fail(crate::i18n::tr("usa una variable 'mut', que no es constante", "it uses a 'mut' variable, which is not constant")),
                Some(g) => match (&g.init, &g.ty) {
                    (I32(ptr), Type::Str) => Ok(Const::Str(self.string_pool.read(*ptr as u32))),
                    (v, t) if t.is_numeric() || *t == Type::Bool => num(*v),
                    _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
                },
            },
            TypedExprKind::Unary { op, expr } => match (op, self.eval_const(expr)?) {
                (UnaryOp::Neg, Const::Num(I32(v))) => whole(v.checked_neg().map(I32)),
                (UnaryOp::Neg, Const::Num(I64(v))) => whole(v.checked_neg().map(I64)),
                (UnaryOp::Neg, Const::Num(F32(v))) => num(F32(-v)),
                (UnaryOp::Neg, Const::Num(F64(v))) => num(F64(-v)),
                (UnaryOp::Not, Const::Num(I32(v))) => flag(v == 0),
                _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
            },
            TypedExprKind::Cast { expr, to, .. } => {
                let Const::Num(v) = self.eval_const(expr)? else {
                    return fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required"));
                };
                // De decimal a entero se trunca. Como en ejecución, no puede salirse del rango.
                let (int, float) = match v {
                    I32(v) => (Some(i64::from(v)), f64::from(v)),
                    I64(v) => (Some(v), v as f64),
                    F32(v) => (None, f64::from(v)),
                    F64(v) => (None, v),
                };
                let whole = float.trunc();
                match (to, int) {
                    (Type::I32, Some(v)) if i32::try_from(v).is_ok() => num(I32(v as i32)),
                    (Type::Bool, Some(v)) => flag(v != 0),
                    (Type::I64, Some(v)) => num(I64(v)),
                    (Type::I32, None) if (-2147483648.0..2147483648.0).contains(&whole) => {
                        num(I32(whole as i32))
                    }
                    (Type::I64, None) if (-9223372036854775808.0..9223372036854775808.0).contains(&whole) => {
                        num(I64(whole as i64))
                    }
                    (Type::F32, Some(v)) => num(F32(v as f32)),
                    (Type::F32, None) => num(F32(float as f32)),
                    (Type::F64, _) => num(F64(float)),
                    _ => fail(crate::i18n::tr("la conversión se sale del rango", "the conversion is out of range")),
                }
            }
            TypedExprKind::StrConcat { lhs, rhs } => match (self.eval_const(lhs)?, self.eval_const(rhs)?) {
                (Const::Str(a), Const::Str(b)) => Ok(Const::Str(a + &b)),
                _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
            },
            TypedExprKind::StrEq { lhs, rhs, negate } => {
                match (self.eval_const(lhs)?, self.eval_const(rhs)?) {
                    (Const::Str(a), Const::Str(b)) => flag((a == b) != *negate),
                    _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
                }
            }
            TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::IntToStr, args } => {
                match self.eval_const(&args[0])? {
                    Const::Num(I32(v)) => Ok(Const::Str(v.to_string())),
                    _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
                }
            }
            TypedExprKind::Binary { op, lhs, rhs, .. } => {
                let (Const::Num(a), Const::Num(b)) = (self.eval_const(lhs)?, self.eval_const(rhs)?) else {
                    return fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required"));
                };
                match (a, b) {
                    (I32(_), I32(0)) | (I64(_), I64(0)) if matches!(op, BinaryOp::Div | BinaryOp::Mod) => {
                        fail(crate::i18n::tr("división entre cero", "division by zero"))
                    }
                    (I32(i32::MIN), I32(-1)) | (I64(i64::MIN), I64(-1)) if *op == BinaryOp::Div => {
                        fail(crate::i18n::tr("el resultado se sale del rango", "the result is out of range"))
                    }
                    (I32(a), I32(b)) => num(match op {
                        BinaryOp::Add => return whole(a.checked_add(b).map(I32)),
                        BinaryOp::Sub => return whole(a.checked_sub(b).map(I32)),
                        BinaryOp::Mul => return whole(a.checked_mul(b).map(I32)),
                        BinaryOp::Div => I32(a.wrapping_div(b)),
                        BinaryOp::Mod => I32(a.wrapping_rem(b)),
                        BinaryOp::BitAnd | BinaryOp::And => I32(a & b),
                        BinaryOp::BitOr | BinaryOp::Or => I32(a | b),
                        BinaryOp::BitXor => I32(a ^ b),
                        BinaryOp::Shl => I32(a.wrapping_shl(b as u32)),
                        BinaryOp::Shr => I32(a.wrapping_shr(b as u32)),
                        _ => return flag(ordered(*op, a.partial_cmp(&b))),
                    }),
                    (I64(a), I64(b)) => num(match op {
                        BinaryOp::Add => return whole(a.checked_add(b).map(I64)),
                        BinaryOp::Sub => return whole(a.checked_sub(b).map(I64)),
                        BinaryOp::Mul => return whole(a.checked_mul(b).map(I64)),
                        BinaryOp::Div => I64(a.wrapping_div(b)),
                        BinaryOp::Mod => I64(a.wrapping_rem(b)),
                        BinaryOp::BitAnd => I64(a & b),
                        BinaryOp::BitOr => I64(a | b),
                        BinaryOp::BitXor => I64(a ^ b),
                        BinaryOp::Shl => I64(a.wrapping_shl(b as u32)),
                        BinaryOp::Shr => I64(a.wrapping_shr(b as u32)),
                        _ => return flag(ordered(*op, a.partial_cmp(&b))),
                    }),
                    (F32(a), F32(b)) => num(match op {
                        BinaryOp::Add => F32(a + b),
                        BinaryOp::Sub => F32(a - b),
                        BinaryOp::Mul => F32(a * b),
                        BinaryOp::Div => F32(a / b),
                        _ => return flag(ordered(*op, a.partial_cmp(&b))),
                    }),
                    (F64(a), F64(b)) => num(match op {
                        BinaryOp::Add => F64(a + b),
                        BinaryOp::Sub => F64(a - b),
                        BinaryOp::Mul => F64(a * b),
                        BinaryOp::Div => F64(a / b),
                        _ => return flag(ordered(*op, a.partial_cmp(&b))),
                    }),
                    _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
                }
            }
            _ => fail(crate::i18n::tr("se requiere una expresión constante", "a constant expression is required")),
        }
    }

    pub(super) fn check_func(&mut self, f: &FuncDecl) -> TypedFunc {
        let ret_type = self.resolve_type(&f.ret, f.span);
        let mut params = Vec::with_capacity(f.params.len());
        let mut param_names = Vec::with_capacity(f.params.len());
        let mut scope0 = HashMap::new();
        for (i, p) in f.params.iter().enumerate() {
            let ty = self.resolve_type(&p.ty, p.span);
            if ty == Type::Void {
                self.diags
                    .error(crate::i18n::tr("un parámetro no puede tener tipo 'void'", "a parameter cannot have type 'void'"), p.span);
            }
            scope0.insert(
                p.name.clone(),
                LocalBinding {
                    idx: i as u32,
                    mutable: false,
                    captured: false,
                    ty: ty.clone(),
                },
            );
            params.push(ty);
            param_names.push(p.name.clone());
        }

        let mut fctx = FuncChecker {
            checker: self,
            ret_type: ret_type.clone(),
            scopes: vec![scope0],
            locals: Vec::new(),
            local_names: Vec::new(),
            param_count: f.params.len() as u32,
            loop_depth: 0,
            infer_ret: false,
        };

        let body =
            fctx.check_block_with_expected(&f.body, (ret_type != Type::Void).then_some(&ret_type));
        if ret_type == Type::Void {
            fctx.warn_lost_tail(&body, &f.body);
        }
        if ret_type != Type::Void && !types_compatible(&ret_type, &body.ty) {
            let hint = if body.ty == Type::Void && !f.body.stmts.is_empty() {
                Some(crate::i18n::tr("la última expresión sin `;` es el valor de retorno, o usa `return`", "the last expression without `;` is the return value, or use `return`").into())
            } else {
                fctx.checker.conversion_hint(&ret_type, &body.ty)
            };
            fctx.checker.error_maybe_hint(
                crate::trf!(
                    "el cuerpo de la función '{}' devuelve '{}', pero se esperaba '{}'",
                    "the body of function '{}' returns '{}', but '{}' was expected",
                    source_name(&f.name),
                    fctx.checker.type_label(&body.ty),
                    fctx.checker.type_label(&ret_type)
                ),
                f.body.span,
                hint,
            );
        }

        TypedFunc {
            name: f.name.clone(),
            label: source_name(&f.name).to_string(),
            span: f.span,
            param_names,
            params,
            local_names: fctx.local_names,
            locals: fctx.locals,
            ret: ret_type,
            body,
            is_closure_fn: false,
            closure_env_types: Vec::new(),
        }
    }

    /// Campos de cada variante de un tipo que se puede enumerar entero.
    pub(super) fn constructors(&self, ty: &Type) -> Option<Vec<(String, Vec<Type>)>> {
        let ctor = |name: &str, fields: Vec<Type>| (name.to_string(), fields);
        match ty {
            Type::Bool => Some(vec![ctor("true", Vec::new()), ctor("false", Vec::new())]),
            Type::Option(t) => Some(vec![ctor("None", Vec::new()), ctor("Some", vec![(**t).clone()])]),
            Type::Result(ok, err) => Some(vec![
                ctor("Ok", vec![(**ok).clone()]),
                ctor("Err", vec![(**err).clone()]),
            ]),
            Type::Enum(id) => Some(
                self.enums[*id as usize]
                    .variants
                    .iter()
                    .map(|v| ctor(&v.name, v.fields.iter().map(|(t, _)| t.clone()).collect()))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Combinaciones de valores de tipos `tys` que no encajan en ninguna fila de patrones,
    /// escritas como patrones; como mucho `max`. Mira la primera columna: abre el tipo por
    /// variantes y, en cada una, sigue con las filas que la aceptan y sus subpatrones como
    /// columnas nuevas.
    pub(super) fn missing_cases(&self, rows: &[Vec<&Pattern>], tys: &[Type], max: usize) -> Vec<Vec<String>> {
        const ANY: &Pattern = &Pattern::Wildcard;
        let Some((ty, rest)) = tys.split_first() else {
            return if rows.is_empty() { vec![Vec::new()] } else { Vec::new() };
        };
        let is_any = |p: &Pattern| matches!(p, Pattern::Wildcard | Pattern::Bind(_));
        let ctors = if rows.iter().all(|r| is_any(r[0])) {
            None
        } else {
            self.constructors(ty)
        };
        let Some(ctors) = ctors else {
            // Enteros y textos no se pueden enumerar: solo valen los brazos que aceptan todo.
            let open: Vec<Vec<&Pattern>> = rows
                .iter()
                .filter(|r| is_any(r[0]))
                .map(|r| r[1..].to_vec())
                .collect();
            let mut cases = self.missing_cases(&open, rest, max);
            for c in &mut cases {
                c.insert(0, "_".to_string());
            }
            return cases;
        };
        let owner = match ty {
            Type::Enum(id) => self.enums[*id as usize].label.split('<').next().map(|n| format!("{}::", n)),
            _ => None,
        };
        let mut out = Vec::new();
        for (name, fields) in &ctors {
            if out.len() >= max {
                break;
            }
            let matching: Vec<Vec<&Pattern>> = rows
                .iter()
                .filter_map(|r| {
                    let subpats: &[Pattern] = match r[0] {
                        Pattern::Wildcard | Pattern::Bind(_) => &[],
                        Pattern::Bool(b) if b.to_string() == *name => &[],
                        Pattern::Enum { variant, subpats, .. } if variant == name => subpats,
                        _ => return None,
                    };
                    let mut row: Vec<&Pattern> = (0..fields.len())
                        .map(|i| subpats.get(i).unwrap_or(ANY))
                        .collect();
                    row.extend_from_slice(&r[1..]);
                    Some(row)
                })
                .collect();
            let mut next_tys = fields.clone();
            next_tys.extend_from_slice(rest);
            for mut case in self.missing_cases(&matching, &next_tys, max - out.len()) {
                let tail = case.split_off(fields.len());
                let args = if case.is_empty() { String::new() } else { format!("({})", case.join(", ")) };
                let mut full = vec![format!("{}{}{}", owner.as_deref().unwrap_or(""), name, args)];
                full.extend(tail);
                out.push(full);
            }
        }
        out
    }

    /// Aviso de un `match` que no cubre todo, con los casos que faltan.
    pub(super) fn check_exhaustive(&mut self, rows: &[Vec<&Pattern>], ty: &Type, guarded: bool, span: Span) {
        const MAX: usize = 1000;
        const SHOWN: usize = 6;
        // Sin ningún brazo que cuente, se nombran las variantes en vez de un `_`.
        let mut cases: Vec<String> = match self.constructors(ty) {
            Some(_) if rows.is_empty() => {
                // Una fila que no encaja con nada obliga a abrir el tipo.
                let odd = Pattern::Enum { enum_name: None, variant: String::new(), subpats: Vec::new() };
                self.missing_cases(&[vec![&odd]], std::slice::from_ref(ty), MAX)
            }
            _ => self.missing_cases(rows, std::slice::from_ref(ty), MAX),
        }
        .into_iter()
        .map(|c| c.concat())
        .collect();
        if cases.is_empty() {
            return;
        }
        let label = self.type_label(ty);
        let text = if cases[0] == "_" {
            crate::trf!("'match' sobre '{}' no es exhaustivo: no cubre todos sus valores; añade un brazo '_ => ...'", "'match' on '{}' is not exhaustive: it does not cover all its values; add an arm '_ => ...'", label)
        } else {
            let total = cases.len();
            if total > SHOWN {
                cases.truncate(SHOWN - 1);
            }
            let quoted: Vec<String> = cases.iter().map(|c| format!("'{}'", c)).collect();
            let list = match total - cases.len() {
                0 if total == 1 => quoted[0].clone(),
                0 => crate::trf!("{} y {}", "{} and {}", quoted[..total - 1].join(", "), quoted[total - 1]),
                n => crate::trf!("{} y {}{} más", "{} and {}{} more", quoted.join(", "), if total == MAX { crate::i18n::tr("al menos ", "at least ") } else { "" }, n),
            };
            crate::trf!(
                "'match' sobre '{}' no es exhaustivo: falta{} {}; añade {} o un brazo '_ => ...'",
                "'match' on '{}' is not exhaustive: missing{} {}; add {} or an arm '_ => ...'",
                label,
                if total == 1 || crate::i18n::is_en() { "" } else { "n" },
                list,
                if total == 1 { crate::i18n::tr("ese caso", "that case") } else { crate::i18n::tr("esos casos", "those cases") }
            )
        };
        if guarded {
            self.diags.error_with_hint(text, span, crate::i18n::tr("un brazo con condición ('if') no cuenta: puede no cumplirse", "an arm with a condition ('if') does not count: it may not hold"));
        } else {
            self.diags.error(text, span);
        }
    }

    /// Anota el uso de una función que necesita permiso.
    pub(super) fn restrict(&mut self, permission: Permission, name: &str, span: Span) {
        // Una función genérica se comprueba una vez por cada tipo con que se usa.
        if span.file_id != BUILTIN_FILE && !self.restricted.iter().any(|r| r.span == span && r.name == name) {
            self.restricted.push(RestrictedUse { permission, name: name.to_string(), span });
        }
    }

    /// Lo mismo, si la función es un import del puente que inserta HTML.
    pub(super) fn restrict_import(&mut self, func_idx: u32, span: Span) {
        let html = self
            .imports
            .get(func_idx as usize)
            .is_some_and(|i| i.module == "rt" && i.field == "dom_set_html");
        if html {
            self.restrict(Permission::Html, "dom_set_html", span);
        }
    }

    pub(super) fn intern_named_fn_wrapper(&mut self, sig: &FuncSig) -> u32 {
        if let Some(&tidx) = self.wrapped_fn_cache.get(&sig.func_idx) {
            return tidx;
        }
        let wrap_idx = self.extra_base_idx + self.extra_funcs.len() as u32;
        let mut params = vec![Type::I32];
        params.extend(sig.params.iter().cloned());
        let mut param_names = vec!["__env".to_string()];
        let mut call_args = Vec::with_capacity(sig.params.len());
        for (i, pty) in sig.params.iter().enumerate() {
            param_names.push(format!("p{}", i));
            call_args.push(TypedExpr {
                kind: TypedExprKind::LocalGet((i + 1) as u32),
                ty: pty.clone(),
                span: Span::dummy(),
            });
        }
        let call_expr = TypedExpr {
            kind: TypedExprKind::Call {
                func_idx: sig.func_idx,
                args: call_args,
            },
            ty: sig.ret.clone(),
            span: Span::dummy(),
        };
        let (stmts, tail) = if sig.ret == Type::Void {
            (vec![TypedStmt::Expr(call_expr)], None)
        } else {
            (Vec::new(), Some(Box::new(call_expr)))
        };
        let wname = format!("__rt_wrap_{}", sig.func_idx);
        self.extra_funcs.push(TypedFunc {
            name: wname.clone(),
            label: wname,
            span: Span::nowhere(),
            param_names,
            params,
            local_names: Vec::new(),
            locals: Vec::new(),
            ret: sig.ret.clone(),
            body: TypedBlock {
                stmts,
                tail,
                ty: sig.ret.clone(),
            },
            is_closure_fn: true,
            closure_env_types: Vec::new(),
        });
        let table_idx = self.fn_table.len() as u32;
        self.fn_table.push(wrap_idx);
        self.wrapped_fn_cache.insert(sig.func_idx, table_idx);
        table_idx
    }
}

/// Valor de una constante global mientras se calcula.
pub(super) enum Const {
    Num(ConstValue),
    Str(String),
}

/// Resultado de una comparación; `None` es que hay un NaN.
pub(super) fn ordered(op: BinaryOp, ord: Option<std::cmp::Ordering>) -> bool {
    match op {
        BinaryOp::Eq => ord.is_some_and(|o| o.is_eq()),
        BinaryOp::NotEq => ord.is_none_or(|o| o.is_ne()),
        BinaryOp::Lt => ord.is_some_and(|o| o.is_lt()),
        BinaryOp::LtEq => ord.is_some_and(|o| o.is_le()),
        BinaryOp::Gt => ord.is_some_and(|o| o.is_gt()),
        BinaryOp::GtEq => ord.is_some_and(|o| o.is_ge()),
        _ => unreachable!("no es una comparación"),
    }
}

/// Tipos que se comparan campo a campo con una función `__rt_eq_*`.
pub(super) fn is_compound(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Struct(_)
            | Type::Enum(_)
            | Type::List(_)
            | Type::Option(_)
            | Type::Result(_, _)
            | Type::Tuple(_)
            | Type::Fn { .. }
    )
}

pub(super) fn local_get(idx: u32, ty: &Type) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::LocalGet(idx),
        ty: ty.clone(),
        span: Span::dummy(),
    }
}

pub(super) fn bool_const(v: bool) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::I32Const(i32::from(v)),
        ty: Type::Bool,
        span: Span::dummy(),
    }
}

pub(super) fn int_binary(op: BinaryOp, lhs: TypedExpr, rhs: TypedExpr, ty: Type) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            operand_ty: Type::I32,
        },
        ty,
        span: Span::dummy(),
    }
}

/// `a and (b and c)`: la última comparación queda en posición de cola, así que una
/// lista enlazada larga no consume pila.
pub(super) fn and_all(parts: Vec<TypedExpr>) -> TypedExpr {
    parts
        .into_iter()
        .rev()
        .reduce(|rest, first| TypedExpr {
            kind: TypedExprKind::Binary {
                op: BinaryOp::And,
                lhs: Box::new(first),
                rhs: Box::new(rest),
                operand_ty: Type::Bool,
            },
            ty: Type::Bool,
            span: Span::dummy(),
        })
        .unwrap_or_else(|| bool_const(true))
}

impl Checker<'_> {
    /// Nombre de un tipo tal como se escribe en el código, para los mensajes.
    /// Tipos del programa y de los módulos que importa, para sugerir uno parecido.
    pub(super) fn type_names(&self) -> impl Iterator<Item = &str> {
        let names = self.struct_map.keys().chain(self.enum_map.keys());
        names
            .chain(self.generic_structs.keys())
            .chain(self.generic_enums.keys())
            .map(|n| source_name(n))
            .filter(|n| !n.contains("__"))
    }

    /// `kind` dice qué se buscaba: `tipo desconocido`.
    pub(super) fn error_unknown(&mut self, kind: &str, name: &str, span: Span, hint: Option<String>) {
        if let Some((module, name)) = loader::internal_item(name) {
            let guide = module.trim_start_matches("std/");
            self.diags.error_with_hint(
                crate::trf!("'{}' es una pieza interna de `{}`", "'{}' is an internal part of `{}`", name, module),
                span,
                crate::trf!("`rtplus guide {}` muestra lo que puedes usar", "`rtplus guide {}` shows what you can use", guide),
            );
            return;
        }
        let name = name.strip_prefix(loader::STD_PREFIX).unwrap_or(name);
        self.error_maybe_hint(format!("{} '{}'", kind, name), span, hint);
    }

    pub(super) fn error_maybe_hint(&mut self, message: String, span: Span, hint: Option<String>) {
        let mut diag = Diagnostic::error(message, span);
        diag.hint = hint;
        self.diags.push(diag);
    }

    /// Cómo pasar de `got` a `want`, si hay una forma corta.
    pub(super) fn conversion_hint(&self, want: &Type, got: &Type) -> Option<String> {
        let number = |t: &Type| t.is_numeric();
        match (want, got) {
            (Type::Str, t) if number(t) || *t == Type::Bool => Some(crate::i18n::tr("para pasarlo a texto escribe `\"${valor}\"`", "to turn it into text write `\"${value}\"`").into()),
            (t, Type::Str) if number(t) => Some(crate::i18n::tr("un texto se lee con `str_to_int` o `str_to_float`, que dan un `Option`", "read a text with `str_to_int` or `str_to_float`, which return an `Option`").into()),
            (a, b) if number(a) && number(b) => Some(crate::trf!("conviértelo con `valor as {}`", "convert it with `value as {}`", self.type_label(a))),
            (Type::Option(inner), t) if types_compatible(inner, t) => Some(crate::i18n::tr("envuélvelo en `Some(...)`", "wrap it in `Some(...)`").into()),
            (t, Type::Option(inner)) if types_compatible(t, inner) => {
                Some(crate::i18n::tr("puede faltar: léelo con `match` y sus casos `Some(x)` y `None`", "it may be missing: read it with `match` and its cases `Some(x)` and `None`").into())
            }
            (t, Type::Result(ok, _)) if types_compatible(t, ok) => {
                Some(crate::i18n::tr("puede haber fallado: léelo con `match` y sus casos `Ok(x)` y `Err(e)`", "it may have failed: read it with `match` and its cases `Ok(x)` and `Err(e)`").into())
            }
            (Type::Fn { ret, .. }, Type::Fn { ret: got, .. }) if **ret == Type::Void && **got != Type::Void => {
                Some(crate::i18n::tr("no debe devolver nada: encierra el cuerpo en `{ ... }` y acaba en `;`", "it must not return anything: wrap the body in `{ ... }` and end it with `;`").into())
            }
            (Type::Struct(_), Type::List(inner))
                if self.type_label(want) == "VNode" && self.type_label(inner) == "VNode" =>
            {
                Some(crate::i18n::tr("envuelve la lista en `ui_div([], hijos)` o `ui_frag(hijos)`", "wrap the list in `ui_div([], children)` or `ui_frag(children)`").into())
            }
            (Type::Fn { ret, .. }, Type::Fn { ret: got, .. })
                if self.type_label(ret) == "VNode"
                    && matches!(&**got, Type::List(inner) if self.type_label(inner) == "VNode") =>
            {
                Some(crate::i18n::tr("la vista debe devolver un solo `VNode`: envuelve la lista en `ui_div([], hijos)` o `ui_frag(hijos)`", "the view must return a single `VNode`: wrap the list in `ui_div([], children)` or `ui_frag(children)`").into())
            }
            _ => None,
        }
    }

    /// Error de un argumento con otro tipo en una llamada a `name`, que admite `params`.
    pub(super) fn argument_error(&mut self, name: &str, params: &[Type], i: usize, got: &Type, span: Span) {
        let want = &params[i];
        let hint = self.conversion_hint(want, got).or_else(|| hints::usage(source_name(name), params.len()));
        let message = crate::trf!(
            "argumento {} de '{}': se esperaba '{}', se encontró '{}'",
            "argument {} of '{}': expected '{}', found '{}'",
            i + 1,
            source_name(name),
            self.type_label(want),
            self.type_label(got)
        );
        self.error_maybe_hint(message, span, hint);
    }

    pub(super) fn type_label(&self, ty: &Type) -> String {
        let list = |ts: &[Type]| ts.iter().map(|t| self.type_label(t)).collect::<Vec<_>>().join(", ");
        match ty {
            Type::I32 => "int".to_string(),
            Type::I64 => "i64".to_string(),
            Type::F32 => "f32".to_string(),
            Type::F64 => "float".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Str => "str".to_string(),
            Type::Void => "void".to_string(),
            Type::Never => "never".to_string(),
            Type::Unknown => UNKNOWN_TYPE.to_string(),
            Type::Struct(id) => self.structs[*id as usize].label.clone(),
            Type::Enum(id) => self.enums[*id as usize].label.clone(),
            Type::List(inner) => format!("[{}]", self.type_label(inner)),
            Type::Option(inner) => format!("Option<{}>", self.type_label(inner)),
            Type::Result(ok, err) => {
                format!("Result<{}, {}>", self.type_label(ok), self.type_label(err))
            }
            Type::Tuple(elems) => format!("({})", list(elems)),
            Type::Fn { params, ret } => format!("fn({}) -> {}", list(params), self.type_label(ret)),
        }
    }

    pub(super) fn generic_label(&self, name: &str, args: &[Type]) -> String {
        let args: Vec<String> = args.iter().map(|t| self.type_label(t)).collect();
        format!("{}<{}>", source_name(name), args.join(", "))
    }

    /// Una caja de `std/ref`. Se reconoce por su campo: el nombre `Ref` puede ser de otro tipo.
    pub(super) fn is_ref(&self, ty: &Type) -> bool {
        matches!(ty, Type::Struct(id) if self.structs[*id as usize].fields.first().is_some_and(|f| f.0 == "__rt_ref"))
    }

    /// Dónde lleva `ty` una caja `Ref`: `Some(None)` si es ella misma o va suelta en una lista,
    /// `Some(Some("Doc.vistas"))` si está en un campo. No cuenta las que `std` guarda para sí,
    /// como la de `Form`.
    pub(super) fn find_ref(&self, ty: &Type, seen: &mut Vec<Type>) -> Option<Option<String>> {
        if self.is_ref(ty) {
            return Some(None);
        }
        if seen.contains(ty) {
            return None;
        }
        seen.push(ty.clone());
        match ty {
            Type::List(i) | Type::Option(i) => self.find_ref(i, seen),
            Type::Result(o, e) => self.find_ref(o, seen).or_else(|| self.find_ref(e, seen)),
            Type::Tuple(es) => es.iter().find_map(|e| self.find_ref(e, seen)),
            Type::Struct(id) => {
                let own = !self.std_structs.contains(id);
                let layout = &self.structs[*id as usize];
                layout.fields.iter().filter(|(_, t, _)| own || !self.is_ref(t)).find_map(|(field, t, _)| {
                    let inner = self.find_ref(t, seen)?;
                    Some(inner.or_else(|| Some(format!("{}.{}", layout.label, field))))
                })
            }
            Type::Enum(id) => {
                let layout = &self.enums[*id as usize];
                layout.variants.iter().find_map(|v| {
                    let inner = v.fields.iter().find_map(|(t, _)| self.find_ref(t, seen))?;
                    Some(inner.or_else(|| Some(format!("{}::{}", layout.label, v.name))))
                })
            }
            _ => None,
        }
    }

    pub(super) fn contains_fn(&self, ty: &Type, seen: &mut Vec<Type>) -> bool {
        // Dos cajas se comparan sin mirar dentro.
        if self.is_ref(ty) || seen.contains(ty) {
            return false;
        }
        seen.push(ty.clone());
        match ty {
            Type::Fn { .. } => true,
            Type::List(i) | Type::Option(i) => self.contains_fn(i, seen),
            Type::Result(o, e) => self.contains_fn(o, seen) || self.contains_fn(e, seen),
            Type::Tuple(es) => es.iter().any(|e| self.contains_fn(e, seen)),
            Type::Struct(id) => self.structs[*id as usize]
                .fields
                .iter()
                .any(|(_, t, _)| self.contains_fn(t, seen)),
            Type::Enum(id) => self.enums[*id as usize]
                .variants
                .iter()
                .flat_map(|v| &v.fields)
                .any(|(t, _)| self.contains_fn(t, seen)),
            _ => false,
        }
    }

    /// Expresión `a == b` por contenido para cualquier tipo sin funciones. Las cajas de
    /// `std/ref` se comparan por identidad: por contenido, un ciclo no terminaría.
    pub(super) fn eq_expr(&mut self, ty: &Type, a: TypedExpr, b: TypedExpr, span: Span) -> TypedExpr {
        let kind = match ty {
            Type::Str => TypedExprKind::StrEq {
                lhs: Box::new(a),
                rhs: Box::new(b),
                negate: false,
            },
            t if is_compound(t) && !self.is_ref(t) => TypedExprKind::Call {
                func_idx: self.eq_func(t),
                args: vec![a, b],
            },
            _ => TypedExprKind::Binary {
                op: BinaryOp::Eq,
                lhs: Box::new(a),
                rhs: Box::new(b),
                operand_ty: ty.clone(),
            },
        };
        TypedExpr {
            kind,
            ty: Type::Bool,
            span,
        }
    }

    /// Genera (una vez por tipo) `__rt_eq_T(a, b) -> bool` como IR tipado normal, de modo
    /// que sirve igual para `wasm` y `wasm-gc`.
    pub(super) fn eq_func(&mut self, ty: &Type) -> u32 {
        if let Some(&idx) = self.eq_func_cache.get(ty) {
            return idx;
        }
        let slot = self.extra_funcs.len();
        let func_idx = self.extra_base_idx + slot as u32;
        self.eq_func_cache.insert(ty.clone(), func_idx);
        let func = |locals: Vec<Type>, stmts: Vec<TypedStmt>, tail: TypedExpr| {
            let eq_name = format!("__rt_eq_{}", mangle_one_type(ty));
            TypedFunc {
                name: eq_name.clone(),
                label: eq_name,
                span: Span::nowhere(),
                param_names: vec!["a".to_string(), "b".to_string()],
                params: vec![ty.clone(), ty.clone()],
                local_names: (0..locals.len()).map(|i| format!("__eq{}", i)).collect(),
                locals,
                ret: Type::Bool,
                body: TypedBlock {
                    stmts,
                    tail: Some(Box::new(tail)),
                    ty: Type::Bool,
                },
                is_closure_fn: false,
                closure_env_types: Vec::new(),
            }
        };
        // Reserva el hueco: los tipos recursivos se llaman a sí mismos.
        self.extra_funcs.push(func(Vec::new(), Vec::new(), bool_const(false)));

        let mut locals = Vec::new();
        let mut stmts = Vec::new();
        let tail = match ty {
            Type::Struct(id) => {
                let fields = self.structs[*id as usize].fields.clone();
                let fields = fields.into_iter().map(|(_, t, off)| (t, off)).collect();
                self.eq_fields(ty, *id, fields)
            }
            Type::Tuple(elems) => self.eq_fields(ty, u32::MAX, tuple_layout(elems).0),
            Type::List(elem) => self.eq_list(ty, elem, &mut locals, &mut stmts),
            Type::Option(inner) => {
                let variants = vec![(0, vec![]), (1, vec![((**inner).clone(), 8)])];
                self.eq_variants(ty, variants, &mut locals)
            }
            Type::Result(ok, err) => {
                let variants = vec![
                    (0, vec![((**ok).clone(), 8)]),
                    (1, vec![((**err).clone(), 8)]),
                ];
                self.eq_variants(ty, variants, &mut locals)
            }
            Type::Enum(id) => {
                let variants = self.enums[*id as usize]
                    .variants
                    .iter()
                    .map(|v| (v.tag, v.fields.clone()))
                    .collect();
                self.eq_variants(ty, variants, &mut locals)
            }
            _ => unreachable!("eq_func solo se usa con tipos compuestos"),
        };
        self.extra_funcs[slot] = func(locals, stmts, tail);
        func_idx
    }

    pub(super) fn eq_fields(&mut self, ty: &Type, struct_id: u32, fields: Vec<(Type, u32)>) -> TypedExpr {
        let mut parts = Vec::with_capacity(fields.len());
        for (i, (fty, offset)) in fields.iter().enumerate() {
            let get = |local: u32| TypedExpr {
                kind: TypedExprKind::FieldGet {
                    target: Box::new(local_get(local, ty)),
                    struct_id,
                    field_idx: i as u32,
                    offset: *offset,
                },
                ty: fty.clone(),
                span: Span::dummy(),
            };
            parts.push(self.eq_expr(fty, get(0), get(1), Span::dummy()));
        }
        and_all(parts)
    }

    /// `match a { V(x..) => match b { V(y..) => x == y and .., _ => false }, .. }`
    pub(super) fn eq_variants(
        &mut self,
        ty: &Type,
        variants: Vec<(u32, Vec<(Type, u32)>)>,
        locals: &mut Vec<Type>,
    ) -> TypedExpr {
        let match_on = |local: u32, arms: Vec<TypedMatchArm>| TypedExpr {
            kind: TypedExprKind::Match {
                scrutinee: Box::new(local_get(local, ty)),
                scrutinee_local: local,
                arms,
            },
            ty: Type::Bool,
            span: Span::dummy(),
        };
        let mut arms = Vec::with_capacity(variants.len());
        for (tag, fields) in variants {
            let mut bind = |fields: &[(Type, u32)]| -> Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)> {
                let mut out = Vec::with_capacity(fields.len());
                for (i, (fty, offset)) in fields.iter().enumerate() {
                    let step = GcPathStep::EnumField {
                        enum_ty: ty.clone(),
                        tag,
                        field_idx: i as u32,
                    };
                    out.push((2 + locals.len() as u32, fty.clone(), vec![*offset], vec![step]));
                    locals.push(fty.clone());
                }
                out
            };
            let xs = bind(&fields);
            let ys = bind(&fields);
            let mut parts = Vec::with_capacity(fields.len());
            for (x, y) in xs.iter().zip(&ys) {
                let (a, b) = (local_get(x.0, &x.1), local_get(y.0, &y.1));
                parts.push(self.eq_expr(&x.1, a, b, Span::dummy()));
            }
            let check = || vec![TypedMatchCheck::TagEq(vec![0], Vec::new(), tag)];
            let inner = match_on(
                1,
                vec![
                    TypedMatchArm {
                        checks: check(),
                        bindings: ys,
                        body: and_all(parts),
                        is_wildcard: false,
                    },
                    TypedMatchArm {
                        checks: Vec::new(),
                        bindings: Vec::new(),
                        body: bool_const(false),
                        is_wildcard: true,
                    },
                ],
            );
            arms.push(TypedMatchArm {
                checks: check(),
                bindings: xs,
                body: inner,
                is_wildcard: false,
            });
        }
        match_on(0, arms)
    }

    pub(super) fn eq_list(
        &mut self,
        ty: &Type,
        elem: &Type,
        locals: &mut Vec<Type>,
        stmts: &mut Vec<TypedStmt>,
    ) -> TypedExpr {
        let i = 2;
        locals.push(Type::I32);
        let span = Span::dummy();
        let len = |local: u32| TypedExpr {
            kind: TypedExprKind::IntrinsicCall {
                intrinsic: Intrinsic::ListLen,
                args: vec![local_get(local, ty)],
            },
            ty: Type::I32,
            span,
        };
        let at = |local: u32| TypedExpr {
            kind: TypedExprKind::ListGet {
                target: Box::new(local_get(local, ty)),
                index: Box::new(local_get(i, &Type::I32)),
                elem_ty: elem.clone(),
                checked: true,
            },
            ty: elem.clone(),
            span,
        };
        let int = |v: i32| TypedExpr {
            kind: TypedExprKind::I32Const(v),
            ty: Type::I32,
            span,
        };
        let return_false_if = |cond: TypedExpr| {
            TypedStmt::Expr(TypedExpr {
                kind: TypedExprKind::If {
                    cond: Box::new(cond),
                    then_branch: TypedBlock {
                        stmts: vec![TypedStmt::Return(Some(bool_const(false)), span)],
                        tail: None,
                        ty: Type::Never,
                    },
                    else_branch: None,
                },
                ty: Type::Void,
                span,
            })
        };
        let differs = TypedExpr {
            kind: TypedExprKind::Unary {
                op: UnaryOp::Not,
                expr: Box::new(self.eq_expr(elem, at(0), at(1), span)),
            },
            ty: Type::Bool,
            span,
        };
        stmts.push(return_false_if(int_binary(
            BinaryOp::NotEq,
            len(0),
            len(1),
            Type::Bool,
        )));
        stmts.push(TypedStmt::LocalSet {
            idx: i,
            value: int(0),
            span,
        });
        stmts.push(TypedStmt::While {
            cond: int_binary(BinaryOp::Lt, local_get(i, &Type::I32), len(0), Type::Bool),
            body: TypedBlock {
                stmts: vec![
                    return_false_if(differs),
                    TypedStmt::LocalSet {
                        idx: i,
                        value: int_binary(
                            BinaryOp::Add,
                            local_get(i, &Type::I32),
                            int(1),
                            Type::I32,
                        ),
                        span,
                    },
                ],
                tail: None,
                ty: Type::Void,
            },
            span,
        });
        bool_const(true)
    }
}

pub(super) fn tuple_layout(elems: &[Type]) -> (Vec<(Type, u32)>, u32) {
    let mut off = 0u32;
    let mut out = Vec::with_capacity(elems.len());
    for ty in elems {
        let align = if ty.is_64bit() { 8 } else { 4 };
        off = (off + align - 1) & !(align - 1);
        out.push((ty.clone(), off));
        off += ty.byte_size().max(4);
    }
    let size = ((off.max(8)) + 7) & !7;
    (out, size)
}

/// Quita el prefijo `m<archivo>__` que `loader.rs` pone a los nombres repetidos.
pub fn source_name(name: &str) -> &str {
    name.strip_prefix('m')
        .and_then(|rest| rest.split_once("__"))
        .filter(|(id, _)| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .map_or(name, |(_, original)| original)
}

pub(super) fn var_name(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Var(name) => Some(name),
        _ => None,
    }
}

/// Nombre de una función para un mensaje: sin prefijo de archivo ni tipos de un genérico.
pub fn display_name(name: &str) -> &str {
    let name = source_name(name);
    name.get(1..).and_then(|rest| rest.find("__")).map_or(name, |i| &name[..=i])
}

pub(super) fn mangle_types(tys: &[Type]) -> String {
    tys.iter().map(mangle_one_type).collect::<Vec<_>>().join("_")
}

pub(super) fn mangle_one_type(ty: &Type) -> String {
    match ty {
        Type::I32 => "i32".to_string(),
        Type::I64 => "i64".to_string(),
        Type::F32 => "f32".to_string(),
        Type::F64 => "f64".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Str => "str".to_string(),
        Type::Void => "void".to_string(),
        Type::Never => "never".to_string(),
        Type::Unknown => "unknown".to_string(),
        Type::Struct(id) => format!("S{}", id),
        Type::Enum(id) => format!("E{}", id),
        Type::List(i) => format!("L{}", mangle_one_type(i)),
        Type::Option(i) => format!("O{}", mangle_one_type(i)),
        Type::Result(o, e) => format!("R{}_{}", mangle_one_type(o), mangle_one_type(e)),
        Type::Tuple(es) => format!("T{}", mangle_types(es)),
        Type::Fn { params, ret } => format!("F{}_{}", mangle_types(params), mangle_one_type(ret)),
    }
}

/// Indica si `ty` usa algún parámetro de tipo que todavía no se ha deducido.
pub(super) fn mentions_unbound(ty: &TypeName, params: &[String], bindings: &HashMap<String, Type>) -> bool {
    let any = |ts: &[TypeName]| ts.iter().any(|t| mentions_unbound(t, params, bindings));
    match ty {
        TypeName::Named(n) => params.contains(n) && !bindings.contains_key(n),
        TypeName::Generic(_, args) | TypeName::Tuple(args) => any(args),
        TypeName::List(t) | TypeName::Option(t) => mentions_unbound(t, params, bindings),
        TypeName::Result(ok, err) => {
            mentions_unbound(ok, params, bindings) || mentions_unbound(err, params, bindings)
        }
        TypeName::Fn { params: ps, ret } => any(ps) || mentions_unbound(ret, params, bindings),
        _ => false,
    }
}

