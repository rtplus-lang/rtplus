//! Avisos sobre datos que cambian fuera de la función que los creó, y sobre valores y código que
//! se pierden.
//!
//! No conoce los tipos: mira de dónde sale cada lista dentro de su función, y qué hace cada función
//! con las que recibe: devolverlas, meterlas en su resultado o guardarlas fuera. De una función que
//! llega en una variable solo sabe el tipo escrito, así que no ve todos los casos.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Fix};
use crate::hints::{self, Change};
use crate::sema::{self, Intrinsic};
use crate::span::Span;

/// Función que cambia lo que recibe.
#[derive(Clone, Copy)]
struct Mutator {
    name: &'static str,
    /// Qué usar para no cambiarlo, en español y en inglés.
    instead: &'static str,
    instead_en: &'static str,
    /// `una lista`, `un diccionario`.
    what: (&'static str, &'static str),
    /// Módulo de `std` donde está; vacío si es del lenguaje.
    module: &'static str,
}

const fn on_list(name: &'static str, instead: &'static str, instead_en: &'static str) -> Mutator {
    Mutator { name, instead, instead_en, what: ("una", "lista"), module: "" }
}

const fn on_map(name: &'static str, instead: &'static str, instead_en: &'static str) -> Mutator {
    Mutator { name, instead, instead_en, what: ("un", "diccionario"), module: "std/map" }
}

const MUTATORS: &[Mutator] = &[
    on_list("push", "crea otra con `list_add(lista, valor)`, de `std/list`", "create another with `list_add(list, value)`, from `std/list`"),
    on_list("set_at", "crea otra con `list_set(lista, i, valor)`, de `std/list`", "create another with `list_set(list, i, value)`, from `std/list`"),
    on_list("remove_at", "crea otra con `list_remove(lista, i)`, de `std/list`", "create another with `list_remove(list, i)`, from `std/list`"),
    on_list("pop", "crea otra con `list_slice(lista, 0, len(lista) - 1)`, de `std/list`", "create another with `list_slice(list, 0, len(list) - 1)`, from `std/list`"),
    on_list("clear_list", "usa una lista vacía nueva, `[]`", "use a new empty list, `[]`"),
    on_map("map_set", "crea otro con `map_with(diccionario, clave, valor)`", "create another with `map_with(map, key, value)`"),
    on_map("map_remove", "crea otro con `map_without(diccionario, clave)`", "create another with `map_without(map, key)`"),
];

/// Módulos de `std` cuyas funciones solo calculan: si no se usa lo que devuelven, no hacen nada.
const PURE_MODULES: &[&str] =
    &["std/list", "std/text", "std/math", "std/map", "std/json", "std/decimal", "std/format", "std/date"];

/// Llaman a una función del programa con cada elemento, y esa sí puede hacer algo.
const CALLS_BACK: &[&str] = &["list_map", "list_fold"];

/// Un archivo del programa: el suyo o uno de `std`.
pub struct Source<'a> {
    pub label: &'a str,
    pub prog: &'a Program,
    /// En qué archivo está cada función que se puede llamar sin alias.
    pub visible: HashMap<&'a str, usize>,
    /// Archivo de cada alias.
    pub aliases: HashMap<&'a str, usize>,
}

/// Lo que devuelve una función.
#[derive(Clone, Default, PartialEq)]
struct Returned {
    /// Algo que también tiene otro, como un campo de un parámetro.
    shared: bool,
    /// Posición de los parámetros que devuelve tal cual.
    params: BTreeSet<usize>,
    /// Posición de los que van dentro de lo que devuelve.
    inside: BTreeSet<usize>,
    /// Posición de los que guarda en algo que sigue ahí al terminar.
    kept: BTreeSet<usize>,
    /// Como `inside` y `kept`, pero por una función desconocida: puede que sí o puede que no.
    maybe_inside: BTreeSet<usize>,
    maybe_kept: BTreeSet<usize>,
}

/// Por qué el valor de una variable lleva dentro la lista de otra.
#[derive(Clone, Copy, PartialEq)]
enum Via {
    /// La lleva dentro.
    Data,
    /// Es una función anónima que la usa.
    Closure,
    /// Lo devolvió una función desconocida que recibió la lista.
    Unknown,
}

/// Una variable que lleva una función.
#[derive(Clone)]
enum Func {
    /// Se sabe qué hace con lo que recibe.
    Known(Returned),
    /// Llegó de fuera: solo se sabe qué da.
    Unknown(Reply),
}

/// Lo que da una función desconocida.
#[derive(Clone, Copy, PartialEq)]
enum Reply {
    /// Nada: si recibe una lista, será para guardarla o enseñarla.
    Nothing,
    /// Algo que puede llevar una lista dentro.
    Data,
    /// Un número, un texto o un tipo que no se conoce: no se avisa.
    Other,
}

/// Dónde se guardó también el valor de una variable.
#[derive(Clone, Copy)]
struct Spot {
    line: u32,
    /// Lo recibió una función desconocida, que puede haberlo guardado.
    maybe: bool,
}

/// El valor de `holder` lleva dentro la lista de otra variable, `list`.
#[derive(Clone, Copy)]
struct Link {
    list: usize,
    holder: usize,
    line: u32,
    via: Via,
    /// Deja de valer si una de las dos variables cambia de valor.
    live: bool,
}

/// Un cambio en una lista que otra variable lleva dentro: es un aviso si esa variable se usa después.
struct Pending {
    /// Crece con cada uno.
    id: usize,
    link: Link,
    warning: Diagnostic,
}

/// Lo que anotó una rama y sigue valiendo después.
#[derive(Default)]
struct Kept {
    stored: Vec<(usize, Spot)>,
    links: Vec<Link>,
    pending: Vec<Pending>,
}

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
    /// Posición en `Lint::stored`.
    id: usize,
    origin: Origin,
    /// Dónde está el `let`, si no lleva `mut`.
    immutable: Option<Span>,
    /// Dónde está el `let mut`, si lleva `mut` y no empieza por `_`.
    mut_decl: Option<(String, Span)>,
    /// Si se reasignó o mutó en algún punto.
    mutated: bool,
    /// Funciones anónimas que rodean a la declaración.
    depth: usize,
    /// Posición, si es un parámetro que aún vale lo que recibió.
    param: Option<usize>,
    func: Option<Func>,
}

struct Lint<'a> {
    sources: &'a [Source<'a>],
    file: usize,
    returned: &'a [HashMap<&'a str, Returned>],
    globals: HashSet<&'a str>,
    scopes: Vec<HashMap<String, Local>>,
    depth: usize,
    loops: usize,
    /// Funciones anónimas que se miran aparte, una dentro de otra.
    nested: usize,
    /// Tipos genéricos de la función que se está mirando.
    generics: &'a [String],
    /// Por variable, dónde se guardó también su valor.
    stored: Vec<Option<Spot>>,
    /// Valores anteriores de `stored`, para deshacer lo que hizo una rama.
    undo: Vec<(usize, Option<Spot>)>,
    links: Vec<Link>,
    pending: Vec<Pending>,
    /// `id` del último de `pending`.
    pending_ids: usize,
    /// Trozos de una resta partida, que ya tiene su aviso.
    split: Vec<Span>,
    /// Variables de las que ya se avisó que están en dos sitios.
    reported: HashSet<usize>,
    reported_spans: HashSet<(u32, usize)>,
    /// Lo que devuelve la función que se está mirando.
    result: Returned,
    out: Vec<Diagnostic>,
}

/// Función a la que se llama.
enum Called<'a> {
    /// Una del lenguaje, o una variable.
    Other(&'a str),
    /// El archivo donde está y su nombre en él.
    Known(usize, &'a str),
}

/// Avisos de los archivos del programa, sin los de `std`.
pub fn check(sources: &[Source]) -> Vec<Diagnostic> {
    let mut returned: Vec<HashMap<&str, Returned>> = vec![HashMap::new(); sources.len()];
    // Una función puede devolver lo que devuelve otra: se repite hasta que no cambia nada.
    loop {
        let mut next = vec![HashMap::new(); sources.len()];
        for (file, source) in sources.iter().enumerate() {
            for item in &source.prog.items {
                if let TopLevel::Func(f) = item {
                    let mut lint = Lint::new(sources, file, &returned);
                    lint.generics = &f.type_params;
                    lint.function(&f.params, |l| l.body(&f.body, false));
                    if lint.result != Returned::default() {
                        next[file].insert(f.name.as_str(), lint.result);
                    }
                }
            }
        }
        if next == returned {
            break;
        }
        returned = next;
    }
    let own = sources.iter().enumerate().filter(|(_, s)| !s.label.starts_with("std/"));
    own.flat_map(|(file, _)| check_file(sources, file, &returned)).collect()
}

fn check_file(sources: &[Source], file: usize, returned: &[HashMap<&str, Returned>]) -> Vec<Diagnostic> {
    let mut lint = Lint::new(sources, file, returned);
    let items = &sources[file].prog.items;
    for item in items {
        if let TopLevel::Global(g) = item
            && g.mutable {
                lint.out.push(
                    Diagnostic::warning(crate::trf!("cualquier función puede cambiar la variable global '{}'", "any function can change global variable '{}'", g.name), g.span)
                        .with_hint(crate::i18n::tr("guarda el estado en el modelo de `std/app`: mira `rtplus guide`", "keep the state in the `std/app` model: see `rtplus guide`")),
                );
            }
    }
    for item in items {
        match item {
            TopLevel::Func(f) => {
                lint.generics = &f.type_params;
                lint.function(&f.params, |l| l.body(&f.body, f.ret == TypeName::Void));
            }
            TopLevel::Test(t) => {
                lint.generics = &[];
                lint.function(&[], |l| l.body(&t.body, true));
            }
            _ => {}
        }
    }
    lint.out
}

impl<'a> Lint<'a> {
    fn new(sources: &'a [Source<'a>], file: usize, returned: &'a [HashMap<&'a str, Returned>]) -> Self {
        let globals = sources[file].prog.items.iter().filter_map(|item| match item {
            TopLevel::Global(g) if g.mutable => Some(g.name.as_str()),
            _ => None,
        });
        Lint {
            sources,
            file,
            returned,
            globals: globals.collect(),
            scopes: Vec::new(),
            depth: 0,
            loops: 0,
            nested: 0,
            generics: &[],
            stored: Vec::new(),
            undo: Vec::new(),
            links: Vec::new(),
            pending: Vec::new(),
            pending_ids: 0,
            split: Vec::new(),
            reported: HashSet::new(),
            reported_spans: HashSet::new(),
            result: Returned::default(),
            out: Vec::new(),
        }
    }

    /// El cuerpo de una función. `void` si no usa el valor de su última línea.
    fn body(&mut self, b: &Block, void: bool) {
        self.scoped(|l| {
            l.statements(b);
            if let Some(tail) = &b.tail {
                l.expr(tail);
                l.returns(tail);
            }
        });
        if let Some(tail) = b.tail.as_ref().filter(|_| void) {
            self.discard(tail);
        }
    }

    fn function(&mut self, params: &[Param], body: impl FnOnce(&mut Self)) {
        self.scoped(|l| {
            for (i, p) in params.iter().enumerate() {
                l.declare(&p.name, Origin::Shared, None);
                let func = l.typed_func(&p.ty);
                if let Some(local) = l.lookup_mut(&p.name) {
                    local.param = Some(i);
                    local.func = func;
                }
            }
            body(l);
        });
    }

    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(HashMap::new());
        f(self);
        if let Some(popped) = self.scopes.pop() {
            for (_, local) in popped {
                self.check_unused_mut(local);
            }
        }
    }

    fn check_unused_mut(&mut self, local: Local) {
        let Some((name, span)) = local.mut_decl else { return };
        if local.mutated
            || self.stored[local.id].is_some()
            || !self.reported_spans.insert((span.file_id, span.start))
        {
            return;
        }
        let text = crate::trf!("la variable '{}' se declaró con 'mut', pero nunca cambia", "variable '{}' was declared with 'mut', but it never changes", name);
        let hint = crate::trf!("escribe `let {}` sin 'mut'; `rtplus migrate --write` lo hace por ti", "write `let {}` without 'mut'; `rtplus migrate --write` does it for you", name);
        let mut diag = Diagnostic::warning(text, span).with_hint(hint);
        if span.end >= span.start + 7 {
            diag = diag.with_fix(Fix {
                title: crate::i18n::tr("Quitar `mut`", "Remove `mut`").to_string(),
                pending: crate::i18n::tr("sobra 'mut'", "'mut' is not needed").to_string(),
                done: crate::i18n::tr("quitado 'mut'", "'mut' removed").to_string(),
                edits: vec![(span.start + 3, span.start + 7, String::new())],
                import: None,
            });
        }
        self.out.push(diag);
    }

    fn declare(&mut self, name: &str, origin: Origin, immutable: Option<Span>) {
        let (id, depth) = (self.stored.len(), self.depth);
        self.stored.push(None);
        if let Some(scope) = self.scopes.last_mut()
            && let Some(prev) = scope.insert(
                name.to_string(),
                Local {
                    id,
                    origin,
                    immutable,
                    mut_decl: None,
                    mutated: false,
                    depth,
                    param: None,
                    func: None,
                },
            ) {
                self.check_unused_mut(prev);
            }
    }

    fn lookup(&self, name: &str) -> Option<&Local> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }

    fn lookup_mut(&mut self, name: &str) -> Option<&mut Local> {
        self.scopes.iter_mut().rev().find_map(|s| s.get_mut(name))
    }

    fn called<'e>(&self, callee: &'e Expr) -> Called<'e> {
        let source = &self.sources[self.file];
        let (alias, name) = match &callee.kind {
            ExprKind::Var(name) => (None, name.as_str()),
            ExprKind::FieldAccess { target, field } => match &target.kind {
                ExprKind::Var(alias) => (Some(alias.as_str()), field.as_str()),
                _ => return Called::Other(""),
            },
            _ => return Called::Other(""),
        };
        if self.lookup(alias.unwrap_or(name)).is_some() {
            return Called::Other("");
        }
        let file = match alias {
            Some(alias) => source.aliases.get(alias),
            None => source.visible.get(name),
        };
        match file {
            Some(file) => Called::Known(*file, name),
            None if alias.is_some() => Called::Other(""),
            None => Called::Other(name),
        }
    }

    /// Lo que devuelve la función a la que se llama, si es del programa o de `std`.
    fn returned_by(&self, callee: &Expr) -> Option<&Returned> {
        match self.called(callee) {
            // Con una caja, compartir es la intención.
            Called::Known(file, "ref_get") if self.sources[file].label == "std/ref" => None,
            Called::Known(file, name) => self.returned[file].get(name),
            Called::Other(_) => match self.local_func(callee) {
                Some(Func::Known(r)) => Some(r),
                _ => None,
            },
        }
    }

    /// La función que lleva la variable `callee`, si es una.
    fn local_func(&self, callee: &Expr) -> Option<&Func> {
        match &callee.kind {
            ExprKind::Var(name) => self.lookup(name)?.func.as_ref(),
            _ => None,
        }
    }

    /// Lo que da `callee`, si es una función desconocida.
    fn unknown_reply(&self, callee: &Expr) -> Option<Reply> {
        match self.local_func(callee) {
            Some(Func::Unknown(reply)) => Some(*reply),
            _ => None,
        }
    }

    fn typed_func(&self, ty: &TypeName) -> Option<Func> {
        match ty {
            TypeName::Fn { ret, .. } => Some(Func::Unknown(self.reply(ret))),
            _ => None,
        }
    }

    fn reply(&self, ret: &TypeName) -> Reply {
        let any = |tys: &[&TypeName]| {
            if tys.iter().any(|t| self.reply(t) == Reply::Data) { Reply::Data } else { Reply::Other }
        };
        match ret {
            TypeName::Void => Reply::Nothing,
            TypeName::Named(name) if self.generics.contains(name) => Reply::Other,
            TypeName::Named(_) | TypeName::Generic(..) | TypeName::List(_) | TypeName::Fn { .. } => Reply::Data,
            TypeName::Option(t) => any(&[t]),
            TypeName::Result(a, b) => any(&[a, b]),
            TypeName::Tuple(ts) => any(&ts.iter().collect::<Vec<_>>()),
            _ => Reply::Other,
        }
    }

    /// La función que da `e`, para la variable que la va a llevar.
    fn func_of(&self, e: &Expr) -> Option<Func> {
        match &e.kind {
            ExprKind::Lambda { params, body, .. } if self.nested < 3 => {
                let mut inner = Lint::new(self.sources, self.file, self.returned);
                inner.nested = self.nested + 1;
                inner.generics = self.generics;
                inner.function(params, |l| {
                    l.expr(body);
                    l.returns(body);
                });
                Some(Func::Known(inner.result))
            }
            ExprKind::Var(name) if self.lookup(name).is_some() => self.local_func(e).cloned(),
            ExprKind::Var(_) | ExprKind::FieldAccess { .. } => match self.called(e) {
                Called::Known(file, name) => Some(Func::Known(self.returned[file].get(name).cloned().unwrap_or_default())),
                Called::Other(_) => None,
            },
            ExprKind::Call { callee, .. } => match self.called(callee) {
                Called::Known(file, name) => self.sources[file].prog.items.iter().find_map(|item| match item {
                    TopLevel::Func(f) if f.name == name => self.typed_func(&f.ret),
                    _ => None,
                }),
                Called::Other(_) => None,
            },
            _ => None,
        }
    }

    /// Variables cuyo valor puede ser el de `e`.
    fn names<'e>(&self, e: &'e Expr, out: &mut Vec<&'e str>) {
        match &e.kind {
            ExprKind::Var(name) => out.push(name),
            ExprKind::Block(b) => b.tail.iter().for_each(|t| self.names(t, out)),
            ExprKind::If { then_branch, else_branch, .. } => {
                then_branch.tail.iter().chain(else_branch).for_each(|e| self.names(e, out));
            }
            ExprKind::Match { arms, .. } => arms.iter().for_each(|a| self.names(&a.body, out)),
            ExprKind::Call { callee, args, .. } => {
                if let Some(r) = self.returned_by(callee) {
                    r.params.iter().filter_map(|&i| args.get(i)).for_each(|a| self.names(a, out));
                }
            }
            _ => {}
        }
    }

    /// Variables que son el valor de `e` o van dentro de él, y cómo.
    fn holds(&self, e: &Expr, out: &mut Vec<(usize, Via)>) {
        let mut same = Vec::new();
        self.names(e, &mut same);
        out.extend(same.iter().filter_map(|n| Some((self.lookup(n)?.id, Via::Data))));
        self.inside(e, out);
    }

    /// Variables que van dentro del valor de `e`.
    fn inside(&self, e: &Expr, out: &mut Vec<(usize, Via)>) {
        match &e.kind {
            ExprKind::Var(name) => self.inside_local(name, out),
            ExprKind::TupleLit(es) | ExprKind::ListLit(es) | ExprKind::EnumLit { args: es, .. } => {
                es.iter().for_each(|e| self.holds(e, out));
            }
            ExprKind::StructLit { spread, fields, .. } => {
                spread.iter().for_each(|s| self.inside(s, out));
                fields.iter().for_each(|(_, e)| self.holds(e, out));
            }
            ExprKind::Block(b) => b.tail.iter().for_each(|t| self.inside(t, out)),
            ExprKind::If { then_branch, else_branch, .. } => {
                then_branch.tail.iter().chain(else_branch).for_each(|e| self.inside(e, out));
            }
            ExprKind::Match { arms, .. } => arms.iter().for_each(|a| self.inside(&a.body, out)),
            ExprKind::Call { callee, args, .. } => {
                if let Some(r) = self.returned_by(callee) {
                    r.params.iter().filter_map(|&i| args.get(i)).for_each(|a| self.inside(a, out));
                    r.inside.iter().filter_map(|&i| args.get(i)).for_each(|a| self.holds(a, out));
                    r.maybe_inside.iter().filter_map(|&i| args.get(i)).for_each(|a| self.maybe_holds(a, out));
                } else if self.unknown_reply(callee) == Some(Reply::Data) {
                    args.iter().for_each(|a| self.maybe_holds(a, out));
                }
            }
            ExprKind::Lambda { params, body, .. } => {
                let mut used = Vec::new();
                sema::collect_free_vars(body, &params.iter().map(|p| p.name.clone()).collect(), &mut used);
                for name in &used {
                    if let Some(local) = self.lookup(name) {
                        out.push((local.id, Via::Closure));
                        self.inside_local(name, out);
                    }
                }
            }
            _ => {}
        }
    }

    /// Como `holds`, cuando `e` se dio a una función desconocida.
    fn maybe_holds(&self, e: &Expr, out: &mut Vec<(usize, Via)>) {
        let mut ids = Vec::new();
        self.holds(e, &mut ids);
        out.extend(ids.into_iter().map(|(id, _)| (id, Via::Unknown)));
    }

    fn inside_local(&self, name: &str, out: &mut Vec<(usize, Via)>) {
        if let Some(id) = self.lookup(name).map(|l| l.id) {
            out.extend(self.links.iter().filter(|l| l.live && l.holder == id).map(|l| (l.list, l.via)));
        }
    }

    /// Anota que la variable `holder` lleva dentro esas listas desde `line`.
    fn link(&mut self, holder: &str, lists: &[(usize, Via)], line: u32) {
        let Some(holder) = self.lookup(holder).map(|l| l.id) else { return };
        for &(list, via) in lists {
            let known = self.links.iter().any(|l| l.live && l.list == list && l.holder == holder);
            if list != holder && !known {
                self.links.push(Link { list, holder, line, via, live: true });
            }
        }
    }

    /// La variable `id` tiene otro valor: lo anotado sobre el anterior ya no cuenta.
    fn unlink(&mut self, id: usize) {
        self.links.iter_mut().filter(|l| l.list == id || l.holder == id).for_each(|l| l.live = false);
        self.pending.retain(|p| p.link.holder != id);
    }

    /// Se usa la variable `name`: salen los avisos que dependían de eso.
    fn used(&mut self, name: &str) {
        let Some(id) = self.lookup(name).map(|l| l.id) else { return };
        while let Some(at) = self.pending.iter().position(|p| p.link.holder == id) {
            let Pending { link, warning, .. } = self.pending.remove(at);
            if self.reported.insert(link.list) {
                self.out.push(warning);
            }
        }
    }

    /// Anota que el valor de `e` queda guardado también en otro sitio.
    fn store(&mut self, e: &Expr) {
        let mut ids = Vec::new();
        self.holds(e, &mut ids);
        for (id, via) in ids {
            self.set_stored(id, Some(Spot { line: e.span.line, maybe: via == Via::Unknown }));
        }
    }

    /// Anota que `e` se dio a una función desconocida, que puede haberlo guardado.
    fn offer(&mut self, e: &Expr) {
        let mut ids = Vec::new();
        self.holds(e, &mut ids);
        self.result.maybe_kept.extend(self.params_in(&ids, |_| true));
        for (id, _) in ids {
            self.set_stored(id, Some(Spot { line: e.span.line, maybe: true }));
        }
    }

    /// Anota que el valor de `e` sigue guardado cuando la función termina.
    fn keep(&mut self, e: &Expr) {
        let mut ids = Vec::new();
        self.holds(e, &mut ids);
        self.result.kept.extend(self.params_in(&ids, |via| via != Via::Unknown));
        self.result.maybe_kept.extend(self.params_in(&ids, |via| via == Via::Unknown));
    }

    /// Posición de las variables de `ids` que son parámetros de la función.
    fn params_in(&self, ids: &[(usize, Via)], keep: impl Fn(Via) -> bool) -> Vec<usize> {
        let locals = self.scopes.iter().flat_map(|s| s.values());
        locals.filter(|l| l.depth == 0 && ids.iter().any(|&(id, via)| id == l.id && keep(via))).filter_map(|l| l.param).collect()
    }

    /// Anota que esas variables tienen el mismo valor que otra.
    fn store_same(&mut self, names: &[&str], line: u32) {
        for name in names {
            if let Some(id) = self.lookup(name).map(|l| l.id) {
                self.set_stored(id, Some(Spot { line, maybe: false }));
            }
        }
    }

    fn set_stored(&mut self, id: usize, spot: Option<Spot>) {
        self.undo.push((id, self.stored[id]));
        self.stored[id] = spot;
    }

    /// Mira una rama y deshace lo que anotó. Devuelve lo que sigue guardado si el programa
    /// continúa después de ella.
    fn branch(&mut self, ends: bool, f: impl FnOnce(&mut Self)) -> Kept {
        let start = self.undo.len();
        let (links, last) = (self.links.len(), self.pending_ids);
        f(self);
        let changed = self.undo[start..].iter().filter_map(|&(id, _)| Some((id, self.stored[id]?)));
        let mut kept = Kept::default();
        if !ends {
            kept.stored = changed.collect();
        }
        let links = self.links.split_off(links);
        let (pending, before) = std::mem::take(&mut self.pending).into_iter().partition(|p| p.id > last);
        self.pending = before;
        if !ends {
            kept.links = links;
            kept.pending = pending;
        }
        while self.undo.len() > start {
            if let Some((id, spot)) = self.undo.pop() {
                self.stored[id] = spot;
            }
        }
        kept
    }

    fn join(&mut self, branches: Vec<Kept>) {
        for kept in branches {
            for (id, spot) in kept.stored {
                self.set_stored(id, Some(spot));
            }
            self.links.extend(kept.links);
            self.pending.extend(kept.pending);
        }
    }

    /// Anota que la función devuelve `e`.
    fn returns(&mut self, e: &Expr) {
        if self.depth > 0 {
            return;
        }
        let mut names = Vec::new();
        self.names(e, &mut names);
        for name in names {
            match self.lookup(name).and_then(|l| l.param) {
                Some(i) => {
                    self.result.params.insert(i);
                }
                None if self.lookup(name).is_some_and(|l| l.origin == Origin::Shared) => self.result.shared = true,
                None => {}
            }
        }
        let mut ids = Vec::new();
        self.inside(e, &mut ids);
        self.result.inside.extend(self.params_in(&ids, |via| via != Via::Unknown));
        self.result.maybe_inside.extend(self.params_in(&ids, |via| via == Via::Unknown));
        // Un campo o un elemento, en cualquiera de las ramas.
        self.result.shared |= self.takes_part(e);
    }

    /// ¿Puede ser `e` una parte de un valor que tiene otro?
    fn takes_part(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::FieldAccess { .. } | ExprKind::Index { .. } | ExprKind::TupleIndex { .. } => {
                let own = |name| self.lookup(name).is_some_and(|l| l.origin == Origin::Own);
                self.origin(e) == Origin::Shared && !root(e).is_some_and(own)
            }
            ExprKind::Block(b) => b.tail.as_ref().is_some_and(|t| self.takes_part(t)),
            ExprKind::If { then_branch, else_branch, .. } => {
                then_branch.tail.iter().chain(else_branch).any(|e| self.takes_part(e))
            }
            ExprKind::Match { scrutinee, arms } => arms.iter().any(|a| match &a.body.kind {
                // Un nombre del patrón: sale de lo que se compara.
                ExprKind::Var(name) if self.lookup(name).is_none() => self.origin(scrutinee) == Origin::Shared,
                _ => self.takes_part(&a.body),
            }),
            ExprKind::Call { callee, args, .. } => self
                .returned_by(callee)
                .is_some_and(|r| r.shared || r.params.iter().filter_map(|&i| args.get(i)).any(|a| self.takes_part(a))),
            _ => false,
        }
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
            ExprKind::Call { callee, args, .. } => match self.returned_by(callee) {
                Some(r) if r.shared => Origin::Shared,
                Some(r) => {
                    let given = r.params.iter().filter_map(|&i| args.get(i)).map(|a| self.origin(a));
                    given.into_iter().find(|o| *o != Origin::Own).unwrap_or(Origin::Own)
                }
                None => Origin::Own,
            },
            _ => Origin::Own,
        }
    }

    fn block(&mut self, b: &Block) {
        self.scoped(|l| {
            l.statements(b);
            if let Some(tail) = &b.tail {
                l.expr(tail);
            }
        });
    }

    fn statements(&mut self, b: &Block) {
        self.lost_minus(b);
        self.unreachable(b);
        for stmt in &b.stmts {
            self.stmt(stmt);
        }
    }

    /// Lo que hay detrás de un `return`, un `break` o un `continue` no se ejecuta.
    fn unreachable(&mut self, b: &Block) {
        for (i, stmt) in b.stmts.iter().enumerate() {
            let word = match stmt {
                Stmt::Return { .. } => "return",
                Stmt::Break(_) => "break",
                Stmt::Continue(_) => "continue",
                _ => continue,
            };
            if let Some(span) = b.stmts.get(i + 1).map(stmt_span).or(b.tail.as_ref().map(|t| t.span)) {
                if self.split.contains(&span) {
                    return;
                }
                self.out.push(
                    Diagnostic::warning(crate::trf!("esta línea no se ejecuta nunca: está después de un '{}'", "this line never runs: it comes after a '{}'", word), span)
                        .with_hint(crate::i18n::tr("bórrala, o ponla antes", "delete it, or move it before")),
                );
                return;
            }
        }
    }

    /// Un valor que nadie usa y que no hace nada más es casi siempre un olvido.
    fn discard(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Block(b) => b.tail.iter().for_each(|t| self.discard(t)),
            ExprKind::If { then_branch, else_branch, .. } => {
                then_branch.tail.iter().chain(else_branch).for_each(|e| self.discard(e));
            }
            ExprKind::Match { arms, .. } => arms.iter().for_each(|a| self.discard(&a.body)),
            _ => {
                if !self.only_computes(e) || self.split.contains(&e.span) {
                    return;
                }
                let (text, hint) = match &e.kind {
                    ExprKind::Call { callee, .. } => {
                        let (Called::Other(name) | Called::Known(_, name)) = self.called(callee);
                        (
                            crate::trf!("se pierde el resultado de '{}', que no hace nada más", "the result of '{}' is lost, and it does nothing else", name),
                            crate::i18n::tr("guárdalo con `let`, devuélvelo o borra la línea", "store it with `let`, return it or delete the line"),
                        )
                    }
                    _ => (
                        crate::i18n::tr("esta línea no hace nada: calcula un valor que nadie usa", "this line does nothing: it computes a value nobody uses").to_string(),
                        crate::i18n::tr("guárdalo con `let` o borra la línea; si es parte de la anterior, únelas", "store it with `let` or delete the line; if it is part of the previous one, join them"),
                    ),
                };
                self.out.push(Diagnostic::warning(text, e.span).with_hint(hint));
            }
        }
    }

    /// ¿Sirve `e` solo por el valor que da?
    fn only_computes(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Int(..)
            | ExprKind::Float(..)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::Var(_)
            | ExprKind::Lambda { .. } => true,
            ExprKind::StrInterp(es) | ExprKind::TupleLit(es) | ExprKind::ListLit(es) | ExprKind::EnumLit { args: es, .. } => {
                es.iter().all(|e| self.only_computes(e))
            }
            ExprKind::Unary(_, e) | ExprKind::Cast(e, _) => self.only_computes(e),
            ExprKind::FieldAccess { target, .. } | ExprKind::TupleIndex { target, .. } => self.only_computes(target),
            ExprKind::Binary(_, a, b) | ExprKind::Index { target: a, index: b } => {
                self.only_computes(a) && self.only_computes(b)
            }
            ExprKind::StructLit { spread, fields, .. } => {
                spread.iter().all(|e| self.only_computes(e)) && fields.iter().all(|(_, e)| self.only_computes(e))
            }
            ExprKind::Call { callee, args, .. } => {
                let changes = |name: &str| MUTATORS.iter().any(|m| m.name == name);
                let pure = match self.called(callee) {
                    Called::Other(name) => Intrinsic::NAMES.contains(&name) && !changes(name),
                    Called::Known(file, name) => {
                        PURE_MODULES.contains(&self.sources[file].label) && !changes(name) && !CALLS_BACK.contains(&name)
                    }
                };
                pure && args.iter().all(|a| self.only_computes(a))
            }
            _ => false,
        }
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
            let follows = matches!(before, Some(Stmt::Expr(p)) if leading_minus(p).is_some());
            let lost = leading_minus(e).zip(before).is_some_and(|(spaced, prev)| match prev {
                // Un aviso por cuenta, aunque siga en más líneas.
                Stmt::Expr(_) if follows => false,
                _ if !is_tail => true,
                // Al final del bloque, `-x` suele ser el resultado.
                Stmt::Expr(p) => spaced || is_plain_value(p),
                // Quien escribe `-x` con la variable de antes quiere el negativo.
                Stmt::Let { name, .. } | Stmt::Assign { name, .. } => {
                    spaced || (!name.starts_with('_') && !mentions(e, name))
                }
                Stmt::LetTuple { .. } => spaced,
                Stmt::Return { .. } => true,
                _ => false,
            });
            if lost || (follows && leading_minus(e).is_some()) {
                self.split.push(e.span);
            }
            if lost {
                if let Some(Stmt::Expr(p)) = before {
                    self.split.push(p.span);
                }
                self.out.push(
                    Diagnostic::warning(crate::i18n::tr("esta línea no continúa la resta: empieza otra expresión", "this line does not continue the subtraction: it starts another expression"), e.span)
                        .with_hint(crate::i18n::tr("deja el `-` al final de la línea anterior", "leave the `-` at the end of the previous line")),
                );
            }
            before = stmt;
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, mutable, ty, init, span } => {
                self.expr(init);
                let origin = self.origin(init);
                let mut same = Vec::new();
                self.names(init, &mut same);
                self.store_same(&same, init.span.line);
                let same = same.iter().any(|n| self.lookup(n).is_some());
                let mut ids = Vec::new();
                self.inside(init, &mut ids);
                let func = ty.as_ref().and_then(|t| self.typed_func(t)).filter(|_| !matches!(init.kind, ExprKind::Lambda { .. }));
                let func = func.or_else(|| self.func_of(init));
                self.declare(name, origin, (!mutable).then_some(*span));
                if let Some(local) = self.lookup_mut(name) {
                    local.func = func;
                    if *mutable && !name.starts_with('_') {
                        local.mut_decl = Some((name.clone(), *span));
                    }
                }
                self.link(name, &ids, init.span.line);
                // Los dos nombres son la misma lista.
                if let Some(id) = self.lookup(name).map(|l| l.id).filter(|_| same) {
                    self.set_stored(id, Some(Spot { line: span.line, maybe: false }));
                }
            }
            Stmt::LetTuple { names, init, .. } => {
                self.expr(init);
                let mut all = Vec::new();
                self.names(init, &mut all);
                self.store_same(&all, init.span.line);
                let mut ids = Vec::new();
                self.inside(init, &mut ids);
                for (i, name) in names.iter().enumerate() {
                    let (origin, part) = match &init.kind {
                        ExprKind::TupleLit(es) => (es.get(i).map_or(Origin::Own, |e| self.origin(e)), es.get(i)),
                        _ => (self.origin(init), None),
                    };
                    let mut same = Vec::new();
                    part.iter().for_each(|e| self.names(e, &mut same));
                    let same = same.iter().any(|n| self.lookup(n).is_some());
                    self.declare(name, origin, None);
                    self.link(name, &ids, init.span.line);
                    if let Some(id) = self.lookup(name).map(|l| l.id).filter(|_| same) {
                        self.set_stored(id, Some(Spot { line: init.span.line, maybe: false }));
                    }
                }
            }
            Stmt::Assign { name, value, .. } => {
                self.expr(value);
                let origin = self.origin(value);
                let mut same = Vec::new();
                self.names(value, &mut same);
                // `xs = xs` no la pone en otro sitio.
                let same = same.iter().any(|n| n != name && self.lookup(n).is_some());
                if same {
                    let mut names = Vec::new();
                    self.names(value, &mut names);
                    self.store_same(&names, value.span.line);
                }
                let mut ids = Vec::new();
                self.inside(value, &mut ids);
                match self.lookup(name).map(|l| (l.id, l.depth == self.depth)) {
                    Some((id, true)) => {
                        self.unlink(id);
                        self.link(name, &ids, value.span.line);
                    }
                    Some(_) => {}
                    // Una global sigue ahí al terminar.
                    None => {
                        self.store(value);
                        self.keep(value);
                    }
                }
                let func = self.func_of(value);
                if let Some(local) = self.lookup_mut(name) {
                    local.mutated = true;
                    local.func = func;
                    if origin != Origin::Own {
                        local.origin = origin;
                    }
                    local.param = None;
                    let id = local.id;
                    self.set_stored(id, same.then_some(Spot { line: value.span.line, maybe: false }));
                }
            }
            Stmt::While { cond, body, .. } => {
                self.expr(cond);
                self.repeated(|l| l.block(body));
                self.discard_tail(body);
            }
            Stmt::For { var, iter, end, body, .. } => {
                self.expr(iter);
                if let Some(end) = end {
                    self.expr(end);
                }
                self.repeated(|l| {
                    l.scoped(|l| {
                        l.declare(var, Origin::Shared, None);
                        l.block(body);
                    });
                });
                self.discard_tail(body);
            }
            Stmt::Return { value: Some(e), .. } => {
                self.expr(e);
                self.returns(e);
            }
            Stmt::Expr(e) => {
                self.expr(e);
                self.discard(e);
            }
            Stmt::Return { value: None, .. } | Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }

    fn discard_tail(&mut self, b: &Block) {
        if let Some(tail) = &b.tail {
            self.discard(tail);
        }
    }

    /// Mira dos veces un bucle: lo que guarda una vuelta puede cambiarlo la siguiente. Con muchos
    /// bucles, uno dentro de otro, basta con los de fuera.
    fn repeated(&mut self, f: impl Fn(&mut Self)) {
        self.loops += 1;
        f(self);
        if self.loops <= 3 {
            f(self);
        }
        self.loops -= 1;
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
            ExprKind::Int(..) | ExprKind::Float(..) | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Placeholder => {}
            ExprKind::Var(name) => {
                self.used(name);
                self.old_name(e, None, false);
            }
            // `"${int_to_str(n)}"` se queda en `"${n}"`.
            ExprKind::StrInterp(es) => {
                for e in es {
                    match &e.kind {
                        ExprKind::Call { callee, args, .. } if args.len() == 1 && self.renamed(callee).is_some() => {
                            self.old_name(callee, Some((e, &args[0])), true);
                            self.expr(&args[0]);
                        }
                        _ => self.expr(e),
                    }
                    self.store(e);
                }
            }
            ExprKind::TupleLit(es) | ExprKind::ListLit(es) | ExprKind::EnumLit { args: es, .. } => {
                for e in es {
                    self.expr(e);
                    self.store(e);
                }
            }
            ExprKind::Unary(_, e) | ExprKind::Cast(e, _) | ExprKind::Panic { msg: e } => self.expr(e),
            ExprKind::FieldAccess { target, .. } => {
                self.old_name(e, None, false);
                self.expr(target);
            }
            ExprKind::TupleIndex { target, .. } => self.expr(target),
            ExprKind::Binary(_, a, b) | ExprKind::Index { target: a, index: b } | ExprKind::Assert { cond: a, msg: b } => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Call { callee, args, .. } => {
                match &args[..] {
                    [arg] if self.renamed(callee).is_some() => self.old_name(callee, Some((e, arg)), false),
                    _ => self.expr(callee),
                }
                args.iter().for_each(|a| self.expr(a));
                let mutator = match self.called(callee) {
                    Called::Other(name) => MUTATORS.iter().find(|m| m.name == name && m.module.is_empty()),
                    Called::Known(file, name) => {
                        MUTATORS.iter().find(|m| m.name == name && m.module == self.sources[file].label)
                    }
                };
                if let (Some(mutator), Some((list, rest))) = (mutator, args.split_first()) {
                    self.mutation(mutator, list, e.span);
                    // `push(filas, fila)` guarda `fila`.
                    self.put(list, rest);
                    rest.iter().for_each(|a| self.store(a));
                } else if let Called::Known(file, name) = self.called(callee) {
                    if self.loops > 0
                        && name == "ui_keyed"
                        && self.sources[file].label == "std/ui"
                        && !args.is_empty()
                        && matches!(args[0].kind, ExprKind::Str(_))
                        && self.reported_spans.insert((args[0].span.file_id, args[0].span.start))
                    {
                        self.out.push(
                            Diagnostic::warning(
                                crate::i18n::tr("'ui_keyed' usa una clave fija dentro de un bucle", "'ui_keyed' uses a fixed key inside a loop"),
                                args[0].span,
                            )
                            .with_hint(crate::i18n::tr("usa una clave única de cada elemento, como \"${item.id}\"", "use a key unique to each element, such as \"${item.id}\"")),
                        );
                    }
                    let returned = self.returned;
                    if let Some(r) = returned[file].get(name) {
                        self.give(r, args);
                    }
                } else if let Some(Func::Known(r)) = self.local_func(callee).cloned() {
                    self.give(&r, args);
                } else if self.unknown_reply(callee) == Some(Reply::Nothing) {
                    args.iter().for_each(|a| self.offer(a));
                }
            }
            ExprKind::StructLit { spread, fields, .. } => {
                if let Some(s) = spread {
                    self.expr(s);
                }
                for (_, e) in fields {
                    self.expr(e);
                    self.store(e);
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                let mut kept = Vec::new();
                for arm in arms {
                    kept.push(self.branch(ends(&arm.body), |l| {
                        l.scoped(|l| {
                            l.pattern(&arm.pattern);
                            if let Some(guard) = &arm.guard {
                                l.expr(guard);
                            }
                            l.expr(&arm.body);
                        });
                    }));
                }
                self.join(kept);
            }
            ExprKind::Lambda { params, body, .. } => {
                self.depth += 1;
                self.function(params, |l| l.expr(body));
                self.depth -= 1;
            }
            ExprKind::If { cond, then_branch, else_branch } => {
                self.expr(cond);
                let mut kept = vec![self.branch(block_ends(then_branch), |l| l.block(then_branch))];
                if let Some(e) = else_branch {
                    kept.push(self.branch(ends(e), |l| l.expr(e)));
                }
                self.join(kept);
            }
            ExprKind::Block(b) => self.block(b),
        }
    }

    /// Anota lo que guarda la función a la que se dan `args`.
    fn give(&mut self, r: &Returned, args: &[Expr]) {
        for a in r.kept.iter().filter_map(|&i| args.get(i)) {
            self.store(a);
            self.keep(a);
        }
        r.maybe_kept.iter().filter_map(|&i| args.get(i)).for_each(|a| self.offer(a));
    }

    /// `list` lleva ahora dentro `values`.
    fn put(&mut self, list: &Expr, values: &[Expr]) {
        let depth = self.depth;
        match &list.kind {
            ExprKind::Var(name) if self.lookup(name).is_some_and(|l| l.origin == Origin::Own && l.depth == depth) => {
                for v in values {
                    let mut ids = Vec::new();
                    self.holds(v, &mut ids);
                    self.link(name, &ids, v.span.line);
                }
            }
            _ => values.iter().for_each(|v| self.keep(v)),
        }
    }

    /// El sustituto de la función `e`, si es un nombre anterior.
    fn renamed(&self, e: &Expr) -> Option<&'static hints::Renamed> {
        match self.called(e) {
            Called::Other(name) => hints::renamed_from("", name),
            Called::Known(file, name) => hints::renamed_from(self.sources[file].label, name),
        }
    }

    /// Avisa si `e` es el nombre anterior de una función. `call` lleva la llamada y su único
    /// argumento, si lo tiene; `in_text`, si está ella sola dentro de `"${...}"`.
    fn old_name(&mut self, e: &Expr, call: Option<(&Expr, &Expr)>, in_text: bool) {
        let Some(old) = self.renamed(e) else { return };
        let source = &self.sources[self.file];
        let import = (!old.module.is_empty()).then_some(old.module).filter(|m| *m != old.old_module);
        // El nombre nuevo puede estar ocupado, o su módulo ya a la vista.
        let taken = self.lookup(old.new).is_some();
        let (taken, import) = match source.visible.get(old.new) {
            Some(file) if self.sources[*file].label == old.module => (taken, None),
            Some(_) => (true, import),
            None => (taken, import),
        };
        let by_hand = match import {
            Some(module) => crate::trf!("escribe `{}`, de `{}`", "write `{}`, from `{}`", old.new, module),
            None => format!("escribe `{}`", old.new),
        };
        let (edits, hint) = match (old.change, call) {
            _ if taken => (Vec::new(), by_hand),
            (Change::Name, _) => (vec![(e.span.end - old.old.len(), e.span.end, old.new.to_string())], by_hand),
            (Change::Text, Some((call, arg))) if is_path(arg) && arg.span.start > e.span.end && arg.span.end < call.span.end => {
                let (open, close) = if in_text { ("", "") } else { ("\"${", "}\"") };
                let around = vec![
                    (e.span.start, arg.span.start, open.to_string()),
                    (arg.span.end, call.span.end, close.to_string()),
                ];
                (around, by_hand)
            }
            (Change::Text, _) => (Vec::new(), by_hand),
            (Change::ByHand(es, en), _) => (Vec::new(), format!("{}; {}", by_hand, crate::i18n::tr(es, en))),
        };
        let mut warning = Diagnostic::warning(crate::trf!("'{}' es el nombre anterior de `{}`", "'{}' is the former name of `{}`", old.old, old.new), e.span);
        if old.change == Change::Text {
            warning.message = crate::trf!("'{}' sobra: un número se pasa a texto con `{}`", "'{}' is not needed: a number is turned into text with `{}`", old.old, old.new);
        }
        if edits.is_empty() {
            self.out.push(warning.with_hint(hint));
            return;
        }
        self.out.push(warning.with_hint(crate::trf!("{}; `rtplus migrate --write` lo hace por ti", "{}; `rtplus migrate --write` does it for you", hint)).with_fix(Fix {
            title: crate::trf!("Cambiar por `{}`", "Change to `{}`", old.new),
            pending: crate::trf!("'{}' ahora es `{}`", "'{}' is now `{}`", old.old, old.new),
            done: crate::trf!("'{}' cambiado por `{}`", "'{}' changed to `{}`", old.old, old.new),
            edits,
            import,
        }));
    }

    /// Una llamada que cambia `list`.
    fn mutation(&mut self, mutator: &Mutator, list: &Expr, span: Span) {
        let Mutator { name: function, what: (one, kind), .. } = mutator;
        let instead = crate::i18n::tr(mutator.instead, mutator.instead_en);
        // En inglés: `the list`, `a map`.
        let kind_en = if *one == "una" { "list" } else { "map" };
        let (the, ending) = if *one == "una" { ("la", "a") } else { ("el", "o") };
        let origin = self.origin(list);
        // Lo que crea la propia llamada no lo tiene nadie más.
        if origin == Origin::Global || (origin == Origin::Own && matches!(list.kind, ExprKind::Call { .. })) {
            return;
        }
        let share = crate::i18n::tr("para compartir algo que cambia está `std/ref`", "to share something that changes there is `std/ref`");
        let depth = self.depth;
        if let ExprKind::Var(name) = &list.kind {
            if let Some(local) = self.lookup_mut(name) {
                local.mutated = true;
            }
            if let Some(id) = self.lookup(name).filter(|l| l.origin == Origin::Own && l.depth == depth).map(|l| l.id) {
                if let Some(Spot { line, maybe }) = self.stored[id] {
                    if self.reported.insert(id) {
                        let place = if maybe {
                            crate::trf!("que puede haber guardado la función llamada en la línea {line}", "which the function called on line {line} may have stored")
                        } else {
                            crate::trf!("que está en dos sitios desde la línea {line}", "which is in two places since line {line}")
                        };
                        let text = crate::trf!("'{function}' cambia {the} {kind} '{name}', {place}", "'{function}' changes {kind_en} '{name}', {place}");
                        self.out.push(Diagnostic::warning(text, span).with_hint(format!("{}; {}", instead, share)));
                    }
                } else if let Some(at) = self.lookup_mut(name).and_then(|l| l.immutable.take()) {
                    // Un aviso por variable: el arreglo está en su declaración.
                    let word = Span { end: at.start + "let".len(), ..at };
                    let text = crate::trf!(
                        "'{function}' cambia {the} {kind} '{name}', que no está declarad{ending} con 'mut'",
                        "'{function}' changes {kind_en} '{name}', which is not declared with 'mut'"
                    );
                    let hint = crate::trf!("escribe `let mut {}`; `rtplus migrate --write` lo hace por ti", "write `let mut {}`; `rtplus migrate --write` does it for you", name);
                    self.out.push(Diagnostic::warning(text, word).with_hint(hint).with_fix(Fix {
                        title: crate::i18n::tr("Añadir `mut`", "Add `mut`").to_string(),
                        pending: crate::i18n::tr("falta 'mut'", "missing 'mut'").to_string(),
                        done: crate::i18n::tr("añadido 'mut'", "'mut' added").to_string(),
                        edits: vec![(word.end, word.end, " mut".to_string())],
                        import: None,
                    }));
                }
                let links: Vec<Link> = self.links.iter().filter(|l| l.live && l.list == id).copied().collect();
                for link in links {
                    let place = match link.via {
                        Via::Data => crate::i18n::tr("que está en dos sitios desde", "which is in two places since"),
                        Via::Closure => crate::i18n::tr("que usa la función anónima de", "which is used by the anonymous function on"),
                        Via::Unknown => crate::i18n::tr("que puede haber guardado la función llamada en", "which may have been stored by the function called on"),
                    };
                    let text = crate::trf!(
                        "'{function}' cambia {the} {kind} '{name}', {place} la línea {}",
                        "'{function}' changes {kind_en} '{name}', {place} line {}",
                        link.line
                    );
                    let warning = Diagnostic::warning(text, span).with_hint(format!("{}; {}", instead, share));
                    self.pending_ids += 1;
                    self.pending.push(Pending { id: self.pending_ids, link, warning });
                }
                return;
            }
        }
        let text = crate::trf!(
            "'{function}' cambia {one} {kind} que no se creó en esta función",
            "'{function}' changes a {kind_en} that was not created in this function"
        );
        self.out.push(Diagnostic::warning(text, span).with_hint(format!("{}; {}", instead, share)));
    }
}

fn stmt_span(stmt: &Stmt) -> Span {
    match stmt {
        Stmt::Let { span, .. }
        | Stmt::LetTuple { span, .. }
        | Stmt::Assign { span, .. }
        | Stmt::While { span, .. }
        | Stmt::For { span, .. }
        | Stmt::Return { span, .. }
        | Stmt::Break(span)
        | Stmt::Continue(span) => *span,
        Stmt::Expr(e) => e.span,
    }
}

/// ¿Sale siempre de la función o del bucle?
fn block_ends(b: &Block) -> bool {
    let leaves = |s: &Stmt| match s {
        Stmt::Return { .. } | Stmt::Break(_) | Stmt::Continue(_) => true,
        Stmt::Expr(e) => ends(e),
        _ => false,
    };
    b.stmts.iter().any(leaves) || b.tail.as_ref().is_some_and(|t| ends(t))
}

fn ends(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Panic { .. } => true,
        ExprKind::Block(b) => block_ends(b),
        ExprKind::If { then_branch, else_branch: Some(e), .. } => block_ends(then_branch) && ends(e),
        ExprKind::Match { arms, .. } => arms.iter().all(|a| ends(&a.body)),
        _ => false,
    }
}

/// ¿Es un nombre, un campo o un número, que caben tal cual dentro de `"${...}"`?
fn is_path(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Var(_) | ExprKind::Int(..) | ExprKind::Float(..) => true,
        ExprKind::FieldAccess { target, .. } | ExprKind::TupleIndex { target, .. } => is_path(target),
        _ => false,
    }
}

/// Variable de la que sale `a.b[0].c`.
fn root(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Var(name) => Some(name),
        ExprKind::FieldAccess { target, .. } | ExprKind::Index { target, .. } | ExprKind::TupleIndex { target, .. } => root(target),
        _ => None,
    }
}

/// ¿Usa la cuenta `e` la variable `name`? Ante la duda, sí.
fn mentions(e: &Expr, name: &str) -> bool {
    match &e.kind {
        ExprKind::Int(..) | ExprKind::Float(..) => false,
        ExprKind::Var(n) => n == name,
        ExprKind::Unary(_, e) | ExprKind::Cast(e, _) => mentions(e, name),
        ExprKind::FieldAccess { target, .. } | ExprKind::TupleIndex { target, .. } => mentions(target, name),
        ExprKind::Binary(_, a, b) | ExprKind::Index { target: a, index: b } => mentions(a, name) || mentions(b, name),
        ExprKind::Call { args, .. } => args.iter().any(|a| mentions(a, name)),
        _ => true,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::{std_source, STD_MODULES};

    #[test]
    fn pure_modules_and_mutators_match_std() {
        for &m in PURE_MODULES {
            assert!(STD_MODULES.contains(&m), "{m} no está en STD_MODULES");
            let src = std_source(m).unwrap();
            assert!(!src.lines().any(|l| l.starts_with("mut ") || l.starts_with("pub mut ")), "{m} tiene global mut");
        }
        let mut seen_mutators = HashSet::new();
        for mutator in MUTATORS {
            assert!(seen_mutators.insert((mutator.module, mutator.name)), "mutador repetido: {}", mutator.name);
            if mutator.module.is_empty() {
                assert!(Intrinsic::from_name(mutator.name).is_some(), "{} no es Intrinsic", mutator.name);
            } else {
                assert!(STD_MODULES.contains(&mutator.module), "{} no está en STD_MODULES", mutator.module);
                let src = std_source(mutator.module).unwrap();
                let decl = format!("pub fn {}(", mutator.name);
                assert!(src.contains(&decl), "{} no define {}", mutator.module, decl);
            }
        }
        for &cb in CALLS_BACK {
            let decl = format!("pub fn {cb}");
            assert!(
                PURE_MODULES.iter().any(|m| std_source(m).unwrap().contains(&decl)),
                "{cb} no está en ningún PURE_MODULES"
            );
        }
    }
}
