use std::collections::HashSet;

use crate::ast::*;
use crate::span::Span;

use super::checker::{and_all, bool_const, local_get};
use super::types::*;

pub(super) struct CheckedArm {
    pub(super) patterns: Vec<(Vec<TypedMatchCheck>, Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>)>,
    pub(super) guard: Option<TypedExpr>,
    pub(super) body: TypedExpr,
}

/// Un brazo con condición o con varias alternativas se baja a
/// `if (match x { alternativa => condición, .., _ => false }) { cuerpo } else { resto }`.
/// Las variables del patrón son locales de la función, así que el cuerpo las ve.
pub(super) fn lower_match(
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
pub(super) fn expand_pattern(pat: &Pattern) -> Option<Vec<Pattern>> {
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

pub(super) fn pattern_names(pat: &Pattern, out: &mut Vec<String>) {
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

pub(super) fn collect_free_vars_block(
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
pub(super) fn assigned_operand(op: Option<BinaryOp>, value: &Expr) -> &Expr {
    match &value.kind {
        ExprKind::Binary(_, _, operand) if op.is_some() => operand,
        _ => value,
    }
}

pub(super) fn types_compatible(expected: &Type, actual: &Type) -> bool {
    let any = |t: &Type| matches!(t, Type::Never | Type::Unknown);
    expected == actual || any(actual) || any(expected)
}

/// Resultado de una expresión de la que ya se informó un error.
pub(super) fn failed(span: Span) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::I32Const(0),
        ty: Type::Unknown,
        span,
    }
}

pub(super) fn unify_branch_types(a: &Type, b: &Type) -> Option<Type> {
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
