use crate::codegen::tail::TailCalls;
use std::collections::{HashMap, HashSet};

use crate::ast::{BinaryOp, UnaryOp};
use crate::codegen::leb128::*;
use crate::codegen::text_ops::body_memcpy;
use crate::codegen::runtime_wasm::{
    body_alloc, body_alloc_dual, body_alloc_str, body_char_to_str, body_cmd_flush,
    emit_int_eq, exports_take_str, body_float_to_str, body_int_to_str, body_str_concat, body_str_eq,
    body_str_index_of, body_str_slice, body_str_starts_with, body_str_to_int,
    body_str_trim,
};
use crate::codegen::wasm_binary::{trap_place, CompileOptions};
use crate::sema::{
    ConstValue, ExportKind, GcPathStep, Intrinsic, TypedBlock, TypedExpr, TypedExprKind,
    TypedFunc, TypedMatchArm, TypedMatchCheck, TypedModule, TypedStmt, Type,
};

#[derive(Debug, Clone, Default)]
struct GcNeeds {
    arena: bool,
    dual_arena: bool,
    memcpy: bool,
    str_concat: bool,
    str_eq: bool,
    str_slice: bool,
    str_index_of: bool,
    str_starts_with: bool,
    str_trim: bool,
    str_to_int: bool,
    char_to_str: bool,
    int_to_str: bool,
    float_to_str: bool,
    cmd_buf: bool,
    trap: bool,
    invoke_void: bool,
    invoke_i32: bool,
    invoke_str: bool,
    alloc_str_export: bool,
    list_push: Vec<Type>,
    list_pop: Vec<Type>,
    list_remove: Vec<Type>,
}

impl GcNeeds {
    fn push_unique(vec: &mut Vec<Type>, ty: Type) {
        if !vec.contains(&ty) {
            vec.push(ty);
        }
    }

    fn analyze(module: &TypedModule, release: bool) -> Self {
        let mut n = Self::default();
        for imp in &module.imports {
            if imp.module == "rt" {
                match imp.field.as_str() {
                    "dom_on_click_fn"
                    | "dom_set_click_fn"
                    | "dom_set_submit_fn"
                    | "timer_timeout"
                    | "time_set_timeout"
                    | "time_set_interval"
                    | "app_try"
                    | "raf_request" => n.invoke_void = true,
                    "http_get" | "http_request" | "ws_connect" => {
                        n.invoke_void = true;
                        n.invoke_str = true;
                        n.invoke_i32 = true;
                        n.alloc_str_export = true;
                        n.arena = true;
                    }
                    "storage_get" | "dom_get_value" | "router_get_hash" | "router_get_path"
                    | "time_format_iso" | "test_sent_body" | "test_path" | "test_text" | "test_value"
                    | "test_attr" | "test_focused" => {
                        n.alloc_str_export = true;
                        n.arena = true;
                    }
                    "dom_set_input_fn"
                    | "dom_set_event_fn"
                    | "http_exchange"
                    | "http_start"
                    | "dom_set_keydown_fn"
                    | "router_on_change"
                    | "router_on_popstate" => {
                        n.invoke_str = true;
                        n.alloc_str_export = true;
                        n.arena = true;
                    }
                    "task_start" | "task_start_file" => {
                        n.invoke_i32 = true;
                        n.invoke_str = true;
                        n.alloc_str_export = true;
                        n.arena = true;
                    }
                    f if f.starts_with("text_") || f.starts_with("fmt_") => {
                        n.alloc_str_export = true;
                        n.arena = true;
                    }
                    _ => {}
                }
            }
        }
        if exports_take_str(module) {
            n.alloc_str_export = true;
            n.arena = true;
        }
        for f in &module.funcs {
            Self::scan_block(&f.body, &mut n, release);
        }
        if n.str_trim {
            n.str_slice = true;
        }
        if n.dual_arena
            || n.str_concat
            || n.str_slice
            || n.str_to_int
            || n.char_to_str
            || n.int_to_str
            || n.float_to_str
        {
            n.arena = true;
        }
        if n.str_concat || n.str_slice {
            n.memcpy = true;
        }
        n
    }

    fn scan_block(b: &TypedBlock, n: &mut Self, release: bool) {
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                    Self::scan_expr(value, n, release);
                }
                TypedStmt::While { cond, body, .. } => {
                    Self::scan_expr(cond, n, release);
                    Self::scan_block(body, n, release);
                }
                TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                    Self::scan_expr(e, n, release);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &b.tail {
            Self::scan_expr(t, n, release);
        }
    }

    fn scan_expr(e: &TypedExpr, n: &mut Self, release: bool) {
        match &e.kind {
            TypedExprKind::StrConcat { lhs, rhs } => {
                n.str_concat = true;
                Self::scan_expr(lhs, n, release);
                Self::scan_expr(rhs, n, release);
            }
            TypedExprKind::StrEq { lhs, rhs, .. } => {
                n.str_eq = true;
                Self::scan_expr(lhs, n, release);
                Self::scan_expr(rhs, n, release);
            }
            TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
                for (_, _, fe) in fields {
                    Self::scan_expr(fe, n, release);
                }
            }
            TypedExprKind::ListNew { elems, .. } => {
                for el in elems {
                    Self::scan_expr(el, n, release);
                }
            }
            TypedExprKind::ListGet { target, index, .. } => {
                if !release {
                    n.trap = true;
                }
                Self::scan_expr(target, n, release);
                Self::scan_expr(index, n, release);
            }
            TypedExprKind::ClosureNew { captures, .. } => {
                for (_, _, ce) in captures {
                    Self::scan_expr(ce, n, release);
                }
            }
            TypedExprKind::Assert { cond, .. } => {
                if !release {
                    n.trap = true;
                }
                Self::scan_expr(cond, n, release);
            }
            TypedExprKind::Panic { .. } => {
                if !release {
                    n.trap = true;
                }
            }
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                match intrinsic {
                    Intrinsic::StrSlice => n.str_slice = true,
                    Intrinsic::StrNew => n.arena = true,
                    Intrinsic::StrPut => n.memcpy = true,
                    Intrinsic::StrIndexOf | Intrinsic::StrContains => n.str_index_of = true,
                    Intrinsic::StrStartsWith => n.str_starts_with = true,
                    Intrinsic::StrTrim => n.str_trim = true,
                    Intrinsic::StrToInt => n.str_to_int = true,
                    Intrinsic::CharToStr => n.char_to_str = true,
                    Intrinsic::IntToStr => n.int_to_str = true,
                    Intrinsic::FloatToStr => n.float_to_str = true,
                    Intrinsic::ArenaMark | Intrinsic::ArenaReset | Intrinsic::ArenaUsed => {
                        n.arena = true;
                    }
                    Intrinsic::ArenaUseTemp
                    | Intrinsic::ArenaUseMain
                    | Intrinsic::ArenaResetTemp
                    | Intrinsic::ArenaTempUsed => {
                        n.dual_arena = true;
                    }
                    Intrinsic::ListPush => {
                        if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                            Self::push_unique(&mut n.list_push, (**inner).clone());
                        }
                    }
                    Intrinsic::ListPop => {
                        if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                            Self::push_unique(&mut n.list_pop, (**inner).clone());
                        }
                    }
                    Intrinsic::ListRemoveAt => {
                        if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                            Self::push_unique(&mut n.list_remove, (**inner).clone());
                        }
                    }
                    Intrinsic::ListSetAt => {
                        if !release {
                            n.trap = true;
                        }
                    }
                    Intrinsic::CmdBegin
                    | Intrinsic::CmdSetText
                    | Intrinsic::CmdSetInt
                    | Intrinsic::CmdSetHtml
                    | Intrinsic::CmdAddClass
                    | Intrinsic::CmdRemoveClass
                    | Intrinsic::CmdSetAttr
                    | Intrinsic::CmdRemoveAttr
                    | Intrinsic::CmdSetPropValue
                    | Intrinsic::CmdSetStyle
                    | Intrinsic::CmdClear
                    | Intrinsic::CmdCreateAppendText
                    | Intrinsic::CmdFlush => {
                        n.cmd_buf = true;
                    }
                    _ => {}
                }
                for a in args {
                    Self::scan_expr(a, n, release);
                }
            }
            TypedExprKind::Match {
                scrutinee, arms, ..
            } => {
                Self::scan_expr(scrutinee, n, release);
                for arm in arms {
                    if arm
                        .checks
                        .iter()
                        .any(|c| matches!(c, TypedMatchCheck::StrEq(..)))
                    {
                        n.str_eq = true;
                    }
                    Self::scan_expr(&arm.body, n, release);
                }
            }
            TypedExprKind::Unary { expr: inner, .. }
            | TypedExprKind::Cast { expr: inner, .. }
            | TypedExprKind::FieldGet { target: inner, .. } => Self::scan_expr(inner, n, release),
            TypedExprKind::Binary { lhs, rhs, .. } => {
                Self::scan_expr(lhs, n, release);
                Self::scan_expr(rhs, n, release);
            }
            TypedExprKind::Call { args, .. } => {
                for a in args {
                    Self::scan_expr(a, n, release);
                }
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                Self::scan_expr(callee, n, release);
                for a in args {
                    Self::scan_expr(a, n, release);
                }
            }
            TypedExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                Self::scan_expr(cond, n, release);
                Self::scan_block(then_branch, n, release);
                if let Some(eb) = else_branch {
                    Self::scan_expr(eb, n, release);
                }
            }
            TypedExprKind::Block(blk) => Self::scan_block(blk, n, release),
            _ => {}
        }
    }
}

#[derive(Clone)]
enum GcTypeSpec {
    EnvBase,
    EnvSub {
        base: u32,
        caps: Vec<Type>,
    },
    Struct {
        fields: Vec<Type>,
    },
    EnumBase,
    EnumVariant {
        base: u32,
        fields: Vec<Type>,
    },
    ListArray {
        elem: Type,
    },
    ListBox {
        arr_tidx: u32,
    },
}

struct GcTypeRegistry {
    specs: Vec<GcTypeSpec>,
    env_base_idx: u32,
    env_sub_map: HashMap<Vec<Type>, u32>,
    struct_indices: Vec<u32>,
    tuple_map: HashMap<Vec<Type>, u32>,
    enum_base_map: HashMap<Type, u32>,
    enum_variant_map: HashMap<(Type, u32), u32>,
    list_arr_map: HashMap<Type, u32>,
    list_box_map: HashMap<Type, u32>,
    visited_types: HashSet<Type>,
}

impl GcTypeRegistry {
    fn build(module: &TypedModule) -> Self {
        let mut reg = Self {
            specs: Vec::new(),
            env_base_idx: 0,
            env_sub_map: HashMap::new(),
            struct_indices: vec![0; module.structs.len()],
            tuple_map: HashMap::new(),
            enum_base_map: HashMap::new(),
            enum_variant_map: HashMap::new(),
            list_arr_map: HashMap::new(),
            list_box_map: HashMap::new(),
            visited_types: HashSet::new(),
        };

        // 0: EnvBase
        reg.env_base_idx = reg.alloc_spec(GcTypeSpec::EnvBase);
        reg.ensure_env_sub(Vec::new());

        // Pre-reservar todos los structs definidos en el módulo
        for i in 0..module.structs.len() {
            let tidx = reg.alloc_spec(GcTypeSpec::Struct { fields: Vec::new() });
            reg.struct_indices[i] = tidx;
        }
        for (i, s) in module.structs.iter().enumerate() {
            let fields: Vec<Type> = s.fields.iter().map(|(_, ty, _)| ty.clone()).collect();
            for fty in &fields {
                reg.ensure_type(module, fty);
            }
            let tidx = reg.struct_indices[i];
            reg.specs[tidx as usize] = GcTypeSpec::Struct { fields };
        }

        // Pre-registrar todos los enums del módulo
        for eid in 0..module.enums.len() {
            reg.ensure_type(module, &Type::Enum(eid as u32));
        }

        // Recolectar tipos de globales, imports y funciones
        for g in &module.globals {
            reg.ensure_type(module, &g.ty);
        }
        for imp in &module.imports {
            for p in &imp.params {
                reg.ensure_type(module, p);
            }
            reg.ensure_type(module, &imp.ret);
        }
        for f in &module.funcs {
            for p in &f.params {
                reg.ensure_type(module, p);
            }
            for l in &f.locals {
                reg.ensure_type(module, l);
            }
            reg.ensure_type(module, &f.ret);
            if f.is_closure_fn {
                for ct in &f.closure_env_types {
                    reg.ensure_type(module, ct);
                }
                reg.ensure_env_sub(f.closure_env_types.clone());
            }
            reg.scan_block(module, &f.body);
        }

        reg
    }

    fn alloc_spec(&mut self, spec: GcTypeSpec) -> u32 {
        let idx = self.specs.len() as u32;
        self.specs.push(spec);
        idx
    }

    fn ensure_env_sub(&mut self, caps: Vec<Type>) -> u32 {
        if let Some(&idx) = self.env_sub_map.get(&caps) {
            return idx;
        }
        let idx = self.alloc_spec(GcTypeSpec::EnvSub {
            base: self.env_base_idx,
            caps: caps.clone(),
        });
        self.env_sub_map.insert(caps, idx);
        idx
    }

    fn ensure_type(&mut self, module: &TypedModule, ty: &Type) {
        if !self.visited_types.insert(ty.clone()) {
            return;
        }
        match ty {
            Type::List(inner) => {
                self.ensure_type(module, inner);
                let arr_tidx = self.alloc_spec(GcTypeSpec::ListArray {
                    elem: (**inner).clone(),
                });
                let box_tidx = self.alloc_spec(GcTypeSpec::ListBox { arr_tidx });
                self.list_arr_map.insert((**inner).clone(), arr_tidx);
                self.list_box_map.insert((**inner).clone(), box_tidx);
            }
            Type::Option(inner) => {
                self.ensure_type(module, inner);
                let base = self.alloc_spec(GcTypeSpec::EnumBase);
                let v0 = self.alloc_spec(GcTypeSpec::EnumVariant {
                    base,
                    fields: Vec::new(),
                });
                let v1 = self.alloc_spec(GcTypeSpec::EnumVariant {
                    base,
                    fields: vec![(**inner).clone()],
                });
                self.enum_base_map.insert(ty.clone(), base);
                self.enum_variant_map.insert((ty.clone(), 0), v0);
                self.enum_variant_map.insert((ty.clone(), 1), v1);
            }
            Type::Result(ok, err) => {
                self.ensure_type(module, ok);
                self.ensure_type(module, err);
                let base = self.alloc_spec(GcTypeSpec::EnumBase);
                let v0 = self.alloc_spec(GcTypeSpec::EnumVariant {
                    base,
                    fields: vec![(**ok).clone()],
                });
                let v1 = self.alloc_spec(GcTypeSpec::EnumVariant {
                    base,
                    fields: vec![(**err).clone()],
                });
                self.enum_base_map.insert(ty.clone(), base);
                self.enum_variant_map.insert((ty.clone(), 0), v0);
                self.enum_variant_map.insert((ty.clone(), 1), v1);
            }
            Type::Enum(eid) => {
                if let Some(el) = module.enums.get(*eid as usize) {
                    let base = self.alloc_spec(GcTypeSpec::EnumBase);
                    self.enum_base_map.insert(ty.clone(), base);
                    for v in &el.variants {
                        let fields: Vec<Type> = v.fields.iter().map(|(ft, _)| ft.clone()).collect();
                        for fty in &fields {
                            self.ensure_type(module, fty);
                        }
                        let v_idx = self.alloc_spec(GcTypeSpec::EnumVariant { base, fields });
                        self.enum_variant_map.insert((ty.clone(), v.tag), v_idx);
                    }
                }
            }
            Type::Tuple(elems) => {
                for el in elems {
                    self.ensure_type(module, el);
                }
                let tidx = self.alloc_spec(GcTypeSpec::Struct {
                    fields: elems.clone(),
                });
                self.tuple_map.insert(elems.clone(), tidx);
            }
            Type::Fn { params, ret } => {
                for p in params {
                    self.ensure_type(module, p);
                }
                self.ensure_type(module, ret);
            }
            _ => {}
        }
    }

    fn scan_block(&mut self, module: &TypedModule, b: &TypedBlock) {
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                    self.scan_expr(module, value);
                }
                TypedStmt::While { cond, body, .. } => {
                    self.scan_expr(module, cond);
                    self.scan_block(module, body);
                }
                TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                    self.scan_expr(module, e);
                }
                _ => {}
            }
        }
        if let Some(t) = &b.tail {
            self.scan_expr(module, t);
        }
    }

    fn scan_expr(&mut self, module: &TypedModule, e: &TypedExpr) {
        self.ensure_type(module, &e.ty);
        match &e.kind {
            TypedExprKind::ListNew { elem_ty, elems } => {
                self.ensure_type(module, &Type::List(Box::new(elem_ty.clone())));
                for el in elems {
                    self.scan_expr(module, el);
                }
            }
            TypedExprKind::ListGet { target, index, .. } => {
                self.scan_expr(module, target);
                self.scan_expr(module, index);
            }
            TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
                for (_, _, fe) in fields {
                    self.scan_expr(module, fe);
                }
            }
            TypedExprKind::FieldGet { target, .. } => self.scan_expr(module, target),
            TypedExprKind::ClosureNew { captures, .. } => {
                let mut cap_tys = Vec::with_capacity(captures.len());
                for (_, ct, ce) in captures {
                    self.ensure_type(module, ct);
                    cap_tys.push(ct.clone());
                    self.scan_expr(module, ce);
                }
                self.ensure_env_sub(cap_tys);
            }
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                for a in args {
                    self.scan_expr(module, a);
                }
                if matches!(intrinsic, Intrinsic::ListPop) {
                    if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                        self.ensure_type(module, &Type::Option(inner.clone()));
                    }
                }
            }
            TypedExprKind::Match {
                scrutinee, arms, ..
            } => {
                self.scan_expr(module, scrutinee);
                for arm in arms {
                    for (_, bty, _, _) in &arm.bindings {
                        self.ensure_type(module, bty);
                    }
                    self.scan_expr(module, &arm.body);
                }
            }
            TypedExprKind::Unary { expr: inner, .. }
            | TypedExprKind::Cast { expr: inner, .. }
            | TypedExprKind::Assert { cond: inner, .. } => self.scan_expr(module, inner),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. } => {
                self.scan_expr(module, lhs);
                self.scan_expr(module, rhs);
            }
            TypedExprKind::Call { args, .. } => {
                for a in args {
                    self.scan_expr(module, a);
                }
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                self.scan_expr(module, callee);
                for a in args {
                    self.scan_expr(module, a);
                }
            }
            TypedExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.scan_expr(module, cond);
                self.scan_block(module, then_branch);
                if let Some(eb) = else_branch {
                    self.scan_expr(module, eb);
                }
            }
            TypedExprKind::Block(blk) => self.scan_block(module, blk),
            _ => {}
        }
    }

    fn encode_val_type(&self, ty: &Type, out: &mut Vec<u8>) {
        match ty {
            Type::I64 => out.push(0x7E),
            Type::F32 => out.push(0x7D),
            Type::F64 => out.push(0x7C),
            Type::Struct(sid) => {
                out.push(0x63);
                write_i32(out, self.struct_indices[*sid as usize] as i32);
            }
            Type::Tuple(elems) => {
                if let Some(&tidx) = self.tuple_map.get(elems) {
                    out.push(0x63);
                    write_i32(out, tidx as i32);
                } else {
                    out.push(0x7F);
                }
            }
            Type::Enum(_) | Type::Option(_) | Type::Result(_, _) => {
                if let Some(&tidx) = self.enum_base_map.get(ty) {
                    out.push(0x63);
                    write_i32(out, tidx as i32);
                } else {
                    out.push(0x7F);
                }
            }
            Type::List(inner) => {
                if let Some(&tidx) = self.list_box_map.get(inner.as_ref()) {
                    out.push(0x63);
                    write_i32(out, tidx as i32);
                } else {
                    out.push(0x7F);
                }
            }
            Type::Fn { .. } => {
                out.push(0x63);
                write_i32(out, self.env_base_idx as i32);
            }
            _ => out.push(0x7F),
        }
    }

    fn encode_rec_group(&self, out: &mut Vec<u8>) {
        out.push(0x4E); // rec
        write_u32(out, self.specs.len() as u32);
        for spec in &self.specs {
            match spec {
                GcTypeSpec::EnvBase | GcTypeSpec::EnumBase => {
                    out.extend_from_slice(&[0x50, 0x00, 0x5F, 0x01, 0x7F, 0x00]);
                }
                GcTypeSpec::EnvSub { base, caps } => {
                    out.push(0x4F);
                    write_u32(out, 1);
                    write_u32(out, *base);
                    out.push(0x5F);
                    write_u32(out, 1 + caps.len() as u32);
                    out.push(0x7F);
                    out.push(0x00);
                    for c in caps {
                        self.encode_val_type(c, out);
                        out.push(0x00);
                    }
                }
                GcTypeSpec::Struct { fields } => {
                    out.push(0x5F);
                    write_u32(out, fields.len() as u32);
                    for f in fields {
                        self.encode_val_type(f, out);
                        out.push(0x00);
                    }
                }
                GcTypeSpec::EnumVariant { base, fields } => {
                    out.push(0x4F);
                    write_u32(out, 1);
                    write_u32(out, *base);
                    out.push(0x5F);
                    write_u32(out, 1 + fields.len() as u32);
                    out.push(0x7F);
                    out.push(0x00);
                    for f in fields {
                        self.encode_val_type(f, out);
                        out.push(0x00);
                    }
                }
                GcTypeSpec::ListArray { elem } => {
                    out.push(0x5E);
                    self.encode_val_type(elem, out);
                    out.push(0x01);
                }
                GcTypeSpec::ListBox { arr_tidx } => {
                    out.push(0x5F);
                    write_u32(out, 2);
                    out.push(0x7F);
                    out.push(0x01);
                    out.push(0x63);
                    write_i32(out, *arr_tidx as i32);
                    out.push(0x01);
                }
            }
        }
    }
}

struct GcLayout {
    heap_ptr_global: Option<u32>,
    temp_ptr_global: Option<u32>,
    arena_mode_global: Option<u32>,
    cmd_ptr_global: Option<u32>,
    fn_trap: Option<u32>,
    fn_dom_flush: Option<u32>,
    fn_alloc: Option<u32>,
    fn_memcpy: Option<u32>,
    fn_str_concat: Option<u32>,
    fn_str_eq: Option<u32>,
    fn_str_slice: Option<u32>,
    fn_str_index_of: Option<u32>,
    fn_str_starts_with: Option<u32>,
    fn_str_trim: Option<u32>,
    fn_str_to_int: Option<u32>,
    fn_char_to_str: Option<u32>,
    fn_int_to_str: Option<u32>,
    fn_float_to_str: Option<u32>,
    fn_cmd_flush: Option<u32>,
    fn_invoke_void: Option<u32>,
    fn_invoke_i32: Option<u32>,
    fn_invoke_str: Option<u32>,
    fn_alloc_str: Option<u32>,
    fn_list_push: HashMap<Type, u32>,
    fn_list_pop: HashMap<Type, u32>,
    fn_list_remove: HashMap<Type, u32>,
    helper_names: Vec<(u32, String)>,
}

fn remap_func_idx(orig_idx: u32, orig_imp_count: u32, shift: u32) -> u32 {
    if orig_idx < orig_imp_count {
        orig_idx
    } else {
        orig_idx + shift
    }
}

/// Emisor WebAssembly GC (`--target wasm-gc`) completo usando `rec`, `sub`, `struct` (0x5F) y `array` (0x5E).
pub fn emit(module: &TypedModule, options: &CompileOptions) -> Vec<u8> {
    let reg = GcTypeRegistry::build(module);
    let needs = GcNeeds::analyze(module, options.release);

    let mut extra_imports: Vec<(&str, &str, Vec<Type>, Type)> = Vec::new();
    let orig_imp_count = module.imports.len() as u32;
    let mut next_imp_idx = orig_imp_count;

    let fn_trap = if needs.trap {
        let idx = next_imp_idx;
        next_imp_idx += 1;
        extra_imports.push(("rt", "__rt_trap", vec![Type::I32, Type::I32, Type::I32], Type::Void));
        Some(idx)
    } else {
        None
    };

    let fn_dom_flush = if needs.cmd_buf {
        let idx = next_imp_idx;
        extra_imports.push(("rt", "dom_flush", vec![Type::I32, Type::I32], Type::Void));
        Some(idx)
    } else {
        None
    };

    let import_shift = extra_imports.len() as u32;

    let mut global_idx = module.globals.len() as u32;
    let heap_ptr_global = if needs.arena {
        let g = global_idx;
        global_idx += 1;
        Some(g)
    } else {
        None
    };
    let (temp_ptr_global, arena_mode_global) = if needs.dual_arena {
        let t = global_idx;
        let m = global_idx + 1;
        global_idx += 2;
        (Some(t), Some(m))
    } else {
        (None, None)
    };
    let cmd_ptr_global = if needs.cmd_buf {
        let g = global_idx;
        Some(g)
    } else {
        None
    };

    let mut layout = GcLayout {
        heap_ptr_global,
        temp_ptr_global,
        arena_mode_global,
        cmd_ptr_global,
        fn_trap,
        fn_dom_flush,
        fn_alloc: None,
        fn_memcpy: None,
        fn_str_concat: None,
        fn_str_eq: None,
        fn_str_slice: None,
        fn_str_index_of: None,
        fn_str_starts_with: None,
        fn_str_trim: None,
        fn_str_to_int: None,
        fn_char_to_str: None,
        fn_int_to_str: None,
        fn_float_to_str: None,
        fn_cmd_flush: None,
        fn_invoke_void: None,
        fn_invoke_i32: None,
        fn_invoke_str: None,
        fn_alloc_str: None,
        fn_list_push: HashMap::new(),
        fn_list_pop: HashMap::new(),
        fn_list_remove: HashMap::new(),
        helper_names: Vec::new(),
    };

    let mut next_func_idx = orig_imp_count + import_shift + module.funcs.len() as u32;
    // (params_encoded, ret_encoded)
    let mut helper_sigs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut runtime_bodies: Vec<Vec<u8>> = Vec::new();

    let encode_sig = |params: &[Type], ret: &Type| -> (Vec<u8>, Vec<u8>) {
        let mut p = Vec::new();
        for pt in params {
            reg.encode_val_type(pt, &mut p);
        }
        let mut r = Vec::new();
        if *ret != Type::Void && *ret != Type::Never {
            reg.encode_val_type(ret, &mut r);
        }
        (p, r)
    };

    let mut alloc_helper = |name: &str, params: &[Type], ret: &Type| -> u32 {
        let idx = next_func_idx;
        next_func_idx += 1;
        helper_sigs.push(encode_sig(params, ret));
        layout.helper_names.push((idx, name.to_string()));
        idx
    };

    if needs.arena {
        layout.fn_alloc = Some(alloc_helper("__rt_alloc", &[Type::I32], &Type::I32));
    }
    if needs.memcpy {
        layout.fn_memcpy = Some(alloc_helper(
            "__rt_memcpy",
            &[Type::I32, Type::I32, Type::I32],
            &Type::Void,
        ));
    }
    if needs.str_concat {
        layout.fn_str_concat = Some(alloc_helper(
            "__rt_str_concat",
            &[Type::I32, Type::I32],
            &Type::I32,
        ));
    }
    if needs.str_eq {
        layout.fn_str_eq = Some(alloc_helper("__rt_str_eq", &[Type::I32, Type::I32], &Type::I32));
    }
    if needs.str_slice {
        layout.fn_str_slice = Some(alloc_helper(
            "__rt_str_slice",
            &[Type::I32, Type::I32, Type::I32],
            &Type::I32,
        ));
    }
    if needs.str_index_of {
        layout.fn_str_index_of = Some(alloc_helper(
            "__rt_str_index_of",
            &[Type::I32, Type::I32],
            &Type::I32,
        ));
    }
    if needs.str_starts_with {
        layout.fn_str_starts_with = Some(alloc_helper(
            "__rt_str_starts_with",
            &[Type::I32, Type::I32],
            &Type::I32,
        ));
    }
    if needs.str_trim {
        layout.fn_str_trim = Some(alloc_helper("__rt_str_trim", &[Type::I32], &Type::I32));
    }
    if needs.str_to_int {
        layout.fn_str_to_int = Some(alloc_helper("__rt_str_to_int", &[Type::I32], &Type::I32));
    }
    if needs.char_to_str {
        layout.fn_char_to_str = Some(alloc_helper("__rt_char_to_str", &[Type::I32], &Type::I32));
    }
    if needs.int_to_str {
        layout.fn_int_to_str = Some(alloc_helper("__rt_int_to_str", &[Type::I32], &Type::I32));
    }
    if needs.float_to_str {
        layout.fn_float_to_str =
            Some(alloc_helper("__rt_float_to_str", &[Type::F64], &Type::I32));
    }
    if needs.cmd_buf {
        layout.fn_cmd_flush = Some(alloc_helper("__rt_cmd_flush", &[], &Type::Void));
    }

    let env_fn_ty = Type::Fn {
        params: Vec::new(),
        ret: Box::new(Type::Void),
    };
    if needs.invoke_void {
        layout.fn_invoke_void = Some(alloc_helper(
            "__rt_invoke_void",
            &[env_fn_ty.clone()],
            &Type::Void,
        ));
    }
    if needs.invoke_i32 {
        layout.fn_invoke_i32 = Some(alloc_helper(
            "__rt_invoke_i32",
            &[env_fn_ty.clone(), Type::I32],
            &Type::Void,
        ));
    }
    if needs.invoke_str {
        layout.fn_invoke_str = Some(alloc_helper(
            "__rt_invoke_str",
            &[env_fn_ty.clone(), Type::I32],
            &Type::Void,
        ));
    }
    if needs.alloc_str_export {
        layout.fn_alloc_str = Some(alloc_helper("__rt_alloc_str", &[Type::I32], &Type::I32));
    }

    for (i, inner) in needs.list_push.iter().enumerate() {
        let list_ty = Type::List(Box::new(inner.clone()));
        let idx = alloc_helper(
            &format!("__rt_gc_list_push_{}", i),
            &[list_ty, inner.clone()],
            &Type::Void,
        );
        layout.fn_list_push.insert(inner.clone(), idx);
    }
    for (i, inner) in needs.list_pop.iter().enumerate() {
        let list_ty = Type::List(Box::new(inner.clone()));
        let opt_ty = Type::Option(Box::new(inner.clone()));
        let idx = alloc_helper(&format!("__rt_gc_list_pop_{}", i), &[list_ty], &opt_ty);
        layout.fn_list_pop.insert(inner.clone(), idx);
    }
    for (i, inner) in needs.list_remove.iter().enumerate() {
        let list_ty = Type::List(Box::new(inner.clone()));
        let idx = alloc_helper(
            &format!("__rt_gc_list_remove_{}", i),
            &[list_ty, Type::I32],
            &Type::Void,
        );
        layout.fn_list_remove.insert(inner.clone(), idx);
    }

    // Construir firmas de función (después del rec group en Type Section)
    let mut func_sigs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut func_sig_map: HashMap<(Vec<u8>, Vec<u8>), u32> = HashMap::new();
    let func_type_base = reg.specs.len() as u32;

    let mut intern_sig = |p: Vec<u8>, r: Vec<u8>| -> u32 {
        let key = (p.clone(), r.clone());
        if let Some(&idx) = func_sig_map.get(&key) {
            return idx;
        }
        let idx = func_type_base + func_sigs.len() as u32;
        func_sigs.push(key.clone());
        func_sig_map.insert(key, idx);
        idx
    };

    let import_type_indices: Vec<u32> = module
        .imports
        .iter()
        .map(|imp| {
            let (p, r) = encode_sig(&imp.params, &imp.ret);
            intern_sig(p, r)
        })
        .collect();
    let extra_import_type_indices: Vec<u32> = extra_imports
        .iter()
        .map(|(_, _, ps, rt)| {
            let (p, r) = encode_sig(ps, rt);
            intern_sig(p, r)
        })
        .collect();
    let func_type_indices: Vec<u32> = module
        .funcs
        .iter()
        .map(|f| {
            let mut p = Vec::new();
            for (i, pt) in f.params.iter().enumerate() {
                if i == 0 && f.is_closure_fn {
                    p.push(0x63);
                    write_i32(&mut p, reg.env_base_idx as i32);
                } else {
                    reg.encode_val_type(pt, &mut p);
                }
            }
            let mut r = Vec::new();
            if f.ret != Type::Void && f.ret != Type::Never {
                reg.encode_val_type(&f.ret, &mut r);
            }
            intern_sig(p, r)
        })
        .collect();
    let helper_type_indices: Vec<u32> = helper_sigs
        .into_iter()
        .map(|(p, r)| intern_sig(p, r))
        .collect();

    // Pre-internar firmas indirectas para call_indirect
    let mut indirect_sig_map: HashMap<(Vec<u8>, Vec<u8>), u32> = HashMap::new();
    for f in &module.funcs {
        collect_indirect_sigs(
            &f.body,
            &reg,
            &mut intern_sig,
            &mut indirect_sig_map,
        );
    }
    let invoke_void_sig = if needs.invoke_void {
        let (p, r) = encode_sig(&[env_fn_ty.clone()], &Type::Void);
        Some(intern_sig(p, r))
    } else {
        None
    };
    let invoke_i32_sig = if needs.invoke_i32 {
        let (p, r) = encode_sig(&[env_fn_ty.clone(), Type::I32], &Type::Void);
        Some(intern_sig(p, r))
    } else {
        None
    };
    let invoke_str_sig = if needs.invoke_str {
        let (p, r) = encode_sig(&[env_fn_ty.clone(), Type::I32], &Type::Void);
        Some(intern_sig(p, r))
    } else {
        None
    };

    let main_heap_start = (module.string_pool.end_offset() + 7) & !7;
    let temp_base = main_heap_start + 512 * 1024;

    // Generar cuerpos de helpers runtime
    if needs.arena {
        if needs.dual_arena {
            runtime_bodies.push(body_alloc_dual(
                layout.heap_ptr_global.unwrap(),
                layout.temp_ptr_global.unwrap(),
                layout.arena_mode_global.unwrap(),
                temp_base + 512 * 1024,
                None,
            ));
        } else {
            runtime_bodies.push(body_alloc(layout.heap_ptr_global.unwrap(), None));
        }
    }
    if needs.memcpy {
        runtime_bodies.push(body_memcpy(options.features));
    }
    if needs.str_concat {
        runtime_bodies.push(body_str_concat(
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
            None,
        ));
    }
    if needs.str_eq {
        runtime_bodies.push(body_str_eq(options.features.simd));
    }
    if needs.str_slice {
        runtime_bodies.push(body_str_slice(
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
        ));
    }
    if needs.str_index_of {
        runtime_bodies.push(body_str_index_of(options.features.simd));
    }
    if needs.str_starts_with {
        runtime_bodies.push(body_str_starts_with(options.features.simd));
    }
    if needs.str_trim {
        runtime_bodies.push(body_str_trim(layout.fn_str_slice.unwrap()));
    }
    if needs.str_to_int {
        runtime_bodies.push(body_str_to_int(
            layout.fn_alloc.unwrap(),
            module.string_pool.none_ptr.unwrap_or(0),
        ));
    }
    if needs.char_to_str {
        runtime_bodies.push(body_char_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.int_to_str {
        runtime_bodies.push(body_int_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.float_to_str {
        runtime_bodies.push(body_float_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.cmd_buf {
        runtime_bodies.push(body_cmd_flush(
            layout.cmd_ptr_global.unwrap(),
            layout.fn_dom_flush.unwrap(),
        ));
    }
    if needs.invoke_void {
        runtime_bodies.push(body_gc_invoke(reg.env_base_idx, invoke_void_sig.unwrap(), false));
    }
    if needs.invoke_i32 {
        runtime_bodies.push(body_gc_invoke(reg.env_base_idx, invoke_i32_sig.unwrap(), true));
    }
    if needs.invoke_str {
        runtime_bodies.push(body_gc_invoke(reg.env_base_idx, invoke_str_sig.unwrap(), true));
    }
    if needs.alloc_str_export {
        runtime_bodies.push(body_alloc_str(layout.fn_alloc.unwrap()));
    }
    for inner in &needs.list_push {
        let arr_tidx = reg.list_arr_map[inner];
        let box_tidx = reg.list_box_map[inner];
        runtime_bodies.push(body_gc_list_push(&reg, inner, arr_tidx, box_tidx));
    }
    for inner in &needs.list_pop {
        let opt_ty = Type::Option(Box::new(inner.clone()));
        let arr_tidx = reg.list_arr_map[inner];
        let box_tidx = reg.list_box_map[inner];
        let none_tidx = reg.enum_variant_map[&(opt_ty.clone(), 0)];
        let some_tidx = reg.enum_variant_map[&(opt_ty, 1)];
        runtime_bodies.push(body_gc_list_pop(arr_tidx, box_tidx, none_tidx, some_tidx));
    }
    for inner in &needs.list_remove {
        let arr_tidx = reg.list_arr_map[inner];
        let box_tidx = reg.list_box_map[inner];
        runtime_bodies.push(body_gc_list_remove(arr_tidx, box_tidx));
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"\0asm");
    out.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]);

    // 1. Type Section: 1 rec group + func signatures
    {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1 + func_sigs.len() as u32);
        reg.encode_rec_group(&mut sec);
        for (p, r) in &func_sigs {
            sec.push(0x60);
            write_u32(&mut sec, count_val_types(p));
            sec.extend_from_slice(p);
            write_u32(&mut sec, count_val_types(r));
            sec.extend_from_slice(r);
        }
        write_section(&mut out, 1, &sec);
    }

    // 2. Import Section
    let total_imports = module.imports.len() + extra_imports.len();
    if total_imports > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, total_imports as u32);
        for (imp, &tidx) in module.imports.iter().zip(&import_type_indices) {
            write_name(&mut sec, &imp.module);
            write_name(&mut sec, &imp.field);
            sec.push(0x00);
            write_u32(&mut sec, tidx);
        }
        for ((m, f, _, _), &tidx) in extra_imports.iter().zip(&extra_import_type_indices) {
            write_name(&mut sec, m);
            write_name(&mut sec, f);
            sec.push(0x00);
            write_u32(&mut sec, tidx);
        }
        write_section(&mut out, 2, &sec);
    }

    // 3. Function Section
    let total_defined = func_type_indices.len() + helper_type_indices.len();
    if total_defined > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, total_defined as u32);
        for &tidx in &func_type_indices {
            write_u32(&mut sec, tidx);
        }
        for &tidx in &helper_type_indices {
            write_u32(&mut sec, tidx);
        }
        write_section(&mut out, 3, &sec);
    }

    // 4. Table Section (funcref)
    if !module.fn_table.is_empty() || needs.invoke_void || needs.invoke_i32 || needs.invoke_str {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x70); // funcref
        sec.push(0x00);
        write_u32(&mut sec, module.fn_table.len() as u32);
        write_section(&mut out, 4, &sec);
    }

    // 5. Memory Section
    let min_bytes = if needs.dual_arena {
        temp_base + 512 * 1024
    } else {
        main_heap_start
    };
    let min_pages = (min_bytes as usize).div_ceil(65536).max(1) as u32;
    {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x00);
        write_u32(&mut sec, min_pages);
        write_section(&mut out, 5, &sec);
    }

    // 6. Global Section
    let extra_globals = usize::from(needs.arena)
        + if needs.dual_arena { 2 } else { 0 }
        + usize::from(needs.cmd_buf);
    let total_globals = module.globals.len() + extra_globals;
    if total_globals > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, total_globals as u32);
        for g in &module.globals {
            reg.encode_val_type(&g.ty, &mut sec);
            sec.push(if g.mutable { 0x01 } else { 0x00 });
            match &g.ty {
                Type::Option(_) => {
                    if let Some(&none_tidx) = reg.enum_variant_map.get(&(g.ty.clone(), 0)) {
                        sec.push(0x41);
                        write_i32(&mut sec, 0);
                        sec.extend_from_slice(&[0xFB, 0x00]);
                        write_u32(&mut sec, none_tidx);
                    } else {
                        sec.push(0xD0);
                        write_i32(&mut sec, reg.enum_base_map[&g.ty] as i32);
                    }
                }
                Type::Struct(sid) => {
                    sec.push(0xD0);
                    write_i32(&mut sec, reg.struct_indices[*sid as usize] as i32);
                }
                Type::Enum(_) | Type::Result(_, _) => {
                    sec.push(0xD0);
                    write_i32(&mut sec, reg.enum_base_map[&g.ty] as i32);
                }
                Type::List(inner) => {
                    let arr_tidx = reg.list_arr_map[inner.as_ref()];
                    let box_tidx = reg.list_box_map[inner.as_ref()];
                    sec.push(0x41);
                    write_i32(&mut sec, 0);
                    sec.extend_from_slice(&[0xFB, 0x08]);
                    write_u32(&mut sec, arr_tidx);
                    write_u32(&mut sec, 0);
                    sec.extend_from_slice(&[0xFB, 0x00]);
                    write_u32(&mut sec, box_tidx);
                }
                Type::Fn { .. } => {
                    sec.push(0xD0);
                    write_i32(&mut sec, reg.env_base_idx as i32);
                }
                Type::Tuple(elems) => {
                    sec.push(0xD0);
                    write_i32(&mut sec, reg.tuple_map[elems] as i32);
                }
                _ => match g.init {
                    ConstValue::I32(v) => {
                        sec.push(0x41);
                        write_i32(&mut sec, v);
                    }
                    ConstValue::I64(v) => {
                        sec.push(0x42);
                        write_i64(&mut sec, v);
                    }
                    ConstValue::F32(v) => {
                        sec.push(0x43);
                        write_f32(&mut sec, v);
                    }
                    ConstValue::F64(v) => {
                        sec.push(0x44);
                        write_f64(&mut sec, v);
                    }
                },
            }
            sec.push(0x0B);
        }
        if needs.arena {
            sec.extend_from_slice(&[0x7F, 0x01, 0x41]);
            write_i32(&mut sec, main_heap_start as i32);
            sec.push(0x0B);
        }
        if needs.dual_arena {
            sec.extend_from_slice(&[0x7F, 0x01, 0x41]);
            write_i32(&mut sec, temp_base as i32);
            sec.push(0x0B);
            sec.extend_from_slice(&[0x7F, 0x01, 0x41]);
            write_i32(&mut sec, 0);
            sec.push(0x0B);
        }
        if needs.cmd_buf {
            sec.extend_from_slice(&[0x7F, 0x01, 0x41]);
            write_i32(&mut sec, 0);
            sec.push(0x0B);
        }
        write_section(&mut out, 6, &sec);
    }

    // 7. Export Section
    {
        let mut extra_exports: Vec<(&str, u32)> = Vec::new();
        if let Some(idx) = layout.fn_invoke_void {
            extra_exports.push(("__rt_invoke_void", idx));
        }
        if let Some(idx) = layout.fn_invoke_i32 {
            extra_exports.push(("__rt_invoke_i32", idx));
        }
        if let Some(idx) = layout.fn_invoke_str {
            extra_exports.push(("__rt_invoke_str", idx));
        }
        if let Some(idx) = layout.fn_alloc_str {
            extra_exports.push(("__rt_alloc_str", idx));
        }

        let mut sec = Vec::new();
        write_u32(
            &mut sec,
            1 + module.exports.len() as u32 + extra_exports.len() as u32,
        );
        write_name(&mut sec, "memory");
        sec.push(0x02);
        write_u32(&mut sec, 0);
        for exp in &module.exports {
            write_name(&mut sec, &exp.alias);
            match exp.kind {
                ExportKind::Func(idx) => {
                    sec.push(0x00);
                    write_u32(&mut sec, remap_func_idx(idx, orig_imp_count, import_shift));
                }
                ExportKind::Global(idx) => {
                    sec.push(0x03);
                    write_u32(&mut sec, idx);
                }
            }
        }
        for (name, idx) in extra_exports {
            write_name(&mut sec, name);
            sec.push(0x00);
            write_u32(&mut sec, idx);
        }
        write_section(&mut out, 7, &sec);
    }

    // 9. Element Section (funcref)
    if !module.fn_table.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x00);
        sec.push(0x41);
        write_i32(&mut sec, 0);
        sec.push(0x0B);
        write_u32(&mut sec, module.fn_table.len() as u32);
        for &fidx in &module.fn_table {
            write_u32(&mut sec, remap_func_idx(fidx, orig_imp_count, import_shift));
        }
        write_section(&mut out, 9, &sec);
    }

    // 10. Code Section
    let total_code_funcs = module.funcs.len() + runtime_bodies.len();
    if total_code_funcs > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, total_code_funcs as u32);
        for f in &module.funcs {
            let body = emit_gc_func(
                module,
                f,
                orig_imp_count,
                import_shift,
                &reg,
                &layout,
                &indirect_sig_map,
                options.release,
                options.tail_calls,
            );
            write_vec_bytes(&mut sec, &body);
        }
        for rb in &runtime_bodies {
            write_vec_bytes(&mut sec, rb);
        }
        write_section(&mut out, 10, &sec);
    }

    // 11. Data Section
    if !module.string_pool.bytes.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x00);
        sec.push(0x41);
        write_i32(&mut sec, module.string_pool.base_offset as i32);
        sec.push(0x0B);
        write_vec_bytes(&mut sec, &module.string_pool.bytes);
        write_section(&mut out, 11, &sec);
    }

    // Custom "name" section en debug
    if !options.release {
        let mut payload = Vec::new();
        write_name(&mut payload, "name");
        let mut sub0 = Vec::new();
        write_name(&mut sub0, &module.name);
        payload.push(0);
        write_vec_bytes(&mut payload, &sub0);

        let total_funcs =
            module.imports.len() + extra_imports.len() + module.funcs.len() + layout.helper_names.len();
        let mut sub1 = Vec::new();
        write_u32(&mut sub1, total_funcs as u32);
        let mut idx = 0u32;
        for imp in &module.imports {
            write_u32(&mut sub1, idx);
            write_name(&mut sub1, &imp.local_name);
            idx += 1;
        }
        for (_, f, _, _) in &extra_imports {
            write_u32(&mut sub1, idx);
            write_name(&mut sub1, f);
            idx += 1;
        }
        for f in &module.funcs {
            write_u32(&mut sub1, idx);
            write_name(&mut sub1, &f.name);
            idx += 1;
        }
        for (hidx, hname) in &layout.helper_names {
            write_u32(&mut sub1, *hidx);
            write_name(&mut sub1, hname);
        }
        payload.push(1);
        write_vec_bytes(&mut payload, &sub1);
        write_section(&mut out, 0, &payload);
    }

    out
}

/// Cuenta cuántos valtypes hay en un buffer codificado (incluyendo `0x63 <s33>`).
fn count_val_types(bytes: &[u8]) -> u32 {
    let mut count = 0u32;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        i += 1;
        if b == 0x63 || b == 0x64 {
            while i < bytes.len() && (bytes[i] & 0x80) != 0 {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
        }
        count += 1;
    }
    count
}

fn collect_indirect_sigs(
    block: &TypedBlock,
    reg: &GcTypeRegistry,
    intern_sig: &mut impl FnMut(Vec<u8>, Vec<u8>) -> u32,
    map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
) {
    for s in &block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                collect_expr_indirect_sigs(value, reg, intern_sig, map);
            }
            TypedStmt::While { cond, body, .. } => {
                collect_expr_indirect_sigs(cond, reg, intern_sig, map);
                collect_indirect_sigs(body, reg, intern_sig, map);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                collect_expr_indirect_sigs(e, reg, intern_sig, map);
            }
            _ => {}
        }
    }
    if let Some(t) = &block.tail {
        collect_expr_indirect_sigs(t, reg, intern_sig, map);
    }
}

fn collect_expr_indirect_sigs(
    expr: &TypedExpr,
    reg: &GcTypeRegistry,
    intern_sig: &mut impl FnMut(Vec<u8>, Vec<u8>) -> u32,
    map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
) {
    match &expr.kind {
        TypedExprKind::CallIndirect {
            callee,
            args,
            param_tys: params,
            ret_ty: ret,
        } => {
            collect_expr_indirect_sigs(callee, reg, intern_sig, map);
            for a in args {
                collect_expr_indirect_sigs(a, reg, intern_sig, map);
            }
            let mut p = Vec::new();
            p.push(0x63);
            write_i32(&mut p, reg.env_base_idx as i32);
            for pt in params {
                reg.encode_val_type(pt, &mut p);
            }
            let mut r = Vec::new();
            if *ret != Type::Void && *ret != Type::Never {
                reg.encode_val_type(ret, &mut r);
            }
            let key = (p.clone(), r.clone());
            if !map.contains_key(&key) {
                let idx = intern_sig(p, r);
                map.insert(key, idx);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => collect_expr_indirect_sigs(e, reg, intern_sig, map),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            collect_expr_indirect_sigs(lhs, reg, intern_sig, map);
            collect_expr_indirect_sigs(rhs, reg, intern_sig, map);
        }
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                collect_expr_indirect_sigs(a, reg, intern_sig, map);
            }
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => {
            for (_, _, e) in fields {
                collect_expr_indirect_sigs(e, reg, intern_sig, map);
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_indirect_sigs(scrutinee, reg, intern_sig, map);
            for arm in arms {
                collect_expr_indirect_sigs(&arm.body, reg, intern_sig, map);
            }
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr_indirect_sigs(cond, reg, intern_sig, map);
            collect_indirect_sigs(then_branch, reg, intern_sig, map);
            if let Some(eb) = else_branch {
                collect_expr_indirect_sigs(eb, reg, intern_sig, map);
            }
        }
        TypedExprKind::Block(blk) => collect_indirect_sigs(blk, reg, intern_sig, map),
        _ => {}
    }
}

fn body_gc_invoke(env_base_idx: u32, sig_idx: u32, has_arg: bool) -> Vec<u8> {
    let mut c = Vec::new();
    write_u32(&mut c, 0); // 0 locals
    c.extend_from_slice(&[0x20, 0x00]); // env
    if has_arg {
        c.extend_from_slice(&[0x20, 0x01]); // arg
    }
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]); // struct.get env_base 0 (table_idx)
    write_u32(&mut c, env_base_idx);
    write_u32(&mut c, 0);
    c.push(0x11); // call_indirect
    write_u32(&mut c, sig_idx);
    write_u32(&mut c, 0);
    c.push(0x0B);
    c
}

fn body_gc_list_push(reg: &GcTypeRegistry, elem_ty: &Type, arr_tidx: u32, box_tidx: u32) -> Vec<u8> {
    // params: 0=list, 1=val; locals: 2=len(i32), 3=arr(ref null arr_tidx), 4=cap(i32), 5=new_cap(i32), 6=new_arr(ref null arr_tidx)
    let mut c = Vec::new();
    write_u32(&mut c, 5);
    write_u32(&mut c, 1);
    c.push(0x7F); // 2: len
    write_u32(&mut c, 1);
    c.push(0x63);
    write_i32(&mut c, arr_tidx as i32); // 3: arr
    write_u32(&mut c, 1);
    c.push(0x7F); // 4: cap
    write_u32(&mut c, 1);
    c.push(0x7F); // 5: new_cap
    write_u32(&mut c, 1);
    c.push(0x63);
    write_i32(&mut c, arr_tidx as i32); // 6: new_arr

    let _ = elem_ty;
    let _ = reg;

    // len = struct.get box 0
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    c.extend_from_slice(&[0x21, 0x02]);
    // arr = struct.get box 1
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 1);
    c.extend_from_slice(&[0x21, 0x03]);
    // cap = array.len arr
    c.extend_from_slice(&[0x20, 0x03, 0xFB, 0x0F, 0x21, 0x04]);
    // if len >= cap { grow }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x04, 0x4E, 0x04, 0x40]);
    // new_cap = if cap < 4 { 4 } else { cap * 2 }
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x04, 0x48, 0x04, 0x7F, 0x41, 0x04, 0x05, 0x20, 0x04, 0x41, 0x02, 0x6C, 0x0B, 0x21, 0x05]);
    // new_arr = array.new_default arr_tidx new_cap
    c.extend_from_slice(&[0x20, 0x05, 0xFB, 0x07]);
    write_u32(&mut c, arr_tidx);
    c.extend_from_slice(&[0x21, 0x06]);
    // array.copy new_arr 0 arr 0 len
    c.extend_from_slice(&[0x20, 0x06, 0x41, 0x00, 0x20, 0x03, 0x41, 0x00, 0x20, 0x02, 0xFB, 0x11]);
    write_u32(&mut c, arr_tidx);
    write_u32(&mut c, arr_tidx);
    // arr = new_arr; struct.set box 1 arr
    c.extend_from_slice(&[0x20, 0x06, 0x21, 0x03]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x03, 0xFB, 0x05]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 1);
    c.push(0x0B); // end if
    // array.set arr len val
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x02, 0x20, 0x01, 0xFB, 0x0E]);
    write_u32(&mut c, arr_tidx);
    // struct.set box 0 (len + 1)
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x02, 0x41, 0x01, 0x6A, 0xFB, 0x05]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    c.push(0x0B);
    c
}

fn body_gc_list_pop(arr_tidx: u32, box_tidx: u32, none_tidx: u32, some_tidx: u32) -> Vec<u8> {
    // params: 0=list; locals: 1=len(i32), 2=arr(ref null arr_tidx)
    let mut c = Vec::new();
    write_u32(&mut c, 2);
    write_u32(&mut c, 1);
    c.push(0x7F);
    write_u32(&mut c, 1);
    c.push(0x63);
    write_i32(&mut c, arr_tidx as i32);

    // len = struct.get box 0
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    c.extend_from_slice(&[0x21, 0x01]);
    // if len == 0 { return struct.new none(0) }
    c.extend_from_slice(&[0x20, 0x01, 0x45, 0x04, 0x40, 0x41, 0x00, 0xFB, 0x00]);
    write_u32(&mut c, none_tidx);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // len = len - 1; struct.set box 0 len
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x01, 0x6B, 0x21, 0x01]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x01, 0xFB, 0x05]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    // return struct.new some(1, array.get (struct.get box 1) len)
    c.extend_from_slice(&[0x41, 0x01, 0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 1);
    c.extend_from_slice(&[0x20, 0x01, 0xFB, 0x0B]);
    write_u32(&mut c, arr_tidx);
    c.extend_from_slice(&[0xFB, 0x00]);
    write_u32(&mut c, some_tidx);
    c.push(0x0B);
    c
}

fn body_gc_list_remove(arr_tidx: u32, box_tidx: u32) -> Vec<u8> {
    // params: 0=list, 1=idx; locals: 2=len(i32), 3=arr(ref null arr_tidx)
    let mut c = Vec::new();
    write_u32(&mut c, 2);
    write_u32(&mut c, 1);
    c.push(0x7F);
    write_u32(&mut c, 1);
    c.push(0x63);
    write_i32(&mut c, arr_tidx as i32);

    // len = struct.get box 0
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    c.extend_from_slice(&[0x21, 0x02]);
    // if idx < 0 || idx >= len { return }
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x00, 0x48, 0x20, 0x01, 0x20, 0x02, 0x4E, 0x72, 0x04, 0x40, 0x0F, 0x0B]);
    // arr = struct.get box 1
    c.extend_from_slice(&[0x20, 0x00, 0xFB, 0x02]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 1);
    c.extend_from_slice(&[0x21, 0x03]);
    // count = len - idx - 1; if count > 0 { array.copy arr idx arr (idx+1) count }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x6B, 0x41, 0x01, 0x6B, 0x41, 0x00, 0x4A, 0x04, 0x40]);
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x01, 0x20, 0x03, 0x20, 0x01, 0x41, 0x01, 0x6A, 0x20, 0x02, 0x20, 0x01, 0x6B, 0x41, 0x01, 0x6B, 0xFB, 0x11]);
    write_u32(&mut c, arr_tidx);
    write_u32(&mut c, arr_tidx);
    c.push(0x0B);
    // struct.set box 0 (len - 1)
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x02, 0x41, 0x01, 0x6B, 0xFB, 0x05]);
    write_u32(&mut c, box_tidx);
    write_u32(&mut c, 0);
    c.push(0x0B);
    c
}

fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    write_vec_bytes(out, payload);
}

fn emit_gc_func(
    module: &TypedModule,
    f: &TypedFunc,
    orig_imp_count: u32,
    import_shift: u32,
    reg: &GcTypeRegistry,
    layout: &GcLayout,
    indirect_sig_map: &HashMap<(Vec<u8>, Vec<u8>), u32>,
    release: bool,
    tail_calls: bool,
) -> Vec<u8> {
    let base_local_idx = (f.params.len() + f.locals.len()) as u32;
    let mut body_bytes = Vec::new();
    let mut extra_locals = Vec::new();

    {
        let mut em = GcEmitter {
            module,
            code: &mut body_bytes,
            orig_imp_count,
            import_shift,
            reg,
            layout,
            indirect_sig_map,
            release,
            cur_func: f,
            base_local_idx,
            extra_locals: &mut extra_locals,
            control_stack: Vec::new(),
            tails: TailCalls::analyze(f, tail_calls),
        };
        em.emit_block(&f.body);
        if f.ret == Type::Void && f.body.ty != Type::Void && f.body.ty != Type::Never {
            em.code.push(0x1A);
        }
        em.code.push(0x0B);
    }

    let total_locals = f.locals.len() + extra_locals.len();
    let mut full = Vec::new();
    write_u32(&mut full, total_locals as u32);
    for lty in &f.locals {
        write_u32(&mut full, 1);
        reg.encode_val_type(lty, &mut full);
    }
    for lty in &extra_locals {
        write_u32(&mut full, 1);
        reg.encode_val_type(lty, &mut full);
    }
    full.extend_from_slice(&body_bytes);
    full
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GcFrame {
    WhileBreak,
    WhileLoop,
    Other,
}

struct GcEmitter<'a> {
    module: &'a TypedModule,
    code: &'a mut Vec<u8>,
    orig_imp_count: u32,
    import_shift: u32,
    reg: &'a GcTypeRegistry,
    layout: &'a GcLayout,
    indirect_sig_map: &'a HashMap<(Vec<u8>, Vec<u8>), u32>,
    release: bool,
    cur_func: &'a TypedFunc,
    base_local_idx: u32,
    extra_locals: &'a mut Vec<Type>,
    control_stack: Vec<GcFrame>,
    tails: TailCalls,
}

impl<'a> GcEmitter<'a> {
    fn alloc_scratch(&mut self, ty: Type) -> u32 {
        let idx = self.base_local_idx + self.extra_locals.len() as u32;
        self.extra_locals.push(ty);
        idx
    }

    fn break_depth(&self) -> u32 {
        for (d, f) in self.control_stack.iter().rev().enumerate() {
            if *f == GcFrame::WhileBreak {
                return d as u32;
            }
        }
        0
    }

    fn continue_depth(&self) -> u32 {
        for (d, f) in self.control_stack.iter().rev().enumerate() {
            if *f == GcFrame::WhileLoop {
                return d as u32;
            }
        }
        0
    }

    fn emit_block_type(&mut self, ty: &Type) {
        if *ty == Type::Void || *ty == Type::Never {
            self.code.push(0x40);
        } else {
            self.reg.encode_val_type(ty, self.code);
        }
    }

    fn emit_block(&mut self, blk: &TypedBlock) {
        for s in &blk.stmts {
            self.emit_stmt(s);
        }
        if let Some(t) = &blk.tail {
            self.emit_expr(t);
        }
    }

    fn emit_stmt(&mut self, s: &TypedStmt) {
        match s {
            TypedStmt::LocalSet { idx, value, .. } => {
                self.emit_expr(value);
                self.code.push(0x21);
                write_u32(self.code, *idx);
            }
            TypedStmt::GlobalSet { idx, value, .. } => {
                self.emit_expr(value);
                self.code.push(0x24);
                write_u32(self.code, *idx);
            }
            TypedStmt::While { cond, body, .. } => {
                self.code.extend_from_slice(&[0x02, 0x40]);
                self.control_stack.push(GcFrame::WhileBreak);
                self.code.extend_from_slice(&[0x03, 0x40]);
                self.control_stack.push(GcFrame::WhileLoop);
                self.emit_expr(cond);
                self.code.extend_from_slice(&[0x45, 0x0D, 0x01]);
                self.emit_block(body);
                if body.ty != Type::Void && body.ty != Type::Never {
                    self.code.push(0x1A);
                }
                self.code.extend_from_slice(&[0x0C, 0x00, 0x0B]);
                self.control_stack.pop();
                self.code.push(0x0B);
                self.control_stack.pop();
            }
            TypedStmt::Break(_) => {
                let d = self.break_depth();
                self.code.push(0x0C);
                write_u32(self.code, d);
            }
            TypedStmt::Continue(_) => {
                let d = self.continue_depth();
                self.code.push(0x0C);
                write_u32(self.code, d);
            }
            TypedStmt::Return(opt, _) => {
                if let Some(e) = opt {
                    self.emit_expr(e);
                }
                self.code.push(0x0F);
            }
            TypedStmt::Expr(e) => {
                self.emit_expr(e);
                if e.ty != Type::Void && e.ty != Type::Never {
                    self.code.push(0x1A);
                }
            }
        }
    }

    fn emit_trap(&mut self, msg_ptr: u32, span: crate::span::Span) {
        if let Some(trap_fn) = self.layout.fn_trap {
            self.code.push(0x41);
            write_i32(self.code, msg_ptr as i32);
            self.code.push(0x41);
            write_i32(self.code, span.line as i32);
            self.code.push(0x41);
            write_i32(self.code, trap_place(span));
            self.code.push(0x10);
            write_u32(self.code, trap_fn);
        }
        self.code.push(0x00); // unreachable
    }

    fn emit_cmd_write_header(&mut self, op: u8, bytes_needed: u32, handle: &TypedExpr) -> u32 {
        let cmd_global = self.layout.cmd_ptr_global.unwrap();
        let ptr_local = self.alloc_scratch(Type::I32);
        // if cmd_ptr + bytes_needed > 1008 { cmd_flush() }
        self.code.push(0x23);
        write_u32(self.code, cmd_global);
        self.code.push(0x41);
        write_i32(self.code, bytes_needed as i32);
        self.code.push(0x6A);
        self.code.push(0x41);
        write_i32(self.code, 1008);
        self.code.push(0x4A);
        self.code.extend_from_slice(&[0x04, 0x40, 0x10]);
        write_u32(self.code, self.layout.fn_cmd_flush.unwrap());
        self.code.push(0x0B);

        // ptr = 16 + cmd_ptr
        self.code.push(0x41);
        write_i32(self.code, 16);
        self.code.push(0x23);
        write_u32(self.code, cmd_global);
        self.code.push(0x6A);
        self.code.push(0x21);
        write_u32(self.code, ptr_local);

        // mem[ptr] = op
        self.code.push(0x20);
        write_u32(self.code, ptr_local);
        self.code.push(0x41);
        write_i32(self.code, op as i32);
        self.code.extend_from_slice(&[0x3A, 0x00, 0x00]);

        // mem[ptr + 1] = handle
        self.code.push(0x20);
        write_u32(self.code, ptr_local);
        self.emit_expr(handle);
        self.code.extend_from_slice(&[0x36, 0x02, 0x01]);

        // cmd_ptr += bytes_needed
        self.code.push(0x23);
        write_u32(self.code, cmd_global);
        self.code.push(0x41);
        write_i32(self.code, bytes_needed as i32);
        self.code.push(0x6A);
        self.code.push(0x24);
        write_u32(self.code, cmd_global);

        ptr_local
    }

    fn emit_expr(&mut self, expr: &TypedExpr) {
        self.emit_expr_inner(expr);
        // Igual que en `wasm_binary`: lo que nunca termina no deja valor en la pila.
        if expr.ty == Type::Never && !matches!(expr.kind, TypedExprKind::Panic { .. }) {
            self.code.push(0x00);
        }
    }

    fn emit_expr_inner(&mut self, expr: &TypedExpr) {
        match &expr.kind {
            TypedExprKind::I32Const(v) => {
                if matches!(expr.ty, Type::Option(_)) {
                    let none_tidx = self.reg.enum_variant_map[&(expr.ty.clone(), 0)];
                    self.code.push(0x41);
                    write_i32(self.code, 0);
                    self.code.extend_from_slice(&[0xFB, 0x00]);
                    write_u32(self.code, none_tidx);
                } else {
                    self.code.push(0x41);
                    write_i32(self.code, *v);
                }
            }
            TypedExprKind::I64Const(v) => {
                self.code.push(0x42);
                write_i64(self.code, *v);
            }
            TypedExprKind::F32Const(v) => {
                self.code.push(0x43);
                write_f32(self.code, *v);
            }
            TypedExprKind::F64Const(v) => {
                self.code.push(0x44);
                write_f64(self.code, *v);
            }
            TypedExprKind::StrPtr(ptr) => {
                self.code.push(0x41);
                write_i32(self.code, *ptr as i32);
            }
            TypedExprKind::LocalGet(idx) => {
                self.code.push(0x20);
                write_u32(self.code, *idx);
            }
            TypedExprKind::GlobalGet(idx) => {
                self.code.push(0x23);
                write_u32(self.code, *idx);
            }
            TypedExprKind::StructNew {
                struct_id, fields, ..
            } => {
                for (_, _, fe) in fields {
                    self.emit_expr(fe);
                }
                let tidx = if *struct_id == u32::MAX {
                    if let Type::Tuple(elems) = &expr.ty {
                        self.reg.tuple_map[elems]
                    } else {
                        0
                    }
                } else {
                    self.reg.struct_indices[*struct_id as usize]
                };
                self.code.extend_from_slice(&[0xFB, 0x00]); // struct.new
                write_u32(self.code, tidx);
            }
            TypedExprKind::FieldGet {
                target,
                struct_id,
                field_idx,
                ..
            } => {
                self.emit_expr(target);
                if *struct_id == u32::MAX {
                    if let Type::Tuple(elems) = &target.ty {
                        let tidx = self.reg.tuple_map[elems];
                        self.code.extend_from_slice(&[0xFB, 0x02]);
                        write_u32(self.code, tidx);
                        write_u32(self.code, *field_idx);
                    } else {
                        // Acceso a captura en __env de clausura
                        let env_sub = self.reg.env_sub_map[&self.cur_func.closure_env_types];
                        self.code.extend_from_slice(&[0xFB, 0x17]); // ref.cast null
                        write_i32(self.code, env_sub as i32);
                        self.code.extend_from_slice(&[0xFB, 0x02]); // struct.get
                        write_u32(self.code, env_sub);
                        write_u32(self.code, *field_idx);
                    }
                } else {
                    let tidx = self.reg.struct_indices[*struct_id as usize];
                    self.code.extend_from_slice(&[0xFB, 0x02]);
                    write_u32(self.code, tidx);
                    write_u32(self.code, *field_idx);
                }
            }
            TypedExprKind::TagNew { tag, fields, .. } => {
                self.code.push(0x41);
                write_i32(self.code, *tag as i32);
                for (_, _, fe) in fields {
                    self.emit_expr(fe);
                }
                let tidx = self.reg.enum_variant_map[&(expr.ty.clone(), *tag)];
                self.code.extend_from_slice(&[0xFB, 0x00]); // struct.new
                write_u32(self.code, tidx);
            }
            TypedExprKind::ListNew { elem_ty, elems } => {
                let arr_tidx = self.reg.list_arr_map[elem_ty];
                let box_tidx = self.reg.list_box_map[elem_ty];
                let box_local = self.alloc_scratch(Type::List(Box::new(elem_ty.clone())));

                // Crear caja: struct.new box(len, ref.null arr)
                self.code.push(0x41);
                write_i32(self.code, elems.len() as i32);
                self.code.push(0xD0);
                write_i32(self.code, arr_tidx as i32);
                self.code.extend_from_slice(&[0xFB, 0x00]);
                write_u32(self.code, box_tidx);
                self.code.push(0x22);
                write_u32(self.code, box_local);

                // Construir array y asignarlo al campo 1 de box
                for el in elems {
                    self.emit_expr(el);
                }
                self.code.extend_from_slice(&[0xFB, 0x08]); // array.new_fixed
                write_u32(self.code, arr_tidx);
                write_u32(self.code, elems.len() as u32);
                self.code.extend_from_slice(&[0xFB, 0x05]); // struct.set box 1
                write_u32(self.code, box_tidx);
                write_u32(self.code, 1);

                self.code.push(0x20);
                write_u32(self.code, box_local);
            }
            TypedExprKind::ListGet {
                target,
                index,
                elem_ty,
            } => {
                let arr_tidx = self.reg.list_arr_map[elem_ty];
                let box_tidx = self.reg.list_box_map[elem_ty];
                let box_local = self.alloc_scratch(Type::List(Box::new(elem_ty.clone())));
                let idx_local = self.alloc_scratch(Type::I32);
                self.emit_expr(target);
                self.code.push(0x21);
                write_u32(self.code, box_local);
                self.emit_expr(index);
                self.code.push(0x21);
                write_u32(self.code, idx_local);

                if !self.release {
                    // if idx < 0 || idx >= box.len { trap }
                    self.code.push(0x20);
                    write_u32(self.code, idx_local);
                    self.code.extend_from_slice(&[0x41, 0x00, 0x48]); // < 0
                    self.code.push(0x20);
                    write_u32(self.code, idx_local);
                    self.code.push(0x20);
                    write_u32(self.code, box_local);
                    self.code.extend_from_slice(&[0xFB, 0x02]);
                    write_u32(self.code, box_tidx);
                    write_u32(self.code, 0);
                    self.code.extend_from_slice(&[0x4E, 0x72, 0x04, 0x40]); // >= len, or, if
                    self.emit_trap(0, expr.span);
                    self.code.push(0x0B);
                }

                self.code.push(0x20);
                write_u32(self.code, box_local);
                self.code.extend_from_slice(&[0xFB, 0x02]);
                write_u32(self.code, box_tidx);
                write_u32(self.code, 1);
                self.code.push(0x20);
                write_u32(self.code, idx_local);
                self.code.extend_from_slice(&[0xFB, 0x0B]); // array.get
                write_u32(self.code, arr_tidx);
            }
            TypedExprKind::ClosureNew {
                table_idx,
                captures,
            } => {
                self.code.push(0x41);
                write_i32(self.code, *table_idx as i32);
                let mut cap_tys = Vec::with_capacity(captures.len());
                for (_, cty, ce) in captures {
                    cap_tys.push(cty.clone());
                    self.emit_expr(ce);
                }
                let env_sub = self.reg.env_sub_map[&cap_tys];
                self.code.extend_from_slice(&[0xFB, 0x00]); // struct.new
                write_u32(self.code, env_sub);
            }
            TypedExprKind::CallIndirect {
                callee,
                args,
                param_tys: params,
                ret_ty: ret,
            } => {
                let env_ty = Type::Fn {
                    params: params.clone(),
                    ret: Box::new(ret.clone()),
                };
                let env_local = self.alloc_scratch(env_ty);
                self.emit_expr(callee);
                self.code.push(0x22);
                write_u32(self.code, env_local);
                for a in args {
                    self.emit_expr(a);
                }
                self.code.push(0x20);
                write_u32(self.code, env_local);
                self.code.extend_from_slice(&[0xFB, 0x02]);
                write_u32(self.code, self.reg.env_base_idx);
                write_u32(self.code, 0);

                let mut p = Vec::new();
                p.push(0x63);
                write_i32(&mut p, self.reg.env_base_idx as i32);
                for pt in params {
                    self.reg.encode_val_type(pt, &mut p);
                }
                let mut r = Vec::new();
                if *ret != Type::Void && *ret != Type::Never {
                    self.reg.encode_val_type(ret, &mut r);
                }
                let sig_idx = self.indirect_sig_map[&(p, r)];
                let tail = self.tails.contains(expr);
                self.code.push(if tail { 0x13 } else { 0x11 });
                write_u32(self.code, sig_idx);
                write_u32(self.code, 0);
            }
            TypedExprKind::StrConcat { lhs, rhs } => {
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_concat.unwrap());
            }
            TypedExprKind::StrEq { lhs, rhs, negate } => {
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_eq.unwrap());
                if *negate {
                    self.code.push(0x45);
                }
            }
            TypedExprKind::Cast {
                expr: inner,
                from,
                to,
            } => {
                self.emit_expr(inner);
                if from == to || (*from == Type::Bool && *to == Type::I32) {
                    return;
                }
                if *from == Type::I32 && *to == Type::Bool {
                    self.code.extend_from_slice(&[0x41, 0x00, 0x47]);
                    return;
                }
                let op = match (from, to) {
                    (Type::I32, Type::I64) => 0xAC,
                    (Type::I32, Type::F32) => 0xB2,
                    (Type::I32, Type::F64) => 0xB7,
                    (Type::I64, Type::I32) => 0xA7,
                    (Type::I64, Type::F32) => 0xB4,
                    (Type::I64, Type::F64) => 0xB9,
                    (Type::F32, Type::I32) => 0xA8,
                    (Type::F32, Type::I64) => 0xAE,
                    (Type::F32, Type::F64) => 0xBB,
                    (Type::F64, Type::I32) => 0xAA,
                    (Type::F64, Type::I64) => 0xB0,
                    (Type::F64, Type::F32) => 0xB6,
                    _ => return,
                };
                self.code.push(op);
            }
            TypedExprKind::Assert {
                cond,
                msg,
                ..
            } => {
                if !self.release {
                    self.emit_expr(cond);
                    self.code.extend_from_slice(&[0x45, 0x04, 0x40]);
                    self.emit_trap(self.module.message_ptrs[*msg as usize], expr.span);
                    self.code.push(0x0B);
                }
            }
            TypedExprKind::Panic { msg, .. } => {
                if !self.release {
                    self.emit_trap(self.module.message_ptrs[*msg as usize], expr.span);
                } else {
                    self.code.push(0x00);
                }
            }
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                self.emit_intrinsic(*intrinsic, args, expr.span);
            }
            TypedExprKind::Unary { op, expr: inner } => match op {
                UnaryOp::Not => {
                    self.emit_expr(inner);
                    self.code.push(0x45);
                }
                UnaryOp::Neg => match inner.ty {
                    Type::I64 => {
                        self.code.extend_from_slice(&[0x42, 0x00]);
                        self.emit_expr(inner);
                        self.code.push(0x7D);
                    }
                    Type::F32 => {
                        self.emit_expr(inner);
                        self.code.push(0x8C);
                    }
                    Type::F64 => {
                        self.emit_expr(inner);
                        self.code.push(0x9A);
                    }
                    _ => {
                        self.code.extend_from_slice(&[0x41, 0x00]);
                        self.emit_expr(inner);
                        self.code.push(0x6B);
                    }
                },
            },
            TypedExprKind::Binary {
                op,
                lhs,
                rhs,
                operand_ty,
            } => {
                if *op == BinaryOp::And {
                    self.emit_expr(lhs);
                    self.code.extend_from_slice(&[0x04, 0x7F]);
                    self.control_stack.push(GcFrame::Other);
                    self.emit_expr(rhs);
                    self.code.extend_from_slice(&[0x05, 0x41, 0x00, 0x0B]);
                    self.control_stack.pop();
                    return;
                }
                if *op == BinaryOp::Or {
                    self.emit_expr(lhs);
                    self.code.extend_from_slice(&[0x04, 0x7F, 0x41, 0x01, 0x05]);
                    self.control_stack.push(GcFrame::Other);
                    self.emit_expr(rhs);
                    self.code.push(0x0B);
                    self.control_stack.pop();
                    return;
                }
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.emit_binary_opcode(*op, operand_ty);
            }
            TypedExprKind::Call { func_idx, args } => {
                for a in args {
                    self.emit_expr(a);
                }
                let tail = self.tails.contains(expr);
                self.code.push(if tail { 0x12 } else { 0x10 });
                write_u32(
                    self.code,
                    remap_func_idx(*func_idx, self.orig_imp_count, self.import_shift),
                );
            }
            TypedExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.emit_expr(cond);
                self.code.push(0x04);
                self.emit_block_type(&expr.ty);
                self.control_stack.push(GcFrame::Other);
                self.emit_block(then_branch);
                if let Some(eb) = else_branch {
                    self.code.push(0x05);
                    self.emit_expr(eb);
                }
                self.code.push(0x0B);
                self.control_stack.pop();
            }
            TypedExprKind::Block(b) => {
                self.code.push(0x02);
                self.emit_block_type(&expr.ty);
                self.control_stack.push(GcFrame::Other);
                self.emit_block(b);
                self.code.push(0x0B);
                self.control_stack.pop();
            }
            TypedExprKind::Match {
                scrutinee,
                scrutinee_local,
                arms,
            } => {
                self.emit_expr(scrutinee);
                self.code.push(0x21);
                write_u32(self.code, *scrutinee_local);
                self.emit_gc_match(*scrutinee_local, arms, &expr.ty);
            }
        }
    }

    fn emit_intrinsic(&mut self, intrinsic: Intrinsic, args: &[TypedExpr], span: crate::span::Span) {
        match intrinsic {
            Intrinsic::StrLen => {
                self.emit_expr(&args[0]);
                self.code.extend_from_slice(&[0x28, 0x02, 0x00]);
            }
            Intrinsic::StrByte => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x6A, 0x2D, 0x00, 0x04]);
            }
            Intrinsic::StrSlice => {
                for a in args {
                    self.emit_expr(a);
                }
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_slice.unwrap());
            }
            Intrinsic::StrNew => {
                let (n, p) = (self.alloc_scratch(Type::I32), self.alloc_scratch(Type::I32));
                self.emit_expr(&args[0]);
                self.code.push(0x22);
                write_u32(self.code, n);
                self.code.extend_from_slice(&[0x41, 0x04, 0x6A, 0x10]);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x22);
                write_u32(self.code, p);
                self.code.push(0x20);
                write_u32(self.code, n);
                self.code.extend_from_slice(&[0x36, 0x02, 0x00, 0x20]);
                write_u32(self.code, p);
            }
            Intrinsic::StrPut => {
                let src = self.alloc_scratch(Type::I32);
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x6A, 0x41, 0x04, 0x6A]);
                self.emit_expr(&args[2]);
                self.code.push(0x22);
                write_u32(self.code, src);
                self.code.extend_from_slice(&[0x41, 0x04, 0x6A, 0x20]);
                write_u32(self.code, src);
                self.code.extend_from_slice(&[0x28, 0x02, 0x00, 0x10]);
                write_u32(self.code, self.layout.fn_memcpy.unwrap());
            }
            Intrinsic::StrConcat => unreachable!("sema.rs lo baja a una función"),
            Intrinsic::StrIndexOf => {
                for a in args {
                    self.emit_expr(a);
                }
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_index_of.unwrap());
            }
            Intrinsic::StrContains => {
                for a in args {
                    self.emit_expr(a);
                }
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_index_of.unwrap());
                self.code.extend_from_slice(&[0x41, 0x7F, 0x47]); // != -1
            }
            Intrinsic::StrStartsWith => {
                for a in args {
                    self.emit_expr(a);
                }
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_starts_with.unwrap());
            }
            Intrinsic::StrTrim => {
                self.emit_expr(&args[0]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_trim.unwrap());
            }
            Intrinsic::StrToInt => {
                let opt_ty = Type::Option(Box::new(Type::I32));
                let none_tidx = self.reg.enum_variant_map[&(opt_ty.clone(), 0)];
                let some_tidx = self.reg.enum_variant_map[&(opt_ty.clone(), 1)];
                let tmp = self.alloc_scratch(Type::I32);
                self.emit_expr(&args[0]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_to_int.unwrap());
                self.code.push(0x22);
                write_u32(self.code, tmp);
                self.code.extend_from_slice(&[0x28, 0x02, 0x00, 0x45, 0x04]);
                self.emit_block_type(&opt_ty);
                self.code.extend_from_slice(&[0x41, 0x00, 0xFB, 0x00]);
                write_u32(self.code, none_tidx);
                self.code.push(0x05);
                self.code.extend_from_slice(&[0x41, 0x01, 0x20]);
                write_u32(self.code, tmp);
                self.code.extend_from_slice(&[0x28, 0x02, 0x08, 0xFB, 0x00]);
                write_u32(self.code, some_tidx);
                self.code.push(0x0B);
            }
            Intrinsic::StrToFloat => unreachable!("sema.rs lo baja a una función"),
            Intrinsic::CharToStr => {
                self.emit_expr(&args[0]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_char_to_str.unwrap());
            }
            Intrinsic::IntToStr => {
                self.emit_expr(&args[0]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_int_to_str.unwrap());
            }
            Intrinsic::FloatToStr => {
                self.emit_expr(&args[0]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_float_to_str.unwrap());
            }
            Intrinsic::MemLoadI32 => {
                self.emit_expr(&args[0]);
                self.code.extend_from_slice(&[0x28, 0x02, 0x00]);
            }
            Intrinsic::MemStoreI32 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x36, 0x02, 0x00]);
            }
            Intrinsic::MemLoadU8 => {
                self.emit_expr(&args[0]);
                self.code.extend_from_slice(&[0x2D, 0x00, 0x00]);
            }
            Intrinsic::MemStoreU8 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x3A, 0x00, 0x00]);
            }
            Intrinsic::AbsF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x99);
            }
            Intrinsic::SqrtF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x9F);
            }
            Intrinsic::FloorF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x9C);
            }
            Intrinsic::CeilF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x9B);
            }
            Intrinsic::TruncF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x9D);
            }
            Intrinsic::RoundF64 => {
                self.emit_expr(&args[0]);
                self.code.push(0x9E);
            }
            Intrinsic::MinF64 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0xA4);
            }
            Intrinsic::MaxF64 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0xA5);
            }
            Intrinsic::ArenaMark | Intrinsic::ArenaUsed => {
                self.code.push(0x23);
                write_u32(self.code, self.layout.heap_ptr_global.unwrap());
            }
            Intrinsic::ArenaReset => {
                self.emit_expr(&args[0]);
                self.code.push(0x24);
                write_u32(self.code, self.layout.heap_ptr_global.unwrap());
            }
            Intrinsic::ArenaUseTemp => {
                self.code.extend_from_slice(&[0x41, 0x01, 0x24]);
                write_u32(self.code, self.layout.arena_mode_global.unwrap());
            }
            Intrinsic::ArenaUseMain => {
                self.code.extend_from_slice(&[0x41, 0x00, 0x24]);
                write_u32(self.code, self.layout.arena_mode_global.unwrap());
            }
            Intrinsic::ArenaResetTemp => {
                self.emit_expr(&args[0]);
                self.code.push(0x24);
                write_u32(self.code, self.layout.temp_ptr_global.unwrap());
            }
            Intrinsic::ArenaTempUsed => {
                self.code.push(0x23);
                write_u32(self.code, self.layout.temp_ptr_global.unwrap());
            }
            Intrinsic::ListLen => {
                if let Type::List(inner) = &args[0].ty {
                    let box_tidx = self.reg.list_box_map[inner.as_ref()];
                    self.emit_expr(&args[0]);
                    self.code.extend_from_slice(&[0xFB, 0x02]);
                    write_u32(self.code, box_tidx);
                    write_u32(self.code, 0);
                }
            }
            Intrinsic::ListPush => {
                if let Type::List(inner) = &args[0].ty {
                    let fn_idx = self.layout.fn_list_push[inner.as_ref()];
                    self.emit_expr(&args[0]);
                    self.emit_expr(&args[1]);
                    self.code.push(0x10);
                    write_u32(self.code, fn_idx);
                }
            }
            Intrinsic::ListPop => {
                if let Type::List(inner) = &args[0].ty {
                    let fn_idx = self.layout.fn_list_pop[inner.as_ref()];
                    self.emit_expr(&args[0]);
                    self.code.push(0x10);
                    write_u32(self.code, fn_idx);
                }
            }
            Intrinsic::ListRemoveAt => {
                if let Type::List(inner) = &args[0].ty {
                    let fn_idx = self.layout.fn_list_remove[inner.as_ref()];
                    self.emit_expr(&args[0]);
                    self.emit_expr(&args[1]);
                    self.code.push(0x10);
                    write_u32(self.code, fn_idx);
                }
            }
            Intrinsic::ListClear => {
                if let Type::List(inner) = &args[0].ty {
                    let box_tidx = self.reg.list_box_map[inner.as_ref()];
                    self.emit_expr(&args[0]);
                    self.code.extend_from_slice(&[0x41, 0x00, 0xFB, 0x05]);
                    write_u32(self.code, box_tidx);
                    write_u32(self.code, 0);
                }
            }
            Intrinsic::ListSetAt => {
                if let Type::List(inner) = &args[0].ty {
                    let arr_tidx = self.reg.list_arr_map[inner.as_ref()];
                    let box_tidx = self.reg.list_box_map[inner.as_ref()];
                    let box_local = self.alloc_scratch(args[0].ty.clone());
                    let idx_local = self.alloc_scratch(Type::I32);
                    let val_local = self.alloc_scratch((**inner).clone());
                    self.emit_expr(&args[0]);
                    self.code.push(0x21);
                    write_u32(self.code, box_local);
                    self.emit_expr(&args[1]);
                    self.code.push(0x21);
                    write_u32(self.code, idx_local);
                    self.emit_expr(&args[2]);
                    self.code.push(0x21);
                    write_u32(self.code, val_local);
                    if !self.release {
                        self.code.push(0x20);
                        write_u32(self.code, idx_local);
                        self.code.extend_from_slice(&[0x41, 0x00, 0x48]);
                        self.code.push(0x20);
                        write_u32(self.code, idx_local);
                        self.code.push(0x20);
                        write_u32(self.code, box_local);
                        self.code.extend_from_slice(&[0xFB, 0x02]);
                        write_u32(self.code, box_tidx);
                        write_u32(self.code, 0);
                        self.code.extend_from_slice(&[0x4E, 0x72, 0x04, 0x40]);
                        self.emit_trap(0, span);
                        self.code.push(0x0B);
                    }
                    self.code.push(0x20);
                    write_u32(self.code, box_local);
                    self.code.extend_from_slice(&[0xFB, 0x02]);
                    write_u32(self.code, box_tidx);
                    write_u32(self.code, 1);
                    self.code.push(0x20);
                    write_u32(self.code, idx_local);
                    self.code.push(0x20);
                    write_u32(self.code, val_local);
                    self.code.extend_from_slice(&[0xFB, 0x0E]);
                    write_u32(self.code, arr_tidx);
                }
            }
            Intrinsic::CmdBegin => {
                self.code.extend_from_slice(&[0x41, 0x00, 0x24]);
                write_u32(self.code, self.layout.cmd_ptr_global.unwrap());
            }
            Intrinsic::CmdSetText
            | Intrinsic::CmdSetInt
            | Intrinsic::CmdSetHtml
            | Intrinsic::CmdAddClass
            | Intrinsic::CmdRemoveClass
            | Intrinsic::CmdRemoveAttr
            | Intrinsic::CmdSetPropValue => {
                let op = match intrinsic {
                    Intrinsic::CmdSetText => 1,
                    Intrinsic::CmdSetInt => 2,
                    Intrinsic::CmdSetHtml => 3,
                    Intrinsic::CmdAddClass => 4,
                    Intrinsic::CmdRemoveClass => 5,
                    Intrinsic::CmdRemoveAttr => 9,
                    _ => 10,
                };
                let ptr = self.emit_cmd_write_header(op, 9, &args[0]);
                self.code.push(0x20);
                write_u32(self.code, ptr);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x36, 0x02, 0x05]);
            }
            Intrinsic::CmdSetAttr | Intrinsic::CmdSetStyle => {
                let op = if matches!(intrinsic, Intrinsic::CmdSetAttr) {
                    6
                } else {
                    11
                };
                let ptr = self.emit_cmd_write_header(op, 13, &args[0]);
                self.code.push(0x20);
                write_u32(self.code, ptr);
                self.emit_expr(&args[1]);
                self.code.extend_from_slice(&[0x36, 0x02, 0x05]);
                self.code.push(0x20);
                write_u32(self.code, ptr);
                self.emit_expr(&args[2]);
                self.code.extend_from_slice(&[0x36, 0x02, 0x09]);
            }
            Intrinsic::CmdClear => {
                let _ = self.emit_cmd_write_header(7, 5, &args[0]);
            }
            Intrinsic::CmdCreateAppendText => {
                let ptr = self.emit_cmd_write_header(8, 17, &args[0]);
                for (i, off) in [(1, 5u32), (2, 9u32), (3, 13u32)] {
                    self.code.push(0x20);
                    write_u32(self.code, ptr);
                    self.emit_expr(&args[i]);
                    self.code.extend_from_slice(&[0x36, 0x02]);
                    write_u32(self.code, off);
                }
            }
            Intrinsic::CmdFlush => {
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_cmd_flush.unwrap());
            }
        }
    }

    fn emit_gc_path(&mut self, scr_local: u32, gc_path: &[GcPathStep]) {
        self.code.push(0x20);
        write_u32(self.code, scr_local);
        for step in gc_path {
            match step {
                GcPathStep::EnumField {
                    enum_ty,
                    tag,
                    field_idx,
                } => {
                    let v_tidx = self.reg.enum_variant_map[&(enum_ty.clone(), *tag)];
                    self.code.extend_from_slice(&[0xFB, 0x17]); // ref.cast null
                    write_i32(self.code, v_tidx as i32);
                    self.code.extend_from_slice(&[0xFB, 0x02]); // struct.get
                    write_u32(self.code, v_tidx);
                    write_u32(self.code, *field_idx + 1);
                }
            }
        }
    }

    fn emit_gc_bindings(
        &mut self,
        scr_local: u32,
        bindings: &[(u32, Type, Vec<u32>, Vec<GcPathStep>)],
    ) {
        for (lidx, _, _, gc_path) in bindings {
            self.emit_gc_path(scr_local, gc_path);
            self.code.push(0x21);
            write_u32(self.code, *lidx);
        }
    }

    fn emit_gc_check(&mut self, scr_local: u32, check: &TypedMatchCheck) {
        match check {
            TypedMatchCheck::IntEq(_, gc_path, v, ty) => {
                self.emit_gc_path(scr_local, gc_path);
                emit_int_eq(self.code, *v, ty);
            }
            TypedMatchCheck::BoolEq(_, gc_path, b) => {
                self.emit_gc_path(scr_local, gc_path);
                self.code.push(0x41);
                write_i32(self.code, i32::from(*b));
                self.code.push(0x46);
            }
            TypedMatchCheck::StrEq(_, gc_path, ptr) => {
                self.emit_gc_path(scr_local, gc_path);
                self.code.push(0x41);
                write_i32(self.code, *ptr as i32);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_eq.unwrap());
            }
            TypedMatchCheck::TagEq(_, gc_path, tag) => {
                self.emit_gc_path(scr_local, gc_path);
                let enum_ty = self.resolve_enum_ty_at(scr_local, gc_path);
                let base = self.reg.enum_base_map[&enum_ty];
                self.code.extend_from_slice(&[0xFB, 0x02]);
                write_u32(self.code, base);
                write_u32(self.code, 0);
                self.code.push(0x41);
                write_i32(self.code, *tag as i32);
                self.code.push(0x46);
            }
        }
    }

    fn resolve_enum_ty_at(&self, scr_local: u32, gc_path: &[GcPathStep]) -> Type {
        if let Some(GcPathStep::EnumField {
            enum_ty,
            tag,
            field_idx,
        }) = gc_path.last()
        {
            return match enum_ty {
                Type::Option(inner) => (**inner).clone(),
                Type::Result(ok, err) => {
                    if *tag == 0 {
                        (**ok).clone()
                    } else {
                        (**err).clone()
                    }
                }
                Type::Enum(eid) => self.module.enums[*eid as usize]
                    .variants
                    .iter()
                    .find(|v| v.tag == *tag)
                    .and_then(|v| v.fields.get(*field_idx as usize))
                    .map(|(ty, _)| ty.clone())
                    .unwrap_or(Type::I32),
                _ => Type::I32,
            };
        }
        let pcount = self.cur_func.params.len() as u32;
        if scr_local < pcount {
            return self.cur_func.params[scr_local as usize].clone();
        }
        self.cur_func.locals[(scr_local - pcount) as usize].clone()
    }

    fn emit_gc_checks(&mut self, scr_local: u32, checks: &[TypedMatchCheck]) {
        if checks.is_empty() {
            self.code.extend_from_slice(&[0x41, 0x01]);
            return;
        }
        if checks.len() == 1 {
            self.emit_gc_check(scr_local, &checks[0]);
            return;
        }
        self.emit_gc_check(scr_local, &checks[0]);
        self.code.extend_from_slice(&[0x04, 0x7F]);
        self.control_stack.push(GcFrame::Other);
        self.emit_gc_checks(scr_local, &checks[1..]);
        self.code.extend_from_slice(&[0x05, 0x41, 0x00, 0x0B]);
        self.control_stack.pop();
    }

    fn emit_gc_match(&mut self, scr_local: u32, arms: &[TypedMatchArm], res_ty: &Type) {
        if arms.is_empty() {
            self.code.push(0x00);
            return;
        }
        if arms.len() == 1 || arms[0].is_wildcard || arms[0].checks.is_empty() {
            self.emit_gc_bindings(scr_local, &arms[0].bindings);
            self.emit_expr(&arms[0].body);
            return;
        }
        self.emit_gc_checks(scr_local, &arms[0].checks);
        self.code.push(0x04);
        self.emit_block_type(res_ty);
        self.control_stack.push(GcFrame::Other);
        self.emit_gc_bindings(scr_local, &arms[0].bindings);
        self.emit_expr(&arms[0].body);
        self.code.push(0x05);
        self.emit_gc_match(scr_local, &arms[1..], res_ty);
        self.code.push(0x0B);
        self.control_stack.pop();
    }

    fn emit_binary_opcode(&mut self, op: BinaryOp, ty: &Type) {
        let opcode = match (ty, op) {
            (Type::I64, BinaryOp::Add) => 0x7C,
            (Type::I64, BinaryOp::Sub) => 0x7D,
            (Type::I64, BinaryOp::Mul) => 0x7E,
            (Type::I64, BinaryOp::Div) => 0x7F,
            (Type::I64, BinaryOp::Mod) => 0x81,
            (Type::I64, BinaryOp::BitAnd) => 0x83,
            (Type::I64, BinaryOp::BitOr) => 0x84,
            (Type::I64, BinaryOp::BitXor) => 0x85,
            (Type::I64, BinaryOp::Shl) => 0x86,
            (Type::I64, BinaryOp::Shr) => 0x87,
            (Type::I64, BinaryOp::Eq) => 0x51,
            (Type::I64, BinaryOp::NotEq) => 0x52,
            (Type::I64, BinaryOp::Lt) => 0x53,
            (Type::I64, BinaryOp::Gt) => 0x55,
            (Type::I64, BinaryOp::LtEq) => 0x57,
            (Type::I64, BinaryOp::GtEq) => 0x59,
            (Type::F32, BinaryOp::Add) => 0x92,
            (Type::F32, BinaryOp::Sub) => 0x93,
            (Type::F32, BinaryOp::Mul) => 0x94,
            (Type::F32, BinaryOp::Div) => 0x95,
            (Type::F32, BinaryOp::Eq) => 0x5B,
            (Type::F32, BinaryOp::NotEq) => 0x5C,
            (Type::F32, BinaryOp::Lt) => 0x5D,
            (Type::F32, BinaryOp::Gt) => 0x5E,
            (Type::F32, BinaryOp::LtEq) => 0x5F,
            (Type::F32, BinaryOp::GtEq) => 0x60,
            (Type::F64, BinaryOp::Add) => 0xA0,
            (Type::F64, BinaryOp::Sub) => 0xA1,
            (Type::F64, BinaryOp::Mul) => 0xA2,
            (Type::F64, BinaryOp::Div) => 0xA3,
            (Type::F64, BinaryOp::Eq) => 0x61,
            (Type::F64, BinaryOp::NotEq) => 0x62,
            (Type::F64, BinaryOp::Lt) => 0x63,
            (Type::F64, BinaryOp::Gt) => 0x64,
            (Type::F64, BinaryOp::LtEq) => 0x65,
            (Type::F64, BinaryOp::GtEq) => 0x66,
            (_, BinaryOp::Add) => 0x6A,
            (_, BinaryOp::Sub) => 0x6B,
            (_, BinaryOp::Mul) => 0x6C,
            (_, BinaryOp::Div) => 0x6D,
            (_, BinaryOp::Mod) => 0x6F,
            (_, BinaryOp::BitAnd) => 0x71,
            (_, BinaryOp::BitOr) => 0x72,
            (_, BinaryOp::BitXor) => 0x73,
            (_, BinaryOp::Shl) => 0x74,
            (_, BinaryOp::Shr) => 0x75,
            (Type::Struct(_), BinaryOp::Eq) => 0xD3, // ref.eq, solo para las cajas de std/ref
            (_, BinaryOp::Eq) => 0x46,
            (_, BinaryOp::NotEq) => 0x47,
            (_, BinaryOp::Lt) => 0x48,
            (_, BinaryOp::Gt) => 0x4A,
            (_, BinaryOp::LtEq) => 0x4C,
            (_, BinaryOp::GtEq) => 0x4E,
            _ => 0x6A,
        };
        self.code.push(opcode);
    }
}
