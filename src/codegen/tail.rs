//! Análisis de posición de cola, compartido por `wasm_binary` y `wasm_gc`.
//!
//! Una llamada está en posición de cola cuando su resultado es, sin más trabajo,
//! el resultado de la función. Esas llamadas se emiten como `return_call` (0x12)
//! o `return_call_indirect` (0x13) y no consumen pila.

use std::collections::HashSet;

use crate::ast::BinaryOp;
use crate::sema::{TypedBlock, TypedExpr, TypedExprKind, TypedFunc, TypedStmt, Type};

/// Llamadas en posición de cola de una función, identificadas por su dirección
/// dentro del `TypedModule` (estable mientras el módulo esté prestado).
pub struct TailCalls(HashSet<*const TypedExpr>);

impl TailCalls {
    pub fn analyze(f: &TypedFunc, enabled: bool) -> Self {
        let mut a = Analysis {
            ret: &f.ret,
            found: HashSet::new(),
        };
        if enabled {
            a.block(&f.body, true);
        }
        TailCalls(a.found)
    }

    pub fn contains(&self, expr: &TypedExpr) -> bool {
        self.0.contains(&(expr as *const TypedExpr))
    }
}

struct Analysis<'a> {
    ret: &'a Type,
    found: HashSet<*const TypedExpr>,
}

impl Analysis<'_> {
    fn block(&mut self, blk: &TypedBlock, tail: bool) {
        for (i, stmt) in blk.stmts.iter().enumerate() {
            match stmt {
                TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                    self.expr(value, false)
                }
                TypedStmt::While { cond, body, .. } => {
                    self.expr(cond, false);
                    self.block(body, false);
                }
                // `return f(...)` es de cola esté donde esté.
                TypedStmt::Return(Some(e), _) => self.expr(e, true),
                TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
                TypedStmt::Expr(e) => {
                    // En funciones `void`, la última sentencia también es de cola.
                    let last = i + 1 == blk.stmts.len() && blk.tail.is_none();
                    self.expr(e, tail && last && *self.ret == Type::Void);
                }
            }
        }
        if let Some(e) = &blk.tail {
            self.expr(e, tail);
        }
    }

    fn expr(&mut self, expr: &TypedExpr, tail: bool) {
        match &expr.kind {
            TypedExprKind::Call { args, .. } => {
                if tail && expr.ty == *self.ret {
                    self.found.insert(expr as *const TypedExpr);
                }
                for a in args {
                    self.expr(a, false);
                }
            }
            TypedExprKind::CallIndirect {
                callee,
                args,
                ret_ty,
                ..
            } => {
                if tail && ret_ty == self.ret {
                    self.found.insert(expr as *const TypedExpr);
                }
                self.expr(callee, false);
                for a in args {
                    self.expr(a, false);
                }
            }
            TypedExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.expr(cond, false);
                self.block(then_branch, tail);
                if let Some(e) = else_branch {
                    self.expr(e, tail);
                }
            }
            TypedExprKind::Block(blk) => self.block(blk, tail),
            TypedExprKind::Match {
                scrutinee, arms, ..
            } => {
                self.expr(scrutinee, false);
                for arm in arms {
                    self.expr(&arm.body, tail);
                }
            }
            // El lado derecho de `and` / `or` es el último valor que se evalúa.
            TypedExprKind::Binary { op, lhs, rhs, .. } => {
                self.expr(lhs, false);
                self.expr(rhs, tail && matches!(op, BinaryOp::And | BinaryOp::Or));
            }
            TypedExprKind::StrConcat { lhs, rhs } | TypedExprKind::StrEq { lhs, rhs, .. } => {
                self.expr(lhs, false);
                self.expr(rhs, false);
            }
            TypedExprKind::Unary { expr: inner, .. } | TypedExprKind::Cast { expr: inner, .. } => {
                self.expr(inner, false)
            }
            TypedExprKind::FieldGet { target, .. } => self.expr(target, false),
            TypedExprKind::ListGet { target, index, .. } => {
                self.expr(target, false);
                self.expr(index, false);
            }
            TypedExprKind::IntrinsicCall { args, .. }
            | TypedExprKind::ListNew { elems: args, .. } => {
                for a in args {
                    self.expr(a, false);
                }
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew {
                captures: fields, ..
            } => {
                for (_, _, e) in fields {
                    self.expr(e, false);
                }
            }
            TypedExprKind::Assert { cond, .. } => self.expr(cond, false),
            TypedExprKind::I32Const(_)
            | TypedExprKind::I64Const(_)
            | TypedExprKind::F32Const(_)
            | TypedExprKind::F64Const(_)
            | TypedExprKind::StrPtr(_)
            | TypedExprKind::LocalGet(_)
            | TypedExprKind::GlobalGet(_)
            | TypedExprKind::Panic { .. } => {}
        }
    }
}
