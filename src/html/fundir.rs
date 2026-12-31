//! Fase 4: una cadena de `std/tag` y `std/html` pasa a un solo `VNode`.

use std::collections::HashSet;

use crate::html::estandar::{ELEMENTOS, EVENTOS, GLOBALES};
use crate::html::{atributo_global, elemento, nombre_rt, Tipo};
use crate::sema::{
    GcPathStep, Intrinsic, StructLayout, Type, TypedBlock, TypedExpr, TypedExprKind, TypedFunc,
    TypedMatchArm, TypedMatchCheck, TypedModule, TypedStmt,
};
use crate::span::Span;

/// Funde las cadenas conocidas. Si el programa no usa `std/tag` ni `std/html`, no hace nada.
pub fn fundir(module: &mut TypedModule) {
    let Some(ctx) = Ctx::nuevo(module) else {
        return;
    };
    let n = module.funcs.len();
    for i in 0..n {
        fundir_func(module, i, &ctx);
    }
}

struct Ctx {
    tag_file: u32,
    html_file: u32,
    vnode: StructLayout,
    vnode_id: u32,
    attr: StructLayout,
    attr_id: u32,
    event: StructLayout,
    event_id: u32,
    ui_text: Option<u32>,
    ui_leaf: Option<u32>,
    ui_el: Option<u32>,
    ui_el_attrs: Option<u32>,
    ui_btn: Option<u32>,
    hoja_attrs: Option<u32>,
    control: Option<u32>,
    con_mandos: Option<u32>,
}

impl Ctx {
    fn nuevo(module: &TypedModule) -> Option<Self> {
        let tag_file = module.funcs.iter().find(|f| f.label == "std_tag_crear" && f.params.len() == 1)?.span.file_id;
        let html_file = module.funcs.iter().find(|f| f.label == "std_html_poner" && f.params.len() == 3)?.span.file_id;
        let (vnode_id, vnode) = struct_por_label(module, "VNode")?;
        let (attr_id, attr) = struct_por_label(module, "Attr")?;
        let (event_id, event) = struct_por_label(module, "UiEvent")?;
        let ui_file = module.funcs.iter().find(|f| f.label == "ui_attr").map(|f| f.span.file_id);
        Some(Self {
            tag_file,
            html_file,
            vnode,
            vnode_id,
            attr,
            attr_id,
            event,
            event_id,
            ui_text: ui_file.and_then(|f| idx_label(module, "ui_text", f)),
            ui_leaf: ui_file.and_then(|f| idx_label(module, "ui_leaf", f)),
            ui_el: ui_file.and_then(|f| idx_label(module, "ui_el", f)),
            ui_el_attrs: ui_file.and_then(|f| idx_label(module, "ui_el_attrs", f)),
            ui_btn: ui_file.and_then(|f| idx_label(module, "ui_btn", f)),
            hoja_attrs: idx_label(module, "hoja_attrs", html_file),
            control: idx_label(module, "control", html_file),
            con_mandos: idx_label(module, "con_mandos", html_file),
        })
    }
}

fn idx_label(module: &TypedModule, label: &str, file: u32) -> Option<u32> {
    module.funcs.iter().enumerate().find(|(_, f)| f.label == label && f.span.file_id == file).map(|(i, _)| module.imports.len() as u32 + i as u32)
}

fn struct_por_label(module: &TypedModule, label: &str) -> Option<(u32, StructLayout)> {
    module
        .structs
        .iter()
        .enumerate()
        .find(|(_, s)| s.label == label)
        .map(|(i, s)| (i as u32, s.clone()))
}

fn fundir_func(module: &mut TypedModule, fi: usize, ctx: &Ctx) {
    let mut body = std::mem::replace(
        &mut module.funcs[fi].body,
        TypedBlock {
            stmts: Vec::new(),
            tail: None,
            ty: Type::Void,
        },
    );
    fundir_block(module, fi, ctx, &mut body);
    module.funcs[fi].body = body;
}

fn fundir_block(module: &mut TypedModule, fi: usize, ctx: &Ctx, b: &mut TypedBlock) {
    let mut stmts = Vec::new();
    for mut s in std::mem::take(&mut b.stmts) {
        match &mut s {
            TypedStmt::LocalSet { value, .. }
            | TypedStmt::GlobalSet { value, .. }
            | TypedStmt::Return(Some(value), _) => {
                fundir_expr(module, fi, ctx, value);
                stmts.push(s);
            }
            TypedStmt::Expr(value) => {
                fundir_expr(module, fi, ctx, value);
                if let Some(inner) = sacar_bloque(value) {
                    stmts.extend(inner.stmts);
                    if let Some(t) = inner.tail {
                        stmts.push(TypedStmt::Expr(*t));
                    }
                } else {
                    stmts.push(s);
                }
            }
            TypedStmt::While { cond, body, .. } => {
                fundir_expr(module, fi, ctx, cond);
                fundir_block(module, fi, ctx, body);
                stmts.push(s);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => stmts.push(s),
        }
    }
    b.stmts = stmts;
    if let Some(t) = &mut b.tail {
        fundir_expr(module, fi, ctx, t);
        while let Some(inner) = sacar_bloque(t) {
            b.stmts.extend(inner.stmts);
            match inner.tail {
                Some(it) => *t = it,
                None => {
                    b.tail = None;
                    break;
                }
            }
        }
    }
}

fn sacar_bloque(e: &mut TypedExpr) -> Option<TypedBlock> {
    if !matches!(e.kind, TypedExprKind::Block(_)) {
        return None;
    }
    let viejo = std::mem::replace(
        e,
        TypedExpr { kind: TypedExprKind::I32Const(0), ty: Type::I32, span: e.span },
    );
    match viejo.kind {
        TypedExprKind::Block(b) => Some(b),
        _ => None,
    }
}

fn fundir_expr(module: &mut TypedModule, fi: usize, ctx: &Ctx, e: &mut TypedExpr) {
    if es_espina(module, ctx, e) {
        fundir_espina(module, fi, ctx, e);
        if let Some(nuevo) = intentar_fundir(module, fi, ctx, e) {
            *e = nuevo;
        }
        return;
    }
    if let TypedExprKind::Call { func_idx, .. } = &e.kind
        && es_html(module, ctx, *func_idx).as_deref() == Some("text_node")
    {
        if let TypedExprKind::Call { args, .. } = &mut e.kind {
            for a in args {
                fundir_expr(module, fi, ctx, a);
            }
        }
        if let Some(nuevo) = intentar_fundir(module, fi, ctx, e) {
            *e = nuevo;
        }
        return;
    }
    match &mut e.kind {
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                fundir_expr(module, fi, ctx, a);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            fundir_expr(module, fi, ctx, callee);
            for a in args {
                fundir_expr(module, fi, ctx, a);
            }
        }
        TypedExprKind::Unary { expr: x, .. }
        | TypedExprKind::Cast { expr: x, .. }
        | TypedExprKind::FieldGet { target: x, .. }
        | TypedExprKind::Assert { cond: x, .. } => fundir_expr(module, fi, ctx, x),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
            fundir_expr(module, fi, ctx, lhs);
            fundir_expr(module, fi, ctx, rhs);
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew { captures: fields, .. } => {
            for (_, _, x) in fields {
                fundir_expr(module, fi, ctx, x);
            }
        }
        TypedExprKind::Match { scrutinee, arms, .. } => {
            fundir_expr(module, fi, ctx, scrutinee);
            for a in arms {
                fundir_expr(module, fi, ctx, &mut a.body);
            }
        }
        TypedExprKind::If { cond, then_branch, else_branch } => {
            fundir_expr(module, fi, ctx, cond);
            fundir_block(module, fi, ctx, then_branch);
            if let Some(eb) = else_branch {
                fundir_expr(module, fi, ctx, eb);
            }
        }
        TypedExprKind::Block(b) => fundir_block(module, fi, ctx, b),
        _ => {}
    }
}

fn es_espina(module: &TypedModule, ctx: &Ctx, e: &TypedExpr) -> bool {
    let TypedExprKind::Call { func_idx, .. } = &e.kind else {
        return false;
    };
    es_tag(module, ctx, *func_idx).is_some()
        || es_html(module, ctx, *func_idx).is_some_and(|n| n != "text_node")
}

fn fundir_espina(module: &mut TypedModule, fi: usize, ctx: &Ctx, e: &mut TypedExpr) {
    let html = match &e.kind {
        TypedExprKind::Call { func_idx, .. } => es_html(module, ctx, *func_idx).is_some(),
        _ => false,
    };
    if html {
        if let TypedExprKind::Call { args, .. } = &mut e.kind {
            if let Some(base) = args.first_mut() {
                if es_espina(module, ctx, base) {
                    fundir_espina(module, fi, ctx, base);
                } else {
                    fundir_expr(module, fi, ctx, base);
                }
            }
            for a in args.iter_mut().skip(1) {
                fundir_expr(module, fi, ctx, a);
            }
        }
    } else if let TypedExprKind::Call { args, .. } = &mut e.kind {
        for a in args {
            fundir_expr(module, fi, ctx, a);
        }
    }
}

fn func_de(module: &TypedModule, func_idx: u32) -> Option<&TypedFunc> {
    let i = func_idx.checked_sub(module.imports.len() as u32)? as usize;
    module.funcs.get(i)
}

fn es_tag(module: &TypedModule, ctx: &Ctx, func_idx: u32) -> Option<String> {
    let f = func_de(module, func_idx)?;
    if f.span.file_id != ctx.tag_file {
        return None;
    }
    if f.label == "custom" || elemento(&f.label).is_some() {
        Some(f.label.clone())
    } else {
        None
    }
}

fn es_html(module: &TypedModule, ctx: &Ctx, func_idx: u32) -> Option<String> {
    let f = func_de(module, func_idx)?;
    if f.span.file_id != ctx.html_file {
        return None;
    }
    if crate::html::nombres_html().iter().any(|n| n == &f.label) {
        Some(f.label.clone())
    } else {
        None
    }
}

fn lit_str(module: &TypedModule, e: &TypedExpr) -> Option<String> {
    match e.kind {
        TypedExprKind::StrPtr(p) => Some(module.string_pool.read(p)),
        _ => None,
    }
}

fn lit_bool(e: &TypedExpr) -> Option<bool> {
    match e.kind {
        TypedExprKind::I32Const(0) if e.ty == Type::Bool => Some(false),
        TypedExprKind::I32Const(1) if e.ty == Type::Bool => Some(true),
        _ => None,
    }
}

fn intentar_fundir(module: &mut TypedModule, fi: usize, ctx: &Ctx, e: &TypedExpr) -> Option<TypedExpr> {
    if let TypedExprKind::Call { func_idx, args } = &e.kind
        && es_html(module, ctx, *func_idx).as_deref() == Some("text_node")
        && args.len() == 1
    {
        return Some(nodo_texto(module, ctx, args[0].clone(), e.span));
    }

    let (base, pasos) = cadena(module, ctx, e)?;
    let inicio = inicio_tag(module, ctx, &base)?;
    let mut estado = Estado::nuevo(inicio, e.span);
    let mut i = 0;
    let mut puestos = HashSet::new();
    while i < pasos.len() {
        if !aplicar(module, fi, ctx, &mut estado, &pasos[i]) {
            break;
        }
        estado.repetido |= !puestos.insert(que_pone(module, &pasos[i]));
        i += 1;
    }
    if i == 0 && pasos.is_empty() {
        // Solo `tag.x()`: también se funde a un `VNode`.
    } else if i == 0 {
        return None;
    }
    let mut vnode = emitir(module, fi, ctx, estado);
    for paso in &pasos[i..] {
        let mut args = vec![vnode];
        args.extend(paso.args.iter().cloned());
        vnode = TypedExpr {
            kind: TypedExprKind::Call { func_idx: paso.func_idx, args },
            ty: Type::Struct(ctx.vnode_id),
            span: paso.span,
        };
    }
    Some(vnode)
}

/// Lo que ocupa un paso: dos con lo mismo se sustituyen. `text` y `children` también.
fn que_pone(module: &TypedModule, paso: &Paso) -> String {
    let nombre = || paso.args.first().and_then(|a| lit_str(module, a)).unwrap_or_default();
    match paso.nombre.as_str() {
        "children" => "text".into(),
        "dataset" => format!("data-{}", nombre()),
        "aria" => format!("aria-{}", nombre()),
        "attr" | "css_var" => nombre(),
        otro => html_de_fn(otro),
    }
}

struct Paso {
    func_idx: u32,
    nombre: String,
    args: Vec<TypedExpr>,
    span: Span,
}

fn cadena(module: &TypedModule, ctx: &Ctx, e: &TypedExpr) -> Option<(TypedExpr, Vec<Paso>)> {
    let TypedExprKind::Call { func_idx, args } = &e.kind else {
        return None;
    };
    if let Some(nombre) = es_html(module, ctx, *func_idx)
        && nombre != "text_node"
        && !args.is_empty()
    {
        let (base, mut pasos) = if let Some(c) = cadena(module, ctx, &args[0]) {
            c
        } else {
            (args[0].clone(), Vec::new())
        };
        pasos.push(Paso {
            func_idx: *func_idx,
            nombre,
            args: args[1..].to_vec(),
            span: e.span,
        });
        return Some((base, pasos));
    }
    if es_tag(module, ctx, *func_idx).is_some() {
        return Some((e.clone(), Vec::new()));
    }
    None
}

struct Inicio {
    tag: String,
    custom_nombre: Option<TypedExpr>,
}

fn inicio_tag(module: &TypedModule, ctx: &Ctx, e: &TypedExpr) -> Option<Inicio> {
    let TypedExprKind::Call { func_idx, args } = &e.kind else {
        return None;
    };
    let label = es_tag(module, ctx, *func_idx)?;
    if label == "custom" {
        let nom = args.first()?;
        let s = lit_str(module, nom)?;
        Some(Inicio { tag: s, custom_nombre: Some(nom.clone()) })
    } else if args.is_empty() {
        Some(Inicio { tag: label, custom_nombre: None })
    } else {
        None
    }
}

enum AttrVal {
    Siempre(TypedExpr),
    Si(TypedExpr),
}

struct AttrHueco {
    nombre: String,
    val: AttrVal,
}

struct Estado {
    tag: String,
    custom: Option<TypedExpr>,
    key: TypedExpr,
    cls: TypedExpr,
    text: TypedExpr,
    value: TypedExpr,
    attrs: Vec<AttrHueco>,
    children: TypedExpr,
    on_click: TypedExpr,
    on_input: TypedExpr,
    on_keydown: TypedExpr,
    on_submit: TypedExpr,
    events: Vec<(TypedExpr, i32, TypedExpr)>,
    escritos: Vec<TypedExpr>,
    /// Algo se puso dos veces: el primer valor no llega al `VNode`, pero sus efectos cuentan.
    repetido: bool,
    span: Span,
}

impl Estado {
    fn nuevo(inicio: Inicio, span: Span) -> Self {
        Self {
            tag: inicio.tag,
            custom: inicio.custom_nombre,
            key: str_lit_placeholder(),
            cls: str_lit_placeholder(),
            text: str_lit_placeholder(),
            value: str_lit_placeholder(),
            attrs: Vec::new(),
            children: TypedExpr {
                kind: TypedExprKind::ListNew { elem_ty: Type::Unknown, elems: Vec::new() },
                ty: Type::List(Box::new(Type::Unknown)),
                span,
            },
            on_click: TypedExpr { kind: TypedExprKind::I32Const(0), ty: Type::I32, span },
            on_input: TypedExpr { kind: TypedExprKind::I32Const(0), ty: Type::I32, span },
            on_keydown: TypedExpr { kind: TypedExprKind::I32Const(0), ty: Type::I32, span },
            on_submit: TypedExpr { kind: TypedExprKind::I32Const(0), ty: Type::I32, span },
            events: Vec::new(),
            escritos: Vec::new(),
            repetido: false,
            span,
        }
    }
}

fn str_lit_placeholder() -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::StrPtr(0),
        ty: Type::Str,
        span: Span::dummy(),
    }
}

fn tipo_de(tag: &str, html: &str) -> Option<&'static Tipo> {
    if let Some(el) = elemento(tag)
        && let Some(a) = el.atributos.iter().find(|a| a.nombre == html)
    {
        return Some(&a.tipo);
    }
    atributo_global(html).map(|a| &a.tipo)
}

fn html_de_fn(rt: &str) -> String {
    rt.replace('_', "-")
}

fn poner(attrs: &mut Vec<AttrHueco>, nombre: String, val: AttrVal) {
    if let Some(h) = attrs.iter_mut().find(|a| a.nombre == nombre) {
        h.val = val;
    } else {
        attrs.push(AttrHueco { nombre, val });
    }
}

fn quitar(attrs: &mut Vec<AttrHueco>, nombre: &str) {
    attrs.retain(|a| a.nombre != nombre);
}

fn aplicar(module: &mut TypedModule, _fi: usize, ctx: &Ctx, st: &mut Estado, paso: &Paso) -> bool {
    let span = paso.span;
    match paso.nombre.as_str() {
        "class" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            st.cls = v.clone();
            true
        }
        "key" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            st.key = v.clone();
            true
        }
        "text" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            st.text = v.clone();
            st.children = lista_vacia_vnode(ctx, span);
            true
        }
        "children" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            st.children = v.clone();
            st.text = str_vacio(module, span);
            true
        }
        "value" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            if matches!(st.tag.as_str(), "input" | "textarea" | "select") {
                st.value = v.clone();
            } else {
                poner(&mut st.attrs, "value".into(), AttrVal::Siempre(v.clone()));
            }
            true
        }
        "role" => {
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            poner(&mut st.attrs, "role".into(), AttrVal::Siempre(v.clone()));
            true
        }
        "dataset" | "aria" => {
            let Some(nom) = paso.args.first().and_then(|a| lit_str(module, a)) else {
                return false;
            };
            let Some(v) = paso.args.get(1) else { return false };
            st.escritos.push(paso.args[0].clone());
            st.escritos.push(v.clone());
            let full = if paso.nombre == "dataset" { format!("data-{nom}") } else { format!("aria-{nom}") };
            poner(&mut st.attrs, full, AttrVal::Siempre(v.clone()));
            true
        }
        "attr" => {
            let Some(nom) = paso.args.first().and_then(|a| lit_str(module, a)) else {
                return false;
            };
            let Some(v) = paso.args.get(1) else { return false };
            st.escritos.push(paso.args[0].clone());
            st.escritos.push(v.clone());
            poner(&mut st.attrs, nom, AttrVal::Siempre(v.clone()));
            true
        }
        "css_var" => {
            let Some(nom) = paso.args.first().and_then(|a| lit_str(module, a)) else {
                return false;
            };
            let Some(v) = paso.args.get(1) else { return false };
            st.escritos.push(paso.args[0].clone());
            st.escritos.push(v.clone());
            if !nom.starts_with("--") {
                return false;
            }
            quitar(&mut st.attrs, &nom);
            st.attrs.push(AttrHueco { nombre: nom, val: AttrVal::Siempre(v.clone()) });
            true
        }
        "on" => {
            let Some(ev) = paso.args.first() else { return false };
            let Some(cb) = paso.args.get(1) else { return false };
            st.escritos.push(ev.clone());
            st.escritos.push(cb.clone());
            st.events.push((ev.clone(), 0, cb.clone()));
            true
        }
        "on_check" => {
            let Some(cb) = paso.args.first() else { return false };
            st.escritos.push(cb.clone());
            let wrap = envolver_check(module, cb.clone(), span);
            let spec = str_de(module, "change", span);
            st.events.push((spec, 0, wrap));
            true
        }
        other if other.starts_with("on_") => {
            let ev = &other[3..];
            let Some(cb) = paso.args.first() else { return false };
            st.escritos.push(cb.clone());
            match ev {
                "click" => st.on_click = some_fn(cb.clone(), span),
                "input" => st.on_input = some_fn(cb.clone(), span),
                "keydown" => st.on_keydown = some_fn(cb.clone(), span),
                "submit" => st.on_submit = some_fn(cb.clone(), span),
                "change" | "keyup" => {
                    let spec = str_de(module, ev, span);
                    st.events.push((spec, 0, cb.clone()));
                }
                "focus" | "blur" => {
                    let wrap = envolver_void(module, cb.clone(), span);
                    let spec = str_de(module, ev, span);
                    st.events.push((spec, 0, wrap));
                }
                "scroll" => {
                    let wrap = envolver_scroll(module, cb.clone(), span);
                    let spec = str_de(module, "scroll", span);
                    st.events.push((spec, 0, wrap));
                }
                _ if EVENTOS.contains(&ev) => {
                    let wrap = envolver_void(module, cb.clone(), span);
                    let spec = str_de(module, ev, span);
                    st.events.push((spec, 0, wrap));
                }
                _ => return false,
            }
            true
        }
        other => {
            let html = html_de_fn(other);
            let Some(tipo) = tipo_attr_fn(other, &html, &st.tag) else {
                return false;
            };
            let Some(v) = paso.args.first() else { return false };
            st.escritos.push(v.clone());
            aplicar_attr(module, st, &html, tipo, v, span)
        }
    }
}

fn tipo_attr_fn(rt: &str, html: &str, tag: &str) -> Option<&'static Tipo> {
    if rt == "class" || rt == "value" {
        return None;
    }
    let conocido = GLOBALES.iter().any(|a| nombre_rt(a.nombre) == rt)
        || ELEMENTOS.iter().any(|e| e.atributos.iter().any(|a| nombre_rt(a.nombre) == rt));
    if !conocido {
        return None;
    }
    tipo_de(tag, html).or_else(|| {
        GLOBALES.iter().find(|a| a.nombre == html).map(|a| &a.tipo).or_else(|| {
            ELEMENTOS.iter().find_map(|e| e.atributos.iter().find(|a| a.nombre == html).map(|a| &a.tipo))
        })
    })
}

fn aplicar_attr(
    module: &mut TypedModule,
    st: &mut Estado,
    html: &str,
    tipo: &Tipo,
    v: &TypedExpr,
    span: Span,
) -> bool {
    match tipo {
        Tipo::Bool => {
            if let Some(b) = lit_bool(v) {
                if b {
                    poner(&mut st.attrs, html.into(), AttrVal::Siempre(str_vacio(module, span)));
                } else {
                    quitar(&mut st.attrs, html);
                }
            } else {
                poner(&mut st.attrs, html.into(), AttrVal::Si(v.clone()));
            }
            true
        }
        Tipo::VerdaderoFalso | Tipo::SiNo | Tipo::Encendido => {
            let val = if let Some(b) = lit_bool(v) {
                let s = match (tipo, b) {
                    (Tipo::VerdaderoFalso, true) => "true",
                    (Tipo::VerdaderoFalso, false) => "false",
                    (Tipo::SiNo, true) => "yes",
                    (Tipo::SiNo, false) => "no",
                    (_, true) => "on",
                    (_, false) => "off",
                };
                str_de(module, s, span)
            } else {
                bool_a_txt(module, tipo, v.clone(), span)
            };
            poner(&mut st.attrs, html.into(), AttrVal::Siempre(val));
            true
        }
        Tipo::Entero(_, _) | Tipo::Decimal => {
            let val = a_texto(module, v.clone(), span);
            poner(&mut st.attrs, html.into(), AttrVal::Siempre(val));
            true
        }
        _ => {
            poner(&mut st.attrs, html.into(), AttrVal::Siempre(v.clone()));
            true
        }
    }
}

fn a_texto(module: &mut TypedModule, v: TypedExpr, span: Span) -> TypedExpr {
    match v.ty {
        Type::Str => v,
        Type::I32 => {
            if let TypedExprKind::I32Const(n) = v.kind {
                str_de(module, &n.to_string(), span)
            } else {
                TypedExpr {
                    kind: TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::IntToStr, args: vec![v] },
                    ty: Type::Str,
                    span,
                }
            }
        }
        Type::F64 => {
            if let TypedExprKind::F64Const(n) = v.kind {
                str_de(module, &n.to_string(), span)
            } else {
                TypedExpr {
                    kind: TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::FloatToStr, args: vec![v] },
                    ty: Type::Str,
                    span,
                }
            }
        }
        Type::F32 => a_texto(
            module,
            TypedExpr {
                kind: TypedExprKind::Cast { expr: Box::new(v), from: Type::F32, to: Type::F64 },
                ty: Type::F64,
                span,
            },
            span,
        ),
        _ => v,
    }
}

fn bool_a_txt(module: &mut TypedModule, tipo: &Tipo, v: TypedExpr, span: Span) -> TypedExpr {
    let (t, f) = match tipo {
        Tipo::SiNo => ("yes", "no"),
        Tipo::Encendido => ("on", "off"),
        _ => ("true", "false"),
    };
    TypedExpr {
        kind: TypedExprKind::If {
            cond: Box::new(v),
            then_branch: TypedBlock {
                stmts: Vec::new(),
                tail: Some(Box::new(str_de(module, t, span))),
                ty: Type::Str,
            },
            else_branch: Some(Box::new(str_de(module, f, span))),
        },
        ty: Type::Str,
        span,
    }
}

fn emitir(module: &mut TypedModule, fi: usize, ctx: &Ctx, mut st: Estado) -> TypedExpr {
    let span = st.span;
    if matches!(st.key.kind, TypedExprKind::StrPtr(0)) && st.key.span.start == 0 {
        st.key = str_vacio(module, span);
    }
    if matches!(st.cls.kind, TypedExprKind::StrPtr(0)) && st.cls.span.file_id == 0 && st.cls.span.start == 0 {
        st.cls = str_vacio(module, span);
    }
    if matches!(st.text.kind, TypedExprKind::StrPtr(0)) && st.text.span.file_id == 0 && st.text.span.start == 0 {
        st.text = str_vacio(module, span);
    }
    if matches!(st.value.kind, TypedExprKind::StrPtr(0)) && st.value.span.file_id == 0 && st.value.span.start == 0 {
        st.value = str_vacio(module, span);
    }
    if matches!(st.children.ty, Type::List(ref t) if **t == Type::Unknown) {
        st.children = lista_vacia_vnode(ctx, span);
    }
    if es_none_placeholder(&st.on_click) {
        st.on_click = none_opt(module, Type::Fn { params: vec![], ret: Box::new(Type::Void) }, span);
    }
    if es_none_placeholder(&st.on_input) {
        st.on_input = none_opt(module, Type::Fn { params: vec![Type::Str], ret: Box::new(Type::Void) }, span);
    }
    if es_none_placeholder(&st.on_keydown) {
        st.on_keydown = none_opt(module, Type::Fn { params: vec![Type::Str], ret: Box::new(Type::Void) }, span);
    }
    if es_none_placeholder(&st.on_submit) {
        st.on_submit = none_opt(module, Type::Fn { params: vec![], ret: Box::new(Type::Void) }, span);
    }

    let mut previos = Vec::new();
    for e in por_guardar(&st) {
        let idx = alloc_local(module, fi, e.ty.clone(), "__fundir");
        sustituir_estado(&mut st, &e, idx);
        previos.push(TypedStmt::LocalSet { idx, span: e.span, value: e });
    }

    if let Some(nom) = &st.custom
        && let Some(s) = lit_str(module, nom)
        && !s.contains('-')
    {
        let msg = mensaje(module, "el nombre de un elemento propio lleva un guion");
        previos.push(TypedStmt::Expr(TypedExpr {
            kind: TypedExprKind::Panic { msg, line: span.line, col: span.col },
            ty: Type::Never,
            span,
        }));
    }

    let tag = if let Some(n) = st.custom.clone() { n } else { str_de(module, &st.tag, span) };
    let (attrs, attr_prev) = emitir_attrs(module, fi, ctx, &st.attrs, span);
    previos.extend(attr_prev);
    let events = emitir_events(module, ctx, &st.events, span);

    let vnode = emitir_nodo(module, ctx, tag, st.key, st.cls, st.text, st.value, attrs, st.children, st.on_click, st.on_input, st.on_keydown, st.on_submit, events, span);
    if previos.is_empty() {
        vnode
    } else {
        TypedExpr {
            kind: TypedExprKind::Block(TypedBlock {
                stmts: previos,
                tail: Some(Box::new(vnode)),
                ty: Type::Struct(ctx.vnode_id),
            }),
            ty: Type::Struct(ctx.vnode_id),
            span,
        }
    }
}

fn es_none_placeholder(e: &TypedExpr) -> bool {
    matches!(e.kind, TypedExprKind::I32Const(0)) && e.ty == Type::I32
}

/// Los valores que hay que calcular antes, en el orden escrito: el `VNode` lee sus campos en el
/// orden de la declaración, no en el de la cadena, y un valor sustituido no llega a él.
fn por_guardar(st: &Estado) -> Vec<TypedExpr> {
    let efectos = st.escritos.iter().filter(|e| tiene_efectos(e)).count();
    if efectos == 0 {
        return Vec::new();
    }
    let guardar: Vec<TypedExpr> =
        st.escritos.iter().filter(|e| tiene_efectos(e) || puede_cambiar(e, &st.escritos)).cloned().collect();
    if guardar.len() < 2 && !st.repetido { Vec::new() } else { guardar }
}

/// ¿Lee una variable que otro valor de la cadena podría cambiar?
fn puede_cambiar(e: &TypedExpr, escritos: &[TypedExpr]) -> bool {
    match &e.kind {
        TypedExprKind::GlobalGet(_) => true,
        TypedExprKind::LocalGet(idx) => escritos.iter().any(|x| asigna(x, *idx)),
        TypedExprKind::Unary { expr: x, .. } | TypedExprKind::Cast { expr: x, .. } => puede_cambiar(x, escritos),
        TypedExprKind::Binary { lhs, rhs, .. } => puede_cambiar(lhs, escritos) || puede_cambiar(rhs, escritos),
        _ => false,
    }
}

/// ¿Es un bloque que cambia esa variable?
fn asigna(e: &TypedExpr, idx: u32) -> bool {
    let bloque = |b: &TypedBlock| {
        b.stmts.iter().any(|s| matches!(s, TypedStmt::LocalSet { idx: i, .. } if *i == idx))
            || b.tail.as_ref().is_some_and(|t| asigna(t, idx))
    };
    match &e.kind {
        TypedExprKind::Block(b) => bloque(b),
        TypedExprKind::If { then_branch, else_branch, .. } => {
            bloque(then_branch) || else_branch.as_ref().is_some_and(|x| asigna(x, idx))
        }
        TypedExprKind::Match { arms, .. } => arms.iter().any(|a| asigna(&a.body, idx)),
        _ => false,
    }
}

fn tiene_efectos(e: &TypedExpr) -> bool {
    if crate::opt::is_pure_expr(e) {
        return false;
    }
    !matches!(
        e.kind,
        TypedExprKind::StrPtr(_)
            | TypedExprKind::I32Const(_)
            | TypedExprKind::I64Const(_)
            | TypedExprKind::F32Const(_)
            | TypedExprKind::F64Const(_)
            | TypedExprKind::ClosureNew { .. }
    )
}

fn sustituir_estado(st: &mut Estado, orig: &TypedExpr, idx: u32) {
    let loc = TypedExpr { kind: TypedExprKind::LocalGet(idx), ty: orig.ty.clone(), span: orig.span };
    sustituir(&mut st.key, orig, &loc);
    sustituir(&mut st.cls, orig, &loc);
    sustituir(&mut st.text, orig, &loc);
    sustituir(&mut st.value, orig, &loc);
    sustituir(&mut st.children, orig, &loc);
    sustituir(&mut st.on_click, orig, &loc);
    sustituir(&mut st.on_input, orig, &loc);
    sustituir(&mut st.on_keydown, orig, &loc);
    sustituir(&mut st.on_submit, orig, &loc);
    if let Some(c) = &mut st.custom {
        sustituir(c, orig, &loc);
    }
    for a in &mut st.attrs {
        match &mut a.val {
            AttrVal::Siempre(v) | AttrVal::Si(v) => sustituir(v, orig, &loc),
        }
    }
    for (spec, _, cb) in &mut st.events {
        sustituir(spec, orig, &loc);
        sustituir(cb, orig, &loc);
    }
}

fn sustituir(e: &mut TypedExpr, orig: &TypedExpr, loc: &TypedExpr) {
    if exprs_iguales(e, orig) {
        *e = loc.clone();
        return;
    }
    match &mut e.kind {
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                sustituir(a, orig, loc);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            sustituir(callee, orig, loc);
            for a in args {
                sustituir(a, orig, loc);
            }
        }
        TypedExprKind::Unary { expr: x, .. }
        | TypedExprKind::Cast { expr: x, .. }
        | TypedExprKind::FieldGet { target: x, .. }
        | TypedExprKind::Assert { cond: x, .. } => sustituir(x, orig, loc),
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
            sustituir(lhs, orig, loc);
            sustituir(rhs, orig, loc);
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew { captures: fields, .. } => {
            for (_, _, x) in fields {
                sustituir(x, orig, loc);
            }
        }
        TypedExprKind::Match { scrutinee, arms, .. } => {
            sustituir(scrutinee, orig, loc);
            for a in arms {
                sustituir(&mut a.body, orig, loc);
            }
        }
        TypedExprKind::If { cond, then_branch, else_branch } => {
            sustituir(cond, orig, loc);
            if let Some(t) = &mut then_branch.tail {
                sustituir(t, orig, loc);
            }
            if let Some(eb) = else_branch {
                sustituir(eb, orig, loc);
            }
        }
        TypedExprKind::Block(b) => {
            if let Some(t) = &mut b.tail {
                sustituir(t, orig, loc);
            }
        }
        _ => {}
    }
}

fn exprs_iguales(a: &TypedExpr, b: &TypedExpr) -> bool {
    a.span == b.span && a.ty == b.ty && std::mem::discriminant(&a.kind) == std::mem::discriminant(&b.kind) && match (&a.kind, &b.kind) {
        (TypedExprKind::LocalGet(x), TypedExprKind::LocalGet(y)) => x == y,
        (TypedExprKind::StrPtr(x), TypedExprKind::StrPtr(y)) => x == y,
        (TypedExprKind::Call { func_idx: x, .. }, TypedExprKind::Call { func_idx: y, .. }) => x == y,
        _ => a.span == b.span,
    }
}

fn emitir_attrs(
    module: &mut TypedModule,
    fi: usize,
    ctx: &Ctx,
    attrs: &[AttrHueco],
    span: Span,
) -> (TypedExpr, Vec<TypedStmt>) {
    let dinamico = attrs.iter().any(|a| matches!(a.val, AttrVal::Si(_)));
    if !dinamico {
        let elems = attrs
            .iter()
            .map(|a| {
                let val = match &a.val {
                    AttrVal::Siempre(v) => v.clone(),
                    AttrVal::Si(_) => unreachable!(),
                };
                attr_new(module, ctx, &a.nombre, val, span)
            })
            .collect();
        return (
            TypedExpr {
                kind: TypedExprKind::ListNew { elem_ty: Type::Struct(ctx.attr_id), elems },
                ty: Type::List(Box::new(Type::Struct(ctx.attr_id))),
                span,
            },
            Vec::new(),
        );
    }
    let list_ty = Type::List(Box::new(Type::Struct(ctx.attr_id)));
    let idx = alloc_local(module, fi, list_ty.clone(), "attrs");
    let mut stmts = vec![TypedStmt::LocalSet {
        idx,
        value: TypedExpr {
            kind: TypedExprKind::ListNew { elem_ty: Type::Struct(ctx.attr_id), elems: Vec::new() },
            ty: list_ty.clone(),
            span,
        },
        span,
    }];
    let lista = || TypedExpr { kind: TypedExprKind::LocalGet(idx), ty: list_ty.clone(), span };
    for a in attrs {
        match &a.val {
            AttrVal::Siempre(v) => {
                stmts.push(TypedStmt::Expr(push(lista(), attr_new(module, ctx, &a.nombre, v.clone(), span), span)));
            }
            AttrVal::Si(cond) => {
                let vacio = str_vacio(module, span);
                stmts.push(TypedStmt::Expr(TypedExpr {
                    kind: TypedExprKind::If {
                        cond: Box::new(cond.clone()),
                        then_branch: TypedBlock {
                            stmts: vec![TypedStmt::Expr(push(
                                lista(),
                                attr_new(module, ctx, &a.nombre, vacio, span),
                                span,
                            ))],
                            tail: None,
                            ty: Type::Void,
                        },
                        else_branch: None,
                    },
                    ty: Type::Void,
                    span,
                }));
            }
        }
    }
    (lista(), stmts)
}

fn emitir_events(module: &mut TypedModule, ctx: &Ctx, events: &[(TypedExpr, i32, TypedExpr)], span: Span) -> TypedExpr {
    if events.is_empty() {
        return none_opt(module, Type::List(Box::new(Type::Struct(ctx.event_id))), span);
    }
    let elems = events
        .iter()
        .map(|(spec, flags, cb)| event_new(module, ctx, spec.clone(), *flags, cb.clone(), span))
        .collect();
    let lista = TypedExpr {
        kind: TypedExprKind::ListNew { elem_ty: Type::Struct(ctx.event_id), elems },
        ty: Type::List(Box::new(Type::Struct(ctx.event_id))),
        span,
    };
    some_val(lista, span)
}

fn llamada(idx: u32, args: Vec<TypedExpr>, ty: Type, span: Span) -> TypedExpr {
    TypedExpr { kind: TypedExprKind::Call { func_idx: idx, args }, ty, span }
}

fn es_str_vacio(module: &TypedModule, e: &TypedExpr) -> bool {
    lit_str(module, e).as_deref() == Some("")
}

fn lista_vacia(e: &TypedExpr) -> bool {
    matches!(&e.kind, TypedExprKind::ListNew { elems, .. } if elems.is_empty())
}

fn es_none(e: &TypedExpr) -> bool {
    matches!(e.ty, Type::Option(_)) && matches!(e.kind, TypedExprKind::I32Const(_))
}

fn emitir_nodo(
    module: &mut TypedModule,
    ctx: &Ctx,
    tag: TypedExpr,
    key: TypedExpr,
    cls: TypedExpr,
    text: TypedExpr,
    value: TypedExpr,
    attrs: TypedExpr,
    children: TypedExpr,
    on_click: TypedExpr,
    on_input: TypedExpr,
    on_keydown: TypedExpr,
    on_submit: TypedExpr,
    events: TypedExpr,
    span: Span,
) -> TypedExpr {
    let ty = Type::Struct(ctx.vnode_id);
    let key_vacia = es_str_vacio(module, &key);
    let text_vacio = es_str_vacio(module, &text);
    let value_vacio = es_str_vacio(module, &value);
    let tag_vacio = es_str_vacio(module, &tag);
    let cls_vacia = es_str_vacio(module, &cls);
    let sin_attrs = lista_vacia(&attrs);
    let sin_hijos = lista_vacia(&children);
    let sin_mando = es_none(&on_click) && es_none(&on_input) && es_none(&on_keydown) && es_none(&on_submit) && es_none(&events);

    let tag_boton = lit_str(module, &tag).as_deref() == Some("button");
    if tag_boton && key_vacia && value_vacio && sin_attrs && sin_hijos
        && !es_none(&on_click) && es_none(&on_input) && es_none(&on_keydown) && es_none(&on_submit) && es_none(&events)
        && let (Some(idx), TypedExprKind::TagNew { fields, .. }) = (ctx.ui_btn, &on_click.kind)
        && let Some((_, _, cb)) = fields.first()
    {
        return llamada(idx, vec![cls, text, cb.clone()], ty, span);
    }

    let base = if key_vacia && value_vacio && sin_mando {
        if tag_vacio && cls_vacia && sin_attrs && sin_hijos
            && let Some(idx) = ctx.ui_text
        {
            Some(llamada(idx, vec![text.clone()], ty.clone(), span))
        } else if sin_attrs && sin_hijos && !text_vacio
            && let Some(idx) = ctx.ui_leaf
        {
            Some(llamada(idx, vec![tag.clone(), cls.clone(), text.clone()], ty.clone(), span))
        } else if sin_attrs && text_vacio
            && let Some(idx) = ctx.ui_el
        {
            Some(llamada(idx, vec![tag.clone(), cls.clone(), children.clone()], ty.clone(), span))
        } else if text_vacio
            && let Some(idx) = ctx.ui_el_attrs
        {
            Some(llamada(idx, vec![tag.clone(), cls.clone(), attrs.clone(), children.clone()], ty.clone(), span))
        } else if sin_hijos && !text_vacio
            && let Some(idx) = ctx.hoja_attrs
        {
            Some(llamada(idx, vec![tag.clone(), cls.clone(), text.clone(), attrs.clone()], ty.clone(), span))
        } else {
            None
        }
    } else if key_vacia && text_vacio && sin_hijos && sin_mando && !value_vacio
        && let Some(idx) = ctx.control
    {
        Some(llamada(idx, vec![tag.clone(), cls.clone(), value.clone(), attrs.clone()], ty.clone(), span))
    } else {
        None
    };

    if let Some(n) = base {
        return n;
    }

    if key_vacia && !sin_mando
        && let Some(idx) = ctx.con_mandos
    {
        let none_c = none_opt(module, Type::Fn { params: vec![], ret: Box::new(Type::Void) }, span);
        let none_s = none_opt(module, Type::Fn { params: vec![Type::Str], ret: Box::new(Type::Void) }, span);
        let none_e = none_opt(module, Type::List(Box::new(Type::Struct(ctx.event_id))), span);
        let nucleo = emitir_nodo(
            module,
            ctx,
            tag,
            key,
            cls,
            text,
            value,
            attrs,
            children,
            none_c.clone(),
            none_s.clone(),
            none_s,
            none_c,
            none_e,
            span,
        );
        return llamada(idx, vec![nucleo, on_click, on_input, on_keydown, on_submit, events], ty, span);
    }

    construir_vnode(module, ctx, tag, key, cls, text, value, attrs, children, on_click, on_input, on_keydown, on_submit, events, span)
}

fn construir_vnode(
    module: &mut TypedModule,
    ctx: &Ctx,
    tag: TypedExpr,
    key: TypedExpr,
    cls: TypedExpr,
    text: TypedExpr,
    value: TypedExpr,
    attrs: TypedExpr,
    children: TypedExpr,
    on_click: TypedExpr,
    on_input: TypedExpr,
    on_keydown: TypedExpr,
    on_submit: TypedExpr,
    events: TypedExpr,
    span: Span,
) -> TypedExpr {
    let vals = [
        ("tag", tag),
        ("key", key),
        ("cls", cls),
        ("text", text),
        ("value", value),
        ("attrs", attrs),
        ("children", children),
        ("on_click", on_click),
        ("on_input", on_input),
        ("on_keydown", on_keydown),
        ("on_submit", on_submit),
        ("events", events),
    ];
    let mut fields = Vec::new();
    for (nombre, ty, offset) in &ctx.vnode.fields {
        let expr = vals.iter().find(|(n, _)| n == nombre).map(|(_, e)| e.clone()).unwrap_or_else(|| {
            TypedExpr { kind: TypedExprKind::I32Const(0), ty: ty.clone(), span }
        });
        fields.push((*offset, ty.clone(), expr));
    }
    let _ = module;
    TypedExpr {
        kind: TypedExprKind::StructNew { struct_id: ctx.vnode_id, size: ctx.vnode.size, fields },
        ty: Type::Struct(ctx.vnode_id),
        span,
    }
}

fn nodo_texto(module: &mut TypedModule, ctx: &Ctx, text: TypedExpr, span: Span) -> TypedExpr {
    if let Some(idx) = ctx.ui_text {
        return llamada(idx, vec![text], Type::Struct(ctx.vnode_id), span);
    }
    let vacio = str_vacio(module, span);
    let attrs = TypedExpr {
        kind: TypedExprKind::ListNew { elem_ty: Type::Struct(ctx.attr_id), elems: Vec::new() },
        ty: Type::List(Box::new(Type::Struct(ctx.attr_id))),
        span,
    };
    let children = lista_vacia_vnode(ctx, span);
    let none_click = none_opt(module, Type::Fn { params: vec![], ret: Box::new(Type::Void) }, span);
    let none_str = none_opt(module, Type::Fn { params: vec![Type::Str], ret: Box::new(Type::Void) }, span);
    let none_ev = none_opt(module, Type::List(Box::new(Type::Struct(ctx.event_id))), span);
    construir_vnode(
        module,
        ctx,
        vacio.clone(),
        vacio.clone(),
        vacio.clone(),
        text,
        vacio,
        attrs,
        children,
        none_click.clone(),
        none_str.clone(),
        none_str,
        none_click,
        none_ev,
        span,
    )
}

fn attr_new(module: &mut TypedModule, ctx: &Ctx, nombre: &str, val: TypedExpr, span: Span) -> TypedExpr {
    let name = str_de(module, nombre, span);
    let mut fields = Vec::new();
    for (n, ty, offset) in &ctx.attr.fields {
        let expr = if n == "name" { name.clone() } else { val.clone() };
        fields.push((*offset, ty.clone(), expr));
    }
    TypedExpr {
        kind: TypedExprKind::StructNew { struct_id: ctx.attr_id, size: ctx.attr.size, fields },
        ty: Type::Struct(ctx.attr_id),
        span,
    }
}

fn event_new(
    module: &mut TypedModule,
    ctx: &Ctx,
    spec: TypedExpr,
    flags: i32,
    cb: TypedExpr,
    span: Span,
) -> TypedExpr {
    let _ = module;
    let mut fields = Vec::new();
    for (n, ty, offset) in &ctx.event.fields {
        let expr = match n.as_str() {
            "spec" => spec.clone(),
            "flags" => TypedExpr { kind: TypedExprKind::I32Const(flags), ty: Type::I32, span },
            _ => cb.clone(),
        };
        fields.push((*offset, ty.clone(), expr));
    }
    TypedExpr {
        kind: TypedExprKind::StructNew { struct_id: ctx.event_id, size: ctx.event.size, fields },
        ty: Type::Struct(ctx.event_id),
        span,
    }
}

fn lista_vacia_vnode(ctx: &Ctx, span: Span) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::ListNew { elem_ty: Type::Struct(ctx.vnode_id), elems: Vec::new() },
        ty: Type::List(Box::new(Type::Struct(ctx.vnode_id))),
        span,
    }
}

fn str_vacio(module: &mut TypedModule, span: Span) -> TypedExpr {
    str_de(module, "", span)
}

fn str_de(module: &mut TypedModule, s: &str, span: Span) -> TypedExpr {
    let ptr = module.string_pool.intern(s);
    TypedExpr { kind: TypedExprKind::StrPtr(ptr), ty: Type::Str, span }
}

fn none_opt(module: &mut TypedModule, inner: Type, span: Span) -> TypedExpr {
    let ptr = module.string_pool.intern_none_sentinel();
    TypedExpr { kind: TypedExprKind::I32Const(ptr as i32), ty: Type::Option(Box::new(inner)), span }
}

fn some_fn(cb: TypedExpr, span: Span) -> TypedExpr {
    some_val(cb, span)
}

fn some_val(val: TypedExpr, span: Span) -> TypedExpr {
    let ty = Type::Option(Box::new(val.ty.clone()));
    TypedExpr {
        kind: TypedExprKind::TagNew { tag: 1, size: 16, fields: vec![(8, val.ty.clone(), val)] },
        ty,
        span,
    }
}

fn push(lista: TypedExpr, val: TypedExpr, span: Span) -> TypedExpr {
    TypedExpr {
        kind: TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::ListPush, args: vec![lista, val] },
        ty: Type::Void,
        span,
    }
}

fn alloc_local(module: &mut TypedModule, fi: usize, ty: Type, nombre: &str) -> u32 {
    let f = &mut module.funcs[fi];
    let idx = f.params.len() as u32 + f.locals.len() as u32;
    f.locals.push(ty);
    f.local_names.push(nombre.into());
    idx
}

fn mensaje(module: &mut TypedModule, text: &str) -> u32 {
    let at = module.messages.iter().position(|m| m == text).unwrap_or_else(|| {
        module.messages.push(text.to_string());
        module.messages.len() - 1
    });
    at as u32
}

fn envolver_void(module: &mut TypedModule, cb: TypedExpr, span: Span) -> TypedExpr {
    envolver(module, cb, span, Envoltura::Void)
}

fn envolver_check(module: &mut TypedModule, cb: TypedExpr, span: Span) -> TypedExpr {
    envolver(module, cb, span, Envoltura::Check)
}

fn envolver_scroll(module: &mut TypedModule, cb: TypedExpr, span: Span) -> TypedExpr {
    envolver(module, cb, span, Envoltura::Scroll)
}

enum Envoltura {
    Void,
    Check,
    Scroll,
}

fn envolver(module: &mut TypedModule, cb: TypedExpr, span: Span, kind: Envoltura) -> TypedExpr {
    let cb_ty = cb.ty.clone();
    let func_idx = module.imports.len() as u32 + module.funcs.len() as u32;
    let lname = format!("__rt_fundir_{func_idx}");
    let cap_local = 2u32;
    let mut stmts = vec![TypedStmt::LocalSet {
        idx: cap_local,
        value: TypedExpr {
            kind: TypedExprKind::FieldGet {
                target: Box::new(TypedExpr {
                    kind: TypedExprKind::LocalGet(0),
                    ty: Type::I32,
                    span,
                }),
                struct_id: u32::MAX,
                field_idx: 1,
                offset: 4,
            },
            ty: cb_ty.clone(),
            span,
        },
        span,
    }];
    let callee = TypedExpr { kind: TypedExprKind::LocalGet(cap_local), ty: cb_ty.clone(), span };
    let v = TypedExpr { kind: TypedExprKind::LocalGet(1), ty: Type::Str, span };
    let cuerpo = match kind {
        Envoltura::Void => TypedExpr {
            kind: TypedExprKind::CallIndirect {
                callee: Box::new(callee),
                args: Vec::new(),
                param_tys: Vec::new(),
                ret_ty: Type::Void,
            },
            ty: Type::Void,
            span,
        },
        Envoltura::Check => {
            let t = str_de(module, "true", span);
            let eq = TypedExpr {
                kind: TypedExprKind::StrEq { lhs: Box::new(v), rhs: Box::new(t), negate: false },
                ty: Type::Bool,
                span,
            };
            TypedExpr {
                kind: TypedExprKind::CallIndirect {
                    callee: Box::new(callee),
                    args: vec![eq],
                    param_tys: vec![Type::Bool],
                    ret_ty: Type::Void,
                },
                ty: Type::Void,
                span,
            }
        }
        Envoltura::Scroll => {
            let parsed_ty = Type::Option(Box::new(Type::I32));
            let parsed = TypedExpr {
                kind: TypedExprKind::IntrinsicCall { intrinsic: Intrinsic::StrToInt, args: vec![v] },
                ty: parsed_ty.clone(),
                span,
            };
            let scr = 3u32;
            let top = 4u32;
            stmts.push(TypedStmt::LocalSet { idx: scr, value: parsed, span });
            TypedExpr {
                kind: TypedExprKind::Match {
                    scrutinee: Box::new(TypedExpr {
                        kind: TypedExprKind::LocalGet(scr),
                        ty: parsed_ty.clone(),
                        span,
                    }),
                    scrutinee_local: scr,
                    arms: vec![
                        TypedMatchArm {
                            checks: vec![TypedMatchCheck::TagEq(vec![0], Vec::new(), 1)],
                            bindings: vec![(
                                top,
                                Type::I32,
                                vec![8],
                                vec![GcPathStep::EnumField {
                                    enum_ty: parsed_ty,
                                    tag: 1,
                                    field_idx: 0,
                                }],
                            )],
                            body: TypedExpr {
                                kind: TypedExprKind::CallIndirect {
                                    callee: Box::new(callee),
                                    args: vec![TypedExpr {
                                        kind: TypedExprKind::LocalGet(top),
                                        ty: Type::I32,
                                        span,
                                    }],
                                    param_tys: vec![Type::I32],
                                    ret_ty: Type::Void,
                                },
                                ty: Type::Void,
                                span,
                            },
                            is_wildcard: false,
                        },
                        TypedMatchArm {
                            checks: Vec::new(),
                            bindings: Vec::new(),
                            body: TypedExpr {
                                kind: TypedExprKind::Block(TypedBlock {
                                    stmts: Vec::new(),
                                    tail: None,
                                    ty: Type::Void,
                                }),
                                ty: Type::Void,
                                span,
                            },
                            is_wildcard: true,
                        },
                    ],
                },
                ty: Type::Void,
                span,
            }
        }
    };
    let (locals, local_names) = match kind {
        Envoltura::Scroll => (vec![cb_ty.clone(), parsed_opt(), Type::I32], vec!["cb".into(), "__match".into(), "top".into()]),
        _ => (vec![cb_ty.clone()], vec!["cb".into()]),
    };
    module.funcs.push(TypedFunc {
        name: lname.clone(),
        label: lname,
        span,
        param_names: vec!["__env".into(), "v".into()],
        params: vec![Type::I32, Type::Str],
        local_names,
        locals,
        ret: Type::Void,
        body: TypedBlock {
            stmts: {
                stmts.push(TypedStmt::Expr(cuerpo));
                stmts
            },
            tail: None,
            ty: Type::Void,
        },
        is_closure_fn: true,
        closure_env_types: vec![cb_ty.clone()],
    });
    let table_idx = module.fn_table.len() as u32;
    module.fn_table.push(func_idx);
    TypedExpr {
        kind: TypedExprKind::ClosureNew {
            table_idx,
            captures: vec![(4, cb_ty.clone(), cb)],
        },
        ty: Type::Fn { params: vec![Type::Str], ret: Box::new(Type::Void) },
        span,
    }
}

fn parsed_opt() -> Type {
    Type::Option(Box::new(Type::I32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::wasm_binary::{CompileOptions, Target};

    fn html(body: &str) -> String {
        format!(
            "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nimport \"std/ui\"\n{body}\n"
        )
    }

    fn wasm(src: &str, target: Target) -> usize {
        let mut opts = CompileOptions::default();
        opts.target = target;
        crate::compile_source_with_options("t.rt", src, &opts).unwrap().wasm_bytes.len()
    }

    fn ambos(cadena: &str, mano: &str) {
        for target in [Target::Wasm, Target::WasmGc] {
            let a = wasm(&html(cadena), target);
            let b = wasm(&mano_src(mano), target);
            assert!(a <= b, "{target:?}: cadena {a} > mano {b}\n{cadena}");
        }
    }

    fn mano_src(body: &str) -> String {
        format!(
            "module t\nimport \"std/tag\" as tag\nimport \"std/html\" as html\nimport \"std/ui\"\n{body}\n"
        )
    }

    #[test]
    fn tamano_sin_atributos() {
        ambos(
            "export fn main() -> VNode { tag.div() }",
            "export fn main() -> VNode { ui_el(\"div\", \"\", []) }",
        );
    }

    #[test]
    fn tamano_cinco_atributos() {
        ambos(
            "export fn main() -> VNode { tag.p() |> html.id(_, \"a\") |> html.title(_, \"b\") |> html.lang(_, \"es\") |> html.dir(_, \"ltr\") |> html.tabindex(_, 0) }",
            r#"
export fn main() -> VNode {
    ui_el_attrs("p", "", [
        Attr { name: "id", val: "a" },
        Attr { name: "title", val: "b" },
        Attr { name: "lang", val: "es" },
        Attr { name: "dir", val: "ltr" },
        Attr { name: "tabindex", val: "0" },
    ], [])
}
"#,
        );
    }

    #[test]
    fn tamano_hijos_anidados() {
        ambos(
            "export fn main() -> VNode { tag.div() |> html.children(_, [tag.p() |> html.text(_, \"x\")]) }",
            "export fn main() -> VNode { ui_el(\"div\", \"\", [ui_leaf(\"p\", \"\", \"x\")]) }",
        );
    }

    #[test]
    fn tamano_bool_dinamico() {
        ambos(
            "export fn main(v: bool) -> VNode { tag.p() |> html.hidden(_, v) }",
            r#"
export fn main(v: bool) -> VNode {
    let mut attrs: [Attr] = []
    if v { push(attrs, Attr { name: "hidden", val: "" }) }
    ui_el_attrs("p", "", attrs, [])
}
"#,
        );
    }

    #[test]
    fn tamano_eventos() {
        ambos(
            "export fn main() -> VNode { tag.button() |> html.on_click(_, || {}) }",
            "export fn main() -> VNode { ui_btn(\"\", \"\", || {}) }",
        );
    }

    fn llamadas_html(module: &TypedModule) -> usize {
        let Some(html_file) = module.funcs.iter().find(|f| f.label == "std_html_poner").map(|f| f.span.file_id) else {
            return 0;
        };
        let ids: Vec<u32> = module
            .funcs
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.span.file_id == html_file
                    && !matches!(f.label.as_str(), "hoja_attrs" | "control" | "con_mandos" | "std_html_poner" | "quitar" | "poner_si" | "poner_vf" | "poner_sino" | "poner_onoff")
            })
            .map(|(i, _)| module.imports.len() as u32 + i as u32)
            .collect();
        let mut n = 0;
        for f in &module.funcs {
            if f.span.file_id == html_file {
                continue;
            }
            if module.funcs.iter().any(|g| g.label == "std_tag_crear" && g.span.file_id == f.span.file_id) {
                continue;
            }
            n += cuenta_calls(&f.body, &ids);
        }
        n
    }

    fn cuenta_calls(b: &TypedBlock, ids: &[u32]) -> usize {
        let mut n = 0;
        for s in &b.stmts {
            match s {
                TypedStmt::LocalSet { value, .. }
                | TypedStmt::GlobalSet { value, .. }
                | TypedStmt::Expr(value)
                | TypedStmt::Return(Some(value), _) => n += cuenta_expr(value, ids),
                TypedStmt::While { cond, body, .. } => {
                    n += cuenta_expr(cond, ids);
                    n += cuenta_calls(body, ids);
                }
                _ => {}
            }
        }
        if let Some(t) = &b.tail {
            n += cuenta_expr(t, ids);
        }
        n
    }

    fn cuenta_expr(e: &TypedExpr, ids: &[u32]) -> usize {
        let mut n = 0;
        match &e.kind {
            TypedExprKind::Call { func_idx, args } => {
                if ids.contains(func_idx) {
                    n += 1;
                }
                n += args.iter().map(|a| cuenta_expr(a, ids)).sum::<usize>();
            }
            TypedExprKind::CallIndirect { callee, args, .. } => {
                n += cuenta_expr(callee, ids);
                n += args.iter().map(|a| cuenta_expr(a, ids)).sum::<usize>();
            }
            TypedExprKind::Unary { expr: x, .. }
            | TypedExprKind::Cast { expr: x, .. }
            | TypedExprKind::FieldGet { target: x, .. }
            | TypedExprKind::Assert { cond: x, .. } => n += cuenta_expr(x, ids),
            TypedExprKind::Binary { lhs, rhs, .. }
            | TypedExprKind::StrConcat { lhs, rhs }
            | TypedExprKind::StrEq { lhs, rhs, .. }
            | TypedExprKind::ListGet { target: lhs, index: rhs, .. } => {
                n += cuenta_expr(lhs, ids) + cuenta_expr(rhs, ids);
            }
            TypedExprKind::IntrinsicCall { args, .. } | TypedExprKind::ListNew { elems: args, .. } => {
                n += args.iter().map(|a| cuenta_expr(a, ids)).sum::<usize>();
            }
            TypedExprKind::StructNew { fields, .. }
            | TypedExprKind::TagNew { fields, .. }
            | TypedExprKind::ClosureNew { captures: fields, .. } => {
                n += fields.iter().map(|(_, _, x)| cuenta_expr(x, ids)).sum::<usize>();
            }
            TypedExprKind::Match { scrutinee, arms, .. } => {
                n += cuenta_expr(scrutinee, ids);
                n += arms.iter().map(|a| cuenta_expr(&a.body, ids)).sum::<usize>();
            }
            TypedExprKind::If { cond, then_branch, else_branch } => {
                n += cuenta_expr(cond, ids) + cuenta_calls(then_branch, ids);
                if let Some(eb) = else_branch {
                    n += cuenta_expr(eb, ids);
                }
            }
            TypedExprKind::Block(b) => n += cuenta_calls(b, ids),
            _ => {}
        }
        n
    }

    #[test]
    fn cadena_fundible_sin_llamadas_html() {
        let src = html("fn f() -> VNode { tag.a() |> html.href(_, \"/\") |> html.text(_, \"x\") }");
        let mut tmod = crate::check_source("t.rt", &src).unwrap();
        assert!(llamadas_html(&tmod) > 0);
        fundir(&mut tmod);
        assert_eq!(llamadas_html(&tmod), 0);
    }

    #[test]
    fn sin_modulos_no_cambia() {
        let src = "module t\nfn f() -> int { 1 }\n";
        let mut tmod = crate::check_source("t.rt", src).unwrap();
        let antes = format!("{:?}", tmod.funcs);
        fundir(&mut tmod);
        assert_eq!(antes, format!("{:?}", tmod.funcs));
    }

    #[test]
    fn href_propia_no_se_toca() {
        let src = html(
            "fn href(n: VNode, v: str) -> VNode { n }\nfn f() -> VNode { href(tag.div(), \"/\") }",
        );
        let mut tmod = crate::check_source("t.rt", &src).unwrap();
        fundir(&mut tmod);
        // `tag.div()` sí se funde; la función propia `href` sigue siendo una llamada.
        let f = tmod.funcs.iter().find(|f| f.label == "f").unwrap();
        let txt = format!("{:?}", f.body);
        assert!(txt.contains("Call"), "{txt}");
    }
}
