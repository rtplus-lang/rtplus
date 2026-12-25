use std::collections::{HashMap, HashSet};

use crate::lexer::{FloatSuffix, IntSuffix};
use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub module_name: Option<String>,
    pub items: Vec<TopLevel>,
    /// file_id -> alias -> (local_sym -> (is_pub, nombre final)). Cada archivo tiene los suyos.
    pub module_aliases: HashMap<u32, HashMap<String, HashMap<String, (bool, String)>>>,
    /// `file_id` de los módulos de `std`.
    pub std_files: HashSet<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TopLevel {
    ModImport {
        path: String,
        alias: Option<String>,
        span: Span,
    },
    Import(ImportDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Global(GlobalDecl),
    Func(FuncDecl),
    Export(ExportDecl),
    Test(TestDecl),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestDecl {
    pub name: String,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: TypeName,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDef {
    pub name: String,
    pub ty: TypeName,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDecl {
    pub name: String,
    pub is_pub: bool,
    pub type_params: Vec<String>,
    pub fields: Vec<FieldDef>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariantDef {
    pub name: String,
    pub fields: Vec<TypeName>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDecl {
    pub name: String,
    pub is_pub: bool,
    pub type_params: Vec<String>,
    pub variants: Vec<VariantDef>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportDecl {
    pub module: String,
    pub field: String,
    pub local_name: String,
    /// Solo cuenta en `std`: en un programa, lo que se importa de JavaScript siempre se comparte.
    pub is_pub: bool,
    pub params: Vec<Param>,
    pub ret: TypeName,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalDecl {
    pub name: String,
    pub is_pub: bool,
    pub mutable: bool,
    pub ty: TypeName,
    pub init: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FuncDecl {
    pub name: String,
    pub is_pub: bool,
    pub exported: bool,
    pub type_params: Vec<String>,
    pub params: Vec<Param>,
    pub ret: TypeName,
    pub body: Block,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExportDecl {
    pub target: String,
    pub alias: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeName {
    I32,
    I64,
    F32,
    F64,
    Bool,
    Str,
    Void,
    Named(String),
    Generic(String, Vec<TypeName>),
    List(Box<TypeName>),
    Option(Box<TypeName>),
    Result(Box<TypeName>, Box<TypeName>),
    Tuple(Vec<TypeName>),
    Fn {
        params: Vec<TypeName>,
        ret: Box<TypeName>,
    },
    /// Parámetro de una función anónima sin tipo escrito: lo da el sitio donde se usa.
    Infer,
}

impl TypeName {
    pub fn from_ident(s: &str) -> Option<Self> {
        match s {
            "int" | "i32" => Some(Self::I32),
            "i64" => Some(Self::I64),
            "f32" => Some(Self::F32),
            "float" | "f64" => Some(Self::F64),
            "bool" => Some(Self::Bool),
            "str" => Some(Self::Str),
            "void" => Some(Self::Void),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        mutable: bool,
        ty: Option<TypeName>,
        init: Expr,
        span: Span,
    },
    LetTuple {
        names: Vec<String>,
        init: Expr,
        span: Span,
    },
    /// `name = value`. Con `op`, el programa dice `name op= x` y `value` ya es `name op x`.
    Assign {
        name: String,
        op: Option<BinaryOp>,
        value: Expr,
        span: Span,
    },
    While {
        cond: Expr,
        body: Block,
        span: Span,
    },
    /// `for x in iter` o, con `end`, `for i in iter..end`.
    For {
        var: String,
        iter: Expr,
        end: Option<Expr>,
        body: Block,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Expr(Expr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    And,
    Or,
}

impl BinaryOp {
    /// El signo de los que admiten la forma `x op= y`.
    pub fn arithmetic_sign(self) -> Option<char> {
        Some(match self {
            BinaryOp::Add => '+',
            BinaryOp::Sub => '-',
            BinaryOp::Mul => '*',
            BinaryOp::Div => '/',
            BinaryOp::Mod => '%',
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    /// Condición de `patrón if condición => ...`.
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard,
    Bind(String),
    Int(i64),
    Bool(bool),
    Str(String),
    Enum {
        enum_name: Option<String>,
        variant: String,
        subpats: Vec<Pattern>,
    },
    /// `A | B | C`
    Or(Vec<Pattern>),
}

impl Pattern {
    /// Un identificador suelto en minúscula es el nombre de una variante o, si el tipo no
    /// la tiene, una variable. El parser no conoce los tipos: lo decide `sema.rs`.
    pub fn as_loose_name(&self) -> Option<&str> {
        match self {
            Pattern::Enum {
                enum_name: None,
                variant,
                subpats,
            } if subpats.is_empty() && !variant.starts_with(char::is_uppercase) => Some(variant),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Int(i64, IntSuffix),
    Float(f64, FloatSuffix),
    Bool(bool),
    Str(String),
    StrInterp(Vec<Expr>),
    Var(String),
    Placeholder,
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Cast(Box<Expr>, TypeName),
    Call {
        callee: Box<Expr>,
        type_args: Vec<TypeName>,
        args: Vec<Expr>,
    },
    StructLit {
        name: String,
        type_args: Vec<TypeName>,
        spread: Option<Box<Expr>>,
        fields: Vec<(String, Expr)>,
    },
    FieldAccess {
        target: Box<Expr>,
        field: String,
    },
    TupleLit(Vec<Expr>),
    TupleIndex {
        target: Box<Expr>,
        index: u32,
    },
    EnumLit {
        enum_name: String,
        type_args: Vec<TypeName>,
        variant: String,
        args: Vec<Expr>,
    },
    ListLit(Vec<Expr>),
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    Lambda {
        params: Vec<Param>,
        ret: Option<TypeName>,
        body: Box<Expr>,
    },
    Assert {
        cond: Box<Expr>,
        msg: Box<Expr>,
    },
    Panic {
        msg: Box<Expr>,
    },
    If {
        cond: Box<Expr>,
        then_branch: Block,
        else_branch: Option<Box<Expr>>,
    },
    Block(Block),
}
