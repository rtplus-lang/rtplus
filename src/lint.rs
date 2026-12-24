//! Avisos sobre estado que cambia fuera de la función que lo creó, y sobre restas que se pierden.
//!
//! No conoce los tipos: mira de dónde sale cada lista dentro de su función. Lo que devuelve
//! una llamada se da por nuevo, así que no ve todos los casos.

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::Diagnostic;
use crate::span::Span;

/// Funciones del lenguaje que cambian la lista que reciben, y qué usar para no hacerlo.
const MUTATORS: &[(&str, &str)] = &[
    ("push", "crea otra con `list_add(lista, valor)`"),
    ("set_at", "crea otra con `list_set(lista, i, valor)`"),
    ("remove_at", "crea otra con `list_remove(lista, i)`"),
    ("pop", "crea otra con `list_slice(lista, 0, len(lista) - 1)`"),
    ("clear_list", "usa una lista vacía nueva, `[]`"),
];

/// De dónde sale el valor de una variable.
#[derive(Clone, Copy, PartialEq)]
enum Origin {
    /// Se creó en esta función.
    Own,
    /// También lo tiene otro: un parámetro, un campo, un elemento.
    Shared,
    /// Una global `mut`, que ya tiene su propio aviso.
    Global,
}

struct Local {
    origin: Origin,
    /// Dónde está el `let`, si no lleva `mut`.
    immutable: Option<Span>,
    /// Funciones anónimas que rodean a la declaración.
    depth: usize,
}

struct Lint<'a> {
    globals: HashSet<&'a str>,
    mutators: Vec<(&'static str, &'static str)>,
    scopes: Vec<HashMap<String, Local>>,
    depth: usize,
    out: Vec<Diagnostic>,
}

/// Avisos de un archivo. `defined` dice si el programa define ahí una función con ese nombre,
/// que entonces no es la del lenguaje.
pub fn check(prog: &Program, defined: impl Fn(&str) -> bool) -> Vec<Diagnostic> {
    let mut lint = Lint {
        globals: HashSet::new(),
        mutators: MUTATORS.iter().copied().filter(|(name, _)| !defined(name)).collect(),
        scopes: Vec::new(),
        depth: 0,
        out: Vec::new(),
    };
    for item in &prog.items {
        if let TopLevel::Global(g) = item {
            if g.mutable {
                lint.globals.insert(&g.name);
                lint.out.push(
                    Diagnostic::warning(format!("cualquier función puede cambiar la variable global '{}'", g.name), g.span)
                        .with_hint("guarda el estado en el modelo de `std/app`: mira `rtplus guide`"),
                );
            }
        }
    }
    for item in &prog.items {
        match item {
            TopLevel::Func(f) => lint.function(&f.params, |l| l.block(&f.body)),
            TopLevel::Test(t) => lint.function(&[], |l| l.block(&t.body)),
            _ => {}
        }
    }
    lint.out
}

impl Lint<'_> {
    fn function(&mut self, params: &[Param], body: impl FnOnce(&mut Self)) {
        self.scoped(|l| {
            for p in params {
                l.declare(&p.name, Origin::Shared, None);
            }
            body(l);
        });
    }

    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(HashMap::new());
        f(self);
        self.scopes.pop();
    }

    fn declare(&mut self, name: &str, origin: Origin, immutable: Option<Span>) {
        let depth = self.depth;
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), Local { origin, immutable, depth });
        }
    }

    fn lookup(&self, name: &str) -> Option<&Local> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    fn lookup_mut(&mut self, name: &str) -> Option<&mut Local> {
        self.scopes.iter_mut().rev().find_map(|s| s.get_mut(name))
    }

    /// Quién más puede tener el valor de `e`.
    fn origin(&self, e: &Expr) -> Origin {
        match &e.kind {
            ExprKind::Var(name) => match self.lookup(name) {
                Some(local) => local.origin,
                None if self.globals.contains(name.as_str()) => Origin::Global,
                None => Origin::Shared,
            },
            ExprKind::FieldAccess { target, .. } | ExprKind::Index { target, .. } | ExprKind::TupleIndex { target, .. } => {
                match self.origin(target) {
                    Origin::Global => Origin::Global,
                    _ => Origin::Shared,
                }
            }
            ExprKind::If { then_branch, else_branch, .. } => {
                let then = then_branch.tail.as_ref().map_or(Origin::Own, |t| self.origin(t));
                let other = else_branch.as_ref().map_or(Origin::Own, |e| self.origin(e));
                if then == Origin::Own { other } else { then }
            }
            ExprKind::Match { scrutinee, arms } => {
                let arm = |a: &MatchArm| match &a.body.kind {
                    // Un nombre del patrón: sale de lo que se compara.
                    ExprKind::Var(name) if self.lookup(name).is_none() => self.origin(scrutinee),
                    _ => self.origin(&a.body),
                };
                arms.iter().map(arm).find(|o| *o != Origin::Own).unwrap_or(Origin::Own)
            }
            ExprKind::Block(b) => b.tail.as_ref().map_or(Origin::Own, |t| self.origin(t)),
            _ => Origin::Own,
        }
    }

    fn block(&mut self, b: &Block) {
        self.lost_minus(b);
        self.scoped(|l| {
            for stmt in &b.stmts {
                l.stmt(stmt);
            }
            if let Some(tail) = &b.tail {
                l.expr(tail);
            }
        });
    }

    /// Una línea que empieza por `-` es otra expresión: no continúa la cuenta de la anterior.
    fn lost_minus(&mut self, b: &Block) {
        let mut before = None;
        let last = b.tail.as_deref().map(|e| (e, true));
        let lines = b.stmts.iter().map(|s| (Some(s), None)).chain(last.map(|l| (None, Some(l))));
        for (stmt, tail) in lines {
            let (e, is_tail) = match (stmt, tail) {
                (Some(Stmt::Expr(e)), _) => (e, false),
                (_, Some(tail)) => tail,
                _ => {
                    before = stmt;
                    continue;
                }
            };
            let lost = leading_minus(e).zip(before).is_some_and(|(spaced, prev)| match prev {
                // Un aviso por cuenta, aunque siga en más líneas.
                Stmt::Expr(p) if leading_minus(p).is_some() => false,
                _ if !is_tail => true,
                // Al final del bloque, `-x` suele ser el resultado.
                Stmt::Expr(p) => spaced || is_plain_value(p),
                Stmt::Let { .. } | Stmt::LetTuple { .. } | Stmt::Assign { .. } => spaced,
                Stmt::Return { .. } => true,
                _ => false,
            });
            if lost {
                self.out.push(
                    Diagnostic::warning("esta línea no continúa la resta: empieza otra expresión", e.span)
                        .with_hint("deja el `-` al final de la línea anterior"),
                );
            }
            before = stmt;
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, mutable, init, span, .. } => {
                self.expr(init);
                let origin = self.origin(init);
                self.declare(name, origin, (!mutable).then_some(*span));
            }
            Stmt::LetTuple { names, init, .. } => {
                self.expr(init);
                for name in names {
                    self.declare(name, Origin::Own, None);
                }
            }
            Stmt::Assign { name, value, .. } => {
                self.expr(value);
                let origin = self.origin(value);
                if let Some(local) = self.lookup_mut(name) {
                    if origin != Origin::Own {
                        local.origin = origin;
                    }
                }
            }
            Stmt::While { cond, body, .. } => {
                self.expr(cond);
                self.block(body);
            }
            Stmt::For { var, iter, body, .. } => {
                self.expr(iter);
                self.scoped(|l| {
                    l.declare(var, Origin::Shared, None);
                    l.block(body);
                });
            }
            Stmt::Return { value: Some(e), .. } | Stmt::Expr(e) => self.expr(e),
            Stmt::Return { value: None, .. } | Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }

    fn pattern(&mut self, p: &Pattern) {
        if let Some(name) = p.as_loose_name() {
            self.declare(name, Origin::Shared, None);
            return;
        }
        match p {
            Pattern::Bind(name) => self.declare(name, Origin::Shared, None),
            Pattern::Enum { subpats, .. } | Pattern::Or(subpats) => subpats.iter().for_each(|s| self.pattern(s)),
            Pattern::Wildcard | Pattern::Int(_) | Pattern::Bool(_) | Pattern::Str(_) => {}
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Int(..) | ExprKind::Float(..) | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Var(_) | ExprKind::Placeholder => {}
            ExprKind::StrInterp(es) | ExprKind::TupleLit(es) | ExprKind::ListLit(es) | ExprKind::EnumLit { args: es, .. } => {
                es.iter().for_each(|e| self.expr(e));
            }
            ExprKind::Unary(_, e) | ExprKind::Cast(e, _) | ExprKind::Panic { msg: e } => self.expr(e),
            ExprKind::FieldAccess { target, .. } | ExprKind::TupleIndex { target, .. } => self.expr(target),
            ExprKind::Binary(_, a, b) | ExprKind::Index { target: a, index: b } | ExprKind::Assert { cond: a, msg: b } => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Call { callee, args, .. } => {
                self.expr(callee);
                args.iter().for_each(|a| self.expr(a));
                if let (ExprKind::Var(name), Some(list)) = (&callee.kind, args.first()) {
                    let mutator = self.mutators.iter().copied().find(|(m, _)| m == name);
                    if let Some((name, instead)) = mutator.filter(|_| self.lookup(name).is_none()) {
                        self.mutation(name, instead, list, e.span);
                    }
                }
            }
            ExprKind::StructLit { spread, fields, .. } => {
                if let Some(s) = spread {
                    self.expr(s);
                }
                fields.iter().for_each(|(_, e)| self.expr(e));
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                for arm in arms {
                    self.scoped(|l| {
                        l.pattern(&arm.pattern);
                        if let Some(guard) = &arm.guard {
                            l.expr(guard);
                        }
                        l.expr(&arm.body);
                    });
                }
            }
            ExprKind::Lambda { params, body, .. } => {
                self.depth += 1;
                self.function(params, |l| l.expr(body));
                self.depth -= 1;
            }
            ExprKind::If { cond, then_branch, else_branch } => {
                self.expr(cond);
                self.block(then_branch);
                if let Some(e) = else_branch {
                    self.expr(e);
                }
            }
            ExprKind::Block(b) => self.block(b),
        }
    }

    /// Una llamada que cambia `list`.
    fn mutation(&mut self, mutator: &str, instead: &str, list: &Expr, span: Span) {
        // Lo que devuelve una función se da por nuevo; con `ref_get` compartir es la intención.
        if self.origin(list) == Origin::Global || matches!(list.kind, ExprKind::Call { .. }) {
            return;
        }
        let depth = self.depth;
        if let ExprKind::Var(name) = &list.kind {
            if let Some(local) = self.lookup_mut(name).filter(|l| l.origin == Origin::Own && l.depth == depth) {
                // Un aviso por variable: el arreglo está en su declaración.
                if let Some(at) = local.immutable.take() {
                    let word = Span { end: at.start + "let".len(), ..at };
                    let text = format!("'{}' cambia la lista '{}', que no está declarada con 'mut'", mutator, name);
                    let hint = format!("escribe `let mut {}`; `rtplus migrate --write` lo hace por ti", name);
                    self.out.push(Diagnostic::warning(text, word).with_hint(hint).with_insert(word.end, " mut"));
                }
                return;
            }
        }
        let hint = format!("{}, de `std/list`; para compartir algo que cambia está `std/ref`", instead);
        let hint = if mutator == "clear_list" { hint.replace(", de `std/list`", "") } else { hint };
        self.out.push(
            Diagnostic::warning(format!("'{}' cambia una lista que no se creó en esta función", mutator), span)
                .with_hint(hint),
        );
    }
}

/// Si `e` empieza por `-`, dice si hay un espacio detrás, como en una resta.
fn leading_minus(e: &Expr) -> Option<bool> {
    match &e.kind {
        ExprKind::Unary(UnaryOp::Neg, x) => Some(x.span.start > e.span.start + 1),
        ExprKind::Binary(_, a, _) | ExprKind::Cast(a, _) => leading_minus(a).filter(|_| a.span.start == e.span.start),
        _ => None,
    }
}

/// Calcularlo sin usarlo no sirve de nada.
fn is_plain_value(e: &Expr) -> bool {
    matches!(
        e.kind,
        ExprKind::Int(..)
            | ExprKind::Float(..)
            | ExprKind::Var(_)
            | ExprKind::Unary(..)
            | ExprKind::Binary(..)
            | ExprKind::Cast(..)
            | ExprKind::FieldAccess { .. }
            | ExprKind::TupleIndex { .. }
            | ExprKind::Index { .. }
    )
}
