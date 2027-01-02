use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostic::{Diagnostic, Diagnostics};
use crate::hints;
use crate::lexer::{FloatSuffix, IntSuffix};
use crate::loader;
use crate::span::Span;

mod checker;
mod match_lower;
mod types;

use checker::*;
use match_lower::*;
pub use checker::{display_name, source_name};
pub(crate) use match_lower::collect_free_vars;
pub use types::*;

pub fn check(program: &Program, diags: &mut Diagnostics) -> TypedModule {
    check_with_tests(program, false, diags).0
}

pub fn check_with_tests(
    program: &Program,
    include_tests: bool,
    diags: &mut Diagnostics,
) -> (TypedModule, Vec<(String, String)>) {
    crate::html::comprobar::comprobar(program, diags);
    let mut checker = Checker {
        module_name: program
            .module_name
            .clone()
            .unwrap_or_else(|| "main".to_string()),
        module_aliases: program.module_aliases.clone(),
        std_files: program.std_files.clone(),
        std_structs: HashSet::new(),
        struct_map: HashMap::new(),
        structs: Vec::new(),
        enum_map: HashMap::new(),
        enums: Vec::new(),
        generic_structs: HashMap::new(),
        generic_enums: HashMap::new(),
        generic_funcs: HashMap::new(),
        mono_struct_cache: HashMap::new(),
        mono_enum_cache: HashMap::new(),
        mono_func_cache: HashMap::new(),
        eq_func_cache: HashMap::new(),
        type_env: HashMap::new(),
        generic_stack: Vec::new(),
        generic_overflow: false,
        func_sigs: HashMap::new(),
        globals_map: HashMap::new(),
        type_slots: HashMap::new(),
        imports: Vec::new(),
        globals: Vec::new(),
        exports: Vec::new(),
        extra_funcs: Vec::new(),
        extra_base_idx: 0,
        fn_table: Vec::new(),
        wrapped_fn_cache: HashMap::new(),
        string_pool: StringPool::new(),
        messages: Vec::new(),
        restricted: Vec::new(),
        diags,
    };

    // Pasada 0: registrar structs y enums (concretos y genéricos)
    let mut struct_decls = Vec::new();
    let mut enum_decls = Vec::new();
    for item in &program.items {
        match item {
            TopLevel::Struct(s) => {
                if !s.type_params.is_empty() {
                    checker.generic_structs.insert(s.name.clone(), s.clone());
                    continue;
                }
                if checker.struct_map.contains_key(&s.name) || checker.enum_map.contains_key(&s.name)
                {
                    checker
                        .diags
                        .error(crate::trf!("tipo duplicado '{}'", "duplicate type '{}'", source_name(&s.name)), s.span);
                    continue;
                }
                let id = checker.structs.len() as u32;
                checker.struct_map.insert(s.name.clone(), id);
                if program.std_files.contains(&s.span.file_id) {
                    checker.std_structs.insert(id);
                }
                checker.structs.push(StructLayout {
                    name: s.name.clone(),
                    label: source_name(&s.name).to_string(),
                    fields: Vec::new(),
                    size: 8,
                });
                struct_decls.push((id, s));
            }
            TopLevel::Enum(e) => {
                if !e.type_params.is_empty() {
                    checker.generic_enums.insert(e.name.clone(), e.clone());
                    continue;
                }
                if checker.struct_map.contains_key(&e.name) || checker.enum_map.contains_key(&e.name)
                {
                    checker
                        .diags
                        .error(crate::trf!("tipo duplicado '{}'", "duplicate type '{}'", source_name(&e.name)), e.span);
                    continue;
                }
                let id = checker.enums.len() as u32;
                checker.enum_map.insert(e.name.clone(), id);
                checker.enums.push(EnumLayout {
                    name: e.name.clone(),
                    label: source_name(&e.name).to_string(),
                    variants: Vec::new(),
                });
                enum_decls.push((id, e));
            }
            _ => {}
        }
    }

    let struct_spans: Vec<(u32, Span)> = struct_decls.iter().map(|(id, s)| (*id, s.span)).collect();
    let enum_spans: Vec<(u32, Span)> = enum_decls.iter().map(|(id, e)| (*id, e.span)).collect();
    for (id, s) in struct_decls {
        let layout = checker.build_struct_layout(&s.name, source_name(&s.name), &s.fields);
        checker.structs[id as usize] = layout;
    }

    for (id, e) in enum_decls {
        let layout = checker.build_enum_layout(&e.name, source_name(&e.name), &e.variants);
        checker.enums[id as usize] = layout;
    }

    // Pasada 1: imports, globals, funciones concretas y tests
    let mut func_items: Vec<FuncDecl> = Vec::new();
    let mut global_items: Vec<&GlobalDecl> = Vec::new();
    let mut export_items: Vec<&ExportDecl> = Vec::new();
    let mut test_entries: Vec<(String, String)> = Vec::new();

    for item in &program.items {
        match item {
            TopLevel::Import(imp) => {
                if checker.func_sigs.contains_key(&imp.local_name) {
                    checker.diags.error(
                        crate::trf!("función o import duplicado '{}'", "duplicate function or import '{}'", imp.local_name),
                        imp.span,
                    );
                    continue;
                }
                let idx = checker.imports.len() as u32;
                let params: Vec<Type> = imp
                    .params
                    .iter()
                    .map(|p| checker.resolve_type(&p.ty, p.span))
                    .collect();
                let ret = checker.resolve_type(&imp.ret, imp.span);
                checker.func_sigs.insert(
                    imp.local_name.clone(),
                    FuncSig {
                        func_idx: idx,
                        params: params.clone(),
                        ret: ret.clone(),
                    },
                );
                checker.imports.push(TypedImport {
                    module: imp.module.clone(),
                    field: imp.field.clone(),
                    local_name: imp.local_name.clone(),
                    params,
                    ret,
                    span: imp.span,
                });
            }
            TopLevel::Global(g) => {
                if checker.globals_map.contains_key(&g.name) {
                    checker
                        .diags
                        .error(crate::trf!("global duplicado '{}'", "duplicate global '{}'", source_name(&g.name)), g.span);
                    continue;
                }
                let idx = global_items.len() as u32;
                let ty = checker.resolve_type(&g.ty, g.span);
                checker.globals_map.insert(
                    g.name.clone(),
                    GlobalInfo {
                        idx,
                        mutable: g.mutable,
                        ty,
                    },
                );
                global_items.push(g);
            }
            TopLevel::Func(f) => {
                if !f.type_params.is_empty() {
                    checker.generic_funcs.insert(f.name.clone(), f.clone());
                } else {
                    func_items.push(f.clone());
                }
            }
            TopLevel::Test(t) if include_tests => {
                let export_name = format!("__rt_test_{}", test_entries.len());
                test_entries.push((t.name.clone(), export_name.clone()));
                func_items.push(FuncDecl {
                    name: export_name,
                    is_pub: true,
                    exported: true,
                    type_params: Vec::new(),
                    params: Vec::new(),
                    ret: TypeName::Void,
                    body: t.body.clone(),
                    span: t.span,
                });
            }
            TopLevel::Export(e) => {
                export_items.push(e);
            }
            _ => {}
        }
    }

    let import_count = checker.imports.len() as u32;
    for (i, f) in func_items.iter().enumerate() {
        if checker.func_sigs.contains_key(&f.name) {
            checker
                .diags
                .error(crate::trf!("función duplicada '{}'", "duplicate function '{}'", source_name(&f.name)), f.span);
            continue;
        }
        let func_idx = import_count + i as u32;
        let params: Vec<Type> = f
            .params
            .iter()
            .map(|p| checker.resolve_type(&p.ty, p.span))
            .collect();
        let ret = checker.resolve_type(&f.ret, f.span);
        checker.func_sigs.insert(
            f.name.clone(),
            FuncSig {
                func_idx,
                params,
                ret,
            },
        );
        if f.exported {
            checker.add_export(&f.name, ExportKind::Func(func_idx), f.span);
        }
    }

    for e in export_items {
        if let Some(func_idx) = checker.func_sigs.get(&e.target).map(|sig| sig.func_idx) {
            checker.restrict_import(func_idx, e.span);
            checker.add_export(&e.alias, ExportKind::Func(func_idx), e.span);
        } else if let Some(idx) = checker.globals_map.get(&e.target).map(|g| g.idx) {
            checker.add_export(&e.alias, ExportKind::Global(idx), e.span);
        } else {
            checker.diags.error(
                crate::trf!("no se encontró el símbolo '{}' para exportar", "symbol '{}' to export was not found", e.target),
                e.span,
            );
        }
    }

    checker.extra_base_idx = import_count + func_items.len() as u32;
    for g in global_items {
        let ty = checker.resolve_type(&g.ty, g.span);
        let init = checker.eval_global_init(g, &ty);
        checker.globals.push(TypedGlobal {
            name: g.name.clone(),
            mutable: g.mutable,
            ty,
            init,
        });
    }

    let parts = checker.run_with_parts().is_some();
    let mut funcs = Vec::with_capacity(func_items.len());
    for f in &func_items {
        funcs.push(checker.check_func(f));
    }
    checker.reject_infinite_types(&struct_spans, &enum_spans);
    funcs.extend(checker.extra_funcs);

    (
        TypedModule {
            name: checker.module_name,
            structs: checker.structs,
            enums: checker.enums,
            imports: checker.imports,
            globals: checker.globals,
            funcs,
            exports: checker.exports,
            fn_table: checker.fn_table,
            string_pool: checker.string_pool,
            restricted: checker.restricted,
            messages: checker.messages,
            message_ptrs: Vec::new(),
            wants_trap: false,
            files: Vec::new(),
            js_modules: Vec::new(),
            parts,
        },
        test_entries,
    )
}

struct FuncChecker<'a, 'b> {
    checker: &'a mut Checker<'b>,
    ret_type: Type,
    scopes: Vec<HashMap<String, LocalBinding>>,
    locals: Vec<Type>,
    local_names: Vec<String>,
    param_count: u32,
    loop_depth: u32,
    /// Lambda sin tipo de retorno: lo fija su primer `return` con valor.
    infer_ret: bool,
}

impl<'a, 'b> FuncChecker<'a, 'b> {
    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn alloc_local(&mut self, name: String, mutable: bool, ty: Type) -> u32 {
        let idx = self.param_count + self.locals.len() as u32;
        self.locals.push(ty.clone());
        self.local_names.push(name.clone());
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, LocalBinding { idx, mutable, captured: false, ty });
        }
        idx
    }

    fn alloc_temp(&mut self, name: &str, ty: Type) -> u32 {
        let idx = self.param_count + self.locals.len() as u32;
        self.locals.push(ty);
        self.local_names.push(name.to_string());
        idx
    }

    /// Variables y funciones que se pueden usar aquí, para sugerir una parecida.
    fn visible_names(&self) -> impl Iterator<Item = &str> {
        let checker = &*self.checker;
        let globals = checker.func_sigs.keys().chain(checker.generic_funcs.keys()).chain(checker.globals_map.keys());
        let locals = self.scopes.iter().flat_map(|s| s.keys());
        locals
            .chain(globals)
            .map(|n| source_name(n))
            .filter(|n| !n.contains("__") && !hints::is_internal(n))
            .chain(Intrinsic::NAMES.iter().copied())
    }

    /// `std/html` (`poner`) o `std/tag` (`crear`), por las funciones internas que siempre se generan.
    fn html_kind(&self, alias: &str, span: Span) -> Option<bool> {
        let syms = self.checker.module_aliases.get(&span.file_id)?.get(alias)?;
        if syms.contains_key("std_html_poner") {
            Some(true)
        } else if syms.contains_key("std_tag_crear") {
            Some(false)
        } else {
            None
        }
    }

    /// `html.text` con un valor, o usado como valor, es `text_node`.
    fn html_member(&self, alias: &str, field: &str, span: Span, as_value: bool, argc: Option<usize>) -> String {
        if field == "text" && self.html_kind(alias, span) == Some(true) && (as_value || argc == Some(1)) {
            "text_node".into()
        } else {
            field.to_string()
        }
    }

    /// Si falta el nombre en `std/html` o `std/tag`, el error lleva la sugerencia de toda la tabla.
    fn html_missing(&mut self, alias: &str, member: &str, span: Span) -> bool {
        let Some(html_mod) = self.html_kind(alias, span) else {
            return false;
        };
        let Some(syms) = self.checker.module_aliases.get(&span.file_id).and_then(|m| m.get(alias)) else {
            return false;
        };
        if syms.contains_key(member) {
            return false;
        }
        // E13 ya lo dijo `comprobar`; no repetir «el módulo no contiene».
        if crate::html::comprobar::es_e13(html_mod, member) {
            return true;
        }
        let text = crate::trf!("el módulo '{}' no contiene '{}'", "module '{}' does not contain '{}'", alias, member);
        match hints::html_alias_name(html_mod, member) {
            Some(hint) => self.checker.diags.error_with_hint(text, span, hint),
            None => self.checker.diags.error(text, span),
        }
        true
    }

    fn lookup_local(&self, name: &str) -> Option<LocalBinding> {
        for scope in self.scopes.iter().rev() {
            if let Some(b) = scope.get(name) {
                return Some(b.clone());
            }
        }
        None
    }

    fn check_block(&mut self, block: &Block) -> TypedBlock {
        self.check_block_with_expected(block, None)
    }

    /// Una caja `Ref` en el modelo de `app_run`, o en el estado de un componente (`state`): `update`
    /// puede cambiarla sin crear otro valor, y `std/app` no recupera lo que había si la vista falla.
    fn warn_ref_in_model(&mut self, ty: &Type, state: bool, span: Span) {
        let Some(place) = self.checker.find_ref(ty, &mut Vec::new()) else { return };
        let (whose, hint) = if state {
            (crate::i18n::tr("el estado del componente", "the component state"), crate::i18n::tr("guarda el valor en el estado y cámbialo en `update`; si no se ve en pantalla, crea la caja fuera y pásala en los `props`", "store the value in the state and change it in `update`; if it is not shown on screen, create the box outside and pass it in the `props`"))
        } else {
            (crate::i18n::tr("el modelo de la app", "the app model"), crate::i18n::tr("guarda el valor en el modelo y cámbialo en `update`; si no se ve en pantalla, crea la caja en `init()` y úsala en `effect`", "store the value in the model and change it in `update`; if it is not shown on screen, create the box in `init()` and use it in `effect`"))
        };
        let place = place.map_or(String::new(), |p| crate::trf!(" en '{}'", " in '{}'", p));
        self.checker.diags.push(Diagnostic::warning(crate::trf!("{} lleva una caja `Ref`{}", "{} holds a `Ref` box{}", whose, place), span).with_hint(hint));
    }

    /// Un `Result` que nadie lee esconde un fallo.
    fn warn_lost_error(&mut self, value: &TypedExpr, e: &Expr) {
        if !matches!(value.ty, Type::Result(..)) {
            return;
        }
        let mut e = e;
        while let ExprKind::Block(Block { tail: Some(tail), .. }) = &e.kind {
            e = tail;
        }
        let text = match &e.kind {
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Var(name) => crate::trf!("se pierde el resultado de '{}': si falla, no se sabrá", "the result of '{}' is lost: if it fails, nobody will know", source_name(name)),
                _ => crate::i18n::tr("se pierde el resultado de esta llamada: si falla, no se sabrá", "the result of this call is lost: if it fails, nobody will know").to_string(),
            },
            _ => crate::i18n::tr("se pierde este resultado: si es un error, no se sabrá", "this result is lost: if it is an error, nobody will know").to_string(),
        };
        self.checker.diags.push(
            Diagnostic::warning(text, e.span)
                .with_hint(crate::i18n::tr("léelo con `match`; si de verdad no importa, guárdalo con `let _nombre = ...`", "read it with `match`; if it really does not matter, store it with `let _name = ...`")),
        );
    }

    /// Lo mismo, con la última línea de un bloque cuyo valor no se usa.
    pub(super) fn warn_lost_tail(&mut self, typed: &TypedBlock, block: &Block) {
        if let (Some(value), Some(e)) = (&typed.tail, &block.tail) {
            self.warn_lost_error(value, e);
        }
    }

    pub(super) fn check_block_with_expected(&mut self, block: &Block, expected: Option<&Type>) -> TypedBlock {
        self.push_scope();
        let mut stmts = Vec::with_capacity(block.stmts.len());
        for s in &block.stmts {
            stmts.push(self.check_stmt(s));
        }
        let (tail, ty) = if let Some(t) = &block.tail {
            let te = self.check_expr(t, expected);
            let ty = te.ty.clone();
            (Some(Box::new(te)), ty)
        } else {
            let diverges = stmts.last().is_some_and(|s| {
                matches!(
                    s,
                    TypedStmt::Return(_, _) | TypedStmt::Break(_) | TypedStmt::Continue(_)
                )
            }) || stmts
                .last()
                .is_some_and(|s| matches!(s, TypedStmt::Expr(e) if e.ty == Type::Never));
            (None, if diverges { Type::Never } else { Type::Void })
        };
        self.pop_scope();
        TypedBlock { stmts, tail, ty }
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> TypedStmt {
        match stmt {
            Stmt::Let {
                name,
                mutable,
                ty,
                init,
                span,
            } => {
                let expected = ty.as_ref().map(|t| self.checker.resolve_type(t, *span));
                let init_expr = self.check_expr(init, expected.as_ref());
                if init_expr.ty == Type::Void {
                    self.checker.diags.error(
                        crate::i18n::tr("no se puede asignar una expresión 'void' a una variable", "cannot assign a 'void' expression to a variable"),
                        *span,
                    );
                }
                let final_ty = expected.clone().unwrap_or_else(|| init_expr.ty.clone());
                if let Some(exp) = &expected
                    && !types_compatible(exp, &init_expr.ty) {
                        self.checker.diags.error(
                            crate::trf!(
                                "incompatibilidad de tipos en 'let {}': se esperaba '{}', se encontró '{}'",
                                "type mismatch in 'let {}': expected '{}', found '{}'",
                                name,
                                self.checker.type_label(exp),
                                self.checker.type_label(&init_expr.ty)
                            ),
                            init.span,
                        );
                    }
                let idx = self.alloc_local(name.clone(), *mutable, final_ty);
                TypedStmt::LocalSet {
                    idx,
                    value: init_expr,
                    span: *span,
                }
            }
            Stmt::LetTuple { names, init, span } => {
                let init_expr = self.check_expr(init, None);
                let elem_tys = match &init_expr.ty {
                    Type::Tuple(es) => es.clone(),
                    other => {
                        self.checker.diags.error(
                            crate::trf!(
                                "desestructuración de tupla esperaba '(...)', se encontró '{}'",
                                "tuple destructuring expected '(...)', found '{}'",
                                self.checker.type_label(other)
                            ),
                            init.span,
                        );
                        vec![Type::Unknown; names.len()]
                    }
                };
                if elem_tys.len() != names.len() {
                    self.checker.diags.error(
                        crate::trf!(
                            "la tupla tiene {} elemento(s), el patrón enlaza {}",
                            "the tuple has {} element(s), the pattern binds {}",
                            elem_tys.len(),
                            names.len()
                        ),
                        *span,
                    );
                }
                let tup_loc = self.alloc_temp("__tup", init_expr.ty.clone());
                let (layout, _) = tuple_layout(&elem_tys);
                let mut stmts = vec![TypedStmt::LocalSet {
                    idx: tup_loc,
                    value: init_expr,
                    span: *span,
                }];
                for (i, name) in names.iter().enumerate() {
                    if name == "_" {
                        continue;
                    }
                    if i >= layout.len() {
                        self.alloc_local(name.clone(), false, Type::Unknown);
                    }
                    if let Some((fty, off)) = layout.get(i) {
                        let lidx = self.alloc_local(name.clone(), false, fty.clone());
                        stmts.push(TypedStmt::LocalSet {
                            idx: lidx,
                            value: TypedExpr {
                                kind: TypedExprKind::FieldGet {
                                    target: Box::new(TypedExpr {
                                        kind: TypedExprKind::LocalGet(tup_loc),
                                        ty: Type::Tuple(elem_tys.clone()),
                                        span: *span,
                                    }),
                                    struct_id: u32::MAX,
                                    field_idx: i as u32,
                                    offset: *off,
                                },
                                ty: fty.clone(),
                                span: *span,
                            },
                            span: *span,
                        });
                    }
                }
                TypedStmt::Expr(TypedExpr {
                    kind: TypedExprKind::Block(TypedBlock {
                        stmts,
                        tail: None,
                        ty: Type::Void,
                    }),
                    ty: Type::Void,
                    span: *span,
                })
            }
            Stmt::Assign { name, op, value, span } => {
                if let Some(local) = self.lookup_local(name) {
                    if !local.mutable {
                        self.checker.diags.error_with_hint(
                            crate::trf!("no se puede reasignar la variable inmutable '{}'", "cannot reassign immutable variable '{}'", name),
                            *span,
                            if local.captured {
                                crate::trf!("una función anónima usa una copia de '{}'; para cambiarla desde dentro, guárdala en una caja con 'ref_new' (std/ref)", "an anonymous function uses a copy of '{}'; to change it from inside, keep it in a box with 'ref_new' (std/ref)", name)
                            } else {
                                crate::trf!("declárala como 'let mut {} = ...' si necesita cambiar", "declare it as 'let mut {} = ...' if it needs to change", name)
                            },
                        );
                    }
                    let val_expr = self.check_assigned(name, *op, value, &local.ty);
                    if !types_compatible(&local.ty, &val_expr.ty) {
                        self.checker.diags.error(
                            crate::trf!(
                                "incompatibilidad de tipos al asignar '{}': se esperaba '{}', se encontró '{}'",
                                "type mismatch assigning '{}': expected '{}', found '{}'",
                                name,
                                self.checker.type_label(&local.ty),
                                self.checker.type_label(&val_expr.ty)
                            ),
                            value.span,
                        );
                    }
                    TypedStmt::LocalSet {
                        idx: local.idx,
                        value: val_expr,
                        span: *span,
                    }
                } else if let Some(glob) = self.checker.globals_map.get(name).cloned() {
                    if !glob.mutable {
                        self.checker.diags.error_with_hint(
                            crate::trf!("no se puede reasignar la constante global '{}'", "cannot reassign global constant '{}'", source_name(name)),
                            *span,
                            crate::trf!("declárala como 'mut {}: ...' en el nivel superior", "declare it as 'mut {}: ...' at the top level", name),
                        );
                    }
                    let val_expr = self.check_assigned(name, *op, value, &glob.ty);
                    if !types_compatible(&glob.ty, &val_expr.ty) {
                        self.checker.diags.error(
                            crate::trf!(
                                "incompatibilidad de tipos al asignar global '{}': se esperaba '{}', se encontró '{}'",
                                "type mismatch assigning global '{}': expected '{}', found '{}'",
                                source_name(name),
                                self.checker.type_label(&glob.ty),
                                self.checker.type_label(&val_expr.ty)
                            ),
                            value.span,
                        );
                    }
                    TypedStmt::GlobalSet {
                        idx: glob.idx,
                        value: val_expr,
                        span: *span,
                    }
                } else {
                    self.checker.diags.error_with_hint(
                        crate::trf!("variable '{}' no declarada", "variable '{}' is not declared", name),
                        *span,
                        crate::trf!("la primera vez se escribe `let mut {} = ...`", "the first time, write `let mut {} = ...`", name),
                    );
                    // En `x += y`, `x` ya tiene su error.
                    let val_expr = self.check_expr(assigned_operand(*op, value), None);
                    TypedStmt::Expr(val_expr)
                }
            }
            Stmt::While { cond, body, span } => {
                let cond_expr = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &cond_expr.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "la condición de 'while' debe ser 'bool', se encontró '{}'",
                            "the condition of 'while' must be 'bool', found '{}'",
                            self.checker.type_label(&cond_expr.ty)
                        ),
                        cond.span,
                    );
                }
                self.loop_depth += 1;
                let typed_body = self.check_block(body);
                self.warn_lost_tail(&typed_body, body);
                self.loop_depth -= 1;
                TypedStmt::While {
                    cond: cond_expr,
                    body: typed_body,
                    span: *span,
                }
            }
            Stmt::For { var, iter, end, body, span } => {
                let local = |idx: u32, ty: &Type| TypedExpr {
                    kind: TypedExprKind::LocalGet(idx),
                    ty: ty.clone(),
                    span: *span,
                };
                let int = |n: i32| TypedExpr { kind: TypedExprKind::I32Const(n), ty: Type::I32, span: *span };
                let set = |idx: u32, value: TypedExpr| TypedStmt::LocalSet { idx, value, span: *span };

                let idx_loc = self.alloc_temp("__for_idx", Type::I32);
                // Los límites y la lista se calculan una vez, antes de la primera vuelta.
                let (before, limit, elem) = if let Some(end) = end {
                    let from = self.check_range_end(iter);
                    let to = self.check_range_end(end);
                    let end_loc = self.alloc_temp("__for_end", Type::I32);
                    (vec![set(idx_loc, from), set(end_loc, to)], local(end_loc, &Type::I32), local(idx_loc, &Type::I32))
                } else {
                    let iter_t = self.check_expr(iter, None);
                    let elem_ty = match &iter_t.ty {
                        Type::List(inner) => (**inner).clone(),
                        other => {
                            let hint = (*other == Type::I32).then(|| crate::i18n::tr("para contar escribe `for i in 0..n`", "to count, write `for i in 0..n`").to_string());
                            self.checker.error_maybe_hint(
                                crate::trf!(
                                    "'for .. in' requiere una lista '[T]', se encontró '{}'",
                                    "'for .. in' requires a list '[T]', found '{}'",
                                    self.checker.type_label(other)
                                ),
                                iter.span,
                                hint,
                            );
                            Type::Unknown
                        }
                    };
                    let list_ty = iter_t.ty.clone();
                    let list_loc = self.alloc_temp("__for_list", list_ty.clone());
                    let limit = TypedExpr {
                        kind: TypedExprKind::IntrinsicCall {
                            intrinsic: Intrinsic::ListLen,
                            args: vec![local(list_loc, &list_ty)],
                        },
                        ty: Type::I32,
                        span: *span,
                    };
                    let elem = TypedExpr {
                        kind: TypedExprKind::ListGet {
                            target: Box::new(local(list_loc, &list_ty)),
                            index: Box::new(local(idx_loc, &Type::I32)),
                            elem_ty: elem_ty.clone(),
                            checked: true,
                        },
                        ty: elem_ty,
                        span: *span,
                    };
                    (vec![set(list_loc, iter_t), set(idx_loc, int(0))], limit, elem)
                };

                self.push_scope();
                let elem_loc = self.alloc_local(var.clone(), false, elem.ty.clone());
                self.loop_depth += 1;
                let mut typed_body = self.check_block(body);
                self.warn_lost_tail(&typed_body, body);
                self.loop_depth -= 1;
                self.pop_scope();

                // El contador avanza antes del cuerpo, para que `continue` no lo salte.
                let next = TypedExpr {
                    kind: TypedExprKind::Binary {
                        op: BinaryOp::Add,
                        lhs: Box::new(local(idx_loc, &Type::I32)),
                        rhs: Box::new(int(1)),
                        operand_ty: Type::I32,
                    },
                    ty: Type::I32,
                    span: *span,
                };
                let mut loop_stmts = vec![set(elem_loc, elem), set(idx_loc, next)];
                loop_stmts.append(&mut typed_body.stmts);
                typed_body.stmts = loop_stmts;

                let while_cond = TypedExpr {
                    kind: TypedExprKind::Binary {
                        op: BinaryOp::Lt,
                        lhs: Box::new(local(idx_loc, &Type::I32)),
                        rhs: Box::new(limit),
                        operand_ty: Type::I32,
                    },
                    ty: Type::Bool,
                    span: *span,
                };
                let mut stmts = before;
                stmts.push(TypedStmt::While { cond: while_cond, body: typed_body, span: *span });

                TypedStmt::Expr(TypedExpr {
                    kind: TypedExprKind::Block(TypedBlock {
                        stmts,
                        tail: None,
                        ty: Type::Void,
                    }),
                    ty: Type::Void,
                    span: *span,
                })
            }
            Stmt::Break(span) => {
                if self.loop_depth == 0 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'break' solo puede usarse dentro de un ciclo", "'break' can only be used inside a loop"), *span);
                }
                TypedStmt::Break(*span)
            }
            Stmt::Continue(span) => {
                if self.loop_depth == 0 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'continue' solo puede usarse dentro de un ciclo", "'continue' can only be used inside a loop"), *span);
                }
                TypedStmt::Continue(*span)
            }
            Stmt::Return { value, span } => {
                if self.infer_ret
                    && let Some(v) = value {
                        let ve = self.check_expr(v, None);
                        if ve.ty != Type::Never {
                            self.infer_ret = false;
                            self.ret_type = ve.ty.clone();
                        }
                        return TypedStmt::Return(Some(ve), *span);
                    }
                let ret_ty = self.ret_type.clone();
                match (value, &ret_ty) {
                    (None, Type::Void) => TypedStmt::Return(None, *span),
                    (None, _) => {
                        self.checker.diags.error(
                            crate::trf!(
                                "se esperaba un valor de retorno de tipo '{}'",
                                "expected a return value of type '{}'",
                                self.checker.type_label(&ret_ty)
                            ),
                            *span,
                        );
                        TypedStmt::Return(None, *span)
                    }
                    (Some(v), Type::Void) => {
                        let ve = self.check_expr(v, None);
                        self.checker.diags.error(
                            crate::i18n::tr("una función 'void' no debe devolver un valor en 'return'", "a 'void' function must not return a value in 'return'"),
                            v.span,
                        );
                        TypedStmt::Return(Some(ve), *span)
                    }
                    (Some(v), _) => {
                        let ve = self.check_expr(v, Some(&ret_ty));
                        if !types_compatible(&ret_ty, &ve.ty) {
                            self.checker.diags.error(
                                crate::trf!(
                                    "tipo de retorno inválido: se esperaba '{}', se encontró '{}'",
                                    "invalid return type: expected '{}', found '{}'",
                                    self.checker.type_label(&ret_ty),
                                    self.checker.type_label(&ve.ty)
                                ),
                                v.span,
                            );
                        }
                        TypedStmt::Return(Some(ve), *span)
                    }
                }
            }
            Stmt::Expr(e) => {
                let value = self.check_expr(e, None);
                self.warn_lost_error(&value, e);
                TypedStmt::Expr(value)
            }
        }
    }

    fn expr_to_str(&mut self, te: TypedExpr) -> TypedExpr {
        let span = te.span;
        match te.ty {
            Type::Str => te,
            Type::I32 => TypedExpr {
                kind: TypedExprKind::IntrinsicCall {
                    intrinsic: Intrinsic::IntToStr,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::I64 => TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(I64_TO_STR).func_idx,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::F32 => self.expr_to_str(TypedExpr {
                kind: TypedExprKind::Cast {
                    expr: Box::new(te),
                    from: Type::F32,
                    to: Type::F64,
                },
                ty: Type::F64,
                span,
            }),
            Type::F64 => TypedExpr {
                kind: TypedExprKind::IntrinsicCall {
                    intrinsic: Intrinsic::FloatToStr,
                    args: vec![te],
                },
                ty: Type::Str,
                span,
            },
            Type::Bool => {
                let t_ptr = self.checker.string_pool.intern("true");
                let f_ptr = self.checker.string_pool.intern("false");
                TypedExpr {
                    kind: TypedExprKind::If {
                        cond: Box::new(te),
                        then_branch: TypedBlock {
                            stmts: Vec::new(),
                            tail: Some(Box::new(TypedExpr {
                                kind: TypedExprKind::StrPtr(t_ptr),
                                ty: Type::Str,
                                span,
                            })),
                            ty: Type::Str,
                        },
                        else_branch: Some(Box::new(TypedExpr {
                            kind: TypedExprKind::StrPtr(f_ptr),
                            ty: Type::Str,
                            span,
                        })),
                    },
                    ty: Type::Str,
                    span,
                }
            }
            other => {
                self.checker.diags.error(
                    crate::trf!(
                        "no se puede interpolar tipo '{}' en cadena (usa números, bool o str)",
                        "cannot interpolate type '{}' in a string (use numbers, bool or str)",
                        self.checker.type_label(&other)
                    ),
                    span,
                );
                let ptr = self.checker.string_pool.intern("");
                TypedExpr {
                    kind: TypedExprKind::StrPtr(ptr),
                    ty: Type::Str,
                    span,
                }
            }
        }
    }

    pub(super) fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> TypedExpr {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(v, suf) => {
                let ty = match suf {
                    IntSuffix::I32 => Type::I32,
                    IntSuffix::I64 => Type::I64,
                    IntSuffix::Default => match expected {
                        Some(Type::I64) => Type::I64,
                        _ => Type::I32,
                    },
                };
                match ty {
                    Type::I64 => TypedExpr {
                        kind: TypedExprKind::I64Const(*v),
                        ty: Type::I64,
                        span,
                    },
                    _ => {
                        if *v < i32::MIN as i64 || *v > i32::MAX as i64 {
                            self.checker
                                .diags
                                .error(crate::i18n::tr("literal entero fuera de rango para int (i32)", "integer literal out of range for int (i32)"), span);
                        }
                        TypedExpr {
                            kind: TypedExprKind::I32Const(*v as i32),
                            ty: Type::I32,
                            span,
                        }
                    }
                }
            }
            ExprKind::Float(v, suf) => {
                let ty = match suf {
                    FloatSuffix::F32 => Type::F32,
                    FloatSuffix::F64 => Type::F64,
                    FloatSuffix::Default => match expected {
                        Some(Type::F32) => Type::F32,
                        _ => Type::F64,
                    },
                };
                match ty {
                    Type::F32 => TypedExpr {
                        kind: TypedExprKind::F32Const(*v as f32),
                        ty: Type::F32,
                        span,
                    },
                    _ => TypedExpr {
                        kind: TypedExprKind::F64Const(*v),
                        ty: Type::F64,
                        span,
                    },
                }
            }
            ExprKind::Bool(b) => TypedExpr {
                kind: TypedExprKind::I32Const(if *b { 1 } else { 0 }),
                ty: Type::Bool,
                span,
            },
            ExprKind::Str(s) => {
                let ptr = self.checker.string_pool.intern(s);
                TypedExpr {
                    kind: TypedExprKind::StrPtr(ptr),
                    ty: Type::Str,
                    span,
                }
            }
            ExprKind::StrInterp(parts) => {
                if parts.is_empty() {
                    let ptr = self.checker.string_pool.intern("");
                    return TypedExpr {
                        kind: TypedExprKind::StrPtr(ptr),
                        ty: Type::Str,
                        span,
                    };
                }
                let mut acc = {
                    let te = self.check_expr(&parts[0], None);
                    self.expr_to_str(te)
                };
                for p in &parts[1..] {
                    let te = self.check_expr(p, None);
                    let s = self.expr_to_str(te);
                    acc = TypedExpr {
                        kind: TypedExprKind::StrConcat {
                            lhs: Box::new(acc),
                            rhs: Box::new(s),
                        },
                        ty: Type::Str,
                        span,
                    };
                }
                acc
            }
            ExprKind::Placeholder => {
                self.checker.diags.error(
                    crate::i18n::tr("el marcador '_' solo puede usarse dentro de una llamada con '|>'", "the '_' placeholder can only be used inside a call with '|>'"),
                    span,
                );
                failed(span)
            }
            ExprKind::Var(name) => {
                if let Some(local) = self.lookup_local(name) {
                    TypedExpr {
                        kind: TypedExprKind::LocalGet(local.idx),
                        ty: local.ty,
                        span,
                    }
                } else if let Some(glob) = self.checker.globals_map.get(name) {
                    TypedExpr {
                        kind: TypedExprKind::GlobalGet(glob.idx),
                        ty: glob.ty.clone(),
                        span,
                    }
                } else if let Some(sig) = self.checker.func_sigs.get(name).cloned() {
                    self.checker.restrict_import(sig.func_idx, span);
                    let table_idx = self.checker.intern_named_fn_wrapper(&sig);
                    TypedExpr {
                        kind: TypedExprKind::ClosureNew {
                            table_idx,
                            captures: Vec::new(),
                        },
                        ty: Type::Fn {
                            params: sig.params,
                            ret: Box::new(sig.ret),
                        },
                        span,
                    }
                } else if self.checker.generic_funcs.contains_key(name) {
                    self.generic_fn_value(name, expected, span)
                } else {
                    if name.ends_with("_to_json") || name.ends_with("_from_json") {
                        // Suele venir de un campo de un tipo `json` cuyo tipo no lo es.
                        let hint = crate::i18n::tr("esa función la crea `json` delante de `struct` o `enum`", "that function is created by `json` before `struct` or `enum`");
                        self.checker.error_unknown(crate::i18n::tr("identificador no definido", "undefined identifier"), name, span, Some(hint.into()));
                    } else {
                        let hint = hints::unknown_name(name, self.visible_names());
                        self.checker.error_unknown(crate::i18n::tr("identificador no definido", "undefined identifier"), name, span, hint);
                    }
                    failed(span)
                }
            }
            // `-2147483648` cabe en `int` aunque `2147483648` no.
            ExprKind::Unary(UnaryOp::Neg, inner) if matches!(inner.kind, ExprKind::Int(..)) => {
                let ExprKind::Int(v, suf) = inner.kind else {
                    unreachable!("lo comprueba la condición");
                };
                let negated = Expr {
                    kind: ExprKind::Int(v.wrapping_neg(), suf),
                    span,
                };
                self.check_expr(&negated, expected)
            }
            ExprKind::Unary(op, inner) => {
                let inner_t = self.check_expr(inner, expected);
                match op {
                    UnaryOp::Neg => {
                        if !inner_t.ty.is_numeric() && inner_t.ty != Type::Never {
                            self.checker.diags.error(
                                crate::trf!(
                                    "operador unario '-' requiere tipo numérico, se encontró '{}'",
                                    "unary operator '-' requires a numeric type, found '{}'",
                                    self.checker.type_label(&inner_t.ty)
                                ),
                                span,
                            );
                        }
                        let ty = inner_t.ty.clone();
                        TypedExpr {
                            kind: TypedExprKind::Unary {
                                op: UnaryOp::Neg,
                                expr: Box::new(inner_t),
                            },
                            ty,
                            span,
                        }
                    }
                    UnaryOp::Not => {
                        if !types_compatible(&Type::Bool, &inner_t.ty) {
                            self.checker.diags.error(
                                crate::trf!(
                                    "operador 'not' requiere 'bool', se encontró '{}'",
                                    "operator 'not' requires 'bool', found '{}'",
                                    self.checker.type_label(&inner_t.ty)
                                ),
                                span,
                            );
                        }
                        TypedExpr {
                            kind: TypedExprKind::Unary {
                                op: UnaryOp::Not,
                                expr: Box::new(inner_t),
                            },
                            ty: Type::Bool,
                            span,
                        }
                    }
                }
            }
            ExprKind::Binary(op, lhs, rhs) => self.check_binary(*op, lhs, rhs, expected, span),
            ExprKind::Cast(inner, target) => {
                let to = self.checker.resolve_type(target, span);
                let inner_t = self.check_expr(inner, None);
                let from = inner_t.ty.clone();
                let valid = from == to
                    || (from.is_numeric() && to.is_numeric())
                    || (from == Type::Bool && to == Type::I32)
                    || (from == Type::I32 && to == Type::Bool);
                if !valid && from != Type::Never {
                    self.checker.diags.error(
                        crate::trf!(
                            "conversión inválida de '{}' a '{}'",
                            "invalid conversion from '{}' to '{}'",
                            self.checker.type_label(&from),
                            self.checker.type_label(&to)
                        ),
                        span,
                    );
                }
                TypedExpr {
                    kind: TypedExprKind::Cast {
                        expr: Box::new(inner_t),
                        from,
                        to: to.clone(),
                    },
                    ty: to,
                    span,
                }
            }
            ExprKind::Call {
                callee,
                type_args,
                args,
            } => self.check_call(callee, type_args, args, expected, span),
            ExprKind::StructLit {
                name,
                type_args,
                spread,
                fields,
            } => self.check_struct_lit(name, type_args, spread.as_deref(), fields, expected, span),
            ExprKind::FieldAccess { target, field } => {
                // Soporte para `alias.global` / `alias.fn`
                if let ExprKind::Var(alias) = &target.kind
                    && self.checker.is_module_alias(alias, span)
                        && self.lookup_local(alias).is_none()
                    {
                        let field = self.html_member(alias, field, span, true, None);
                        if self.html_missing(alias, &field, span) {
                            return failed(span);
                        }
                        let qual = format!("{}.{}", alias, field);
                        let Some(mangled) = self.checker.resolve_qualified_name(&qual, span) else {
                            return failed(span);
                        };
                        if let Some(glob) = self.checker.globals_map.get(&mangled) {
                            return TypedExpr {
                                kind: TypedExprKind::GlobalGet(glob.idx),
                                ty: glob.ty.clone(),
                                span,
                            };
                        } else if let Some(sig) = self.checker.func_sigs.get(&mangled).cloned() {
                            self.checker.restrict_import(sig.func_idx, span);
                            let table_idx = self.checker.intern_named_fn_wrapper(&sig);
                            return TypedExpr {
                                kind: TypedExprKind::ClosureNew {
                                    table_idx,
                                    captures: Vec::new(),
                                },
                                ty: Type::Fn {
                                    params: sig.params,
                                    ret: Box::new(sig.ret),
                                },
                                span,
                            };
                        } else if self.checker.generic_funcs.contains_key(&mangled) {
                            return self.generic_fn_value(&mangled, expected, span);
                        }
                        self.checker.diags.error(crate::trf!("'{}' es un tipo, no un valor", "'{}' is a type, not a value", qual), span);
                        return failed(span);
                    }

                let tgt = self.check_expr(target, None);
                if let Type::Struct(sid) = tgt.ty {
                    let layout = &self.checker.structs[sid as usize];
                    if let Some((fidx, (_, fty, offset))) = layout
                        .fields
                        .iter()
                        .enumerate()
                        .find(|(_, (n, _, _))| n == field)
                    {
                        TypedExpr {
                            kind: TypedExprKind::FieldGet {
                                target: Box::new(tgt),
                                struct_id: sid,
                                field_idx: fidx as u32,
                                offset: *offset,
                            },
                            ty: fty.clone(),
                            span,
                        }
                    } else {
                        let names: Vec<&str> = layout.fields.iter().map(|(n, _, _)| n.as_str()).collect();
                        let hint = match hints::closest(field, names.iter().copied()) {
                            Some(near) => crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", near),
                            None => crate::trf!("sus campos son: {}", "its fields are: {}", names.join(", ")),
                        };
                        let text = crate::trf!("el struct '{}' no tiene el campo '{}'", "struct '{}' has no field '{}'", layout.label, field);
                        self.checker.diags.error_with_hint(text, span, hint);
                        failed(span)
                    }
                } else {
                    let hint = match &tgt.ty {
                        Type::List(_) => Some(hints::method("list", var_name(target).unwrap_or(crate::i18n::tr("lista", "list")), field)),
                        Type::Str => Some(hints::method("str", var_name(target).unwrap_or(crate::i18n::tr("texto", "text")), field)),
                        Type::Option(_) => Some(crate::i18n::tr("puede faltar: léelo con `match` y sus casos `Some(x)` y `None`", "it may be missing: read it with `match` and its cases `Some(x)` and `None`").into()),
                        Type::Result(..) => Some(crate::i18n::tr("puede haber fallado: léelo con `match` y sus casos `Ok(x)` y `Err(e)`", "it may have failed: read it with `match` and its cases `Ok(x)` and `Err(e)`").into()),
                        Type::Enum(_) => Some(crate::i18n::tr("lo que lleva un enum se lee con `match`", "what an enum carries is read with `match`").into()),
                        _ => None,
                    };
                    let text = crate::trf!(
                        "acceso a campo '.{}' requiere un struct, se encontró '{}'",
                        "accessing field '.{}' requires a struct, found '{}'",
                        field,
                        self.checker.type_label(&tgt.ty)
                    );
                    self.checker.error_maybe_hint(text, span, hint);
                    failed(span)
                }
            }
            ExprKind::TupleLit(elems) => {
                let mut typed = Vec::with_capacity(elems.len());
                let mut tys = Vec::with_capacity(elems.len());
                for (i, el) in elems.iter().enumerate() {
                    let hint = match expected {
                        Some(Type::Tuple(es)) => es.get(i),
                        _ => None,
                    };
                    let te = self.check_expr(el, hint);
                    tys.push(te.ty.clone());
                    typed.push(te);
                }
                let (layout, size) = tuple_layout(&tys);
                let fields = layout
                    .into_iter()
                    .zip(typed)
                    .map(|((fty, off), e)| (off, fty, e))
                    .collect();
                TypedExpr {
                    kind: TypedExprKind::StructNew {
                        struct_id: u32::MAX,
                        size,
                        fields,
                    },
                    ty: Type::Tuple(tys),
                    span,
                }
            }
            ExprKind::TupleIndex { target, index } => {
                let tgt = self.check_expr(target, None);
                if let Type::Tuple(elems) = &tgt.ty {
                    let (layout, _) = tuple_layout(elems);
                    if let Some((fty, off)) = layout.get(*index as usize) {
                        TypedExpr {
                            kind: TypedExprKind::FieldGet {
                                target: Box::new(tgt),
                                struct_id: u32::MAX,
                                field_idx: *index,
                                offset: *off,
                            },
                            ty: fty.clone(),
                            span,
                        }
                    } else {
                        self.checker.diags.error(
                            crate::trf!("índice de tupla '{}' fuera de rango", "tuple index '{}' out of range", index),
                            span,
                        );
                        failed(span)
                    }
                } else {
                    self.checker.diags.error(
                        crate::trf!(
                            "acceso '.{}' requiere una tupla, se encontró '{}'",
                            "access '.{}' requires a tuple, found '{}'",
                            index,
                            self.checker.type_label(&tgt.ty)
                        ),
                        span,
                    );
                    failed(span)
                }
            }
            ExprKind::EnumLit {
                enum_name,
                type_args,
                variant,
                args,
            } => self.check_enum_lit(enum_name, type_args, variant, args, expected, span),
            ExprKind::ListLit(elems) => {
                let hint_elem = match expected {
                    Some(Type::List(inner)) => Some(inner.as_ref()),
                    _ => None,
                };
                let mut typed_elems = Vec::with_capacity(elems.len());
                let mut elem_ty = hint_elem.cloned();
                for el in elems {
                    let te = self.check_expr(el, elem_ty.as_ref());
                    if elem_ty.is_none() {
                        elem_ty = Some(te.ty.clone());
                    } else if let Some(et) = &elem_ty
                        && !types_compatible(et, &te.ty) {
                            self.checker.diags.error(
                                crate::trf!(
                                    "elemento de lista incompatible: se esperaba '{}', se encontró '{}'",
                                    "incompatible list element: expected '{}', found '{}'",
                                    self.checker.type_label(et),
                                    self.checker.type_label(&te.ty)
                                ),
                                el.span,
                            );
                        }
                    typed_elems.push(te);
                }
                let final_elem = elem_ty.unwrap_or(Type::I32);
                TypedExpr {
                    kind: TypedExprKind::ListNew {
                        elem_ty: final_elem.clone(),
                        elems: typed_elems,
                    },
                    ty: Type::List(Box::new(final_elem)),
                    span,
                }
            }
            ExprKind::Index { target, index } => {
                let tgt = self.check_expr(target, None);
                let idx = self.check_expr(index, Some(&Type::I32));
                if !types_compatible(&Type::I32, &idx.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "el índice de lista debe ser 'int', se encontró '{}'",
                            "the list index must be 'int', found '{}'",
                            self.checker.type_label(&idx.ty)
                        ),
                        index.span,
                    );
                }
                match tgt.ty.clone() {
                    Type::List(elem_ty) => TypedExpr {
                        kind: TypedExprKind::ListGet {
                            target: Box::new(tgt),
                            index: Box::new(idx),
                            elem_ty: (*elem_ty).clone(),
                            checked: true,
                        },
                        ty: *elem_ty,
                        span,
                    },
                    other => {
                        self.checker.diags.error(
                            crate::trf!("no se puede indexar el tipo '{}'", "cannot index type '{}'", self.checker.type_label(&other)),
                            span,
                        );
                        failed(span)
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => self.check_match(scrutinee, arms, expected, span),
            ExprKind::Lambda { params, ret, body } => {
                let (known, known_ret) = match expected {
                    Some(Type::Fn { params, ret }) => {
                        (Some(params.iter().cloned().map(Some).collect::<Vec<_>>()), Some((**ret).clone()))
                    }
                    Some(Type::Unknown) => (Some(vec![Some(Type::Unknown); params.len()]), None),
                    _ => (None, None),
                };
                self.check_lambda(params, ret.as_ref(), body, known.as_deref(), known_ret, span)
            }
            ExprKind::Assert { cond, msg } => {
                let c = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &c.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "'assert' espera condición 'bool', se encontró '{}'",
                            "'assert' expects a 'bool' condition, found '{}'",
                            self.checker.type_label(&c.ty)
                        ),
                        cond.span,
                    );
                }
                let msg = match &msg.kind {
                    ExprKind::Str(s) => self.checker.message(s),
                    _ => {
                        self.checker
                            .diags
                            .error(crate::i18n::tr("'assert' requiere un literal de cadena como mensaje", "'assert' requires a string literal as its message"), msg.span);
                        0
                    }
                };
                TypedExpr {
                    kind: TypedExprKind::Assert {
                        cond: Box::new(c),
                        msg,
                        line: span.line,
                        col: span.col,
                    },
                    ty: Type::Void,
                    span,
                }
            }
            ExprKind::Panic { msg } => {
                let msg = match &msg.kind {
                    ExprKind::Str(s) => self.checker.message(s),
                    _ => {
                        self.checker
                            .diags
                            .error(crate::i18n::tr("'panic' requiere un literal de cadena como mensaje", "'panic' requires a string literal as its message"), msg.span);
                        0
                    }
                };
                TypedExpr {
                    kind: TypedExprKind::Panic {
                        msg,
                        line: span.line,
                        col: span.col,
                    },
                    ty: Type::Never,
                    span,
                }
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_t = self.check_expr(cond, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &cond_t.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "la condición de 'if' debe ser 'bool', se encontró '{}'",
                            "the condition of 'if' must be 'bool', found '{}'",
                            self.checker.type_label(&cond_t.ty)
                        ),
                        cond.span,
                    );
                }
                let then_t = self.check_block_with_expected(then_branch, expected);
                if let Some(else_e) = else_branch {
                    let else_t = self.check_expr(else_e, expected);
                    if let Some(ty) = unify_branch_types(&then_t.ty, &else_t.ty) {
                        TypedExpr {
                            kind: TypedExprKind::If {
                                cond: Box::new(cond_t),
                                then_branch: then_t,
                                else_branch: Some(Box::new(else_t)),
                            },
                            ty,
                            span,
                        }
                    } else {
                        self.checker.diags.error(
                            crate::trf!(
                                "las ramas 'if' y 'else' tienen tipos incompatibles: '{}' vs '{}'",
                                "the 'if' and 'else' branches have incompatible types: '{}' vs '{}'",
                                self.checker.type_label(&then_t.ty),
                                self.checker.type_label(&else_t.ty)
                            ),
                            span,
                        );
                        TypedExpr {
                            kind: TypedExprKind::If {
                                cond: Box::new(cond_t),
                                then_branch: then_t,
                                else_branch: Some(Box::new(else_t)),
                            },
                            ty: Type::Unknown,
                            span,
                        }
                    }
                } else {
                    if then_t.ty != Type::Void && then_t.ty != Type::Never {
                        self.checker.diags.error(
                            crate::trf!(
                                "un 'if' sin 'else' debe evaluar a 'void', se encontró '{}'",
                                "an 'if' without 'else' must evaluate to 'void', found '{}'",
                                self.checker.type_label(&then_t.ty)
                            ),
                            then_branch.span,
                        );
                    }
                    TypedExpr {
                        kind: TypedExprKind::If {
                            cond: Box::new(cond_t),
                            then_branch: then_t,
                            else_branch: None,
                        },
                        ty: Type::Void,
                        span,
                    }
                }
            }
            ExprKind::Block(blk) => {
                let tb = self.check_block_with_expected(blk, expected);
                let ty = tb.ty.clone();
                TypedExpr {
                    kind: TypedExprKind::Block(tb),
                    ty,
                    span,
                }
            }
        }
    }

    /// Nombre de la función genérica a la que se refiere `expr`, si es una.
    fn generic_fn_name(&self, expr: &Expr) -> Option<String> {
        let name = match &expr.kind {
            ExprKind::Var(n) if self.lookup_local(n).is_none() => n.clone(),
            ExprKind::FieldAccess { target, field } => {
                let ExprKind::Var(alias) = &target.kind else {
                    return None;
                };
                if self.lookup_local(alias).is_some() {
                    return None;
                }
                let syms = self.checker.module_aliases.get(&expr.span.file_id)?.get(alias)?;
                syms.get(field)?.1.clone()
            }
            _ => return None,
        };
        let taken = self.checker.globals_map.contains_key(&name) || self.checker.func_sigs.contains_key(&name);
        (!taken && self.checker.generic_funcs.contains_key(&name)).then_some(name)
    }

    /// Una función genérica usada como valor. Sus tipos salen del tipo que se espera ahí.
    fn generic_fn_value(&mut self, name: &str, expected: Option<&Type>, span: Span) -> TypedExpr {
        let failed = TypedExpr {
            kind: TypedExprKind::I32Const(0),
            ty: Type::Never,
            span,
        };
        let decl = self.checker.generic_funcs[name].clone();
        let mut bindings = HashMap::new();
        if let Some(Type::Fn { params, ret }) = expected {
            for (p, a) in decl.params.iter().zip(params) {
                self.checker.unify_type_pattern(&p.ty, a, p.span, &decl.type_params, &mut bindings);
            }
            self.checker.unify_type_pattern(&decl.ret, ret, decl.span, &decl.type_params, &mut bindings);
        }
        let args: Option<Vec<Type>> = decl.type_params.iter().map(|tp| bindings.get(tp).cloned()).collect();
        let Some(args) = args else {
            self.checker.diags.error_with_hint(
                crate::trf!("no se sabe con qué tipos usar la función genérica '{}'", "cannot tell which types to use for generic function '{}'", source_name(name)),
                span,
                crate::i18n::tr("indica el tipo de la función, por ejemplo 'let f: fn(int) -> int = ...', o usa '|x: int| ...'", "state the type of the function, for example 'let f: fn(int) -> int = ...', or use '|x: int| ...'"),
            );
            return failed;
        };
        let Some(sig) = self.checker.instantiate_func(name, args, span) else {
            return failed;
        };
        let table_idx = self.checker.intern_named_fn_wrapper(&sig);
        TypedExpr {
            kind: TypedExprKind::ClosureNew {
                table_idx,
                captures: Vec::new(),
            },
            ty: Type::Fn {
                params: sig.params,
                ret: Box::new(sig.ret),
            },
            span,
        }
    }

    fn check_call(
        &mut self,
        callee: &Expr,
        type_args: &[TypeName],
        args: &[Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        // Llamada cualificada `alias.fn(...)`
        let direct_name = match &callee.kind {
            ExprKind::Var(n) => Some(n.clone()),
            ExprKind::FieldAccess { target, field } => {
                if let ExprKind::Var(alias) = &target.kind {
                    if self.checker.is_module_alias(alias, span)
                        && self.lookup_local(alias).is_none()
                    {
                        let field = self.html_member(alias, field, span, false, Some(args.len()));
                        if self.html_missing(alias, &field, span) {
                            return self.fail_with(args, span);
                        }
                        let qual = format!("{}.{}", alias, field);
                        let Some(name) = self.checker.resolve_qualified_name(&qual, span) else {
                            return self.fail_with(args, span);
                        };
                        Some(name)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        // Una variable local que contiene una función oculta a la función global del
        // mismo nombre. Una local de otro tipo (`let len = len(xs)`) no la oculta.
        let direct_name = direct_name.filter(|n| {
            !matches!(self.lookup_local(n), Some(LocalBinding { ty: Type::Fn { .. }, .. }))
        });

        if let Some(name) = direct_name {
            // Las funciones auxiliares, y los módulos que no ven una función del programa con el
            // mismo nombre, usan la del lenguaje.
            let forced = name.strip_prefix(loader::INTRINSIC_PREFIX);
            if forced.is_some() || span.file_id == BUILTIN_FILE {
                let name = forced.unwrap_or(&name);
                if let Some(intr) = Intrinsic::from_name(name) {
                    return self.check_intrinsic(intr, name, args, span);
                }
            }
            // Una lista estática por cada tipo concreto. Permite reencontrar un valor cuyo tipo se
            // había perdido, sin conversiones: con otro tipo, es otra lista.
            if let ("app_slot", [ty]) = (name.as_str(), type_args)
                && self.checker.std_files.contains(&span.file_id)
            {
                let ty = self.checker.resolve_type(ty, span);
                let pool = &mut self.checker.string_pool;
                let ptr = *self.checker.type_slots.entry(ty.clone()).or_insert_with(|| pool.alloc_empty_list());
                return TypedExpr { kind: TypedExprKind::I32Const(ptr as i32), ty: Type::List(Box::new(ty)), span };
            }
            if let Some(sig) = self.checker.func_sigs.get(&name).cloned() {
                self.checker.restrict_import(sig.func_idx, span);
                return self.finish_direct_call(&name, sig, args, span);
            }

            if let Some(gdecl) = self.checker.generic_funcs.get(&name).cloned() {
                let mut bindings: HashMap<String, Type> = HashMap::new();
                if !type_args.is_empty() {
                    for (tp, ta) in gdecl.type_params.iter().zip(type_args) {
                        bindings.insert(tp.clone(), self.checker.resolve_type(ta, span));
                    }
                }
                let mut pre_args: Vec<Option<TypedExpr>> = vec![None; args.len()];
                // Tipo de un parámetro con lo inferido hasta el momento.
                let param_type = |checker: &mut Checker, ty: &TypeName, span: Span, bindings: &HashMap<String, Type>| {
                    let env = gdecl
                        .type_params
                        .iter()
                        .map(|tp| (tp.clone(), bindings.get(tp).cloned().unwrap_or(Type::I32)))
                        .collect();
                    let saved_env = std::mem::replace(&mut checker.type_env, env);
                    let ty = checker.resolve_type(ty, span);
                    checker.type_env = saved_env;
                    ty
                };
                // Paso 1: chequear lo que tiene tipo propio para inferir parámetros de tipo
                let generic_fns: Vec<bool> =
                    args.iter().map(|a| self.generic_fn_name(a).is_some()).collect();
                for (i, arg) in args.iter().enumerate() {
                    if !matches!(arg.kind, ExprKind::Lambda { .. }) && !generic_fns[i] {
                        // Si ya se conoce el tipo, `None` y `[]` lo toman de ahí.
                        let exp = gdecl
                            .params
                            .get(i)
                            .filter(|p| !mentions_unbound(&p.ty, &gdecl.type_params, &bindings))
                            .map(|p| param_type(self.checker, &p.ty, p.span, &bindings));
                        let te = self.check_expr(arg, exp.as_ref());
                        if let Some(param) = gdecl.params.get(i) {
                            self.checker.unify_type_pattern(&param.ty, &te.ty, param.span, &gdecl.type_params, &mut bindings);
                        }
                        pre_args[i] = Some(te);
                    }
                }
                // Paso 2: chequear las lambdas y funciones genéricas con lo inferido hasta el momento
                let mut typed_args = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    if let Some(te) = pre_args[i].take() {
                        typed_args.push(te);
                        continue;
                    }
                    let param = gdecl.params.get(i);
                    let te = match (&arg.kind, param.map(|p| &p.ty)) {
                        // La lambda recibe lo que ya se sabe; lo que falte lo decide ella.
                        (ExprKind::Lambda { params, ret, body }, Some(TypeName::Fn { params: want, ret: want_ret })) => {
                            // Lo que los argumentos no dicen puede decirlo el sitio donde va el
                            // resultado: `[TableColumn<T>]` da el `T` de cada columna.
                            let mut from_use = bindings.clone();
                            if let Some(expected) = expected {
                                self.checker.unify_type_pattern(&gdecl.ret, expected, span, &gdecl.type_params, &mut from_use);
                            }
                            let mut known = |ty: &TypeName, bindings: &HashMap<String, Type>| {
                                (!mentions_unbound(ty, &gdecl.type_params, bindings))
                                    .then(|| param_type(self.checker, ty, arg.span, bindings))
                            };
                            let known_params: Vec<_> = want.iter().map(|ty| known(ty, &from_use)).collect();
                            let known_ret = known(want_ret, &bindings);
                            self.check_lambda(params, ret.as_ref(), body, Some(&known_params), known_ret, arg.span)
                        }
                        _ => {
                            let exp = param.map(|p| param_type(self.checker, &p.ty, p.span, &bindings));
                            self.check_expr(arg, exp.as_ref())
                        }
                    };
                    if let Some(param) = param {
                        self.checker.unify_type_pattern(&param.ty, &te.ty, param.span, &gdecl.type_params, &mut bindings);
                    }
                    typed_args.push(te);
                }

                let final_type_args: Vec<Type> = gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect();
                let from_std = self.checker.std_files.contains(&gdecl.span.file_id);
                let run = if from_std && source_name(&name) == "app_run_fx" { self.checker.run_with_parts() } else { None };
                let target = run.unwrap_or(&name).to_string();
                // El estado `S` de `app_part<P, S, G>`.
                let part_state = if from_std && source_name(&name) == "app_part" { final_type_args.get(1).cloned() } else { None };
                if let Some(sig) = self.checker.instantiate_func(&target, final_type_args, span) {
                    if typed_args.len() != sig.params.len() {
                        let hint = hints::usage(source_name(&name), sig.params.len());
                        self.checker.error_maybe_hint(
                            crate::trf!(
                                "la función '{}' espera {} argumento(s), se recibieron {}",
                                "function '{}' expects {} argument(s), got {}",
                                source_name(&name),
                                sig.params.len(),
                                typed_args.len()
                            ),
                            span,
                            hint,
                        );
                    }
                    for (i, (ta, exp)) in typed_args.iter().zip(&sig.params).enumerate() {
                        if !types_compatible(exp, &ta.ty) {
                            self.checker.argument_error(&name, &sig.params, i, &ta.ty, args[i].span);
                        }
                    }
                    let from_user = !self.checker.std_files.contains(&span.file_id);
                    let is_run = from_std && matches!(source_name(&name), "app_run" | "app_run_fx");
                    let place = |i: usize| args.get(i).map_or(span, |a| a.span);
                    if is_run && from_user
                        && let Some(model) = typed_args.get(1) {
                            self.warn_ref_in_model(&model.ty, false, place(1));
                        }
                    if let Some(state) = part_state.filter(|_| from_user) {
                        self.warn_ref_in_model(&state, true, place(0));
                    }
                    return TypedExpr {
                        kind: TypedExprKind::Call {
                            func_idx: sig.func_idx,
                            args: typed_args,
                        },
                        ty: sig.ret,
                        span,
                    };
                }
                // Ya se informó del motivo; `Never` evita errores en cadena.
                return TypedExpr {
                    kind: TypedExprKind::I32Const(0),
                    ty: Type::Never,
                    span,
                };
            }

            if let Some(intr) = Intrinsic::from_name(&name).filter(|_| !name.starts_with("__rt_")) {
                return self.check_intrinsic(intr, &name, args, span);
            }
        }

        let callee_t = self.check_expr(callee, None);
        match callee_t.ty.clone() {
            Type::Fn { params, ret } => {
                if args.len() != params.len() {
                    self.checker.diags.error(
                        crate::trf!(
                            "la clausura espera {} argumento(s), se recibieron {}",
                            "the closure expects {} argument(s), got {}",
                            params.len(),
                            args.len()
                        ),
                        span,
                    );
                }
                let mut typed_args = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let exp = params.get(i);
                    let ta = self.check_expr(arg, exp);
                    if let Some(e) = exp
                        && !types_compatible(e, &ta.ty) {
                            self.checker.diags.error(
                                crate::trf!(
                                    "argumento {} de clausura: se esperaba '{}', se encontró '{}'",
                                    "closure argument {}: expected '{}', found '{}'",
                                    i + 1,
                                    self.checker.type_label(e),
                                    self.checker.type_label(&ta.ty)
                                ),
                                arg.span,
                            );
                        }
                    typed_args.push(ta);
                }
                TypedExpr {
                    kind: TypedExprKind::CallIndirect {
                        callee: Box::new(callee_t),
                        args: typed_args,
                        param_tys: params,
                        ret_ty: (*ret).clone(),
                    },
                    ty: *ret,
                    span,
                }
            }
            other => {
                self.checker.diags.error(
                    crate::trf!("'{}' no es invocable", "'{}' is not callable", self.checker.type_label(&other)),
                    callee.span,
                );
                self.fail_with(args, span)
            }
        }
    }

    /// Un extremo de `for i in a..b`.
    fn check_range_end(&mut self, e: &Expr) -> TypedExpr {
        let te = self.check_expr(e, Some(&Type::I32));
        if !types_compatible(&Type::I32, &te.ty) {
            let ty = self.checker.type_label(&te.ty);
            self.checker.diags.error(crate::trf!("un rango va de 'int' a 'int', se encontró '{}'", "a range goes from 'int' to 'int', found '{}'", ty), e.span);
        }
        te
    }

    /// Para algo que ya dio un error: lo que lleva dentro puede tener otros propios.
    fn fail_with<'e>(&mut self, inner: impl IntoIterator<Item = &'e Expr>, span: Span) -> TypedExpr {
        for e in inner {
            self.check_expr(e, Some(&Type::Unknown));
        }
        failed(span)
    }

    fn finish_direct_call(
        &mut self,
        name: &str,
        sig: FuncSig,
        args: &[Expr],
        span: Span,
    ) -> TypedExpr {
        if args.len() != sig.params.len() {
            let hint = hints::usage(source_name(name), sig.params.len());
            self.checker.error_maybe_hint(
                crate::trf!(
                    "la función '{}' espera {} argumento(s), se recibieron {}",
                    "function '{}' expects {} argument(s), got {}",
                    source_name(name),
                    sig.params.len(),
                    args.len()
                ),
                span,
                hint,
            );
        }
        let mut typed_args = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let exp = sig.params.get(i);
            let ta = self.check_expr(arg, exp);
            if let Some(e) = exp
                && !types_compatible(e, &ta.ty) {
                    self.checker.argument_error(name, &sig.params, i, &ta.ty, arg.span);
                }
            typed_args.push(ta);
        }
        self.check_task_work(name, &typed_args);
        TypedExpr {
            kind: TypedExprKind::Call {
                func_idx: sig.func_idx,
                args: typed_args,
            },
            ty: sig.ret,
            span,
        }
    }

    /// Una tarea de `std/task` corre con su propia memoria: allí no existen las variables que
    /// capture una lambda, ni se sabe qué función guarda una variable.
    fn check_task_work(&mut self, name: &str, args: &[TypedExpr]) {
        if !matches!(source_name(name), "task_run" | "task_run_progress" | "task_run_file" | "task_all")
            || !self.checker.imports.iter().any(|i| i.module == "rt" && i.field == "task_result")
        {
            return;
        }
        let Some(work) = args.get(1).filter(|a| matches!(a.ty, Type::Fn { .. })) else { return };
        let why = match &work.kind {
            TypedExprKind::ClosureNew { captures, .. } if captures.is_empty() => return,
            TypedExprKind::ClosureNew { .. } => crate::i18n::tr("la función de una tarea no puede usar variables de fuera", "the function of a task cannot use outside variables"),
            _ => crate::i18n::tr("la función de una tarea debe escribirse en la propia llamada", "the function of a task must be written in the call itself"),
        };
        self.checker.diags.error_with_hint(
            why,
            work.span,
            crate::i18n::tr("pon el nombre de una función y pásale los datos en el texto de entrada, por ejemplo como JSON", "put the name of a function and pass it the data in the input text, for example as JSON"),
        );
    }

    fn check_intrinsic(
        &mut self,
        intr: Intrinsic,
        name: &str,
        args: &[Expr],
        span: Span,
    ) -> TypedExpr {
        match intr {
            Intrinsic::CmdSetHtml => self.checker.restrict(Permission::Html, name, span),
            Intrinsic::MemLoadI32 | Intrinsic::MemStoreI32 | Intrinsic::MemLoadU8 | Intrinsic::MemStoreU8 => {
                self.checker.restrict(Permission::Memory, name, span);
            }
            _ => {}
        }
        match intr {
            Intrinsic::ListLen => {
                if args.len() != 1 {
                    self.checker.diags.error(crate::i18n::tr("'len' espera 1 argumento", "'len' expects 1 argument"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::I32,
                        span,
                    };
                }
                let a0 = self.check_expr(&args[0], None);
                if !matches!(a0.ty, Type::List(_)) {
                    self.checker.diags.error(
                        crate::trf!("'len' espera una lista, se encontró '{}'", "'len' expects a list, found '{}'", self.checker.type_label(&a0.ty)),
                        args[0].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![a0],
                    },
                    ty: Type::I32,
                    span,
                };
            }
            Intrinsic::ListPush => {
                if args.len() != 2 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'push' espera 2 argumentos (lista, valor)", "'push' expects 2 arguments (list, value)"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => Some(inner.as_ref().clone()),
                    other => {
                        self.checker.diags.error(
                            crate::trf!("'push' espera una lista, se encontró '{}'", "'push' expects a list, found '{}'", self.checker.type_label(other)),
                            args[0].span,
                        );
                        None
                    }
                };
                let val_e = self.check_expr(&args[1], elem_ty.as_ref());
                if let Some(et) = elem_ty
                    && !types_compatible(&et, &val_e.ty) {
                        self.checker.diags.error(
                            crate::trf!(
                                "'push' tipo incompatible: se esperaba '{}', se encontró '{}'",
                                "'push' incompatible type: expected '{}', found '{}'",
                                self.checker.type_label(&et),
                                self.checker.type_label(&val_e.ty)
                            ),
                            args[1].span,
                        );
                    }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, val_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListSetAt => {
                if args.len() != 3 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'set_at' espera 3 argumentos (lista, indice, valor)", "'set_at' expects 3 arguments (list, index, value)"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let idx_e = self.check_expr(&args[1], Some(&Type::I32));
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => Some(inner.as_ref().clone()),
                    other => {
                        self.checker.diags.error(
                            crate::trf!(
                                "'set_at' espera una lista, se encontró '{}'",
                                "'set_at' expects a list, found '{}'",
                                self.checker.type_label(other)
                            ),
                            args[0].span,
                        );
                        None
                    }
                };
                let val_e = self.check_expr(&args[2], elem_ty.as_ref());
                if let Some(et) = elem_ty
                    && !types_compatible(&et, &val_e.ty) {
                        self.checker.diags.error(
                            crate::trf!(
                                "'set_at' tipo incompatible: se esperaba '{}', se encontró '{}'",
                                "'set_at' incompatible type: expected '{}', found '{}'",
                                self.checker.type_label(&et),
                                self.checker.type_label(&val_e.ty)
                            ),
                            args[2].span,
                        );
                    }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, idx_e, val_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListPop => {
                if args.len() != 1 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'pop' espera 1 argumento (lista)", "'pop' expects 1 argument (list)"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Option(Box::new(Type::I32)),
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                let elem_ty = match &list_e.ty {
                    Type::List(inner) => inner.as_ref().clone(),
                    other => {
                        self.checker.diags.error(
                            crate::trf!("'pop' espera una lista, se encontró '{}'", "'pop' expects a list, found '{}'", self.checker.type_label(other)),
                            args[0].span,
                        );
                        Type::Unknown
                    }
                };
                self.checker.string_pool.intern_none_sentinel();
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e],
                    },
                    ty: Type::Option(Box::new(elem_ty)),
                    span,
                };
            }
            Intrinsic::ListRemoveAt => {
                if args.len() != 2 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'remove_at' espera 2 argumentos (lista, indice)", "'remove_at' expects 2 arguments (list, index)"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                if !matches!(list_e.ty, Type::List(_)) {
                    self.checker.diags.error(
                        crate::trf!(
                            "'remove_at' espera una lista, se encontró '{}'",
                            "'remove_at' expects a list, found '{}'",
                            self.checker.type_label(&list_e.ty)
                        ),
                        args[0].span,
                    );
                }
                let idx_e = self.check_expr(&args[1], Some(&Type::I32));
                if !types_compatible(&Type::I32, &idx_e.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "el índice en 'remove_at' debe ser 'int', se encontró '{}'",
                            "the index in 'remove_at' must be 'int', found '{}'",
                            self.checker.type_label(&idx_e.ty)
                        ),
                        args[1].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e, idx_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            Intrinsic::ListClear => {
                if args.len() != 1 {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("'clear_list' espera 1 argumento (lista)", "'clear_list' expects 1 argument (list)"), span);
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(0),
                        ty: Type::Void,
                        span,
                    };
                }
                let list_e = self.check_expr(&args[0], None);
                if !matches!(list_e.ty, Type::List(_)) {
                    self.checker.diags.error(
                        crate::trf!(
                            "'clear_list' espera una lista, se encontró '{}'",
                            "'clear_list' expects a list, found '{}'",
                            self.checker.type_label(&list_e.ty)
                        ),
                        args[0].span,
                    );
                }
                return TypedExpr {
                    kind: TypedExprKind::IntrinsicCall {
                        intrinsic: intr,
                        args: vec![list_e],
                    },
                    ty: Type::Void,
                    span,
                };
            }
            _ => {}
        }

        let (param_tys, ret_ty): (&[Type], Type) = match intr {
            Intrinsic::StrLen => (&[Type::Str], Type::I32),
            Intrinsic::StrByte => (&[Type::Str, Type::I32], Type::I32),
            Intrinsic::StrSlice => (&[Type::Str, Type::I32, Type::I32], Type::Str),
            Intrinsic::StrIndexOf => (&[Type::Str, Type::Str], Type::I32),
            Intrinsic::StrConcat => (&[Type::List(Box::new(Type::Str))], Type::Str),
            Intrinsic::StrNew => (&[Type::I32], Type::Str),
            Intrinsic::StrPut => (&[Type::Str, Type::I32, Type::Str], Type::Void),
            Intrinsic::StrContains => (&[Type::Str, Type::Str], Type::Bool),
            Intrinsic::StrStartsWith => (&[Type::Str, Type::Str], Type::Bool),
            Intrinsic::StrTrim => (&[Type::Str], Type::Str),
            Intrinsic::StrToInt => {
                self.checker.string_pool.intern_none_sentinel();
                (&[Type::Str], Type::Option(Box::new(Type::I32)))
            }
            Intrinsic::StrToFloat => (&[Type::Str], Type::Option(Box::new(Type::F64))),
            Intrinsic::CharToStr => (&[Type::I32], Type::Str),
            Intrinsic::IntToStr => (&[Type::I32], Type::Str),
            Intrinsic::FloatToStr => (&[Type::F64], Type::Str),
            Intrinsic::MemLoadI32 => (&[Type::I32], Type::I32),
            Intrinsic::MemStoreI32 => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::MemLoadU8 => (&[Type::I32], Type::I32),
            Intrinsic::MemStoreU8 => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::AbsF64 => (&[Type::F64], Type::F64),
            Intrinsic::SqrtF64 => (&[Type::F64], Type::F64),
            Intrinsic::FloorF64 => (&[Type::F64], Type::F64),
            Intrinsic::CeilF64 => (&[Type::F64], Type::F64),
            Intrinsic::RoundF64 => (&[Type::F64], Type::F64),
            Intrinsic::TruncF64 => (&[Type::F64], Type::F64),
            Intrinsic::MinF64 => (&[Type::F64, Type::F64], Type::F64),
            Intrinsic::MaxF64 => (&[Type::F64, Type::F64], Type::F64),
            Intrinsic::ArenaMark => (&[], Type::I32),
            Intrinsic::ArenaReset => (&[Type::I32], Type::Void),
            Intrinsic::ArenaUseTemp => (&[], Type::Void),
            Intrinsic::ArenaUseMain => (&[], Type::Void),
            Intrinsic::ArenaResetTemp => (&[], Type::Void),
            Intrinsic::ArenaUsed => (&[], Type::I32),
            Intrinsic::ArenaTempUsed => (&[], Type::I32),
            Intrinsic::CmdBegin => (&[], Type::Void),
            Intrinsic::CmdSetText => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetInt => (&[Type::I32, Type::I32], Type::Void),
            Intrinsic::CmdSetHtml => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdAddClass => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdRemoveClass => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetAttr => (&[Type::I32, Type::Str, Type::Str], Type::Void),
            Intrinsic::CmdRemoveAttr => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetPropValue => (&[Type::I32, Type::Str], Type::Void),
            Intrinsic::CmdSetStyle => (&[Type::I32, Type::Str, Type::Str], Type::Void),
            Intrinsic::CmdClear => (&[Type::I32], Type::Void),
            Intrinsic::CmdCreateAppendText => {
                (&[Type::I32, Type::Str, Type::Str, Type::Str], Type::Void)
            }
            Intrinsic::CmdFlush => (&[], Type::Void),
            Intrinsic::ListLen
            | Intrinsic::ListPush
            | Intrinsic::ListSetAt
            | Intrinsic::ListPop
            | Intrinsic::ListRemoveAt
            | Intrinsic::ListClear => unreachable!(),
        };

        if args.len() != param_tys.len() {
            self.checker.diags.error(
                crate::trf!(
                    "el intrínseco '{}' espera {} argumento(s), se recibieron {}",
                    "intrinsic '{}' expects {} argument(s), got {}",
                    source_name(name),
                    param_tys.len(),
                    args.len()
                ),
                span,
            );
        }
        let mut typed_args = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let exp = param_tys.get(i);
            let ta = self.check_expr(arg, exp);
            if let Some(e) = exp
                && !types_compatible(e, &ta.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "argumento {} de '{}': se esperaba '{}', se encontró '{}'",
                            "argument {} of '{}': expected '{}', found '{}'",
                            i + 1,
                            source_name(name),
                            self.checker.type_label(e),
                            self.checker.type_label(&ta.ty)
                        ),
                        arg.span,
                    );
                }
            typed_args.push(ta);
        }
        let lowered = match intr {
            Intrinsic::StrToFloat => Some(STR_TO_FLOAT),
            Intrinsic::StrConcat => Some(STR_CONCAT),
            _ => None,
        };
        if let Some(src) = lowered {
            return TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(src).func_idx,
                    args: typed_args,
                },
                ty: ret_ty,
                span,
            };
        }
        TypedExpr {
            kind: TypedExprKind::IntrinsicCall {
                intrinsic: intr,
                args: typed_args,
            },
            ty: ret_ty,
            span,
        }
    }

    fn check_struct_lit(
        &mut self,
        raw_name: &str,
        type_args: &[TypeName],
        spread: Option<&Expr>,
        fields: &[(String, Expr)],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        let inner = || fields.iter().map(|(_, e)| e).chain(spread);
        let Some(name) = self.checker.resolve_qualified_name(raw_name, span) else {
            return self.fail_with(inner(), span);
        };
        // Campos ya comprobados al deducir los tipos de un genérico, para no repetirlos.
        let mut checked: HashMap<&str, TypedExpr> = HashMap::new();
        let sid = if let Some(&id) = self.checker.struct_map.get(&name) {
            id
        } else if let Some(gdecl) = self.checker.generic_structs.get(&name).cloned() {
            let concrete_args = if !type_args.is_empty() {
                type_args
                    .iter()
                    .map(|t| self.checker.resolve_type(t, span))
                    .collect()
            } else if let Some(args) = expected.and_then(|ty| self.checker.generic_args(&name, ty, span)) {
                args
            } else {
                let mut bindings = HashMap::new();
                for (fname, fexpr) in fields {
                    let errors_before = self.checker.diags.items().len();
                    let te = self.check_expr(fexpr, None);
                    if let Some(fdef) = gdecl.fields.iter().find(|f| &f.name == fname) {
                        self.checker.unify_type_pattern(&fdef.ty, &te.ty, fdef.span, &gdecl.type_params, &mut bindings);
                    }
                    if self.checker.diags.items().len() > errors_before {
                        // Con el tipo ya conocido puede ser correcto; si no, vuelve a salir.
                        bindings.retain(|_, ty| *ty != Type::Unknown);
                        self.checker.diags.truncate(errors_before);
                    } else {
                        checked.insert(fname, te);
                    }
                }
                // Lo que los campos escritos no dicen lo dice el valor de `..`.
                if let Some(spread) = spread
                    && gdecl.type_params.iter().any(|tp| !bindings.contains_key(tp))
                {
                    let errors_before = self.checker.diags.items().len();
                    let te = self.check_expr(spread, None);
                    let clean = self.checker.diags.items().len() == errors_before;
                    self.checker.diags.truncate(errors_before);
                    if clean && let Some(args) = self.checker.generic_args(&name, &te.ty, span) {
                        for (tp, ty) in gdecl.type_params.iter().zip(args) {
                            bindings.entry(tp.clone()).or_insert(ty);
                        }
                    }
                }
                gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect()
            };
            match self.checker.instantiate_struct(&name, concrete_args, span) {
                Some(id) => id,
                None => return self.fail_with(inner(), span),
            }
        } else {
            self.checker.error_unknown(crate::i18n::tr("struct desconocido", "unknown struct"), raw_name, span, None);
            return self.fail_with(inner(), span);
        };

        let layout = self.checker.structs[sid as usize].clone();
        let spread_t = spread.map(|s| {
            let se = self.check_expr(s, Some(&Type::Struct(sid)));
            if !types_compatible(&Type::Struct(sid), &se.ty) {
                self.checker.diags.error(
                    crate::trf!(
                        "spread '..' esperaba '{}', se encontró '{}'",
                        "spread '..' expected '{}', found '{}'",
                        source_name(raw_name),
                        self.checker.type_label(&se.ty)
                    ),
                    s.span,
                );
            }
            se
        });

        // Los campos se evalúan en el orden en que se escriben y se guardan en el de la
        // declaración: si no coinciden, pasan antes por variables temporales.
        let position = |name: &str| layout.fields.iter().position(|(n, _, _)| n == name);
        let in_order = fields.is_sorted_by_key(|(n, _)| position(n));
        let mut early = Vec::new();
        let mut provided: HashMap<String, TypedExpr> = HashMap::new();
        for (fname, fexpr) in fields {
            let expected_ty = layout
                .fields
                .iter()
                .find(|(n, _, _)| n == fname)
                .map(|(_, t, _)| t.clone());
            let val_t = match checked.remove(fname.as_str()) {
                Some(te) if Some(&te.ty) == expected_ty.as_ref() => te,
                _ => self.check_expr(fexpr, expected_ty.as_ref()),
            };
            if let Some(exp) = &expected_ty {
                if !types_compatible(exp, &val_t.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "campo '{}.{}': se esperaba '{}', se encontró '{}'",
                            "field '{}.{}': expected '{}', found '{}'",
                            source_name(raw_name),
                            fname,
                            self.checker.type_label(exp),
                            self.checker.type_label(&val_t.ty)
                        ),
                        fexpr.span,
                    );
                }
            } else {
                self.checker.diags.error(
                    crate::trf!("el struct '{}' no tiene campo '{}'", "struct '{}' has no field '{}'", source_name(raw_name), fname),
                    fexpr.span,
                );
            }
            let constant = matches!(
                val_t.kind,
                TypedExprKind::I32Const(_)
                    | TypedExprKind::I64Const(_)
                    | TypedExprKind::F32Const(_)
                    | TypedExprKind::F64Const(_)
                    | TypedExprKind::StrPtr(_)
            );
            let val_t = if in_order || constant || val_t.ty == Type::Void {
                val_t
            } else {
                let (ty, span) = (val_t.ty.clone(), val_t.span);
                let idx = self.alloc_temp("__field", ty.clone());
                early.push(TypedStmt::LocalSet {
                    idx,
                    value: val_t,
                    span,
                });
                TypedExpr {
                    kind: TypedExprKind::LocalGet(idx),
                    ty,
                    span,
                }
            };
            provided.insert(fname.clone(), val_t);
        }

        let spread_local = spread_t
            .as_ref()
            .map(|_| self.alloc_temp("__spread", Type::Struct(sid)));

        let mut out_fields = Vec::with_capacity(layout.fields.len());
        for (fidx, (fname, fty, offset)) in layout.fields.iter().enumerate() {
            if let Some(expr) = provided.remove(fname) {
                out_fields.push((*offset, fty.clone(), expr));
            } else if let Some(sloc) = spread_local {
                out_fields.push((
                    *offset,
                    fty.clone(),
                    TypedExpr {
                        kind: TypedExprKind::FieldGet {
                            target: Box::new(TypedExpr {
                                kind: TypedExprKind::LocalGet(sloc),
                                ty: Type::Struct(sid),
                                span,
                            }),
                            struct_id: sid,
                            field_idx: fidx as u32,
                            offset: *offset,
                        },
                        ty: fty.clone(),
                        span,
                    },
                ));
            } else {
                self.checker.diags.error_with_hint(
                    crate::trf!("falta el campo '{}' al construir '{}'", "missing field '{}' when building '{}'", fname, source_name(raw_name)),
                    span,
                    crate::trf!(
                        "es de tipo `{}`; para copiar los demás campos de otro valor escribe antes `..otro`",
                        "it is of type `{}`; to copy the other fields from another value, first write `..other`",
                        self.checker.type_label(fty)
                    ),
                );
            }
        }

        let new_expr = TypedExpr {
            kind: TypedExprKind::StructNew {
                struct_id: sid,
                size: layout.size,
                fields: out_fields,
            },
            ty: Type::Struct(sid),
            span,
        };

        let mut stmts = Vec::new();
        if let (Some(st), Some(sloc)) = (spread_t, spread_local) {
            stmts.push(TypedStmt::LocalSet {
                idx: sloc,
                value: st,
                span,
            });
        }
        stmts.append(&mut early);
        if stmts.is_empty() {
            return new_expr;
        }
        TypedExpr {
            kind: TypedExprKind::Block(TypedBlock {
                stmts,
                tail: Some(Box::new(new_expr)),
                ty: Type::Struct(sid),
            }),
            ty: Type::Struct(sid),
            span,
        }
    }

    fn check_enum_lit(
        &mut self,
        raw_enum_name: &str,
        type_args: &[TypeName],
        variant: &str,
        args: &[Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        if raw_enum_name == "Option" {
            match variant {
                "None" => {
                    let inner = match expected {
                        Some(Type::Option(t)) => (**t).clone(),
                        _ => Type::I32,
                    };
                    let ptr = self.checker.string_pool.intern_none_sentinel();
                    return TypedExpr {
                        kind: TypedExprKind::I32Const(ptr as i32),
                        ty: Type::Option(Box::new(inner)),
                        span,
                    };
                }
                "Some" => {
                    let hint = match expected {
                        Some(Type::Option(t)) => Some(t.as_ref()),
                        _ => None,
                    };
                    let val = self.check_expr(&args[0], hint);
                    let vty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 1,
                            size: 16,
                            fields: vec![(8, vty.clone(), val)],
                        },
                        ty: Type::Option(Box::new(vty)),
                        span,
                    };
                }
                _ => {}
            }
        }

        if raw_enum_name == "Result" {
            match variant {
                "Ok" => {
                    let (ok_hint, err_ty) = match expected {
                        Some(Type::Result(ok, err)) => (Some(ok.as_ref()), (**err).clone()),
                        _ => (None, Type::I32),
                    };
                    let val = self.check_expr(&args[0], ok_hint);
                    let ok_ty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 0,
                            size: 16,
                            fields: vec![(8, ok_ty.clone(), val)],
                        },
                        ty: Type::Result(Box::new(ok_ty), Box::new(err_ty)),
                        span,
                    };
                }
                "Err" => {
                    let (ok_ty, err_hint) = match expected {
                        Some(Type::Result(ok, err)) => ((**ok).clone(), Some(err.as_ref())),
                        _ => (Type::I32, None),
                    };
                    let val = self.check_expr(&args[0], err_hint);
                    let err_ty = val.ty.clone();
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: 1,
                            size: 16,
                            fields: vec![(8, err_ty.clone(), val)],
                        },
                        ty: Type::Result(Box::new(ok_ty), Box::new(err_ty)),
                        span,
                    };
                }
                _ => {}
            }
        }

        let Some(enum_name) = self.checker.resolve_qualified_name(raw_enum_name, span) else {
            return self.fail_with(args, span);
        };
        let eid = if let Some(&id) = self.checker.enum_map.get(&enum_name) {
            id
        } else if let Some(gdecl) = self.checker.generic_enums.get(&enum_name).cloned() {
            let concrete_args = if !type_args.is_empty() {
                type_args
                    .iter()
                    .map(|t| self.checker.resolve_type(t, span))
                    .collect()
            } else if let Some(Type::Enum(exp_eid)) = expected {
                let mut bindings = HashMap::new();
                if let Some(vdef) = gdecl.variants.iter().find(|v| v.name == variant) {
                    for (arg, fty) in args.iter().zip(&vdef.fields) {
                        let te = self.check_expr(arg, None);
                        self.checker.unify_type_pattern(fty, &te.ty, vdef.span, &gdecl.type_params, &mut bindings);
                    }
                }
                if !bindings.is_empty() {
                    gdecl
                        .type_params
                        .iter()
                        .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                        .collect()
                } else {
                    return TypedExpr {
                        kind: TypedExprKind::TagNew {
                            tag: gdecl
                                .variants
                                .iter()
                                .position(|v| v.name == variant)
                                .unwrap_or(0) as u32,
                            size: 16,
                            fields: Vec::new(),
                        },
                        ty: Type::Enum(*exp_eid),
                        span,
                    };
                }
            } else {
                let mut bindings = HashMap::new();
                if let Some(vdef) = gdecl.variants.iter().find(|v| v.name == variant) {
                    for (arg, fty) in args.iter().zip(&vdef.fields) {
                        let te = self.check_expr(arg, None);
                        self.checker.unify_type_pattern(fty, &te.ty, vdef.span, &gdecl.type_params, &mut bindings);
                    }
                }
                gdecl
                    .type_params
                    .iter()
                    .map(|tp| bindings.get(tp).cloned().unwrap_or(Type::I32))
                    .collect()
            };
            match self.checker.instantiate_enum(&enum_name, concrete_args, span) {
                Some(id) => id,
                None => return self.fail_with(args, span),
            }
        } else {
            self.checker.error_unknown(crate::i18n::tr("enum desconocido", "unknown enum"), raw_enum_name, span, None);
            return self.fail_with(args, span);
        };

        let layout = self.checker.enums[eid as usize].clone();
        let Some(vlayout) = layout.variants.iter().find(|v| v.name == variant) else {
            let names: Vec<&str> = layout.variants.iter().map(|v| v.name.as_str()).collect();
            self.checker.diags.error_with_hint(
                crate::trf!("el enum '{}' no tiene variante '{}'", "enum '{}' has no variant '{}'", source_name(raw_enum_name), variant),
                span,
                match hints::closest(variant, names.iter().copied()) {
                    Some(near) => crate::trf!("¿querías decir `{}`?", "did you mean `{}`?", near),
                    None => crate::trf!("sus variantes son: {}", "its variants are: {}", names.join(", ")),
                },
            );
            return TypedExpr { ty: Type::Enum(eid), ..self.fail_with(args, span) };
        };
        if args.len() != vlayout.fields.len() {
            self.checker.diags.error(
                crate::trf!(
                    "'{}::{}' espera {} argumento(s), se recibieron {}",
                    "'{}::{}' expects {} argument(s), got {}",
                    source_name(raw_enum_name),
                    variant,
                    vlayout.fields.len(),
                    args.len()
                ),
                span,
            );
        }
        let mut fields = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let expected_f = vlayout.fields.get(i);
            let ta = self.check_expr(arg, expected_f.map(|(t, _)| t));
            if let Some((fty, off)) = expected_f {
                if !types_compatible(fty, &ta.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "argumento {} de '{}::{}': se esperaba '{}', se encontró '{}'",
                            "argument {} of '{}::{}': expected '{}', found '{}'",
                            i + 1,
                            source_name(raw_enum_name),
                            variant,
                            self.checker.type_label(fty),
                            self.checker.type_label(&ta.ty)
                        ),
                        arg.span,
                    );
                }
                fields.push((*off, fty.clone(), ta));
            }
        }
        TypedExpr {
            kind: TypedExprKind::TagNew {
                tag: vlayout.tag,
                size: vlayout.size,
                fields,
            },
            ty: Type::Enum(eid),
            span,
        }
    }

    fn compile_pattern(
        &mut self,
        pat: &Pattern,
        ty: &Type,
        path: Vec<u32>,
        gc_path: Vec<GcPathStep>,
        checks: &mut Vec<TypedMatchCheck>,
        bindings: &mut Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>,
        span: Span,
    ) -> Option<u32> {
        match pat {
            Pattern::Wildcard => None,
            Pattern::Or(_) => unreachable!("lo separa expand_pattern"),
            Pattern::Bind(name) => {
                if name != "_" {
                    // En `A(x) | B(x)` todas las alternativas usan la misma variable.
                    let shared = self.scopes.last().and_then(|s| s.get(name)).cloned();
                    let idx = match shared {
                        Some(b) if b.ty == *ty => b.idx,
                        Some(b) => {
                            self.checker.diags.error(
                                crate::trf!(
                                    "'{}' tiene tipos distintos en este patrón: '{}' y '{}'",
                                    "'{}' has different types in this pattern: '{}' and '{}'",
                                    name,
                                    self.checker.type_label(&b.ty),
                                    self.checker.type_label(ty)
                                ),
                                span,
                            );
                            b.idx
                        }
                        None => self.alloc_local(name.clone(), false, ty.clone()),
                    };
                    bindings.push((idx, ty.clone(), path, gc_path));
                }
                None
            }
            Pattern::Int(v) => {
                if *ty == Type::I32 && i32::try_from(*v).is_err() {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("literal entero fuera de rango para int (i32)", "integer literal out of range for int (i32)"), span);
                }
                if !ty.is_int() {
                    self.checker.diags.error(
                        crate::trf!("patrón entero inválido para tipo '{}'", "invalid integer pattern for type '{}'", self.checker.type_label(ty)),
                        span,
                    );
                }
                checks.push(TypedMatchCheck::IntEq(path, gc_path, *v, ty.clone()));
                None
            }
            Pattern::Bool(b) => {
                if *ty != Type::Bool {
                    self.checker.diags.error(
                        crate::trf!("patrón booleano inválido para tipo '{}'", "invalid boolean pattern for type '{}'", self.checker.type_label(ty)),
                        span,
                    );
                }
                checks.push(TypedMatchCheck::BoolEq(path, gc_path, *b));
                None
            }
            Pattern::Str(s) => {
                if *ty != Type::Str {
                    self.checker.diags.error(
                        crate::trf!(
                            "patrón de cadena inválido para tipo '{}'",
                            "invalid string pattern for type '{}'",
                            self.checker.type_label(ty)
                        ),
                        span,
                    );
                }
                let ptr = self.checker.string_pool.intern(s);
                checks.push(TypedMatchCheck::StrEq(path, gc_path, ptr));
                None
            }
            Pattern::Enum {
                enum_name,
                variant,
                subpats,
            } => {
                let mut tag_path = path.clone();
                tag_path.push(0);
                match ty {
                    Type::Option(inner) => match variant.as_str() {
                        "None" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path, 0));
                            Some(0)
                        }
                        "Some" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 1));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 1,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, inner, p2, gp2, checks, bindings, span);
                            }
                            Some(1)
                        }
                        _ => {
                            self.checker.diags.error(
                                crate::trf!("variante desconocida '{}' para Option", "unknown variant '{}' for Option", variant),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    },
                    Type::Result(ok, err) => match variant.as_str() {
                        "Ok" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 0));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 0,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, ok, p2, gp2, checks, bindings, span);
                            }
                            Some(0)
                        }
                        "Err" => {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), 1));
                            if let Some(sp) = subpats.first() {
                                let mut p2 = path;
                                p2.push(8);
                                let mut gp2 = gc_path;
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: 1,
                                    field_idx: 0,
                                });
                                self.compile_pattern(sp, err, p2, gp2, checks, bindings, span);
                            }
                            Some(1)
                        }
                        _ => {
                            self.checker.diags.error(
                                crate::trf!("variante desconocida '{}' para Result", "unknown variant '{}' for Result", variant),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    },
                    Type::Enum(eid) => {
                        let layout = self.checker.enums[*eid as usize].clone();
                        if let Some(en) = enum_name {
                            let resolved = self.checker.resolve_qualified_name(en, span);
                            if resolved.is_some_and(|r| r != layout.name && !layout.name.starts_with(&format!("{}__", r))) {
                                self.checker.diags.error(
                                    crate::trf!("se esperaba variante de '{}'", "expected a variant of '{}'", layout.label),
                                    span,
                                );
                            }
                        }
                        if let Some(vl) = layout.variants.iter().find(|v| v.name == *variant) {
                            checks.push(TypedMatchCheck::TagEq(tag_path, gc_path.clone(), vl.tag));
                            if subpats.len() != vl.fields.len() {
                                self.checker.diags.error(
                                    crate::trf!(
                                        "la variante '{}' tiene {} campo(s), el patrón enlaza {}",
                                        "variant '{}' has {} field(s), the pattern binds {}",
                                        variant,
                                        vl.fields.len(),
                                        subpats.len()
                                    ),
                                    span,
                                );
                            }
                            for (fi, (sp, (fty, off))) in subpats.iter().zip(&vl.fields).enumerate() {
                                let mut p2 = path.clone();
                                p2.push(*off);
                                let mut gp2 = gc_path.clone();
                                gp2.push(GcPathStep::EnumField {
                                    enum_ty: ty.clone(),
                                    tag: vl.tag,
                                    field_idx: fi as u32,
                                });
                                self.compile_pattern(sp, fty, p2, gp2, checks, bindings, span);
                            }
                            self.bind_unknown(subpats.get(vl.fields.len()..).unwrap_or(&[]), bindings, span);
                            Some(vl.tag)
                        } else {
                            self.checker.diags.error(
                                crate::trf!(
                                    "variante desconocida '{}' en enum '{}'",
                                    "unknown variant '{}' in enum '{}'",
                                    variant, layout.label
                                ),
                                span,
                            );
                            self.bind_unknown(subpats, bindings, span);
                            None
                        }
                    }
                    _ => {
                        self.checker.diags.error(
                            crate::trf!(
                                "patrón de variante inválido para tipo '{}'",
                                "invalid variant pattern for type '{}'",
                                self.checker.type_label(ty)
                            ),
                            span,
                        );
                        self.bind_unknown(subpats, bindings, span);
                        None
                    }
                }
            }
        }
    }

    /// Declara los nombres de un patrón equivocado, para que el brazo no los dé por no definidos.
    fn bind_unknown(
        &mut self,
        pats: &[Pattern],
        bindings: &mut Vec<(u32, Type, Vec<u32>, Vec<GcPathStep>)>,
        span: Span,
    ) {
        for p in pats {
            let p = self.resolve_loose_names(p, &Type::Unknown);
            self.compile_pattern(&p, &Type::Unknown, Vec::new(), Vec::new(), &mut Vec::new(), bindings, span);
        }
    }

    fn check_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[MatchArm],
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        let scr_t = self.check_expr(scrutinee, None);
        let scr_ty = scr_t.ty.clone();
        let scr_local = self.alloc_temp("__match", scr_ty.clone());

        let mut result_ty: Option<Type> = None;
        let mut typed_arms: Vec<CheckedArm> = Vec::with_capacity(arms.len());
        let mut rows: Vec<Pattern> = Vec::new();
        let mut covered = false;

        for arm in arms {
            if covered {
                self.checker.diags.push(
                    Diagnostic::warning(crate::i18n::tr("este caso no se usa nunca: el de arriba ya acepta cualquier valor", "this case is never used: the one above already accepts any value"), arm.span)
                        .with_hint(crate::i18n::tr("bórralo, o ponlo antes", "delete it, or move it before")),
                );
            }
            self.push_scope();
            let pattern = self.resolve_loose_names(&arm.pattern, &scr_ty);
            let Some(alts) = expand_pattern(&pattern) else {
                self.checker
                    .diags
                    .error(crate::i18n::tr("el patrón combina demasiadas alternativas con '|'", "the pattern combines too many alternatives with '|'"), arm.span);
                self.pop_scope();
                continue;
            };
            self.check_pattern_names(&alts, arm.span);
            let patterns = alts
                .iter()
                .map(|alt| {
                    let mut checks = Vec::new();
                    let mut bindings = Vec::new();
                    self.compile_pattern(
                        alt,
                        &scr_ty,
                        Vec::new(),
                        Vec::new(),
                        &mut checks,
                        &mut bindings,
                        arm.span,
                    );
                    (checks, bindings)
                })
                .collect();

            let guard = arm.guard.as_ref().map(|g| {
                let gt = self.check_expr(g, Some(&Type::Bool));
                if !types_compatible(&Type::Bool, &gt.ty) {
                    self.checker.diags.error(
                        crate::trf!(
                            "la condición de un brazo debe ser 'bool', se encontró '{}'",
                            "the condition of an arm must be 'bool', found '{}'",
                            self.checker.type_label(&gt.ty)
                        ),
                        g.span,
                    );
                }
                gt
            });
            // Un brazo con condición puede no aplicarse: no cuenta para cubrir los casos.
            if guard.is_none() {
                covered |= alts.iter().any(|p| matches!(p, Pattern::Wildcard | Pattern::Bind(_)));
                rows.extend(alts);
            }

            let body = self.check_expr(&arm.body, result_ty.as_ref().or(expected));
            if let Some(rty) = &result_ty {
                if let Some(unified) = unify_branch_types(rty, &body.ty) {
                    result_ty = Some(unified);
                } else {
                    self.checker.diags.error(
                        crate::trf!(
                            "brazo de 'match' incompatible: se esperaba '{}', se encontró '{}'",
                            "incompatible 'match' arm: expected '{}', found '{}'",
                            self.checker.type_label(rty),
                            self.checker.type_label(&body.ty)
                        ),
                        arm.body.span,
                    );
                }
            } else {
                result_ty = Some(body.ty.clone());
            }

            self.pop_scope();
            typed_arms.push(CheckedArm {
                patterns,
                guard,
                body,
            });
        }

        let rows: Vec<Vec<&Pattern>> = rows.iter().map(|p| vec![p]).collect();
        let guarded = arms.iter().any(|a| a.guard.is_some());
        self.checker.check_exhaustive(&rows, &scr_ty, guarded, span);

        let ty = result_ty.unwrap_or(Type::Void);
        lower_match(scr_t, scr_local, typed_arms, &ty, span)
    }

    /// Convierte en variable un nombre suelto que no es una variante de `ty`.
    fn resolve_loose_names(&self, pat: &Pattern, ty: &Type) -> Pattern {
        if let Pattern::Or(alts) = pat {
            return Pattern::Or(alts.iter().map(|a| self.resolve_loose_names(a, ty)).collect());
        }
        match pat.as_loose_name() {
            Some(name) if !self.has_variant(ty, name) => Pattern::Bind(name.to_string()),
            _ => pat.clone(),
        }
    }

    fn has_variant(&self, ty: &Type, name: &str) -> bool {
        matches!(ty, Type::Enum(_))
            && self.checker.constructors(ty).is_some_and(|cs| cs.iter().any(|(n, _)| n == name))
    }

    /// Un nombre no se puede repetir dentro de un patrón, y las alternativas de `A(x) | B(x)`
    /// tienen que dar todas los mismos.
    fn check_pattern_names(&mut self, alts: &[Pattern], span: Span) {
        let mut first: Option<HashSet<String>> = None;
        for alt in alts {
            let mut list = Vec::new();
            if alt.as_loose_name().is_none() {
                pattern_names(alt, &mut list);
            }
            let names: HashSet<String> = list.iter().cloned().collect();
            if names.len() < list.len() {
                self.checker
                    .diags
                    .error(crate::i18n::tr("un patrón no puede dar el mismo nombre a dos valores", "a pattern cannot give the same name to two values"), span);
                return;
            }
            if first.as_ref().is_some_and(|f| *f != names) {
                self.checker.diags.error(
                    crate::i18n::tr("las alternativas de un patrón con '|' deben dar los mismos nombres", "the alternatives of a pattern with '|' must bind the same names"),
                    span,
                );
                return;
            }
            first = Some(names);
        }
    }

    /// `known` son los tipos de los parámetros que da el sitio donde se usa la función anónima,
    /// y `known_ret` el de lo que devuelve. `None` es uno que ahí todavía no se sabe.
    fn check_lambda(
        &mut self,
        params: &[Param],
        ret: Option<&TypeName>,
        body: &Expr,
        known: Option<&[Option<Type>]>,
        known_ret: Option<Type>,
        span: Span,
    ) -> TypedExpr {
        let mut param_tys = Vec::with_capacity(params.len());
        let mut param_names = Vec::with_capacity(params.len());
        let fits = known.is_some();
        let known = known.unwrap_or_default();
        for (i, p) in params.iter().enumerate() {
            let ty = match (&p.ty, known.get(i)) {
                (TypeName::Infer, Some(Some(ty))) => ty.clone(),
                (TypeName::Infer, None) if fits => {
                    self.checker.diags.error(
                        crate::trf!(
                            "sobra el parámetro '{}': aquí la función anónima recibe {} parámetro(s)",
                            "parameter '{}' is not needed: here the anonymous function takes {} parameter(s)",
                            p.name,
                            known.len()
                        ),
                        p.span,
                    );
                    Type::Unknown
                }
                (TypeName::Infer, _) => {
                    self.checker.diags.error_with_hint(
                        crate::trf!("aquí no se puede saber el tipo de '{}'", "the type of '{}' cannot be inferred here", p.name),
                        p.span,
                        crate::trf!("escríbelo: `|{}: int|`, con el tipo que corresponda", "write it: `|{}: int|`, with the right type", p.name),
                    );
                    Type::Unknown
                }
                (ty, _) => self.checker.resolve_type(ty, p.span),
            };
            param_tys.push(ty);
            param_names.push(p.name.clone());
        }

        let expected_ret = ret.map(|r| self.checker.resolve_type(r, span)).or(known_ret);

        let param_set: HashSet<String> = param_names.iter().cloned().collect();
        let mut free_names = Vec::new();
        collect_free_vars(body, &param_set, &mut free_names);

        let mut captures: Vec<(String, u32, Type, u32)> = Vec::new();
        let mut cap_offset = 4u32;
        for fname in free_names {
            if let Some(binding) = self.lookup_local(&fname) {
                let align = if binding.ty.is_64bit() { 8 } else { 4 };
                cap_offset = (cap_offset + align - 1) & !(align - 1);
                captures.push((fname, binding.idx, binding.ty.clone(), cap_offset));
                cap_offset += binding.ty.byte_size().max(4);
            }
        }

        let mut lambda_params = vec![Type::I32];
        lambda_params.extend(param_tys.iter().cloned());
        let mut lambda_param_names = vec!["__env".to_string()];
        lambda_param_names.extend(param_names.iter().cloned());

        let mut lscope = HashMap::new();
        for (i, (pname, pty)) in param_names.iter().zip(&param_tys).enumerate() {
            lscope.insert(
                pname.clone(),
                LocalBinding {
                    idx: (i + 1) as u32,
                    mutable: false,
                    captured: false,
                    ty: pty.clone(),
                },
            );
        }

        let mut l_locals = Vec::new();
        let mut l_local_names = Vec::new();
        let mut prelude_stmts = Vec::new();
        for (cap_i, (cname, _, cty, coff)) in captures.iter().enumerate() {
            let lidx = (lambda_params.len() + l_locals.len()) as u32;
            l_locals.push(cty.clone());
            l_local_names.push(cname.clone());
            lscope.insert(
                cname.clone(),
                LocalBinding {
                    idx: lidx,
                    mutable: false,
                    captured: true,
                    ty: cty.clone(),
                },
            );
            prelude_stmts.push(TypedStmt::LocalSet {
                idx: lidx,
                value: TypedExpr {
                    kind: TypedExprKind::FieldGet {
                        target: Box::new(TypedExpr {
                            kind: TypedExprKind::LocalGet(0),
                            ty: Type::I32,
                            span,
                        }),
                        struct_id: u32::MAX,
                        field_idx: (cap_i + 1) as u32,
                        offset: *coff,
                    },
                    ty: cty.clone(),
                    span,
                },
                span,
            });
        }

        let lambda_idx = self.checker.extra_base_idx + self.checker.extra_funcs.len() as u32;
        let slot = self.checker.extra_funcs.len();
        let lname = format!("__rt_lambda_{}", lambda_idx);
        self.checker.extra_funcs.push(TypedFunc {
            name: lname.clone(),
            label: lname.clone(),
            span,
            param_names: Vec::new(),
            params: Vec::new(),
            local_names: Vec::new(),
            locals: Vec::new(),
            ret: Type::Void,
            body: TypedBlock {
                stmts: Vec::new(),
                tail: None,
                ty: Type::Void,
            },
            is_closure_fn: true,
            closure_env_types: Vec::new(),
        });
        let table_idx = self.checker.fn_table.len() as u32;
        self.checker.fn_table.push(lambda_idx);

        let ret_guess = expected_ret.clone().unwrap_or(Type::Void);
        let mut lctx = FuncChecker {
            checker: self.checker,
            ret_type: ret_guess,
            scopes: vec![lscope],
            locals: l_locals,
            local_names: l_local_names,
            param_count: lambda_params.len() as u32,
            loop_depth: 0,
            infer_ret: expected_ret.is_none(),
        };
        let body_t = lctx.check_expr(body, expected_ret.as_ref());
        let actual_ret = match expected_ret {
            Some(t) => t,
            None if !lctx.infer_ret => lctx.ret_type.clone(),
            None => body_t.ty.clone(),
        };
        // Un retorno `void` descarta el valor del cuerpo.
        if actual_ret == Type::Void {
            lctx.warn_lost_error(&body_t, body);
        }
        if actual_ret != Type::Void && !types_compatible(&actual_ret, &body_t.ty) {
            let want = lctx.checker.type_label(&actual_ret);
            let got = lctx.checker.type_label(&body_t.ty);
            lctx.checker.diags.error(
                crate::trf!("la función anónima devuelve '{}', pero se esperaba '{}'", "the anonymous function returns '{}', but '{}' was expected", got, want),
                body.span,
            );
        }

        let (tail, block_ty) = if actual_ret == Type::Void {
            prelude_stmts.push(TypedStmt::Expr(body_t));
            (None, Type::Void)
        } else {
            (Some(Box::new(body_t)), actual_ret.clone())
        };

        let closure_env_types: Vec<Type> = captures.iter().map(|(_, _, ty, _)| ty.clone()).collect();
        self.checker.extra_funcs[slot] = TypedFunc {
            name: lname.clone(),
            label: lname,
            span,
            param_names: lambda_param_names,
            params: lambda_params,
            local_names: lctx.local_names,
            locals: lctx.locals,
            ret: actual_ret.clone(),
            body: TypedBlock {
                stmts: prelude_stmts,
                tail,
                ty: block_ty,
            },
            is_closure_fn: true,
            closure_env_types,
        };

        let cap_exprs: Vec<(u32, Type, TypedExpr)> = captures
            .into_iter()
            .map(|(_, outer_idx, ty, off)| {
                (
                    off,
                    ty.clone(),
                    TypedExpr {
                        kind: TypedExprKind::LocalGet(outer_idx),
                        ty,
                        span,
                    },
                )
            })
            .collect();

        TypedExpr {
            kind: TypedExprKind::ClosureNew {
                table_idx,
                captures: cap_exprs,
            },
            ty: Type::Fn {
                params: param_tys,
                ret: Box::new(actual_ret),
            },
            span,
        }
    }

    /// Lo que se guarda en `name`, de tipo `ty`. `+=` y los demás solo valen con números.
    fn check_assigned(&mut self, name: &str, op: Option<BinaryOp>, value: &Expr, ty: &Type) -> TypedExpr {
        let Some(sign) = op.and_then(BinaryOp::arithmetic_sign) else {
            return self.check_expr(value, Some(ty));
        };
        if ty.is_numeric() || matches!(ty, Type::Unknown | Type::Never) {
            return self.check_expr(value, Some(ty));
        }
        let name = source_name(name);
        let hint = match ty {
            Type::Str if sign == '+' => crate::trf!("para unir textos escribe `{0} = {0} + ...`; en un bucle, guárdalos en una lista y usa `str_concat`", "to join texts write `{0} = {0} + ...`; in a loop, keep them in a list and use `str_concat`", name),
            Type::List(_) if sign == '+' => crate::trf!("para unir dos listas escribe `{0} = list_concat({0}, ...)`, de `std/list`", "to join two lists write `{0} = list_concat({0}, ...)`, from `std/list`", name),
            Type::Option(_) => crate::i18n::tr("puede faltar: léelo antes con `match`", "it may be missing: read it first with `match`").to_string(),
            _ => crate::trf!("escribe el valor nuevo entero: `{} = ...`", "write the whole new value: `{} = ...`", name),
        };
        let text = crate::trf!("`{}=` solo funciona con números, y '{}' es de tipo '{}'", "`{}=` only works with numbers, and '{}' is of type '{}'", sign, name, self.checker.type_label(ty));
        self.checker.diags.error_with_hint(text, value.span, hint);
        let operand = self.check_expr(assigned_operand(op, value), None);
        TypedExpr { ty: Type::Unknown, ..operand }
    }

    fn check_binary(
        &mut self,
        op: BinaryOp,
        lhs: &Expr,
        rhs: &Expr,
        expected: Option<&Type>,
        span: Span,
    ) -> TypedExpr {
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            let l = self.check_expr(lhs, Some(&Type::Bool));
            let r = self.check_expr(rhs, Some(&Type::Bool));
            if !types_compatible(&Type::Bool, &l.ty) || !types_compatible(&Type::Bool, &r.ty) {
                self.checker.diags.error(
                    crate::i18n::tr("los operadores lógicos 'and' y 'or' requieren operandos 'bool'", "the logical operators 'and' and 'or' require 'bool' operands"),
                    span,
                );
            }
            return TypedExpr {
                kind: TypedExprKind::Binary {
                    op,
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    operand_ty: Type::Bool,
                },
                ty: Type::Bool,
                span,
            };
        }

        let hint_ty = match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                expected
            }
            _ => None,
        };
        let l = self.check_expr(lhs, hint_ty);
        let r = self.check_expr(rhs, Some(&l.ty));
        let op_ty = if l.ty == Type::Unknown || r.ty == Type::Unknown {
            Type::Unknown
        } else if l.ty == Type::Never {
            r.ty.clone()
        } else {
            l.ty.clone()
        };

        if !types_compatible(&l.ty, &r.ty) {
            let hint = match (&l.ty, &r.ty) {
                (Type::Str, _) | (_, Type::Str) if op == BinaryOp::Add => {
                    Some(crate::i18n::tr("para unir un texto con otro valor escribe `\"texto ${valor}\"`", "to join a text with another value write `\"text ${value}\"`").into())
                }
                (l, r) => self.checker.conversion_hint(l, r),
            };
            let text = crate::trf!(
                "operandos de tipos distintos: '{}' y '{}'",
                "operands of different types: '{}' and '{}'",
                self.checker.type_label(&l.ty),
                self.checker.type_label(&r.ty)
            );
            self.checker.error_maybe_hint(text, span, hint);
        }

        if op == BinaryOp::Add && op_ty == Type::Str {
            return TypedExpr {
                kind: TypedExprKind::StrConcat {
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                },
                ty: Type::Str,
                span,
            };
        }

        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) && op_ty == Type::Str {
            return TypedExpr {
                kind: TypedExprKind::StrEq {
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    negate: op == BinaryOp::NotEq,
                },
                ty: Type::Bool,
                span,
            };
        }

        if matches!(op, BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq)
            && op_ty == Type::Str
        {
            let order = TypedExpr {
                kind: TypedExprKind::Call {
                    func_idx: self.checker.builtin(STR_CMP).func_idx,
                    args: vec![l, r],
                },
                ty: Type::I32,
                span,
            };
            let zero = TypedExpr {
                kind: TypedExprKind::I32Const(0),
                ty: Type::I32,
                span,
            };
            return int_binary(op, order, zero, Type::Bool);
        }

        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) && is_compound(&op_ty) {
            if self.checker.contains_fn(&op_ty, &mut Vec::new()) {
                self.checker.diags.error(
                    crate::trf!(
                        "no se pueden comparar valores de tipo '{}': contienen funciones",
                        "cannot compare values of type '{}': they contain functions",
                        self.checker.type_label(&op_ty)
                    ),
                    span,
                );
            } else if types_compatible(&l.ty, &r.ty) {
                let eq = self.checker.eq_expr(&op_ty, l, r, span);
                if op == BinaryOp::Eq {
                    return eq;
                }
                return TypedExpr {
                    kind: TypedExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(eq),
                    },
                    ty: Type::Bool,
                    span,
                };
            }
        }

        let result_ty = match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                if !op_ty.is_numeric() && op_ty != Type::Never {
                    let hint = match &op_ty {
                        Type::List(_) if op == BinaryOp::Add => {
                            Some(crate::i18n::tr("para unir dos listas usa `list_concat(a, b)`, de `std/list`", "to join two lists use `list_concat(a, b)`, from `std/list`").to_string())
                        }
                        Type::Option(_) => Some(crate::i18n::tr("puede faltar: léelo antes con `match`", "it may be missing: read it first with `match`").to_string()),
                        _ => None,
                    };
                    let text = crate::trf!("operador aritmético inválido para tipo '{}'", "invalid arithmetic operator for type '{}'", self.checker.type_label(&op_ty));
                    self.checker.error_maybe_hint(text, span, hint);
                }
                op_ty.clone()
            }
            BinaryOp::Mod
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr => {
                if !op_ty.is_int() && op_ty != Type::Never {
                    self.checker.diags.error(
                        crate::trf!(
                            "operador entero/bitwise inválido para tipo '{}'",
                            "invalid integer/bitwise operator for type '{}'",
                            self.checker.type_label(&op_ty)
                        ),
                        span,
                    );
                }
                op_ty.clone()
            }
            BinaryOp::Eq | BinaryOp::NotEq => {
                if op_ty == Type::Void {
                    self.checker
                        .diags
                        .error(crate::i18n::tr("no se pueden comparar valores 'void'", "cannot compare 'void' values"), span);
                }
                Type::Bool
            }
            BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq => {
                if !op_ty.is_numeric() && op_ty != Type::Never {
                    self.checker.diags.error(
                        crate::trf!(
                            "comparación ordenada inválida para tipo '{}'",
                            "invalid ordered comparison for type '{}'",
                            self.checker.type_label(&op_ty)
                        ),
                        span,
                    );
                }
                Type::Bool
            }
            BinaryOp::And | BinaryOp::Or => unreachable!(),
        };

        if matches!(op, BinaryOp::Div | BinaryOp::Mod)
            && matches!(r.kind, TypedExprKind::I32Const(0) | TypedExprKind::I64Const(0))
        {
            self.checker.diags.error(crate::i18n::tr("división entre cero: el divisor es siempre 0", "division by zero: the divisor is always 0"), span);
        }

        TypedExpr {
            kind: TypedExprKind::Binary {
                op,
                lhs: Box::new(l),
                rhs: Box::new(r),
                operand_ty: op_ty,
            },
            ty: result_ty,
            span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::parser::parse;

    fn check_src(src: &str) -> (TypedModule, Diagnostics) {
        let mut diags = Diagnostics::new();
        let toks = tokenize(src, &mut diags);
        let prog = parse(&toks, &mut diags);
        let tmod = check(&prog, &mut diags);
        (tmod, diags)
    }

    #[test]
    fn sema_rejects_immutable_assign_and_outside_break() {
        let (_, diags) = check_src("fn f() { let x = 1\n x = 2\n break }");
        assert!(diags.items().len() >= 2);
    }

    #[test]
    fn sema_supports_shadowing_and_mutual_recursion() {
        let (tmod, diags) = check_src(
            "fn even(n: int) -> bool { if n == 0 { true } else { odd(n - 1) } }\n\
             fn odd(n: int) -> bool { if n == 0 { false } else { even(n - 1) } }\n\
             fn shadow() -> int { let x = 1\n let x = 2.5\n x as int }",
        );
        assert!(!diags.has_errors(), "{:?}", diags.items());
        assert_eq!(tmod.funcs.len(), 3);
    }

    #[test]
    fn sema_rejects_non_exhaustive_match() {
        let (_, diags) = check_src(
            "enum Color { Red, Green, Blue }\n\
             fn c(x: Color) -> int { match x { Color::Red => 1, Color::Green => 2 } }",
        );
        assert!(diags.has_errors());
    }

    #[test]
    fn sema_hints_for_semicolon_return_and_deep_nesting() {
        let (_, diags) = check_src("fn f() -> int { let x = 1; x + 1; }");
        assert!(diags.has_errors());
        assert!(
            diags.items().iter().filter_map(|d| d.hint.as_deref()).any(|h| h.contains("`;`")),
            "{:?}",
            diags.items()
        );

        let deep = format!("fn f() -> int {{ {}0{} }}", "(".repeat(2500), ")".repeat(2500));
        assert!(crate::check_source("deep.rt", &deep).is_ok());
    }
}
