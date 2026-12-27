use crate::codegen::gc_linear::{out_of_memory, GcLayout};
use crate::codegen::leb128::*;
use crate::codegen::text_ops;
use crate::ast::BinaryOp;
use crate::sema::{
    ExportKind, Intrinsic, TypedBlock, TypedExpr, TypedExprKind, TypedModule, TypedStmt, Type,
};

#[derive(Debug, Clone, Default)]
pub struct RuntimeNeeds {
    pub arena: bool,
    pub dual_arena: bool,
    pub memcpy: bool,
    pub str_concat: bool,
    pub str_eq: bool,
    pub str_slice: bool,
    pub str_index_of: bool,
    pub str_starts_with: bool,
    pub str_trim: bool,
    pub str_to_int: bool,
    pub char_to_str: bool,
    pub int_to_str: bool,
    pub float_to_str: bool,
    pub list_push_4: bool,
    pub list_push_8: bool,
    pub list_pop_4: bool,
    pub list_pop_8: bool,
    pub list_remove_4: bool,
    pub list_remove_8: bool,
    pub cmd_buf: bool,
    /// El programa pone atributos: el puente necesita el filtro de los que ejecutan código.
    pub set_attr: bool,
    pub trap: bool,
    /// Hay cuentas o conversiones que pueden fallar.
    pub checks: bool,
    pub invoke_void: bool,
    pub invoke_i32: bool,
    pub invoke_str: bool,
    pub alloc_str_export: bool,
    /// El programa usa arenas o direcciones de memoria: no se puede liberar por él.
    pub manual_memory: bool,
    /// Recolector de `gc_linear`. En `wasm-gc` hace falta además que cree textos: `wasm_gc::frees_texts`.
    pub gc: bool,
    /// El puente limpia al acabar cada llamada, porque no hay eventos.
    pub gc_calls: bool,
}

/// Metadatos de un import `rt.<field>` compartidos entre análisis de runtime y puente JS.
#[derive(Debug, Clone, Copy, Default)]
pub struct RtImportMeta {
    pub invoke_void: bool,
    pub invoke_i32: bool,
    pub invoke_str: bool,
    pub alloc_str_export: bool,
    pub arena: bool,
    /// Si JavaScript retiene un callback tras volver de la llamada WASM.
    pub retains_cb: bool,
}

pub fn rt_import_meta(field: &str) -> RtImportMeta {
    let mut m = RtImportMeta::default();
    match field {
        "dom_on_click_fn" | "dom_set_click_fn" | "dom_set_submit_fn" | "app_try" => {
            m.invoke_void = true;
            m.retains_cb = field == "dom_on_click_fn";
        }
        "timer_timeout" | "time_set_timeout" | "time_set_interval" | "raf_request" => {
            m.invoke_void = true;
            m.retains_cb = true;
        }
        "http_get" | "http_request" | "ws_connect" => {
            m.invoke_void = true;
            m.invoke_str = true;
            m.invoke_i32 = true;
            m.alloc_str_export = true;
            m.arena = true;
            m.retains_cb = true;
        }
        "storage_get" | "dom_get_value" | "router_get_hash" | "router_get_path"
        | "time_format_iso" | "test_sent_body" | "test_path" | "test_text" | "test_value"
        | "test_attr" | "test_focused" | "test_saved_file" | "page_langs" | "file_url"
        | "shell_get_session" | "webgl_error" => {
            m.alloc_str_export = true;
            m.arena = true;
        }
        "dom_set_input_fn" | "dom_set_event_fn" | "dom_set_keydown_fn" => {
            m.invoke_str = true;
            m.alloc_str_export = true;
            m.arena = true;
        }
        "http_exchange" | "http_start" | "file_text" | "page_report" | "router_on_change"
        | "router_on_popstate" | "gpu_run" | "shell_on_context" | "shell_on_event" => {
            m.invoke_str = true;
            m.alloc_str_export = true;
            m.arena = true;
            m.retains_cb = true;
        }
        "gpu_check" => {
            m.invoke_i32 = true;
            m.retains_cb = true;
        }
        "file_upload" | "task_start" | "task_start_file" => {
            m.invoke_i32 = true;
            m.invoke_str = true;
            m.alloc_str_export = true;
            m.arena = true;
            m.retains_cb = true;
        }
        f if f.starts_with("text_") || f.starts_with("fmt_") => {
            m.alloc_str_export = true;
            m.arena = true;
        }
        _ => {}
    }
    m
}

impl RuntimeNeeds {
    pub fn analyze(module: &TypedModule) -> Self {
        let mut needs = Self::default();

        for imp in &module.imports {
            if imp.module == "rt" {
                let meta = rt_import_meta(&imp.field);
                needs.invoke_void |= meta.invoke_void;
                needs.invoke_i32 |= meta.invoke_i32;
                needs.invoke_str |= meta.invoke_str;
                needs.alloc_str_export |= meta.alloc_str_export;
                needs.arena |= meta.arena;
            }
        }

        // El puente convierte los valores de los módulos de `[js]`.
        for imp in module.imports.iter().filter(|i| module.js_modules.contains(&i.module)) {
            let mut takes_text = imp.ret == Type::Str;
            for p in &imp.params {
                if let Type::Fn { params, .. } = p {
                    match params.first() {
                        None => needs.invoke_void = true,
                        Some(Type::Str) => {
                            needs.invoke_str = true;
                            takes_text = true;
                        }
                        Some(_) => needs.invoke_i32 = true,
                    }
                }
            }
            if takes_text {
                needs.alloc_str_export = true;
                needs.arena = true;
            }
        }

        if exports_take_str(module) {
            needs.alloc_str_export = true;
            needs.arena = true;
        }

        for f in &module.funcs {
            scan_block(&f.body, &mut needs);
        }

        if needs.str_trim {
            needs.str_slice = true;
        }
        if needs.dual_arena
            || needs.str_concat
            || needs.str_slice
            || needs.str_to_int
            || needs.char_to_str
            || needs.int_to_str
            || needs.float_to_str
            || needs.list_push_4
            || needs.list_push_8
            || needs.list_pop_4
            || needs.list_pop_8
        {
            needs.arena = true;
        }
        if needs.str_concat || needs.str_slice || needs.list_push_4 || needs.list_push_8 {
            needs.memcpy = true;
        }
        // Se limpia entre eventos o, si el navegador no llama a nada después, al acabar cada
        // llamada de JavaScript (`needs.gc_calls`). En ese caso, una global exportada con un
        // texto o una lista lo impide: JavaScript puede haber guardado su valor anterior.
        let events = needs.invoke_void || needs.invoke_i32 || needs.invoke_str;
        let shares_global = module.exports.iter().any(|e| match e.kind {
            ExportKind::Func(_) => false,
            ExportKind::Global(idx) => module.globals.get(idx as usize).is_none_or(|g| g.ty.is_heap()),
        });
        needs.gc = needs.arena && !needs.manual_memory && (events || !shares_global);
        needs.gc_calls = needs.gc && !events;
        // Para decir que falta memoria hace falta el puente. Un módulo que no lo usa se
        // detiene sin mensaje y se puede seguir cargando solo.
        // Lo mismo vale para las cuentas.
        if (needs.arena || needs.checks) && (module.wants_trap || module.imports.iter().any(|i| i.module == "rt" || module.js_modules.contains(&i.module))) {
            needs.trap = true;
        }
        needs
    }
}

/// Compara el entero de la pila con `v`, según sea `int` o `i64`.
pub fn emit_int_eq(code: &mut Vec<u8>, v: i64, ty: &Type) {
    if *ty == Type::I64 {
        code.push(0x42);
        write_i64(code, v);
        code.push(0x51); // i64.eq
    } else {
        code.push(0x41);
        write_i32(code, v as i32);
        code.push(0x46); // i32.eq
    }
}

/// Si alguna función exportada recibe un `str`, JavaScript necesita `__rt_alloc_str`.
pub fn exports_take_str(module: &TypedModule) -> bool {
    let imports = module.imports.len() as u32;
    module.exports.iter().any(|e| match e.kind {
        ExportKind::Func(idx) => idx
            .checked_sub(imports)
            .and_then(|i| module.funcs.get(i as usize))
            .is_some_and(|f| f.params.contains(&Type::Str)),
        ExportKind::Global(_) => false,
    })
}

fn scan_block(block: &TypedBlock, needs: &mut RuntimeNeeds) {
    for s in &block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                scan_expr(value, needs);
            }
            TypedStmt::While { cond, body, .. } => {
                scan_expr(cond, needs);
                scan_block(body, needs);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                scan_expr(e, needs);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &block.tail {
        scan_expr(t, needs);
    }
}

/// `+`, `-` y `*` entre enteros se detienen si el resultado no cabe.
pub fn checked_arith(op: BinaryOp, ty: &Type) -> bool {
    matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul) && matches!(ty, Type::I32 | Type::I64)
}

/// Divisiones y restos de enteros que pueden fallar: el divisor no es un número ya conocido
/// que sirva.
pub fn checked_div(op: BinaryOp, ty: &Type, rhs: &TypedExpr) -> bool {
    matches!(op, BinaryOp::Div | BinaryOp::Mod)
        && matches!(ty, Type::I32 | Type::I64)
        && match rhs.kind {
            TypedExprKind::I32Const(v) => v == 0 || v == -1,
            TypedExprKind::I64Const(v) => v == 0 || v == -1,
            _ => true,
        }
}

/// Conversiones que se detienen si el valor no cabe.
pub fn checked_cast(from: &Type, to: &Type) -> bool {
    matches!(
        (from, to),
        (Type::I64, Type::I32) | (Type::F32 | Type::F64, Type::I32 | Type::I64)
    )
}

fn scan_expr(expr: &TypedExpr, needs: &mut RuntimeNeeds) {
    match &expr.kind {
        TypedExprKind::Binary { op, lhs, rhs, operand_ty } => {
            needs.checks |= checked_arith(*op, operand_ty) || checked_div(*op, operand_ty, rhs);
            scan_expr(lhs, needs);
            scan_expr(rhs, needs);
        }
        TypedExprKind::StrConcat { lhs, rhs } => {
            needs.str_concat = true;
            scan_expr(lhs, needs);
            scan_expr(rhs, needs);
        }
        TypedExprKind::StrEq { lhs, rhs, .. } => {
            needs.str_eq = true;
            scan_expr(lhs, needs);
            scan_expr(rhs, needs);
        }
        TypedExprKind::StructNew { fields, .. } | TypedExprKind::TagNew { fields, .. } => {
            needs.arena = true;
            for (_, _, e) in fields {
                scan_expr(e, needs);
            }
        }
        TypedExprKind::ListNew { elems, .. } => {
            needs.arena = true;
            for e in elems {
                scan_expr(e, needs);
            }
        }
        TypedExprKind::ListGet { target, index, .. } => {
            needs.trap = true;
            scan_expr(target, needs);
            scan_expr(index, needs);
        }
        TypedExprKind::ClosureNew { captures, .. } => {
            needs.arena = true;
            for (_, _, e) in captures {
                scan_expr(e, needs);
            }
        }
        TypedExprKind::Assert { cond, .. } => {
            needs.trap = true;
            scan_expr(cond, needs);
        }
        TypedExprKind::Panic { .. } => {
            needs.trap = true;
        }
        TypedExprKind::IntrinsicCall { intrinsic, args } => {
            match intrinsic {
                Intrinsic::StrSlice => needs.str_slice = true,
                Intrinsic::StrNew => needs.arena = true,
                Intrinsic::StrPut => needs.memcpy = true,
                Intrinsic::StrIndexOf | Intrinsic::StrContains => needs.str_index_of = true,
                Intrinsic::StrStartsWith => needs.str_starts_with = true,
                Intrinsic::StrTrim => needs.str_trim = true,
                Intrinsic::StrToInt => needs.str_to_int = true,
                Intrinsic::CharToStr => needs.char_to_str = true,
                Intrinsic::IntToStr => needs.int_to_str = true,
                Intrinsic::FloatToStr => needs.float_to_str = true,
                Intrinsic::MemLoadI32
                | Intrinsic::MemStoreI32
                | Intrinsic::MemLoadU8
                | Intrinsic::MemStoreU8 => needs.manual_memory = true,
                Intrinsic::ArenaMark | Intrinsic::ArenaReset | Intrinsic::ArenaUsed => {
                    needs.manual_memory = true;
                    needs.arena = true;
                }
                Intrinsic::ArenaUseTemp
                | Intrinsic::ArenaUseMain
                | Intrinsic::ArenaResetTemp
                | Intrinsic::ArenaTempUsed => {
                    needs.manual_memory = true;
                    needs.dual_arena = true;
                }
                Intrinsic::ListPush => {
                    if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                        if inner.is_64bit() {
                            needs.list_push_8 = true;
                        } else {
                            needs.list_push_4 = true;
                        }
                    }
                }
                Intrinsic::ListPop => {
                    if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                        if inner.is_64bit() {
                            needs.list_pop_8 = true;
                        } else {
                            needs.list_pop_4 = true;
                        }
                    }
                }
                Intrinsic::ListRemoveAt => {
                    if let Some(Type::List(inner)) = args.first().map(|a| &a.ty) {
                        if inner.is_64bit() {
                            needs.list_remove_8 = true;
                        } else {
                            needs.list_remove_4 = true;
                        }
                    }
                }
                Intrinsic::ListSetAt => {
                    needs.trap = true;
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
                    needs.cmd_buf = true;
                    needs.set_attr |= *intrinsic == Intrinsic::CmdSetAttr;
                }
                _ => {}
            }
            for a in args {
                scan_expr(a, needs);
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            scan_expr(scrutinee, needs);
            for arm in arms {
                if arm
                    .checks
                    .iter()
                    .any(|c| matches!(c, crate::sema::TypedMatchCheck::StrEq(..)))
                {
                    needs.str_eq = true;
                }
                scan_expr(&arm.body, needs);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. } => scan_expr(e, needs),
        TypedExprKind::Cast { expr: e, from, to } => {
            needs.checks |= checked_cast(from, to);
            scan_expr(e, needs);
        }
        TypedExprKind::Call { args, .. } => {
            for a in args {
                scan_expr(a, needs);
            }
        }
        TypedExprKind::CallIndirect { callee, args, .. } => {
            scan_expr(callee, needs);
            for a in args {
                scan_expr(a, needs);
            }
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            scan_expr(cond, needs);
            scan_block(then_branch, needs);
            if let Some(eb) = else_branch {
                scan_expr(eb, needs);
            }
        }
        TypedExprKind::Block(b) => scan_block(b, needs),
        _ => {}
    }
}

/// Funciones de `gc_linear`, que se exportan al puente salvo `ensure`.
#[derive(Debug, Clone, Copy)]
pub struct GcFuncs {
    pub layout: GcLayout,
    pub ensure: u32,
    pub due: u32,
    pub begin: u32,
    pub mark: u32,
    pub end: u32,
}

/// Índices asignados en la sección Function/Code y Type Section para los helpers internos.
#[derive(Debug, Clone, Default)]
pub struct RuntimeLayout {
    pub heap_ptr_global: Option<u32>,
    pub temp_ptr_global: Option<u32>,
    pub arena_mode_global: Option<u32>,
    pub temp_base: u32,
    pub main_heap_start: u32,
    pub cmd_len_global: Option<u32>,
    pub trap_import_idx: Option<u32>,
    pub dom_flush_import_idx: Option<u32>,
    pub fn_alloc: Option<u32>,
    pub fn_memcpy: Option<u32>,
    pub fn_str_concat: Option<u32>,
    pub fn_str_eq: Option<u32>,
    pub fn_str_slice: Option<u32>,
    pub fn_str_index_of: Option<u32>,
    pub fn_str_starts_with: Option<u32>,
    pub fn_str_trim: Option<u32>,
    pub fn_str_to_int: Option<u32>,
    pub fn_char_to_str: Option<u32>,
    pub fn_int_to_str: Option<u32>,
    pub fn_float_to_str: Option<u32>,
    pub fn_list_push_4: Option<u32>,
    pub fn_list_push_8: Option<u32>,
    pub fn_list_pop_4: Option<u32>,
    pub fn_list_pop_8: Option<u32>,
    pub fn_list_remove_4: Option<u32>,
    pub fn_list_remove_8: Option<u32>,
    pub fn_cmd_flush: Option<u32>,
    pub fn_invoke_void: Option<u32>,
    pub fn_invoke_i32: Option<u32>,
    pub fn_invoke_str: Option<u32>,
    pub fn_alloc_str: Option<u32>,
    pub gc: Option<GcFuncs>,
    pub helper_names: Vec<(u32, String)>,
}

/// Crece hasta que la memoria llegue a `new_end` o detiene el programa.
/// Locales: 1=ptr, 2=new_end, 3=cur_bytes, 4=páginas que faltan.
fn emit_grow(c: &mut Vec<u8>, trap: Option<u32>) {
    // if new_end < ptr { la suma dio la vuelta: no cabe }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x49, 0x04, 0x40]);
    c.extend(out_of_memory(trap));
    c.push(0x0B);
    // cur_bytes = memory.size << 16
    c.extend_from_slice(&[0x3F, 0x00, 0x41, 0x10, 0x74, 0x21, 0x03]);
    // if new_end > cur_bytes { grow }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x03, 0x4B, 0x04, 0x40]); // i32.gt_u, if void
    c.extend_from_slice(&[
        0x20, 0x02, 0x20, 0x03, 0x6B, // new_end - cur_bytes
        0x41, 0xFF, 0xFF, 0x03, 0x6A, // + 65535
        0x41, 0x10, 0x76, // >> 16 (shr_u)
        0x21, 0x04, // local.set 4
        0x20, 0x04, 0x40, 0x00, // memory.grow
        0x41, 0x7F, 0x46, 0x04, 0x40, // if resultado == -1
    ]);
    c.extend(out_of_memory(trap));
    c.extend_from_slice(&[0x0B, 0x0B]);
}

/// Valida `size` (no nulo, no negativo ni > 0x7FFF_FFF8) y lo redondea a múltiplo de 8.
fn emit_align_alloc_size(c: &mut Vec<u8>, trap: Option<u32>) {
    // if (size as u32) > 0x7FFF_FFF8 { out_of_memory }
    c.push(0x20);
    c.push(0x00);
    c.push(0x41);
    write_i32(c, 0x7FFF_FFF8_u32 as i32);
    c.extend_from_slice(&[0x4B, 0x04, 0x40]); // i32.gt_u, if void
    c.extend(out_of_memory(trap));
    c.push(0x0B);
    // if size == 0 { size = 1 }
    c.extend_from_slice(&[0x20, 0x00, 0x45, 0x04, 0x40, 0x41, 0x01, 0x21, 0x00, 0x0B]);
    // size = (size + 7) & -8
    c.extend_from_slice(&[0x20, 0x00, 0x41, 0x07, 0x6A, 0x41, 0x78, 0x71, 0x21, 0x00]);
}

/// Emite el cuerpo de `__rt_alloc(size: i32) -> i32`.
pub fn body_alloc(heap_global: u32, trap: Option<u32>) -> Vec<u8> {
    // locals: 0=size, 1=ptr, 2=new_end, 3=cur_bytes, 4=pages
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 4);
    c.push(0x7F); // 4 locals i32

    emit_align_alloc_size(&mut c, trap);
    // ptr = global.get heap_global
    c.push(0x23);
    write_u32(&mut c, heap_global);
    c.extend_from_slice(&[0x21, 0x01]);
    // new_end = ptr + size
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x00, 0x6A, 0x21, 0x02]);
    emit_grow(&mut c, trap);
    // global.set heap_global = new_end
    c.extend_from_slice(&[0x20, 0x02, 0x24]);
    write_u32(&mut c, heap_global);
    // return ptr
    c.extend_from_slice(&[0x20, 0x01, 0x0B]);
    c
}

/// Emite el cuerpo de `__rt_str_concat(a: i32, b: i32) -> i32`.
pub fn body_str_concat(fn_alloc: u32, fn_memcpy: u32, trap: Option<u32>) -> Vec<u8> {
    // params: 0=a, 1=b; locals: 2=la, 3=lb, 4=ptr
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    // la = i32.load(a), lb = i32.load(b)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]);
    c.extend_from_slice(&[0x20, 0x01, 0x28, 0x02, 0x00, 0x21, 0x03]);
    // Evitar overflow en 4 + la + lb: la > 0x7FFF_FFFB || lb > 0x7FFF_FFFB - la
    c.extend_from_slice(&[0x20, 0x02, 0x41]);
    write_i32(&mut c, 0x7FFF_FFFB_u32 as i32);
    c.extend_from_slice(&[0x4B, 0x04, 0x40]);
    c.extend(out_of_memory(trap));
    c.push(0x0B);
    c.extend_from_slice(&[0x20, 0x03, 0x41]);
    write_i32(&mut c, 0x7FFF_FFFB_u32 as i32);
    c.extend_from_slice(&[0x20, 0x02, 0x6B, 0x4B, 0x04, 0x40]);
    c.extend(out_of_memory(trap));
    c.push(0x0B);
    // ptr = alloc(4 + la + lb)
    c.extend_from_slice(&[0x41, 0x04, 0x20, 0x02, 0x6A, 0x20, 0x03, 0x6A, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x04]);
    // i32.store(ptr, la + lb)
    c.extend_from_slice(&[0x20, 0x04, 0x20, 0x02, 0x20, 0x03, 0x6A, 0x36, 0x02, 0x00]);
    // memcpy(ptr + 4, a + 4, la)
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x04, 0x6A]);
    c.extend_from_slice(&[0x20, 0x00, 0x41, 0x04, 0x6A]);
    c.extend_from_slice(&[0x20, 0x02, 0x10]);
    write_u32(&mut c, fn_memcpy);
    // memcpy(ptr + 4 + la, b + 4, lb)
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x04, 0x6A, 0x20, 0x02, 0x6A]);
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x04, 0x6A]);
    c.extend_from_slice(&[0x20, 0x03, 0x10]);
    write_u32(&mut c, fn_memcpy);
    // return ptr
    c.extend_from_slice(&[0x20, 0x04, 0x0B]);
    c
}

/// Emite el cuerpo de `__rt_str_eq(a: i32, b: i32) -> i32`.
pub fn body_str_eq(simd: bool) -> Vec<u8> {
    if simd {
        return text_ops::body_str_eq();
    }
    // params: 0=a, 1=b; locals: 2=len, 3=i
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 2);
    c.push(0x7F);
    // if a == b return 1
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x01, 0x46, 0x04, 0x40, 0x41, 0x01, 0x0F, 0x0B]);
    // len = load(a)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]);
    // if len != load(b) return 0
    c.extend_from_slice(&[
        0x20, 0x02, 0x20, 0x01, 0x28, 0x02, 0x00, 0x47, 0x04, 0x40, 0x41, 0x00, 0x0F, 0x0B,
    ]);
    // i = 0; while i < len
    c.extend_from_slice(&[0x41, 0x00, 0x21, 0x03]);
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x02, 0x4E, 0x0D, 0x01]); // i >= len -> break
    // if load8(a + 4 + i) != load8(b + 4 + i) return 0
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x03, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x03, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x47, 0x04, 0x40, 0x41, 0x00, 0x0F, 0x0B]);
    // i += 1; br 0
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x01, 0x6A, 0x21, 0x03, 0x0C, 0x00, 0x0B, 0x0B]);
    c.extend_from_slice(&[0x41, 0x01, 0x0B]); // return 1
    c
}

/// Emite el cuerpo de `__rt_int_to_str(n: i32) -> i32`.
pub fn body_int_to_str(fn_alloc: u32) -> Vec<u8> {
    // param 0: n (i32)
    // locals: 1=neg(i32), 2=len(i32), 3=ptr(i32), 4=idx(i32), 5=val(i64), 6=tmp(i64)
    let mut c = Vec::new();
    write_u32(&mut c, 2);
    write_u32(&mut c, 4);
    c.push(0x7F); // locals 1..4 i32
    write_u32(&mut c, 2);
    c.push(0x7E); // locals 5..6 i64

    // if n == 0 { ptr = alloc(5); store(ptr, 1); store8(ptr+4, '0'); return ptr }
    c.extend_from_slice(&[0x20, 0x00, 0x45, 0x04, 0x40]);
    c.extend_from_slice(&[0x41, 0x05, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x03]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x01, 0x36, 0x02, 0x00]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x30, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x03, 0x0F, 0x0B]);

    // val = i64.extend_i32_s(n)
    c.extend_from_slice(&[0x20, 0x00, 0xAC, 0x21, 0x05]);
    // if val < 0 { neg = 1; val = -val }
    c.extend_from_slice(&[0x20, 0x05, 0x42, 0x00, 0x53, 0x04, 0x40]);
    c.extend_from_slice(&[0x41, 0x01, 0x21, 0x01]);
    c.extend_from_slice(&[0x42, 0x00, 0x20, 0x05, 0x7D, 0x21, 0x05, 0x0B]);

    // contar dígitos: tmp = val; len = neg
    c.extend_from_slice(&[0x20, 0x05, 0x21, 0x06, 0x20, 0x01, 0x21, 0x02]);
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x06, 0x50, 0x0D, 0x01]); // i64.eqz -> break
    c.extend_from_slice(&[0x20, 0x06, 0x42, 0x0A, 0x7F, 0x21, 0x06]); // tmp /= 10
    c.extend_from_slice(&[0x20, 0x02, 0x41, 0x01, 0x6A, 0x21, 0x02]); // len += 1
    c.extend_from_slice(&[0x0C, 0x00, 0x0B, 0x0B]);

    // ptr = alloc(4 + len); store(ptr, len)
    c.extend_from_slice(&[0x41, 0x04, 0x20, 0x02, 0x6A, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x03]);
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x02, 0x36, 0x02, 0x00]);

    // if neg != 0 { store8(ptr + 4, '-') }
    c.extend_from_slice(&[0x20, 0x01, 0x04, 0x40]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x2D, 0x3A, 0x00, 0x04, 0x0B]);

    // idx = len - 1; while val > 0
    c.extend_from_slice(&[0x20, 0x02, 0x41, 0x01, 0x6B, 0x21, 0x04]);
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x05, 0x50, 0x0D, 0x01]);
    // store8(ptr + 4 + idx, '0' + (val % 10))
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x04, 0x6A]);
    c.extend_from_slice(&[0x20, 0x05, 0x42, 0x0A, 0x81, 0xA7, 0x41, 0x30, 0x6A]);
    c.extend_from_slice(&[0x3A, 0x00, 0x04]);
    // val /= 10; idx -= 1
    c.extend_from_slice(&[0x20, 0x05, 0x42, 0x0A, 0x7F, 0x21, 0x05]);
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x01, 0x6B, 0x21, 0x04]);
    c.extend_from_slice(&[0x0C, 0x00, 0x0B, 0x0B]);

    c.extend_from_slice(&[0x20, 0x03, 0x0B]);
    c
}

/// Emite `__rt_list_push_4(list_ptr: i32, val: i32)` o `__rt_list_push_8(list_ptr: i32, val: i64)`.
pub fn body_list_push(elem_bytes: u32, fn_alloc: u32, fn_memcpy: u32, trap: Option<u32>) -> Vec<u8> {
    // params: 0=list, 1=val; locals: 2=len, 3=cap, 4=data, 5=new_cap, 6=new_data
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 5);
    c.push(0x7F);
    // len = load(list+0), cap = load(list+4), data = load(list+8)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]);
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x04, 0x21, 0x03]);
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x08, 0x21, 0x04]);

    // if len == cap { grow 2x }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x03, 0x46, 0x04, 0x40]);
    // Evitar overflow en cap * 2 * elem_bytes
    let max_half_cap = (0x7FFF_FFFF_u32 / (2 * elem_bytes)) as i32;
    c.extend_from_slice(&[0x20, 0x03, 0x41]);
    write_i32(&mut c, max_half_cap);
    c.extend_from_slice(&[0x4B, 0x04, 0x40]); // i32.gt_u, if void
    c.extend(out_of_memory(trap));
    c.push(0x0B);
    // new_cap = if cap == 0 { 4 } else { cap * 2 }
    c.extend_from_slice(&[
        0x20, 0x03, 0x45, 0x04, 0x7F, 0x41, 0x04, 0x05, 0x20, 0x03, 0x41, 0x02, 0x6C, 0x0B, 0x21,
        0x05,
    ]);
    // new_data = alloc(new_cap * elem_bytes)
    c.extend_from_slice(&[0x20, 0x05, 0x41]);
    write_i32(&mut c, elem_bytes as i32);
    c.extend_from_slice(&[0x6C, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x06]);
    // if len > 0 { memcpy(new_data, data, len * elem_bytes) }
    c.extend_from_slice(&[0x20, 0x02, 0x41, 0x00, 0x4A, 0x04, 0x40]);
    c.extend_from_slice(&[0x20, 0x06, 0x20, 0x04, 0x20, 0x02, 0x41]);
    write_i32(&mut c, elem_bytes as i32);
    c.extend_from_slice(&[0x6C, 0x10]);
    write_u32(&mut c, fn_memcpy);
    c.push(0x0B);
    // store(list+4, new_cap); store(list+8, new_data); data = new_data
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x05, 0x36, 0x02, 0x04]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x06, 0x36, 0x02, 0x08]);
    c.extend_from_slice(&[0x20, 0x06, 0x21, 0x04]);
    c.push(0x0B); // end if grow

    // store val at data + len * elem_bytes
    c.extend_from_slice(&[0x20, 0x04, 0x20, 0x02, 0x41]);
    write_i32(&mut c, elem_bytes as i32);
    c.extend_from_slice(&[0x6C, 0x6A, 0x20, 0x01]);
    if elem_bytes == 8 {
        c.extend_from_slice(&[0x37, 0x03, 0x00]); // i64.store
    } else {
        c.extend_from_slice(&[0x36, 0x02, 0x00]); // i32.store
    }
    // store(list+0, len + 1)
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x02, 0x41, 0x01, 0x6A, 0x36, 0x02, 0x00, 0x0B]);
    c
}

/// Emite `__rt_cmd_flush()`.
pub fn body_cmd_flush(cmd_len_global: u32, dom_flush_import: u32) -> Vec<u8> {
    let mut c = Vec::new();
    write_u32(&mut c, 0); // 0 locals
    c.push(0x23);
    write_u32(&mut c, cmd_len_global);
    c.extend_from_slice(&[0x41, 0x00, 0x4A, 0x04, 0x40]); // if cmd_len > 0
    c.extend_from_slice(&[0x41, 0x10]); // ptr = 16
    c.push(0x23);
    write_u32(&mut c, cmd_len_global);
    // Se vacía antes de enviar: si el navegador rechaza una orden, no se repite.
    c.extend_from_slice(&[0x41, 0x00, 0x24]);
    write_u32(&mut c, cmd_len_global);
    c.push(0x10);
    write_u32(&mut c, dom_flush_import);
    c.extend_from_slice(&[0x0B, 0x0B]);
    c
}

/// Emite `__rt_invoke_void(closure_ptr: i32)`.
pub fn body_invoke(has_arg: bool, type_idx: u32) -> Vec<u8> {
    let mut c = Vec::new();
    write_u32(&mut c, 0);
    c.extend_from_slice(&[0x20, 0x00]); // env_ptr = closure_ptr
    if has_arg {
        c.extend_from_slice(&[0x20, 0x01]);
    }
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00]); // table_idx = i32.load(closure_ptr)
    c.push(0x11); // call_indirect
    write_u32(&mut c, type_idx);
    c.push(0x00); // table 0
    c.push(0x0B);
    c
}

/// Emite `__rt_alloc_str(len: i32) -> i32`.
pub fn body_alloc_str(fn_alloc: u32) -> Vec<u8> {
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 1);
    c.push(0x7F); // local 1 = ptr
    c.extend_from_slice(&[0x41, 0x04, 0x20, 0x00, 0x6A, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x01]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x00, 0x36, 0x02, 0x00]);
    c.extend_from_slice(&[0x20, 0x01, 0x0B]);
    c
}

/// Emite `__rt_char_to_str(c: i32) -> i32`: el carácter Unicode `c` en UTF-8. Un número que
/// no es un carácter da U+FFFD.
pub fn body_char_to_str(fn_alloc: u32) -> Vec<u8> {
    // param 0: c; locals: 1=ptr, 2=len, 3=bytes ya empaquetados en little-endian
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    let i32_const = |c: &mut Vec<u8>, v: i32| {
        c.push(0x41);
        write_i32(c, v);
    };
    // if c >=u 0x110000 or c - 0xD800 <u 0x800 { c = 0xFFFD }
    c.extend_from_slice(&[0x20, 0x00]);
    i32_const(&mut c, 0x11_0000);
    c.extend_from_slice(&[0x4F, 0x20, 0x00]);
    i32_const(&mut c, 0xD800);
    c.push(0x6B);
    i32_const(&mut c, 0x800);
    c.extend_from_slice(&[0x49, 0x72, 0x04, 0x40]);
    i32_const(&mut c, 0xFFFD);
    c.extend_from_slice(&[0x21, 0x00, 0x0B]);

    // Un caso por longitud: (límite, marca del primer byte).
    for (len, limit, lead) in [(1, 0x80, 0), (2, 0x800, 0xC0), (3, 0x1_0000, 0xE0), (4, 0, 0xF0)] {
        if len < 4 {
            c.extend_from_slice(&[0x20, 0x00]);
            i32_const(&mut c, limit);
            c.extend_from_slice(&[0x48, 0x04, 0x40]);
        }
        i32_const(&mut c, len);
        c.extend_from_slice(&[0x21, 0x02]);
        // lead | c >> 6 * (len - 1)
        i32_const(&mut c, lead);
        c.extend_from_slice(&[0x20, 0x00]);
        i32_const(&mut c, 6 * (len - 1));
        c.extend_from_slice(&[0x76, 0x72]);
        for i in 1..len {
            // | (0x80 | c >> 6 * (len - 1 - i) & 0x3F) << 8 * i
            c.extend_from_slice(&[0x20, 0x00]);
            i32_const(&mut c, 6 * (len - 1 - i));
            c.push(0x76);
            i32_const(&mut c, 0x3F);
            c.push(0x71);
            i32_const(&mut c, 0x80);
            c.push(0x72);
            i32_const(&mut c, 8 * i);
            c.extend_from_slice(&[0x74, 0x72]);
        }
        c.extend_from_slice(&[0x21, 0x03]);
        if len < 4 {
            c.push(0x05);
        }
    }
    c.extend_from_slice(&[0x0B, 0x0B, 0x0B]);

    // ptr = alloc(8); ptr.len = len; ptr.bytes = bytes; ptr
    c.extend_from_slice(&[0x41, 0x08, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x22, 0x01, 0x20, 0x02, 0x36, 0x02, 0x00]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x03, 0x36, 0x02, 0x04]);
    c.extend_from_slice(&[0x20, 0x01, 0x0B]);
    c
}

/// Emite `__rt_str_slice(s: i32, start: i32, end: i32) -> i32`.
pub fn body_str_slice(fn_alloc: u32, fn_memcpy: u32) -> Vec<u8> {
    // params: 0=s, 1=start, 2=end; locals: 3=len, 4=new_len, 5=ptr
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    // len = load(s)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x03]);
    // if start < 0 { start = 0 }
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x00, 0x48, 0x04, 0x40, 0x41, 0x00, 0x21, 0x01, 0x0B]);
    // if start > len { start = len }
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x03, 0x4A, 0x04, 0x40, 0x20, 0x03, 0x21, 0x01, 0x0B]);
    // if end < start { end = start }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x48, 0x04, 0x40, 0x20, 0x01, 0x21, 0x02, 0x0B]);
    // if end > len { end = len }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x03, 0x4A, 0x04, 0x40, 0x20, 0x03, 0x21, 0x02, 0x0B]);
    // new_len = end - start
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x6B, 0x21, 0x04]);
    // ptr = alloc(4 + new_len)
    c.extend_from_slice(&[0x41, 0x04, 0x20, 0x04, 0x6A, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x05]);
    // store(ptr, new_len)
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x04, 0x36, 0x02, 0x00]);
    // memcpy(ptr + 4, s + 4 + start, new_len)
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x04, 0x6A]);
    c.extend_from_slice(&[0x20, 0x00, 0x41, 0x04, 0x6A, 0x20, 0x01, 0x6A]);
    c.extend_from_slice(&[0x20, 0x04, 0x10]);
    write_u32(&mut c, fn_memcpy);
    c.extend_from_slice(&[0x20, 0x05, 0x0B]);
    c
}

/// Emite `__rt_str_starts_with(s: i32, pre: i32) -> i32`.
pub fn body_str_starts_with(simd: bool) -> Vec<u8> {
    if simd {
        return text_ops::body_str_starts_with();
    }
    // params: 0=s, 1=pre; locals: 2=slen, 3=plen, 4=i
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]);
    c.extend_from_slice(&[0x20, 0x01, 0x28, 0x02, 0x00, 0x21, 0x03]);
    // if plen > slen return 0
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x02, 0x4A, 0x04, 0x40, 0x41, 0x00, 0x0F, 0x0B]);
    // i = 0; while i < plen
    c.extend_from_slice(&[0x41, 0x00, 0x21, 0x04, 0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x04, 0x20, 0x03, 0x4E, 0x0D, 0x01]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x04, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x04, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x47, 0x04, 0x40, 0x41, 0x00, 0x0F, 0x0B]);
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x01, 0x6A, 0x21, 0x04, 0x0C, 0x00, 0x0B, 0x0B]);
    c.extend_from_slice(&[0x41, 0x01, 0x0B]);
    c
}

/// Emite `__rt_str_index_of(hay: i32, needle: i32) -> i32`.
pub fn body_str_index_of(simd: bool) -> Vec<u8> {
    if simd {
        return text_ops::body_str_index_of();
    }
    // params: 0=hay, 1=needle; locals: 2=hlen, 3=nlen, 4=limit, 5=i, 6=j, 7=ok
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 6);
    c.push(0x7F);
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]); // hlen
    c.extend_from_slice(&[0x20, 0x01, 0x28, 0x02, 0x00, 0x21, 0x03]); // nlen
    // if nlen == 0 return 0
    c.extend_from_slice(&[0x20, 0x03, 0x45, 0x04, 0x40, 0x41, 0x00, 0x0F, 0x0B]);
    // if nlen > hlen return -1
    c.extend_from_slice(&[0x20, 0x03, 0x20, 0x02, 0x4A, 0x04, 0x40, 0x41, 0x7F, 0x0F, 0x0B]);
    // limit = hlen - nlen; i = 0
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x03, 0x6B, 0x21, 0x04, 0x41, 0x00, 0x21, 0x05]);
    // outer loop: while i <= limit
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x04, 0x4A, 0x0D, 0x01]); // i > limit -> break
    c.extend_from_slice(&[0x41, 0x00, 0x21, 0x06, 0x41, 0x01, 0x21, 0x07]); // j = 0, ok = 1
    // inner loop: while j < nlen
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x06, 0x20, 0x03, 0x4E, 0x0D, 0x01]); // j >= nlen -> break
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x05, 0x6A, 0x20, 0x06, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x06, 0x6A, 0x2D, 0x00, 0x04]);
    c.extend_from_slice(&[0x47, 0x04, 0x40, 0x41, 0x00, 0x21, 0x07, 0x0C, 0x02, 0x0B]); // mismatch -> ok=0, break inner
    c.extend_from_slice(&[0x20, 0x06, 0x41, 0x01, 0x6A, 0x21, 0x06, 0x0C, 0x00, 0x0B, 0x0B]);
    // if ok != 0 return i
    c.extend_from_slice(&[0x20, 0x07, 0x04, 0x40, 0x20, 0x05, 0x0F, 0x0B]);
    // i += 1
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x01, 0x6A, 0x21, 0x05, 0x0C, 0x00, 0x0B, 0x0B]);
    c.extend_from_slice(&[0x41, 0x7F, 0x0B]); // return -1
    c
}

/// Emite `__rt_str_trim(s: i32) -> i32`.
pub fn body_str_trim(fn_str_slice: u32) -> Vec<u8> {
    // param 0: s; locals: 1=start, 2=end, 3=ch
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    c.extend_from_slice(&[0x41, 0x00, 0x21, 0x01]); // start = 0
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x02]); // end = len(s)
    // while start < end
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x02, 0x4E, 0x0D, 0x01]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x01, 0x6A, 0x2D, 0x00, 0x04, 0x21, 0x03]);
    // is_ws: ch == 32 || ch == 9 || ch == 10 || ch == 13
    c.extend_from_slice(&[
        0x20, 0x03, 0x41, 0x20, 0x46,
        0x20, 0x03, 0x41, 0x09, 0x46, 0x72,
        0x20, 0x03, 0x41, 0x0A, 0x46, 0x72,
        0x20, 0x03, 0x41, 0x0D, 0x46, 0x72,
        0x45, 0x0D, 0x01, // !ws -> break
    ]);
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x01, 0x6A, 0x21, 0x01, 0x0C, 0x00, 0x0B, 0x0B]);
    // while end > start
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x4C, 0x0D, 0x01]); // end <= start -> break
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x02, 0x41, 0x01, 0x6B, 0x6A, 0x2D, 0x00, 0x04, 0x21, 0x03]);
    c.extend_from_slice(&[
        0x20, 0x03, 0x41, 0x20, 0x46,
        0x20, 0x03, 0x41, 0x09, 0x46, 0x72,
        0x20, 0x03, 0x41, 0x0A, 0x46, 0x72,
        0x20, 0x03, 0x41, 0x0D, 0x46, 0x72,
        0x45, 0x0D, 0x01,
    ]);
    c.extend_from_slice(&[0x20, 0x02, 0x41, 0x01, 0x6B, 0x21, 0x02, 0x0C, 0x00, 0x0B, 0x0B]);
    // return str_slice(s, start, end)
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x01, 0x20, 0x02, 0x10]);
    write_u32(&mut c, fn_str_slice);
    c.push(0x0B);
    c
}

/// Emite `__rt_str_to_int(s: i32) -> i32` devolviendo Option<int> (none_ptr o Some(val)).
pub fn body_str_to_int(fn_alloc: u32, none_ptr: u32) -> Vec<u8> {
    // param 0: s; locals: 1=len, 2=i, 3=neg, 4=acc, 5=ch, 6=ptr
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 6);
    c.push(0x7F);
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x01]); // len
    // if len == 0 return none_ptr
    c.extend_from_slice(&[0x20, 0x01, 0x45, 0x04, 0x40, 0x41]);
    write_i32(&mut c, none_ptr as i32);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // ch = load8(s + 4)
    c.extend_from_slice(&[0x20, 0x00, 0x2D, 0x00, 0x04, 0x21, 0x05]);
    // if ch == '-' { neg = 1; i = 1 } else if ch == '+' { i = 1 }
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x2D, 0x46, 0x04, 0x40, 0x41, 0x01, 0x21, 0x03, 0x41, 0x01, 0x21, 0x02, 0x05]);
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x2B, 0x46, 0x04, 0x40, 0x41, 0x01, 0x21, 0x02, 0x0B, 0x0B]);
    // if i >= len return none_ptr
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x4E, 0x04, 0x40, 0x41]);
    write_i32(&mut c, none_ptr as i32);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // while i < len
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x4E, 0x0D, 0x01]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x02, 0x6A, 0x2D, 0x00, 0x04, 0x21, 0x05]);
    // if ch < '0' || ch > '9' return none_ptr
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x30, 0x48, 0x20, 0x05, 0x41, 0x39, 0x4A, 0x72, 0x04, 0x40, 0x41]);
    write_i32(&mut c, none_ptr as i32);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // Si acc * 10 + d no cabe en i32 (límite 2147483647, o 2147483648 si es
    // negativo) return none_ptr:
    // acc >u 214748364 || (acc == 214748364 && d >u 7 + neg)
    c.extend_from_slice(&[0x20, 0x04, 0x41]);
    write_i32(&mut c, i32::MAX / 10);
    c.extend_from_slice(&[0x4B, 0x20, 0x04, 0x41]);
    write_i32(&mut c, i32::MAX / 10);
    c.extend_from_slice(&[0x46, 0x20, 0x05, 0x41, 0x30, 0x6B, 0x41, 0x07, 0x20, 0x03, 0x6A, 0x4B, 0x71, 0x72, 0x04, 0x40, 0x41]);
    write_i32(&mut c, none_ptr as i32);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // acc = acc * 10 + (ch - '0'); i += 1
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x0A, 0x6C, 0x20, 0x05, 0x41, 0x30, 0x6B, 0x6A, 0x21, 0x04]);
    c.extend_from_slice(&[0x20, 0x02, 0x41, 0x01, 0x6A, 0x21, 0x02, 0x0C, 0x00, 0x0B, 0x0B]);
    // if neg { acc = -acc }
    c.extend_from_slice(&[0x20, 0x03, 0x04, 0x40, 0x41, 0x00, 0x20, 0x04, 0x6B, 0x21, 0x04, 0x0B]);
    // ptr = alloc(16); store(ptr, 1); store(ptr+8, acc); return ptr
    c.extend_from_slice(&[0x41, 0x10, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x06]);
    c.extend_from_slice(&[0x20, 0x06, 0x41, 0x01, 0x36, 0x02, 0x00]);
    c.extend_from_slice(&[0x20, 0x06, 0x20, 0x04, 0x36, 0x02, 0x08]);
    c.extend_from_slice(&[0x20, 0x06, 0x0B]);
    c
}

/// Emite `__rt_alloc_dual(size: i32) -> i32` con soporte de arena temporal de frame + arena principal.
pub fn body_alloc_dual(
    heap_global: u32,
    temp_global: u32,
    mode_global: u32,
    temp_limit: u32,
    trap: Option<u32>,
) -> Vec<u8> {
    // locals: 0=size, 1=ptr, 2=new_end, 3=cur_bytes, 4=pages
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 4);
    c.push(0x7F);

    emit_align_alloc_size(&mut c, trap);

    // if global.get(mode_global) == 1
    c.push(0x23);
    write_u32(&mut c, mode_global);
    c.extend_from_slice(&[0x41, 0x01, 0x46, 0x04, 0x40]);
    // ptr = global.get temp_global; new_end = ptr + size
    c.push(0x23);
    write_u32(&mut c, temp_global);
    c.extend_from_slice(&[0x21, 0x01, 0x20, 0x01, 0x20, 0x00, 0x6A, 0x21, 0x02]);
    // if new_end >= ptr && new_end <= temp_limit { global.set temp_global = new_end; return ptr }
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x4F, 0x04, 0x40]); // i32.ge_u, if void
    c.extend_from_slice(&[0x20, 0x02, 0x41]);
    write_i32(&mut c, temp_limit as i32);
    c.extend_from_slice(&[0x4D, 0x04, 0x40]); // i32.le_u
    c.extend_from_slice(&[0x20, 0x02, 0x24]);
    write_u32(&mut c, temp_global);
    c.extend_from_slice(&[0x20, 0x01, 0x0F, 0x0B]);
    c.push(0x0B); // end if new_end >= ptr
    c.push(0x0B); // end if mode

    // Arena principal con memory.grow
    c.push(0x23);
    write_u32(&mut c, heap_global);
    c.extend_from_slice(&[0x21, 0x01, 0x20, 0x01, 0x20, 0x00, 0x6A, 0x21, 0x02]);
    emit_grow(&mut c, trap);
    c.extend_from_slice(&[0x20, 0x02, 0x24]);
    write_u32(&mut c, heap_global);
    c.extend_from_slice(&[0x20, 0x01, 0x0B]);
    c
}

/// Emite `__rt_list_pop_4` o `__rt_list_pop_8`.
pub fn body_list_pop(elem_bytes: u32, fn_alloc: u32, none_ptr: u32) -> Vec<u8> {
    // param 0: list; locals: 1=new_len, 2=data, 3=ptr
    let mut c = Vec::new();
    write_u32(&mut c, 1);
    write_u32(&mut c, 3);
    c.push(0x7F);
    // len = load(list)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x00, 0x21, 0x01]);
    // if len == 0 return none_ptr
    c.extend_from_slice(&[0x20, 0x01, 0x45, 0x04, 0x40, 0x41]);
    write_i32(&mut c, none_ptr as i32);
    c.extend_from_slice(&[0x0F, 0x0B]);
    // new_len = len - 1; store(list, new_len)
    c.extend_from_slice(&[0x20, 0x01, 0x41, 0x01, 0x6B, 0x21, 0x01]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x01, 0x36, 0x02, 0x00]);
    // data = load(list + 8)
    c.extend_from_slice(&[0x20, 0x00, 0x28, 0x02, 0x08, 0x21, 0x02]);
    // ptr = alloc(16); store(ptr, 1)
    c.extend_from_slice(&[0x41, 0x10, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x03]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x01, 0x36, 0x02, 0x00]);
    // store(ptr + 8, load(data + new_len * elem_bytes))
    c.extend_from_slice(&[0x20, 0x03]);
    c.extend_from_slice(&[0x20, 0x02, 0x20, 0x01, 0x41]);
    write_i32(&mut c, elem_bytes as i32);
    c.extend_from_slice(&[0x6C, 0x6A]);
    if elem_bytes == 8 {
        c.extend_from_slice(&[0x29, 0x03, 0x00, 0x37, 0x03, 0x08]);
    } else {
        c.extend_from_slice(&[0x28, 0x02, 0x00, 0x36, 0x02, 0x08]);
    }
    c.extend_from_slice(&[0x20, 0x03, 0x0B]);
    c
}

/// Emite `__rt_float_to_str(x: f64) -> i32` (hasta 4 decimales, sin ceros finales sobrantes;
/// desde 2^63, en notación `1.5e+20`; `NaN` e `Infinity` como en JavaScript).
pub fn body_float_to_str(fn_alloc: u32) -> Vec<u8> {
    // param 0: x (f64)
    // locals: 1..6 i32: 1=neg, 2=wlen, 3=flen, 4=total, 5=ptr, 6=idx
    // locals: 7..10 i64: 7=scaled, 8=whole, 9=frac, 10=tmp
    // locals: 11..12 i32: 11=exp (0 si no hay exponente), 12=elen (bytes de "e+NN")
    let mut c = Vec::new();
    write_u32(&mut c, 3);
    write_u32(&mut c, 6);
    c.push(0x7F);
    write_u32(&mut c, 4);
    c.push(0x7E);
    write_u32(&mut c, 2);
    c.push(0x7F);

    // if x != x { ptr = alloc(8); store(ptr, 3); store(ptr+4, "NaN\0"); return ptr }
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x00, 0x62, 0x04, 0x40, 0x41, 0x08, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x22, 0x05, 0x41, 0x03, 0x36, 0x02, 0x00, 0x20, 0x05, 0x41]);
    write_i32(&mut c, i32::from_le_bytes(*b"NaN\0"));
    c.extend_from_slice(&[0x36, 0x02, 0x04, 0x20, 0x05, 0x0F, 0x0B]);

    // if x < 0.0 { neg = 1; x = -x }
    c.extend_from_slice(&[0x20, 0x00]);
    c.push(0x44);
    write_f64(&mut c, 0.0);
    c.extend_from_slice(&[0x63, 0x04, 0x40, 0x41, 0x01, 0x21, 0x01, 0x20, 0x00, 0x9A, 0x21, 0x00, 0x0B]);

    // if x == inf { ptr = alloc(13); store(ptr, 8 + neg); store8(ptr+4, '-');
    //               store64(ptr+4+neg, "Infinity"); return ptr }
    c.extend_from_slice(&[0x20, 0x00, 0x44]);
    write_f64(&mut c, f64::INFINITY);
    c.extend_from_slice(&[0x61, 0x04, 0x40, 0x41, 0x0D, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x22, 0x05, 0x41, 0x08, 0x20, 0x01, 0x6A, 0x36, 0x02, 0x00]);
    c.extend_from_slice(&[0x20, 0x05, 0x41, 0x2D, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x01, 0x6A, 0x42]);
    write_i64(&mut c, i64::from_le_bytes(*b"Infinity"));
    c.extend_from_slice(&[0x37, 0x00, 0x04, 0x20, 0x05, 0x0F, 0x0B]);

    // Desde 2^63 no cabe en i64: if x >= 2^63 { while x >= 9.99995 { x /= 10; exp += 1 } }
    c.extend_from_slice(&[0x20, 0x00, 0x44]);
    write_f64(&mut c, 9_223_372_036_854_775_808.0);
    c.extend_from_slice(&[0x66, 0x04, 0x40, 0x03, 0x40, 0x20, 0x00, 0x44]);
    write_f64(&mut c, 9.99995);
    c.extend_from_slice(&[0x66, 0x04, 0x40, 0x20, 0x00, 0x44]);
    write_f64(&mut c, 10.0);
    c.extend_from_slice(&[0xA3, 0x21, 0x00, 0x20, 0x0B, 0x41, 0x01, 0x6A, 0x21, 0x0B, 0x0C, 0x01, 0x0B, 0x0B]);
    // elen = if exp < 100 { 4 } else { 5 }
    c.extend_from_slice(&[0x41, 0x04, 0x41, 0x05, 0x20, 0x0B, 0x41]);
    write_i32(&mut c, 100);
    c.extend_from_slice(&[0x48, 0x1B, 0x21, 0x0C, 0x0B]);

    // Desde 9e14, x * 10000 no cabe en i64: se separan antes entero y decimales.
    c.extend_from_slice(&[0x20, 0x00, 0x44]);
    write_f64(&mut c, 9e14);
    c.extend_from_slice(&[0x66, 0x04, 0x40]);
    // whole = trunc(x); frac = trunc((x - whole) * 10000 + 0.5); scaled = 1 (no es cero)
    c.extend_from_slice(&[0x20, 0x00, 0xB0, 0x21, 0x08]);
    c.extend_from_slice(&[0x20, 0x00, 0x20, 0x08, 0xB9, 0xA1, 0x44]);
    write_f64(&mut c, 10000.0);
    c.extend_from_slice(&[0xA2, 0x44]);
    write_f64(&mut c, 0.5);
    c.extend_from_slice(&[0xA0, 0xB0, 0x21, 0x09, 0x42, 0x01, 0x21, 0x07, 0x05]);

    // scaled = i64.trunc_f64_s(x * 10000.0 + 0.5)
    c.extend_from_slice(&[0x20, 0x00, 0x44]);
    write_f64(&mut c, 10000.0);
    c.extend_from_slice(&[0xA2, 0x44]);
    write_f64(&mut c, 0.5);
    c.extend_from_slice(&[0xA0, 0xB0, 0x21, 0x07]);

    // whole = scaled / 10000; frac = scaled % 10000
    c.extend_from_slice(&[0x20, 0x07, 0x42]);
    write_i64(&mut c, 10000);
    c.extend_from_slice(&[0x7F, 0x21, 0x08]);
    c.extend_from_slice(&[0x20, 0x07, 0x42]);
    write_i64(&mut c, 10000);
    c.extend_from_slice(&[0x81, 0x21, 0x09, 0x0B]);

    // if scaled == 0 { neg = 0 }
    c.extend_from_slice(&[0x20, 0x07, 0x50, 0x04, 0x40, 0x41, 0x00, 0x21, 0x01, 0x0B]);

    // flen = if frac == 0 { 0 } else { 4 }
    c.extend_from_slice(&[0x20, 0x09, 0x50, 0x04, 0x7F, 0x41, 0x00, 0x05, 0x41, 0x04, 0x0B, 0x21, 0x03]);
    // while flen > 0 && (frac % 10) == 0 { frac /= 10; flen -= 1 }
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x00, 0x4C, 0x0D, 0x01]); // flen <= 0 -> break
    c.extend_from_slice(&[0x20, 0x09, 0x42, 0x0A, 0x81, 0x50, 0x45, 0x0D, 0x01]); // frac%10 != 0 -> break
    c.extend_from_slice(&[0x20, 0x09, 0x42, 0x0A, 0x7F, 0x21, 0x09, 0x20, 0x03, 0x41, 0x01, 0x6B, 0x21, 0x03, 0x0C, 0x00, 0x0B, 0x0B]);

    // wlen: if whole == 0 { 1 } else { count digits }
    c.extend_from_slice(&[0x20, 0x08, 0x50, 0x04, 0x40, 0x41, 0x01, 0x21, 0x02, 0x05]);
    c.extend_from_slice(&[0x20, 0x08, 0x21, 0x0A, 0x41, 0x00, 0x21, 0x02]);
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x0A, 0x50, 0x0D, 0x01]);
    c.extend_from_slice(&[0x20, 0x0A, 0x42, 0x0A, 0x7F, 0x21, 0x0A, 0x20, 0x02, 0x41, 0x01, 0x6A, 0x21, 0x02, 0x0C, 0x00, 0x0B, 0x0B]);
    c.push(0x0B);

    // total = neg + wlen + (if flen > 0 { 1 + flen } else { 0 })
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x02, 0x6A]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x00, 0x4A, 0x04, 0x7F, 0x41, 0x01, 0x20, 0x03, 0x6A, 0x05, 0x41, 0x00, 0x0B, 0x6A, 0x21, 0x04]);

    // ptr = alloc(4 + total + elen); store(ptr, total + elen)
    c.extend_from_slice(&[0x41, 0x04, 0x20, 0x04, 0x6A, 0x20, 0x0C, 0x6A, 0x10]);
    write_u32(&mut c, fn_alloc);
    c.extend_from_slice(&[0x21, 0x05, 0x20, 0x05, 0x20, 0x04, 0x20, 0x0C, 0x6A, 0x36, 0x02, 0x00]);

    // if neg != 0 { store8(ptr+4, '-') }
    c.extend_from_slice(&[0x20, 0x01, 0x04, 0x40, 0x20, 0x05, 0x41, 0x2D, 0x3A, 0x00, 0x04, 0x0B]);

    // escribir dígitos enteros hacia atrás desde neg + wlen - 1
    c.extend_from_slice(&[0x20, 0x01, 0x20, 0x02, 0x6A, 0x41, 0x01, 0x6B, 0x21, 0x06]);
    c.extend_from_slice(&[0x20, 0x08, 0x21, 0x0A]);
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x06, 0x20, 0x01, 0x48, 0x0D, 0x01]); // idx < neg -> break
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x06, 0x6A]);
    c.extend_from_slice(&[0x20, 0x0A, 0x42, 0x0A, 0x81, 0xA7, 0x41, 0x30, 0x6A, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x0A, 0x42, 0x0A, 0x7F, 0x21, 0x0A, 0x20, 0x06, 0x41, 0x01, 0x6B, 0x21, 0x06, 0x0C, 0x00, 0x0B, 0x0B]);

    // si flen > 0: '.' en neg+wlen y dígitos fraccionales desde total-1 hacia atrás
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x00, 0x4A, 0x04, 0x40]);
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x01, 0x20, 0x02, 0x6A, 0x6A, 0x41, 0x2E, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x04, 0x41, 0x01, 0x6B, 0x21, 0x06]); // idx = total - 1
    c.extend_from_slice(&[0x02, 0x40, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x03, 0x41, 0x00, 0x4C, 0x0D, 0x01]); // flen <= 0 -> break
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x06, 0x6A]);
    c.extend_from_slice(&[0x20, 0x09, 0x42, 0x0A, 0x81, 0xA7, 0x41, 0x30, 0x6A, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x09, 0x42, 0x0A, 0x7F, 0x21, 0x09, 0x20, 0x06, 0x41, 0x01, 0x6B, 0x21, 0x06, 0x20, 0x03, 0x41, 0x01, 0x6B, 0x21, 0x03, 0x0C, 0x00, 0x0B, 0x0B]);
    c.push(0x0B);

    // if elen != 0: "e+" en total y las cifras del exponente desde el final hacia atrás
    c.extend_from_slice(&[0x20, 0x0C, 0x04, 0x40, 0x20, 0x05, 0x20, 0x04, 0x6A, 0x41]);
    write_i32(&mut c, i32::from(u16::from_le_bytes(*b"e+")));
    c.extend_from_slice(&[0x3B, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x04, 0x20, 0x0C, 0x6A, 0x41, 0x01, 0x6B, 0x21, 0x06, 0x03, 0x40]);
    c.extend_from_slice(&[0x20, 0x05, 0x20, 0x06, 0x6A]);
    c.extend_from_slice(&[0x20, 0x0B, 0x41, 0x0A, 0x6F, 0x41, 0x30, 0x6A, 0x3A, 0x00, 0x04]);
    c.extend_from_slice(&[0x20, 0x06, 0x41, 0x01, 0x6B, 0x21, 0x06]);
    c.extend_from_slice(&[0x20, 0x0B, 0x41, 0x0A, 0x6D, 0x22, 0x0B, 0x0D, 0x00, 0x0B, 0x0B]);

    c.extend_from_slice(&[0x20, 0x05, 0x0B]);
    c
}
