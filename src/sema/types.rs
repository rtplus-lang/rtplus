use std::collections::HashMap;

use crate::ast::{BinaryOp, UnaryOp};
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

impl Default for StringPool {
    fn default() -> Self {
        Self::new()
    }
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
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        self.map.insert(s.to_string(), ptr);
        ptr
    }

    /// Texto guardado en `ptr` por `intern`.
    pub(crate) fn read(&self, ptr: u32) -> String {
        let Some(at) = ptr.checked_sub(self.base_offset).map(|n| n as usize) else {
            return String::new();
        };
        let Some(hdr) = self.bytes.get(at..at + 4).and_then(|s| <[u8; 4]>::try_from(s).ok()) else {
            return String::new();
        };
        let len = u32::from_le_bytes(hdr) as usize;
        let Some(data) = self.bytes.get(at + 4..at + 4 + len) else {
            return String::new();
        };
        String::from_utf8_lossy(data).into_owned()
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
    /// Nombre escrito en el código fuente, sin prefijos de archivo ni tipos genéricos.
    pub label: String,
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
        checked: bool,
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
pub(super) struct FuncSig {
    pub(super) func_idx: u32,
    pub(super) params: Vec<Type>,
    pub(super) ret: Type,
}

#[derive(Debug, Clone)]
pub(super) struct GlobalInfo {
    pub(super) idx: u32,
    pub(super) mutable: bool,
    pub(super) ty: Type,
}

#[derive(Debug, Clone)]
pub(super) struct LocalBinding {
    pub(super) idx: u32,
    pub(super) mutable: bool,
    /// Copia de una variable de fuera, dentro de una función anónima.
    pub(super) captured: bool,
    pub(super) ty: Type,
}

