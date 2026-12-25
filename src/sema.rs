use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Diagnostics, UNKNOWN_TYPE};
use crate::hints;
use crate::lexer::{FloatSuffix, IntSuffix};
use crate::loader;
use crate::span::Span;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    I32,
    I64,
    F32,
    F64,
    Bool,
    Str,
    Void,
    Never,
    /// Lo que ya dio un error. Encaja con cualquier tipo, y un mensaje que lo nombre se descarta:
    /// sería una consecuencia del primero.
    Unknown,
    Struct(u32),
    Enum(u32),
    List(Box<Type>),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
    Fn {
        params: Vec<Type>,
        ret: Box<Type>,
    },
}

impl Type {
    pub fn is_numeric(&self) -> bool {
        matches!(self, Self::I32 | Self::I64 | Self::F32 | Self::F64)
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Self::I32 | Self::I64)
    }

    /// Sus valores son punteros a memoria reservada.
    pub fn is_heap(&self) -> bool {
        !self.is_numeric() && !matches!(self, Self::Bool | Self::Void | Self::Never | Self::Unknown)
    }

    pub fn is_64bit(&self) -> bool {
        matches!(self, Self::I64 | Self::F64)
    }

    pub fn byte_size(&self) -> u32 {
        match self {
            Self::I64 | Self::F64 => 8,
            Self::Void | Self::Never => 0,
            _ => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intrinsic {
    StrLen,
    StrByte,
    StrSlice,
    StrIndexOf,
    /// Se baja a `STR_CONCAT`; no llega a los backends.
    StrConcat,
    /// Texto de `n` bytes sin rellenar, solo para `STR_CONCAT`.
    StrNew,
    /// Copia un texto dentro de otro a partir de un byte, solo para `STR_CONCAT`.
    StrPut,
    StrContains,
    StrStartsWith,
    StrTrim,
    StrToInt,
    /// Se baja a `STR_TO_FLOAT`; no llega a los backends.
    StrToFloat,
    CharToStr,
    IntToStr,
    FloatToStr,
    MemLoadI32,
    MemStoreI32,
    MemLoadU8,
    MemStoreU8,
    AbsF64,
    SqrtF64,
    FloorF64,
    CeilF64,
    RoundF64,
    TruncF64,
    MinF64,
    MaxF64,
    ArenaMark,
    ArenaReset,
    ArenaUseTemp,
    ArenaUseMain,
    ArenaResetTemp,
    ArenaUsed,
    ArenaTempUsed,
    ListLen,
    ListPush,
    ListSetAt,
    ListPop,
    ListRemoveAt,
    ListClear,
    CmdBegin,
    CmdSetText,
    CmdSetInt,
    CmdSetHtml,
    CmdAddClass,
    CmdRemoveClass,
    CmdSetAttr,
    CmdRemoveAttr,
    CmdSetPropValue,
    CmdSetStyle,
    CmdClear,
    CmdCreateAppendText,
    CmdFlush,
}

impl Intrinsic {
    /// Las que explica el manual.
    pub const NAMES: &[&str] = &[
        "str_len", "str_byte", "str_slice", "str_index_of", "str_concat", "str_contains", "str_starts_with",
        "str_trim", "str_to_int", "str_to_float", "char_to_str", "len", "push", "set_at", "pop", "remove_at",
        "clear_list",
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "str_len" => Some(Self::StrLen),
            "str_byte" => Some(Self::StrByte),
            "str_slice" => Some(Self::StrSlice),
            "str_index_of" => Some(Self::StrIndexOf),
            "str_concat" => Some(Self::StrConcat),
            "__rt_str_new" => Some(Self::StrNew),
            "__rt_str_put" => Some(Self::StrPut),
            "str_contains" => Some(Self::StrContains),
            "str_starts_with" => Some(Self::StrStartsWith),
            "str_trim" => Some(Self::StrTrim),
            "str_to_int" => Some(Self::StrToInt),
            "str_to_float" => Some(Self::StrToFloat),
            "char_to_str" => Some(Self::CharToStr),
            "int_to_str" => Some(Self::IntToStr),
            "float_to_str" => Some(Self::FloatToStr),
            "mem_load_i32" => Some(Self::MemLoadI32),
            "mem_store_i32" => Some(Self::MemStoreI32),
            "mem_load_u8" => Some(Self::MemLoadU8),
            "mem_store_u8" => Some(Self::MemStoreU8),
            "abs_f64" => Some(Self::AbsF64),
            "sqrt_f64" => Some(Self::SqrtF64),
            "floor_f64" => Some(Self::FloorF64),
            "ceil_f64" => Some(Self::CeilF64),
            "round_f64" => Some(Self::RoundF64),
            "trunc_f64" => Some(Self::TruncF64),
            "min_f64" => Some(Self::MinF64),
            "max_f64" => Some(Self::MaxF64),
            "arena_mark" => Some(Self::ArenaMark),
            "arena_reset" => Some(Self::ArenaReset),
            "arena_use_temp" => Some(Self::ArenaUseTemp),
            "arena_use_main" => Some(Self::ArenaUseMain),
            "arena_reset_temp" => Some(Self::ArenaResetTemp),
            "arena_used" => Some(Self::ArenaUsed),
            "arena_temp_used" => Some(Self::ArenaTempUsed),
            "len" => Some(Self::ListLen),
            "push" => Some(Self::ListPush),
            "set_at" => Some(Self::ListSetAt),
            "pop" => Some(Self::ListPop),
            "remove_at" => Some(Self::ListRemoveAt),
            "clear_list" => Some(Self::ListClear),
            "cmd_begin" => Some(Self::CmdBegin),
            "cmd_set_text" => Some(Self::CmdSetText),
            "cmd_set_int" => Some(Self::CmdSetInt),
            "cmd_set_html" => Some(Self::CmdSetHtml),
            "cmd_add_class" => Some(Self::CmdAddClass),
            "cmd_remove_class" => Some(Self::CmdRemoveClass),
            "cmd_set_attr" => Some(Self::CmdSetAttr),
            "cmd_remove_attr" => Some(Self::CmdRemoveAttr),
            "cmd_set_prop_value" => Some(Self::CmdSetPropValue),
            "cmd_set_style" => Some(Self::CmdSetStyle),
            "cmd_clear" => Some(Self::CmdClear),
            "cmd_create_append_text" => Some(Self::CmdCreateAppendText),
            "cmd_flush" => Some(Self::CmdFlush),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StringPool {
    pub base_offset: u32,
    pub bytes: Vec<u8>,
    map: HashMap<String, u32>,
    pub none_ptr: Option<u32>,
    pub empty_list_ptr: Option<u32>,
}

impl StringPool {
    pub fn new() -> Self {
        Self {
            base_offset: 1024,
            bytes: Vec::new(),
            map: HashMap::new(),
            none_ptr: None,
            empty_list_ptr: None,
        }
    }

    pub fn intern(&mut self, s: &str) -> u32 {
        if let Some(&ptr) = self.map.get(s) {
            return ptr;
        }
        let ptr = self.base_offset + self.bytes.len() as u32;
        let raw = s.as_bytes();
        let len = raw.len() as u32;
        self.bytes.extend_from_slice(&len.to_le_bytes());
        self.bytes.extend_from_slice(raw);
        while self.bytes.len() % 4 != 0 {
            self.bytes.push(0);
        }
        self.map.insert(s.to_string(), ptr);
        ptr
    }

    /// Texto guardado en `ptr` por `intern`.
    fn read(&self, ptr: u32) -> String {
        let at = (ptr - self.base_offset) as usize;
        let len = u32::from_le_bytes(self.bytes[at..at + 4].try_into().unwrap()) as usize;
        String::from_utf8_lossy(&self.bytes[at + 4..at + 4 + len]).into_owned()
    }

    pub fn intern_none_sentinel(&mut self) -> u32 {
        if let Some(p) = self.none_ptr {
            return p;
        }
        let ptr = self.base_offset + self.bytes.len() as u32;
        self.bytes.extend_from_slice(&[0u8; 16]);
        self.none_ptr = Some(ptr);
        ptr
    }

    /// Cabecera `[len, cap, data]` de una lista global vacía. `push` la modifica
    /// en el sitio, así que cada variable necesita la suya.
    pub fn alloc_empty_list(&mut self) -> u32 {
        let ptr = self.base_offset + self.bytes.len() as u32;
        self.bytes.extend_from_slice(&[0u8; 12]);
        ptr
    }

    pub fn end_offset(&self) -> u32 {
        let end = self.base_offset + self.bytes.len() as u32;
        (end + 7) & !7
    }
}

#[derive(Debug, Clone)]
pub struct StructLayout {
    pub name: String,
    /// Nombre para los mensajes: `Caja<int>` en vez de `Caja__i32`.
    pub label: String,
    pub fields: Vec<(String, Type, u32)>,
    pub size: u32,
}

#[derive(Debug, Clone)]
pub struct VariantLayout {
    pub name: String,
    pub tag: u32,
    pub fields: Vec<(Type, u32)>,
    pub size: u32,
}

#[derive(Debug, Clone)]
pub struct EnumLayout {
    pub name: String,
    pub label: String,
    pub variants: Vec<VariantLayout>,
}

#[derive(Debug, Clone)]
pub struct TypedModule {
    pub name: String,
    pub structs: Vec<StructLayout>,
    pub enums: Vec<EnumLayout>,
    pub imports: Vec<TypedImport>,
    pub globals: Vec<TypedGlobal>,
    pub funcs: Vec<TypedFunc>,
    pub exports: Vec<TypedExport>,
    pub fn_table: Vec<u32>,
    pub string_pool: StringPool,
    /// Usos de funciones que necesitan permiso en `rt.toml`.
    pub restricted: Vec<RestrictedUse>,
    /// Textos de `assert` y `panic`. La versión para publicar no los lleva.
    pub messages: Vec<String>,
    /// Dónde está cada uno de `messages` en `string_pool`, tras `place_messages`.
    pub message_ptrs: Vec<u32>,
    /// Quien importa el puente quiere saber por qué se detiene el programa, aunque `opt` quite
    /// después los imports que no usa.
    pub wants_trap: bool,
    /// Nombre de cada archivo para los errores de ejecución, por `file_id`. Lo pone quien carga.
    pub files: Vec<String>,
    /// Módulos de `[js]`, cuyas funciones reciben y devuelven valores de JavaScript. Lo pone quien carga.
    pub js_modules: Vec<String>,
    /// Usa los componentes de `std/part`.
    pub parts: bool,
}

impl TypedModule {
    /// Guarda en el programa los textos de `assert` y `panic`, para que pueda mostrarlos.
    pub fn place_messages(&mut self) {
        self.message_ptrs = self.messages.iter().map(|m| self.string_pool.intern(m)).collect();
    }
}

/// Permiso que el proyecto da en `[security] allow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    /// Insertar HTML sin filtrar.
    Html,
    /// Leer y escribir direcciones de memoria.
    Memory,
}

#[derive(Debug, Clone)]
pub struct RestrictedUse {
    pub permission: Permission,
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedImport {
    pub module: String,
    pub field: String,
    pub local_name: String,
    pub params: Vec<Type>,
    pub ret: Type,
    pub span: Span,
}

#[derive(Debug, Clone, Copy)]
pub enum ConstValue {
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

#[derive(Debug, Clone)]
pub struct TypedGlobal {
    pub name: String,
    pub mutable: bool,
    pub ty: Type,
    pub init: ConstValue,
}

#[derive(Debug, Clone)]
pub struct TypedFunc {
    pub name: String,
    /// Dónde está escrita; línea 0 si la añade el compilador.
    pub span: Span,
    pub param_names: Vec<String>,
    pub params: Vec<Type>,
    pub local_names: Vec<String>,
    pub locals: Vec<Type>,
    pub ret: Type,
    pub body: TypedBlock,
    pub is_closure_fn: bool,
    pub closure_env_types: Vec<Type>,
}

#[derive(Debug, Clone)]
pub enum ExportKind {
    Func(u32),
    Global(u32),
}

#[derive(Debug, Clone)]
pub struct TypedExport {
    pub alias: String,
    pub kind: ExportKind,
}

#[derive(Debug, Clone)]
pub struct TypedBlock {
    pub stmts: Vec<TypedStmt>,
    pub tail: Option<Box<TypedExpr>>,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub enum TypedStmt {
    LocalSet {
        idx: u32,
        value: TypedExpr,
        span: Span,
    },
    GlobalSet {
        idx: u32,
        value: TypedExpr,
        span: Span,
    },
    While {
        cond: TypedExpr,
        body: TypedBlock,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Return(Option<TypedExpr>, Span),
    Expr(TypedExpr),
}

#[derive(Debug, Clone)]
pub enum GcPathStep {
    EnumField {
        enum_ty: Type,
        tag: u32,
        field_idx: u32,
    },
}

#[derive(Debug, Clone)]
pub enum TypedMatchCheck {
    /// Compara con un entero; el tipo es `I32` o `I64`.
    IntEq(Vec<u32>, Vec<GcPathStep>, i64, Type),
    BoolEq(Vec<u32>, Vec<GcPathStep>, bool),
    StrEq(Vec<u32>, Vec<GcPathStep>, u32),
    TagEq(Vec<u32>, Vec<GcPathStep>, u32),
}

#[derive(Debug, Clone)]
pub struct TypedMatchArm {
    pub checks: Vec<TypedMatchCheck>,
    pub bindings: Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>,
    pub body: TypedExpr,
    pub is_wildcard: bool,
}

#[derive(Debug, Clone)]
pub struct TypedExpr {
    pub kind: TypedExprKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedExprKind {
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),
    StrPtr(u32),
    LocalGet(u32),
    GlobalGet(u32),
    Unary {
        op: UnaryOp,
        expr: Box<TypedExpr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<TypedExpr>,
        rhs: Box<TypedExpr>,
        operand_ty: Type,
    },
    StrConcat {
        lhs: Box<TypedExpr>,
        rhs: Box<TypedExpr>,
    },
    StrEq {
        lhs: Box<TypedExpr>,
        rhs: Box<TypedExpr>,
        negate: bool,
    },
    Cast {
        expr: Box<TypedExpr>,
        from: Type,
        to: Type,
    },
    Call {
        func_idx: u32,
        args: Vec<TypedExpr>,
    },
    CallIndirect {
        callee: Box<TypedExpr>,
        args: Vec<TypedExpr>,
        param_tys: Vec<Type>,
        ret_ty: Type,
    },
    IntrinsicCall {
        intrinsic: Intrinsic,
        args: Vec<TypedExpr>,
    },
    StructNew {
        struct_id: u32,
        size: u32,
        fields: Vec<(u32, Type, TypedExpr)>,
    },
    FieldGet {
        target: Box<TypedExpr>,
        struct_id: u32,
        field_idx: u32,
        offset: u32,
    },
    TagNew {
        tag: u32,
        size: u32,
        fields: Vec<(u32, Type, TypedExpr)>,
    },
    ListNew {
        elem_ty: Type,
        elems: Vec<TypedExpr>,
    },
    ListGet {
        target: Box<TypedExpr>,
        index: Box<TypedExpr>,
        elem_ty: Type,
    },
    Match {
        scrutinee: Box<TypedExpr>,
        scrutinee_local: u32,
        arms: Vec<TypedMatchArm>,
    },
    ClosureNew {
        table_idx: u32,
        captures: Vec<(u32, Type, TypedExpr)>,
    },
    Assert {
        cond: Box<TypedExpr>,
        /// Posición en `TypedModule.messages`.
        msg: u32,
        line: u32,
        col: u32,
    },
    Panic {
        /// Posición en `TypedModule.messages`.
        msg: u32,
        line: u32,
        col: u32,
    },
    If {
        cond: Box<TypedExpr>,
        then_branch: TypedBlock,
        else_branch: Option<Box<TypedExpr>>,
    },
    Block(TypedBlock),
}

#[derive(Debug, Clone)]
struct FuncSig {
    func_idx: u32,
    params: Vec<Type>,
    ret: Type,
}

#[derive(Debug, Clone)]
struct GlobalInfo {
    idx: u32,
    mutable: bool,
    ty: Type,
}

#[derive(Debug, Clone)]
struct LocalBinding {
    idx: u32,
    mutable: bool,
    /// Copia de una variable de fuera, dentro de una función anónima.
    captured: bool,
    ty: Type,
}

pub fn check(program: &Program, diags: &mut Diagnostics) -> TypedModule {
    check_with_tests(program, false, diags).0
}

pub fn check_with_tests(
    program: &Program,
    include_tests: bool,
    diags: &mut Diagnostics,
) -> (TypedModule, Vec<(String, String)>) {
    let mut checker = Checker {
        module_name: program
            .module_name
            .clone()
            .unwrap_or_else(|| "main".to_string()),
        module_aliases: program.module_aliases.clone(),
        std_files: program.std_files.clone(),
        std_structs: HashSet::new(),
        struct_map: HashMap::new(),
        structs: Vec::new(),
        enum_map: HashMap::new(),
        enums: Vec::new(),
        generic_structs: HashMap::new(),
        generic_enums: HashMap::new(),
        generic_funcs: HashMap::new(),
        mono_struct_cache: HashMap::new(),
        mono_enum_cache: HashMap::new(),
        mono_func_cache: HashMap::new(),
        eq_func_cache: HashMap::new(),
        type_env: HashMap::new(),
        generic_stack: Vec::new(),
        generic_overflow: false,
        func_sigs: HashMap::new(),
        globals_map: HashMap::new(),
        type_slots: HashMap::new(),
        imports: Vec::new(),
        globals: Vec::new(),
        exports: Vec::new(),
        extra_funcs: Vec::new(),
        extra_base_idx: 0,
        fn_table: Vec::new(),
        wrapped_fn_cache: HashMap::new(),
        string_pool: StringPool::new(),
        messages: Vec::new(),
        restricted: Vec::new(),
        diags,
    };

    // Pasada 0: registrar structs y enums (concretos y genéricos)
    let mut struct_decls = Vec::new();
    let mut enum_decls = Vec::new();
    for item in &program.items {
        match item {
            TopLevel::Struct(s) => {
                if !s.type_params.is_empty() {
                    checker.generic_structs.insert(s.name.clone(), s.clone());
                    continue;
                }
                if checker.struct_map.contains_key(&s.name) || checker.enum_map.contains_key(&s.name)
                {
                    checker
                        .diags
                        .error(format!("tipo duplicado '{}'", source_name(&s.name)), s.span);
                    continue;
                }
                let id = checker.structs.len() as u32;
                checker.struct_map.insert(s.name.clone(), id);
                if program.std_files.contains(&s.span.file_id) {
                    checker.std_structs.insert(id);
                }
                checker.structs.push(StructLayout {
                    name: s.name.clone(),
                    label: source_name(&s.name).to_string(),
                    fields: Vec::new(),
                    size: 8,
                });
                struct_decls.push((id, s));
            }
            TopLevel::Enum(e) => {
                if !e.type_params.is_empty() {
                    checker.generic_enums.insert(e.name.clone(), e.clone());
                    continue;
                }
                if checker.struct_map.contains_key(&e.name) || checker.enum_map.contains_key(&e.name)
                {
                    checker
                        .diags
                        .error(format!("tipo duplicado '{}'", source_name(&e.name)), e.span);
                    continue;
                }
                let id = checker.enums.len() as u32;
                checker.enum_map.insert(e.name.clone(), id);
                checker.enums.push(EnumLayout {
                    name: e.name.clone(),
                    label: source_name(&e.name).to_string(),
                    variants: Vec::new(),
                });
                enum_decls.push((id, e));
            }
            _ => {}
        }
    }

    let struct_spans: Vec<(u32, Span)> = struct_decls.iter().map(|(id, s)| (*id, s.span)).collect();
    let enum_spans: Vec<(u32, Span)> = enum_decls.iter().map(|(id, e)| (*id, e.span)).collect();
    for (id, s) in struct_decls {
        let layout = checker.build_struct_layout(&s.name, source_name(&s.name), &s.fields);
        checker.structs[id as usize] = layout;
    }

    for (id, e) in enum_decls {
        let layout = checker.build_enum_layout(&e.name, source_name(&e.name), &e.variants);
        checker.enums[id as usize] = layout;
    }

    // Pasada 1: imports, globals, funciones concretas y tests
    let mut func_items: Vec<FuncDecl> = Vec::new();
    let mut global_items: Vec<&GlobalDecl> = Vec::new();
    let mut export_items: Vec<&ExportDecl> = Vec::new();
    let mut test_entries: Vec<(String, String)> = Vec::new();

    for item in &program.items {
        match item {
            TopLevel::Import(imp) => {
                if checker.func_sigs.contains_key(&imp.local_name) {
                    checker.diags.error(
                        format!("función o import duplicado '{}'", imp.local_name),
                        imp.span,
                    );
                    continue;
                }
                let idx = checker.imports.len() as u32;
                let params: Vec<Type> = imp
                    .params
                    .iter()
                    .map(|p| checker.resolve_type(&p.ty, p.span))
                    .collect();
                let ret = checker.resolve_type(&imp.ret, imp.span);
                checker.func_sigs.insert(
                    imp.local_name.clone(),
                    FuncSig {
                        func_idx: idx,
                        params: params.clone(),
                        ret: ret.clone(),
                    },
                );
                checker.imports.push(TypedImport {
                    module: imp.module.clone(),
                    field: imp.field.clone(),
                    local_name: imp.local_name.clone(),
                    params,
                    ret,
                    span: imp.span,
                });
            }
            TopLevel::Global(g) => {
                if checker.globals_map.contains_key(&g.name) {
                    checker
                        .diags
                        .error(format!("global duplicado '{}'", source_name(&g.name)), g.span);
                    continue;
                }
                let idx = global_items.len() as u32;
                let ty = checker.resolve_type(&g.ty, g.span);
                checker.globals_map.insert(
                    g.name.clone(),
                    GlobalInfo {
                        idx,
                        mutable: g.mutable,
                        ty,
                    },
                );
                global_items.push(g);
            }
            TopLevel::Func(f) => {
                if !f.type_params.is_empty() {
                    checker.generic_funcs.insert(f.name.clone(), f.clone());
                } else {
                    func_items.push(f.clone());
                }
            }
            TopLevel::Test(t) if include_tests => {
                let export_name = format!("__rt_test_{}", test_entries.len());
                test_entries.push((t.name.clone(), export_name.clone()));
                func_items.push(FuncDecl {
                    name: export_name,
                    is_pub: true,
                    exported: true,
                    type_params: Vec::new(),
                    params: Vec::new(),
                    ret: TypeName::Void,
                    body: t.body.clone(),
                    span: t.span,
                });
            }
            TopLevel::Export(e) => {
                export_items.push(e);
            }
            _ => {}
        }
    }

    let import_count = checker.imports.len() as u32;
    for (i, f) in func_items.iter().enumerate() {
        if checker.func_sigs.contains_key(&f.name) {
            checker
                .diags
                .error(format!("función duplicada '{}'", source_name(&f.name)), f.span);
            continue;
        }
        let func_idx = import_count + i as u32;
        let params: Vec<Type> = f
            .params
            .iter()
            .map(|p| checker.resolve_type(&p.ty, p.span))
            .collect();
        let ret = checker.resolve_type(&f.ret, f.span);
        checker.func_sigs.insert(
            f.name.clone(),
            FuncSig {
                func_idx,
                params,
                ret,
            },
        );
        if f.exported {
            checker.add_export(&f.name, ExportKind::Func(func_idx), f.span);
        }
    }

    for e in export_items {
        if let Some(func_idx) = checker.func_sigs.get(&e.target).map(|sig| sig.func_idx) {
            checker.restrict_import(func_idx, e.span);
            checker.add_export(&e.alias, ExportKind::Func(func_idx), e.span);
        } else if let Some(idx) = checker.globals_map.get(&e.target).map(|g| g.idx) {
            checker.add_export(&e.alias, ExportKind::Global(idx), e.span);
        } else {
            checker.diags.error(
                format!("no se encontró el símbolo '{}' para exportar", e.target),
                e.span,
            );
        }
    }

    checker.extra_base_idx = import_count + func_items.len() as u32;
    for g in global_items {
        let ty = checker.resolve_type(&g.ty, g.span);
        let init = checker.eval_global_init(g, &ty);
        checker.globals.push(TypedGlobal {
            name: g.name.clone(),
            mutable: g.mutable,
            ty,
            init,
        });
    }

    let parts = checker.run_with_parts().is_some();
    let mut funcs = Vec::with_capacity(func_items.len());
    for f in &func_items {
        funcs.push(checker.check_func(f));
    }
    checker.reject_infinite_types(&struct_spans, &enum_spans);
    funcs.extend(checker.extra_funcs);

    (
        TypedModule {
            name: checker.module_name,
            structs: checker.structs,
            enums: checker.enums,
            imports: checker.imports,
            globals: checker.globals,
            funcs,
            exports: checker.exports,
            fn_table: checker.fn_table,
            string_pool: checker.string_pool,
            restricted: checker.restricted,
            messages: checker.messages,
            message_ptrs: Vec::new(),
            wants_trap: false,
            files: Vec::new(),
            js_modules: Vec::new(),
            parts,
        },
        test_entries,
    )
}

struct Checker<'a> {
    module_name: String,
    module_aliases: HashMap<u32, HashMap<String, HashMap<String, (bool, String)>>>,
    std_files: HashSet<u32>,
    /// Los que declara `std`, por su posición en `structs`.
    std_structs: HashSet<u32>,
    struct_map: HashMap<String, u32>,
    structs: Vec<StructLayout>,
    enum_map: HashMap<String, u32>,
    enums: Vec<EnumLayout>,
    generic_structs: HashMap<String, StructDecl>,
    generic_enums: HashMap<String, EnumDecl>,
    generic_funcs: HashMap<String, FuncDecl>,
    mono_struct_cache: HashMap<(String, Vec<Type>), u32>,
    mono_enum_cache: HashMap<(String, Vec<Type>), u32>,
    mono_func_cache: HashMap<(String, Vec<Type>), (u32, FuncSig)>,
    /// `__rt_eq_*` ya generadas, por tipo comparado.
    eq_func_cache: HashMap<Type, u32>,
    type_env: HashMap<String, Type>,
    /// Genéricos que se están generando ahora, del más externo al más interno.
    generic_stack: Vec<String>,
    generic_overflow: bool,
    func_sigs: HashMap<String, FuncSig>,
    globals_map: HashMap<String, GlobalInfo>,
    /// Lista estática de `app_slot<T>()` para cada `T`.
    type_slots: HashMap<Type, u32>,
    imports: Vec<TypedImport>,
    globals: Vec<TypedGlobal>,
    exports: Vec<TypedExport>,
    extra_funcs: Vec<TypedFunc>,
    extra_base_idx: u32,
    fn_table: Vec<u32>,
    wrapped_fn_cache: HashMap<u32, u32>,
    string_pool: StringPool,
    messages: Vec<String>,
    restricted: Vec<RestrictedUse>,
    diags: &'a mut Diagnostics,
}

/// Archivo ficticio de las funciones de `Checker::builtin`.
const BUILTIN_FILE: u32 = u32::MAX;

/// `"${n}"` con `n: i64`. Parte el número en trozos que caben en un `int`.
const I64_TO_STR: &str = r#"fn __rt_i64_to_str(n: i64) -> str {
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
const STR_CONCAT: &str = r#"fn __rt_str_concat(parts: [str]) -> str {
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
const STR_CMP: &str = r#"fn __rt_str_cmp(a: str, b: str) -> int {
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
const STR_TO_FLOAT: &str = r#"fn __rt_str_to_float(s: str) -> Option<float> {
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
    fn message(&mut self, text: &str) -> u32 {
        let at = self.messages.iter().position(|m| m == text).unwrap_or_else(|| {
            self.messages.push(text.to_string());
            self.messages.len() - 1
        });
        at as u32
    }

    fn add_export(&mut self, alias: &str, kind: ExportKind, span: Span) {
        // El módulo siempre exporta su memoria con ese nombre.
        if alias == "memory" {
            self.diags.error_with_hint(
                "no se puede exportar con el nombre 'memory': lo usa la memoria del módulo",
                span,
                "elige otro nombre con 'export nombre as \"otro\"'",
            );
        } else if alias.starts_with("__rt_") && !alias.starts_with("__rt_test_") {
            // Los backends añaden exportaciones como `__rt_invoke_void`. Las `__rt_test_` son
            // los bloques `test`, que llegan aquí como funciones.
            self.diags.error(
                format!("no se puede exportar con el nombre '{}': '__rt_' está reservado", alias),
                span,
            );
        } else if self.exports.iter().any(|e| e.alias == alias) {
            self.diags
                .error(format!("ya hay una exportación llamada '{}'", alias), span);
        }
        self.exports.push(TypedExport {
            alias: alias.to_string(),
            kind,
        });
    }

    /// Función auxiliar escrita en RT+, que se añade al módulo la primera vez que se usa.
    fn builtin(&mut self, src: &str) -> FuncSig {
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
    fn reject_infinite_types(&mut self, struct_spans: &[(u32, Span)], enum_spans: &[(u32, Span)]) {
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
                format!("no se puede construir ningún valor de '{}': siempre contiene otro '{}'", name, name),
                *span,
                format!("usa 'Option<{}>' o '[{}]' en el campo que lo repite", name, name),
            );
        }
    }

    /// Tipos que contiene directamente un valor de `ty`.
    fn parts(&self, ty: &Type) -> Vec<Type> {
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

    fn is_buildable(&self, ty: &Type, open: &HashSet<Type>) -> bool {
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

    fn leads_to(&self, from: &Type, to: &Type, open: &HashSet<Type>, seen: &mut Vec<Type>) -> bool {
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
    fn is_module_alias(&self, name: &str, span: Span) -> bool {
        self.module_aliases
            .get(&span.file_id)
            .is_some_and(|m| m.contains_key(name))
    }

    /// Nombre real de `alias.nombre`. Con `None` ya se informó del motivo.
    fn resolve_qualified_name(&mut self, name: &str, span: Span) -> Option<String> {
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
                    "es una pieza interna de `std`: `rtplus guide` muestra lo que puedes usar".to_string()
                } else {
                    format!("añade 'pub' delante de la definición de '{}' para exportarlo", member)
                };
                self.diags.error_with_hint(
                    format!("el símbolo '{}' en el módulo '{}' es privado", member, alias),
                    span,
                    hint,
                );
                None
            }
            None => {
                self.diags.error(
                    format!("el módulo '{}' no contiene '{}'", alias, member),
                    span,
                );
                None
            }
        }
    }

    fn build_struct_layout(&mut self, name: &str, label: &str, field_defs: &[FieldDef]) -> StructLayout {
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

    fn build_enum_layout(&mut self, name: &str, label: &str, var_defs: &[VariantDef]) -> EnumLayout {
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
    fn enter_generic(&mut self, name: &str, span: Span) -> bool {
        const MAX_NESTED: usize = 16;
        if self.generic_overflow {
            return false;
        }
        if self.generic_stack.iter().filter(|n| *n == name).count() >= MAX_NESTED {
            self.generic_overflow = true;
            self.diags.error_with_hint(
                format!("'{}' se usa a sí mismo con un tipo cada vez mayor", source_name(name)),
                span,
                "un genérico recursivo debe volver a usarse con los mismos tipos".to_string(),
            );
            return false;
        }
        self.generic_stack.push(name.to_string());
        true
    }

    /// Tipos con los que se creó `actual`, si es una versión concreta del genérico `name`.
    fn generic_args(&self, name: &str, actual: &Type, span: Span) -> Option<Vec<Type>> {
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
    fn unify_type_pattern(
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

    fn instantiate_struct(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<u32> {
        let name = name.to_string();
        let key = (name.clone(), args.clone());
        if let Some(&id) = self.mono_struct_cache.get(&key) {
            return Some(id);
        }
        let Some(decl) = self.generic_structs.get(&name).cloned() else {
            self.diags
                .error(format!("struct genérico desconocido '{}'", name), span);
            return None;
        };
        if decl.type_params.len() != args.len() {
            self.diags.error(
                format!(
                    "'{}' espera {} parámetro(s) de tipo, se recibieron {}",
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

    fn instantiate_enum(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<u32> {
        let name = name.to_string();
        let key = (name.clone(), args.clone());
        if let Some(&id) = self.mono_enum_cache.get(&key) {
            return Some(id);
        }
        let Some(decl) = self.generic_enums.get(&name).cloned() else {
            self.diags
                .error(format!("enum genérico desconocido '{}'", name), span);
            return None;
        };
        if decl.type_params.len() != args.len() {
            self.diags.error(
                format!(
                    "'{}' espera {} parámetro(s) de tipo, se recibieron {}",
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
    fn run_with_parts(&self) -> Option<&str> {
        let std = |f: &&FuncDecl| self.std_files.contains(&f.span.file_id);
        self.generic_funcs.values().filter(std).map(|f| f.name.as_str()).find(|n| source_name(n) == "app_run_parts")
    }

    fn instantiate_func(&mut self, name: &str, args: Vec<Type>, span: Span) -> Option<FuncSig> {
        let key = (name.to_string(), args.clone());
        if let Some((_, sig)) = self.mono_func_cache.get(&key) {
            return Some(sig.clone());
        }
        let decl = self.generic_funcs.get(name)?.clone();
        if decl.type_params.len() != args.len() {
            self.diags.error(
                format!(
                    "la función '{}' espera {} argumento(s) de tipo, se recibieron {}",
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

    fn resolve_type(&mut self, ty: &TypeName, span: Span) -> Type {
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
                    self.error_unknown("tipo desconocido", raw_name, span, hint);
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
                    self.error_unknown("tipo genérico desconocido", name, span, hint);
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

    fn eval_global_init(&mut self, g: &GlobalDecl, ty: &Type) -> ConstValue {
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
                format!(
                    "incompatibilidad de tipos en la global '{}': se esperaba '{}', se encontró '{}'",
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
                    format!("inicializador global inválido para '{}': {}", self.type_label(ty), message),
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
    fn eval_const(&self, e: &TypedExpr) -> Result<Const, (String, Span)> {
        use ConstValue::{F32, F64, I32, I64};
        let fail = |message: &str| Err((message.to_string(), e.span));
        let num = |v: ConstValue| Ok(Const::Num(v));
        let whole = |v: Option<ConstValue>| match v {
            Some(v) => num(v),
            None => fail("el resultado se sale del rango"),
        };
        let flag = |b: bool| Ok(Const::Num(I32(i32::from(b))));
        match &e.kind {
            TypedExprKind::I32Const(_) if !matches!(e.ty, Type::I32 | Type::Bool) => {
                fail("se requiere una expresión constante")
            }
            TypedExprKind::I32Const(v) => num(I32(*v)),
            TypedExprKind::I64Const(v) => num(I64(*v)),
            TypedExprKind::F32Const(v) => num(F32(*v)),
            TypedExprKind::F64Const(v) => num(F64(*v)),
            TypedExprKind::StrPtr(ptr) => Ok(Const::Str(self.string_pool.read(*ptr))),
            TypedExprKind::GlobalGet(idx) => match self.globals.get(*idx as usize) {
                None => fail("usa una constante que se declara más abajo"),
                Some(g) if g.mutable => fail("usa una variable 'mut', que no es constante"),
                Some(g) => match (&g.init, &g.ty) {
                    (I32(ptr), Type::Str) => Ok(Const::Str(self.string_pool.read(*ptr as u32))),
                    (v, t) if t.is_numeric() || *t == Type::Bool => num(*v),
                    _ => fail("se requiere una expresión constante"),
                },
            },
            TypedExprKind::Unary { op, expr } => match (op, self.eval_const(expr)?) {
                (UnaryOp::Neg, Const::Num(I32(v))) => whole(v.checked_neg().map(I32)),
                (UnaryOp::Neg, Const::Num(I64(v))) => whole(v.checked_neg().map(I64)),
                (UnaryOp::Neg, Const::Num(F32(v))) => num(F32(-v)),
                (UnaryOp::Neg, Const::Num(F64(v))) => num(F64(-v)),
                (UnaryOp::Not, Const::Num(I32(v))) => flag(v == 0),
                _ => fail("se requiere una expresión constante"),
            },
            TypedExprKind::Cast { expr, to, .. } => {
                let Const::Num(v) = self.eval_const(expr)? else {
                    return fail("se requiere una expresión constante");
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
                    _ => fail("la conversión se sale del rango"),
                }
            }
            TypedExprKind::StrConcat { lhs, rhs } => match (self.eval_const(lhs)?, self.eval_const(rhs)?) {
                (Const::Str(a), Const::Str(b)) => Ok(Const::Str(a + &b)),
                _ => fail("se requiere una expresión constante"),
            },
            TypedExprKind::StrEq { lhs, rhs, negate } => {
                match (self.eval_const(lhs)?, self.eval_const(rhs)?) {
                    (Const::Str(a), Const::Str(b)) => flag((a == b) != *negate),
                    _ => fail("se requiere una expresión constante"),
                }
            }
            TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::IntToStr, args } => {
                match self.eval_const(&args[0])? {
                    Const::Num(I32(v)) => Ok(Const::Str(v.to_string())),
                    _ => fail("se requiere una expresión constante"),
                }
            }
            TypedExprKind::Binary { op, lhs, rhs, .. } => {
                let (Const::Num(a), Const::Num(b)) = (self.eval_const(lhs)?, self.eval_const(rhs)?) else {
                    return fail("se requiere una expresión constante");
                };
                match (a, b) {
                    (I32(_), I32(0)) | (I64(_), I64(0)) if matches!(op, BinaryOp::Div | BinaryOp::Mod) => {
                        fail("división entre cero")
                    }
                    (I32(i32::MIN), I32(-1)) | (I64(i64::MIN), I64(-1)) if *op == BinaryOp::Div => {
                        fail("el resultado se sale del rango")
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
                    _ => fail("se requiere una expresión constante"),
                }
            }
            _ => fail("se requiere una expresión constante"),
        }
    }

    fn check_func(&mut self, f: &FuncDecl) -> TypedFunc {
        let ret_type = self.resolve_type(&f.ret, f.span);
        let mut params = Vec::with_capacity(f.params.len());
        let mut param_names = Vec::with_capacity(f.params.len());
        let mut scope0 = HashMap::new();
        for (i, p) in f.params.iter().enumerate() {
            let ty = self.resolve_type(&p.ty, p.span);
            if ty == Type::Void {
                self.diags
                    .error("un parámetro no puede tener tipo 'void'", p.span);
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
                Some("la última expresión sin `;` es el valor de retorno, o usa `return`".into())
            } else {
                fctx.checker.conversion_hint(&ret_type, &body.ty)
            };
            fctx.checker.error_maybe_hint(
                format!(
                    "el cuerpo de la función '{}' devuelve '{}', pero se esperaba '{}'",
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
    fn constructors(&self, ty: &Type) -> Option<Vec<(String, Vec<Type>)>> {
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
    fn missing_cases(&self, rows: &[Vec<&Pattern>], tys: &[Type], max: usize) -> Vec<Vec<String>> {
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
    fn check_exhaustive(&mut self, rows: &[Vec<&Pattern>], ty: &Type, guarded: bool, span: Span) {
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
            format!("'match' sobre '{}' no es exhaustivo: no cubre todos sus valores; añade un brazo '_ => ...'", label)
        } else {
            let total = cases.len();
            if total > SHOWN {
                cases.truncate(SHOWN - 1);
            }
            let quoted: Vec<String> = cases.iter().map(|c| format!("'{}'", c)).collect();
            let list = match total - cases.len() {
                0 if total == 1 => quoted[0].clone(),
                0 => format!("{} y {}", quoted[..total - 1].join(", "), quoted[total - 1]),
                n => format!("{} y {}{} más", quoted.join(", "), if total == MAX { "al menos " } else { "" }, n),
            };
            format!(
                "'match' sobre '{}' no es exhaustivo: falta{} {}; añade {} o un brazo '_ => ...'",
                label,
                if total == 1 { "" } else { "n" },
                list,
                if total == 1 { "ese caso" } else { "esos casos" }
            )
        };
        if guarded {
            self.diags.error_with_hint(text, span, "un brazo con condición ('if') no cuenta: puede no cumplirse");
        } else {
            self.diags.error(text, span);
        }
    }

    /// Anota el uso de una función que necesita permiso.
    fn restrict(&mut self, permission: Permission, name: &str, span: Span) {
        // Una función genérica se comprueba una vez por cada tipo con que se usa.
        if span.file_id != BUILTIN_FILE && !self.restricted.iter().any(|r| r.span == span && r.name == name) {
            self.restricted.push(RestrictedUse { permission, name: name.to_string(), span });
        }
    }

    /// Lo mismo, si la función es un import del puente que inserta HTML.
    fn restrict_import(&mut self, func_idx: u32, span: Span) {
        let html = self
            .imports
            .get(func_idx as usize)
            .is_some_and(|i| i.module == "rt" && i.field == "dom_set_html");
        if html {
            self.restrict(Permission::Html, "dom_set_html", span);
        }
    }

    fn intern_named_fn_wrapper(&mut self, sig: &FuncSig) -> u32 {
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
        self.extra_funcs.push(TypedFunc {
            name: format!("__rt_wrap_{}", sig.func_idx),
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
enum Const {
    Num(ConstValue),
    Str(String),
}

/// Resultado de una comparación; `None` es que hay un NaN.
fn ordered(op: BinaryOp, ord: Option<std::cmp::Ordering>) -> bool {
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
fn is_compound(ty: &Type) -> bool {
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

fn local_get(idx: u32, ty: &Type) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::LocalGet(idx),
        ty: ty.clone(),
        span: Span::dummy(),
    }
}

fn bool_const(v: bool) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::I32Const(i32::from(v)),
        ty: Type::Bool,
        span: Span::dummy(),
    }
}

fn int_binary(op: BinaryOp, lhs: TypedExpr, rhs: TypedExpr, ty: Type) -> TypedExpr {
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
fn and_all(parts: Vec<TypedExpr>) -> TypedExpr {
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
    fn type_names(&self) -> impl Iterator<Item = &str> {
        let names = self.struct_map.keys().chain(self.enum_map.keys());
        names
            .chain(self.generic_structs.keys())
            .chain(self.generic_enums.keys())
            .map(|n| source_name(n))
            .filter(|n| !n.contains("__"))
    }

    /// `kind` dice qué se buscaba: `tipo desconocido`.
    fn error_unknown(&mut self, kind: &str, name: &str, span: Span, hint: Option<String>) {
        if let Some((module, name)) = loader::internal_item(name) {
            let guide = module.trim_start_matches("std/");
            self.diags.error_with_hint(
                format!("'{}' es una pieza interna de `{}`", name, module),
                span,
                format!("`rtplus guide {}` muestra lo que puedes usar", guide),
            );
            return;
        }
        let name = name.strip_prefix(loader::STD_PREFIX).unwrap_or(name);
        self.error_maybe_hint(format!("{} '{}'", kind, name), span, hint);
    }

    fn error_maybe_hint(&mut self, message: String, span: Span, hint: Option<String>) {
        let mut diag = Diagnostic::error(message, span);
        diag.hint = hint;
        self.diags.push(diag);
    }

    /// Cómo pasar de `got` a `want`, si hay una forma corta.
    fn conversion_hint(&self, want: &Type, got: &Type) -> Option<String> {
        let number = |t: &Type| t.is_numeric();
        match (want, got) {
            (Type::Str, t) if number(t) || *t == Type::Bool => Some("para pasarlo a texto escribe `\"${valor}\"`".into()),
            (t, Type::Str) if number(t) => Some("un texto se lee con `str_to_int` o `str_to_float`, que dan un `Option`".into()),
            (a, b) if number(a) && number(b) => Some(format!("conviértelo con `valor as {}`", self.type_label(a))),
            (Type::Option(inner), t) if types_compatible(inner, t) => Some("envuélvelo en `Some(...)`".into()),
            (t, Type::Option(inner)) if types_compatible(t, inner) => {
                Some("puede faltar: léelo con `match` y sus casos `Some(x)` y `None`".into())
            }
            (t, Type::Result(ok, _)) if types_compatible(t, ok) => {
                Some("puede haber fallado: léelo con `match` y sus casos `Ok(x)` y `Err(e)`".into())
            }
            (Type::Fn { ret, .. }, Type::Fn { ret: got, .. }) if **ret == Type::Void && **got != Type::Void => {
                Some("no debe devolver nada: encierra el cuerpo en `{ ... }` y acaba en `;`".into())
            }
            (Type::Struct(_), Type::List(inner))
                if self.type_label(want) == "VNode" && self.type_label(inner) == "VNode" =>
            {
                Some("envuelve la lista en `ui_div([], hijos)` o `ui_frag(hijos)`".into())
            }
            (Type::Fn { ret, .. }, Type::Fn { ret: got, .. })
                if self.type_label(ret) == "VNode"
                    && matches!(&**got, Type::List(inner) if self.type_label(inner) == "VNode") =>
            {
                Some("la vista debe devolver un solo `VNode`: envuelve la lista en `ui_div([], hijos)` o `ui_frag(hijos)`".into())
            }
            _ => None,
        }
    }

    /// Error de un argumento con otro tipo en una llamada a `name`, que admite `params`.
    fn argument_error(&mut self, name: &str, params: &[Type], i: usize, got: &Type, span: Span) {
        let want = &params[i];
        let hint = self.conversion_hint(want, got).or_else(|| hints::usage(source_name(name), params.len()));
        let message = format!(
            "argumento {} de '{}': se esperaba '{}', se encontró '{}'",
            i + 1,
            source_name(name),
            self.type_label(want),
            self.type_label(got)
        );
        self.error_maybe_hint(message, span, hint);
    }

    fn type_label(&self, ty: &Type) -> String {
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

    fn generic_label(&self, name: &str, args: &[Type]) -> String {
        let args: Vec<String> = args.iter().map(|t| self.type_label(t)).collect();
        format!("{}<{}>", source_name(name), args.join(", "))
    }

    /// Una caja de `std/ref`. Se reconoce por su campo: el nombre `Ref` puede ser de otro tipo.
    fn is_ref(&self, ty: &Type) -> bool {
        matches!(ty, Type::Struct(id) if self.structs[*id as usize].fields.first().is_some_and(|f| f.0 == "__rt_ref"))
    }

    /// Dónde lleva `ty` una caja `Ref`: `Some(None)` si es ella misma o va suelta en una lista,
    /// `Some(Some("Doc.vistas"))` si está en un campo. No cuenta las que `std` guarda para sí,
    /// como la de `Form`.
    fn find_ref(&self, ty: &Type, seen: &mut Vec<Type>) -> Option<Option<String>> {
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

    fn contains_fn(&self, ty: &Type, seen: &mut Vec<Type>) -> bool {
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
    fn eq_expr(&mut self, ty: &Type, a: TypedExpr, b: TypedExpr, span: Span) -> TypedExpr {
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
    fn eq_func(&mut self, ty: &Type) -> u32 {
        if let Some(&idx) = self.eq_func_cache.get(ty) {
            return idx;
        }
        let slot = self.extra_funcs.len();
        let func_idx = self.extra_base_idx + slot as u32;
        self.eq_func_cache.insert(ty.clone(), func_idx);
        let func = |locals: Vec<Type>, stmts: Vec<TypedStmt>, tail: TypedExpr| TypedFunc {
            name: format!("__rt_eq_{}", mangle_one_type(ty)),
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

    fn eq_fields(&mut self, ty: &Type, struct_id: u32, fields: Vec<(Type, u32)>) -> TypedExpr {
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
    fn eq_variants(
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

    fn eq_list(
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

fn tuple_layout(elems: &[Type]) -> (Vec<(Type, u32)>, u32) {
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

fn var_name(e: &Expr) -> Option<&str> {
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

fn mangle_types(tys: &[Type]) -> String {
    tys.iter().map(mangle_one_type).collect::<Vec<_>>().join("_")
}

fn mangle_one_type(ty: &Type) -> String {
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
fn mentions_unbound(ty: &TypeName, params: &[String], bindings: &HashMap<String, Type>) -> bool {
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

struct FuncChecker<'a, 'b> {
    checker: &'a mut Checker<'b>,
    ret_type: Type,
    scopes: Vec<HashMap<String, LocalBinding>>,
    locals: Vec<Type>,
    local_names: Vec<String>,
    param_count: u32,
    loop_depth: u32,
    /// Lambda sin tipo de retorno: lo fija su primer `return` con valor.
    infer_ret: bool,
}

impl<'a, 'b> FuncChecker<'a, 'b> {
    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn alloc_local(&mut self, name: String, mutable: bool, ty: Type) -> u32 {
        let idx = self.param_count + self.locals.len() as u32;
        self.locals.push(ty.clone());
        self.local_names.push(name.clone());
        self.scopes
            .last_mut()
            .unwrap()
            .insert(name, LocalBinding { idx, mutable, captured: false, ty });
        idx
    }

    fn alloc_temp(&mut self, name: &str, ty: Type) -> u32 {
        let idx = self.param_count + self.locals.len() as u32;
        self.locals.push(ty);
        self.local_names.push(name.to_string());
        idx
    }

    /// Variables y funciones que se pueden usar aquí, para sugerir una parecida.
    fn visible_names(&self) -> impl Iterator<Item = &str> {
        let checker = &*self.checker;
        let globals = checker.func_sigs.keys().chain(checker.generic_funcs.keys()).chain(checker.globals_map.keys());
        let locals = self.scopes.iter().flat_map(|s| s.keys());
        locals
            .chain(globals)
            .map(|n| source_name(n))
            .filter(|n| !n.contains("__") && !hints::is_internal(n))
            .chain(Intrinsic::NAMES.iter().copied())
    }

    fn lookup_local(&self, name: &str) -> Option<LocalBinding> {
        for scope in self.scopes.iter().rev() {
            if let Some(b) = scope.get(name) {
                return Some(b.clone());
            }
        }
        None
    }

    fn check_block(&mut self, block: &Block) -> TypedBlock {
        self.check_block_with_expected(block, None)
    }

    /// Una caja `Ref` en el modelo de `app_run`, o en el estado de un componente (`state`): `update`
    /// puede cambiarla sin crear otro valor, y `std/app` no recupera lo que había si la vista falla.
    fn warn_ref_in_model(&mut self, ty: &Type, state: bool, span: Span) {
        let Some(place) = self.checker.find_ref(ty, &mut Vec::new()) else { return };
        let (whose, hint) = if state {
            ("el estado del componente", "guarda el valor en el estado y cámbialo en `update`; si no se ve en pantalla, crea la caja fuera y pásala en los `props`")
        } else {
            ("el modelo de la app", "guarda el valor en el modelo y cámbialo en `update`; si no se ve en pantalla, crea la caja en `init()` y úsala en `effect`")
        };
        let place = place.map_or(String::new(), |p| format!(" en '{}'", p));
        self.checker.diags.push(Diagnostic::warning(format!("{} lleva una caja `Ref`{}", whose, place), span).with_hint(hint));
    }

    /// Un `Result` que nadie lee esconde un fallo.
    fn warn_lost_error(&mut self, value: &TypedExpr, e: &Expr) {
        if !matches!(value.ty, Type::Result(..)) {
            return;
        }
        let mut e = e;
        while let ExprKind::Block(Block { tail: Some(tail), .. }) = &e.kind {
            e = tail;
        }
        let text = match &e.kind {
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Var(name) => format!("se pierde el resultado de '{}': si falla, no se sabrá", source_name(name)),
                _ => "se pierde el resultado de esta llamada: si falla, no se sabrá".to_string(),
            },
            _ => "se pierde este resultado: si es un error, no se sabrá".to_string(),
        };
        self.checker.diags.push(
            Diagnostic::warning(text, e.span)
                .with_hint("léelo con `match`; si de verdad no importa, guárdalo con `let _nombre = ...`"),
        );
    }

    /// Lo mismo, con la última línea de un bloque cuyo valor no se usa.
    fn warn_lost_tail(&mut self, typed: &TypedBlock, block: &Block) {
        if let (Some(value), Some(e)) = (&typed.tail, &block.tail) {
            self.warn_lost_error(value, e);
        }
    }

    fn check_block_with_expected(&mut self, block: &Block, expected: Option<&Type>) -> TypedBlock {
        self.push_scope();
        let mut stmts = Vec::with_capacity(block.stmts.len());
        for s in &block.stmts {
            stmts.push(self.check_stmt(s));
        }
        let (tail, ty) = if let Some(t) = &block.tail {
            let te = self.check_expr(t, expected);
            let ty = te.ty.clone();
            (Some(Box::new(te)), ty)
        } else {
            let diverges = stmts.last().is_some_and(|s| {
                matches!(
                    s,
                    TypedStmt::Return(_, _) | TypedStmt::Break(_) | TypedStmt::Continue(_)
                )
            }) || stmts
                .last()
                .is_some_and(|s| matches!(s, TypedStmt::Expr(e) if e.ty == Type::Never));
            (None, if diverges { Type::Never } else { Type::Void })
        };
        self.pop_scope();
        TypedBlock { stmts, tail, ty }
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> TypedStmt {
        match stmt {
            Stmt::Let {
                name,
                mutable,
                ty,
                init,
                span,
            } => {
                let expected = ty.as_ref().map(|t| self.checker.resolve_type(t, *span));
                let init_expr = self.check_expr(init, expected.as_ref());
                if init_expr.ty == Type::Void {
                    self.checker.diags.error(
                        "no se puede asignar una expresión 'void' a una variable",
                        *span,
                    );
                }
                let final_ty = expected.clone().unwrap_or_else(|| init_expr.ty.clone());
                if let Some(exp) = &expected {
                    if !types_compatible(exp, &init_expr.ty) {
                        self.checker.diags.error(
                            format!(
                                "incompatibilidad de tipos en 'let {}': se esperaba '{}', se encontró '{}'",
                                name,
                                self.checker.type_label(&exp),
                                self.checker.type_label(&init_expr.ty)
                            ),
                            init.span,
                        );
                    }
                }
                let idx = self.alloc_local(name.clone(), *mutable, final_ty);
                TypedStmt::LocalSet {
                    idx,
                    value: init_expr,
                    span: *span,
                }
            }
            Stmt::LetTuple { names, init, span } => {
                let init_expr = self.check_expr(init, None);
                let elem_tys = match &init_expr.ty {
                    Type::Tuple(es) => es.clone(),
                    other => {
                        self.checker.diags.error(
                            format!(
                                "desestructuración de tupla esperaba '(...)', se encontró '{}'",
                                self.checker.type_label(&other)
                            ),
                            init.span,
                        );
                        vec![Type::Unknown; names.len()]
                    }
                };
                if elem_tys.len() != names.len() {
                    self.checker.diags.error(
                        format!(
                            "la tupla tiene {} elemento(s), el patrón enlaza {}",
                            elem_tys.len(),
                            names.len()
                        ),
                        *span,
                    );
                }
                let tup_loc = self.alloc_temp("__tup", init_expr.ty.clone());
                let (layout, _) = tuple_layout(&elem_tys);
                let mut stmts = vec![TypedStmt::LocalSet {
                    idx: tup_loc,
                    value: init_expr,
                    span: *span,
                }];
                for (i, name) in names.iter().enumerate() {
                    if name == "_" {
                        continue;
                    }
                    if i >= layout.len() {
                        self.alloc_local(name.clone(), false, Type::Unknown);
                    }
                    if let Some((fty, off)) = layout.get(i) {
                        let lidx = self.alloc_local(name.clone(), false, fty.clone());
                        stmts.push(TypedStmt::LocalSet {
                            idx: lidx,
                            value: TypedExpr {
                                kind: TypedExprKind::FieldGet {
                                    target: Box::new(TypedExpr {
                                        kind: TypedExprKind::LocalGet(tup_loc),
                                        ty: Type::Tuple(elem_tys.clone()),
                                        span: *span,
                                    }),
                                    struct_id: u32::MAX,
                                    field_idx: i as u32,
                                    offset: *off,
                                },
                                ty: fty.clone(),
                                span: *span,
                            },
                            span: *span,
                        });
                    }
                }
                TypedStmt::Expr(TypedExpr {
                    kind: TypedExprKind::Block(TypedBlock {
                        stmts,
                        tail: None,
                        ty: Type::Void,
                    }),
                    ty: Type::Void,
                    span: *span,
                })
            }
            Stmt::Assign { name, op, value, span } => {
                if let Some(local) = self.lookup_local(name) {
                    if !local.mutable {
                        self.checker.diags.error_with_hint(
                            format!("no se puede reasignar la variable inmutable '{}'", name),
                            *span,
                            if local.captured {
                                format!("una función anónima usa una copia de '{}'; para cambiarla desde dentro, guárdala en una caja con 'ref_new' (std/ref)", name)
                            } else {
                                format!("declárala como 'let mut {} = ...' si necesita cambiar", name)
                            },
                        );
                    }
                    let val_expr = self.check_assigned(name, *op, value, &local.ty);
                    if !types_compatible(&local.ty, &val_expr.ty) {
                        self.checker.diags.error(
                            format!(
                                "incompatibilidad de tipos al asignar '{}': se esperaba '{}', se encontró '{}'",
                                name,
                                self.checker.type_label(&local.ty),
                                self.checker.type_label(&val_expr.ty)
                            ),
                            value.span,
                        );
                    }
                    TypedStmt::LocalSet {
                        idx: local.idx,
                        value: val_expr,
                        span: *span,
                    }
                } else if let Some(glob) = self.checker.globals_map.get(name).cloned() {
                    if !glob.mutable {
                        self.checker.diags.error_with_hint(
                            format!("no se puede reasignar la constante global '{}'", source_name(name)),
                            *span,
                            format!("declárala como 'mut {}: ...' en el nivel superior", name),
                        );
                    }
                    let val_expr = self.check_assigned(name, *op, value, &glob.ty);
                    if !types_compatible(&glob.ty, &val_expr.ty) {
                        self.checker.diags.error(
                            format!(
                                "incompatibilidad de tipos al asignar global '{}': se esperaba '{}', se encontró '{}'",
                                source_name(name),
                                self.checker.type_label(&glob.ty),
                                self.checker.type_label(&val_expr.ty)
                            ),
                            value.span,
                        );
                    }
                    TypedStmt::GlobalSet {
                        idx: glob.idx,
                        value: val_expr,
                        span: *span,
                    }
                } else {
                    self.checker.diags.error_with_hint(
                        format!("variable '{}' no declarada", name),
                        *span,
                        format!("la primera vez se escribe `let mut {} = ...`", name),
                    );
                    // En `x += y`, `x` ya tiene su error.
                    let val_expr = self.check_expr(assigned_operand(*op, value), None);
                    TypedStmt::Expr(val_expr)
                }
            }
            Stmt::While { cond, body, span } => {
                let cond_expr = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &cond_expr.ty) {
                    self.checker.diags.error(
                        format!(
                            "la condición de 'while' debe ser 'bool', se encontró '{}'",
                            self.checker.type_label(&cond_expr.ty)
                        ),
                        cond.span,
                    );
                }
                self.loop_depth += 1;
                let typed_body = self.check_block(body);
                self.warn_lost_tail(&typed_body, body);
                self.loop_depth -= 1;
                TypedStmt::While {
                    cond: cond_expr,
                    body: typed_body,
                    span: *span,
                }
            }
            Stmt::For { var, iter, end, body, span } => {
                let local = |idx: u32, ty: &Type| TypedExpr {
                    kind: TypedExprKind::LocalGet(idx),
                    ty: ty.clone(),
                    span: *span,
                };
                let int = |n: i32| TypedExpr { kind: TypedExprKind::I32Const(n), ty: Type::I32, span: *span };
                let set = |idx: u32, value: TypedExpr| TypedStmt::LocalSet { idx, value, span: *span };

                let idx_loc = self.alloc_temp("__for_idx", Type::I32);
                // Los límites y la lista se calculan una vez, antes de la primera vuelta.
                let (before, limit, elem) = if let Some(end) = end {
                    let from = self.check_range_end(iter);
                    let to = self.check_range_end(end);
                    let end_loc = self.alloc_temp("__for_end", Type::I32);
                    (vec![set(idx_loc, from), set(end_loc, to)], local(end_loc, &Type::I32), local(idx_loc, &Type::I32))
                } else {
                    let iter_t = self.check_expr(iter, None);
                    let elem_ty = match &iter_t.ty {
                        Type::List(inner) => (**inner).clone(),
                        other => {
                            let hint = (*other == Type::I32).then(|| "para contar escribe `for i in 0..n`".to_string());
                            self.checker.error_maybe_hint(
                                format!(
                                    "'for .. in' requiere una lista '[T]', se encontró '{}'",
                                    self.checker.type_label(other)
                                ),
                                iter.span,
                                hint,
                            );
                            Type::Unknown
                        }
                    };
                    let list_ty = iter_t.ty.clone();
                    let list_loc = self.alloc_temp("__for_list", list_ty.clone());
                    let limit = TypedExpr {
                        kind: TypedExprKind::IntrinsicCall {
                            intrinsic: Intrinsic::ListLen,
                            args: vec![local(list_loc, &list_ty)],
                        },
                        ty: Type::I32,
                        span: *span,
                    };
                    let elem = TypedExpr {
                        kind: TypedExprKind::ListGet {
                            target: Box::new(local(list_loc, &list_ty)),
                            index: Box::new(local(idx_loc, &Type::I32)),
                            elem_ty: elem_ty.clone(),
                        },
                        ty: elem_ty,
                        span: *span,
                    };
                    (vec![set(list_loc, iter_t), set(idx_loc, int(0))], limit, elem)
                };

                self.push_scope();
                let elem_loc = self.alloc_local(var.clone(), false, elem.ty.clone());
                self.loop_depth += 1;
                let mut typed_body = self.check_block(body);
                self.warn_lost_tail(&typed_body, body);
                self.loop_depth -= 1;
                self.pop_scope();

                // El contador avanza antes del cuerpo, para que `continue` no lo salte.
                let next = TypedExpr {
                    kind: TypedExprKind::Binary {
                        op: BinaryOp::Add,
                        lhs: Box::new(local(idx_loc, &Type::I32)),
                        rhs: Box::new(int(1)),
                        operand_ty: Type::I32,
                    },
                    ty: Type::I32,
                    span: *span,
                };
                let mut loop_stmts = vec![set(elem_loc, elem), set(idx_loc, next)];
                loop_stmts.append(&mut typed_body.stmts);
                typed_body.stmts = loop_stmts;

                let while_cond = TypedExpr {
                    kind: TypedExprKind::Binary {
                        op: BinaryOp::Lt,
                        lhs: Box::new(local(idx_loc, &Type::I32)),
                        rhs: Box::new(limit),
                        operand_ty: Type::I32,
                    },
                    ty: Type::Bool,
                    span: *span,
                };
                let mut stmts = before;
                stmts.push(TypedStmt::While { cond: while_cond, body: typed_body, span: *span });

                TypedStmt::Expr(TypedExpr {
                    kind: TypedExprKind::Block(TypedBlock {
                        stmts,
                        tail: None,
                        ty: Type::Void,
                    }),
                    ty: Type::Void,
                    span: *span,
                })
            }
            Stmt::Break(span) => {
                if self.loop_depth == 0 {
                    self.checker
                        .diags
                        .error("'break' solo puede usarse dentro de un ciclo", *span);
                }
                TypedStmt::Break(*span)
            }
            Stmt::Continue(span) => {
                if self.loop_depth == 0 {
                    self.checker
                        .diags
                        .error("'continue' solo puede usarse dentro de un ciclo", *span);
                }
                TypedStmt::Continue(*span)
            }
            Stmt::Return { value, span } => {
                if self.infer_ret {
                    if let Some(v) = value {
                        let ve = self.check_expr(v, None);
                        if ve.ty != Type::Never {
                            self.infer_ret = false;
                            self.ret_type = ve.ty.clone();
                        }
                        return TypedStmt::Return(Some(ve), *span);
                    }
                }
                let ret_ty = self.ret_type.clone();
                match (value, &ret_ty) {
                    (None, Type::Void) => TypedStmt::Return(None, *span),
                    (None, _) => {
                        self.checker.diags.error(
                            format!(
                                "se esperaba un valor de retorno de tipo '{}'",
                                self.checker.type_label(&ret_ty)
                            ),
                            *span,
                        );
                        TypedStmt::Return(None, *span)
                    }
                    (Some(v), Type::Void) => {
                        let ve = self.check_expr(v, None);
                        self.checker.diags.error(
                            "una función 'void' no debe devolver un valor en 'return'",
                            v.span,
                        );
                        TypedStmt::Return(Some(ve), *span)
                    }
                    (Some(v), _) => {
                        let ve = self.check_expr(v, Some(&ret_ty));
                        if !types_compatible(&ret_ty, &ve.ty) {
                            self.checker.diags.error(
                                format!(
                                    "tipo de retorno inválido: se esperaba '{}', se encontró '{}'",
                                    self.checker.type_label(&ret_ty),
                                    self.checker.type_label(&ve.ty)
                                ),
                                v.span,
                            );
                        }
                        TypedStmt::Return(Some(ve), *span)
                    }
                }
            }
            Stmt::Expr(e) => {
                let value = self.check_expr(e, None);
                self.warn_lost_error(&value, e);
                TypedStmt::Expr(value)
            }
        }
    }

    fn expr_to_str(&mut self, te: TypedExpr) -> TypedExpr {
        let span = te.span;
        match te.ty {
            Type::Str => te,
            Type::I32 => TypedExpr {
                kind: TypedExprKind::IntrinsicCall {
                    intrinsic: Intrinsic::IntToStr,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::I64 => TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(I64_TO_STR).func_idx,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::F32 => self.expr_to_str(TypedExpr {
                kind: TypedExprKind::Cast {
                    expr: Box::new(te),
                    from: Type::F32,
                    to: Type::F64,
                },
                ty: Type::F64,
                span,
            }),
            Type::F64 => TypedExpr {
                kind: TypedExprKind::IntrinsicCall {
                    intrinsic: Intrinsic::FloatToStr,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::Bool => {
                let t_ptr = self.checker.string_pool.intern("true");
                let f_ptr = self.checker.string_pool.intern("false");
                TypedExpr {
                    kind: TypedExprKind::If {
                        cond: Box::new(te),
                        then_branch: TypedBlock {
                            stmts: Vec::new(),
                            tail: Some(Box::new(TypedExpr {
                                kind: TypedExprKind::StrPtr(t_ptr),
                                ty: Type::Str,
                                span,
                            })),
                            ty: Type::Str,
                        },
                        else_branch: Some(Box::new(TypedExpr {
                            kind: TypedExprKind::StrPtr(f_ptr),
                            ty: Type::Str,
                            span,
                        })),
                    },
                    ty: Type::Str,
                    span,
                }
            }
            other => {
                self.checker.diags.error(
                    format!(
                        "no se puede interpolar tipo '{}' en cadena (usa números, bool o str)",
                        self.checker.type_label(&other)
                    ),
                    span,
                );
                let ptr = self.checker.string_pool.intern("");
                TypedExpr {
                    kind: TypedExprKind::StrPtr(ptr),
                    ty: Type::Str,
                    span,
                }
            }
        }
    }

    fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> TypedExpr {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(v, suf) => {
                let ty = match suf {
                    IntSuffix::I32 => Type::I32,
                    IntSuffix::I64 => Type::I64,
                    IntSuffix::Default => match expected {
                        Some(Type::I64) => Type::I64,
                        _ => Type::I32,
                    },
                };
                match ty {
                    Type::I64 => TypedExpr {
                        kind: TypedExprKind::I64Const(*v),
                        ty: Type::I64,
                        span,
                    },
                    _ => {
                        if *v < i32::MIN as i64 || *v > i32::MAX as i64 {
                            self.checker
                                .diags
                                .error("literal entero fuera de rango para int (i32)", span);
                        }
                        TypedExpr {
                            kind: TypedExprKind::I32Const(*v as i32),
                            ty: Type::I32,
                            span,
                        }
                    }
                }
            }
            ExprKind::Float(v, suf) => {
                let ty = match suf {
                    FloatSuffix::F32 => Type::F32,
                    FloatSuffix::F64 => Type::F64,
                    FloatSuffix::Default => match expected {
                        Some(Type::F32) => Type::F32,
                        _ => Type::F64,
                    },
                };
                match ty {
                    Type::F32 => TypedExpr {
                        kind: TypedExprKind::F32Const(*v as f32),
                        ty: Type::F32,
                        span,
                    },
                    _ => TypedExpr {
                        kind: TypedExprKind::F64Const(*v),
                        ty: Type::F64,
                        span,
                    },
                }
            }
            ExprKind::Bool(b) => TypedExpr {
                kind: TypedExprKind::I32Const(if *b { 1 } else { 0 }),
                ty: Type::Bool,
                span,
            },
            ExprKind::Str(s) => {
                let ptr = self.checker.string_pool.intern(s);
                TypedExpr {
                    kind: TypedExprKind::StrPtr(ptr),
                    ty: Type::Str,
                    span,
                }
            }
            ExprKind::StrInterp(parts) => {
                if parts.is_empty() {
                    let ptr = self.checker.string_pool.intern("");
                    return TypedExpr {
                        kind: TypedExprKind::StrPtr(ptr),
                        ty: Type::Str,
                        span,
                    };
                }
                let mut acc = {
                    let te = self.check_expr(&parts[0], None);
                    self.expr_to_str(te)
                };
                for p in &parts[1..] {
                    let te = self.check_expr(p, None);
                    let s = self.expr_to_str(te);
                    acc = TypedExpr {
                        kind: TypedExprKind::StrConcat {
                            lhs: Box::new(acc),
                            rhs: Box::new(s),
                        },
                        ty: Type::Str,
                        span,
                    };
                }
                acc
            }
            ExprKind::Placeholder => {
                self.checker.diags.error(
                    "el marcador '_' solo puede usarse dentro de una llamada con '|>'",
                    span,
                );
                failed(span)
            }
            ExprKind::Var(name) => {
                if let Some(local) = self.lookup_local(name) {
                    TypedExpr {
                        kind: TypedExprKind::LocalGet(local.idx),
                        ty: local.ty,
                        span,
                    }
                } else if let Some(glob) = self.checker.globals_map.get(name) {
                    TypedExpr {
                        kind: TypedExprKind::GlobalGet(glob.idx),
                        ty: glob.ty.clone(),
                        span,
                    }
                } else if let Some(sig) = self.checker.func_sigs.get(name).cloned() {
                    self.checker.restrict_import(sig.func_idx, span);
                    let table_idx = self.checker.intern_named_fn_wrapper(&sig);
                    TypedExpr {
                        kind: TypedExprKind::ClosureNew {
                            table_idx,
                            captures: Vec::new(),
                        },
                        ty: Type::Fn {
                            params: sig.params,
                            ret: Box::new(sig.ret),
                        },
                        span,
                    }
                } else if self.checker.generic_funcs.contains_key(name) {
                    self.generic_fn_value(name, expected, span)
                } else {
                    if name.ends_with("_to_json") || name.ends_with("_from_json") {
                        // Suele venir de un campo de un tipo `json` cuyo tipo no lo es.
                        let hint = "esa función la crea `json` delante de `struct` o `enum`";
                        self.checker.error_unknown("identificador no definido", name, span, Some(hint.into()));
                    } else {
                        let hint = hints::unknown_name(name, self.visible_names());
                        self.checker.error_unknown("identificador no definido", name, span, hint);
                    }
                    failed(span)
                }
            }
            // `-2147483648` cabe en `int` aunque `2147483648` no.
            ExprKind::Unary(UnaryOp::Neg, inner) if matches!(inner.kind, ExprKind::Int(..)) => {
                let ExprKind::Int(v, suf) = inner.kind else {
                    unreachable!("lo comprueba la condición");
                };
                let negated = Expr {
                    kind: ExprKind::Int(v.wrapping_neg(), suf),
                    span,
                };
                self.check_expr(&negated, expected)
            }
            ExprKind::Unary(op, inner) => {
                let inner_t = self.check_expr(inner, expected);
                match op {
                    UnaryOp::Neg => {
                        if !inner_t.ty.is_numeric() && inner_t.ty != Type::Never {
                            self.checker.diags.error(
                                format!(
                                    "operador unario '-' requiere tipo numérico, se encontró '{}'",
                                    self.checker.type_label(&inner_t.ty)
                                ),
                                span,
                            );
                        }
                        let ty = inner_t.ty.clone();
                        TypedExpr {
                            kind: TypedExprKind::Unary {
                                op: UnaryOp::Neg,
                                expr: Box::new(inner_t),
                            },
                            ty,
                            span,
                        }
                    }
                    UnaryOp::Not => {
                        if !types_compatible(&Type::Bool, &inner_t.ty) {
                            self.checker.diags.error(
                                format!(
                                    "operador 'not' requiere 'bool', se encontró '{}'",
                                    self.checker.type_label(&inner_t.ty)
                                ),
                                span,
                            );
                        }
                        TypedExpr {
                            kind: TypedExprKind::Unary {
                                op: UnaryOp::Not,
                                expr: Box::new(inner_t),
                            },
                            ty: Type::Bool,
                            span,
                        }
                    }
                }
            }
            ExprKind::Binary(op, lhs, rhs) => self.check_binary(*op, lhs, rhs, expected, span),
            ExprKind::Cast(inner, target) => {
                let to = self.checker.resolve_type(target, span);
                let inner_t = self.check_expr(inner, None);
                let from = inner_t.ty.clone();
                let valid = from == to
                    || (from.is_numeric() && to.is_numeric())
                    || (from == Type::Bool && to == Type::I32)
                    || (from == Type::I32 && to == Type::Bool);
                if !valid && from != Type::Never {
                    self.checker.diags.error(
                        format!(
                            "conversión inválida de '{}' a '{}'",
                            self.checker.type_label(&from),
                            self.checker.type_label(&to)
                        ),
                        span,
                    );
                }
                TypedExpr {
                    kind: TypedExprKind::Cast {
                        expr: Box::new(inner_t),
                        from,
                        to: to.clone(),
                    },
                    ty: to,
                    span,
                }
            }
            ExprKind::Call {
                callee,
                type_args,
                args,
            } => self.check_call(callee, type_args, args, expected, span),
            ExprKind::StructLit {
                name,
                type_args,
                spread,
                fields,
            } => self.check_struct_lit(name, type_args, spread.as_deref(), fields, expected, span),
            ExprKind::FieldAccess { target, field } => {
                // Soporte para `alias.global` / `alias.fn`
                if let ExprKind::Var(alias) = &target.kind {
                    if self.checker.is_module_alias(alias, span)
                        && self.lookup_local(alias).is_none()
                    {
                        let qual = format!("{}.{}", alias, field);
                        let Some(mangled) = self.checker.resolve_qualified_name(&qual, span) else {
                            return failed(span);
                        };
                        if let Some(glob) = self.checker.globals_map.get(&mangled) {
                            return TypedExpr {
                                kind: TypedExprKind::GlobalGet(glob.idx),
                                ty: glob.ty.clone(),
                                span,
                            };
                        } else if let Some(sig) = self.checker.func_sigs.get(&mangled).cloned() {
                            self.checker.restrict_import(sig.func_idx, span);
                            let table_idx = self.checker.intern_named_fn_wrapper(&sig);
                            return TypedExpr {
                                kind: TypedExprKind::ClosureNew {
                                    table_idx,
                                    captures: Vec::new(),
                                },
                                ty: Type::Fn {
                                    params: sig.params,
                                    ret: Box::new(sig.ret),
                                },
                                span,
                            };
                        } else if self.checker.generic_funcs.contains_key(&mangled) {
                            return self.generic_fn_value(&mangled, expected, span);
                        }
                        self.checker.diags.error(format!("'{}' es un tipo, no un valor", qual), span);
                        return failed(span);
                    }
                }

                let tgt = self.check_expr(target, None);
                if let Type::Struct(sid) = tgt.ty {
                    let layout = &self.checker.structs[sid as usize];
                    if let Some((fidx, (_, fty, offset))) = layout
                        .fields
                        .iter()
                        .enumerate()
                        .find(|(_, (n, _, _))| n == field)
                    {
                        TypedExpr {
                            kind: TypedExprKind::FieldGet {
                                target: Box::new(tgt),
                                struct_id: sid,
                                field_idx: fidx as u32,
                                offset: *offset,
                            },
                            ty: fty.clone(),
                            span,
                        }
                    } else {
                        let names: Vec<&str> = layout.fields.iter().map(|(n, _, _)| n.as_str()).collect();
                        let hint = match hints::closest(field, names.iter().copied()) {
                            Some(near) => format!("¿querías decir `{}`?", near),
                            None => format!("sus campos son: {}", names.join(", ")),
                        };
                        let text = format!("el struct '{}' no tiene el campo '{}'", layout.label, field);
                        self.checker.diags.error_with_hint(text, span, hint);
                        failed(span)
                    }
                } else {
                    let hint = match &tgt.ty {
                        Type::List(_) => Some(hints::method("list", var_name(target).unwrap_or("lista"), field)),
                        Type::Str => Some(hints::method("str", var_name(target).unwrap_or("texto"), field)),
                        Type::Option(_) => Some("puede faltar: léelo con `match` y sus casos `Some(x)` y `None`".into()),
                        Type::Result(..) => Some("puede haber fallado: léelo con `match` y sus casos `Ok(x)` y `Err(e)`".into()),
                        Type::Enum(_) => Some("lo que lleva un enum se lee con `match`".into()),
                        _ => None,
                    };
                    let text = format!(
                        "acceso a campo '.{}' requiere un struct, se encontró '{}'",
                        field,
                        self.checker.type_label(&tgt.ty)
                    );
                    self.checker.error_maybe_hint(text, span, hint);
                    failed(span)
                }
            }
            ExprKind::TupleLit(elems) => {
                let mut typed = Vec::with_capacity(elems.len());
                let mut tys = Vec::with_capacity(elems.len());
                for (i, el) in elems.iter().enumerate() {
                    let hint = match expected {
                        Some(Type::Tuple(es)) => es.get(i),
                        _ => None,
                    };
                    let te = self.check_expr(el, hint);
                    tys.push(te.ty.clone());
                    typed.push(te);
                }
                let (layout, size) = tuple_layout(&tys);
                let fields = layout
                    .into_iter()
                    .zip(typed)
                    .map(|((fty, off), e)| (off, fty, e))
                    .collect();
                TypedExpr {
                    kind: TypedExprKind::StructNew {
                        struct_id: u32::MAX,
                        size,
                        fields,
                    },
                    ty: Type::Tuple(tys),
                    span,
                }
            }
            ExprKind::TupleIndex { target, index } => {
                let tgt = self.check_expr(target, None);
                if let Type::Tuple(elems) = &tgt.ty {
                    let (layout, _) = tuple_layout(elems);
                    if let Some((fty, off)) = layout.get(*index as usize) {
                        TypedExpr {
                            kind: TypedExprKind::FieldGet {
                                target: Box::new(tgt),
                                struct_id: u32::MAX,
                                field_idx: *index,
                                offset: *off,
                            },
                            ty: fty.clone(),
                            span,
                        }
                    } else {
                        self.checker.diags.error(
                            format!("índice de tupla '{}' fuera de rango", index),
                            span,
                        );
                        failed(span)
                    }
                } else {
                    self.checker.diags.error(
                        format!(
                            "acceso '.{}' requiere una tupla, se encontró '{}'",
                            index,
                            self.checker.type_label(&tgt.ty)
                        ),
                        span,
                    );
                    failed(span)
                }
            }
            ExprKind::EnumLit {
                enum_name,
                type_args,
                variant,
                args,
            } => self.check_enum_lit(enum_name, type_args, variant, args, expected, span),
            ExprKind::ListLit(elems) => {
                let hint_elem = match expected {
                    Some(Type::List(inner)) => Some(inner.as_ref()),
                    _ => None,
                };
                let mut typed_elems = Vec::with_capacity(elems.len());
                let mut elem_ty = hint_elem.cloned();
                for el in elems {
                    let te = self.check_expr(el, elem_ty.as_ref());
                    if elem_ty.is_none() {
                        elem_ty = Some(te.ty.clone());
                    } else if let Some(et) = &elem_ty {
                        if !types_compatible(et, &te.ty) {
                            self.checker.diags.error(
                                format!(
                                    "elemento de lista incompatible: se esperaba '{}', se encontró '{}'",
                                    self.checker.type_label(&et),
                                    self.checker.type_label(&te.ty)
                                ),
                                el.span,
                            );
                        }
                    }
                    typed_elems.push(te);
                }
                let final_elem = elem_ty.unwrap_or(Type::I32);
                TypedExpr {
                    kind: TypedExprKind::ListNew {
                        elem_ty: final_elem.clone(),
                        elems: typed_elems,
                    },
                    ty: Type::List(Box::new(final_elem)),
                    span,
                }
            }
            ExprKind::Index { target, index } => {
                let tgt = self.check_expr(target, None);
                let idx = self.check_expr(index, Some(&Type::I32));
                if !types_compatible(&Type::I32, &idx.ty) {
                    self.checker.diags.error(
                        format!(
                            "el índice de lista debe ser 'int', se encontró '{}'",
                            self.checker.type_label(&idx.ty)
                        ),
                        index.span,
                    );
                }
                match tgt.ty.clone() {
                    Type::List(elem_ty) => TypedExpr {
                        kind: TypedExprKind::ListGet {
                            target: Box::new(tgt),
                            index: Box::new(idx),
                            elem_ty: (*elem_ty).clone(),
                        },
                        ty: *elem_ty,
                        span,
                    },
                    other => {
                        self.checker.diags.error(
                            format!("no se puede indexar el tipo '{}'", self.checker.type_label(&other)),
                            span,
                        );
                        failed(span)
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => self.check_match(scrutinee, arms, expected, span),
            ExprKind::Lambda { params, ret, body } => {
                let (known, known_ret) = match expected {
                    Some(Type::Fn { params, ret }) => {
                        (Some(params.iter().cloned().map(Some).collect::<Vec<_>>()), Some((**ret).clone()))
                    }
                    Some(Type::Unknown) => (Some(vec![Some(Type::Unknown); params.len()]), None),
                    _ => (None, None),
                };
                self.check_lambda(params, ret.as_ref(), body, known.as_deref(), known_ret, span)
            }
            ExprKind::Assert { cond, msg } => {
                let c = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &c.ty) {
                    self.checker.diags.error(
                        format!(
                            "'assert' espera condición 'bool', se encontró '{}'",
                            self.checker.type_label(&c.ty)
                        ),
                        cond.span,
                    );
                }
                let msg = match &msg.kind {
                    ExprKind::Str(s) => self.checker.message(s),
                    _ => {
                        self.checker
                            .diags
                            .error("'assert' requiere un literal de cadena como mensaje", msg.span);
                        0
                    }
                };
                TypedExpr {
                    kind: TypedExprKind::Assert {
                        cond: Box::new(c),
                        msg,
                        line: span.line,
                        col: span.col,
                    },
                    ty: Type::Void,
                    span,
                }
            }
            ExprKind::Panic { msg } => {
                let msg = match &msg.kind {
                    ExprKind::Str(s) => self.checker.message(s),
                    _ => {
                        self.checker
                            .diags
                            .error("'panic' requiere un literal de cadena como mensaje", msg.span);
                        0
                    }
                };
                TypedExpr {
                    kind: TypedExprKind::Panic {
                        msg,
                        line: span.line,
                        col: span.col,
                    },
                    ty: Type::Never,
                    span,
                }
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_t = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &cond_t.ty) {
                    self.checker.diags.error(
                        format!(
                            "la condición de 'if' debe ser 'bool', se encontró '{}'",
                            self.checker.type_label(&cond_t.ty)
                        ),
                        cond.span,
                    );
                }
                let then_t = self.check_block_with_expected(then_branch, expected);
                if let Some(else_e) = else_branch {
                    let else_t = self.check_expr(else_e, expected);
                    if let Some(ty) = unify_branch_types(&then_t.ty, &else_t.ty) {
                        TypedExpr {
                            kind: TypedExprKind::If {
                                cond: Box::new(cond_t),
                                then_branch: then_t,
                                else_branch: Some(Box::new(else_t)),
                            },
                            ty,
                            span,
                        }
                    } else {
                        self.checker.diags.error(
                            format!(
                                "las ramas 'if' y 'else' tienen tipos incompatibles: '{}' vs '{}'",
                                self.checker.type_label(&then_t.ty),
                                self.checker.type_label(&else_t.ty)
                            ),
                            span,
                        );
                        TypedExpr {
                            kind: TypedExprKind::If {
                                cond: Box::new(cond_t),
                                then_branch: then_t,
                                else_branch: Some(Box::new(else_t)),
                            },
                            ty: Type::Unknown,
                            span,
                        }
                    }
                } else {
                    if then_t.ty != Type::Void && then_t.ty != Type::Never {
                        self.checker.diags.error(
                            format!(
                                "un 'if' sin 'else' debe evaluar a 'void', se encontró '{}'",
                                self.checker.type_label(&then_t.ty)
                            ),
                            then_branch.span,
                        );
                    }
                    TypedExpr {
                        kind: TypedExprKind::If {
                            cond: Box::new(cond_t),
                            then_branch: then_t,
                            else_branch: None,
                        },
                        ty: Type::Void,
                        span,
                    }
                }
            }
            ExprKind::Block(blk) => {
                let tb = self.check_block_with_expected(blk, expected);
                let ty = tb.ty.clone();
                TypedExpr {
                    kind: TypedExprKind::Block(tb),
                    ty,
                    span,
                }
            }
        }
    }

    /// Nombre de la función genérica a la que se refiere `expr`, si es una.
    fn generic_fn_name(&self, expr: &Expr) -> Option<String> {
        let name = match &expr.kind {
            ExprKind::Var(n) if self.lookup_local(n).is_none() => n.clone(),
            ExprKind::FieldAccess { target, field } => {
                let ExprKind::Var(alias) = &target.kind else {
                    return None;
                };
                if self.lookup_local(alias).is_some() {
                    return None;
                }
                let syms = self.checker.module_aliases.get(&expr.span.file_id)?.get(alias)?;
                syms.get(field)?.1.clone()
            }
            _ => return None,
        };
        let taken = self.checker.globals_map.contains_key(&name) || self.checker.func_sigs.contains_key(&name);
        (!taken && self.checker.generic_funcs.contains_key(&name)).then_some(name)
    }

    /// Una función genérica usada como valor. Sus tipos salen del tipo que se espera ahí.
    fn generic_fn_value(&mut self, name: &str, expected: Option<&Type>, span: Span) -> TypedExpr {
        let failed = TypedExpr {
            kind: TypedExprKind::I32Const(0),
            ty: Type::Never,
            span,
        };
        let decl = self.checker.generic_funcs[name].clone();
        let mut bindings = HashMap::new();
        if let Some(Type::Fn { params, ret }) = expected {
            for (p, a) in decl.params.iter().zip(params) {
                self.checker.unify_type_pattern(&p.ty, a, p.span, &decl.type_params, &mut bindings);
            }
            self.checker.unify_type_pattern(&decl.ret, ret, decl.span, &decl.type_params, &mut bindings);
        }
        let args: Option<Vec<Type>> = decl.type_params.iter().map(|tp| bindings.get(tp).cloned()).collect();
        let Some(args) = args else {
            self.checker.diags.error_with_hint(
                format!("no se sabe con qué tipos usar la función genérica '{}'", source_name(name)),
                span,
                "indica el tipo de la función, por ejemplo 'let f: fn(int) -> int = ...', o usa '|x: int| ...'",
            );
            return failed;
        };
        let Some(sig) = self.checker.instantiate_func(name, args, span) else {
            return failed;
        };
        let table_idx = self.checker.intern_named_fn_wrapper(&sig);
        TypedExpr {
            kind: TypedExprKind::ClosureNew {
                table_idx,
                captures: Vec::new(),
            },
            ty: Type::Fn {
                params: sig.params,
                ret: Box::new(sig.ret),
            },
            span,
        }
    }

    fn check_call(
        &mut self,
        callee: &Expr,
        type_args: &[TypeName],
        args: &[Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        // Llamada cualificada `alias.fn(...)`
        let direct_name = match &callee.kind {
            ExprKind::Var(n) => Some(n.clone()),
            ExprKind::FieldAccess { target, field } => {
                if let ExprKind::Var(alias) = &target.kind {
                    if self.checker.is_module_alias(alias, span)
                        && self.lookup_local(alias).is_none()
                    {
                        let qual = format!("{}.{}", alias, field);
                        let Some(name) = self.checker.resolve_qualified_name(&qual, span) else {
                            return self.fail_with(args, span);
                        };
                        Some(name)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        // Una variable local que contiene una función oculta a la función global del
        // mismo nombre. Una local de otro tipo (`let len = len(xs)`) no la oculta.
        let direct_name = direct_name.filter(|n| {
            !matches!(self.lookup_local(n), Some(LocalBinding { ty: Type::Fn { .. }, .. }))
        });

        if let Some(name) = direct_name {
            // Las funciones auxiliares, y los módulos que no ven una función del programa con el
            // mismo nombre, usan la del lenguaje.
            let forced = name.strip_prefix(loader::INTRINSIC_PREFIX);
            if forced.is_some() || span.file_id == BUILTIN_FILE {
                let name = forced.unwrap_or(&name);
                if let Some(intr) = Intrinsic::from_name(name) {
                    return self.check_intrinsic(intr, name, args, span);
                }
            }
            // Una lista estática por cada tipo concreto. Permite reencontrar un valor cuyo tipo se
            // había perdido, sin conversiones: con otro tipo, es otra lista.
            if let ("app_slot", [ty]) = (name.as_str(), type_args)
                && self.checker.std_files.contains(&span.file_id)
            {
                let ty = self.checker.resolve_type(ty, span);
                let pool = &mut self.checker.string_pool;
                let ptr = *self.checker.type_slots.entry(ty.clone()).or_insert_with(|| pool.alloc_empty_list());
                return TypedExpr { kind: TypedExprKind::I32Const(ptr as i32), ty: Type::List(Box::new(ty)), span };
            }
            if let Some(sig) = self.checker.func_sigs.get(&name).cloned() {
                self.checker.restrict_import(sig.func_idx, span);
                return self.finish_direct_call(&name, sig, args, span);
            }

            if let Some(gdecl) = self.checker.generic_funcs.get(&name).cloned() {
                let mut bindings: HashMap<String, Type> = HashMap::new();
                if !type_args.is_empty() {
                    for (tp, ta) in gdecl.type_params.iter().zip(type_args) {
                        bindings.insert(tp.clone(), self.checker.resolve_type(ta, span));
                    }
                }
                let mut pre_args: Vec<Option<TypedExpr>> = vec![None; args.len()];
                // Tipo de un parámetro con lo inferido hasta el momento.
                let param_type = |checker: &mut Checker, ty: &TypeName, span: Span, bindings: &HashMap<String, Type>| {
                    let env = gdecl
                        .type_params
                        .iter()
                        .map(|tp| (tp.clone(), bindings.get(tp).cloned().unwrap_or(Type::I32)))
                        .collect();
                    let saved_env = std::mem::replace(&mut checker.type_env, env);
                    let ty = checker.resolve_type(ty, span);
                    checker.type_env = saved_env;
                    ty
                };
                // Paso 1: chequear lo que tiene tipo propio para inferir parámetros de tipo
                let generic_fns: Vec<bool> =
                    args.iter().map(|a| self.generic_fn_name(a).is_some()).collect();
                for (i, arg) in args.iter().enumerate() {
                    if !matches!(arg.kind, ExprKind::Lambda { .. }) && !generic_fns[i] {
                        // Si ya se conoce el tipo, `None` y `[]` lo toman de ahí.
                        let exp = gdecl
                            .params
                            .get(i)
                            .filter(|p| !mentions_unbound(&p.ty, &gdecl.type_params, &bindings))
                            .map(|p| param_type(self.checker, &p.ty, p.span, &bindings));
                        let te = self.check_expr(arg, exp.as_ref());
                        if let Some(param) = gdecl.params.get(i) {
                            self.checker.unify_type_pattern(&param.ty, &te.ty, param.span, &gdecl.type_params, &mut bindings);
                        }
                        pre_args[i] = Some(te);
                    }
                }
                // Paso 2: chequear las lambdas y funciones genéricas con lo inferido hasta el momento
                let mut typed_args = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    if let Some(te) = pre_args[i].take() {
                        typed_args.push(te);
                        continue;
                    }
                    let param = gdecl.params.get(i);
                    let te = match (&arg.kind, param.map(|p| &p.ty)) {
                        // La lambda recibe lo que ya se sabe; lo que falte lo decide ella.
                        (ExprKind::Lambda { params, ret, body }, Some(TypeName::Fn { params: want, ret: want_ret })) => {
                            // Lo que los argumentos no dicen puede decirlo el sitio donde va el
                            // resultado: `[TableColumn<T>]` da el `T` de cada columna.
                            let mut from_use = bindings.clone();
                            if let Some(expected) = expected {
                                self.checker.unify_type_pattern(&gdecl.ret, expected, span, &gdecl.type_params, &mut from_use);
                            }
                            let mut known = |ty: &TypeName, bindings: &HashMap<String, Type>| {
                                (!mentions_unbound(ty, &gdecl.type_params, bindings))
                                    .then(|| param_type(self.checker, ty, arg.span, bindings))
                            };
                            let known_params: Vec<_> = want.iter().map(|ty| known(ty, &from_use)).collect();
                            let known_ret = known(want_ret, &bindings);
                            self.check_lambda(params, ret.as_ref(), body, Some(&known_params), known_ret, arg.span)
                        }
                        _ => {
                            let exp = param.map(|p| param_type(self.checker, &p.ty, p.span, &bindings));
                            self.check_expr(arg, exp.as_ref())
                        }
                    };
                    if let Some(param) = param {
                        self.checker.unify_type_pattern(&param.ty, &te.ty, param.span, &gdecl.type_params, &mut bindings);
                    }
                    typed_args.push(te);
                }

                let final_type_args: Vec<Type> = gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect();
                let from_std = self.checker.std_files.contains(&gdecl.span.file_id);
                let run = if from_std && source_name(&name) == "app_run_fx" { self.checker.run_with_parts() } else { None };
                let target = run.unwrap_or(&name).to_string();
                // El estado `S` de `app_part<P, S, G>`.
                let part_state = if from_std && source_name(&name) == "app_part" { final_type_args.get(1).cloned() } else { None };
                if let Some(sig) = self.checker.instantiate_func(&target, final_type_args, span) {
                    if typed_args.len() != sig.params.len() {
                        let hint = hints::usage(source_name(&name), sig.params.len());
                        self.checker.error_maybe_hint(
                            format!(
                                "la función '{}' espera {} argumento(s), se recibieron {}",
                                source_name(&name),
                                sig.params.len(),
                                typed_args.len()
                            ),
                            span,
                            hint,
                        );
                    }
                    for (i, (ta, exp)) in typed_args.iter().zip(&sig.params).enumerate() {
                        if !types_compatible(exp, &ta.ty) {
                            self.checker.argument_error(&name, &sig.params, i, &ta.ty, args[i].span);
                        }
                    }
                    let from_user = !self.checker.std_files.contains(&span.file_id);
                    let is_run = from_std && matches!(source_name(&name), "app_run" | "app_run_fx");
                    let place = |i: usize| args.get(i).map_or(span, |a| a.span);
                    if is_run && from_user {
                        if let Some(model) = typed_args.get(1) {
                            self.warn_ref_in_model(&model.ty, false, place(1));
                        }
                    }
                    if let Some(state) = part_state.filter(|_| from_user) {
                        self.warn_ref_in_model(&state, true, place(0));
                    }
                    return TypedExpr {
                        kind: TypedExprKind::Call {
                            func_idx: sig.func_idx,
                            args: typed_args,
                        },
                        ty: sig.ret,
                        span,
                    };
                }
                // Ya se informó del motivo; `Never` evita errores en cadena.
                return TypedExpr {
                    kind: TypedExprKind::I32Const(0),
                    ty: Type::Never,
                    span,
                };
            }

            if let Some(intr) = Intrinsic::from_name(&name).filter(|_| !name.starts_with("__rt_")) {
                return self.check_intrinsic(intr, &name, args, span);
            }
        }

        let callee_t = self.check_expr(callee, None);
        match callee_t.ty.clone() {
            Type::Fn { params, ret } => {
                if args.len() != params.len() {
                    self.checker.diags.error(
                        format!(
                            "la clausura espera {} argumento(s), se recibieron {}",
                            params.len(),
                            args.len()
                        ),
                        span,
                    );
                }
                let mut typed_args = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let exp = params.get(i);
                    let ta = self.check_expr(arg, exp);
                    if let Some(e) = exp {
                        if !types_compatible(e, &ta.ty) {
                            self.checker.diags.error(
                                format!(
                                    "argumento {} de clausura: se esperaba '{}', se encontró '{}'",
                                    i + 1,
                                    self.checker.type_label(&e),
                                    self.checker.type_label(&ta.ty)
                                ),
                                arg.span,
                            );
                        }
                    }
                    typed_args.push(ta);
                }
                TypedExpr {
                    kind: TypedExprKind::CallIndirect {
                        callee: Box::new(callee_t),
                        args: typed_args,
                        param_tys: params,
                        ret_ty: (*ret).clone(),
                    },
                    ty: *ret,
                    span,
                }
            }
            other => {
                self.checker.diags.error(
                    format!("'{}' no es invocable", self.checker.type_label(&other)),
                    callee.span,
                );
                self.fail_with(args, span)
            }
        }
    }

    /// Un extremo de `for i in a..b`.
    fn check_range_end(&mut self, e: &Expr) -> TypedExpr {
        let te = self.check_expr(e, Some(&Type::I32));
        if !types_compatible(&Type::I32, &te.ty) {
            let ty = self.checker.type_label(&te.ty);
            self.checker.diags.error(format!("un rango va de 'int' a 'int', se encontró '{}'", ty), e.span);
        }
        te
    }

    /// Para algo que ya dio un error: lo que lleva dentro puede tener otros propios.
    fn fail_with<'e>(&mut self, inner: impl IntoIterator<Item = &'e Expr>, span: Span) -> TypedExpr {
        for e in inner {
            self.check_expr(e, Some(&Type::Unknown));
        }
        failed(span)
    }

    fn finish_direct_call(
        &mut self,
        name: &str,
        sig: FuncSig,
        args: &[Expr],
        span: Span,
    ) -> TypedExpr {
        if args.len() != sig.params.len() {
            let hint = hints::usage(source_name(name), sig.params.len());
            self.checker.error_maybe_hint(
                format!(
                    "la función '{}' espera {} argumento(s), se recibieron {}",
                    source_name(name),
                    sig.params.len(),
                    args.len()
                ),
                span,
                hint,
            );
        }
        let mut typed_args = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let exp = sig.params.get(i);
            let ta = self.check_expr(arg, exp);
            if let Some(e) = exp {
                if !types_compatible(e, &ta.ty) {
                    self.checker.argument_error(name, &sig.params, i, &ta.ty, arg.span);
                }
            }
            typed_args.push(ta);
        }
        self.check_task_work(name, &typed_args);
        TypedExpr {
            kind: TypedExprKind::Call {
                func_idx: sig.func_idx,
                args: typed_args,
            },
            ty: sig.ret,
            span,
        }
    }

    /// Una tarea de `std/task` corre con su propia memoria: allí no existen las variables que
    /// capture una lambda, ni se sabe qué función guarda una variable.
    fn check_task_work(&mut self, name: &str, args: &[TypedExpr]) {
        if !matches!(source_name(name), "task_run" | "task_run_progress" | "task_run_file")
            || !self.checker.imports.iter().any(|i| i.module == "rt" && i.field == "task_result")
        {
            return;
        }
        let Some(work) = args.get(1).filter(|a| matches!(a.ty, Type::Fn { .. })) else { return };
        let why = match &work.kind {
            TypedExprKind::ClosureNew { captures, .. } if captures.is_empty() => return,
            TypedExprKind::ClosureNew { .. } => "la función de una tarea no puede usar variables de fuera",
            _ => "la función de una tarea debe escribirse en la propia llamada",
        };
        self.checker.diags.error_with_hint(
            why,
            work.span,
            "pon el nombre de una función y pásale los datos en el texto de entrada, por ejemplo como JSON",
        );
    }

    fn check_intrinsic(
        &mut self,
        intr: Intrinsic,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> TypedExpr {
        match intr {
            Intrinsic::CmdSetHtml => self.checker.restrict(Permission::Html, name, span),
            Intrinsic::MemLoadI32 | Intrinsic::MemStoreI32 | Intrinsic::MemLoadU8 | Intrinsic::MemStoreU8 => {
                self.checker.restrict(Permission::Memory, name, span);
            }
            _ => {}
        }
        match intr {
            Intrinsic::ListLen => {
                if args.len() != 1 {
                    self.checker.diags.error("'len' espera 1 argumento", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::I32,
                        span,
                    };
                }
                let a0 = self.check_expr(&args[0], None);
                if !matches!(a0.ty, Type::List(_)) {
                    self.checker.diags.error(
                        format!("'len' espera una lista, se encontró '{}'", self.checker.type_label(&a0.ty)),
                        args[0].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![a0],
                    },
                    ty: Type::I32,
                    span,
                };
            }
            Intrinsic::ListPush => {
                if args.len() != 2 {
                    self.checker
                        .diags
                        .error("'push' espera 2 argumentos (lista, valor)", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => Some(inner.as_ref().clone()),
                    other => {
                        self.checker.diags.error(
                            format!("'push' espera una lista, se encontró '{}'", self.checker.type_label(&other)),
                            args[0].span,
                        );
                        None
                    }
                };
                let val_e = self.check_expr(&args[1], elem_ty.as_ref());
                if let Some(et) = elem_ty {
                    if !types_compatible(&et, &val_e.ty) {
                        self.checker.diags.error(
                            format!(
                                "'push' tipo incompatible: se esperaba '{}', se encontró '{}'",
                                self.checker.type_label(&et),
                                self.checker.type_label(&val_e.ty)
                            ),
                            args[1].span,
                        );
                    }
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, val_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListSetAt => {
                if args.len() != 3 {
                    self.checker
                        .diags
                        .error("'set_at' espera 3 argumentos (lista, indice, valor)", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let idx_e = self.check_expr(&args[1], Some(&Type::I32));
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => Some(inner.as_ref().clone()),
                    other => {
                        self.checker.diags.error(
                            format!(
                                "'set_at' espera una lista, se encontró '{}'",
                                self.checker.type_label(&other)
                            ),
                            args[0].span,
                        );
                        None
                    }
                };
                let val_e = self.check_expr(&args[2], elem_ty.as_ref());
                if let Some(et) = elem_ty {
                    if !types_compatible(&et, &val_e.ty) {
                        self.checker.diags.error(
                            format!(
                                "'set_at' tipo incompatible: se esperaba '{}', se encontró '{}'",
                                self.checker.type_label(&et),
                                self.checker.type_label(&val_e.ty)
                            ),
                            args[2].span,
                        );
                    }
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, idx_e, val_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListPop => {
                if args.len() != 1 {
                    self.checker
                        .diags
                        .error("'pop' espera 1 argumento (lista)", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Option(Box::new(Type::I32)),
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => inner.as_ref().clone(),
                    other => {
                        self.checker.diags.error(
                            format!("'pop' espera una lista, se encontró '{}'", self.checker.type_label(&other)),
                            args[0].span,
                        );
                        Type::Unknown
                    }
                };
                self.checker.string_pool.intern_none_sentinel();
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e],
                    },
                    ty: Type::Option(Box::new(elem_ty)),
                    span,
                };
            }
            Intrinsic::ListRemoveAt => {
                if args.len() != 2 {
                    self.checker
                        .diags
                        .error("'remove_at' espera 2 argumentos (lista, indice)", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                if !matches!(list_e.ty, Type::List(_)) {
                    self.checker.diags.error(
                        format!(
                            "'remove_at' espera una lista, se encontró '{}'",
                            self.checker.type_label(&list_e.ty)
                        ),
                        args[0].span,
                    );
                }
                let idx_e = self.check_expr(&args[1], Some(&Type::I32));
                if !types_compatible(&Type::I32, &idx_e.ty) {
                    self.checker.diags.error(
                        format!(
                            "el índice en 'remove_at' debe ser 'int', se encontró '{}'",
                            self.checker.type_label(&idx_e.ty)
                        ),
                        args[1].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, idx_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListClear => {
                if args.len() != 1 {
                    self.checker
                        .diags
                        .error("'clear_list' espera 1 argumento (lista)", span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                if !matches!(list_e.ty, Type::List(_)) {
                    self.checker.diags.error(
                        format!(
                            "'clear_list' espera una lista, se encontró '{}'",
                            self.checker.type_label(&list_e.ty)
                        ),
                        args[0].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            _ => {}
        }

        let (param_tys, ret_ty): (&[Type], Type) = match intr {
            Intrinsic::StrLen => (&[Type::Str], Type::I32),
            Intrinsic::StrByte => (&[Type::Str, Type::I32], Type::I32),
            Intrinsic::StrSlice => (&[Type::Str, Type::I32, Type::I32], Type::Str),
            Intrinsic::StrIndexOf => (&[Type::Str, Type::Str], Type::I32),
            Intrinsic::StrConcat => (&[Type::List(Box::new(Type::Str))], Type::Str),
            Intrinsic::StrNew => (&[Type::I32], Type::Str),
            Intrinsic::StrPut => (&[Type::Str, Type::I32, Type::Str], Type::Void),
            Intrinsic::StrContains => (&[Type::Str, Type::Str], Type::Bool),
            Intrinsic::StrStartsWith => (&[Type::Str, Type::Str], Type::Bool),
            Intrinsic::StrTrim => (&[Type::Str], Type::Str),
            Intrinsic::StrToInt => {
                self.checker.string_pool.intern_none_sentinel();
                (&[Type::Str], Type::Option(Box::new(Type::I32)))
            }
            Intrinsic::StrToFloat => (&[Type::Str], Type::Option(Box::new(Type::F64))),
            Intrinsic::CharToStr => (&[Type::I32], Type::Str),
            Intrinsic::IntToStr => (&[Type::I32], Type::Str),
            Intrinsic::FloatToStr => (&[Type::F64], Type::Str),
            Intrinsic::MemLoadI32 => (&[Type::I32], Type::I32),
            Intrinsic::MemStoreI32 => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::MemLoadU8 => (&[Type::I32], Type::I32),
            Intrinsic::MemStoreU8 => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::AbsF64 => (&[Type::F64], Type::F64),
            Intrinsic::SqrtF64 => (&[Type::F64], Type::F64),
            Intrinsic::FloorF64 => (&[Type::F64], Type::F64),
            Intrinsic::CeilF64 => (&[Type::F64], Type::F64),
            Intrinsic::RoundF64 => (&[Type::F64], Type::F64),
            Intrinsic::TruncF64 => (&[Type::F64], Type::F64),
            Intrinsic::MinF64 => (&[Type::F64, Type::F64], Type::F64),
            Intrinsic::MaxF64 => (&[Type::F64, Type::F64], Type::F64),
            Intrinsic::ArenaMark => (&[], Type::I32),
            Intrinsic::ArenaReset => (&[Type::I32], Type::Void),
            Intrinsic::ArenaUseTemp => (&[], Type::Void),
            Intrinsic::ArenaUseMain => (&[], Type::Void),
            Intrinsic::ArenaResetTemp => (&[], Type::Void),
            Intrinsic::ArenaUsed => (&[], Type::I32),
            Intrinsic::ArenaTempUsed => (&[], Type::I32),
            Intrinsic::CmdBegin => (&[], Type::Void),
            Intrinsic::CmdSetText => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetInt => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::CmdSetHtml => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdAddClass => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdRemoveClass => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetAttr => (&[Type::I32, Type::Str, Type::Str], Type::Void),
            Intrinsic::CmdRemoveAttr => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetPropValue => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetStyle => (&[Type::I32, Type::Str, Type::Str], Type::Void),
            Intrinsic::CmdClear => (&[Type::I32], Type::Void),
            Intrinsic::CmdCreateAppendText => {
                (&[Type::I32, Type::Str, Type::Str, Type::Str], Type::Void)
            }
            Intrinsic::CmdFlush => (&[], Type::Void),
            Intrinsic::ListLen
            | Intrinsic::ListPush
            | Intrinsic::ListSetAt
            | Intrinsic::ListPop
            | Intrinsic::ListRemoveAt
            | Intrinsic::ListClear => unreachable!(),
        };

        if args.len() != param_tys.len() {
            self.checker.diags.error(
                format!(
                    "el intrínseco '{}' espera {} argumento(s), se recibieron {}",
                    source_name(name),
                    param_tys.len(),
                    args.len()
                ),
                span,
            );
        }
        let mut typed_args = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let exp = param_tys.get(i);
            let ta = self.check_expr(arg, exp);
            if let Some(e) = exp {
                if !types_compatible(e, &ta.ty) {
                    self.checker.diags.error(
                        format!(
                            "argumento {} de '{}': se esperaba '{}', se encontró '{}'",
                            i + 1,
                            source_name(name),
                            self.checker.type_label(&e),
                            self.checker.type_label(&ta.ty)
                        ),
                        arg.span,
                    );
                }
            }
            typed_args.push(ta);
        }
        let lowered = match intr {
            Intrinsic::StrToFloat => Some(STR_TO_FLOAT),
            Intrinsic::StrConcat => Some(STR_CONCAT),
            _ => None,
        };
        if let Some(src) = lowered {
            return TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(src).func_idx,
                    args: typed_args,
                },
                ty: ret_ty,
                span,
            };
        }
        TypedExpr {
            kind: TypedExprKind::IntrinsicCall {
                intrinsic: intr,
                args: typed_args,
            },
            ty: ret_ty,
            span,
        }
    }

    fn check_struct_lit(
        &mut self,
        raw_name: &str,
        type_args: &[TypeName],
        spread: Option<&Expr>,
        fields: &[(String, Expr)],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        let inner = || fields.iter().map(|(_, e)| e).chain(spread);
        let Some(name) = self.checker.resolve_qualified_name(raw_name, span) else {
            return self.fail_with(inner(), span);
        };
        // Campos ya comprobados al deducir los tipos de un genérico, para no repetirlos.
        let mut checked: HashMap<&str, TypedExpr> = HashMap::new();
        let sid = if let Some(&id) = self.checker.struct_map.get(&name) {
            id
        } else if let Some(gdecl) = self.checker.generic_structs.get(&name).cloned() {
            let concrete_args = if !type_args.is_empty() {
                type_args
                    .iter()
                    .map(|t| self.checker.resolve_type(t, span))
                    .collect()
            } else if let Some(args) = expected.and_then(|ty| self.checker.generic_args(&name, ty, span)) {
                args
            } else {
                let mut bindings = HashMap::new();
                for (fname, fexpr) in fields {
                    let errors_before = self.checker.diags.items().len();
                    let te = self.check_expr(fexpr, None);
                    if let Some(fdef) = gdecl.fields.iter().find(|f| &f.name == fname) {
                        self.checker.unify_type_pattern(&fdef.ty, &te.ty, fdef.span, &gdecl.type_params, &mut bindings);
                    }
                    if self.checker.diags.items().len() > errors_before {
                        // Con el tipo ya conocido puede ser correcto; si no, vuelve a salir.
                        bindings.retain(|_, ty| *ty != Type::Unknown);
                        self.checker.diags.truncate(errors_before);
                    } else {
                        checked.insert(fname, te);
                    }
                }
                // Lo que los campos escritos no dicen lo dice el valor de `..`.
                if let Some(spread) = spread
                    && gdecl.type_params.iter().any(|tp| !bindings.contains_key(tp))
                {
                    let errors_before = self.checker.diags.items().len();
                    let te = self.check_expr(spread, None);
                    let clean = self.checker.diags.items().len() == errors_before;
                    self.checker.diags.truncate(errors_before);
                    if clean && let Some(args) = self.checker.generic_args(&name, &te.ty, span) {
                        for (tp, ty) in gdecl.type_params.iter().zip(args) {
                            bindings.entry(tp.clone()).or_insert(ty);
                        }
                    }
                }
                gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect()
            };
            match self.checker.instantiate_struct(&name, concrete_args, span) {
                Some(id) => id,
                None => return self.fail_with(inner(), span),
            }
        } else {
            self.checker.error_unknown("struct desconocido", raw_name, span, None);
            return self.fail_with(inner(), span);
        };

        let layout = self.checker.structs[sid as usize].clone();
        let spread_t = spread.map(|s| {
            let se = self.check_expr(s, Some(&Type::Struct(sid)));
            if !types_compatible(&Type::Struct(sid), &se.ty) {
                self.checker.diags.error(
                    format!(
                        "spread '..' esperaba '{}', se encontró '{}'",
                        source_name(raw_name),
                        self.checker.type_label(&se.ty)
                    ),
                    s.span,
                );
            }
            se
        });

        // Los campos se evalúan en el orden en que se escriben y se guardan en el de la
        // declaración: si no coinciden, pasan antes por variables temporales.
        let position = |name: &str| layout.fields.iter().position(|(n, _, _)| n == name);
        let in_order = fields.is_sorted_by_key(|(n, _)| position(n));
        let mut early = Vec::new();
        let mut provided: HashMap<String, TypedExpr> = HashMap::new();
        for (fname, fexpr) in fields {
            let expected_ty = layout
                .fields
                .iter()
                .find(|(n, _, _)| n == fname)
                .map(|(_, t, _)| t.clone());
            let val_t = match checked.remove(fname.as_str()) {
                Some(te) if Some(&te.ty) == expected_ty.as_ref() => te,
                _ => self.check_expr(fexpr, expected_ty.as_ref()),
            };
            if let Some(exp) = &expected_ty {
                if !types_compatible(exp, &val_t.ty) {
                    self.checker.diags.error(
                        format!(
                            "campo '{}.{}': se esperaba '{}', se encontró '{}'",
                            source_name(raw_name),
                            fname,
                            self.checker.type_label(&exp),
                            self.checker.type_label(&val_t.ty)
                        ),
                        fexpr.span,
                    );
                }
            } else {
                self.checker.diags.error(
                    format!("el struct '{}' no tiene campo '{}'", source_name(raw_name), fname),
                    fexpr.span,
                );
            }
            let constant = matches!(
                val_t.kind,
                TypedExprKind::I32Const(_)
                    | TypedExprKind::I64Const(_)
                    | TypedExprKind::F32Const(_)
                    | TypedExprKind::F64Const(_)
                    | TypedExprKind::StrPtr(_)
            );
            let val_t = if in_order || constant || val_t.ty == Type::Void {
                val_t
            } else {
                let (ty, span) = (val_t.ty.clone(), val_t.span);
                let idx = self.alloc_temp("__field", ty.clone());
                early.push(TypedStmt::LocalSet {
                    idx,
                    value: val_t,
                    span,
                });
                TypedExpr {
                    kind: TypedExprKind::LocalGet(idx),
                    ty,
                    span,
                }
            };
            provided.insert(fname.clone(), val_t);
        }

        let spread_local = spread_t
            .as_ref()
            .map(|_| self.alloc_temp("__spread", Type::Struct(sid)));

        let mut out_fields = Vec::with_capacity(layout.fields.len());
        for (fidx, (fname, fty, offset)) in layout.fields.iter().enumerate() {
            if let Some(expr) = provided.remove(fname) {
                out_fields.push((*offset, fty.clone(), expr));
            } else if let Some(sloc) = spread_local {
                out_fields.push((
                    *offset,
                    fty.clone(),
                    TypedExpr {
                        kind: TypedExprKind::FieldGet {
                            target: Box::new(TypedExpr {
                                kind: TypedExprKind::LocalGet(sloc),
                                ty: Type::Struct(sid),
                                span,
                            }),
                            struct_id: sid,
                            field_idx: fidx as u32,
                            offset: *offset,
                        },
                        ty: fty.clone(),
                        span,
                    },
                ));
            } else {
                self.checker.diags.error_with_hint(
                    format!("falta el campo '{}' al construir '{}'", fname, source_name(raw_name)),
                    span,
                    format!(
                        "es de tipo `{}`; para copiar los demás campos de otro valor escribe antes `..otro`",
                        self.checker.type_label(fty)
                    ),
                );
            }
        }

        let new_expr = TypedExpr {
            kind: TypedExprKind::StructNew {
                struct_id: sid,
                size: layout.size,
                fields: out_fields,
            },
            ty: Type::Struct(sid),
            span,
        };

        let mut stmts = Vec::new();
        if let (Some(st), Some(sloc)) = (spread_t, spread_local) {
            stmts.push(TypedStmt::LocalSet {
                idx: sloc,
                value: st,
                span,
            });
        }
        stmts.append(&mut early);
        if stmts.is_empty() {
            return new_expr;
        }
        TypedExpr {
            kind: TypedExprKind::Block(TypedBlock {
                stmts,
                tail: Some(Box::new(new_expr)),
                ty: Type::Struct(sid),
            }),
            ty: Type::Struct(sid),
            span,
        }
    }

    fn check_enum_lit(
        &mut self,
        raw_enum_name: &str,
        type_args: &[TypeName],
        variant: &str,
        args: &[Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        if raw_enum_name == "Option" {
            match variant {
                "None" => {
                    let inner = match expected {
                        Some(Type::Option(t)) => (**t).clone(),
                        _ => Type::I32,
                    };
                    let ptr = self.checker.string_pool.intern_none_sentinel();
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(ptr as i32),
                        ty: Type::Option(Box::new(inner)),
                        span,
                    };
                }
                "Some" => {
                    let hint = match expected {
                        Some(Type::Option(t)) => Some(t.as_ref()),
                        _ => None,
                    };
                    let val = self.check_expr(&args[0], hint);
                    let vty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 1,
                            size: 16,
                            fields: vec![(8, vty.clone(), val)],
                        },
                        ty: Type::Option(Box::new(vty)),
                        span,
                    };
                }
                _ => {}
            }
        }

        if raw_enum_name == "Result" {
            match variant {
                "Ok" => {
                    let (ok_hint, err_ty) = match expected {
                        Some(Type::Result(ok, err)) => (Some(ok.as_ref()), (**err).clone()),
                        _ => (None, Type::I32),
                    };
                    let val = self.check_expr(&args[0], ok_hint);
                    let ok_ty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 0,
                            size: 16,
                            fields: vec![(8, ok_ty.clone(), val)],
                        },
                        ty: Type::Result(Box::new(ok_ty), Box::new(err_ty)),
                        span,
                    };
                }
                "Err" => {
                    let (ok_ty, err_hint) = match expected {
                        Some(Type::Result(ok, err)) => ((**ok).clone(), Some(err.as_ref())),
                        _ => (Type::I32, None),
                    };
                    let val = self.check_expr(&args[0], err_hint);
                    let err_ty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 1,
                            size: 16,
                            fields: vec![(8, err_ty.clone(), val)],
                        },
                        ty: Type::Result(Box::new(ok_ty), Box::new(err_ty)),
                        span,
                    };
                }
                _ => {}
            }
        }

        let Some(enum_name) = self.checker.resolve_qualified_name(raw_enum_name, span) else {
            return self.fail_with(args, span);
        };
        let eid = if let Some(&id) = self.checker.enum_map.get(&enum_name) {
            id
        } else if let Some(gdecl) = self.checker.generic_enums.get(&enum_name).cloned() {
            let concrete_args = if !type_args.is_empty() {
                type_args
                    .iter()
                    .map(|t| self.checker.resolve_type(t, span))
                    .collect()
            } else if let Some(Type::Enum(exp_eid)) = expected {
                let mut bindings = HashMap::new();
                if let Some(vdef) = gdecl.variants.iter().find(|v| v.name == variant) {
                    for (arg, fty) in args.iter().zip(&vdef.fields) {
                        let te = self.check_expr(arg, None);
                        self.checker.unify_type_pattern(fty, &te.ty, vdef.span, &gdecl.type_params, &mut bindings);
                    }
                }
                if !bindings.is_empty() {
                    gdecl
                        .type_params
                        .iter()
                        .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                        .collect()
                } else {
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: gdecl
                                .variants
                                .iter()
                                .position(|v| v.name == variant)
                                .unwrap_or(0) as u32,
                            size: 16,
                            fields: Vec::new(),
                        },
                        ty: Type::Enum(*exp_eid),
                        span,
                    };
                }
            } else {
                let mut bindings = HashMap::new();
                if let Some(vdef) = gdecl.variants.iter().find(|v| v.name == variant) {
                    for (arg, fty) in args.iter().zip(&vdef.fields) {
                        let te = self.check_expr(arg, None);
                        self.checker.unify_type_pattern(fty, &te.ty, vdef.span, &gdecl.type_params, &mut bindings);
                    }
                }
                gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect()
            };
            match self.checker.instantiate_enum(&enum_name, concrete_args, span) {
                Some(id) => id,
                None => return self.fail_with(args, span),
            }
        } else {
            self.checker.error_unknown("enum desconocido", raw_enum_name, span, None);
            return self.fail_with(args, span);
        };

        let layout = self.checker.enums[eid as usize].clone();
        let Some(vlayout) = layout.variants.iter().find(|v| v.name == variant) else {
            let names: Vec<&str> = layout.variants.iter().map(|v| v.name.as_str()).collect();
            self.checker.diags.error_with_hint(
                format!("el enum '{}' no tiene variante '{}'", source_name(raw_enum_name), variant),
                span,
                match hints::closest(variant, names.iter().copied()) {
                    Some(near) => format!("¿querías decir `{}`?", near),
                    None => format!("sus variantes son: {}", names.join(", ")),
                },
            );
            return TypedExpr { ty: Type::Enum(eid), ..self.fail_with(args, span) };
        };
        if args.len() != vlayout.fields.len() {
            self.checker.diags.error(
                format!(
                    "'{}::{}' espera {} argumento(s), se recibieron {}",
                    source_name(raw_enum_name),
                    variant,
                    vlayout.fields.len(),
                    args.len()
                ),
                span,
            );
        }
        let mut fields = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let expected_f = vlayout.fields.get(i);
            let ta = self.check_expr(arg, expected_f.map(|(t, _)| t));
            if let Some((fty, off)) = expected_f {
                if !types_compatible(fty, &ta.ty) {
                    self.checker.diags.error(
                        format!(
                            "argumento {} de '{}::{}': se esperaba '{}', se encontró '{}'",
                            i + 1,
                            source_name(raw_enum_name),
                            variant,
                            self.checker.type_label(&fty),
                            self.checker.type_label(&ta.ty)
                        ),
                        arg.span,
                    );
                }
                fields.push((*off, fty.clone(), ta));
            }
        }
        TypedExpr {
            kind: TypedExprKind::TagNew {
                tag: vlayout.tag,
                size: vlayout.size,
                fields,
            },
            ty: Type::Enum(eid),
            span,
        }
    }

    fn compile_pattern(
        &mut self,
        pat: &Pattern,
        ty: &Type,
        path: Vec<u32>,
        gc_path: Vec<GcPathStep>,
        checks: &mut Vec<TypedMatchCheck>,
        bindings: &mut Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>,
        span: Span,
    ) -> Option<u32> {
        match pat {
            Pattern::Wildcard => None,
            Pattern::Or(_) => unreachable!("lo separa expand_pattern"),
            Pattern::Bind(name) => {
                if name != "_" {
                    // En `A(x) | B(x)` todas las alternativas usan la misma variable.
                    let shared = self.scopes.last().and_then(|s| s.get(name)).cloned();
                    let idx = match shared {
                        Some(b) if b.ty == *ty => b.idx,
                        Some(b) => {
                            self.checker.diags.error(
                                format!(
                                    "'{}' tiene tipos distintos en este patrón: '{}' y '{}'",
                                    name,
                                    self.checker.type_label(&b.ty),
                                    self.checker.type_label(ty)
                                ),
                                span,
                            );
                            b.idx
                        }
                        None => self.alloc_local(name.clone(), false, ty.clone()),
                    };
                    bindings.push((idx, ty.clone(), path, gc_path));
                }
                None
            }
            Pattern::Int(v) => {
                if *ty == Type::I32 && i32::try_from(*v).is_err() {
                    self.checker
                        .diags
                        .error("literal entero fuera de rango para int (i32)", span);
                }
                if !ty.is_int() {
                    self.checker.diags.error(
                        format!("patrón entero inválido para tipo '{}'", self.checker.type_label(&ty)),
                        span,
                    );
                }
                checks.push(TypedMatchCheck::IntEq(path, gc_path, *v, ty.clone()));
                None
            }
            Pattern::Bool(b) => {
                if *ty != Type::Bool {
                    self.checker.diags.error(
                        format!("patrón booleano inválido para tipo '{}'", self.checker.type_label(&ty)),
                        span,
                    );
                }
                checks.push(TypedMatchCheck::BoolEq(path, gc_path, *b));
                None
            }
            Pattern::Str(s) => {
                if *ty != Type::Str {
                    self.checker.diags.error(
                        format!(
                            "patrón de cadena inválido para tipo '{}'",
                            self.checker.type_label(&ty)
                        ),
                        span,
                    );
                }
                let ptr = self.checker.string_pool.intern(s);
                checks.push(TypedMatchCheck::StrEq(path, gc_path, ptr));
                None
            }
            Pattern::Enum {
                enum_name,
                variant,
                subpats,
            } => {
                let mut tag_path = path.clone();
                tag_path.push(0);
                match ty {
                    Type::Option(inner) => match variant.as_str() {
                        "None" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path, 0));
                            Some(0)
                        }
                        "Some" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 1));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 1,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, inner, p2, gp2, checks, bindings, span);
                            }
                            Some(1)
                        }
                        _ => {
                            self.checker.diags.error(
                                format!("variante desconocida '{}' para Option", variant),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    },
                    Type::Result(ok, err) => match variant.as_str() {
                        "Ok" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 0));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 0,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, ok, p2, gp2, checks, bindings, span);
                            }
                            Some(0)
                        }
                        "Err" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 1));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 1,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, err, p2, gp2, checks, bindings, span);
                            }
                            Some(1)
                        }
                        _ => {
                            self.checker.diags.error(
                                format!("variante desconocida '{}' para Result", variant),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    },
                    Type::Enum(eid) => {
                        let layout = self.checker.enums[*eid as usize].clone();
                        if let Some(en) = enum_name {
                            let resolved = self.checker.resolve_qualified_name(en, span);
                            if resolved.is_some_and(|r| r != layout.name && !layout.name.starts_with(&format!("{}__", r))) {
                                self.checker.diags.error(
                                    format!("se esperaba variante de '{}'", layout.label),
                                    span,
                                );
                            }
                        }
                        if let Some(vl) = layout.variants.iter().find(|v| v.name == *variant) {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), vl.tag));
                            if subpats.len() != vl.fields.len() {
                                self.checker.diags.error(
                                    format!(
                                        "la variante '{}' tiene {} campo(s), el patrón enlaza {}",
                                        variant,
                                        vl.fields.len(),
                                        subpats.len()
                                    ),
                                    span,
                                );
                            }
                            for (fi, (sp, (fty, off))) in subpats.iter().zip(&vl.fields).enumerate() {
                                let mut p2 = path.clone();
                                p2.push(*off);
                                let mut gp2 = gc_path.clone();
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: vl.tag,
                                    field_idx: fi as u32,
                                });
                                self.compile_pattern(sp, fty, p2, gp2, checks, bindings, span);
                            }
                            self.bind_unknown(subpats.get(vl.fields.len()..).unwrap_or(&[]), bindings, span);
                            Some(vl.tag)
                        } else {
                            self.checker.diags.error(
                                format!(
                                    "variante desconocida '{}' en enum '{}'",
                                    variant, layout.label
                                ),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    }
                    _ => {
                        self.checker.diags.error(
                            format!(
                                "patrón de variante inválido para tipo '{}'",
                                self.checker.type_label(&ty)
                            ),
                            span,
                        );
                        self.bind_unknown(subpats, bindings, span);
                        None
                    }
                }
            }
        }
    }

    /// Declara los nombres de un patrón equivocado, para que el brazo no los dé por no definidos.
    fn bind_unknown(
        &mut self,
        pats: &[Pattern],
        bindings: &mut Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>,
        span: Span,
    ) {
        for p in pats {
            let p = self.resolve_loose_names(p, &Type::Unknown);
            self.compile_pattern(&p, &Type::Unknown, Vec::new(), Vec::new(), &mut Vec::new(), bindings, span);
        }
    }

    fn check_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[MatchArm],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        let scr_t = self.check_expr(scrutinee, None);
        let scr_ty = scr_t.ty.clone();
        let scr_local = self.alloc_temp("__match", scr_ty.clone());

        let mut result_ty: Option<Type> = None;
        let mut typed_arms: Vec<CheckedArm> = Vec::with_capacity(arms.len());
        let mut rows: Vec<Pattern> = Vec::new();
        let mut covered = false;

        for arm in arms {
            if covered {
                self.checker.diags.push(
                    Diagnostic::warning("este caso no se usa nunca: el de arriba ya acepta cualquier valor", arm.span)
                        .with_hint("bórralo, o ponlo antes"),
                );
            }
            self.push_scope();
            let pattern = self.resolve_loose_names(&arm.pattern, &scr_ty);
            let Some(alts) = expand_pattern(&pattern) else {
                self.checker
                    .diags
                    .error("el patrón combina demasiadas alternativas con '|'", arm.span);
                self.pop_scope();
                continue;
            };
            self.check_pattern_names(&alts, arm.span);
            let patterns = alts
                .iter()
                .map(|alt| {
                    let mut checks = Vec::new();
                    let mut bindings = Vec::new();
                    self.compile_pattern(
                        alt,
                        &scr_ty,
                        Vec::new(),
                        Vec::new(),
                        &mut checks,
                        &mut bindings,
                        arm.span,
                    );
                    (checks, bindings)
                })
                .collect();

            let guard = arm.guard.as_ref().map(|g| {
                let gt = self.check_expr(g, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &gt.ty) {
                    self.checker.diags.error(
                        format!(
                            "la condición de un brazo debe ser 'bool', se encontró '{}'",
                            self.checker.type_label(&gt.ty)
                        ),
                        g.span,
                    );
                }
                gt
            });
            // Un brazo con condición puede no aplicarse: no cuenta para cubrir los casos.
            if guard.is_none() {
                covered |= alts.iter().any(|p| matches!(p, Pattern::Wildcard | Pattern::Bind(_)));
                rows.extend(alts);
            }

            let body = self.check_expr(&arm.body, result_ty.as_ref().or(expected));
            if let Some(rty) = &result_ty {
                if let Some(unified) = unify_branch_types(rty, &body.ty) {
                    result_ty = Some(unified);
                } else {
                    self.checker.diags.error(
                        format!(
                            "brazo de 'match' incompatible: se esperaba '{}', se encontró '{}'",
                            self.checker.type_label(rty),
                            self.checker.type_label(&body.ty)
                        ),
                        arm.body.span,
                    );
                }
            } else {
                result_ty = Some(body.ty.clone());
            }

            self.pop_scope();
            typed_arms.push(CheckedArm {
                patterns,
                guard,
                body,
            });
        }

        let rows: Vec<Vec<&Pattern>> = rows.iter().map(|p| vec![p]).collect();
        let guarded = arms.iter().any(|a| a.guard.is_some());
        self.checker.check_exhaustive(&rows, &scr_ty, guarded, span);

        let ty = result_ty.unwrap_or(Type::Void);
        lower_match(scr_t, scr_local, typed_arms, &ty, span)
    }

    /// Convierte en variable un nombre suelto que no es una variante de `ty`.
    fn resolve_loose_names(&self, pat: &Pattern, ty: &Type) -> Pattern {
        if let Pattern::Or(alts) = pat {
            return Pattern::Or(alts.iter().map(|a| self.resolve_loose_names(a, ty)).collect());
        }
        match pat.as_loose_name() {
            Some(name) if !self.has_variant(ty, name) => Pattern::Bind(name.to_string()),
            _ => pat.clone(),
        }
    }

    fn has_variant(&self, ty: &Type, name: &str) -> bool {
        matches!(ty, Type::Enum(_))
            && self.checker.constructors(ty).is_some_and(|cs| cs.iter().any(|(n, _)| n == name))
    }

    /// Un nombre no se puede repetir dentro de un patrón, y las alternativas de `A(x) | B(x)`
    /// tienen que dar todas los mismos.
    fn check_pattern_names(&mut self, alts: &[Pattern], span: Span) {
        let mut first: Option<HashSet<String>> = None;
        for alt in alts {
            let mut list = Vec::new();
            if alt.as_loose_name().is_none() {
                pattern_names(alt, &mut list);
            }
            let names: HashSet<String> = list.iter().cloned().collect();
            if names.len() < list.len() {
                self.checker
                    .diags
                    .error("un patrón no puede dar el mismo nombre a dos valores", span);
                return;
            }
            if first.as_ref().is_some_and(|f| *f != names) {
                self.checker.diags.error(
                    "las alternativas de un patrón con '|' deben dar los mismos nombres",
                    span,
                );
                return;
            }
            first = Some(names);
        }
    }

    /// `known` son los tipos de los parámetros que da el sitio donde se usa la función anónima,
    /// y `known_ret` el de lo que devuelve. `None` es uno que ahí todavía no se sabe.
    fn check_lambda(
        &mut self,
        params: &[Param],
        ret: Option<&TypeName>,
        body: &Expr,
        known: Option<&[Option<Type>]>,
        known_ret: Option<Type>,
        span: Span,
    ) -> TypedExpr {
        let mut param_tys = Vec::with_capacity(params.len());
        let mut param_names = Vec::with_capacity(params.len());
        let fits = known.is_some();
        let known = known.unwrap_or_default();
        for (i, p) in params.iter().enumerate() {
            let ty = match (&p.ty, known.get(i)) {
                (TypeName::Infer, Some(Some(ty))) => ty.clone(),
                (TypeName::Infer, None) if fits => {
                    self.checker.diags.error(
                        format!(
                            "sobra el parámetro '{}': aquí la función anónima recibe {} parámetro(s)",
                            p.name,
                            known.len()
                        ),
                        p.span,
                    );
                    Type::Unknown
                }
                (TypeName::Infer, _) => {
                    self.checker.diags.error_with_hint(
                        format!("aquí no se puede saber el tipo de '{}'", p.name),
                        p.span,
                        format!("escríbelo: `|{}: int|`, con el tipo que corresponda", p.name),
                    );
                    Type::Unknown
                }
                (ty, _) => self.checker.resolve_type(ty, p.span),
            };
            param_tys.push(ty);
            param_names.push(p.name.clone());
        }

        let expected_ret = ret.map(|r| self.checker.resolve_type(r, span)).or(known_ret);

        let param_set: HashSet<String> = param_names.iter().cloned().collect();
        let mut free_names = Vec::new();
        collect_free_vars(body, &param_set, &mut free_names);

        let mut captures: Vec<(String, u32, Type, u32)> = Vec::new();
        let mut cap_offset = 4u32;
        for fname in free_names {
            if let Some(binding) = self.lookup_local(&fname) {
                let align = if binding.ty.is_64bit() { 8 } else { 4 };
                cap_offset = (cap_offset + align - 1) & !(align - 1);
                captures.push((fname, binding.idx, binding.ty.clone(), cap_offset));
                cap_offset += binding.ty.byte_size().max(4);
            }
        }

        let mut lambda_params = vec![Type::I32];
        lambda_params.extend(param_tys.iter().cloned());
        let mut lambda_param_names = vec!["__env".to_string()];
        lambda_param_names.extend(param_names.iter().cloned());

        let mut lscope = HashMap::new();
        for (i, (pname, pty)) in param_names.iter().zip(&param_tys).enumerate() {
            lscope.insert(
                pname.clone(),
                LocalBinding {
                    idx: (i + 1) as u32,
                    mutable: false,
                    captured: false,
                    ty: pty.clone(),
                },
            );
        }

        let mut l_locals = Vec::new();
        let mut l_local_names = Vec::new();
        let mut prelude_stmts = Vec::new();
        for (cap_i, (cname, _, cty, coff)) in captures.iter().enumerate() {
            let lidx = (lambda_params.len() + l_locals.len()) as u32;
            l_locals.push(cty.clone());
            l_local_names.push(cname.clone());
            lscope.insert(
                cname.clone(),
                LocalBinding {
                    idx: lidx,
                    mutable: false,
                    captured: true,
                    ty: cty.clone(),
                },
            );
            prelude_stmts.push(TypedStmt::LocalSet {
                idx: lidx,
                value: TypedExpr {
                    kind: TypedExprKind::FieldGet {
                        target: Box::new(TypedExpr {
                            kind: TypedExprKind::LocalGet(0),
                            ty: Type::I32,
                            span,
                        }),
                        struct_id: u32::MAX,
                        field_idx: (cap_i + 1) as u32,
                        offset: *coff,
                    },
                    ty: cty.clone(),
                    span,
                },
                span,
            });
        }

        let lambda_idx = self.checker.extra_base_idx + self.checker.extra_funcs.len() as u32;
        let slot = self.checker.extra_funcs.len();
        self.checker.extra_funcs.push(TypedFunc {
            name: format!("__rt_lambda_{}", lambda_idx),
            span,
            param_names: Vec::new(),
            params: Vec::new(),
            local_names: Vec::new(),
            locals: Vec::new(),
            ret: Type::Void,
            body: TypedBlock {
                stmts: Vec::new(),
                tail: None,
                ty: Type::Void,
            },
            is_closure_fn: true,
            closure_env_types: Vec::new(),
        });
        let table_idx = self.checker.fn_table.len() as u32;
        self.checker.fn_table.push(lambda_idx);

        let ret_guess = expected_ret.clone().unwrap_or(Type::Void);
        let mut lctx = FuncChecker {
            checker: self.checker,
            ret_type: ret_guess,
            scopes: vec![lscope],
            locals: l_locals,
            local_names: l_local_names,
            param_count: lambda_params.len() as u32,
            loop_depth: 0,
            infer_ret: expected_ret.is_none(),
        };
        let body_t = lctx.check_expr(body, expected_ret.as_ref());
        let actual_ret = match expected_ret {
            Some(t) => t,
            None if !lctx.infer_ret => lctx.ret_type.clone(),
            None => body_t.ty.clone(),
        };
        // Un retorno `void` descarta el valor del cuerpo.
        if actual_ret == Type::Void {
            lctx.warn_lost_error(&body_t, body);
        }
        if actual_ret != Type::Void && !types_compatible(&actual_ret, &body_t.ty) {
            let want = lctx.checker.type_label(&actual_ret);
            let got = lctx.checker.type_label(&body_t.ty);
            lctx.checker.diags.error(
                format!("la función anónima devuelve '{}', pero se esperaba '{}'", got, want),
                body.span,
            );
        }

        let (tail, block_ty) = if actual_ret == Type::Void {
            prelude_stmts.push(TypedStmt::Expr(body_t));
            (None, Type::Void)
        } else {
            (Some(Box::new(body_t)), actual_ret.clone())
        };

        let closure_env_types: Vec<Type> = captures.iter().map(|(_, _, ty, _)| ty.clone()).collect();
        self.checker.extra_funcs[slot] = TypedFunc {
            name: format!("__rt_lambda_{}", lambda_idx),
            span,
            param_names: lambda_param_names,
            params: lambda_params,
            local_names: lctx.local_names,
            locals: lctx.locals,
            ret: actual_ret.clone(),
            body: TypedBlock {
                stmts: prelude_stmts,
                tail,
                ty: block_ty,
            },
            is_closure_fn: true,
            closure_env_types,
        };

        let cap_exprs: Vec<(u32, Type, TypedExpr)> = captures
            .into_iter()
            .map(|(_, outer_idx, ty, off)| {
                (
                    off,
                    ty.clone(),
                    TypedExpr {
                        kind: TypedExprKind::LocalGet(outer_idx),
                        ty,
                        span,
                    },
                )
            })
            .collect();

        TypedExpr {
            kind: TypedExprKind::ClosureNew {
                table_idx,
                captures: cap_exprs,
            },
            ty: Type::Fn {
                params: param_tys,
                ret: Box::new(actual_ret),
            },
            span,
        }
    }

    /// Lo que se guarda en `name`, de tipo `ty`. `+=` y los demás solo valen con números.
    fn check_assigned(&mut self, name: &str, op: Option<BinaryOp>, value: &Expr, ty: &Type) -> TypedExpr {
        let Some(sign) = op.and_then(BinaryOp::arithmetic_sign) else {
            return self.check_expr(value, Some(ty));
        };
        if ty.is_numeric() || matches!(ty, Type::Unknown | Type::Never) {
            return self.check_expr(value, Some(ty));
        }
        let name = source_name(name);
        let hint = match ty {
            Type::Str if sign == '+' => format!("para unir textos escribe `{0} = {0} + ...`; en un bucle, guárdalos en una lista y usa `str_concat`", name),
            Type::List(_) if sign == '+' => format!("para unir dos listas escribe `{0} = list_concat({0}, ...)`, de `std/list`", name),
            Type::Option(_) => "puede faltar: léelo antes con `match`".to_string(),
            _ => format!("escribe el valor nuevo entero: `{} = ...`", name),
        };
        let text = format!("`{}=` solo funciona con números, y '{}' es de tipo '{}'", sign, name, self.checker.type_label(ty));
        self.checker.diags.error_with_hint(text, value.span, hint);
        let operand = self.check_expr(assigned_operand(op, value), None);
        TypedExpr { ty: Type::Unknown, ..operand }
    }

    fn check_binary(
        &mut self,
        op: BinaryOp,
        lhs: &Expr,
        rhs: &Expr,
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            let l = self.check_expr(lhs, Some(&Type::Bool));
            let r = self.check_expr(rhs, Some(&Type::Bool));
            if !types_compatible(&Type::Bool, &l.ty) || !types_compatible(&Type::Bool, &r.ty) {
                self.checker.diags.error(
                    "los operadores lógicos 'and' y 'or' requieren operandos 'bool'",
                    span,
                );
            }
            return TypedExpr {
                kind: TypedExprKind::Binary {
                    op,
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    operand_ty: Type::Bool,
                },
                ty: Type::Bool,
                span,
            };
        }

        let hint_ty = match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                expected
            }
            _ => None,
        };
        let l = self.check_expr(lhs, hint_ty);
        let r = self.check_expr(rhs, Some(&l.ty));
        let op_ty = if l.ty == Type::Unknown || r.ty == Type::Unknown {
            Type::Unknown
        } else if l.ty == Type::Never {
            r.ty.clone()
        } else {
            l.ty.clone()
        };

        if !types_compatible(&l.ty, &r.ty) {
            let hint = match (&l.ty, &r.ty) {
                (Type::Str, _) | (_, Type::Str) if op == BinaryOp::Add => {
                    Some("para unir un texto con otro valor escribe `\"texto ${valor}\"`".into())
                }
                (l, r) => self.checker.conversion_hint(l, r),
            };
            let text = format!(
                "operandos de tipos distintos: '{}' y '{}'",
                self.checker.type_label(&l.ty),
                self.checker.type_label(&r.ty)
            );
            self.checker.error_maybe_hint(text, span, hint);
        }

        if op == BinaryOp::Add && op_ty == Type::Str {
            return TypedExpr {
                kind: TypedExprKind::StrConcat {
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                },
                ty: Type::Str,
                span,
            };
        }

        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) && op_ty == Type::Str {
            return TypedExpr {
                kind: TypedExprKind::StrEq {
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    negate: op == BinaryOp::NotEq,
                },
                ty: Type::Bool,
                span,
            };
        }

        if matches!(op, BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq)
            && op_ty == Type::Str
        {
            let order = TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(STR_CMP).func_idx,
                    args: vec![l, r],
                },
                ty: Type::I32,
                span,
            };
            let zero = TypedExpr {
                kind: TypedExprKind::I32Const(0),
                ty: Type::I32,
                span,
            };
            return int_binary(op, order, zero, Type::Bool);
        }

        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) && is_compound(&op_ty) {
            if self.checker.contains_fn(&op_ty, &mut Vec::new()) {
                self.checker.diags.error(
                    format!(
                        "no se pueden comparar valores de tipo '{}': contienen funciones",
                        self.checker.type_label(&op_ty)
                    ),
                    span,
                );
            } else if types_compatible(&l.ty, &r.ty) {
                let eq = self.checker.eq_expr(&op_ty, l, r, span);
                if op == BinaryOp::Eq {
                    return eq;
                }
                return TypedExpr {
                    kind: TypedExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(eq),
                    },
                    ty: Type::Bool,
                    span,
                };
            }
        }

        let result_ty = match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                if !op_ty.is_numeric() && op_ty != Type::Never {
                    let hint = match &op_ty {
                        Type::List(_) if op == BinaryOp::Add => {
                            Some("para unir dos listas usa `list_concat(a, b)`, de `std/list`".to_string())
                        }
                        Type::Option(_) => Some("puede faltar: léelo antes con `match`".to_string()),
                        _ => None,
                    };
                    let text = format!("operador aritmético inválido para tipo '{}'", self.checker.type_label(&op_ty));
                    self.checker.error_maybe_hint(text, span, hint);
                }
                op_ty.clone()
            }
            BinaryOp::Mod
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr => {
                if !op_ty.is_int() && op_ty != Type::Never {
                    self.checker.diags.error(
                        format!(
                            "operador entero/bitwise inválido para tipo '{}'",
                            self.checker.type_label(&op_ty)
                        ),
                        span,
                    );
                }
                op_ty.clone()
            }
            BinaryOp::Eq | BinaryOp::NotEq => {
                if op_ty == Type::Void {
                    self.checker
                        .diags
                        .error("no se pueden comparar valores 'void'", span);
                }
                Type::Bool
            }
            BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq => {
                if !op_ty.is_numeric() && op_ty != Type::Never {
                    self.checker.diags.error(
                        format!(
                            "comparación ordenada inválida para tipo '{}'",
                            self.checker.type_label(&op_ty)
                        ),
                        span,
                    );
                }
                Type::Bool
            }
            BinaryOp::And | BinaryOp::Or => unreachable!(),
        };

        if matches!(op, BinaryOp::Div | BinaryOp::Mod)
            && matches!(r.kind, TypedExprKind::I32Const(0) | TypedExprKind::I64Const(0))
        {
            self.checker.diags.error("división entre cero: el divisor es siempre 0", span);
        }

        TypedExpr {
            kind: TypedExprKind::Binary {
                op,
                lhs: Box::new(l),
                rhs: Box::new(r),
                operand_ty: op_ty,
            },
            ty: result_ty,
            span,
        }
    }
}

/// Brazo de `match` ya comprobado: una entrada en `patterns` por alternativa.
struct CheckedArm {
    patterns: Vec<(Vec<TypedMatchCheck>, Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>)>,
    guard: Option<TypedExpr>,
    body: TypedExpr,
}

/// Un brazo con condición o con varias alternativas se baja a
/// `if (match x { alternativa => condición, .., _ => false }) { cuerpo } else { resto }`.
/// Las variables del patrón son locales de la función, así que el cuerpo las ve.
fn lower_match(
    scrutinee: TypedExpr,
    scrutinee_local: u32,
    arms: Vec<CheckedArm>,
    ty: &Type,
    span: Span,
) -> TypedExpr {
    let scr_ty = scrutinee.ty.clone();
    let match_on = |scrutinee: TypedExpr, arms: Vec<TypedMatchArm>, ty: Type| TypedExpr {
        kind: TypedExprKind::Match {
            scrutinee: Box::new(scrutinee),
            scrutinee_local,
            arms,
        },
        ty,
        span,
    };
    let any = |body: TypedExpr| TypedMatchArm {
        checks: Vec::new(),
        bindings: Vec::new(),
        body,
        is_wildcard: true,
    };
    // De atrás hacia delante: `rest` son los brazos que se prueban después.
    let mut rest: Vec<TypedMatchArm> = Vec::new();
    for mut arm in arms.into_iter().rev() {
        if arm.guard.is_none() && arm.patterns.len() == 1 {
            let (checks, bindings) = arm.patterns.remove(0);
            rest.insert(
                0,
                TypedMatchArm {
                    is_wildcard: checks.is_empty(),
                    checks,
                    bindings,
                    body: arm.body,
                },
            );
            continue;
        }
        let mut tests: Vec<TypedMatchArm> = (arm.patterns.into_iter())
            .map(|(checks, bindings)| TypedMatchArm {
                is_wildcard: checks.is_empty(),
                checks,
                bindings,
                body: bool_const(true),
            })
            .collect();
        tests.push(any(bool_const(false)));
        let mut cond = match_on(local_get(scrutinee_local, &scr_ty), tests, Type::Bool);
        if let Some(guard) = arm.guard {
            cond = and_all(vec![cond, guard]);
        }
        // Sin más brazos no queda ningún caso: `match` sin brazos es `unreachable`.
        let rest_ty = if rest.is_empty() { Type::Never } else { ty.clone() };
        let otherwise = match_on(local_get(scrutinee_local, &scr_ty), rest, rest_ty);
        let body_ty = arm.body.ty.clone();
        rest = vec![any(TypedExpr {
            kind: TypedExprKind::If {
                cond: Box::new(cond),
                then_branch: TypedBlock {
                    stmts: Vec::new(),
                    tail: Some(Box::new(arm.body)),
                    ty: body_ty,
                },
                else_branch: Some(Box::new(otherwise)),
            },
            ty: ty.clone(),
            span,
        })];
    }
    match_on(scrutinee, rest, ty.clone())
}

/// Separa las alternativas `|` de un patrón, también las de dentro. `None` si son demasiadas.
fn expand_pattern(pat: &Pattern) -> Option<Vec<Pattern>> {
    const MAX_ALTERNATIVES: usize = 1000;
    let out = match pat {
        Pattern::Or(alts) => {
            let mut out = Vec::new();
            for a in alts {
                out.extend(expand_pattern(a)?);
            }
            out
        }
        Pattern::Enum {
            enum_name,
            variant,
            subpats,
        } => {
            let mut rows: Vec<Vec<Pattern>> = vec![Vec::new()];
            for sp in subpats {
                let alts = expand_pattern(sp)?;
                if rows.len() * alts.len() > MAX_ALTERNATIVES {
                    return None;
                }
                rows = (rows.iter())
                    .flat_map(|row| {
                        alts.iter().map(move |a| {
                            let mut row = row.clone();
                            row.push(a.clone());
                            row
                        })
                    })
                    .collect();
            }
            rows.into_iter()
                .map(|subpats| Pattern::Enum {
                    enum_name: enum_name.clone(),
                    variant: variant.clone(),
                    subpats,
                })
                .collect()
        }
        other => vec![other.clone()],
    };
    (out.len() <= MAX_ALTERNATIVES).then_some(out)
}

fn pattern_names(pat: &Pattern, out: &mut Vec<String>) {
    if let Some(name) = pat.as_loose_name() {
        out.push(name.to_string());
        return;
    }
    match pat {
        Pattern::Bind(b) if b != "_" => out.push(b.clone()),
        Pattern::Enum { subpats, .. } | Pattern::Or(subpats) => {
            for sp in subpats {
                pattern_names(sp, out);
            }
        }
        _ => {}
    }
}

pub(crate) fn collect_free_vars(
    expr: &Expr,
    bound: &HashSet<String>,
    out: &mut Vec<String>,
) {
    match &expr.kind {
        ExprKind::Var(n) => {
            if !bound.contains(n) && !out.contains(n) {
                out.push(n.clone());
            }
        }
        ExprKind::StrInterp(parts) | ExprKind::TupleLit(parts) | ExprKind::ListLit(parts) => {
            for p in parts {
                collect_free_vars(p, bound, out);
            }
        }
        ExprKind::Unary(_, e)
        | ExprKind::Cast(e, _)
        | ExprKind::FieldAccess { target: e, .. }
        | ExprKind::TupleIndex { target: e, .. } => {
            collect_free_vars(e, bound, out);
        }
        ExprKind::Binary(_, l, r)
        | ExprKind::Index { target: l, index: r }
        | ExprKind::Assert { cond: l, msg: r } => {
            collect_free_vars(l, bound, out);
            collect_free_vars(r, bound, out);
        }
        ExprKind::Panic { msg } => collect_free_vars(msg, bound, out),
        ExprKind::Call { callee, args, .. } => {
            collect_free_vars(callee, bound, out);
            for a in args {
                collect_free_vars(a, bound, out);
            }
        }
        ExprKind::StructLit { spread, fields, .. } => {
            if let Some(s) = spread {
                collect_free_vars(s, bound, out);
            }
            for (_, v) in fields {
                collect_free_vars(v, bound, out);
            }
        }
        ExprKind::EnumLit { args, .. } => {
            for a in args {
                collect_free_vars(a, bound, out);
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_free_vars(cond, bound, out);
            collect_free_vars_block(then_branch, bound, out);
            if let Some(eb) = else_branch {
                collect_free_vars(eb, bound, out);
            }
        }
        ExprKind::Block(b) => collect_free_vars_block(b, bound, out),
        ExprKind::Match { scrutinee, arms } => {
            collect_free_vars(scrutinee, bound, out);
            for arm in arms {
                let mut inner_bound = bound.clone();
                let mut names = Vec::new();
                pattern_names(&arm.pattern, &mut names);
                inner_bound.extend(names);
                if let Some(g) = &arm.guard {
                    collect_free_vars(g, &inner_bound, out);
                }
                collect_free_vars(&arm.body, &inner_bound, out);
            }
        }
        ExprKind::Lambda { params, body, .. } => {
            let mut inner_bound = bound.clone();
            for p in params {
                inner_bound.insert(p.name.clone());
            }
            collect_free_vars(body, &inner_bound, out);
        }
        ExprKind::Int(_, _)
        | ExprKind::Float(_, _)
        | ExprKind::Bool(_)
        | ExprKind::Str(_)
        | ExprKind::Placeholder => {}
    }
}

fn collect_free_vars_block(
    block: &Block,
    bound: &HashSet<String>,
    out: &mut Vec<String>,
) {
    let mut inner = bound.clone();
    for s in &block.stmts {
        match s {
            Stmt::Let { name, init, .. } => {
                collect_free_vars(init, &inner, out);
                inner.insert(name.clone());
            }
            Stmt::LetTuple { names, init, .. } => {
                collect_free_vars(init, &inner, out);
                for n in names {
                    inner.insert(n.clone());
                }
            }
            Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                collect_free_vars(value, &inner, out);
            }
            Stmt::While { cond, body, .. } => {
                collect_free_vars(cond, &inner, out);
                collect_free_vars_block(body, &inner, out);
            }
            Stmt::For { var, iter, end, body, .. } => {
                collect_free_vars(iter, &inner, out);
                if let Some(end) = end {
                    collect_free_vars(end, &inner, out);
                }
                let mut f_inner = inner.clone();
                f_inner.insert(var.clone());
                collect_free_vars_block(body, &f_inner, out);
            }
            Stmt::Return { value: Some(v), .. } => collect_free_vars(v, &inner, out),
            Stmt::Return { value: None, .. } | Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }
    if let Some(t) = &block.tail {
        collect_free_vars(t, &inner, out);
    }
}

/// Lo escrito a la derecha del signo: `y` en `x = y` y en `x += y`.
fn assigned_operand(op: Option<BinaryOp>, value: &Expr) -> &Expr {
    match &value.kind {
        ExprKind::Binary(_, _, operand) if op.is_some() => operand,
        _ => value,
    }
}

fn types_compatible(expected: &Type, actual: &Type) -> bool {
    let any = |t: &Type| matches!(t, Type::Never | Type::Unknown);
    expected == actual || any(actual) || any(expected)
}

/// Resultado de una expresión de la que ya se informó un error.
fn failed(span: Span) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::I32Const(0),
        ty: Type::Unknown,
        span,
    }
}

fn unify_branch_types(a: &Type, b: &Type) -> Option<Type> {
    if a == b {
        Some(a.clone())
    } else if matches!(a, Type::Never | Type::Unknown) {
        Some(b.clone())
    } else if matches!(b, Type::Never | Type::Unknown) {
        Some(a.clone())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::parser::parse;

    fn check_src(src: &str) -> (TypedModule, Diagnostics) {
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        let prog = parse(&toks, &mut diags);
        let tmod = check(&prog, &mut diags);
        (tmod, diags)
    }

    #[test]
    fn sema_rejects_immutable_assign_and_outside_break() {
        let (_, diags) = check_src("fn f() { let x = 1\n x = 2\n break }");
        assert!(diags.items().len() >= 2);
    }

    #[test]
    fn sema_supports_shadowing_and_mutual_recursion() {
        let (tmod, diags) = check_src(
            "fn even(n: int) -> bool { if n == 0 { true } else { odd(n - 1) } }\n\
             fn odd(n: int) -> bool { if n == 0 { false } else { even(n - 1) } }\n\
             fn shadow() -> int { let x = 1\n let x = 2.5\n x as int }",
        );
        assert!(!diags.has_errors(), "{:?}", diags.items());
        assert_eq!(tmod.funcs.len(), 3);
    }

    #[test]
    fn sema_rejects_non_exhaustive_match() {
        let (_, diags) = check_src(
            "enum Color { Red, Green, Blue }\n\
             fn c(x: Color) -> int { match x { Color::Red => 1, Color::Green => 2 } }",
        );
        assert!(diags.has_errors());
    }

    #[test]
    fn sema_hints_for_semicolon_return_and_deep_nesting() {
        let (_, diags) = check_src("fn f() -> int { let x = 1; x + 1; }");
        assert!(diags.has_errors());
        assert!(
            diags.items().iter().filter_map(|d| d.hint.as_deref()).any(|h| h.contains("`;`")),
            "{:?}",
            diags.items()
        );

        let deep = format!("fn f() -> int {{ {}0{} }}", "(".repeat(2500), ")".repeat(2500));
        assert!(crate::check_source("deep.rt", &deep).is_ok());
    }
}
