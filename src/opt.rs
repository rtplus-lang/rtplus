use std::collections::{HashMap, HashSet, VecDeque};

use crate::ast::{BinaryOp, UnaryOp};
use crate::sema::{
    ExportKind, Intrinsic, TypedBlock, TypedExpr, TypedExprKind, TypedFunc, TypedModule, TypedStmt, Type,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OptLevel {
    #[default]
    Standard,
    Size,
    Speed,
    Extreme,
}

#[derive(Debug, Clone, Default)]
pub struct OptimizeStats {
    pub funcs_before: usize,
    pub funcs_after: usize,
    pub folded_exprs: usize,
    pub inlined_calls: usize,
}

/// `linear`: el destino es `wasm`. En `wasm-gc`, de los imports `rt` depende qué se exporta.
pub fn optimize_module(
    module: &mut TypedModule,
    run_dce: bool,
    prune_rt_import: impl Fn(&str) -> bool,
) -> OptimizeStats {
    optimize_module_with_level(module, run_dce, OptLevel::Standard, prune_rt_import)
}

pub fn optimize_module_with_level(
    module: &mut TypedModule,
    run_dce: bool,
    level: OptLevel,
    prune_rt_import: impl Fn(&str) -> bool,
) -> OptimizeStats {
    let funcs_before = module.funcs.len();
    let mut folded_exprs = 0usize;
    let strength_reduce = matches!(level, OptLevel::Speed | OptLevel::Extreme);

    for f in &mut module.funcs {
        folded_exprs += fold_block(&mut f.body);
        folded_exprs += simplify_algebraic_block(&mut f.body, strength_reduce);
    }

    let mut inlined_calls = 0usize;
    if run_dce {
        let passes = match level {
            OptLevel::Standard => 2,
            OptLevel::Size => 4,
            OptLevel::Speed => 5,
            OptLevel::Extreme => 6,
        };
        for _ in 0..passes {
            let mut changed = false;
            changed |= devirtualize_module(module) > 0;
            let inl = inline_small_funcs(module, level);
            if inl > 0 {
                inlined_calls += inl;
                changed = true;
            }
            for f in &mut module.funcs {
                let prop = propagate_constants_in_func(f);
                if prop > 0 {
                    folded_exprs += prop;
                    changed = true;
                }
                let hoist = hoist_loop_lens_in_func(f);
                if hoist > 0 {
                    folded_exprs += hoist;
                    changed = true;
                }
                let bce = eliminate_bounds_checks_in_func(f);
                if bce > 0 {
                    folded_exprs += bce;
                    changed = true;
                }
                let cse = local_cse_block(&mut f.body);
                if cse > 0 {
                    folded_exprs += cse;
                    changed = true;
                }
            }
            if changed {
                for f in &mut module.funcs {
                    folded_exprs += fold_block(&mut f.body);
                    folded_exprs += simplify_algebraic_block(&mut f.body, strength_reduce);
                }
            } else {
                break;
            }
        }
    }

    if run_dce {
        eliminate_dead_code(module, prune_rt_import);
    }

    OptimizeStats {
        funcs_before,
        funcs_after: module.funcs.len(),
        folded_exprs,
        inlined_calls,
    }
}

fn fold_block(block: &mut TypedBlock) -> usize {
    let mut count = 0;
    let mut new_stmts = Vec::with_capacity(block.stmts.len());
    for mut s in std::mem::take(&mut block.stmts) {
        match &mut s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                count += fold_expr(value);
            }
            TypedStmt::While { cond, body, .. } => {
                count += fold_expr(cond);
                count += fold_block(body);
                if matches!(cond.kind, TypedExprKind::I32Const(0)) {
                    count += 1;
                    continue;
                }
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                count += fold_expr(e);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
        new_stmts.push(s);
    }
    block.stmts = new_stmts;
    if let Some(t) = &mut block.tail {
        count += fold_expr(t);
    }
    count
}

fn fold_expr(expr: &mut TypedExpr) -> usize {
    let mut count = 0;
    match &mut expr.kind {
        TypedExprKind::Unary { op, expr: inner } => {
            count += fold_expr(inner);
            match (*op, &inner.kind) {
                (UnaryOp::Neg, TypedExprKind::I32Const(v)) if *v != i32::MIN => {
                    expr.kind = TypedExprKind::I32Const(-*v);
                    count += 1;
                }
                (UnaryOp::Neg, TypedExprKind::I64Const(v)) if *v != i64::MIN => {
                    expr.kind = TypedExprKind::I64Const(-*v);
                    count += 1;
                }
                (UnaryOp::Neg, TypedExprKind::F64Const(v)) => {
                    expr.kind = TypedExprKind::F64Const(-*v);
                    count += 1;
                }
                (UnaryOp::Not, TypedExprKind::I32Const(v)) => {
                    expr.kind = TypedExprKind::I32Const(if *v == 0 { 1 } else { 0 });
                    count += 1;
                }
                _ => {}
            }
        }
        TypedExprKind::Binary {
            op,
            lhs,
            rhs,
            operand_ty,
        } => {
            count += fold_expr(lhs);
            count += fold_expr(rhs);
            if *operand_ty == Type::I32 || *operand_ty == Type::Bool {
                if let (TypedExprKind::I32Const(a), TypedExprKind::I32Const(b)) =
                    (&lhs.kind, &rhs.kind)
                {
                    let res = match op {
                        BinaryOp::Add => a.checked_add(*b),
                        BinaryOp::Sub => a.checked_sub(*b),
                        BinaryOp::Mul => a.checked_mul(*b),
                        BinaryOp::Div => a.checked_div(*b),
                        BinaryOp::Mod if *b != 0 => Some(a.wrapping_rem(*b)),
                        BinaryOp::Eq => Some(i32::from(a == b)),
                        BinaryOp::NotEq => Some(i32::from(a != b)),
                        BinaryOp::Lt => Some(i32::from(a < b)),
                        BinaryOp::LtEq => Some(i32::from(a <= b)),
                        BinaryOp::Gt => Some(i32::from(a > b)),
                        BinaryOp::GtEq => Some(i32::from(a >= b)),
                        BinaryOp::BitAnd => Some(a & b),
                        BinaryOp::BitOr => Some(a | b),
                        BinaryOp::BitXor => Some(a ^ b),
                        BinaryOp::Shl => Some(a.wrapping_shl(*b as u32)),
                        BinaryOp::Shr => Some(a.wrapping_shr(*b as u32)),
                        BinaryOp::And => Some(i32::from(*a != 0 && *b != 0)),
                        BinaryOp::Or => Some(i32::from(*a != 0 || *b != 0)),
                        _ => None,
                    };
                    if let Some(val) = res {
                        expr.kind = TypedExprKind::I32Const(val);
                        count += 1;
                    }
                } else if *op == BinaryOp::And {
                    if matches!(lhs.kind, TypedExprKind::I32Const(0)) {
                        expr.kind = TypedExprKind::I32Const(0);
                        count += 1;
                    } else if matches!(lhs.kind, TypedExprKind::I32Const(v) if v != 0) {
                        let rhs_owned = std::mem::replace(
                            rhs.as_mut(),
                            TypedExpr {
                                kind: TypedExprKind::I32Const(0),
                                ty: Type::I32,
                                span: expr.span,
                            },
                        );
                        *expr = rhs_owned;
                        count += 1;
                    }
                } else if *op == BinaryOp::Or {
                    if matches!(lhs.kind, TypedExprKind::I32Const(v) if v != 0) {
                        expr.kind = TypedExprKind::I32Const(1);
                        count += 1;
                    } else if matches!(lhs.kind, TypedExprKind::I32Const(0)) {
                        let rhs_owned = std::mem::replace(
                            rhs.as_mut(),
                            TypedExpr {
                                kind: TypedExprKind::I32Const(0),
                                ty: Type::I32,
                                span: expr.span,
                            },
                        );
                        *expr = rhs_owned;
                        count += 1;
                    }
                }
            } else if *operand_ty == Type::I64 {
                if let (TypedExprKind::I64Const(a), TypedExprKind::I64Const(b)) =
                    (&lhs.kind, &rhs.kind)
                {
                    match op {
                        BinaryOp::Add => if let Some(v) = a.checked_add(*b) { expr.kind = TypedExprKind::I64Const(v); count += 1; }
                        BinaryOp::Sub => if let Some(v) = a.checked_sub(*b) { expr.kind = TypedExprKind::I64Const(v); count += 1; }
                        BinaryOp::Mul => if let Some(v) = a.checked_mul(*b) { expr.kind = TypedExprKind::I64Const(v); count += 1; }
                        BinaryOp::Div => if let Some(v) = a.checked_div(*b) { expr.kind = TypedExprKind::I64Const(v); count += 1; }
                        BinaryOp::Mod if *b != 0 => { expr.kind = TypedExprKind::I64Const(a.wrapping_rem(*b)); count += 1; }
                        BinaryOp::BitAnd => { expr.kind = TypedExprKind::I64Const(a & b); count += 1; }
                        BinaryOp::BitOr => { expr.kind = TypedExprKind::I64Const(a | b); count += 1; }
                        BinaryOp::BitXor => { expr.kind = TypedExprKind::I64Const(a ^ b); count += 1; }
                        BinaryOp::Shl => { expr.kind = TypedExprKind::I64Const(a.wrapping_shl(*b as u32)); count += 1; }
                        BinaryOp::Shr => { expr.kind = TypedExprKind::I64Const(a.wrapping_shr(*b as u32)); count += 1; }
                        BinaryOp::Eq => { expr.kind = TypedExprKind::I32Const(i32::from(a == b)); count += 1; }
                        BinaryOp::NotEq => { expr.kind = TypedExprKind::I32Const(i32::from(a != b)); count += 1; }
                        BinaryOp::Lt => { expr.kind = TypedExprKind::I32Const(i32::from(a < b)); count += 1; }
                        BinaryOp::LtEq => { expr.kind = TypedExprKind::I32Const(i32::from(a <= b)); count += 1; }
                        BinaryOp::Gt => { expr.kind = TypedExprKind::I32Const(i32::from(a > b)); count += 1; }
                        BinaryOp::GtEq => { expr.kind = TypedExprKind::I32Const(i32::from(a >= b)); count += 1; }
                        _ => {}
                    }
                }
            } else if *operand_ty == Type::F64
                && let (TypedExprKind::F64Const(a), TypedExprKind::F64Const(b)) =
                    (&lhs.kind, &rhs.kind)
                {
                    match op {
                        BinaryOp::Add => { expr.kind = TypedExprKind::F64Const(a + b); count += 1; }
                        BinaryOp::Sub => { expr.kind = TypedExprKind::F64Const(a - b); count += 1; }
                        BinaryOp::Mul => { expr.kind = TypedExprKind::F64Const(a * b); count += 1; }
                        BinaryOp::Div if *b != 0.0 => { expr.kind = TypedExprKind::F64Const(a / b); count += 1; }
                        BinaryOp::Eq => { expr.kind = TypedExprKind::I32Const(i32::from(a == b)); count += 1; }
                        BinaryOp::NotEq => { expr.kind = TypedExprKind::I32Const(i32::from(a != b)); count += 1; }
                        BinaryOp::Lt => { expr.kind = TypedExprKind::I32Const(i32::from(a < b)); count += 1; }
                        BinaryOp::LtEq => { expr.kind = TypedExprKind::I32Const(i32::from(a <= b)); count += 1; }
                        BinaryOp::Gt => { expr.kind = TypedExprKind::I32Const(i32::from(a > b)); count += 1; }
                        BinaryOp::GtEq => { expr.kind = TypedExprKind::I32Const(i32::from(a >= b)); count += 1; }
                        _ => {}
                    }
                }
        }
        TypedExprKind::StrConcat { lhs, rhs } | TypedExprKind::StrEq { lhs, rhs, .. } => {
            count += fold_expr(lhs);
            count += fold_expr(rhs);
        }
        TypedExprKind::Cast { expr: inner, .. } => count += fold_expr(inner),
        TypedExprKind::Call { args, .. } => {
            for a in args {
                count += fold_expr(a);
            }
        }
        TypedExprKind::IntrinsicCall { intrinsic, args } => {
            for a in &mut *args {
                count += fold_expr(a);
            }
            if *intrinsic == Intrinsic::ListLen
                && args.len() == 1
                && let TypedExprKind::ListNew { elems, .. } = &args[0].kind
                && elems.iter().all(is_pure_expr)
            {
                expr.kind = TypedExprKind::I32Const(elems.len() as i32);
                count += 1;
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            count += fold_expr(callee);
            for a in args {
                count += fold_expr(a);
            }
        }
        TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
            for (_, _, e) in fields {
                count += fold_expr(e);
            }
        }
        TypedExprKind::FieldGet { target, offset, .. } => {
            count += fold_expr(target);
            if let TypedExprKind::StructNew { fields, .. } = &mut target.kind
                && let Some(pos) = fields.iter().position(|(off, _, _)| off == offset)
                && fields.iter().enumerate().all(|(i, (_, _, e))| i == pos || is_pure_expr(e))
            {
                let picked = fields.swap_remove(pos).2;
                *expr = picked;
                count += 1;
            }
        }
        TypedExprKind::ListNew { elems, .. } => {
            for e in elems {
                count += fold_expr(e);
            }
        }
        TypedExprKind::ListGet { target, index, .. } => {
            count += fold_expr(target);
            count += fold_expr(index);
            if let (TypedExprKind::ListNew { elems, .. }, TypedExprKind::I32Const(idx)) =
                (&mut target.kind, &index.kind)
                && *idx >= 0
                && (*idx as usize) < elems.len()
            {
                let pos = *idx as usize;
                if elems.iter().enumerate().all(|(i, e)| i == pos || is_pure_expr(e)) {
                    let picked = elems.swap_remove(pos);
                    *expr = picked;
                    count += 1;
                }
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            count += fold_expr(scrutinee);
            for arm in arms {
                count += fold_expr(&mut arm.body);
            }
        }
        TypedExprKind::ClosureNew { captures, .. } => {
            for (_, _, e) in captures {
                count += fold_expr(e);
            }
        }
        TypedExprKind::Assert { cond, .. } => count += fold_expr(cond),
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            count += fold_expr(cond);
            count += fold_block(then_branch);
            if let Some(eb) = else_branch {
                count += fold_expr(eb);
            }
            if let TypedExprKind::I32Const(v) = cond.kind {
                if v != 0 {
                    let blk = std::mem::replace(
                        then_branch,
                        TypedBlock {
                            stmts: Vec::new(),
                            tail: None,
                            ty: Type::Void,
                        },
                    );
                    expr.kind = TypedExprKind::Block(blk);
                    count += 1;
                } else if let Some(eb) = else_branch.take() {
                    *expr = *eb;
                    count += 1;
                } else {
                    expr.kind = TypedExprKind::Block(TypedBlock {
                        stmts: Vec::new(),
                        tail: None,
                        ty: Type::Void,
                    });
                    count += 1;
                }
            }
        }
        TypedExprKind::Block(blk) => count += fold_block(blk),
        TypedExprKind::I32Const(_)
        | TypedExprKind::I64Const(_)
        | TypedExprKind::F32Const(_)
        | TypedExprKind::F64Const(_)
        | TypedExprKind::StrPtr(_)
        | TypedExprKind::LocalGet(_)
        | TypedExprKind::GlobalGet(_)
        | TypedExprKind::Panic { .. } => {}
    }
    count
}

fn eliminate_dead_code(module: &mut TypedModule, prune_rt_import: impl Fn(&str) -> bool) {
    let imp_count = module.imports.len() as u32;
    let mut live_funcs: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<u32> = VecDeque::new();

    for exp in &module.exports {
        if let ExportKind::Func(idx) = exp.kind
            && live_funcs.insert(idx) {
                queue.push_back(idx);
            }
    }

    while let Some(fidx) = queue.pop_front() {
        if fidx >= imp_count {
            let user_idx = (fidx - imp_count) as usize;
            if let Some(f) = module.funcs.get(user_idx) {
                let mut refs = Vec::new();
                collect_block_calls(&f.body, &module.fn_table, &mut refs);
                for r in refs {
                    if live_funcs.insert(r) {
                        queue.push_back(r);
                    }
                }
            }
        }
    }

    // Reconstruir lista de funciones definidas y mapa de reindexación
    let mut remap: HashMap<u32, u32> = HashMap::new();
    // La biblioteca estándar declara más imports `rt` de los que usa cada programa. Los demás los
    // escribió la persona, y su JavaScript cuenta con ellos.
    // `std/math` declara funciones del navegador que un módulo de solo cuentas no usa: por ellas
    // no debe dejar de cargarse sin puente.
    module.wants_trap = module.imports.iter().any(|i| i.module == "rt" && !i.field.starts_with("math_"));
    let mut kept = Vec::new();
    for (i, imp) in std::mem::take(&mut module.imports).into_iter().enumerate() {
        let i = i as u32;
        let optional = imp.module == "rt" && prune_rt_import(&imp.field);
        if !optional || live_funcs.contains(&i) {
            remap.insert(i, kept.len() as u32);
            kept.push(imp);
        }
    }
    module.imports = kept;
    let new_imp_count = module.imports.len() as u32;

    let old_funcs = std::mem::take(&mut module.funcs);
    let mut new_funcs = Vec::new();
    for (i, f) in old_funcs.into_iter().enumerate() {
        let old_idx = imp_count + i as u32;
        if live_funcs.contains(&old_idx) {
            let new_idx = new_imp_count + new_funcs.len() as u32;
            remap.insert(old_idx, new_idx);
            new_funcs.push(f);
        }
    }
    module.funcs = new_funcs;

    for exp in &mut module.exports {
        if let ExportKind::Func(idx) = &mut exp.kind
            && let Some(&new_idx) = remap.get(idx) {
                *idx = new_idx;
            }
    }
    // La tabla también se poda: una entrada muerta apuntaría a una función que ya no existe.
    let mut table_remap: HashMap<u32, u32> = HashMap::new();
    let mut new_table = Vec::new();
    for (old_tidx, fidx) in module.fn_table.iter().enumerate() {
        if let Some(&new_idx) = remap.get(fidx) {
            table_remap.insert(old_tidx as u32, new_table.len() as u32);
            new_table.push(new_idx);
        }
    }
    module.fn_table = new_table;
    let remap = Remap {
        funcs: remap,
        table: table_remap,
    };
    for f in &mut module.funcs {
        remap_block(&mut f.body, &remap);
    }
}

pub fn collect_block_calls(block: &TypedBlock, fn_table: &[u32], out: &mut Vec<u32>) {
    for s in &block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                collect_expr_calls(value, fn_table, out);
            }
            TypedStmt::While { cond, body, .. } => {
                collect_expr_calls(cond, fn_table, out);
                collect_block_calls(body, fn_table, out);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                collect_expr_calls(e, fn_table, out);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &block.tail {
        collect_expr_calls(t, fn_table, out);
    }
}

fn collect_expr_calls(expr: &TypedExpr, fn_table: &[u32], out: &mut Vec<u32>) {
    match &expr.kind {
        TypedExprKind::Call { func_idx, args } => {
            out.push(*func_idx);
            for a in args {
                collect_expr_calls(a, fn_table, out);
            }
        }
        TypedExprKind::ClosureNew {
            table_idx,
            captures,
        } => {
            if let Some(&fidx) = fn_table.get(*table_idx as usize) {
                out.push(fidx);
            }
            for (_, _, e) in captures {
                collect_expr_calls(e, fn_table, out);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            collect_expr_calls(callee, fn_table, out);
            for a in args {
                collect_expr_calls(a, fn_table, out);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. } => collect_expr_calls(e, fn_table, out),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            collect_expr_calls(lhs, fn_table, out);
            collect_expr_calls(rhs, fn_table, out);
        }
        TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                collect_expr_calls(a, fn_table, out);
            }
        }
        TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
            for (_, _, e) in fields {
                collect_expr_calls(e, fn_table, out);
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_calls(scrutinee, fn_table, out);
            for arm in arms {
                collect_expr_calls(&arm.body, fn_table, out);
            }
        }
        TypedExprKind::Assert { cond, .. } => collect_expr_calls(cond, fn_table, out),
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr_calls(cond, fn_table, out);
            collect_block_calls(then_branch, fn_table, out);
            if let Some(eb) = else_branch {
                collect_expr_calls(eb, fn_table, out);
            }
        }
        TypedExprKind::Block(blk) => collect_block_calls(blk, fn_table, out),
        _ => {}
    }
}

struct Remap {
    funcs: HashMap<u32, u32>,
    table: HashMap<u32, u32>,
}

fn remap_block(block: &mut TypedBlock, remap: &Remap) {
    for s in &mut block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                remap_expr(value, remap);
            }
            TypedStmt::While { cond, body, .. } => {
                remap_expr(cond, remap);
                remap_block(body, remap);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => remap_expr(e, remap),
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &mut block.tail {
        remap_expr(t, remap);
    }
}

fn remap_expr(expr: &mut TypedExpr, remap: &Remap) {
    match &mut expr.kind {
        TypedExprKind::Call { func_idx, args } => {
            if let Some(&new_idx) = remap.funcs.get(func_idx) {
                *func_idx = new_idx;
            }
            for a in args {
                remap_expr(a, remap);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            remap_expr(callee, remap);
            for a in args {
                remap_expr(a, remap);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. } => remap_expr(e, remap),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            remap_expr(lhs, remap);
            remap_expr(rhs, remap);
        }
        TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                remap_expr(a, remap);
            }
        }
        TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
            for (_, _, e) in fields {
                remap_expr(e, remap);
            }
        }
        TypedExprKind::ClosureNew {
            table_idx,
            captures,
        } => {
            if let Some(&new_idx) = remap.table.get(table_idx) {
                *table_idx = new_idx;
            }
            for (_, _, e) in captures {
                remap_expr(e, remap);
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            remap_expr(scrutinee, remap);
            for arm in arms {
                remap_expr(&mut arm.body, remap);
            }
        }
        TypedExprKind::Assert { cond, .. } => remap_expr(cond, remap),
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            remap_expr(cond, remap);
            remap_block(then_branch, remap);
            if let Some(eb) = else_branch {
                remap_expr(eb, remap);
            }
        }
        TypedExprKind::Block(blk) => remap_block(blk, remap),
        _ => {}
    }
}

fn inline_small_funcs(module: &mut TypedModule, level: OptLevel) -> usize {
    let imp_count = module.imports.len() as u32;
    let mut protected: HashSet<u32> = HashSet::new();
    for exp in &module.exports {
        if let ExportKind::Func(idx) = exp.kind {
            protected.insert(idx);
        }
    }
    for &tidx in &module.fn_table {
        protected.insert(tidx);
    }

    let call_counts = if level == OptLevel::Standard {
        HashMap::new()
    } else {
        count_calls_in_module(module)
    };
    let max_nodes = match level {
        OptLevel::Standard => 12,
        OptLevel::Size => 12,
        OptLevel::Speed => 40,
        OptLevel::Extreme => 64,
    };

    const MAX_SINGLE_USE_INLINE_NODES: usize = 512;
    const MAX_CALLER_NODES_AFTER_INLINE: usize = 4_000;
    const MAX_CALLER_LOCALS_AFTER_INLINE: usize = 40_000;

    let direct_callees: HashMap<u32, HashSet<u32>> = module
        .funcs
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut set = HashSet::new();
            collect_block_callees(&f.body, &mut set);
            (imp_count + i as u32, set)
        })
        .collect();

    let mut candidates: HashMap<u32, (TypedFunc, usize)> = HashMap::new();
    for (i, f) in module.funcs.iter().enumerate() {
        let fidx = imp_count + i as u32;
        if protected.contains(&fidx) || f.is_closure_fn {
            continue;
        }
        if f.body.stmts.is_empty()
            && let Some(tail) = &f.body.tail {
                let nodes = expr_node_count(tail);
                let calls = call_counts.get(&fidx).copied().unwrap_or(0);
                if level != OptLevel::Standard && calls == 0 {
                    continue;
                }
                let single_use = match level {
                    OptLevel::Standard => false,
                    OptLevel::Size => calls == 1 && nodes <= 120,
                    OptLevel::Speed | OptLevel::Extreme => {
                        calls == 1 && nodes <= MAX_SINGLE_USE_INLINE_NODES
                    }
                };
                if !expr_contains_return(tail)
                    && !expr_calls_func(tail, fidx)
                    && !is_in_call_cycle(fidx, &direct_callees)
                    && (nodes <= max_nodes || single_use)
                {
                    candidates.insert(fidx, (f.clone(), nodes));
                }
            }
    }

    if candidates.is_empty() {
        return 0;
    }

    let mut total_inlined = 0usize;
    for (i, caller) in module.funcs.iter_mut().enumerate() {
        let caller_idx = imp_count + i as u32;
        let mut body = std::mem::replace(
            &mut caller.body,
            TypedBlock {
                stmts: Vec::new(),
                tail: None,
                ty: Type::Void,
            },
        );
        let mut node_budget = MAX_CALLER_NODES_AFTER_INLINE.saturating_sub(block_node_count(&body));
        total_inlined += inline_in_block(
            &mut body,
            caller_idx,
            &candidates,
            &mut caller.locals,
            &mut caller.local_names,
            caller.params.len() as u32,
            &mut node_budget,
            MAX_CALLER_LOCALS_AFTER_INLINE,
        );
        caller.body = body;
    }
    total_inlined
}

fn collect_block_callees(block: &TypedBlock, out: &mut HashSet<u32>) {
    for s in &block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. }
            | TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value) => collect_expr_callees(value, out),
            TypedStmt::While { cond, body, .. } => {
                collect_expr_callees(cond, out);
                collect_block_callees(body, out);
            }
            TypedStmt::Return(Some(e), _) => collect_expr_callees(e, out),
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &block.tail {
        collect_expr_callees(t, out);
    }
}

fn collect_expr_callees(expr: &TypedExpr, out: &mut HashSet<u32>) {
    match &expr.kind {
        TypedExprKind::Call { func_idx, args } => {
            out.insert(*func_idx);
            for a in args {
                collect_expr_callees(a, out);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            collect_expr_callees(callee, out);
            for a in args {
                collect_expr_callees(a, out);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => collect_expr_callees(e, out),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
            collect_expr_callees(lhs, out);
            collect_expr_callees(rhs, out);
        }
        TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                collect_expr_callees(a, out);
            }
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew { captures: fields, .. } => {
            for (_, _, e) in fields {
                collect_expr_callees(e, out);
            }
        }
        TypedExprKind::Match { scrutinee, arms, .. } => {
            collect_expr_callees(scrutinee, out);
            for a in arms {
                collect_expr_callees(&a.body, out);
            }
        }
        TypedExprKind::If { cond, then_branch, else_branch } => {
            collect_expr_callees(cond, out);
            collect_block_callees(then_branch, out);
            if let Some(eb) = else_branch {
                collect_expr_callees(eb, out);
            }
        }
        TypedExprKind::Block(blk) => collect_block_callees(blk, out),
        _ => {}
    }
}

fn is_in_call_cycle(start: u32, graph: &HashMap<u32, HashSet<u32>>) -> bool {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    if let Some(nexts) = graph.get(&start) {
        for &n in nexts {
            if n == start {
                return true;
            }
            if visited.insert(n) {
                queue.push_back(n);
            }
        }
    }
    while let Some(cur) = queue.pop_front() {
        if let Some(nexts) = graph.get(&cur) {
            for &n in nexts {
                if n == start {
                    return true;
                }
                if visited.insert(n) {
                    queue.push_back(n);
                }
            }
        }
    }
    false
}

fn block_node_count(block: &TypedBlock) -> usize {
    let stmts: usize = block
        .stmts
        .iter()
        .map(|s| match s {
            TypedStmt::LocalSet { value, .. }
            | TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value) => 1 + expr_node_count(value),
            TypedStmt::While { cond, body, .. } => 1 + expr_node_count(cond) + block_node_count(body),
            TypedStmt::Return(Some(e), _) => 1 + expr_node_count(e),
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => 1,
        })
        .sum();
    stmts + block.tail.as_deref().map_or(0, expr_node_count)
}

fn inline_in_block(
    block: &mut TypedBlock,
    caller_idx: u32,
    candidates: &HashMap<u32, (TypedFunc, usize)>,
    caller_locals: &mut Vec<Type>,
    caller_local_names: &mut Vec<String>,
    caller_param_len: u32,
    node_budget: &mut usize,
    max_locals: usize,
) -> usize {
    let mut count = 0;
    for s in &mut block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                count += inline_in_expr(
                    value,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
            TypedStmt::While { cond, body, .. } => {
                count += inline_in_expr(
                    cond,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
                count += inline_in_block(
                    body,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                count += inline_in_expr(
                    e,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &mut block.tail {
        count += inline_in_expr(
            t,
            caller_idx,
            candidates,
            caller_locals,
            caller_local_names,
            caller_param_len,
            node_budget,
            max_locals,
        );
    }
    count
}

fn inline_in_expr(
    expr: &mut TypedExpr,
    caller_idx: u32,
    candidates: &HashMap<u32, (TypedFunc, usize)>,
    caller_locals: &mut Vec<Type>,
    caller_local_names: &mut Vec<String>,
    caller_param_len: u32,
    node_budget: &mut usize,
    max_locals: usize,
) -> usize {
    let mut count = 0;
    match &mut expr.kind {
        TypedExprKind::Call { func_idx, args } => {
            for a in args.iter_mut() {
                count += inline_in_expr(
                    a,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
            let fidx = *func_idx;
            if fidx != caller_idx
                && let Some((callee, callee_nodes)) = candidates.get(&fidx) {
                    let next_locals = caller_param_len as usize
                        + caller_locals.len()
                        + callee.params.len()
                        + callee.locals.len();
                    if args.len() == callee.params.len()
                        && *callee_nodes <= *node_budget
                        && next_locals < max_locals
                    {
                        let Some(tail_ref) = callee.body.tail.as_ref() else {
                            return count;
                        };
                        *node_budget = node_budget.saturating_sub(*callee_nodes);
                        let base = caller_param_len + caller_locals.len() as u32;
                        for (pty, pname) in callee.params.iter().zip(&callee.param_names) {
                            caller_locals.push(pty.clone());
                            caller_local_names.push(format!("__inl_{}", pname));
                        }
                        for (lty, lname) in callee.locals.iter().zip(&callee.local_names) {
                            caller_locals.push(lty.clone());
                            caller_local_names.push(format!("__inl_{}", lname));
                        }
                        let mut stmts = Vec::with_capacity(args.len());
                        for (pi, arg) in std::mem::take(args).into_iter().enumerate() {
                            let span = arg.span;
                            stmts.push(TypedStmt::LocalSet {
                                idx: base + pi as u32,
                                value: arg,
                                span,
                            });
                        }
                        let mut inlined_tail = *tail_ref.clone();
                        shift_expr_locals(&mut inlined_tail, base);
                        // Una función `void` descarta el valor de su última expresión.
                        let tail = if callee.ret == Type::Void {
                            stmts.push(TypedStmt::Expr(inlined_tail));
                            None
                        } else {
                            Some(Box::new(inlined_tail))
                        };
                        expr.kind = TypedExprKind::Block(TypedBlock {
                            stmts,
                            tail,
                            ty: callee.ret.clone(),
                        });
                        count += 1;
                    }
                }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            count += inline_in_expr(
                callee,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
            for a in args {
                count += inline_in_expr(
                    a,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => {
            count += inline_in_expr(
                e,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
        }
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            count += inline_in_expr(
                lhs,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
            count += inline_in_expr(
                rhs,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
        }
        TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                count += inline_in_expr(
                    a,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => {
            for (_, _, e) in fields {
                count += inline_in_expr(
                    e,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            count += inline_in_expr(
                scrutinee,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
            for arm in arms {
                count += inline_in_expr(
                    &mut arm.body,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            count += inline_in_expr(
                cond,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
            count += inline_in_block(
                then_branch,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
            if let Some(eb) = else_branch {
                count += inline_in_expr(
                    eb,
                    caller_idx,
                    candidates,
                    caller_locals,
                    caller_local_names,
                    caller_param_len,
                    node_budget,
                    max_locals,
                );
            }
        }
        TypedExprKind::Block(blk) => {
            count += inline_in_block(
                blk,
                caller_idx,
                candidates,
                caller_locals,
                caller_local_names,
                caller_param_len,
                node_budget,
                max_locals,
            );
        }
        _ => {}
    }
    count
}

fn shift_block_locals(block: &mut TypedBlock, shift: u32) {
    for s in &mut block.stmts {
        match s {
            TypedStmt::LocalSet { idx, value, .. } => {
                *idx += shift;
                shift_expr_locals(value, shift);
            }
            TypedStmt::GlobalSet { value, .. } => shift_expr_locals(value, shift),
            TypedStmt::While { cond, body, .. } => {
                shift_expr_locals(cond, shift);
                shift_block_locals(body, shift);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => shift_expr_locals(e, shift),
            _ => {}
        }
    }
    if let Some(t) = &mut block.tail {
        shift_expr_locals(t, shift);
    }
}

fn shift_expr_locals(expr: &mut TypedExpr, shift: u32) {
    match &mut expr.kind {
        TypedExprKind::LocalGet(idx) => *idx += shift,
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => shift_expr_locals(e, shift),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            shift_expr_locals(lhs, shift);
            shift_expr_locals(rhs, shift);
        }
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                shift_expr_locals(a, shift);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            shift_expr_locals(callee, shift);
            for a in args {
                shift_expr_locals(a, shift);
            }
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => {
            for (_, _, e) in fields {
                shift_expr_locals(e, shift);
            }
        }
        TypedExprKind::Match {
            scrutinee,
            scrutinee_local,
            arms,
        } => {
            *scrutinee_local += shift;
            shift_expr_locals(scrutinee, shift);
            for arm in arms {
                for b in &mut arm.bindings {
                    b.0 += shift;
                }
                shift_expr_locals(&mut arm.body, shift);
            }
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            shift_expr_locals(cond, shift);
            shift_block_locals(then_branch, shift);
            if let Some(eb) = else_branch {
                shift_expr_locals(eb, shift);
            }
        }
        TypedExprKind::Block(blk) => shift_block_locals(blk, shift),
        _ => {}
    }
}

fn expr_contains_return(expr: &TypedExpr) -> bool {
    match &expr.kind {
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => expr_contains_return(e),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => expr_contains_return(lhs) || expr_contains_return(rhs),
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => args.iter().any(expr_contains_return),
        TypedExprKind::CallIndirect { callee, args, .. } => {
            expr_contains_return(callee) || args.iter().any(expr_contains_return)
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => fields.iter().any(|(_, _, e)| expr_contains_return(e)),
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => expr_contains_return(scrutinee) || arms.iter().any(|a| expr_contains_return(&a.body)),
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_contains_return(cond)
                || block_contains_return(then_branch)
                || else_branch.as_deref().is_some_and(expr_contains_return)
        }
        TypedExprKind::Block(blk) => block_contains_return(blk),
        _ => false,
    }
}

fn block_contains_return(block: &TypedBlock) -> bool {
    block.stmts.iter().any(|s| match s {
        TypedStmt::Return(_, _) => true,
        TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
            expr_contains_return(value)
        }
        TypedStmt::While { cond, body, .. } => {
            expr_contains_return(cond) || block_contains_return(body)
        }
        TypedStmt::Expr(e) => expr_contains_return(e),
        _ => false,
    }) || block.tail.as_deref().is_some_and(expr_contains_return)
}

fn expr_calls_func(expr: &TypedExpr, target: u32) -> bool {
    match &expr.kind {
        TypedExprKind::Call { func_idx, args } => {
            *func_idx == target || args.iter().any(|a| expr_calls_func(a, target))
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => expr_calls_func(e, target),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => expr_calls_func(lhs, target) || expr_calls_func(rhs, target),
        TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
            args.iter().any(|a| expr_calls_func(a, target))
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            expr_calls_func(callee, target) || args.iter().any(|a| expr_calls_func(a, target))
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => fields.iter().any(|(_, _, e)| expr_calls_func(e, target)),
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            expr_calls_func(scrutinee, target)
                || arms.iter().any(|a| expr_calls_func(&a.body, target))
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_calls_func(cond, target)
                || then_branch.tail.as_deref().is_some_and(|t| expr_calls_func(t, target))
                || else_branch
                    .as_deref()
                    .is_some_and(|e| expr_calls_func(e, target))
        }
        TypedExprKind::Block(blk) => blk.tail.as_deref().is_some_and(|t| expr_calls_func(t, target)),
        _ => false,
    }
}

fn expr_node_count(expr: &TypedExpr) -> usize {
    match &expr.kind {
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. }
        | TypedExprKind::Assert { cond: e, .. } => 1 + expr_node_count(e),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => 1 + expr_node_count(lhs) + expr_node_count(rhs),
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            1 + args.iter().map(expr_node_count).sum::<usize>()
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            1 + expr_node_count(callee) + args.iter().map(expr_node_count).sum::<usize>()
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => 1 + fields.iter().map(|(_, _, e)| expr_node_count(e)).sum::<usize>(),
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            1 + expr_node_count(scrutinee)
                + arms.iter().map(|a| expr_node_count(&a.body)).sum::<usize>()
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            1 + expr_node_count(cond)
                + then_branch.tail.as_deref().map_or(0, expr_node_count)
                + else_branch.as_deref().map_or(0, expr_node_count)
        }
        TypedExprKind::Block(blk) => 1 + blk.tail.as_deref().map_or(0, expr_node_count),
        _ => 1,
    }
}

fn count_calls_in_module(module: &TypedModule) -> HashMap<u32, usize> {
    fn walk_block(b: &TypedBlock, out: &mut HashMap<u32, usize>) {
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. }
                | TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => walk_expr(value, out),
                TypedStmt::While { cond, body, .. } => {
                    walk_expr(cond, out);
                    walk_block(body, out);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &b.tail {
            walk_expr(t, out);
        }
    }
    fn walk_expr(e: &TypedExpr, out: &mut HashMap<u32, usize>) {
        match &e.kind {
            TypedExprKind::Call { func_idx, args } => {
                *out.entry(*func_idx).or_insert(0) += 1;
                args.iter().for_each(|a| walk_expr(a, out));
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                walk_expr(callee, out);
                args.iter().for_each(|a| walk_expr(a, out));
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => walk_expr(x, out),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                walk_expr(lhs, out);
                walk_expr(rhs, out);
            }
            TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter().for_each(|a| walk_expr(a, out));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter().for_each(|(_, _, x)| walk_expr(x, out));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                walk_expr(scrutinee, out);
                arms.iter().for_each(|a| walk_expr(&a.body, out));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                walk_expr(cond, out);
                walk_block(then_branch, out);
                if let Some(eb) = else_branch {
                    walk_expr(eb, out);
                }
            }
            TypedExprKind::Block(b) => walk_block(b, out),
            _ => {}
        }
    }
    let mut out = HashMap::new();
    for f in &module.funcs {
        walk_block(&f.body, &mut out);
    }
    out
}

pub(crate) fn is_pure_expr(e: &TypedExpr) -> bool {
    match &e.kind {
        TypedExprKind::I32Const(_)
        | TypedExprKind::I64Const(_)
        | TypedExprKind::F64Const(_)
        | TypedExprKind::LocalGet(_)
        | TypedExprKind::GlobalGet(_) => true,
        TypedExprKind::Unary { expr: x, .. } => is_pure_expr(x),
        TypedExprKind::Cast { expr: x, from, to } => {
            matches!(
                (from, to),
                (Type::I32, Type::I64 | Type::F64 | Type::F32)
                    | (Type::I64, Type::F64 | Type::F32)
                    | (Type::F32, Type::F64)
            ) && is_pure_expr(x)
        }
        TypedExprKind::Binary { op, lhs, rhs, .. } => {
            !matches!(op, BinaryOp::Div | BinaryOp::Mod) && is_pure_expr(lhs) && is_pure_expr(rhs)
        }
        _ => false,
    }
}

fn simplify_algebraic_block(block: &mut TypedBlock, strength_reduce: bool) -> usize {
    let mut count = 0;
    for s in &mut block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. }
            | TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value)
            | TypedStmt::Return(Some(value), _) => count += simplify_algebraic_expr(value, strength_reduce),
            TypedStmt::While { cond, body, .. } => {
                count += simplify_algebraic_expr(cond, strength_reduce);
                count += simplify_algebraic_block(body, strength_reduce);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &mut block.tail {
        count += simplify_algebraic_expr(t, strength_reduce);
    }
    count
}

fn same_pure_expr(a: &TypedExpr, b: &TypedExpr) -> bool {
    if !is_pure_expr(a) || !is_pure_expr(b) {
        return false;
    }
    match (&a.kind, &b.kind) {
        (TypedExprKind::LocalGet(x), TypedExprKind::LocalGet(y)) => x == y,
        (TypedExprKind::GlobalGet(x), TypedExprKind::GlobalGet(y)) => x == y,
        (TypedExprKind::I32Const(x), TypedExprKind::I32Const(y)) => x == y,
        (TypedExprKind::I64Const(x), TypedExprKind::I64Const(y)) => x == y,
        _ => false,
    }
}

fn simplify_algebraic_expr(expr: &mut TypedExpr, strength_reduce: bool) -> usize {
    let mut count = 0;
    match &mut expr.kind {
        TypedExprKind::Unary { op, expr: inner } => {
            count += simplify_algebraic_expr(inner, strength_reduce);
            if *op == UnaryOp::Not && expr.ty == Type::Bool
                && let TypedExprKind::Unary { op: UnaryOp::Not, expr: orig } = &mut inner.kind
                    && orig.ty == Type::Bool {
                        let replaced = orig.as_ref().clone();
                        *expr = replaced;
                        return count + 1;
                    }
        }
        TypedExprKind::Binary { op, lhs, rhs, operand_ty } => {
            count += simplify_algebraic_expr(lhs, strength_reduce);
            count += simplify_algebraic_expr(rhs, strength_reduce);
            if *operand_ty == Type::I32 || *operand_ty == Type::Bool {
                if same_pure_expr(lhs, rhs) {
                    let rep = match op {
                        BinaryOp::Sub | BinaryOp::BitXor if *operand_ty == Type::I32 => Some(0),
                        BinaryOp::Eq => Some(1),
                        BinaryOp::NotEq => Some(0),
                        _ => None,
                    };
                    if let Some(v) = rep {
                        expr.kind = TypedExprKind::I32Const(v);
                        return count + 1;
                    }
                }
            } else if *operand_ty == Type::I64 && same_pure_expr(lhs, rhs) {
                match op {
                    BinaryOp::Sub | BinaryOp::BitXor => {
                        expr.kind = TypedExprKind::I64Const(0);
                        return count + 1;
                    }
                    BinaryOp::Eq => {
                        expr.kind = TypedExprKind::I32Const(1);
                        return count + 1;
                    }
                    BinaryOp::NotEq => {
                        expr.kind = TypedExprKind::I32Const(0);
                        return count + 1;
                    }
                    _ => {}
                }
            }
            if *operand_ty == Type::I32 {
                let replacement = match (*op, &lhs.kind, &rhs.kind) {
                    (BinaryOp::Add, _, TypedExprKind::I32Const(0))
                    | (BinaryOp::Sub, _, TypedExprKind::I32Const(0))
                    | (BinaryOp::Mul, _, TypedExprKind::I32Const(1))
                    | (BinaryOp::Div, _, TypedExprKind::I32Const(1))
                    | (BinaryOp::BitOr, _, TypedExprKind::I32Const(0))
                    | (BinaryOp::BitXor, _, TypedExprKind::I32Const(0))
                    | (BinaryOp::Shl, _, TypedExprKind::I32Const(0)) => Some(lhs.as_ref().clone()),
                    (BinaryOp::Add, TypedExprKind::I32Const(0), _)
                    | (BinaryOp::Mul, TypedExprKind::I32Const(1), _)
                    | (BinaryOp::BitOr, TypedExprKind::I32Const(0), _)
                    | (BinaryOp::BitXor, TypedExprKind::I32Const(0), _) => Some(rhs.as_ref().clone()),
                    (BinaryOp::Mul | BinaryOp::BitAnd, _, TypedExprKind::I32Const(0)) if is_pure_expr(lhs) => {
                        Some(TypedExpr { kind: TypedExprKind::I32Const(0), ty: expr.ty.clone(), span: expr.span })
                    }
                    (BinaryOp::Mul | BinaryOp::BitAnd, TypedExprKind::I32Const(0), _) if is_pure_expr(rhs) => {
                        Some(TypedExpr { kind: TypedExprKind::I32Const(0), ty: expr.ty.clone(), span: expr.span })
                    }
                    _ => None,
                };
                if let Some(rep) = replacement {
                    *expr = rep;
                    return count + 1;
                }
                if strength_reduce && *op == BinaryOp::Mul {
                    if let TypedExprKind::I32Const(k) = rhs.kind
                        && k > 1 && (k as u32).is_power_of_two() {
                            *op = BinaryOp::Shl;
                            rhs.kind = TypedExprKind::I32Const(k.trailing_zeros() as i32);
                            count += 1;
                        } else if let TypedExprKind::I32Const(k) = lhs.kind
                            && k > 1 && (k as u32).is_power_of_two() {
                                *op = BinaryOp::Shl;
                                let shift = k.trailing_zeros() as i32;
                                std::mem::swap(lhs, rhs);
                                rhs.kind = TypedExprKind::I32Const(shift);
                                count += 1;
                            }
                }
            } else if *operand_ty == Type::I64 {
                let replacement = match (*op, &lhs.kind, &rhs.kind) {
                    (BinaryOp::Add, _, TypedExprKind::I64Const(0))
                    | (BinaryOp::Sub, _, TypedExprKind::I64Const(0))
                    | (BinaryOp::Mul, _, TypedExprKind::I64Const(1))
                    | (BinaryOp::Div, _, TypedExprKind::I64Const(1))
                    | (BinaryOp::BitOr, _, TypedExprKind::I64Const(0))
                    | (BinaryOp::BitXor, _, TypedExprKind::I64Const(0)) => Some(lhs.as_ref().clone()),
                    (BinaryOp::Add, TypedExprKind::I64Const(0), _)
                    | (BinaryOp::Mul, TypedExprKind::I64Const(1), _)
                    | (BinaryOp::BitOr, TypedExprKind::I64Const(0), _)
                    | (BinaryOp::BitXor, TypedExprKind::I64Const(0), _) => Some(rhs.as_ref().clone()),
                    (BinaryOp::Mul | BinaryOp::BitAnd, _, TypedExprKind::I64Const(0)) if is_pure_expr(lhs) => {
                        Some(TypedExpr { kind: TypedExprKind::I64Const(0), ty: expr.ty.clone(), span: expr.span })
                    }
                    (BinaryOp::Mul | BinaryOp::BitAnd, TypedExprKind::I64Const(0), _) if is_pure_expr(rhs) => {
                        Some(TypedExpr { kind: TypedExprKind::I64Const(0), ty: expr.ty.clone(), span: expr.span })
                    }
                    _ => None,
                };
                if let Some(rep) = replacement {
                    *expr = rep;
                    return count + 1;
                }
                if strength_reduce && *op == BinaryOp::Mul {
                    if let TypedExprKind::I64Const(k) = rhs.kind
                        && k > 1 && (k as u64).is_power_of_two() {
                            *op = BinaryOp::Shl;
                            rhs.kind = TypedExprKind::I64Const(k.trailing_zeros() as i64);
                            count += 1;
                        } else if let TypedExprKind::I64Const(k) = lhs.kind
                            && k > 1 && (k as u64).is_power_of_two() {
                                *op = BinaryOp::Shl;
                                let shift = k.trailing_zeros() as i64;
                                std::mem::swap(lhs, rhs);
                                rhs.kind = TypedExprKind::I64Const(shift);
                                count += 1;
                            }
                }
            }
        }
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            args.iter_mut().for_each(|a| count += simplify_algebraic_expr(a, strength_reduce));
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            count += simplify_algebraic_expr(callee, strength_reduce);
            args.iter_mut().for_each(|a| count += simplify_algebraic_expr(a, strength_reduce));
        }
        TypedExprKind::If { cond, then_branch, else_branch } => {
            count += simplify_algebraic_expr(cond, strength_reduce);
            count += simplify_algebraic_block(then_branch, strength_reduce);
            if let Some(eb) = else_branch {
                count += simplify_algebraic_expr(eb, strength_reduce);
            }
        }
        TypedExprKind::Block(b) => count += simplify_algebraic_block(b, strength_reduce),
        TypedExprKind::Match { scrutinee, arms, .. } => {
            count += simplify_algebraic_expr(scrutinee, strength_reduce);
            arms.iter_mut().for_each(|a| count += simplify_algebraic_expr(&mut a.body, strength_reduce));
        }
        _ => {}
    }
    count
}

fn propagate_constants_in_func(f: &mut TypedFunc) -> usize {
    fn count_sets_block(b: &TypedBlock, sets: &mut HashMap<u32, usize>) {
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { idx, value, .. } => {
                    *sets.entry(*idx).or_insert(0) += 1;
                    count_sets_expr(value, sets);
                }
                TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => count_sets_expr(value, sets),
                TypedStmt::While { cond, body, .. } => {
                    count_sets_expr(cond, sets);
                    count_sets_block(body, sets);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &b.tail {
            count_sets_expr(t, sets);
        }
    }
    fn count_sets_expr(e: &TypedExpr, sets: &mut HashMap<u32, usize>) {
        match &e.kind {
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count_sets_expr(x, sets),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                count_sets_expr(lhs, sets);
                count_sets_expr(rhs, sets);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter().for_each(|a| count_sets_expr(a, sets));
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                count_sets_expr(callee, sets);
                args.iter().for_each(|a| count_sets_expr(a, sets));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter().for_each(|(_, _, x)| count_sets_expr(x, sets));
            }
            TypedExprKind::Match { scrutinee, scrutinee_local, arms, .. } => {
                *sets.entry(*scrutinee_local).or_insert(0) += 1;
                count_sets_expr(scrutinee, sets);
                for a in arms {
                    for (bidx, _, _, _) in &a.bindings {
                        *sets.entry(*bidx).or_insert(0) += 1;
                    }
                    count_sets_expr(&a.body, sets);
                }
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                count_sets_expr(cond, sets);
                count_sets_block(then_branch, sets);
                if let Some(eb) = else_branch {
                    count_sets_expr(eb, sets);
                }
            }
            TypedExprKind::Block(b) => count_sets_block(b, sets),
            _ => {}
        }
    }
    fn replace_block(b: &mut TypedBlock, consts: &HashMap<u32, TypedExprKind>) -> usize {
        let mut count = 0;
        let mut kept = Vec::with_capacity(b.stmts.len());
        for mut s in std::mem::take(&mut b.stmts) {
            match &mut s {
                TypedStmt::LocalSet { idx, value, .. } => {
                    if consts.contains_key(idx) {
                        count += 1;
                        continue;
                    }
                    count += replace_expr(value, consts);
                }
                TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => count += replace_expr(value, consts),
                TypedStmt::While { cond, body, .. } => {
                    count += replace_expr(cond, consts);
                    count += replace_block(body, consts);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
            kept.push(s);
        }
        b.stmts = kept;
        if let Some(t) = &mut b.tail {
            count += replace_expr(t, consts);
        }
        count
    }
    fn replace_expr(e: &mut TypedExpr, consts: &HashMap<u32, TypedExprKind>) -> usize {
        if let TypedExprKind::LocalGet(local) = e.kind {
            if let Some(k) = consts.get(&local) {
                e.kind = k.clone();
                return 1;
            }
            return 0;
        }
        let mut count = 0;
        match &mut e.kind {
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count += replace_expr(x, consts),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                count += replace_expr(lhs, consts);
                count += replace_expr(rhs, consts);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter_mut().for_each(|a| count += replace_expr(a, consts));
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                count += replace_expr(callee, consts);
                args.iter_mut().for_each(|a| count += replace_expr(a, consts));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter_mut().for_each(|(_, _, x)| count += replace_expr(x, consts));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                count += replace_expr(scrutinee, consts);
                arms.iter_mut().for_each(|a| count += replace_expr(&mut a.body, consts));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                count += replace_expr(cond, consts);
                count += replace_block(then_branch, consts);
                if let Some(eb) = else_branch {
                    count += replace_expr(eb, consts);
                }
            }
            TypedExprKind::Block(b) => count += replace_block(b, consts),
            _ => {}
        }
        count
    }

    let mut sets = HashMap::new();
    count_sets_block(&f.body, &mut sets);
    let params_len = f.params.len() as u32;
    let mut seen_reads: HashSet<u32> = HashSet::new();
    let mut consts = HashMap::new();
    fn collect_reads_stmt(s: &TypedStmt, out: &mut HashSet<u32>) {
        match s {
            TypedStmt::LocalSet { value, .. }
            | TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value)
            | TypedStmt::Return(Some(value), _) => collect_reads_expr(value, out),
            TypedStmt::While { cond, body, .. } => {
                collect_reads_expr(cond, out);
                for bs in &body.stmts {
                    collect_reads_stmt(bs, out);
                }
                if let Some(t) = &body.tail {
                    collect_reads_expr(t, out);
                }
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    fn collect_reads_expr(e: &TypedExpr, out: &mut HashSet<u32>) {
        match &e.kind {
            TypedExprKind::LocalGet(idx) => {
                out.insert(*idx);
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => collect_reads_expr(x, out),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                collect_reads_expr(lhs, out);
                collect_reads_expr(rhs, out);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter().for_each(|a| collect_reads_expr(a, out));
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                collect_reads_expr(callee, out);
                args.iter().for_each(|a| collect_reads_expr(a, out));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter().for_each(|(_, _, x)| collect_reads_expr(x, out));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                collect_reads_expr(scrutinee, out);
                arms.iter().for_each(|a| collect_reads_expr(&a.body, out));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                collect_reads_expr(cond, out);
                for bs in &then_branch.stmts {
                    collect_reads_stmt(bs, out);
                }
                if let Some(t) = &then_branch.tail {
                    collect_reads_expr(t, out);
                }
                if let Some(eb) = else_branch {
                    collect_reads_expr(eb, out);
                }
            }
            TypedExprKind::Block(b) => {
                for bs in &b.stmts {
                    collect_reads_stmt(bs, out);
                }
                if let Some(t) = &b.tail {
                    collect_reads_expr(t, out);
                }
            }
            _ => {}
        }
    }
    let mut initialized_once: HashSet<u32> = HashSet::new();
    for s in &f.body.stmts {
        if let TypedStmt::LocalSet { idx, value, .. } = s {
            collect_reads_expr(value, &mut seen_reads);
            let single_write = *idx >= params_len && sets.get(idx).copied() == Some(1) && !seen_reads.contains(idx);
            if single_write {
                match &value.kind {
                    TypedExprKind::I32Const(_) | TypedExprKind::I64Const(_) | TypedExprKind::F64Const(_) => {
                        consts.insert(*idx, value.kind.clone());
                    }
                    TypedExprKind::LocalGet(src) => {
                        let src_immutable = (*src < params_len && sets.get(src).copied().unwrap_or(0) == 0)
                            || initialized_once.contains(src);
                        if src_immutable && *src != *idx {
                            let resolved = consts
                                .get(src)
                                .cloned()
                                .unwrap_or(TypedExprKind::LocalGet(*src));
                            consts.insert(*idx, resolved);
                        }
                    }
                    _ => {}
                }
                initialized_once.insert(*idx);
            }
        } else {
            collect_reads_stmt(s, &mut seen_reads);
        }
    }
    let mut replaced = 0usize;
    if !consts.is_empty() {
        replaced += replace_block(&mut f.body, &consts);
    }
    // Propagación léxica dentro de bloques anidados (`if`, `else`, `match`, `block`).
    fn scoped_block(
        b: &mut TypedBlock,
        sets: &HashMap<u32, usize>,
        params_len: u32,
        outer: &HashMap<u32, TypedExprKind>,
        seen_reads: &mut HashSet<u32>,
    ) -> usize {
        let mut env = outer.clone();
        let mut count = 0usize;
        let mut kept = Vec::with_capacity(b.stmts.len());
        for mut s in std::mem::take(&mut b.stmts) {
            match &mut s {
                TypedStmt::LocalSet { idx, value, .. } => {
                    count += replace_expr(value, &env);
                    let single = *idx >= params_len
                        && sets.get(idx).copied() == Some(1)
                        && !seen_reads.contains(idx)
                        && !env.contains_key(idx);
                    if single {
                        match &value.kind {
                            TypedExprKind::I32Const(_)
                            | TypedExprKind::I64Const(_)
                            | TypedExprKind::F64Const(_) => {
                                env.insert(*idx, value.kind.clone());
                                count += 1;
                                continue;
                            }
                            TypedExprKind::LocalGet(src)
                                if *src != *idx && *src < params_len && sets.get(src).copied().unwrap_or(0) == 0 =>
                            {
                                env.insert(*idx, TypedExprKind::LocalGet(*src));
                                count += 1;
                                continue;
                            }
                            _ => {}
                        }
                    }
                    collect_reads_expr(value, seen_reads);
                }
                TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => {
                    count += scoped_expr(value, sets, params_len, &env, seen_reads);
                }
                TypedStmt::While { cond, body, .. } => {
                    count += replace_expr(cond, &env);
                    let mut loop_env = env.clone();
                    let mut loop_sets = HashMap::new();
                    count_sets_block(body, &mut loop_sets);
                    for k in loop_sets.keys() {
                        loop_env.remove(k);
                    }
                    count += scoped_block(body, sets, params_len, &loop_env, seen_reads);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
            kept.push(s);
        }
        b.stmts = kept;
        if let Some(t) = &mut b.tail {
            count += scoped_expr(t, sets, params_len, &env, seen_reads);
        }
        count
    }
    fn scoped_expr(
        e: &mut TypedExpr,
        sets: &HashMap<u32, usize>,
        params_len: u32,
        env: &HashMap<u32, TypedExprKind>,
        seen_reads: &mut HashSet<u32>,
    ) -> usize {
        match &mut e.kind {
            TypedExprKind::If { cond, then_branch, else_branch } => {
                let mut count = replace_expr(cond, env);
                collect_reads_expr(cond, seen_reads);
                count += scoped_block(then_branch, sets, params_len, env, seen_reads);
                if let Some(eb) = else_branch {
                    count += scoped_expr(eb, sets, params_len, env, seen_reads);
                }
                count
            }
            TypedExprKind::Block(b) => scoped_block(b, sets, params_len, env, seen_reads),
            TypedExprKind::Match { scrutinee, arms, .. } => {
                let mut count = replace_expr(scrutinee, env);
                collect_reads_expr(scrutinee, seen_reads);
                for arm in arms {
                    let mut arm_env = env.clone();
                    for (bidx, _, _, _) in &arm.bindings {
                        arm_env.remove(bidx);
                    }
                    count += scoped_expr(&mut arm.body, sets, params_len, &arm_env, seen_reads);
                }
                count
            }
            _ => {
                let count = replace_expr(e, env);
                collect_reads_expr(e, seen_reads);
                count
            }
        }
    }
    let mut scoped_reads = HashSet::new();
    replaced += scoped_block(&mut f.body, &sets, params_len, &HashMap::new(), &mut scoped_reads);
    replaced
}

/// Saca `len(xs)` fuera de un `while` cuando el cuerpo no modifica `xs` ni llama a funciones.
fn hoist_loop_lens_in_func(f: &mut TypedFunc) -> usize {
    fn collect_lens_expr(e: &TypedExpr, out: &mut Vec<(u32, Type)>) {
        match &e.kind {
            TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, args }
                if args.len() == 1 =>
            {
                if let TypedExprKind::LocalGet(idx) = args[0].kind
                    && !out.iter().any(|(x, _)| *x == idx)
                {
                    out.push((idx, args[0].ty.clone()));
                }
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. } => collect_lens_expr(x, out),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                collect_lens_expr(lhs, out);
                collect_lens_expr(rhs, out);
            }
            _ => {}
        }
    }
    fn block_keeps_list_len(b: &TypedBlock, list_idx: u32) -> bool {
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { idx, value, .. } => {
                    if *idx == list_idx || !expr_keeps_list_len(value, list_idx) {
                        return false;
                    }
                }
                TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => {
                    if !expr_keeps_list_len(value, list_idx) {
                        return false;
                    }
                }
                TypedStmt::While { cond, body, .. } => {
                    if !expr_keeps_list_len(cond, list_idx) || !block_keeps_list_len(body, list_idx) {
                        return false;
                    }
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        b.tail.as_ref().is_none_or(|t| expr_keeps_list_len(t, list_idx))
    }
    fn expr_keeps_list_len(e: &TypedExpr, list_idx: u32) -> bool {
        match &e.kind {
            TypedExprKind::Call { .. } | TypedExprKind::CallIndirect { .. } => false,
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                if matches!(
                    intrinsic,
                    Intrinsic::ListPush | Intrinsic::ListPop | Intrinsic::ListRemoveAt | Intrinsic::ListClear
                ) {
                    return false;
                }
                args.iter().all(|a| expr_keeps_list_len(a, list_idx))
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => expr_keeps_list_len(x, list_idx),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                expr_keeps_list_len(lhs, list_idx) && expr_keeps_list_len(rhs, list_idx)
            }
            TypedExprKind::ListNew { elems, .. } => elems.iter().all(|a| expr_keeps_list_len(a, list_idx)),
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter().all(|(_, _, x)| expr_keeps_list_len(x, list_idx))
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                expr_keeps_list_len(scrutinee, list_idx)
                    && arms.iter().all(|a| {
                        !a.bindings.iter().any(|(bidx, _, _, _)| *bidx == list_idx)
                            && expr_keeps_list_len(&a.body, list_idx)
                    })
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                expr_keeps_list_len(cond, list_idx)
                    && block_keeps_list_len(then_branch, list_idx)
                    && else_branch.as_ref().is_none_or(|eb| expr_keeps_list_len(eb, list_idx))
            }
            TypedExprKind::Block(b) => block_keeps_list_len(b, list_idx),
            _ => true,
        }
    }
    fn replace_len_block(b: &mut TypedBlock, list_idx: u32, len_local: u32) -> usize {
        let mut count = 0;
        for s in &mut b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. }
                | TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => count += replace_len_expr(value, list_idx, len_local),
                TypedStmt::While { cond, body, .. } => {
                    count += replace_len_expr(cond, list_idx, len_local);
                    count += replace_len_block(body, list_idx, len_local);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &mut b.tail {
            count += replace_len_expr(t, list_idx, len_local);
        }
        count
    }
    fn replace_len_expr(e: &mut TypedExpr, list_idx: u32, len_local: u32) -> usize {
        if let TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, args } = &e.kind
            && args.len() == 1
            && matches!(args[0].kind, TypedExprKind::LocalGet(idx) if idx == list_idx)
        {
            e.kind = TypedExprKind::LocalGet(len_local);
            return 1;
        }
        let mut count = 0;
        match &mut e.kind {
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count += replace_len_expr(x, list_idx, len_local),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                count += replace_len_expr(lhs, list_idx, len_local);
                count += replace_len_expr(rhs, list_idx, len_local);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter_mut().for_each(|a| count += replace_len_expr(a, list_idx, len_local));
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                count += replace_len_expr(callee, list_idx, len_local);
                args.iter_mut().for_each(|a| count += replace_len_expr(a, list_idx, len_local));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter_mut().for_each(|(_, _, x)| count += replace_len_expr(x, list_idx, len_local));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                count += replace_len_expr(scrutinee, list_idx, len_local);
                arms.iter_mut().for_each(|a| count += replace_len_expr(&mut a.body, list_idx, len_local));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                count += replace_len_expr(cond, list_idx, len_local);
                count += replace_len_block(then_branch, list_idx, len_local);
                if let Some(eb) = else_branch {
                    count += replace_len_expr(eb, list_idx, len_local);
                }
            }
            TypedExprKind::Block(b) => count += replace_len_block(b, list_idx, len_local),
            _ => {}
        }
        count
    }

    let params_len = f.params.len() as u32;
    let mut count = 0usize;
    let mut out = Vec::with_capacity(f.body.stmts.len());
    for mut s in std::mem::take(&mut f.body.stmts) {
        if let TypedStmt::While { cond, body, span } = &mut s {
            let mut candidates = Vec::new();
            collect_lens_expr(cond, &mut candidates);
            for (list_idx, list_ty) in candidates {
                if block_keeps_list_len(body, list_idx) {
                    let len_local = params_len + f.locals.len() as u32;
                    f.locals.push(Type::I32);
                    f.local_names.push(format!("__rt_len_{list_idx}"));
                    out.push(TypedStmt::LocalSet {
                        idx: len_local,
                        value: TypedExpr {
                            kind: TypedExprKind::IntrinsicCall {
                                intrinsic: Intrinsic::ListLen,
                                args: vec![TypedExpr {
                                    kind: TypedExprKind::LocalGet(list_idx),
                                    ty: list_ty,
                                    span: *span,
                                }],
                            },
                            ty: Type::I32,
                            span: *span,
                        },
                        span: *span,
                    });
                    count += replace_len_expr(cond, list_idx, len_local);
                    count += replace_len_block(body, list_idx, len_local);
                }
            }
        }
        out.push(s);
    }
    f.body.stmts = out;
    count
}

/// Marca `xs[i]` como `checked: false` dentro de un `while i < len(xs)` cuando `i >= 0`,
/// `xs` no muta y `i` solo avanza de forma positiva tras leer `xs[i]`.
fn eliminate_bounds_checks_in_func(f: &mut TypedFunc) -> usize {
    fn is_pos_step_on(s: &TypedStmt, idx: u32) -> bool {
        matches!(
            s,
            TypedStmt::LocalSet {
                idx: target,
                value: TypedExpr {
                    kind: TypedExprKind::Binary {
                        op: BinaryOp::Add,
                        lhs,
                        rhs,
                        operand_ty: Type::I32,
                    },
                    ..
                },
                ..
            } if *target == idx
                && matches!(lhs.kind, TypedExprKind::LocalGet(l) if l == idx)
                && matches!(rhs.kind, TypedExprKind::I32Const(k) if k > 0)
        )
    }
    fn expr_is_safe_bce(e: &TypedExpr, list_idx: u32, idx: u32) -> bool {
        match &e.kind {
            TypedExprKind::Call { .. } | TypedExprKind::CallIndirect { .. } => false,
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                !matches!(
                    intrinsic,
                    Intrinsic::ListPush | Intrinsic::ListPop | Intrinsic::ListRemoveAt | Intrinsic::ListClear
                ) && args.iter().all(|a| expr_is_safe_bce(a, list_idx, idx))
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => expr_is_safe_bce(x, list_idx, idx),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                expr_is_safe_bce(lhs, list_idx, idx) && expr_is_safe_bce(rhs, list_idx, idx)
            }
            TypedExprKind::ListNew { elems, .. } => elems.iter().all(|a| expr_is_safe_bce(a, list_idx, idx)),
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter().all(|(_, _, x)| expr_is_safe_bce(x, list_idx, idx))
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                expr_is_safe_bce(scrutinee, list_idx, idx)
                    && arms.iter().all(|a| {
                        !a.bindings.iter().any(|(b, _, _, _)| *b == list_idx || *b == idx)
                            && expr_is_safe_bce(&a.body, list_idx, idx)
                    })
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                expr_is_safe_bce(cond, list_idx, idx)
                    && block_has_no_writes(then_branch, list_idx, idx)
                    && else_branch.as_ref().is_none_or(|eb| expr_is_safe_bce(eb, list_idx, idx))
            }
            TypedExprKind::Block(b) => block_has_no_writes(b, list_idx, idx),
            _ => true,
        }
    }
    fn block_has_no_writes(b: &TypedBlock, list_idx: u32, idx: u32) -> bool {
        b.stmts.iter().all(|s| match s {
            TypedStmt::LocalSet { idx: target, value, .. } => {
                *target != list_idx && *target != idx && expr_is_safe_bce(value, list_idx, idx)
            }
            TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value)
            | TypedStmt::Return(Some(value), _) => expr_is_safe_bce(value, list_idx, idx),
            TypedStmt::While { cond, body, .. } => {
                expr_is_safe_bce(cond, list_idx, idx) && block_has_no_writes(body, list_idx, idx)
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => true,
        }) && b.tail.as_ref().is_none_or(|t| expr_is_safe_bce(t, list_idx, idx))
    }
    fn mark_expr(e: &mut TypedExpr, list_idx: u32, idx: u32) -> usize {
        let mut count = 0;
        match &mut e.kind {
            TypedExprKind::ListGet { target, index, checked, .. } => {
                count += mark_expr(target, list_idx, idx);
                count += mark_expr(index, list_idx, idx);
                if *checked
                    && matches!(target.kind, TypedExprKind::LocalGet(l) if l == list_idx)
                    && matches!(index.kind, TypedExprKind::LocalGet(i) if i == idx)
                {
                    *checked = false;
                    count += 1;
                }
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count += mark_expr(x, list_idx, idx),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. } => {
                count += mark_expr(lhs, list_idx, idx);
                count += mark_expr(rhs, list_idx, idx);
            }
            TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter_mut().for_each(|a| count += mark_expr(a, list_idx, idx));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter_mut().for_each(|(_, _, x)| count += mark_expr(x, list_idx, idx));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                count += mark_expr(scrutinee, list_idx, idx);
                arms.iter_mut().for_each(|a| count += mark_expr(&mut a.body, list_idx, idx));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                count += mark_expr(cond, list_idx, idx);
                count += mark_block(then_branch, list_idx, idx);
                if let Some(eb) = else_branch {
                    count += mark_expr(eb, list_idx, idx);
                }
            }
            TypedExprKind::Block(b) => count += mark_block(b, list_idx, idx),
            _ => {}
        }
        count
    }
    fn mark_block(b: &mut TypedBlock, list_idx: u32, idx: u32) -> usize {
        let mut count = 0;
        for s in &mut b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. }
                | TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => count += mark_expr(value, list_idx, idx),
                TypedStmt::While { cond, body, .. } => {
                    count += mark_expr(cond, list_idx, idx);
                    count += mark_block(body, list_idx, idx);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &mut b.tail {
            count += mark_expr(t, list_idx, idx);
        }
        count
    }

    let mut non_neg: HashSet<u32> = HashSet::new();
    let mut len_of: HashMap<u32, u32> = HashMap::new();
    let mut count = 0usize;
    for s in &mut f.body.stmts {
        match s {
            TypedStmt::LocalSet { idx, value, .. } => {
                if matches!(value.kind, TypedExprKind::I32Const(v) if v >= 0) {
                    non_neg.insert(*idx);
                } else {
                    non_neg.remove(idx);
                }
                if let TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, args } = &value.kind
                    && args.len() == 1
                    && let TypedExprKind::LocalGet(list_idx) = args[0].kind
                {
                    len_of.insert(*idx, list_idx);
                } else {
                    len_of.remove(idx);
                }
                len_of.retain(|_, list| *list != *idx);
            }
            TypedStmt::While { cond, body, .. } => {
                if let TypedExprKind::Binary { op: BinaryOp::Lt, lhs, rhs, operand_ty: Type::I32 } = &cond.kind
                    && let TypedExprKind::LocalGet(idx) = lhs.kind
                    && non_neg.contains(&idx)
                {
                    let bound_list = match &rhs.kind {
                        TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, args }
                            if args.len() == 1 =>
                        {
                            if let TypedExprKind::LocalGet(l) = args[0].kind { Some(l) } else { None }
                        }
                        TypedExprKind::LocalGet(len_loc) => len_of.get(len_loc).copied(),
                        _ => None,
                    };
                    if let Some(list_idx) = bound_list {
                        // Verificar que `body` solo incremente `idx` al final y no toque `list_idx`.
                        let step_pos = body.stmts.iter().position(|bs| is_pos_step_on(bs, idx));
                        let ok = match step_pos {
                            Some(pos) => {
                                let before_ok = body.stmts[..pos].iter().all(|bs| match bs {
                                    TypedStmt::LocalSet { idx: t, value, .. } => {
                                        *t != list_idx && *t != idx && expr_is_safe_bce(value, list_idx, idx)
                                    }
                                    TypedStmt::GlobalSet { value, .. }
                                    | TypedStmt::Expr(value)
                                    | TypedStmt::Return(Some(value), _) => expr_is_safe_bce(value, list_idx, idx),
                                    TypedStmt::While { cond, body, .. } => {
                                        expr_is_safe_bce(cond, list_idx, idx)
                                            && block_has_no_writes(body, list_idx, idx)
                                    }
                                    TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => true,
                                });
                                let after_ok = body.stmts[pos + 1..].iter().all(|bs| match bs {
                                    TypedStmt::LocalSet { idx: t, value, .. } => {
                                        *t != list_idx && *t != idx && expr_is_safe_bce(value, list_idx, idx)
                                    }
                                    TypedStmt::GlobalSet { value, .. }
                                    | TypedStmt::Expr(value)
                                    | TypedStmt::Return(Some(value), _) => expr_is_safe_bce(value, list_idx, idx),
                                    _ => true,
                                }) && body.tail.as_ref().is_none_or(|t| expr_is_safe_bce(t, list_idx, idx));
                                before_ok && after_ok
                            }
                            None => false,
                        };
                        if ok && let Some(pos) = step_pos {
                            for bs in &mut body.stmts[..pos] {
                                match bs {
                                    TypedStmt::LocalSet { value, .. }
                                    | TypedStmt::GlobalSet { value, .. }
                                    | TypedStmt::Expr(value)
                                    | TypedStmt::Return(Some(value), _) => count += mark_expr(value, list_idx, idx),
                                    TypedStmt::While { cond, body, .. } => {
                                        count += mark_expr(cond, list_idx, idx);
                                        count += mark_block(body, list_idx, idx);
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                non_neg.clear();
                len_of.clear();
            }
            TypedStmt::GlobalSet { .. } | TypedStmt::Expr(_) | TypedStmt::Return(..) => {}
            TypedStmt::Break(_) | TypedStmt::Continue(_) => {
                non_neg.clear();
                len_of.clear();
            }
        }
    }
    count
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum CseAtom {
    Local(u32),
    I32(i32),
    I64(i64),
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum CseKey {
    Binary(u8, CseAtom, CseAtom, u8),
    FieldGet(u32, u32, u32),
    ListLen(u32),
}

impl CseKey {
    fn from_expr(e: &TypedExpr) -> Option<Self> {
        let atom = |x: &TypedExpr| match x.kind {
            TypedExprKind::LocalGet(i) => Some(CseAtom::Local(i)),
            TypedExprKind::I32Const(v) => Some(CseAtom::I32(v)),
            TypedExprKind::I64Const(v) => Some(CseAtom::I64(v)),
            _ => None,
        };
        match &e.kind {
            TypedExprKind::Binary { op, lhs, rhs, operand_ty }
                if !matches!(op, BinaryOp::Div | BinaryOp::Mod) =>
            {
                let ty_tag = match operand_ty {
                    Type::I32 => 1,
                    Type::I64 => 2,
                    Type::Bool => 3,
                    _ => return None,
                };
                let op_tag = match op {
                    BinaryOp::Add => 1,
                    BinaryOp::Sub => 2,
                    BinaryOp::Mul => 3,
                    BinaryOp::BitAnd => 4,
                    BinaryOp::BitOr => 5,
                    BinaryOp::BitXor => 6,
                    BinaryOp::Shl => 7,
                    BinaryOp::Shr => 8,
                    BinaryOp::Eq => 9,
                    BinaryOp::NotEq => 10,
                    BinaryOp::Lt => 11,
                    BinaryOp::LtEq => 12,
                    BinaryOp::Gt => 13,
                    BinaryOp::GtEq => 14,
                    _ => return None,
                };
                Some(CseKey::Binary(op_tag, atom(lhs)?, atom(rhs)?, ty_tag))
            }
            TypedExprKind::FieldGet { target, struct_id, field_idx, .. } => {
                if let TypedExprKind::LocalGet(loc) = target.kind {
                    Some(CseKey::FieldGet(loc, *struct_id, *field_idx))
                } else {
                    None
                }
            }
            TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, args }
                if args.len() == 1 =>
            {
                if let TypedExprKind::LocalGet(loc) = args[0].kind {
                    Some(CseKey::ListLen(loc))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn uses_local(&self, loc: u32) -> bool {
        match self {
            CseKey::Binary(_, a, b, _) => {
                matches!(a, CseAtom::Local(x) if *x == loc) || matches!(b, CseAtom::Local(x) if *x == loc)
            }
            CseKey::FieldGet(x, _, _) | CseKey::ListLen(x) => *x == loc,
        }
    }
}

/// CSE local sin crear variables nuevas: reutiliza una local ya existente cuando la misma
/// expresión pura se repite dentro del mismo bloque lineal.
fn local_cse_block(b: &mut TypedBlock) -> usize {
    fn has_effect(e: &TypedExpr) -> bool {
        match &e.kind {
            TypedExprKind::Call { .. }
            | TypedExprKind::CallIndirect { .. }
            | TypedExprKind::Panic { .. } => true,
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                matches!(
                    intrinsic,
                    Intrinsic::ListPush | Intrinsic::ListPop | Intrinsic::ListRemoveAt | Intrinsic::ListClear
                        | Intrinsic::ListSetAt
                ) || args.iter().any(has_effect)
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => has_effect(x),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => has_effect(lhs) || has_effect(rhs),
            TypedExprKind::ListNew { elems, .. } => elems.iter().any(has_effect),
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => fields.iter().any(|(_, _, x)| has_effect(x)),
            TypedExprKind::If { .. } | TypedExprKind::Block(_) | TypedExprKind::Match { .. } => true,
            _ => false,
        }
    }
    fn replace_cse(e: &mut TypedExpr, cache: &HashMap<CseKey, u32>) -> usize {
        if let Some(key) = CseKey::from_expr(e)
            && let Some(&loc) = cache.get(&key)
        {
            e.kind = TypedExprKind::LocalGet(loc);
            return 1;
        }
        let mut count = 0;
        match &mut e.kind {
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count += replace_cse(x, cache),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                count += replace_cse(lhs, cache);
                count += replace_cse(rhs, cache);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter_mut().for_each(|a| count += replace_cse(a, cache));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter_mut().for_each(|(_, _, x)| count += replace_cse(x, cache));
            }
            _ => {}
        }
        count
    }

    let mut cache: HashMap<CseKey, u32> = HashMap::new();
    let mut count = 0;
    for s in &mut b.stmts {
        match s {
            TypedStmt::LocalSet { idx, value, .. } => {
                count += replace_cse(value, &cache);
                let effect = has_effect(value);
                if effect {
                    cache.clear();
                } else {
                    cache.retain(|k, &mut v| v != *idx && !k.uses_local(*idx));
                    if let Some(key) = CseKey::from_expr(value)
                        && !key.uses_local(*idx)
                    {
                        cache.insert(key, *idx);
                    }
                }
            }
            TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Expr(value)
            | TypedStmt::Return(Some(value), _) => {
                count += replace_cse(value, &cache);
                if has_effect(value) || matches!(s, TypedStmt::GlobalSet { .. }) {
                    cache.clear();
                }
            }
            TypedStmt::While { body, .. } => {
                cache.clear();
                count += local_cse_block(body);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {
                cache.clear();
            }
        }
    }
    if let Some(t) = &mut b.tail {
        count += replace_cse(t, &cache);
    }
    count
}

fn devirtualize_module(module: &mut TypedModule) -> usize {
    fn walk_block(b: &mut TypedBlock, fn_table: &[u32]) -> usize {
        let mut count = 0;
        for s in &mut b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. }
                | TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => count += walk_expr(value, fn_table),
                TypedStmt::While { cond, body, .. } => {
                    count += walk_expr(cond, fn_table);
                    count += walk_block(body, fn_table);
                }
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
            }
        }
        if let Some(t) = &mut b.tail {
            count += walk_expr(t, fn_table);
        }
        count
    }
    fn walk_expr(e: &mut TypedExpr, fn_table: &[u32]) -> usize {
        let mut count = 0;
        match &mut e.kind {
            TypedExprKind::CallIndirect { callee, args, .. } => {
                count += walk_expr(callee, fn_table);
                args.iter_mut().for_each(|a| count += walk_expr(a, fn_table));
                if let TypedExprKind::ClosureNew { table_idx, captures } = &callee.kind
                    && captures.is_empty()
                        && let Some(&fidx) = fn_table.get(*table_idx as usize) {
                            let mut direct_args = Vec::with_capacity(args.len() + 1);
                            direct_args.push(TypedExpr {
                                kind: TypedExprKind::I32Const(0),
                                ty: Type::I32,
                                span: e.span,
                            });
                            direct_args.append(args);
                            e.kind = TypedExprKind::Call { func_idx: fidx, args: direct_args };
                            return count + 1;
                        }
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => count += walk_expr(x, fn_table),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                count += walk_expr(lhs, fn_table);
                count += walk_expr(rhs, fn_table);
            }
            TypedExprKind::Call { args, .. }
            | TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                args.iter_mut().for_each(|a| count += walk_expr(a, fn_table));
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                fields.iter_mut().for_each(|(_, _, x)| count += walk_expr(x, fn_table));
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                count += walk_expr(scrutinee, fn_table);
                arms.iter_mut().for_each(|a| count += walk_expr(&mut a.body, fn_table));
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                count += walk_expr(cond, fn_table);
                count += walk_block(then_branch, fn_table);
                if let Some(eb) = else_branch {
                    count += walk_expr(eb, fn_table);
                }
            }
            TypedExprKind::Block(b) => count += walk_block(b, fn_table),
            _ => {}
        }
        count
    }
    let mut total = 0;
    let fn_table = &module.fn_table;
    for f in &mut module.funcs {
        total += walk_block(&mut f.body, fn_table);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::span::Span;

    fn sp() -> Span {
        Span { start: 0, end: 0, line: 1, col: 1, file_id: 0 }
    }

    #[test]
    fn trap_prone_float_to_int_cast_is_not_pure() {
        let cast_expr = TypedExpr {
            kind: TypedExprKind::Cast {
                expr: Box::new(TypedExpr {
                    kind: TypedExprKind::F64Const(f64::NAN),
                    ty: Type::F64,
                    span: sp(),
                }),
                from: Type::F64,
                to: Type::I32,
            },
            ty: Type::I32,
            span: sp(),
        };
        assert!(!is_pure_expr(&cast_expr));

        let safe_cast = TypedExpr {
            kind: TypedExprKind::Cast {
                expr: Box::new(TypedExpr {
                    kind: TypedExprKind::I32Const(7),
                    ty: Type::I32,
                    span: sp(),
                }),
                from: Type::I32,
                to: Type::F64,
            },
            ty: Type::F64,
            span: sp(),
        };
        assert!(is_pure_expr(&safe_cast));
    }

    #[test]
    fn inline_respects_budget_and_prevents_exponential_blowup() {
        let mut src = String::new();
        for i in (0..16).rev() {
            if i == 15 {
                src.push_str("fn f15(x: int) -> int { x + 1 }\n");
            } else {
                let prefix = if i == 0 { "export " } else { "" };
                src.push_str(&format!(
                    "{prefix}fn f{i}(x: int) -> int {{ f{next}(x) + f{next}(x) }}\n",
                    next = i + 1
                ));
            }
        }
        let mut module = crate::check_source("exp.rt", &src).expect("check_source");
        let _stats = optimize_module_with_level(&mut module, true, OptLevel::Extreme, |_| false);
        let entry = module.funcs.iter().find(|f| f.name == "f0").expect("f0");
        assert!(block_node_count(&entry.body) <= 4_500);
        assert!(entry.locals.len() < 40_000);
    }

    #[test]
    fn standard_opt_propagates_copies_and_folds_algebra_and_lists() {
        let src = r#"
import "std/list"
struct Par { a: int, b: int }

export fn copy_prop(x: int) -> int {
    let b = x
    let c = b
    c - c
}

export fn same_float_eq(f: float) -> bool {
    f == f
}

export fn list_const_len() -> int {
    len([10, 20, 30])
}

export fn list_const_get() -> int {
    [10, 20, 30][1]
}

export fn struct_field_fold(x: int) -> int {
    let p = Par { a: x, b: 99 }
    p.a
}
"#;
        let mut module = crate::check_source("opt_std.rt", src).expect("check_source");
        optimize_module(&mut module, true, |_| false);

        let copy_fn = module.funcs.iter().find(|f| f.name == "copy_prop").unwrap();
        assert!(matches!(copy_fn.body.tail.as_ref().unwrap().kind, TypedExprKind::I32Const(0)));

        // NaN == NaN es false en IEEE 754: no debe plegarse a true.
        let float_fn = module.funcs.iter().find(|f| f.name == "same_float_eq").unwrap();
        assert!(matches!(float_fn.body.tail.as_ref().unwrap().kind, TypedExprKind::Binary { .. }));

        let len_fn = module.funcs.iter().find(|f| f.name == "list_const_len").unwrap();
        assert!(matches!(len_fn.body.tail.as_ref().unwrap().kind, TypedExprKind::I32Const(3)));

        let get_fn = module.funcs.iter().find(|f| f.name == "list_const_get").unwrap();
        assert!(matches!(get_fn.body.tail.as_ref().unwrap().kind, TypedExprKind::I32Const(20)));
    }

    #[test]
    fn hoists_loop_len_when_list_is_not_mutated() {
        let src = r#"
export fn sum_list(xs: [int]) -> int {
    let mut i = 0
    let mut total = 0
    while i < len(xs) {
        total = total + xs[i]
        i = i + 1
    }
    total
}
"#;
        let mut module = crate::check_source("hoist.rt", src).expect("check_source");
        optimize_module(&mut module, true, |_| false);
        let f = module.funcs.iter().find(|f| f.name == "sum_list").unwrap();
        assert!(f.local_names.iter().any(|n| n.starts_with("__rt_len_")));
        let has_while_len = f.body.stmts.iter().any(|s| match s {
            TypedStmt::While { cond, .. } => matches!(
                &cond.kind,
                TypedExprKind::Binary { rhs, .. }
                    if matches!(rhs.kind, TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListLen, .. })
            ),
            _ => false,
        });
        assert!(!has_while_len, "len(xs) debe haberse sacado fuera del while");
    }

    #[test]
    fn eliminates_bounds_check_in_safe_loop_and_runs_local_cse() {
        let src = r#"
export fn sum_safe(xs: [int]) -> int {
    let mut i = 0
    let mut total = 0
    while i < len(xs) {
        total = total + xs[i]
        i = i + 1
    }
    total
}

export fn cse_pair(a: int, b: int) -> int {
    let x = a + b
    let y = a + b
    x * y
}
"#;
        let mut module = crate::check_source("bce_cse.rt", src).expect("check_source");
        optimize_module(&mut module, true, |_| false);

        let sum_fn = module.funcs.iter().find(|f| f.name == "sum_safe").unwrap();
        let mut found_unchecked = false;
        for s in &sum_fn.body.stmts {
            if let TypedStmt::While { body, .. } = s {
                for bs in &body.stmts {
                    if let TypedStmt::LocalSet {
                        value: TypedExpr { kind: TypedExprKind::Binary { rhs, .. }, .. },
                        ..
                    } = bs
                        && let TypedExprKind::ListGet { checked, .. } = rhs.kind
                    {
                        assert!(!checked, "xs[i] dentro de while i < len(xs) debe ir sin bounds check");
                        found_unchecked = true;
                    }
                }
            }
        }
        assert!(found_unchecked, "no se encontró xs[i] en sum_safe");
    }
}
