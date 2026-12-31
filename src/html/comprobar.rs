//! Errores y avisos de HTML al compilar: recorre el AST y sigue la forma de cada expresión.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Diagnostics};
use crate::hints;
use crate::html::estandar::{
    ATRIBUTOS_FUERA, ATRIBUTOS_OBSOLETOS, ELEMENTOS, ETIQUETAS_FUERA, FLUJO, FRASE, INTERACTIVO,
    OBSOLETAS, ROLES,
};
use crate::html::{atributo_global, elemento, nombre_rt, Atributo, Orden, Tipo};
use crate::span::Span;

/// Un nombre de `std/tag` (`html_mod = false`) o `std/html` que E13 explica.
pub fn es_e13(html_mod: bool, member: &str) -> bool {
    let html = html_attr(member);
    if html_mod {
        ATRIBUTOS_OBSOLETOS.iter().any(|(n, _)| *n == html)
            || ATRIBUTOS_FUERA.iter().any(|(n, _, _)| *n == html)
    } else {
        OBSOLETAS.iter().any(|(n, _)| *n == member) || ETIQUETAS_FUERA.iter().any(|(n, _, _)| *n == member)
    }
}

pub fn comprobar(prog: &Program, diags: &mut Diagnostics) {
    if !usa_html(prog) {
        return;
    }
    let mut c = Comp {
        prog,
        diags,
        funcs: HashMap::new(),
        formas: HashMap::new(),
        haciendo: HashSet::new(),
        scopes: Vec::new(),
        rets: Vec::new(),
        vistos: HashSet::new(),
        pagina: false,
        http: String::new(),
        ruta_vista: String::new(),
        salida: Vec::new(),
    };
    for item in &prog.items {
        if let TopLevel::Func(f) = item
            && !prog.std_files.contains(&f.span.file_id)
        {
            c.funcs.insert(f.name.clone(), f);
        }
    }
    let names: Vec<String> = c.funcs.keys().cloned().collect();
    for name in names {
        c.forma_fn(&name);
    }
    for item in &prog.items {
        match item {
            TopLevel::Global(g) if !prog.std_files.contains(&g.span.file_id) => {
                c.expr(&g.init);
            }
            TopLevel::Test(t) if !prog.std_files.contains(&t.span.file_id) => {
                c.scopes.push(HashMap::new());
                c.block(&t.body);
                c.scopes.pop();
            }
            _ => {}
        }
    }
}

fn usa_html(prog: &Program) -> bool {
    prog.module_aliases.values().any(|als| {
        als.values().any(|syms| syms.contains_key("std_tag_crear") || syms.contains_key("std_html_poner"))
    })
}

fn html_attr(rt: &str) -> String {
    rt.replace('_', "-")
}

#[derive(Clone, Debug)]
pub(crate) enum Forma {
    Elemento(Rc<Nodo>),
    Texto(Option<String>),
    Una(Vec<Forma>),
    Lista(Vec<Forma>, bool),
    Desconocida,
}

#[derive(Clone, Debug)]
pub(crate) struct AttrPuesto {
    pub(crate) nombre: String,
    pub(crate) valor: Option<String>,
    pub(crate) entero: Option<i64>,
    pub(crate) dinamico: bool,
    pub(crate) span: Span,
}

#[derive(Clone, Debug)]
pub(crate) struct Nodo {
    pub(crate) nombre: String,
    pub(crate) custom: bool,
    pub(crate) span: Span,
    pub(crate) attrs: Vec<AttrPuesto>,
    clases: bool,
    key: bool,
    pub(crate) texto: bool,
    pub(crate) texto_val: Option<String>,
    texto_dinamico: bool,
    pub(crate) hijos_puestos: bool,
    pub(crate) hijos: Vec<Forma>,
    pub(crate) hijos_completos: bool,
    eventos: HashSet<String>,
    attr_dinamico: bool,
    revisado: bool,
    /// Ruta en la página dibujada; vacía al compilar.
    pub(crate) ruta: String,
}

impl Nodo {
    pub(crate) fn nuevo(nombre: String, custom: bool, span: Span) -> Self {
        Self {
            nombre,
            custom,
            span,
            attrs: Vec::new(),
            clases: false,
            key: false,
            texto: false,
            texto_val: None,
            texto_dinamico: false,
            hijos_puestos: false,
            hijos: Vec::new(),
            hijos_completos: true,
            eventos: HashSet::new(),
            attr_dinamico: false,
            revisado: false,
            ruta: String::new(),
        }
    }

    fn attr(&self, nombre: &str) -> Option<&AttrPuesto> {
        self.attrs.iter().rev().find(|a| a.nombre == nombre)
    }

    fn tiene(&self, nombre: &str) -> bool {
        self.attr(nombre).is_some()
    }

    fn terminado(&self) -> bool {
        self.texto || self.hijos_puestos
    }
}

struct Comp<'a> {
    prog: &'a Program,
    diags: &'a mut Diagnostics,
    funcs: HashMap<String, &'a FuncDecl>,
    formas: HashMap<String, Forma>,
    haciendo: HashSet<String>,
    scopes: Vec<HashMap<String, Forma>>,
    rets: Vec<Forma>,
    vistos: HashSet<(u32, usize, usize, String)>,
    /// Al comprobar la página dibujada: avisos, sin línea.
    pagina: bool,
    http: String,
    ruta_vista: String,
    salida: Vec<AvisoPagina>,
}

/// Un problema de la página ya dibujada.
#[derive(Clone, Debug)]
pub struct AvisoPagina {
    pub mensaje: String,
    pub nota: String,
    pub veces: usize,
}

impl<'a> Comp<'a> {
    fn error(&mut self, msg: String, span: Span, hint: String) {
        if self.pagina {
            self.anotar(msg, hint);
            return;
        }
        let key = (span.file_id, span.start, span.end, msg.clone());
        if self.vistos.insert(key) {
            self.diags.push(Diagnostic::error(msg, span).with_hint(hint));
        }
    }

    fn aviso(&mut self, msg: String, span: Span, hint: String) {
        if self.pagina {
            return;
        }
        let key = (span.file_id, span.start, span.end, msg.clone());
        if self.vistos.insert(key) {
            self.diags.push(Diagnostic::warning(msg, span).with_hint(hint));
        }
    }

    fn anotar(&mut self, msg: String, _hint: String) {
        let ruta = self.ruta_vista.clone();
        let nota = nota_ruta(&self.http, &ruta);
        if let Some(a) = self.salida.iter_mut().find(|a| a.mensaje == msg && a.nota == nota) {
            a.veces += 1;
            return;
        }
        self.salida.push(AvisoPagina { mensaje: msg, nota, veces: 1 });
    }

    fn forma_fn(&mut self, name: &str) -> Forma {
        if let Some(f) = self.formas.get(name) {
            return f.clone();
        }
        if !self.haciendo.insert(name.to_string()) {
            self.formas.insert(name.to_string(), Forma::Desconocida);
            return Forma::Desconocida;
        }
        let Some(decl) = self.funcs.get(name).copied() else {
            self.haciendo.remove(name);
            return Forma::Desconocida;
        };
        self.scopes.push(HashMap::new());
        for p in &decl.params {
            self.scopes.last_mut().unwrap().insert(p.name.clone(), Forma::Desconocida);
        }
        self.rets.push(Forma::Una(Vec::new()));
        let cuerpo = self.block(&decl.body);
        let mut rets = match self.rets.pop() {
            Some(Forma::Una(v)) => v,
            _ => Vec::new(),
        };
        if !sale(&decl.body) {
            rets.push(cuerpo);
        }
        self.scopes.pop();
        self.haciendo.remove(name);
        let forma = if self.haciendo.contains(name) {
            Forma::Desconocida
        } else {
            unir(rets)
        };
        // Recursiva: si al calcularla volvimos a entrar, queda desconocida.
        let forma = if matches!(self.formas.get(name), Some(Forma::Desconocida)) {
            Forma::Desconocida
        } else {
            forma
        };
        self.formas.insert(name.to_string(), forma.clone());
        forma
    }

    fn lookup(&self, name: &str) -> Option<Forma> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn local(&self, name: &str) -> bool {
        self.scopes.iter().any(|s| s.contains_key(name))
    }

    fn alias_mod(&self, alias: &str, span: Span) -> Option<bool> {
        if self.local(alias) {
            return None;
        }
        let syms = self.prog.module_aliases.get(&span.file_id)?.get(alias)?;
        if syms.contains_key("std_html_poner") {
            Some(true)
        } else if syms.contains_key("std_tag_crear") {
            Some(false)
        } else {
            None
        }
    }

    fn callee_html(&self, callee: &Expr) -> Option<(bool, String, Span)> {
        let ExprKind::FieldAccess { target, field } = &callee.kind else {
            return None;
        };
        let ExprKind::Var(alias) = &target.kind else {
            return None;
        };
        let html = self.alias_mod(alias, callee.span)?;
        let field = if html && field == "text" {
            // El de un valor lo resuelve sema; aquí el de un argumento se ve en la llamada.
            field.clone()
        } else {
            field.clone()
        };
        Some((html, field, callee.span))
    }

    fn nombre_fn(&self, callee: &Expr) -> Option<String> {
        match &callee.kind {
            ExprKind::Var(n) if !self.local(n) => Some(n.clone()),
            ExprKind::FieldAccess { target, field } => {
                let ExprKind::Var(alias) = &target.kind else {
                    return None;
                };
                if self.local(alias) {
                    return None;
                }
                let mangled = self
                    .prog
                    .module_aliases
                    .get(&callee.span.file_id)?
                    .get(alias)?
                    .get(field)?
                    .1
                    .clone();
                Some(mangled)
            }
            _ => None,
        }
    }

    fn block(&mut self, b: &Block) -> Forma {
        self.scopes.push(HashMap::new());
        let mut salio = false;
        for s in &b.stmts {
            if salio {
                self.stmt_walk(s);
                continue;
            }
            match s {
                Stmt::Return { value, .. } => {
                    let f = value.as_ref().map(|v| self.expr(v)).unwrap_or(Forma::Desconocida);
                    if let Some(Forma::Una(rs)) = self.rets.last_mut() {
                        rs.push(f);
                    }
                    salio = true;
                }
                Stmt::Break(_) => salio = true,
                _ => self.stmt(s),
            }
        }
        let forma = if salio {
            if let Some(t) = &b.tail {
                self.expr(t);
            }
            Forma::Desconocida
        } else if let Some(t) = &b.tail {
            if matches!(t.kind, ExprKind::Panic { .. }) {
                self.expr(t);
                Forma::Desconocida
            } else {
                self.expr(t)
            }
        } else {
            Forma::Desconocida
        };
        self.scopes.pop();
        forma
    }

    fn stmt_walk(&mut self, s: &Stmt) {
        self.stmt(s);
    }

    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Let { name, mutable, init, .. } => {
                let f = self.expr(init);
                let f = if *mutable { Forma::Desconocida } else { f };
                if self.scopes.is_empty() {
                    self.scopes.push(HashMap::new());
                }
                self.scopes.last_mut().unwrap().insert(name.clone(), f);
            }
            Stmt::LetTuple { names, init, .. } => {
                self.expr(init);
                for n in names {
                    self.scopes.last_mut().unwrap().insert(n.clone(), Forma::Desconocida);
                }
            }
            Stmt::Assign { value, .. } => {
                self.expr(value);
            }
            Stmt::While { cond, body, .. } => {
                self.expr(cond);
                self.block(body);
            }
            Stmt::For { var, iter, end, body, .. } => {
                self.expr(iter);
                if let Some(e) = end {
                    self.expr(e);
                }
                self.scopes.push(HashMap::new());
                self.scopes.last_mut().unwrap().insert(var.clone(), Forma::Desconocida);
                self.block(body);
                self.scopes.pop();
            }
            Stmt::Return { value, .. } => {
                if let Some(v) = value {
                    let f = self.expr(v);
                    if let Some(Forma::Una(rs)) = self.rets.last_mut() {
                        rs.push(f);
                    }
                }
            }
            Stmt::Expr(e) => {
                self.expr(e);
            }
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }

    fn expr(&mut self, e: &Expr) -> Forma {
        match &e.kind {
            ExprKind::Str(s) => Forma::Texto(Some(s.clone())),
            ExprKind::Var(n) => self.lookup(n).unwrap_or(Forma::Desconocida),
            ExprKind::Unary(_, inner) | ExprKind::Cast(inner, _) => {
                self.expr(inner);
                Forma::Desconocida
            }
            ExprKind::Binary(_, l, r) => {
                self.expr(l);
                self.expr(r);
                Forma::Desconocida
            }
            ExprKind::Call { callee, args, .. } => self.call(e, callee, args),
            ExprKind::StructLit { spread, fields, name, .. } => {
                if let Some(s) = spread {
                    self.expr(s);
                }
                for (_, v) in fields {
                    self.expr(v);
                }
                let _ = name;
                Forma::Desconocida
            }
            ExprKind::FieldAccess { target, field } => {
                self.expr(target);
                if let Some((html, member, span)) = self.callee_html(e) {
                    self.e13(html, &member, span);
                }
                let _ = field;
                Forma::Desconocida
            }
            ExprKind::TupleLit(xs) | ExprKind::ListLit(xs) => {
                let items: Vec<Forma> = xs.iter().map(|x| self.expr(x)).collect();
                if matches!(e.kind, ExprKind::ListLit(_)) {
                    Forma::Lista(items, true)
                } else {
                    Forma::Desconocida
                }
            }
            ExprKind::TupleIndex { target, .. } => {
                self.expr(target);
                Forma::Desconocida
            }
            ExprKind::Index { target, index } => {
                self.expr(target);
                self.expr(index);
                Forma::Desconocida
            }
            ExprKind::EnumLit { args, .. } => {
                for a in args {
                    self.expr(a);
                }
                Forma::Desconocida
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                let mut ramas = Vec::new();
                for arm in arms {
                    if let Some(g) = &arm.guard {
                        self.expr(g);
                    }
                    self.scopes.push(HashMap::new());
                    binds(&arm.pattern, self.scopes.last_mut().unwrap());
                    let f = self.expr(&arm.body);
                    self.scopes.pop();
                    if !sale_expr(&arm.body) {
                        ramas.push(f);
                    }
                }
                unir(ramas)
            }
            ExprKind::Lambda { params, body, .. } => {
                self.scopes.push(HashMap::new());
                for p in params {
                    self.scopes.last_mut().unwrap().insert(p.name.clone(), Forma::Desconocida);
                }
                self.expr(body);
                self.scopes.pop();
                Forma::Desconocida
            }
            ExprKind::Assert { cond, msg } => {
                self.expr(cond);
                self.expr(msg);
                Forma::Desconocida
            }
            ExprKind::Panic { msg } => {
                self.expr(msg);
                Forma::Desconocida
            }
            ExprKind::If { cond, then_branch, else_branch } => {
                self.expr(cond);
                let t = self.block(then_branch);
                let mut ramas = Vec::new();
                if !sale(then_branch) {
                    ramas.push(t);
                }
                if let Some(el) = else_branch {
                    let f = self.expr(el);
                    if !sale_expr(el) {
                        ramas.push(f);
                    }
                }
                unir(ramas)
            }
            ExprKind::Block(b) => self.block(b),
            ExprKind::StrInterp(parts) => {
                for p in parts {
                    self.expr(p);
                }
                Forma::Desconocida
            }
            ExprKind::Int(..) | ExprKind::Float(..) | ExprKind::Bool(_) | ExprKind::Placeholder => {
                Forma::Desconocida
            }
        }
    }

    fn call(&mut self, call: &Expr, callee: &Expr, args: &[Expr]) -> Forma {
        if let Some((html, member, span)) = self.callee_html(callee) {
            return self.html_call(html, &member, span, call.span, args);
        }
        if let Some(name) = self.nombre_fn(callee)
            && nombre_corto(&name) == "list_map"
            && args.len() == 2
        {
            let lista = self.expr(&args[0]);
            return self.list_map(&args[1], lista);
        }
        let arg_formas: Vec<Forma> = args.iter().map(|a| self.expr(a)).collect();
        if matches!(callee.kind, ExprKind::Lambda { .. }) {
            self.expr(callee);
        }
        if let Some(name) = self.nombre_fn(callee) {
            let corto = nombre_corto(&name);
            if corto == "ui_text" {
                let t = args.first().and_then(lit_str);
                return Forma::Texto(t);
            }
            if corto == "list_concat" {
                return concat_listas(arg_formas);
            }
            if corto == "list_add" && arg_formas.len() == 2 {
                return add_lista(arg_formas[0].clone(), arg_formas[1].clone());
            }
            if corto == "list_filter" || corto == "list_slice" {
                return conserva_elems(arg_formas.first().cloned().unwrap_or(Forma::Desconocida));
            }
            if self.funcs.contains_key(&name) {
                return self.forma_fn(&name);
            }
        }
        if let ExprKind::Lambda { .. } = &callee.kind {
            // Ya recorrida en expr(callee) no: callee no se recorre arriba si es lambda en llamada.
        }
        if matches!(callee.kind, ExprKind::Lambda { .. } | ExprKind::Var(_) | ExprKind::FieldAccess { .. })
            && self.callee_html(callee).is_none()
        {
            // callee ya evaluado si no era html; las lambdas en callee no se recorrieron.
            if matches!(callee.kind, ExprKind::Lambda { .. }) {
                self.expr(callee);
            }
        }
        let _ = arg_formas;
        Forma::Desconocida
    }

    // callee de una llamada normal ya se resolvió por nombre; una lambda se recorre arriba.

    fn list_map(&mut self, mapper: &Expr, lista: Forma) -> Forma {
        let elem = match &mapper.kind {
            ExprKind::Lambda { params, body, .. } => {
                self.scopes.push(HashMap::new());
                for p in params {
                    self.scopes.last_mut().unwrap().insert(p.name.clone(), Forma::Desconocida);
                }
                let f = self.expr(body);
                self.scopes.pop();
                f
            }
            _ => {
                if let Some((html, member, _)) = self.callee_html(mapper)
                    && html
                    && (member == "text" || member == "text_node")
                {
                    Forma::Texto(None)
                } else if let Some(name) = self.nombre_fn(mapper) {
                    if nombre_corto(&name) == "ui_text" {
                        Forma::Texto(None)
                    } else if self.funcs.contains_key(&name) {
                        self.forma_fn(&name)
                    } else {
                        Forma::Desconocida
                    }
                } else {
                    self.expr(mapper);
                    Forma::Desconocida
                }
            }
        };
        let _ = lista;
        Forma::Lista(vec![elem], false)
    }

    fn html_call(&mut self, html: bool, member: &str, span: Span, call_span: Span, args: &[Expr]) -> Forma {
        let formas: Vec<Forma> = args.iter().map(|a| self.expr(a)).collect();
        if !html {
            return self.tag_call(member, span, args, call_span);
        }
        let member = if member == "text" && args.len() == 1 {
            "text_node"
        } else {
            member
        };
        self.e13(true, member, span);
        if member == "text_node" {
            return Forma::Texto(args.first().and_then(lit_str));
        }
        let nodo_f = formas.first().cloned().unwrap_or(Forma::Desconocida);
        let nodos = nodos_de(&nodo_f);
        if nodos.is_empty() {
            if member == "attr" && args.len() >= 2 {
                self.attr_desconocido(args, call_span);
            } else if member == "aria" {
                self.aria_call(None, args, call_span);
            } else if member == "role" {
                self.role_call(None, args, call_span);
            } else if let Some(nombre) = attr_de_fn(member) {
                self.valor_desconocido(&nombre, args.get(1), call_span);
            }
            if member == "children" {
                for n in nodos_de_lista(formas.get(1)) {
                    let mut c = (*n).clone();
                    self.terminar(&mut c, None, false);
                }
            }
            return Forma::Desconocida;
        }
        let mut outs = Vec::new();
        for n in nodos {
            outs.push(Forma::Elemento(self.aplicar(n, member, args, &formas, call_span)));
        }
        unir(outs)
    }

    fn tag_call(&mut self, member: &str, span: Span, args: &[Expr], call_span: Span) -> Forma {
        self.e13(false, member, span);
        if member == "custom" {
            let nombre = args.first().and_then(lit_str).unwrap_or_default();
            return Forma::Elemento(Rc::new(Nodo::nuevo(nombre, true, call_span)));
        }
        if elemento(member).is_some() {
            return Forma::Elemento(Rc::new(Nodo::nuevo(member.to_string(), false, call_span)));
        }
        Forma::Desconocida
    }

    fn e13(&mut self, html: bool, member: &str, span: Span) {
        let html_n = html_attr(member);
        if html {
            if let Some((_, why, why_en)) = ATRIBUTOS_FUERA.iter().find(|(n, _, _)| *n == html_n) {
                self.error(
                    crate::trf!("`{}` no se puede poner", "`{}` cannot be set", member),
                    span,
                    crate::i18n::tr(why, why_en).to_string(),
                );
                return;
            }
            if let Some((_, instead)) = ATRIBUTOS_OBSOLETOS.iter().find(|(n, _)| *n == html_n) {
                self.error(
                    crate::trf!("`{}` está obsoleto", "`{}` is obsolete", member),
                    span,
                    crate::trf!("usa {}", "use {}", instead),
                );
            }
        } else {
            if let Some((_, why, why_en)) = ETIQUETAS_FUERA.iter().find(|(n, _, _)| *n == member) {
                self.error(
                    crate::trf!("`{}` no se puede crear", "`{}` cannot be created", member),
                    span,
                    crate::i18n::tr(why, why_en).to_string(),
                );
                return;
            }
            if let Some((_, instead)) = OBSOLETAS.iter().find(|(n, _)| *n == member) {
                self.error(
                    crate::trf!("`{}` está obsoleta", "`{}` is obsolete", member),
                    span,
                    crate::trf!("usa {}", "use {}", instead),
                );
            }
        }
    }

    fn aplicar(&mut self, n: Rc<Nodo>, member: &str, args: &[Expr], formas: &[Forma], span: Span) -> Rc<Nodo> {
        let mut nodo = (*n).clone();
        match member {
            "class" => {
                if nodo.clases {
                    self.a5("class", span);
                }
                nodo.clases = true;
            }
            "key" => {
                if nodo.key {
                    self.a5("key", span);
                }
                nodo.key = true;
            }
            "text" => {
                if nodo.texto {
                    self.a5("text", span);
                }
                if nodo.hijos_puestos {
                    self.e11(span);
                }
                if elemento(&nodo.nombre).is_some_and(|e| e.vacio) && !nodo.custom {
                    self.e5(&nodo.nombre, span);
                }
                nodo.texto = true;
                nodo.texto_val = args.get(1).and_then(lit_str);
                nodo.texto_dinamico = args.get(1).is_some_and(|v| lit_str(v).is_none());
            }
            "children" => {
                if nodo.hijos_puestos {
                    self.a5("children", span);
                }
                if nodo.texto {
                    self.e11(span);
                }
                if elemento(&nodo.nombre).is_some_and(|e| e.vacio) && !nodo.custom {
                    self.e5(&nodo.nombre, span);
                }
                nodo.hijos_puestos = true;
                let lista = formas.get(1).cloned().unwrap_or(Forma::Desconocida);
                let (hijos, completos) = lista_hijos(&lista);
                nodo.hijos = hijos;
                nodo.hijos_completos = completos;
                self.poner_hijos(&nodo, span);
            }
            "aria" => {
                self.aria_call(Some(&nodo), args, span);
                if args.get(1).and_then(lit_str).is_none() {
                    nodo.attr_dinamico = true;
                }
                if let (Some(nom), Some(val)) = (args.get(1).and_then(lit_str), args.get(2).and_then(lit_str)) {
                    nodo.attrs.push(AttrPuesto {
                        nombre: format!("aria-{nom}"),
                        valor: Some(val),
                        entero: None,
                        dinamico: false,
                        span,
                    });
                }
            }
            "role" => {
                self.role_call(Some(&nodo), args, span);
                if nodo.tiene("role") {
                    self.a5("role", span);
                }
                nodo.attrs.push(AttrPuesto {
                    nombre: "role".into(),
                    valor: args.get(1).and_then(lit_str),
                    entero: None,
                    dinamico: args.get(1).and_then(lit_str).is_none(),
                    span,
                });
            }
            "dataset" => {
                if args.get(1).and_then(lit_str).is_none() {
                    nodo.attr_dinamico = true;
                }
                if let Some(nom) = args.get(1).and_then(lit_str) {
                    let full = format!("data-{nom}");
                    if nodo.tiene(&full) {
                        self.a5(&full, span);
                    }
                    nodo.attrs.push(AttrPuesto {
                        nombre: full,
                        valor: args.get(2).and_then(lit_str),
                        entero: None,
                        dinamico: false,
                        span,
                    });
                }
            }
            "attr" => {
                self.attr_en(&mut nodo, args, span);
            }
            "css_var" | "on" | "on_check" => {}
            other if other.starts_with("on_") => {
                let ev = &other[3..];
                if matches!(ev, "click" | "input" | "keydown" | "submit") {
                    if !nodo.eventos.insert(other.to_string()) {
                        self.a5(other, span);
                    }
                }
            }
            other => {
                if let Some(nombre) = attr_de_fn(other) {
                    self.poner_attr(&mut nodo, &nombre, args.get(1), span);
                }
            }
        }
        Rc::new(nodo)
    }

    fn poner_attr(&mut self, nodo: &mut Nodo, nombre: &str, valor: Option<&Expr>, span: Span) {
        if nodo.tiene(nombre) {
            self.a5(nombre, span);
        }
        if !nodo.custom {
            if let Some(el) = elemento(&nodo.nombre) {
                if atributo_en(el.atributos, nombre).is_none() && atributo_global(nombre).is_none() {
                    self.e1(&nodo.nombre, nombre, span);
                } else {
                    let attr = atributo_en(el.atributos, nombre).or_else(|| atributo_global(nombre));
                    if let (Some(attr), Some(v)) = (attr, valor) {
                        self.valor_attr(el.nombre, attr, v, span);
                    }
                }
            }
        } else if let (Some(attr), Some(v)) = (atributo_global(nombre), valor) {
            self.valor_attr(&nodo.nombre, attr, v, span);
        }
        if nombre == "tabindex"
            && let Some(n) = valor.and_then(lit_int)
            && n > 0
        {
            self.aviso(
                crate::trf!("`tabindex` mayor que 0 rompe el orden del teclado", "`tabindex` greater than 0 breaks keyboard order"),
                span,
                crate::i18n::tr("usa `0` o `-1`, o deja el orden natural", "use `0` or `-1`, or leave the natural order").to_string(),
            );
        }
        let bool_false = valor.and_then(lit_bool) == Some(false);
        if bool_false {
            nodo.attrs.retain(|a| a.nombre != nombre);
            return;
        }
        nodo.attrs.push(AttrPuesto {
            nombre: nombre.to_string(),
            valor: valor.and_then(lit_str).or_else(|| valor.and_then(lit_bool).map(|_| "true".into())),
            entero: valor.and_then(lit_int),
            dinamico: valor.is_some_and(|v| {
                lit_str(v).is_none() && lit_int(v).is_none() && lit_bool(v).is_none() && lit_float(v).is_none()
            }),
            span,
        });
    }

    fn attr_en(&mut self, nodo: &mut Nodo, args: &[Expr], span: Span) {
        let Some(nom_e) = args.get(1) else { return };
        let Some(nombre) = lit_str(nom_e) else {
            nodo.attr_dinamico = true;
            return;
        };
        if nombre.starts_with("data-") {
            if nodo.tiene(&nombre) {
                self.a5(&nombre, span);
            }
            nodo.attrs.push(AttrPuesto {
                nombre,
                valor: args.get(2).and_then(lit_str),
                entero: None,
                dinamico: false,
                span,
            });
            return;
        }
        if let Some(aria) = nombre.strip_prefix("aria-") {
            self.aria_nombre(aria, args.get(2), span);
            nodo.attrs.push(AttrPuesto {
                nombre,
                valor: args.get(2).and_then(lit_str),
                entero: None,
                dinamico: false,
                span,
            });
            return;
        }
        if nombre == "role" {
            self.role_call(Some(nodo), args, span);
        }
        let html = nombre_rt(&nombre);
        if es_e13(true, &html) || es_e13(true, &nombre) {
            self.e13(true, &html, span);
            return;
        }
        let conocido = atributo_global(&nombre).is_some()
            || ELEMENTOS.iter().any(|e| atributo_en(e.atributos, &nombre).is_some())
            || nombre == "class"
            || nombre == "id";
        if !conocido && !nodo.custom {
            self.aviso(
                crate::trf!("`{}` no es un atributo de HTML", "`{}` is not an HTML attribute", nombre),
                span,
                crate::i18n::tr("si es un dato propio, empieza el nombre por `data-`", "if it is your own data, start the name with `data-`").to_string(),
            );
            return;
        }
        self.poner_attr(nodo, &nombre, args.get(2), span);
    }

    fn attr_desconocido(&mut self, args: &[Expr], span: Span) {
        let Some(nombre) = args.get(1).and_then(lit_str) else { return };
        if nombre.starts_with("data-") {
            return;
        }
        if let Some(aria) = nombre.strip_prefix("aria-") {
            self.aria_nombre(aria, args.get(2), span);
            return;
        }
        if nombre == "role" {
            self.role_call(None, args, span);
            return;
        }
        let html = nombre_rt(&nombre);
        if es_e13(true, &html) {
            self.e13(true, &html, span);
            return;
        }
        if let Some(v) = args.get(2) {
            self.valor_desconocido(&nombre, Some(v), span);
        }
        let conocido = atributo_global(&nombre).is_some()
            || ELEMENTOS.iter().any(|e| atributo_en(e.atributos, &nombre).is_some());
        if !conocido {
            self.aviso(
                crate::trf!("`{}` no es un atributo de HTML", "`{}` is not an HTML attribute", nombre),
                span,
                crate::i18n::tr("si es un dato propio, empieza el nombre por `data-`", "if it is your own data, start the name with `data-`").to_string(),
            );
        }
    }

    fn aria_call(&mut self, nodo: Option<&Nodo>, args: &[Expr], span: Span) {
        let Some(nom) = args.get(1).and_then(lit_str) else { return };
        self.aria_nombre(&nom, args.get(2), span);
        let _ = nodo;
    }

    fn aria_nombre(&mut self, nom: &str, valor: Option<&Expr>, span: Span) {
        let html = nom.replace('_', "-");
        let Some((_, tipo)) = crate::html::estandar::ARIA.iter().find(|(n, _)| *n == html || *n == nom) else {
            let hint = hints::closest(nom, crate::html::estandar::ARIA.iter().map(|(n, _)| *n))
                .map(|c| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", c))
                .unwrap_or_else(|| crate::i18n::tr("usa un nombre de `html.aria` que exista", "use an existing `html.aria` name").to_string());
            self.error(
                crate::trf!("`{}` no es un atributo aria", "`{}` is not an aria attribute", nom),
                span,
                hint,
            );
            return;
        };
        if let Some(v) = valor {
            self.valor_tipo("", "aria", tipo, v, span, false);
        }
    }

    fn role_call(&mut self, nodo: Option<&Nodo>, args: &[Expr], span: Span) {
        let idx = if args.len() >= 3 { 2 } else { 1 };
        let Some(role) = args.get(idx).and_then(lit_str) else { return };
        for parte in role.split_whitespace() {
            if !ROLES.contains(&parte) {
                let hint = hints::closest(parte, ROLES.iter().copied())
                    .map(|c| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", c))
                    .unwrap_or_else(|| crate::i18n::tr("usa un rol de la lista de HTML", "use a role from the HTML list").to_string());
                self.error(
                    crate::trf!("`{}` no es un rol", "`{}` is not a role", parte),
                    span,
                    hint,
                );
            }
        }
        if let Some(n) = nodo
            && !n.custom
            && n.nombre != "ul"
            && n.nombre != "ol"
            && rol_implicito(&n.nombre) == Some(role.as_str())
        {
            self.aviso(
                crate::trf!("`{}` ya tiene el rol `{}`", "`{}` already has role `{}`", n.nombre, role),
                span,
                crate::i18n::tr("quita `html.role`: sobra", "remove `html.role`: it is redundant").to_string(),
            );
        }
    }

    fn valor_attr(&mut self, el: &str, attr: &Atributo, v: &Expr, span: Span) {
        self.valor_tipo(el, attr.nombre, &attr.tipo, v, span, attr.nombre == "type" && el == "ol");
        if attr.nombre == "id" || matches!(attr.tipo, Tipo::Id) {
            if let Some(s) = lit_str(v)
                && (s.is_empty() || s.chars().any(char::is_whitespace))
            {
                self.error(
                    crate::trf!("`{}` no puede estar vacío ni llevar espacios", "`{}` cannot be empty or contain spaces", attr.nombre),
                    span,
                    crate::i18n::tr("escribe un nombre sin espacios", "write a name without spaces").to_string(),
                );
            }
        }
    }

    fn valor_desconocido(&mut self, nombre: &str, valor: Option<&Expr>, span: Span) {
        let Some(v) = valor else { return };
        let tipos: Vec<&Tipo> = ELEMENTOS
            .iter()
            .filter_map(|e| atributo_en(e.atributos, nombre).map(|a| &a.tipo))
            .chain(atributo_global(nombre).map(|a| &a.tipo))
            .collect();
        if tipos.is_empty() {
            return;
        }
        if tipos.iter().all(|t| self.valor_malo(t, v, nombre == "type")) {
            self.valor_tipo("", nombre, tipos[0], v, span, false);
        }
    }

    fn valor_malo(&self, tipo: &Tipo, v: &Expr, tipo_ol: bool) -> bool {
        match tipo {
            Tipo::Uno(_) | Tipo::Varios(_) | Tipo::UnoOPropio(_) => {
                let Some(s) = lit_str(v) else { return false };
                if s.is_empty() {
                    return false;
                }
                !lista_ok(tipo, &s, tipo_ol)
            }
            Tipo::Entero(min, max) => lit_int(v).is_some_and(|n| n < *min as i64 || n > *max as i64),
            Tipo::Url(true) => lit_str(v).is_some_and(|s| s.is_empty()),
            Tipo::Id => lit_str(v).is_some_and(|s| s.is_empty() || s.chars().any(char::is_whitespace)),
            Tipo::Idioma => lit_str(v).is_some_and(|s| !s.is_empty() && !idioma_ok(&s)),
            Tipo::Destino => lit_str(v).is_some_and(|s| s.starts_with('_') && !destino_ok(&s)),
            Tipo::TextoEntero => lit_str(v).is_some_and(|s| !entero_txt(&s)),
            Tipo::TextoDecimal | Tipo::Decimal => {
                lit_str(v).is_some_and(|s| !decimal_txt(&s)) && lit_float(v).is_none() && lit_int(v).is_none()
            }
            _ => false,
        }
    }

    fn valor_tipo(&mut self, el: &str, attr: &str, tipo: &Tipo, v: &Expr, span: Span, tipo_ol: bool) {
        self.valor_partes(el, attr, tipo, lit_str(v).as_deref(), lit_int(v), span, tipo_ol, false);
    }

    fn valor_partes(
        &mut self,
        el: &str,
        attr: &str,
        tipo: &Tipo,
        texto: Option<&str>,
        entero: Option<i64>,
        span: Span,
        tipo_ol: bool,
        pagina: bool,
    ) {
        match tipo {
            Tipo::Uno(ops) | Tipo::Varios(ops) | Tipo::UnoOPropio(ops) => {
                let Some(s) = texto else { return };
                if s.is_empty() && vacio_ok(attr) {
                    return;
                }
                if !lista_ok(tipo, s, tipo_ol) {
                    let hint = hints::closest(s, ops.iter().copied())
                        .map(|c| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", c))
                        .unwrap_or_else(|| crate::trf!("valores: {}", "values: {}", ops.join(", ")));
                    let msg = if el.is_empty() {
                        crate::trf!("`{}` no es un valor de `{}`", "`{}` is not a value of `{}`", s, attr)
                    } else {
                        crate::trf!(
                            "`{}` no es un valor de `{}` en `{}`",
                            "`{}` is not a value of `{}` on `{}`",
                            s,
                            attr,
                            el
                        )
                    };
                    self.error(msg, span, hint);
                }
            }
            Tipo::Entero(min, max) => {
                let n = if pagina {
                    match texto {
                        Some(s) if entero_txt(s) => s.parse::<i64>().ok(),
                        Some(_) => {
                            self.error(
                                crate::trf!("`{}` no es un número entero", "`{}` is not an integer", texto.unwrap_or("")),
                                span,
                                crate::trf!("escribe un entero de {} a {}", "write an integer from {} to {}", min, max),
                            );
                            return;
                        }
                        None => entero,
                    }
                } else {
                    entero
                };
                if let Some(n) = n
                    && (n < *min as i64 || n > *max as i64)
                {
                    self.error(
                        crate::trf!("el número {} no vale: tiene que estar entre {} y {}", "the number {} is not valid: it must be between {} and {}", n, min, max),
                        span,
                        crate::trf!("escribe un entero de {} a {}", "write an integer from {} to {}", min, max),
                    );
                }
            }
            Tipo::Bool if pagina => {}
            Tipo::Url(true) => {
                if texto.is_some_and(|s| s.is_empty()) {
                    self.error(
                        crate::i18n::tr("la dirección no puede estar vacía", "the address cannot be empty").to_string(),
                        span,
                        crate::i18n::tr("escribe una dirección, o no pongas el atributo", "write an address, or leave the attribute out").to_string(),
                    );
                }
            }
            Tipo::Idioma => {
                if let Some(s) = texto {
                    if s.is_empty() && attr == "lang" {
                        return;
                    }
                    if s.is_empty() || !idioma_ok(s) {
                        self.error(
                            crate::trf!("`{}` no es un idioma", "`{}` is not a language", s),
                            span,
                            crate::i18n::tr("escribe algo como `es` o `es-MX`", "write something like `en` or `en-US`").to_string(),
                        );
                    }
                }
            }
            Tipo::Destino => {
                if let Some(s) = texto
                    && s.starts_with('_')
                    && !destino_ok(s)
                {
                    self.error(
                        crate::trf!("`{}` no es un destino", "`{}` is not a target", s),
                        span,
                        crate::i18n::tr("usa `_blank`, `_self`, `_parent` o `_top`", "use `_blank`, `_self`, `_parent` or `_top`").to_string(),
                    );
                }
            }
            Tipo::TextoEntero => {
                if let Some(s) = texto
                    && !entero_txt(s)
                {
                    self.error(
                        crate::trf!("`{}` no es un número entero", "`{}` is not an integer", s),
                        span,
                        crate::i18n::tr("escribe un número, como `\"2\"`", "write a number, like `\"2\"`").to_string(),
                    );
                }
            }
            Tipo::TextoDecimal => {
                if let Some(s) = texto
                    && !decimal_txt(s)
                {
                    self.error(
                        crate::trf!("`{}` no es un número", "`{}` is not a number", s),
                        span,
                        crate::i18n::tr("escribe un número, como `\"0.5\"`", "write a number, like `\"0.5\"`").to_string(),
                    );
                }
            }
            _ => {}
        }
    }

    fn e5(&mut self, el: &str, span: Span) {
        self.error(
            crate::trf!("`{}` no admite contenido", "`{}` cannot have content", el),
            span,
            crate::i18n::tr("quita `html.text` o `html.children`", "remove `html.text` or `html.children`").to_string(),
        );
    }

    fn e1(&mut self, el: &str, attr: &str, span: Span) {
        let mut quienes: Vec<&str> = ELEMENTOS
            .iter()
            .filter(|e| atributo_en(e.atributos, attr).is_some())
            .map(|e| e.nombre)
            .collect();
        if atributo_global(attr).is_some() {
            quienes = ELEMENTOS.iter().map(|e| e.nombre).collect();
        }
        let lista = quienes.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
        self.error(
            crate::trf!("`{}` no es un atributo de `{}`", "`{}` is not an attribute of `{}`", attr, el),
            span,
            if lista.is_empty() {
                crate::i18n::tr("quita ese atributo", "remove that attribute").to_string()
            } else {
                crate::trf!("lo tienen {}", "it is on {}", lista)
            },
        );
    }

    fn e11(&mut self, span: Span) {
        self.error(
            crate::i18n::tr("`text` y `children` no pueden ir en la misma cadena", "`text` and `children` cannot be in the same chain").to_string(),
            span,
            crate::i18n::tr("deja solo uno: el segundo sustituye al primero", "keep only one: the second replaces the first").to_string(),
        );
    }

    fn a5(&mut self, nombre: &str, span: Span) {
        self.aviso(
            crate::trf!("`{}` está dos veces en la misma cadena", "`{}` is twice in the same chain", nombre),
            span,
            crate::i18n::tr("quita el primero: no se usa", "remove the first one: it is unused").to_string(),
        );
    }

    fn poner_hijos(&mut self, padre: &Nodo, _span: Span) {
        self.revisar_hijos(padre, None, padre.nombre == "form");
        let mut ramas = vec![Vec::new()];
        ids_nodo(padre, &mut ramas);
        for rama in ramas {
            let mut vistos: HashMap<String, Span> = HashMap::new();
            for (id, sp) in rama {
                if vistos.contains_key(&id) {
                    self.error(
                        crate::trf!("hay dos elementos con `id` `{}`", "two elements have `id` `{}`", id),
                        sp,
                        crate::i18n::tr("cambia uno de los dos `id`", "change one of the two `id`s").to_string(),
                    );
                } else {
                    vistos.insert(id, sp);
                }
            }
        }
    }

    fn revisar_hijos(&mut self, padre: &Nodo, abuelo: Option<&Nodo>, bajo_form: bool) {
        let bajo_form = bajo_form || padre.nombre == "form";
        let hijos = hijos_planos(&padre.hijos);
        self.e8(padre);
        for h in &hijos {
            match h {
                Hijo::Texto(t, _) => {
                    if t.as_ref().is_some_and(|s| s.chars().all(char::is_whitespace)) {
                        continue;
                    }
                    if !padre.custom && !texto_cabe(padre, abuelo) {
                        // el texto no tiene span propio útil; no inventar
                    }
                }
                Hijo::Elem(n) => {
                    if self.pagina {
                        self.ruta_vista = n.ruta.clone();
                    }
                    self.e6(padre, n, abuelo);
                    self.e7(padre, n);
                    let mut n2 = (**n).clone();
                    self.terminar(&mut n2, Some(padre), bajo_form);
                    if n2.nombre == "button" && bajo_form && !n2.tiene("type") && !n2.attr_dinamico {
                        self.aviso(
                            crate::i18n::tr("`button` sin `type` dentro de `form` envía el formulario", "`button` without `type` inside `form` submits the form").to_string(),
                            n2.span,
                            crate::i18n::tr("pon `html.type(_, \"button\")` si no debe enviarlo", "set `html.type(_, \"button\")` if it should not submit").to_string(),
                        );
                    }
                    if n.nombre == padre.nombre && false {
                        let _ = abuelo;
                    }
                    let next_abuelo = if elemento(&padre.nombre).is_some_and(|e| e.contenido.transparente) {
                        abuelo.or(Some(padre))
                    } else {
                        Some(padre)
                    };
                    if n2.hijos_puestos {
                        self.revisar_hijos(&n2, next_abuelo, bajo_form);
                    }
                }
            }
        }
    }

    fn e6(&mut self, padre: &Nodo, hijo: &Nodo, abuelo: Option<&Nodo>) {
        if padre.custom {
            return;
        }
        if hijo.custom {
            if cabe_custom(padre) || padre_transparente_ok(padre, abuelo) {
                return;
            }
            self.msg_e6(&hijo.nombre, &padre.nombre, hijo.span, padre);
            return;
        }
        let Some(pel) = elemento(&padre.nombre) else { return };
        if pel.contenido.transparente {
            if pel.contenido.etiquetas.contains(&hijo.nombre.as_str()) {
                return;
            }
            if let Some(ab) = abuelo {
                self.e6(ab, hijo, None);
            }
            return;
        }
        if hijo_cabe(pel, hijo) {
            return;
        }
        self.msg_e6(&hijo.nombre, &padre.nombre, hijo.span, padre);
    }

    fn msg_e6(&mut self, hijo: &str, padre: &str, span: Span, p: &Nodo) {
        let hint = pista_e6(p);
        self.error(
            crate::trf!("`{}` no puede ir dentro de `{}`", "`{}` cannot go inside `{}`", hijo, padre),
            span,
            hint,
        );
    }

    fn e7(&mut self, padre: &Nodo, hijo: &Nodo) {
        let Some(pel) = elemento(&padre.nombre) else { return };
        let mut ruta = vec![padre.nombre.clone()];
        self.busca_e7(pel, hijo, &mut ruta);
    }

    fn busca_e7(&mut self, anc: &crate::html::Elemento, n: &Nodo, ruta: &mut Vec<String>) {
        ruta.push(if n.custom { n.nombre.clone() } else { n.nombre.clone() });
        if !n.custom {
            if anc.prohibe_etiquetas.contains(&n.nombre.as_str()) {
                self.msg_e7(n, anc.nombre, ruta);
            } else if anc.prohibe & INTERACTIVO != 0 && es_interactivo(n) {
                self.msg_e7(n, anc.nombre, ruta);
            } else if let Some(el) = elemento(&n.nombre)
                && anc.prohibe & el.categorias != 0
                && anc.prohibe & INTERACTIVO == 0
            {
                self.msg_e7(n, anc.nombre, ruta);
            }
        }
        for h in hijos_planos(&n.hijos) {
            if let Hijo::Elem(c) = h {
                self.busca_e7(anc, &c, ruta);
            }
        }
        ruta.pop();
    }

    fn msg_e7(&mut self, n: &Nodo, anc: &str, ruta: &[String]) {
        if self.pagina {
            self.ruta_vista = n.ruta.clone();
        }
        self.error(
            crate::trf!("`{}` no puede estar dentro de `{}`", "`{}` cannot be inside `{}`", n.nombre, anc),
            n.span,
            crate::trf!("está dentro de `{}`", "it is inside `{}`", ruta.join(" > ")),
        );
    }

    /// Orden y cantidad. Un hijo que sale de un `if` o que no se conoce puede ser cualquiera: con
    /// alguno así, solo se mira lo que es seguro entre los demás.
    fn e8(&mut self, padre: &Nodo) {
        let Some(el) = elemento(&padre.nombre) else { return };
        if !padre.hijos_completos {
            return;
        }
        let entera = padre.hijos.iter().all(|f| matches!(f, Forma::Elemento(_) | Forma::Texto(_)));
        let seguros: Vec<Rc<Nodo>> = padre
            .hijos
            .iter()
            .filter_map(|f| match f {
                Forma::Elemento(n) if n.nombre != "template" => Some(n.clone()),
                _ => None,
            })
            .collect();
        let sitios = |x: &str| -> Vec<usize> {
            seguros.iter().enumerate().filter(|(_, n)| !n.custom && n.nombre == x).map(|(i, _)| i).collect()
        };
        match el.orden {
            Orden::Libre => {}
            Orden::Primero(x, oblig) => match sitios(x)[..] {
                [] if oblig && entera => self.error(
                    crate::trf!("`{}` necesita `{}` al principio", "`{}` needs `{}` at the start", padre.nombre, x),
                    padre.span,
                    crate::trf!("añade `tag.{}()` como primer hijo", "add `tag.{}()` as the first child", x),
                ),
                [] | [0] => {}
                [_, otro, ..] => self.e8_sobra(padre, &seguros[otro]),
                [i] => self.error_en(
                    &seguros[i],
                    crate::trf!("`{}` tiene que ir el primero en `{}`", "`{}` must come first in `{}`", x, padre.nombre),
                    crate::trf!("pon `{}` delante de los demás hijos", "put `{}` before the other children", x),
                ),
            },
            Orden::Extremo(x) => match sitios(x)[..] {
                [_, otro, ..] => self.e8_sobra(padre, &seguros[otro]),
                [i] if entera && i != 0 && i + 1 != seguros.len() => self.error_en(
                    &seguros[i],
                    crate::trf!("`{}` tiene que ir al principio o al final de `{}`", "`{}` must go at the start or the end of `{}`", x, padre.nombre),
                    crate::i18n::tr("muévelo al principio o al final", "move it to the start or the end").to_string(),
                ),
                _ => {}
            },
            Orden::Pasos(pasos) if entera => self.e8_pasos(padre, &seguros, pasos),
            Orden::Pasos(pasos) => {
                let mut ultimo = 0;
                for (i, n) in seguros.iter().enumerate() {
                    let suyos: Vec<usize> = (0..pasos.len()).filter(|&p| pasos[p].0.contains(&n.nombre.as_str())).collect();
                    // `p` puede ir en dos sitios de `hgroup`: no dice nada del orden.
                    let [paso] = suyos[..] else { continue };
                    let repetido = pasos[paso].1.max(pasos[paso].2) == 1
                        && seguros[..i].iter().any(|m| pasos[paso].0.contains(&m.nombre.as_str()));
                    if repetido {
                        return self.e8_sobra(padre, n);
                    }
                    if paso < ultimo {
                        return self.e8_sitio(padre, n);
                    }
                    ultimo = paso;
                }
            }
        }
    }

    fn error_en(&mut self, n: &Nodo, texto: String, nota: String) {
        if self.pagina {
            self.ruta_vista = n.ruta.clone();
        }
        self.error(texto, n.span, nota);
    }

    fn e8_sobra(&mut self, padre: &Nodo, n: &Nodo) {
        self.error_en(
            n,
            crate::trf!("solo puede haber un `{}` en `{}`", "there can be only one `{}` in `{}`", n.nombre, padre.nombre),
            crate::i18n::tr("quita el que sobra", "remove the extra one").to_string(),
        );
    }

    fn e8_sitio(&mut self, padre: &Nodo, n: &Nodo) {
        self.error_en(
            n,
            crate::trf!("`{}` no puede ir aquí en `{}`", "`{}` cannot go here in `{}`", n.nombre, padre.nombre),
            crate::i18n::tr("revisa el orden de los hijos", "check the order of the children").to_string(),
        );
    }

    fn e8_pasos(&mut self, padre: &Nodo, hijos: &[Rc<Nodo>], pasos: &[(&[&str], u8, u8)]) {
        let mut i = 0;
        for &(tags, min, max) in pasos {
            let desde = i;
            while i < hijos.len() && paso_ok(tags, &hijos[i].nombre) {
                if max != 0 && i - desde >= max as usize {
                    return self.e8_sobra(padre, &hijos[i]);
                }
                i += 1;
            }
            if i - desde < min as usize {
                // Si el que falta está más adelante, el problema es lo que tiene delante.
                if hijos[i..].iter().any(|h| paso_ok(tags, &h.nombre)) {
                    return self.e8_sitio(padre, &hijos[i]);
                }
                return self.error(
                    crate::trf!("a `{}` le falta `{}`", "`{}` is missing `{}`", padre.nombre, tags.join("`, `")),
                    padre.span,
                    crate::i18n::tr("añádelo entre sus hijos", "add it to its children").to_string(),
                );
            }
        }
        if i < hijos.len() {
            self.e8_sitio(padre, &hijos[i]);
        }
    }

    fn terminar(&mut self, nodo: &mut Nodo, padre: Option<&Nodo>, bajo_form: bool) {
        if nodo.revisado {
            return;
        }
        if !nodo.terminado() && padre.is_none() {
            return;
        }
        nodo.revisado = true;
        if self.pagina {
            self.ruta_vista = nodo.ruta.clone();
        }
        if nodo.custom {
            return;
        }
        let Some(el) = elemento(&nodo.nombre) else { return };
        self.e9_e10(nodo, padre, el);
        if self.pagina {
            return;
        }
        // A1 A2 A3 A6
        if nodo.nombre == "a" && !nodo.tiene("href") && !nodo.attr_dinamico {
            self.aviso(
                crate::i18n::tr("`a` sin `href` no es un enlace: no se puede pulsar con el teclado", "`a` without `href` is not a link: it cannot be reached with the keyboard").to_string(),
                nodo.span,
                crate::i18n::tr("añade `html.href(_, …)`; para una acción, usa `tag.button()`", "add `html.href(_, …)`; for an action, use `tag.button()`").to_string(),
            );
        }
        if (nodo.nombre == "img" || nodo.nombre == "area") && !nodo.tiene("alt") && !nodo.attr_dinamico {
            self.aviso(
                crate::trf!("a `{}` le falta `alt`", "`{}` is missing `alt`", nodo.nombre),
                nodo.span,
                crate::i18n::tr("describe la imagen con `html.alt(_, …)`, o pon `\"\"` si es decorativa", "describe the image with `html.alt(_, …)`, or set `\"\"` if it is decorative").to_string(),
            );
        }
        if nodo.nombre == "iframe" && !nodo.tiene("title") && !nodo.attr_dinamico {
            self.aviso(
                crate::i18n::tr("a `iframe` le falta `title`", "`iframe` is missing `title`").to_string(),
                nodo.span,
                crate::i18n::tr("pon un `html.title(_, …)` que diga qué hay dentro", "set `html.title(_, …)` saying what is inside").to_string(),
            );
        }
        if nodo.nombre == "optgroup" && !nodo.tiene("label") && !nodo.attr_dinamico {
            self.aviso(
                crate::i18n::tr("a `optgroup` le falta `label`", "`optgroup` is missing `label`").to_string(),
                nodo.span,
                crate::i18n::tr("pon `html.label(_, …)` con el nombre del grupo", "set `html.label(_, …)` with the group name").to_string(),
            );
        }
        if matches!(nodo.nombre.as_str(), "a" | "button" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
            && vacio_contenido(nodo)
            && !nodo.tiene("aria-label")
            && !nodo.tiene("aria-labelledby")
            && !nodo.tiene("title")
            && !nodo.attr_dinamico
        {
            self.aviso(
                crate::trf!("`{}` está vacío", "`{}` is empty", nodo.nombre),
                nodo.span,
                crate::i18n::tr("pon texto, hijos, o `html.aria(_, \"label\", …)`", "add text, children, or `html.aria(_, \"label\", …)`").to_string(),
            );
        }
        let _ = bajo_form;
    }

    fn e9_e10(&mut self, nodo: &Nodo, padre: Option<&Nodo>, el: &crate::html::Elemento) {
        // E9
        if nodo.nombre == "source" {
            let falta = match padre.map(|p| p.nombre.as_str()) {
                Some("picture") if !nodo.tiene("srcset") && !nodo.attr_dinamico => Some("srcset"),
                Some("audio" | "video") if !nodo.tiene("src") && !nodo.attr_dinamico => Some("src"),
                Some(_) => None,
                None if !nodo.tiene("src") && !nodo.tiene("srcset") && !nodo.attr_dinamico => Some("src"),
                None => None,
            };
            if let Some(a) = falta {
                self.e9(&nodo.nombre, a, nodo.span);
            }
        } else {
            for grupo in el.exige {
                if grupo.iter().all(|a| !nodo.tiene(a)) && !nodo.attr_dinamico {
                    self.e9(&nodo.nombre, grupo[0], nodo.span);
                }
            }
        }
        // E10
        let tipo_in = tipo_input(nodo);
        for a in &nodo.attrs {
            let def = atributo_en(el.atributos, &a.nombre).or_else(|| atributo_global(&a.nombre));
            let Some(def) = def else { continue };
            if !def.solo_con.is_empty() && def.solo_con.iter().any(|s| !nodo.tiene(s)) && !nodo.attr_dinamico {
                self.error(
                    crate::trf!("`{}` no puede ir en `{}` sin `{}`", "`{}` cannot go on `{}` without `{}`", a.nombre, nodo.nombre, def.solo_con[0]),
                    a.span,
                    crate::trf!("añade `html.{}(_, …)`", "add `html.{}(_, …)`", nombre_rt(def.solo_con[0])),
                );
            }
            if !def.tipos_input.is_empty()
                && let Some(t) = tipo_in.as_deref()
                && !def.tipos_input.contains(&t)
            {
                self.error(
                    crate::trf!("`{}` no vale en `input` de tipo `{}`", "`{}` is not valid on `input` of type `{}`", a.nombre, t),
                    a.span,
                    crate::trf!("usa un `type` como `{}`", "use a `type` such as `{}`", def.tipos_input[0]),
                );
            }
        }
    }

    fn e9(&mut self, el: &str, attr: &str, span: Span) {
        self.error(
            crate::trf!("a `{}` le falta `{}`", "`{}` is missing `{}`", el, attr),
            span,
            crate::trf!("añade `html.{}(_, …)`", "add `html.{}(_, …)`", nombre_rt(attr)),
        );
    }
}

fn sale(b: &Block) -> bool {
    b.stmts.iter().any(|s| matches!(s, Stmt::Return { .. } | Stmt::Break(_)))
        || b.tail.as_ref().is_some_and(|t| matches!(t.kind, ExprKind::Panic { .. }))
}

fn sale_expr(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Panic { .. } => true,
        ExprKind::Block(b) => sale(b),
        ExprKind::If { then_branch, else_branch, .. } => {
            sale(then_branch) && else_branch.as_ref().is_some_and(|e| sale_expr(e))
        }
        _ => false,
    }
}

fn binds(p: &Pattern, scope: &mut HashMap<String, Forma>) {
    match p {
        Pattern::Bind(n) => {
            scope.insert(n.clone(), Forma::Desconocida);
        }
        Pattern::Enum { subpats, .. } | Pattern::Or(subpats) => {
            for s in subpats {
                binds(s, scope);
            }
        }
        _ => {}
    }
}

fn unir(fs: Vec<Forma>) -> Forma {
    let fs: Vec<Forma> = fs.into_iter().filter(|f| !matches!(f, Forma::Desconocida)).collect();
    match fs.len() {
        0 => Forma::Desconocida,
        1 => fs.into_iter().next().unwrap(),
        _ => Forma::Una(fs),
    }
}

fn nodos_de_lista(f: Option<&Forma>) -> Vec<Rc<Nodo>> {
    match f {
        Some(Forma::Lista(xs, _)) | Some(Forma::Una(xs)) => xs.iter().flat_map(nodos_de).collect(),
        Some(other) => nodos_de(other),
        None => Vec::new(),
    }
}

fn nodos_de(f: &Forma) -> Vec<Rc<Nodo>> {
    match f {
        Forma::Elemento(n) => vec![n.clone()],
        Forma::Una(xs) => xs.iter().flat_map(nodos_de).collect(),
        _ => Vec::new(),
    }
}

fn lista_hijos(f: &Forma) -> (Vec<Forma>, bool) {
    match f {
        Forma::Lista(xs, c) => (xs.clone(), *c),
        Forma::Una(xs) => {
            let mut all = Vec::new();
            for x in xs {
                let (h, _) = lista_hijos(x);
                all.extend(h);
            }
            (all, false)
        }
        _ => (Vec::new(), false),
    }
}

enum Hijo {
    Texto(Option<String>, Span),
    Elem(Rc<Nodo>),
}

fn hijos_planos(fs: &[Forma]) -> Vec<Hijo> {
    let mut out = Vec::new();
    for f in fs {
        match f {
            Forma::Texto(t) => out.push(Hijo::Texto(t.clone(), Span::dummy())),
            Forma::Elemento(n) => out.push(Hijo::Elem(n.clone())),
            Forma::Una(xs) | Forma::Lista(xs, _) => out.extend(hijos_planos(xs)),
            Forma::Desconocida => {}
        }
    }
    out
}

fn concat_listas(fs: Vec<Forma>) -> Forma {
    let mut items = Vec::new();
    let mut c = true;
    for f in fs {
        match f {
            Forma::Lista(xs, k) => {
                items.extend(xs);
                c &= k;
            }
            _ => return Forma::Desconocida,
        }
    }
    Forma::Lista(items, c)
}

fn add_lista(lista: Forma, elem: Forma) -> Forma {
    match lista {
        Forma::Lista(mut xs, c) => {
            xs.push(elem);
            Forma::Lista(xs, c)
        }
        _ => Forma::Lista(vec![elem], false),
    }
}

fn conserva_elems(f: Forma) -> Forma {
    match f {
        Forma::Lista(xs, _) => Forma::Lista(xs, false),
        other => other,
    }
}

fn nombre_corto(n: &str) -> &str {
    n.rsplit("__").next().unwrap_or(n).trim_start_matches("rt ")
}

fn attr_de_fn(member: &str) -> Option<String> {
    let html = html_attr(member);
    if atributo_global(&html).is_some()
        || ELEMENTOS.iter().any(|e| atributo_en(e.atributos, &html).is_some())
        || html == "class"
    {
        Some(html)
    } else {
        None
    }
}

fn atributo_en<'a>(attrs: &'a [Atributo], nombre: &str) -> Option<&'a Atributo> {
    attrs.iter().find(|a| a.nombre == nombre)
}

fn lit_str(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Str(s) => Some(s.clone()),
        _ => None,
    }
}

fn lit_int(e: &Expr) -> Option<i64> {
    match &e.kind {
        ExprKind::Int(n, _) => Some(*n),
        ExprKind::Unary(UnaryOp::Neg, inner) => lit_int(inner).map(|n| -n),
        _ => None,
    }
}

fn lit_float(e: &Expr) -> Option<f64> {
    match &e.kind {
        ExprKind::Float(n, _) => Some(*n),
        ExprKind::Unary(UnaryOp::Neg, inner) => lit_float(inner).map(|n| -n),
        ExprKind::Int(n, _) => Some(*n as f64),
        _ => None,
    }
}

fn lit_bool(e: &Expr) -> Option<bool> {
    match &e.kind {
        ExprKind::Bool(b) => Some(*b),
        _ => None,
    }
}

fn lista_ok(tipo: &Tipo, s: &str, tipo_ol: bool) -> bool {
    match tipo {
        Tipo::Uno(ops) => ops.iter().any(|o| eq_val(o, s, tipo_ol)),
        Tipo::Varios(ops) => s.split_whitespace().all(|w| ops.iter().any(|o| eq_val(o, w, false))),
        Tipo::UnoOPropio(ops) => s.starts_with("--") || ops.iter().any(|o| eq_val(o, s, false)),
        _ => true,
    }
}

fn eq_val(a: &str, b: &str, sensible: bool) -> bool {
    if sensible { a == b } else { a.eq_ignore_ascii_case(b) }
}

fn vacio_ok(attr: &str) -> bool {
    matches!(attr, "crossorigin" | "popover" | "preload" | "download")
}

fn idioma_ok(s: &str) -> bool {
    let mut parts = s.split('-');
    let Some(prim) = parts.next() else { return false };
    if !(2..=3).contains(&prim.len()) || !prim.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|p| (2..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn destino_ok(s: &str) -> bool {
    matches!(s, "_blank" | "_self" | "_parent" | "_top")
}

fn entero_txt(s: &str) -> bool {
    let t = s.strip_prefix('-').unwrap_or(s);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

fn decimal_txt(s: &str) -> bool {
    s.parse::<f64>().is_ok()
}

fn rol_implicito(el: &str) -> Option<&'static str> {
    Some(match el {
        "nav" => "navigation",
        "main" => "main",
        "aside" => "complementary",
        "button" => "button",
        "table" => "table",
        "tr" => "row",
        "form" => "form",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "article" => "article",
        "dialog" => "dialog",
        "hr" => "separator",
        "progress" => "progressbar",
        "meter" => "meter",
        "output" => "status",
        "textarea" => "textbox",
        "option" => "option",
        "search" => "search",
        "figure" => "figure",
        "li" => "listitem",
        _ => return None,
    })
}

fn hijo_cabe(padre: &crate::html::Elemento, hijo: &Nodo) -> bool {
    let Some(h) = elemento(&hijo.nombre) else { return true };
    if !h.padres.is_empty() && !h.padres.contains(&padre.nombre) {
        return false;
    }
    if padre.contenido.etiquetas.contains(&hijo.nombre.as_str()) {
        return true;
    }
    h.categorias & padre.contenido.categorias != 0
}

fn cabe_custom(padre: &Nodo) -> bool {
    elemento(&padre.nombre).is_some_and(|e| e.contenido.categorias & (FRASE | FLUJO) != 0 || e.contenido.transparente)
}

fn padre_transparente_ok(padre: &Nodo, abuelo: Option<&Nodo>) -> bool {
    elemento(&padre.nombre).is_some_and(|e| e.contenido.transparente) && abuelo.is_some_and(cabe_custom)
}

fn texto_cabe(padre: &Nodo, abuelo: Option<&Nodo>) -> bool {
    if padre.custom {
        return true;
    }
    let Some(el) = elemento(&padre.nombre) else { return true };
    if el.contenido.texto {
        return true;
    }
    el.contenido.transparente && abuelo.is_some_and(|a| texto_cabe(a, None))
}

fn pista_e6(p: &Nodo) -> String {
    let Some(el) = elemento(&p.nombre) else {
        return crate::i18n::tr("cambia el elemento de fuera o el de dentro", "change the outer or the inner element").to_string();
    };
    if el.contenido.categorias & FRASE != 0 {
        crate::trf!("`{}` admite texto y elementos como `span`, `a` o `strong`; usa `div` en lugar de `{}`", "`{}` accepts text and elements such as `span`, `a` or `strong`; use `div` instead of `{}`", p.nombre, p.nombre)
    } else if el.contenido.categorias & FLUJO != 0 {
        crate::trf!("`{}` admite elementos de flujo, como `p` o `div`", "`{}` accepts flow elements, such as `p` or `div`", p.nombre)
    } else if !el.contenido.etiquetas.is_empty() {
        crate::trf!("dentro de `{}` van {}", "inside `{}` go {}", p.nombre, el.contenido.etiquetas.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", "))
    } else {
        crate::i18n::tr("cambia el elemento de fuera o el de dentro", "change the outer or the inner element").to_string()
    }
}

fn es_interactivo(n: &Nodo) -> bool {
    let Some(el) = elemento(&n.nombre) else { return false };
    if el.categorias & INTERACTIVO == 0 {
        return false;
    }
    if el.interactivo_si.is_empty() {
        return true;
    }
    if el.interactivo_si == "!hidden" {
        return match n.attr("type") {
            Some(a) if a.dinamico => false,
            Some(a) => a.valor.as_deref() != Some("hidden"),
            None => true,
        };
    }
    match n.attr(el.interactivo_si) {
        Some(a) if a.dinamico => false,
        Some(a) => a.valor.as_deref() != Some("") || a.entero.is_some() || !a.dinamico,
        None => false,
    }
}

fn tipo_input(n: &Nodo) -> Option<String> {
    if n.nombre != "input" {
        return None;
    }
    match n.attr("type") {
        Some(a) if a.dinamico => None,
        Some(a) => a.valor.clone(),
        None => Some("text".into()),
    }
}

fn hay_desconocido(fs: &[Forma]) -> bool {
    fs.iter().any(|f| match f {
        Forma::Desconocida => true,
        Forma::Una(xs) | Forma::Lista(xs, _) => hay_desconocido(xs),
        _ => false,
    })
}

fn vacio_contenido(n: &Nodo) -> bool {
    if n.hijos_puestos {
        if !n.hijos_completos || hay_desconocido(&n.hijos) {
            return false;
        }
        let hs = hijos_planos(&n.hijos);
        return hs.iter().all(|h| match h {
            Hijo::Texto(t, _) => t.as_ref().is_some_and(|s| s.is_empty()),
            Hijo::Elem(_) => false,
        });
    }
    if n.texto {
        if n.texto_dinamico {
            return false;
        }
        return n.texto_val.as_ref().is_some_and(|s| s.is_empty());
    }
    true
}

fn ids_nodo(n: &Nodo, ramas: &mut Vec<Vec<(String, Span)>>) {
    if let Some(a) = n.attr("id")
        && let Some(v) = &a.valor
    {
        for r in ramas.iter_mut() {
            r.push((v.clone(), a.span));
        }
    }
    ids_formas(&n.hijos, ramas);
}

fn ids_formas(fs: &[Forma], ramas: &mut Vec<Vec<(String, Span)>>) {
    for f in fs {
        match f {
            Forma::Elemento(n) => ids_nodo(n, ramas),
            Forma::Una(xs) => {
                let base = ramas.clone();
                let mut out = Vec::new();
                for x in xs {
                    let mut copia = base.clone();
                    ids_formas(std::slice::from_ref(x), &mut copia);
                    out.extend(copia);
                }
                *ramas = out;
            }
            Forma::Lista(xs, _) => ids_formas(xs, ramas),
            _ => {}
        }
    }
}

fn paso_ok(tags: &[&str], nombre: &str) -> bool {
    tags.contains(&"*") || tags.contains(&nombre)
}

// Silencia avisos de constantes de categoría usadas solo en tablas.
const _: u16 = FLUJO;

fn nota_ruta(http: &str, ruta: &str) -> String {
    let sitio = crate::trf!("está en `{}`", "is at `{}`", ruta);
    if http.is_empty() || http == "/" {
        sitio
    } else {
        format!("{http}: {sitio}")
    }
}

fn attr_en_tabla(nombre: &str) -> bool {
    atributo_global(nombre).is_some()
        || ELEMENTOS.iter().any(|e| atributo_en(e.atributos, nombre).is_some())
        || nombre == "class"
        || nombre == "id"
        || nombre == "role"
}

fn attr_rt(nombre: &str) -> bool {
    nombre.starts_with("--") || nombre.starts_with("data-")
}

/// Comprueba E1 a E10, E12 y E14 sobre la página ya dibujada.
pub(crate) fn comprobar_pagina(formas: &[Forma], http: &str) -> Vec<AvisoPagina> {
    let prog = Program {
        module_name: None,
        items: Vec::new(),
        module_aliases: HashMap::new(),
        std_files: HashSet::new(),
    };
    let mut diags = Diagnostics::new();
    let mut c = Comp {
        prog: &prog,
        diags: &mut diags,
        funcs: HashMap::new(),
        formas: HashMap::new(),
        haciendo: HashSet::new(),
        scopes: Vec::new(),
        rets: Vec::new(),
        vistos: HashSet::new(),
        pagina: true,
        http: http.to_string(),
        ruta_vista: String::new(),
        salida: Vec::new(),
    };
    let mut ramas = vec![Vec::new()];
    for f in formas {
        c.pagina_forma(f, None, false, &mut Vec::new());
        ids_formas(std::slice::from_ref(f), &mut ramas);
    }
    for rama in ramas {
        let mut vistos: HashMap<String, String> = HashMap::new();
        for (id, sp) in rama {
            let ruta = ruta_de_span(&formas, sp).unwrap_or_default();
            if vistos.contains_key(&id) {
                c.ruta_vista = ruta;
                c.error(
                    crate::trf!("hay dos elementos con `id` `{}`", "two elements have `id` `{}`", id),
                    sp,
                    crate::i18n::tr("cambia uno de los dos `id`", "change one of the two `id`s").to_string(),
                );
            } else {
                vistos.insert(id, ruta);
            }
        }
    }
    c.salida
}

fn ruta_de_span(formas: &[Forma], sp: Span) -> Option<String> {
    for f in formas {
        if let Some(r) = ruta_forma(f, sp) {
            return Some(r);
        }
    }
    None
}

fn ruta_forma(f: &Forma, sp: Span) -> Option<String> {
    match f {
        Forma::Elemento(n) => {
            if n.attr("id").is_some_and(|a| a.span == sp) {
                return Some(n.ruta.clone());
            }
            ruta_de_span(
                &n.hijos,
                sp,
            )
        }
        Forma::Una(xs) | Forma::Lista(xs, _) => ruta_de_span(xs, sp),
        _ => None,
    }
}

impl Comp<'_> {
    fn pagina_forma(&mut self, f: &Forma, padre: Option<&Nodo>, bajo_form: bool, ruta: &mut Vec<String>) {
        match f {
            Forma::Elemento(n) => self.pagina_nodo(n, padre, bajo_form, ruta),
            Forma::Una(xs) | Forma::Lista(xs, _) => {
                for x in xs {
                    self.pagina_forma(x, padre, bajo_form, ruta);
                }
            }
            _ => {}
        }
    }

    fn pagina_nodo(&mut self, n: &Nodo, padre: Option<&Nodo>, bajo_form: bool, ruta: &mut Vec<String>) {
        if n.nombre == "svg" || n.nombre == "math" {
            return;
        }
        ruta.push(n.nombre.clone());
        let mut nodo = n.clone();
        nodo.ruta = ruta.join(" > ");
        nodo.hijos_puestos = true;
        nodo.hijos_completos = true;
        if !nodo.texto && nodo.texto_val.as_ref().is_some_and(|s| !s.is_empty()) {
            nodo.texto = true;
        }
        self.ruta_vista = nodo.ruta.clone();
        self.pagina_attrs(&nodo);
        if elemento(&nodo.nombre).is_some_and(|e| e.vacio)
            && !nodo.custom
            && (nodo.texto || nodo.hijos.iter().any(|h| !matches!(h, Forma::Texto(Some(s)) if s.chars().all(char::is_whitespace))))
        {
            self.e5(&nodo.nombre, nodo.span);
        }
        if padre.is_some() {
            // El padre ya aplicó E6 y E7 al recorrer a sus hijos.
        } else {
            self.terminar(&mut nodo, None, bajo_form);
        }
        if let Some(p) = padre {
            self.e6(p, &nodo, None);
            self.e7(p, &nodo);
            self.terminar(&mut nodo, Some(p), bajo_form);
        }
        let next_form = bajo_form || nodo.nombre == "form";
        self.e8(&nodo);
        for h in &nodo.hijos {
            self.pagina_forma(h, Some(&nodo), next_form, ruta);
        }
        ruta.pop();
    }

    fn pagina_attrs(&mut self, nodo: &Nodo) {
        if nodo.custom {
            for a in &nodo.attrs {
                if a.nombre.starts_with("aria-") {
                    self.aria_pagina(&a.nombre[5..], a.valor.as_deref(), a.span);
                } else if a.nombre == "role" {
                    self.role_pagina(nodo, a.valor.as_deref(), a.span);
                } else if let (Some(attr), Some(v)) = (atributo_global(&a.nombre), a.valor.as_deref()) {
                    self.valor_partes(&nodo.nombre, attr.nombre, &attr.tipo, Some(v), a.entero, a.span, false, true);
                    self.id_pagina(attr, v, a.span);
                }
            }
            return;
        }
        let Some(el) = elemento(&nodo.nombre) else { return };
        for a in &nodo.attrs {
            if attr_rt(&a.nombre) {
                continue;
            }
            if a.nombre.starts_with("aria-") {
                self.aria_pagina(&a.nombre[5..], a.valor.as_deref(), a.span);
                continue;
            }
            if a.nombre == "role" {
                self.role_pagina(nodo, a.valor.as_deref(), a.span);
                continue;
            }
            if atributo_en(el.atributos, &a.nombre).is_none() && atributo_global(&a.nombre).is_none() {
                if attr_en_tabla(&a.nombre) {
                    self.e1(&nodo.nombre, &a.nombre, a.span);
                }
                continue;
            }
            let attr = atributo_en(el.atributos, &a.nombre).or_else(|| atributo_global(&a.nombre));
            if let (Some(attr), Some(v)) = (attr, a.valor.as_deref()) {
                self.valor_partes(el.nombre, attr.nombre, &attr.tipo, Some(v), a.entero, a.span, attr.nombre == "type" && el.nombre == "ol", true);
                self.id_pagina(attr, v, a.span);
            }
        }
    }

    fn id_pagina(&mut self, attr: &Atributo, v: &str, span: Span) {
        if (attr.nombre == "id" || matches!(attr.tipo, Tipo::Id))
            && (v.is_empty() || v.chars().any(char::is_whitespace))
        {
            self.error(
                crate::trf!("`{}` no puede estar vacío ni llevar espacios", "`{}` cannot be empty or contain spaces", attr.nombre),
                span,
                crate::i18n::tr("escribe un nombre sin espacios", "write a name without spaces").to_string(),
            );
        }
    }

    fn aria_pagina(&mut self, nom: &str, valor: Option<&str>, span: Span) {
        let html = nom.replace('_', "-");
        let Some((_, tipo)) = crate::html::estandar::ARIA.iter().find(|(n, _)| *n == html || *n == nom) else {
            let hint = hints::closest(nom, crate::html::estandar::ARIA.iter().map(|(n, _)| *n))
                .map(|c| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", c))
                .unwrap_or_else(|| crate::i18n::tr("usa un nombre de `html.aria` que exista", "use an existing `html.aria` name").to_string());
            self.error(
                crate::trf!("`{}` no es un atributo aria", "`{}` is not an aria attribute", nom),
                span,
                hint,
            );
            return;
        };
        if let Some(v) = valor {
            self.valor_partes("", "aria", tipo, Some(v), v.parse().ok(), span, false, true);
        }
    }

    fn role_pagina(&mut self, nodo: &Nodo, role: Option<&str>, span: Span) {
        let Some(role) = role else { return };
        for parte in role.split_whitespace() {
            if !crate::html::estandar::ROLES.contains(&parte) {
                let hint = hints::closest(parte, crate::html::estandar::ROLES.iter().copied())
                    .map(|c| crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", c))
                    .unwrap_or_else(|| crate::i18n::tr("usa un rol de la lista de HTML", "use a role from the HTML list").to_string());
                self.error(
                    crate::trf!("`{}` no es un rol", "`{}` is not a role", parte),
                    span,
                    hint,
                );
            }
        }
        let _ = nodo;
    }
}

/// Texto de los avisos, para `stderr`.
pub fn texto_avisos(avisos: &[AvisoPagina]) -> String {
    let mut out = String::new();
    for a in avisos {
        let msg = if a.veces > 1 {
            crate::trf!("{} ({} veces)", "{} ({} times)", a.mensaje, a.veces)
        } else {
            a.mensaje.clone()
        };
        out.push_str(&format!(
            "{}: {}\n{}: {}\n",
            crate::i18n::tr("aviso", "warning"),
            msg,
            crate::i18n::tr("nota", "note"),
            a.nota
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostics;
    use crate::loader;

    fn revisar(src: &str) -> Vec<Diagnostic> {
        let mut diags = Diagnostics::new();
        let (prog, _) = loader::load_program_from_str("t.rt", src, None, &mut diags);
        comprobar(&prog, &mut diags);
        diags.into_items()
    }

    fn html(body: &str) -> String {
        format!("module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nimport \"std/list\"\nimport \"std/ui\"\n{body}\n")
    }

    fn tiene(ds: &[Diagnostic], trozo: &str, line: u32) -> bool {
        ds.iter().any(|d| d.message.contains(trozo) && d.span.line == line)
    }

    fn ninguno(ds: &[Diagnostic], trozo: &str) -> bool {
        ds.iter().all(|d| !d.message.contains(trozo))
    }

    #[test]
    fn e01_atributo_ajeno() {
        let mal = html("fn f() -> VNode {\n    tag.span() |> html.href(_, \"/\")\n}");
        let ds = revisar(&mal);
        assert!(tiene(&ds, "no es un atributo de `span`", 7), "{ds:?}");
        assert!(ds.iter().any(|d| d.hint.as_deref().is_some_and(|h| h.contains("`a`"))), "{ds:?}");
        let bien = html("fn f() -> VNode {\n    tag.a() |> html.href(_, \"/\")\n}");
        assert!(ninguno(&revisar(&bien), "no es un atributo"), "{:?}", revisar(&bien));
    }

    #[test]
    fn e02_valor_fuera_de_lista() {
        let mal = html("fn f() -> VNode {\n    tag.input() |> html.type(_, \"emial\")\n}");
        let ds = revisar(&mal);
        assert!(tiene(&ds, "no es un valor de `type` en `input`", 7), "{ds:?}");
        let bien = html("fn f() -> VNode {\n    tag.input() |> html.type(_, \"email\")\n}");
        assert!(ninguno(&revisar(&bien), "no es un valor de `type`"));
    }

    #[test]
    fn e03_numero_fuera_de_rango() {
        let mal = html("fn f() -> VNode {\n    tag.td() |> html.colspan(_, 0)\n}");
        assert!(tiene(&revisar(&mal), "tiene que estar entre", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.td() |> html.colspan(_, 2)\n}");
        assert!(ninguno(&revisar(&bien), "tiene que estar entre"));
    }

    #[test]
    fn e04_valor_mal_formado() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.id(_, \"\")\n}");
        assert!(tiene(&revisar(&mal), "no puede estar vacío", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.id(_, \"ok\")\n}");
        assert!(ninguno(&revisar(&bien), "no puede estar vacío"));
    }

    #[test]
    fn e05_sin_contenido() {
        let mal = html("fn f() -> VNode {\n    tag.br() |> html.text(_, \"x\")\n}");
        assert!(tiene(&revisar(&mal), "no admite contenido", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.text(_, \"x\")\n}");
        assert!(ninguno(&revisar(&bien), "no admite contenido"));
        let hijo = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.br() |> html.text(_, \"x\")])\n}");
        let ds = revisar(&hijo);
        assert_eq!(ds.iter().filter(|d| d.message.contains("no admite contenido")).count(), 1, "{ds:?}");
    }

    #[test]
    fn e06_hijo_imposible() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.children(_, [\n        tag.div()\n    ])\n}");
        assert!(tiene(&revisar(&mal), "no puede ir dentro de `p`", 8), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.children(_, [\n        tag.span()\n    ])\n}");
        assert!(ninguno(&revisar(&bien), "no puede ir dentro"));
    }

    #[test]
    fn e07_descendiente_prohibido() {
        let mal = html("fn f() -> VNode {\n    tag.a() |> html.href(_, \"/\") |> html.children(_, [\n        tag.div() |> html.children(_, [tag.button() |> html.text(_, \"x\")])\n    ])\n}");
        assert!(tiene(&revisar(&mal), "no puede estar dentro de `a`", 8), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.a() |> html.href(_, \"/\") |> html.children(_, [\n        tag.span() |> html.text(_, \"x\")\n    ])\n}");
        assert!(ninguno(&revisar(&bien), "no puede estar dentro"));
    }

    #[test]
    fn e08_orden() {
        let mal = html("fn f() -> VNode {\n    tag.details() |> html.children(_, [\n        tag.p() |> html.text(_, \"x\"),\n        tag.summary() |> html.text(_, \"s\")\n    ])\n}");
        assert!(tiene(&revisar(&mal), "tiene que ir el primero", 9), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.details() |> html.children(_, [\n        tag.summary() |> html.text(_, \"s\"),\n        tag.p() |> html.text(_, \"x\")\n    ])\n}");
        assert!(ninguno(&revisar(&bien), "tiene que ir el primero"));
    }

    /// Un hijo de un `if`, de un parámetro o de una lista que no se conoce puede ser cualquiera.
    #[test]
    fn e08_con_partes_inciertas_no_inventa() {
        let bien = html(
            r#"fn cond(a: bool, n: VNode, mas: fn(VNode) -> VNode, hijos: [VNode]) -> VNode { tag.div() |> html.children(_, [
 tag.picture() |> html.children(_, [tag.source() |> html.srcset(_, "x"), n]),
 tag.picture() |> html.children(_, [tag.source() |> html.srcset(_, "x"), if a { tag.img() |> html.src(_, "a") |> html.alt(_, "") } else { tag.img() |> html.src(_, "b") |> html.alt(_, "") }]),
 tag.picture() |> html.children(_, [tag.img() |> html.src(_, "a") |> html.alt(_, "") |> mas(_)]),
 tag.details() |> html.children(_, [n, tag.p() |> html.text(_, "x")]),
 tag.details() |> html.children(_, [if a { tag.summary() |> html.text(_, "x") } else { tag.summary() |> html.text(_, "y") }, tag.p() |> html.text(_, "x")]),
 tag.details() |> html.children(_, hijos),
 tag.figure() |> html.children(_, [n, tag.figcaption() |> html.text(_, "x")]),
 tag.hgroup() |> html.children(_, [match a { true => tag.h1() |> html.text(_, "x"), false => tag.h2() |> html.text(_, "x") }, tag.p() |> html.text(_, "x")]),
 tag.table() |> html.children(_, [n, tag.tbody() |> html.children(_, [tag.tr() |> html.children(_, [n])])]),
 tag.table() |> html.children(_, [if a { tag.thead() |> html.children(_, []) } else { tag.caption() |> html.text(_, "x") }, tag.tbody() |> html.children(_, [])]),
 tag.img() |> mas(_), tag.a() |> mas(_) |> html.text(_, "x"),
 tag.img() |> html.src(_, if a { "x" } else { "y" }) |> html.alt(_, "${a}"),
 tag.select() |> html.value(_, "1") |> html.children(_, [tag.option() |> html.value(_, "1") |> html.text(_, "x")]),
 tag.textarea() |> html.value(_, "1"),
]) }
"#,
        );
        assert!(revisar(&bien).is_empty(), "{:?}", revisar(&bien));
        for (hijos, texto) in [
            ("n, tag.caption() |> html.text(_, \"a\"), tag.caption() |> html.text(_, \"b\")", "solo puede haber un `caption`"),
            ("n, tag.tbody() |> html.children(_, []), tag.thead() |> html.children(_, [])", "`thead` no puede ir aquí"),
            ("tag.tbody() |> html.children(_, []), tag.caption() |> html.text(_, \"a\")", "`caption` no puede ir aquí"),
        ] {
            let mal = html(&format!("fn f(n: VNode) -> VNode {{\n    tag.table() |> html.children(_, [{hijos}])\n}}"));
            assert_eq!(revisar(&mal).len(), 1, "{:?}", revisar(&mal));
            assert!(tiene(&revisar(&mal), texto, 7), "{:?}", revisar(&mal));
        }
        let mal = html("fn f() -> VNode {\n    tag.picture() |> html.children(_, [tag.source() |> html.srcset(_, \"x\")])\n}");
        assert!(tiene(&revisar(&mal), "a `picture` le falta `img`", 7), "{:?}", revisar(&mal));
    }

    #[test]
    fn e09_atributo_obligatorio() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.img() |> html.alt(_, \"x\")])\n}");
        assert!(tiene(&revisar(&mal), "le falta", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.img() |> html.src(_, \"a.png\") |> html.alt(_, \"x\")])\n}");
        assert!(ninguno(&revisar(&bien), "le falta"));
    }

    #[test]
    fn e10_atributos_incompatibles() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.a() |> html.target(_, \"_blank\") |> html.text(_, \"x\")])\n}");
        assert!(tiene(&revisar(&mal), "sin `href`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.a() |> html.href(_, \"/\") |> html.target(_, \"_blank\") |> html.text(_, \"x\")])\n}");
        assert!(ninguno(&revisar(&bien), "sin `href`"));
    }

    #[test]
    fn e11_text_y_children() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.text(_, \"a\") |> html.children(_, [])\n}");
        assert!(tiene(&revisar(&mal), "`text` y `children`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.text(_, \"a\")\n}");
        assert!(ninguno(&revisar(&bien), "`text` y `children`"));
    }

    #[test]
    fn e12_id_repetido() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [\n        tag.p() |> html.id(_, \"x\"),\n        tag.p() |> html.id(_, \"x\")\n    ])\n}");
        assert!(tiene(&revisar(&mal), "dos elementos con `id`", 9), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [\n        tag.p() |> html.id(_, \"x\"),\n        tag.p() |> html.id(_, \"y\")\n    ])\n}");
        assert!(ninguno(&revisar(&bien), "dos elementos con `id`"));
    }

    #[test]
    fn e13_nombre_fuera() {
        let mal = html("fn f() -> VNode {\n    tag.center()\n}");
        assert!(tiene(&revisar(&mal), "obsoleta", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div()\n}");
        assert!(ninguno(&revisar(&bien), "obsoleta"));
        let mal2 = html("fn f() -> VNode {\n    tag.p() |> html.align(_, \"x\")\n}");
        assert!(tiene(&revisar(&mal2), "obsoleto", 7), "{:?}", revisar(&mal2));
        let mal3 = html("fn f() -> VNode {\n    tag.p() |> html.attr(_, \"align\", \"x\")\n}");
        assert!(tiene(&revisar(&mal3), "obsoleto", 7), "{:?}", revisar(&mal3));
    }

    #[test]
    fn e14_aria_o_role() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.aria(_, \"expandido\", \"true\")\n}");
        assert!(tiene(&revisar(&mal), "no es un atributo aria", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.aria(_, \"expanded\", \"true\")\n}");
        assert!(ninguno(&revisar(&bien), "no es un atributo aria"));
    }

    #[test]
    fn a01_enlace_sin_href() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.a() |> html.text(_, \"x\")])\n}");
        assert!(tiene(&revisar(&mal), "sin `href`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.a() |> html.href(_, \"/\") |> html.text(_, \"x\")])\n}");
        assert!(ninguno(&revisar(&bien), "sin `href`"));
    }

    #[test]
    fn a02_img_sin_alt() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.img() |> html.src(_, \"a.png\")])\n}");
        assert!(tiene(&revisar(&mal), "le falta `alt`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.img() |> html.src(_, \"a.png\") |> html.alt(_, \"\")])\n}");
        assert!(ninguno(&revisar(&bien), "le falta `alt`"));
    }

    #[test]
    fn a03_iframe_sin_title() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.iframe() |> html.src(_, \"/\")])\n}");
        assert!(tiene(&revisar(&mal), "le falta `title`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.iframe() |> html.src(_, \"/\") |> html.title(_, \"mapa\")])\n}");
        assert!(ninguno(&revisar(&bien), "le falta `title`"));
    }

    #[test]
    fn a04_button_sin_type_en_form() {
        let mal = html("fn f() -> VNode {\n    tag.form() |> html.children(_, [tag.button() |> html.text(_, \"x\")])\n}");
        assert!(tiene(&revisar(&mal), "sin `type`", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.form() |> html.children(_, [tag.button() |> html.type(_, \"button\") |> html.text(_, \"x\")])\n}");
        assert!(ninguno(&revisar(&bien), "sin `type`"));
    }

    #[test]
    fn a05_atributo_repetido() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.title(_, \"a\") |> html.title(_, \"b\")\n}");
        assert!(tiene(&revisar(&mal), "dos veces", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.title(_, \"a\")\n}");
        assert!(ninguno(&revisar(&bien), "dos veces"));
    }

    #[test]
    fn a06_vacio() {
        let mal = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.button()])\n}");
        assert!(tiene(&revisar(&mal), "está vacío", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.div() |> html.children(_, [tag.button() |> html.text(_, \"x\")])\n}");
        assert!(ninguno(&revisar(&bien), "está vacío"));
        let svg = html("fn f() -> VNode {\n    tag.button() |> html.children(_, [ui_el(\"svg\", \"\", [])])\n}");
        assert!(ninguno(&revisar(&svg), "está vacío"), "{:?}", revisar(&svg));
        let din = html("fn enlace(texto: str) -> VNode {\n    tag.a() |> html.text(_, texto)\n}");
        assert!(ninguno(&revisar(&din), "está vacío"), "{:?}", revisar(&din));
    }

    #[test]
    fn a07_tabindex() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.tabindex(_, 3)\n}");
        assert!(tiene(&revisar(&mal), "tabindex", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.tabindex(_, 0)\n}");
        assert!(ninguno(&revisar(&bien), "tabindex"));
    }

    #[test]
    fn a08_role_redundante() {
        let mal = html("fn f() -> VNode {\n    tag.nav() |> html.role(_, \"navigation\")\n}");
        assert!(tiene(&revisar(&mal), "ya tiene el rol", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.nav() |> html.role(_, \"tablist\")\n}");
        assert!(ninguno(&revisar(&bien), "ya tiene el rol"));
    }

    #[test]
    fn a09_attr_desconocido() {
        let mal = html("fn f() -> VNode {\n    tag.p() |> html.attr(_, \"foo\", \"x\")\n}");
        assert!(tiene(&revisar(&mal), "no es un atributo de HTML", 7), "{:?}", revisar(&mal));
        let bien = html("fn f() -> VNode {\n    tag.p() |> html.attr(_, \"data-foo\", \"x\")\n}");
        assert!(ninguno(&revisar(&bien), "no es un atributo de HTML"));
        let custom = html("fn f() -> VNode {\n    tag.custom(\"mi-x\") |> html.attr(_, \"foo\", \"x\")\n}");
        assert!(ninguno(&revisar(&custom), "no es un atributo de HTML"));
    }

    #[test]
    fn nada_sale_dos_veces() {
        let src = html("fn f() -> VNode {\n    tag.span() |> html.href(_, \"/\")\n}");
        let ds = revisar(&src);
        let n = ds.iter().filter(|d| d.message.contains("no es un atributo de `span`")).count();
        assert_eq!(n, 1, "{ds:?}");
    }

    #[test]
    fn programa_correcto_largo() {
        let src = html(
            "fn fila(t: str) -> VNode {\n    tag.li() |> html.text(_, t)\n}\n\
             fn f(ok: bool, xs: [str]) -> VNode {\n\
             \x20   let caja = if ok { tag.p() |> html.text(_, \"a\") } else { tag.span() |> html.text(_, \"b\") }\n\
             \x20   let otro = match ok {\n\
             \x20       true => tag.strong() |> html.text(_, \"c\"),\n\
             \x20       false => tag.em() |> html.text(_, \"d\"),\n\
             \x20   }\n\
             \x20   tag.div() |> html.children(_, [\n\
             \x20       caja,\n\
             \x20       otro,\n\
             \x20       tag.ul() |> html.children(_, list_map(xs, fila)),\n\
             \x20       ui_text(\"e\"),\n\
             \x20       tag.a() |> html.href(_, \"/\") |> html.text(_, \"ir\"),\n\
             \x20       tag.img() |> html.src(_, \"a.png\") |> html.alt(_, \"foto\"),\n\
             \x20   ])\n\
             }",
        );
        let ds = revisar(&src);
        assert!(ds.is_empty(), "{ds:?}");
    }

    #[test]
    fn funcion_se_comprueba_al_colocar() {
        let src = html(
            "fn caja() -> VNode { tag.div() }\n\
             fn f() -> VNode {\n    tag.p() |> html.children(_, [caja()])\n}",
        );
        assert!(tiene(&revisar(&src), "no puede ir dentro de `p`", 6), "{:?}", revisar(&src));
    }

    #[test]
    fn img_completada_despues() {
        let src = html(
            "fn foto() -> VNode { tag.img() }\n\
             fn f() -> VNode {\n    tag.div() |> html.children(_, [foto() |> html.src(_, \"a.png\") |> html.alt(_, \"x\")])\n}",
        );
        let ds = revisar(&src);
        assert!(ds.is_empty(), "{ds:?}");
    }
}
