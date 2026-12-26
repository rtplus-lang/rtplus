use crate::codegen::tail::TailCalls;
use std::collections::HashMap;

use crate::ast::{BinaryOp, UnaryOp};
use crate::codegen::gc_linear::{self, GcLayout};
use crate::codegen::leb128::*;
use crate::codegen::runtime_wasm::{
    body_alloc, body_alloc_dual, body_alloc_str, body_char_to_str, body_cmd_flush,
    emit_int_eq, body_float_to_str, body_int_to_str, body_invoke, body_list_pop, body_list_push,
    body_str_concat, body_str_eq, body_str_index_of, body_str_slice,
    body_str_starts_with, body_str_to_int, body_str_trim, checked_arith, checked_cast, checked_div, GcFuncs,
    RuntimeLayout, RuntimeNeeds,
};
use crate::codegen::shrink;
use crate::codegen::sourcemap::SourceMapEntry;
use crate::codegen::stops::{self, Reason, Sites};
use crate::codegen::text_ops::{body_list_remove, body_memcpy, Features};
use crate::sema::{
    ConstValue, ExportKind, Intrinsic, TypedBlock, TypedExpr, TypedExprKind, TypedFunc,
    TypedMatchCheck, TypedModule, TypedStmt, Type,
};

/// Valor de `msg_ptr` con el que el puente sabe que el programa llegó a su tope de memoria.
pub const OOM_MSG: i32 = -2;
/// Tope de memoria si `rt.toml` no dice otro, en MB.
pub const DEFAULT_MAX_MEMORY: u32 = 512;
/// Valor de `msg_ptr` con el que el puente sabe que un entero se ha desbordado.
pub(crate) const OVERFLOW_MSG: Reason = Reason::Code(-1);

/// Otros avisos, con su explicación en `stops::REASONS`.
pub(crate) const INDEX_MSG: Reason = Reason::Code(stops::INDEX);
/// No detiene nada: guarda el índice y la lista (en `line` y `col`) para el aviso siguiente.
const NOTE_MSG: i32 = -4;
pub(crate) const DIV_ZERO_MSG: Reason = Reason::Code(-5);
pub(crate) const OVERFLOW64_MSG: Reason = Reason::Code(-6);
pub(crate) const FLOAT_INT_MSG: Reason = Reason::Code(-7);
pub(crate) const FLOAT_I64_MSG: Reason = Reason::Code(-8);

/// Tercer dato de `__rt_trap`: la columna en los 16 bits bajos y el archivo en los altos.
pub fn trap_place(span: crate::span::Span) -> i32 {
    let file = if span.line == 0 { 0 } else { span.file_id.min(0xFFFF) };
    (span.col.min(0xFFFF) | (file << 16)) as i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Wasm,
    WasmGc,
}

/// Lo que la línea de comandos cambia de `rt.toml`; `None` lo deja igual.
#[derive(Debug, Clone, Copy, Default)]
pub struct WasmFlags {
    pub target: Option<Target>,
    pub bulk_memory: Option<bool>,
    pub simd: Option<bool>,
    pub tail_calls: Option<bool>,
    pub strict: Option<bool>,
}

impl WasmFlags {
    pub fn apply(self, mut options: CompileOptions) -> CompileOptions {
        options.target = self.target.unwrap_or(options.target);
        options.features.bulk_memory = self.bulk_memory.unwrap_or(options.features.bulk_memory);
        options.features.simd = self.simd.unwrap_or(options.features.simd);
        options.tail_calls = self.tail_calls.unwrap_or(options.tail_calls);
        options.strict = self.strict.unwrap_or(options.strict);
        options
    }
}

#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub release: bool,
    pub dce: bool,
    pub source_map: bool,
    pub source_map_url: Option<String>,
    pub target: Target,
    /// `return_call` en posición de cola (desactivable con `--no-tail-calls`).
    pub tail_calls: bool,
    /// Instrucciones opcionales del código auxiliar (`--simd`, `--no-bulk-memory`).
    pub features: Features,
    /// Tope de memoria en MB, de 16 a 4095. Solo en `wasm`.
    pub max_memory: u32,
    /// Permite `dom_set_html` y `cmd_set_html`.
    pub allow_html: bool,
    /// Permite `mem_load_*` y `mem_store_*`.
    pub allow_memory: bool,
    /// Los avisos son errores (`[check] strict`).
    pub strict: bool,
    /// Perfil de optimización (`[build] optimize`).
    pub optimize: crate::opt::OptLevel,
    /// Nombres de `[js]` en `rt.toml`: módulos escritos en JavaScript.
    pub js_modules: Vec<String>,
    /// Genera interfaz `.wit` (`--wit`).
    pub wit: bool,
    /// Genera binario Component Model (`.component.wasm`, `--component`).
    pub component: bool,
    /// Emite la sección estándar WebAssembly `producers` (`--no-producer` para omitirla).
    pub producer: bool,
    /// Renombra identificadores privados del puente `.mjs` en `--release` (`--obfuscate`).
    pub obfuscate: bool,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            release: false,
            dce: true,
            source_map: false,
            source_map_url: None,
            target: Target::WasmGc,
            tail_calls: true,
            features: Features::default(),
            max_memory: DEFAULT_MAX_MEMORY,
            allow_html: false,
            allow_memory: false,
            strict: false,
            optimize: crate::opt::OptLevel::Standard,
            js_modules: Vec::new(),
            wit: false,
            component: false,
            producer: true,
            obfuscate: false,
        }
    }
}

/// Variables de una función, con sus parámetros, que admiten los navegadores.
pub const MAX_LOCALS: usize = 50_000;

/// Llamadas de una función, para saber en qué línea estaba el programa al detenerse.
#[derive(Debug, Clone)]
pub struct FuncCalls {
    /// Posición en `TypedModule.funcs`.
    pub func: usize,
    /// Número de la función en el `.wasm`.
    pub index: u32,
    /// Desde dónde, contando desde el principio del `.wasm`, valen cada archivo y línea.
    pub places: Vec<(u32, u32, u32)>,
}

/// Lo que da el generador, además del `.wasm`.
#[derive(Debug, Default)]
pub struct WasmOutput {
    pub bytes: Vec<u8>,
    pub source_map: Vec<SourceMapEntry>,
    pub calls: Vec<FuncCalls>,
    /// Funciones que pasan de `MAX_LOCALS`, con sus variables: el `.wasm` no se podría cargar.
    pub too_many_locals: Vec<(usize, usize)>,
    /// Comprobaciones numeradas, en la versión para publicar.
    pub sites: Sites,
    /// Qué función es cada una del `.wasm`, si `shrink` las cambió: su posición en
    /// `TypedModule.funcs` o, detrás de esas, la de una función auxiliar.
    pub kept: Option<Vec<usize>>,
}

pub fn emit(module: &TypedModule) -> Vec<u8> {
    emit_with_options(module, &CompileOptions::default()).bytes
}

pub fn emit_with_options(
    module: &TypedModule,
    options: &CompileOptions,
) -> WasmOutput {
    let mut needs = RuntimeNeeds::analyze(module);
    if options.wit || options.component {
        needs.arena = true;
        needs.memcpy = true;
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"\0asm");
    out.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]);

    // 1. Preparar imports extra (trap y dom_flush si no existen)
    let mut extra_imports: Vec<(&str, &str, Vec<Type>, Type)> = Vec::new();
    let mut layout = RuntimeLayout::default();

    let mut next_import_idx = module.imports.len() as u32;
    if needs.trap {
        layout.trap_import_idx = Some(next_import_idx);
        extra_imports.push((
            "rt",
            "__rt_trap",
            vec![Type::I32, Type::I32, Type::I32],
            Type::Void,
        ));
        next_import_idx += 1;
    }
    if needs.cmd_buf {
        if let Some(existing) = module
            .imports
            .iter()
            .position(|i| i.module == "rt" && i.field == "dom_flush")
        {
            layout.dom_flush_import_idx = Some(existing as u32);
        } else {
            layout.dom_flush_import_idx = Some(next_import_idx);
            extra_imports.push(("rt", "dom_flush", vec![Type::I32, Type::I32], Type::Void));
            next_import_idx += 1;
        }
    }

    let import_shift = extra_imports.len() as u32;
    let total_imports = next_import_idx;
    let user_func_base = total_imports;

    // Globales internos (después de los globales de usuario)
    let temp_base = module.string_pool.end_offset();
    let temp_limit = temp_base + 65536;
    let main_heap_start = if needs.dual_arena {
        temp_limit
    } else {
        temp_base
    };
    layout.temp_base = temp_base;
    layout.main_heap_start = main_heap_start;
    let min_pages = main_heap_start.div_ceil(65536).max(if needs.dual_arena { 2 } else { 1 });
    let max_pages = (options.max_memory.min(4095) * 16).max(min_pages);

    let mut next_global = module.globals.len() as u32;
    if needs.arena {
        layout.heap_ptr_global = Some(next_global);
        next_global += 1;
    }
    if needs.dual_arena {
        layout.temp_ptr_global = Some(next_global);
        next_global += 1;
        layout.arena_mode_global = Some(next_global);
        next_global += 1;
    }
    if needs.cmd_buf {
        layout.cmd_len_global = Some(next_global);
        next_global += 1;
    }
    let gc_global_base = next_global;

    // Asignar índices de funciones runtime (después de las funciones de usuario)
    let mut next_func_idx = user_func_base + module.funcs.len() as u32;
    if needs.arena {
        layout.fn_alloc = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_alloc".to_string()));
        next_func_idx += 1;
    }
    if needs.memcpy {
        layout.fn_memcpy = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_memcpy".to_string()));
        next_func_idx += 1;
    }
    if needs.str_concat {
        layout.fn_str_concat = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_concat".to_string()));
        next_func_idx += 1;
    }
    if needs.str_eq {
        layout.fn_str_eq = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_eq".to_string()));
        next_func_idx += 1;
    }
    if needs.str_slice {
        layout.fn_str_slice = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_slice".to_string()));
        next_func_idx += 1;
    }
    if needs.str_index_of {
        layout.fn_str_index_of = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_index_of".to_string()));
        next_func_idx += 1;
    }
    if needs.str_starts_with {
        layout.fn_str_starts_with = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_starts_with".to_string()));
        next_func_idx += 1;
    }
    if needs.str_trim {
        layout.fn_str_trim = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_trim".to_string()));
        next_func_idx += 1;
    }
    if needs.str_to_int {
        layout.fn_str_to_int = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_str_to_int".to_string()));
        next_func_idx += 1;
    }
    if needs.char_to_str {
        layout.fn_char_to_str = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_char_to_str".to_string()));
        next_func_idx += 1;
    }
    if needs.float_to_str {
        layout.fn_float_to_str = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_float_to_str".to_string()));
        next_func_idx += 1;
    }
    if needs.list_pop_4 {
        layout.fn_list_pop_4 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_pop_4".to_string()));
        next_func_idx += 1;
    }
    if needs.list_pop_8 {
        layout.fn_list_pop_8 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_pop_8".to_string()));
        next_func_idx += 1;
    }
    if needs.list_remove_4 {
        layout.fn_list_remove_4 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_remove_4".to_string()));
        next_func_idx += 1;
    }
    if needs.list_remove_8 {
        layout.fn_list_remove_8 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_remove_8".to_string()));
        next_func_idx += 1;
    }
    if needs.int_to_str {
        layout.fn_int_to_str = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_int_to_str".to_string()));
        next_func_idx += 1;
    }
    if needs.list_push_4 {
        layout.fn_list_push_4 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_push_4".to_string()));
        next_func_idx += 1;
    }
    if needs.list_push_8 {
        layout.fn_list_push_8 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_list_push_8".to_string()));
        next_func_idx += 1;
    }
    if needs.cmd_buf {
        layout.fn_cmd_flush = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_cmd_flush".to_string()));
        next_func_idx += 1;
    }
    if needs.invoke_void {
        layout.fn_invoke_void = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_invoke_void".to_string()));
        next_func_idx += 1;
    }
    if needs.invoke_i32 {
        layout.fn_invoke_i32 = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_invoke_i32".to_string()));
        next_func_idx += 1;
    }
    if needs.invoke_str {
        layout.fn_invoke_str = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_invoke_str".to_string()));
        next_func_idx += 1;
    }
    if needs.alloc_str_export {
        layout.fn_alloc_str = Some(next_func_idx);
        layout
            .helper_names
            .push((next_func_idx, "__rt_alloc_str".to_string()));
        next_func_idx += 1;
    }
    if needs.gc {
        layout.gc = Some(GcFuncs {
            layout: GcLayout {
                top: layout.heap_ptr_global.unwrap(),
                base: gc_global_base,
                start: main_heap_start as i32,
                max: max_pages * 65536,
                trap: layout.trap_import_idx,
                bulk_memory: options.features.bulk_memory,
            },
            ensure: next_func_idx,
            due: next_func_idx + 1,
            begin: next_func_idx + 2,
            mark: next_func_idx + 3,
            end: next_func_idx + 4,
        });
        for name in ["mem_ensure", "gc_due", "gc_begin", "gc_mark", "gc_end"] {
            layout
                .helper_names
                .push((next_func_idx, format!("__rt_{}", name)));
            next_func_idx += 1;
        }
    }

    // Tabla de firmas deduplicadas
    let mut type_table: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut type_map: HashMap<(Vec<u8>, Vec<u8>), u32> = HashMap::new();

    let mut intern_sig = |params: &[Type], ret: &Type| -> u32 {
        let p: Vec<u8> = params.iter().filter_map(|t| val_type(t)).collect();
        let r: Vec<u8> = val_type(ret).into_iter().collect();
        let key = (p.clone(), r.clone());
        if let Some(&idx) = type_map.get(&key) {
            return idx;
        }
        let idx = type_table.len() as u32;
        type_table.push((p, r));
        type_map.insert(key, idx);
        idx
    };

    let mut import_type_indices: Vec<u32> = module
        .imports
        .iter()
        .map(|imp| intern_sig(&imp.params, &imp.ret))
        .collect();
    for (_, _, ps, rt) in &extra_imports {
        import_type_indices.push(intern_sig(ps, rt));
    }

    let mut func_type_indices: Vec<u32> = module
        .funcs
        .iter()
        .map(|f| intern_sig(&f.params, &f.ret))
        .collect();

    // Firmas de helpers runtime
    let mut runtime_bodies: Vec<Vec<u8>> = Vec::new();
    if needs.arena {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        if needs.dual_arena {
            runtime_bodies.push(body_alloc_dual(
                layout.heap_ptr_global.unwrap(),
                layout.temp_ptr_global.unwrap(),
                layout.arena_mode_global.unwrap(),
                temp_limit,
                layout.trap_import_idx,
            ));
        } else if let Some(gc) = layout.gc {
            runtime_bodies.push(gc_linear::body_alloc(gc.layout, gc.ensure));
        } else {
            runtime_bodies.push(body_alloc(layout.heap_ptr_global.unwrap(), layout.trap_import_idx));
        }
    }
    if needs.memcpy {
        func_type_indices.push(intern_sig(
            &[Type::I32, Type::I32, Type::I32],
            &Type::Void,
        ));
        runtime_bodies.push(body_memcpy(options.features));
    }
    if needs.str_concat {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::I32));
        runtime_bodies.push(body_str_concat(
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
            layout.trap_import_idx,
        ));
    }
    if needs.str_eq {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::I32));
        runtime_bodies.push(body_str_eq(options.features.simd));
    }
    if needs.str_slice {
        func_type_indices.push(intern_sig(
            &[Type::I32, Type::I32, Type::I32],
            &Type::I32,
        ));
        runtime_bodies.push(body_str_slice(
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
        ));
    }
    if needs.str_index_of {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::I32));
        runtime_bodies.push(body_str_index_of(options.features.simd));
    }
    if needs.str_starts_with {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::I32));
        runtime_bodies.push(body_str_starts_with(options.features.simd));
    }
    if needs.str_trim {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        runtime_bodies.push(body_str_trim(layout.fn_str_slice.unwrap()));
    }
    if needs.str_to_int {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        let none_ptr = module.string_pool.none_ptr.unwrap_or(1024);
        runtime_bodies.push(body_str_to_int(layout.fn_alloc.unwrap(), none_ptr));
    }
    if needs.char_to_str {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        runtime_bodies.push(body_char_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.float_to_str {
        func_type_indices.push(intern_sig(&[Type::F64], &Type::I32));
        runtime_bodies.push(body_float_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.list_pop_4 {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        let none_ptr = module.string_pool.none_ptr.unwrap_or(1024);
        runtime_bodies.push(body_list_pop(4, layout.fn_alloc.unwrap(), none_ptr));
    }
    if needs.list_pop_8 {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        let none_ptr = module.string_pool.none_ptr.unwrap_or(1024);
        runtime_bodies.push(body_list_pop(8, layout.fn_alloc.unwrap(), none_ptr));
    }
    if needs.list_remove_4 {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::Void));
        runtime_bodies.push(body_list_remove(4, options.features));
    }
    if needs.list_remove_8 {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::Void));
        runtime_bodies.push(body_list_remove(8, options.features));
    }
    if needs.int_to_str {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        runtime_bodies.push(body_int_to_str(layout.fn_alloc.unwrap()));
    }
    if needs.list_push_4 {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::Void));
        runtime_bodies.push(body_list_push(
            4,
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
            layout.trap_import_idx,
        ));
    }
    if needs.list_push_8 {
        func_type_indices.push(intern_sig(&[Type::I32, Type::I64], &Type::Void));
        runtime_bodies.push(body_list_push(
            8,
            layout.fn_alloc.unwrap(),
            layout.fn_memcpy.unwrap(),
            layout.trap_import_idx,
        ));
    }
    if needs.cmd_buf {
        func_type_indices.push(intern_sig(&[], &Type::Void));
        runtime_bodies.push(body_cmd_flush(
            layout.cmd_len_global.unwrap(),
            layout.dom_flush_import_idx.unwrap(),
        ));
    }
    if needs.invoke_void {
        let closure_sig = intern_sig(&[Type::I32], &Type::Void);
        func_type_indices.push(closure_sig);
        runtime_bodies.push(body_invoke(false, closure_sig));
    }
    if needs.invoke_i32 {
        let closure_sig = intern_sig(&[Type::I32, Type::I32], &Type::Void);
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::Void));
        runtime_bodies.push(body_invoke(true, closure_sig));
    }
    if needs.invoke_str {
        let closure_sig = intern_sig(&[Type::I32, Type::I32], &Type::Void);
        func_type_indices.push(intern_sig(&[Type::I32, Type::I32], &Type::Void));
        runtime_bodies.push(body_invoke(true, closure_sig));
    }
    if needs.alloc_str_export {
        func_type_indices.push(intern_sig(&[Type::I32], &Type::I32));
        runtime_bodies.push(body_alloc_str(layout.fn_alloc.unwrap()));
    }
    if let Some(gc) = layout.gc {
        let roots: Vec<u32> = module
            .globals
            .iter()
            .enumerate()
            .filter(|(_, g)| g.ty.is_heap())
            .map(|(i, _)| i as u32)
            .collect();
        let static_base = module.string_pool.base_offset as i32;
        let nothing = intern_sig(&[], &Type::Void);
        let takes_ptr = intern_sig(&[Type::I32], &Type::Void);
        for (sig, body) in [
            (takes_ptr, gc_linear::body_ensure(gc.layout)),
            (intern_sig(&[], &Type::I32), gc_linear::body_due(gc.layout)),
            (
                nothing,
                gc_linear::body_begin(gc.layout, gc.ensure, gc.mark, &roots, static_base),
            ),
            (takes_ptr, gc_linear::body_mark(gc.layout)),
            (nothing, gc_linear::body_end(gc.layout, gc.mark)),
        ] {
            func_type_indices.push(sig);
            runtime_bodies.push(body);
        }
    }

    // Registrar firmas de CallIndirect antes de emitir la Type Section
    let mut indirect_sig_map: HashMap<(Vec<u8>, Vec<u8>), u32> = HashMap::new();
    for f in &module.funcs {
        collect_indirect_sigs(
            &f.body,
            &mut type_table,
            &mut type_map,
            &mut indirect_sig_map,
        );
    }

    // Los cuerpos se generan antes de escribir nada: `shrink` puede cambiar qué funciones hay.
    let orig_imp_count = module.imports.len() as u32;
    let mut sites = Sites::default();
    let mut bodies: Vec<(u32, Vec<u8>)> = Vec::new();
    // Por función, los lugares del mapa de código y los de sus llamadas.
    let mut marks = Vec::new();
    let mut too_many_locals = Vec::new();
    let std_files: Vec<bool> = module.files.iter().map(|f| f.starts_with("std/")).collect();
    for (i, (f, &ty)) in module.funcs.iter().zip(&func_type_indices).enumerate() {
        let (mut entries, mut places) = (Vec::new(), Vec::new());
        let (body, locals) = emit_func_body(
            f,
            orig_imp_count,
            import_shift,
            &layout,
            &indirect_sig_map,
            options,
            &module.message_ptrs,
            &mut sites,
            &std_files,
            &mut entries,
            &mut places,
        );
        if locals > MAX_LOCALS {
            too_many_locals.push((i, locals));
        }
        bodies.push((ty, body));
        marks.push((entries, places));
    }
    for (body, &ty) in runtime_bodies.into_iter().zip(&func_type_indices[module.funcs.len()..]) {
        bodies.push((ty, body));
        marks.push((Vec::new(), Vec::new()));
    }
    let mut extra_exports: Vec<(String, u32)> = Vec::new();
    for (name, idx) in [
        ("__rt_invoke_void", layout.fn_invoke_void),
        ("__rt_invoke_i32", layout.fn_invoke_i32),
        ("__rt_invoke_str", layout.fn_invoke_str),
        ("__rt_alloc_str", layout.fn_alloc_str),
        ("__rt_gc_due", layout.gc.map(|gc| gc.due)),
        ("__rt_gc_begin", layout.gc.map(|gc| gc.begin)),
        ("__rt_gc_mark", layout.gc.map(|gc| gc.mark)),
        ("__rt_gc_end", layout.gc.map(|gc| gc.end)),
    ] {
        extra_exports.extend(idx.map(|i| (name.to_string(), i)));
    }
    if (options.wit || options.component)
        && let (Some(fn_alloc), Some(fn_memcpy)) = (layout.fn_alloc, layout.fn_memcpy)
    {
        let realloc_idx = total_imports + bodies.len() as u32;
        let realloc_sig = add_sig(
            &mut type_table,
            &mut type_map,
            &[Type::I32, Type::I32, Type::I32, Type::I32],
            &Type::I32,
        );
        bodies.push((realloc_sig, body_cabi_realloc(fn_alloc, fn_memcpy)));
        marks.push((Vec::new(), Vec::new()));
        extra_exports.push(("cabi_realloc".to_string(), realloc_idx));

        for exp in &module.exports {
            let ExportKind::Func(idx) = exp.kind else {
                continue;
            };
            let Some(fidx) = idx.checked_sub(orig_imp_count) else {
                continue;
            };
            let Some(f) = module.funcs.get(fidx as usize) else {
                continue;
            };
            let uses_str = f.params.iter().any(|p| *p == Type::Str) || f.ret == Type::Str;
            let all_wit_basic = f
                .params
                .iter()
                .all(|p| matches!(p, Type::I32 | Type::I64 | Type::F32 | Type::F64 | Type::Bool | Type::Str))
                && matches!(
                    f.ret,
                    Type::I32 | Type::I64 | Type::F32 | Type::F64 | Type::Bool | Type::Str | Type::Void
                );
            if uses_str && all_wit_basic {
                let mut cabi_params = Vec::new();
                for p in &f.params {
                    if *p == Type::Str {
                        cabi_params.push(Type::I32);
                        cabi_params.push(Type::I32);
                    } else {
                        cabi_params.push(p.clone());
                    }
                }
                let cabi_ret = if f.ret == Type::Str {
                    Type::I32
                } else {
                    f.ret.clone()
                };
                let wrap_sig = add_sig(&mut type_table, &mut type_map, &cabi_params, &cabi_ret);
                let orig_wasm_idx = remap_func_idx(idx, orig_imp_count, import_shift);
                let wrap_body = body_wit_wrapper(
                    &f.params,
                    &f.ret,
                    orig_wasm_idx,
                    fn_alloc,
                    fn_memcpy,
                );
                let wrap_idx = total_imports + bodies.len() as u32;
                bodies.push((wrap_sig, wrap_body));
                marks.push((Vec::new(), Vec::new()));
                extra_exports.push((
                    format!("__wit_{}", crate::codegen::wit::to_kebab(&exp.alias)),
                    wrap_idx,
                ));
            }
        }
    }
    let mut kept = None;
    let mut final_index = None;
    if options.release && options.dce {
        let exported = module.exports.iter().filter_map(|e| match e.kind {
            ExportKind::Func(idx) => Some(idx),
            ExportKind::Global(_) => None,
        });
        let roots: Vec<u32> = exported
            .chain(module.fn_table.iter().copied())
            .map(|idx| remap_func_idx(idx, orig_imp_count, import_shift))
            .chain(extra_exports.iter().map(|(_, idx)| *idx))
            .collect();
        let small = shrink::shrink(&type_table, &bodies, total_imports, &roots);
        debug_assert!(small.is_some(), "shrink.rs no conoce una instrucción de este programa");
        if let Some(small) = small {
            let mark = |(was, moved): &(usize, Vec<(u32, u32)>)| {
                let (entries, places) = std::mem::take(&mut marks[*was]);
                (moved_places(entries, moved, |e| &mut e.wasm_offset), moved_places(places, moved, |p| &mut p.0))
            };
            marks = small.moved.iter().map(mark).collect();
            kept = Some(small.moved.iter().map(|(was, _)| *was).collect());
            bodies = small.funcs;
            final_index = Some(small.index);
        }
    }
    let final_idx = |idx: u32| final_index.as_ref().map_or(idx, |m| m[&idx]);

    // 1. Type Section
    if !type_table.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, type_table.len() as u32);
        for (p, r) in &type_table {
            sec.push(0x60);
            write_u32(&mut sec, p.len() as u32);
            sec.extend_from_slice(p);
            write_u32(&mut sec, r.len() as u32);
            sec.extend_from_slice(r);
        }
        write_section(&mut out, 1, &sec);
    }

    // 2. Import Section
    if total_imports > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, total_imports);
        for (i, imp) in module.imports.iter().enumerate() {
            write_name(&mut sec, &imp.module);
            write_name(&mut sec, &imp.field);
            sec.push(0x00);
            write_u32(&mut sec, import_type_indices[i]);
        }
        for (j, (m, f, _, _)) in extra_imports.iter().enumerate() {
            write_name(&mut sec, m);
            write_name(&mut sec, f);
            sec.push(0x00);
            write_u32(&mut sec, import_type_indices[module.imports.len() + j]);
        }
        write_section(&mut out, 2, &sec);
    }

    // 3. Function Section
    if !bodies.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, bodies.len() as u32);
        for (tidx, _) in &bodies {
            write_u32(&mut sec, *tidx);
        }
        write_section(&mut out, 3, &sec);
    }

    // 4. Table Section (funcref)
    if !module.fn_table.is_empty() || needs.invoke_void || needs.invoke_i32 || needs.invoke_str {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x70); // funcref
        sec.push(0x01); // min & max
        write_u32(&mut sec, module.fn_table.len() as u32);
        write_u32(&mut sec, module.fn_table.len() as u32);
        write_section(&mut out, 4, &sec);
    }

    // 5. Memory Section
    {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1);
        sec.push(0x01); // mínimo y máximo
        write_u32(&mut sec, min_pages);
        write_u32(&mut sec, max_pages);
        write_section(&mut out, 5, &sec);
    }

    // 6. Global Section
    let extra_globals = u32::from(needs.arena)
        + if needs.dual_arena { 2 } else { 0 }
        + u32::from(needs.cmd_buf)
        + if needs.gc { gc_linear::GLOBAL_COUNT } else { 0 };
    if !module.globals.is_empty() || extra_globals > 0 {
        let mut sec = Vec::new();
        write_u32(&mut sec, module.globals.len() as u32 + extra_globals);
        for g in &module.globals {
            let vt = val_type(&g.ty).unwrap_or(0x7F);
            sec.push(vt);
            sec.push(if g.mutable { 0x01 } else { 0x00 });
            match g.init {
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
            }
            sec.push(0x0B);
        }
        if needs.arena {
            sec.push(0x7F); // i32
            sec.push(0x01); // mut
            sec.push(0x41);
            write_i32(&mut sec, main_heap_start as i32);
            sec.push(0x0B);
        }
        if needs.dual_arena {
            sec.push(0x7F); // temp_ptr_global
            sec.push(0x01);
            sec.push(0x41);
            write_i32(&mut sec, temp_base as i32);
            sec.push(0x0B);

            sec.push(0x7F); // arena_mode_global (0 = main, 1 = temp)
            sec.push(0x01);
            sec.push(0x41);
            write_i32(&mut sec, 0);
            sec.push(0x0B);
        }
        if needs.cmd_buf {
            sec.push(0x7F); // i32
            sec.push(0x01); // mut
            sec.push(0x41);
            write_i32(&mut sec, 0);
            sec.push(0x0B);
        }
        if let Some(gc) = layout.gc {
            for v in gc.layout.global_inits() {
                sec.extend_from_slice(&[0x7F, 0x01, 0x41]);
                write_i32(&mut sec, v);
                sec.push(0x0B);
            }
        }
        write_section(&mut out, 6, &sec);
    }

    // 7. Export Section
    {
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
                    write_u32(&mut sec, final_idx(remap_func_idx(idx, orig_imp_count, import_shift)));
                }
                ExportKind::Global(idx) => {
                    sec.push(0x03);
                    write_u32(&mut sec, idx);
                }
            }
        }
        for (name, idx) in &extra_exports {
            write_name(&mut sec, name);
            sec.push(0x00);
            write_u32(&mut sec, final_idx(*idx));
        }
        write_section(&mut out, 7, &sec);
    }

    // 9. Element Section (funcref)
    if !module.fn_table.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, 1); // 1 segmento activo
        sec.push(0x00); // table 0 active
        sec.push(0x41);
        write_i32(&mut sec, 0);
        sec.push(0x0B);
        write_u32(&mut sec, module.fn_table.len() as u32);
        for &fidx in &module.fn_table {
            write_u32(&mut sec, final_idx(remap_func_idx(fidx, orig_imp_count, import_shift)));
        }
        write_section(&mut out, 9, &sec);
    }

    // 10. Code Section
    let mut sm_entries = Vec::new();
    let mut calls = Vec::new();
    if !bodies.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, bodies.len() as u32);

        // El tamaño de la sección va delante de ella y ocupa más o menos bytes según cuál sea.
        let size = |body: &Vec<u8>| u32_leb_len(body.len() as u32) + body.len();
        let sec_len = sec.len() + bodies.iter().map(|(_, body)| size(body)).sum::<usize>();
        let code_sec_start = out.len() + 1 + u32_leb_len(sec_len as u32);

        for (i, ((_, body), (entries, mut places))) in bodies.iter().zip(marks).enumerate() {
            let vec_len_bytes = u32_leb_len(body.len() as u32);
            let body_start_in_wasm = code_sec_start + sec.len() + vec_len_bytes;
            for mut e in entries {
                e.wasm_offset += body_start_in_wasm as u32;
                sm_entries.push(e);
            }
            let func = kept.as_ref().map_or(i, |k: &Vec<usize>| k[i]);
            if func < module.funcs.len() {
                for p in &mut places {
                    p.0 += body_start_in_wasm as u32;
                }
                calls.push(FuncCalls { func, index: total_imports + i as u32, places });
            }
            write_vec_bytes(&mut sec, body);
        }
        write_section(&mut out, 10, &sec);
    }

    // 11. Data Section (StringPool)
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

    // 0. Custom Section "name" (en modo debug)
    if !options.release {
        emit_name_section(&mut out, module, &extra_imports, &layout);
    }

    // 0. Custom Section "sourceMappingURL"
    // En `--release` el mapa no se publica, así que el programa no lo nombra.
    if options.source_map && !options.release {
        if let Some(url) = &options.source_map_url {
            let mut payload = Vec::new();
            write_name(&mut payload, "sourceMappingURL");
            write_name(&mut payload, url);
            write_section(&mut out, 0, &payload);
        }
    }
    if options.producer {
        emit_producers_section(&mut out);
    }

    WasmOutput { bytes: out, source_map: sm_entries, calls, too_many_locals, sites, kept }
}

/// Lugares del código fuente en un cuerpo que `shrink` cambió: `at` es su posición. Lo que quitó
/// pasa a la instrucción siguiente.
fn moved_places<T>(mut marks: Vec<T>, moved: &[(u32, u32)], at: impl Fn(&mut T) -> &mut u32) -> Vec<T> {
    marks.retain_mut(|m| {
        let at = at(m);
        let next = moved.partition_point(|(was, _)| was < at);
        moved.get(next).map(|(_, now)| *at = *now).is_some()
    });
    marks
}

fn emit_name_section(
    out: &mut Vec<u8>,
    module: &TypedModule,
    extra_imports: &[(&str, &str, Vec<Type>, Type)],
    layout: &RuntimeLayout,
) {
    let mut payload = Vec::new();
    write_name(&mut payload, "name");

    // Subsección 0: module name
    let mut sub0 = Vec::new();
    write_name(&mut sub0, &module.name);
    payload.push(0);
    write_vec_bytes(&mut payload, &sub0);

    // Subsección 1: function names
    let total_funcs = module.imports.len()
        + extra_imports.len()
        + module.funcs.len()
        + layout.helper_names.len();
    let mut sub1 = Vec::new();
    write_u32(&mut sub1, total_funcs as u32);
    let mut idx = 0u32;
    for imp in &module.imports {
        write_u32(&mut sub1, idx);
        write_name(&mut sub1, &imp.local_name);
        idx += 1;
    }
    for (_, f, _, _) in extra_imports {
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

    // Subsección 2: local names
    let user_base = (module.imports.len() + extra_imports.len()) as u32;
    let mut sub2 = Vec::new();
    write_u32(&mut sub2, module.funcs.len() as u32);
    for (i, f) in module.funcs.iter().enumerate() {
        write_u32(&mut sub2, user_base + i as u32);
        let total_l = f.param_names.len() + f.local_names.len();
        write_u32(&mut sub2, total_l as u32);
        for (lidx, pname) in f.param_names.iter().enumerate() {
            write_u32(&mut sub2, lidx as u32);
            write_name(&mut sub2, pname);
        }
        for (lidx, lname) in f.local_names.iter().enumerate() {
            write_u32(&mut sub2, (f.param_names.len() + lidx) as u32);
            write_name(&mut sub2, lname);
        }
    }
    payload.push(2);
    write_vec_bytes(&mut payload, &sub2);

    write_section(out, 0, &payload);
}

fn u32_leb_len(mut v: u32) -> usize {
    let mut len = 1;
    while v >= 0x80 {
        v >>= 7;
        len += 1;
    }
    len
}

fn remap_func_idx(idx: u32, orig_imp_count: u32, import_shift: u32) -> u32 {
    if idx < orig_imp_count {
        idx
    } else {
        idx + import_shift
    }
}

fn collect_indirect_sigs(
    block: &TypedBlock,
    type_table: &mut Vec<(Vec<u8>, Vec<u8>)>,
    type_map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
    indirect_sig_map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
) {
    for s in &block.stmts {
        match s {
            TypedStmt::LocalSet { value, .. } | TypedStmt::GlobalSet { value, .. } => {
                collect_expr_indirect_sigs(value, type_table, type_map, indirect_sig_map);
            }
            TypedStmt::While { cond, body, .. } => {
                collect_expr_indirect_sigs(cond, type_table, type_map, indirect_sig_map);
                collect_indirect_sigs(body, type_table, type_map, indirect_sig_map);
            }
            TypedStmt::Return(Some(e), _) | TypedStmt::Expr(e) => {
                collect_expr_indirect_sigs(e, type_table, type_map, indirect_sig_map);
            }
            TypedStmt::Break(_) | TypedStmt::Continue(_) | TypedStmt::Return(None, _) => {}
        }
    }
    if let Some(t) = &block.tail {
        collect_expr_indirect_sigs(t, type_table, type_map, indirect_sig_map);
    }
}

fn collect_expr_indirect_sigs(
    expr: &TypedExpr,
    type_table: &mut Vec<(Vec<u8>, Vec<u8>)>,
    type_map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
    indirect_sig_map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
) {
    match &expr.kind {
        TypedExprKind::CallIndirect {
            callee,
            args,
            param_tys,
            ret_ty,
        } => {
            let mut p = vec![0x7F]; // env_ptr: i32
            p.extend(param_tys.iter().filter_map(val_type));
            let r: Vec<u8> = val_type(ret_ty).into_iter().collect();
            let key = (p.clone(), r.clone());
            let tidx = if let Some(&idx) = type_map.get(&key) {
                idx
            } else {
                let idx = type_table.len() as u32;
                type_table.push((p, r));
                type_map.insert(key.clone(), idx);
                idx
            };
            indirect_sig_map.insert(key, tidx);
            collect_expr_indirect_sigs(callee, type_table, type_map, indirect_sig_map);
            for a in args {
                collect_expr_indirect_sigs(a, type_table, type_map, indirect_sig_map);
            }
        }
        TypedExprKind::Unary { expr: e, .. }
        | TypedExprKind::Cast { expr: e, .. }
        | TypedExprKind::FieldGet { target: e, .. } => {
            collect_expr_indirect_sigs(e, type_table, type_map, indirect_sig_map);
        }
        TypedExprKind::Binary { lhs, rhs, .. }
        | TypedExprKind::StrConcat { lhs, rhs }
        | TypedExprKind::StrEq { lhs, rhs, .. }
        | TypedExprKind::ListGet {
            target: lhs,
            index: rhs,
            ..
        } => {
            collect_expr_indirect_sigs(lhs, type_table, type_map, indirect_sig_map);
            collect_expr_indirect_sigs(rhs, type_table, type_map, indirect_sig_map);
        }
        TypedExprKind::Call { args, .. }
        | TypedExprKind::IntrinsicCall { args, .. }
        | TypedExprKind::ListNew { elems: args, .. } => {
            for a in args {
                collect_expr_indirect_sigs(a, type_table, type_map, indirect_sig_map);
            }
        }
        TypedExprKind::StructNew { fields, .. }
        | TypedExprKind::TagNew { fields, .. }
        | TypedExprKind::ClosureNew {
            captures: fields, ..
        } => {
            for (_, _, e) in fields {
                collect_expr_indirect_sigs(e, type_table, type_map, indirect_sig_map);
            }
        }
        TypedExprKind::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_indirect_sigs(scrutinee, type_table, type_map, indirect_sig_map);
            for arm in arms {
                collect_expr_indirect_sigs(&arm.body, type_table, type_map, indirect_sig_map);
            }
        }
        TypedExprKind::Assert { cond, .. } => {
            collect_expr_indirect_sigs(cond, type_table, type_map, indirect_sig_map);
        }
        TypedExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_expr_indirect_sigs(cond, type_table, type_map, indirect_sig_map);
            collect_indirect_sigs(then_branch, type_table, type_map, indirect_sig_map);
            if let Some(eb) = else_branch {
                collect_expr_indirect_sigs(eb, type_table, type_map, indirect_sig_map);
            }
        }
        TypedExprKind::Block(b) => {
            collect_indirect_sigs(b, type_table, type_map, indirect_sig_map);
        }
        _ => {}
    }
}

fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    write_vec_bytes(out, payload);
}

pub(crate) fn val_type(ty: &Type) -> Option<u8> {
    match ty {
        Type::I64 => Some(0x7E),
        Type::F32 => Some(0x7D),
        Type::F64 => Some(0x7C),
        Type::Void | Type::Never => None,
        _ => Some(0x7F), // I32, Bool, Str, Struct, Enum, List, Option, Result, Fn
    }
}

fn block_type(ty: &Type) -> u8 {
    val_type(ty).unwrap_or(0x40)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ControlFrame {
    WhileBreak,
    WhileLoop,
    If,
    Block,
}

fn emit_func_body(
    f: &TypedFunc,
    orig_imp_count: u32,
    import_shift: u32,
    layout: &RuntimeLayout,
    indirect_sig_map: &HashMap<(Vec<u8>, Vec<u8>), u32>,
    options: &CompileOptions,
    messages: &[u32],
    sites: &mut Sites,
    std_files: &[bool],
    sm_entries: &mut Vec<SourceMapEntry>,
    places: &mut Vec<(u32, u32, u32)>,
) -> (Vec<u8>, usize) {
    let mut body_instructions = Vec::new();
    let mut extra_locals: Vec<Type> = Vec::new();
    let base_local_idx = (f.params.len() + f.locals.len()) as u32;

    let mut ctx = FuncEmitter {
        code: &mut body_instructions,
        control_stack: Vec::new(),
        orig_imp_count,
        import_shift,
        layout,
        indirect_sig_map,
        base_local_idx,
        extra_locals: &mut extra_locals,
        sm_entries,
        tails: TailCalls::analyze(f, options.tail_calls),
        coded: options.release,
        messages,
        sites,
        places,
        std_files,
        own: None,
    };
    ctx.own = Some(f.span).filter(|s| ctx.is_own(*s));
    ctx.emit_block(&f.body);
    if f.ret == Type::Void && f.body.ty != Type::Void && f.body.ty != Type::Never {
        ctx.code.push(0x1A); // drop valor tail descartado en función void
    }
    ctx.code.push(0x0B);

    let mut all_locals = f.locals.clone();
    all_locals.extend(extra_locals);

    let mut local_groups: Vec<(u32, u8)> = Vec::new();
    for ty in &all_locals {
        // Una local `never` también ocupa su índice; si no, se desplazan las demás.
        let vt = val_type(ty).unwrap_or(0x7F);
        if let Some(last) = local_groups.last_mut() {
            if last.1 == vt {
                last.0 += 1;
                continue;
            }
        }
        local_groups.push((1, vt));
    }

    let mut header = Vec::new();
    write_u32(&mut header, local_groups.len() as u32);
    for (count, vt) in local_groups {
        write_u32(&mut header, count);
        header.push(vt);
    }
    let header_len = header.len() as u32;
    for e in sm_entries.iter_mut() {
        e.wasm_offset += header_len;
    }
    for p in places.iter_mut() {
        p.0 += header_len;
    }

    header.extend_from_slice(&body_instructions);
    (header, f.params.len() + all_locals.len())
}

struct FuncEmitter<'a> {
    code: &'a mut Vec<u8>,
    control_stack: Vec<ControlFrame>,
    orig_imp_count: u32,
    import_shift: u32,
    layout: &'a RuntimeLayout,
    indirect_sig_map: &'a HashMap<(Vec<u8>, Vec<u8>), u32>,
    base_local_idx: u32,
    extra_locals: &'a mut Vec<Type>,
    sm_entries: &'a mut Vec<SourceMapEntry>,
    /// Lugar de cada llamada (`mark_call`).
    places: &'a mut Vec<(u32, u32, u32)>,
    std_files: &'a [bool],
    /// Último sitio escrito por la persona. `None` en las funciones de `std`.
    own: Option<crate::span::Span>,
    tails: TailCalls,
    /// Avisa con un número de `sites` en lugar del motivo y el lugar.
    coded: bool,
    messages: &'a [u32],
    sites: &'a mut Sites,
}

impl<'a> FuncEmitter<'a> {
    fn alloc_scratch(&mut self, ty: Type) -> u32 {
        let idx = self.base_local_idx + self.extra_locals.len() as u32;
        self.extra_locals.push(ty);
        idx
    }

    /// ¿Está en un archivo del programa, y no en `std` ni en código que añade el compilador?
    fn is_own(&self, span: crate::span::Span) -> bool {
        span.line > 0 && span.end > 0 && self.std_files.get(span.file_id as usize) != Some(&true)
    }

    /// Anota la línea de la instrucción que sigue, una llamada que puede no volver. El código de
    /// `std` insertado en una función del programa cuenta como la línea que lo usó.
    fn mark_call(&mut self, span: crate::span::Span) {
        let Some(own) = self.own else { return };
        let at = if self.is_own(span) { span } else { own };
        if self.places.last().is_none_or(|p| (p.1, p.2) != (at.file_id, at.line)) {
            self.places.push((self.code.len() as u32, at.file_id, at.line));
        }
    }

    fn record_span(&mut self, span: crate::span::Span) {
        if self.own.is_some() && self.is_own(span) {
            self.own = Some(span);
        }
        if span.line > 0 {
            self.sm_entries.push(SourceMapEntry {
                wasm_offset: self.code.len() as u32,
                file_id: span.file_id,
                line: span.line,
                col: span.col,
            });
        }
    }

    fn break_depth(&self) -> u32 {
        for (depth, frame) in self.control_stack.iter().rev().enumerate() {
            if *frame == ControlFrame::WhileBreak {
                return depth as u32;
            }
        }
        0
    }

    fn continue_depth(&self) -> u32 {
        for (depth, frame) in self.control_stack.iter().rev().enumerate() {
            if *frame == ControlFrame::WhileLoop {
                return depth as u32;
            }
        }
        0
    }

    fn emit_block(&mut self, block: &TypedBlock) {
        for stmt in &block.stmts {
            self.emit_stmt(stmt);
        }
        if let Some(tail) = &block.tail {
            self.emit_expr(tail);
        }
    }

    fn emit_stmt(&mut self, stmt: &TypedStmt) {
        match stmt {
            TypedStmt::LocalSet { idx, value, span } => {
                self.record_span(*span);
                self.emit_expr(value);
                self.code.push(0x21);
                write_u32(self.code, *idx);
            }
            TypedStmt::GlobalSet { idx, value, span } => {
                self.record_span(*span);
                self.emit_expr(value);
                self.code.push(0x24);
                write_u32(self.code, *idx);
            }
            TypedStmt::While { cond, body, span } => {
                self.record_span(*span);
                self.code.push(0x02);
                self.code.push(0x40);
                self.control_stack.push(ControlFrame::WhileBreak);

                self.code.push(0x03);
                self.code.push(0x40);
                self.control_stack.push(ControlFrame::WhileLoop);

                self.emit_expr(cond);
                self.code.push(0x45); // i32.eqz
                self.code.push(0x0D); // br_if 1
                write_u32(self.code, 1);

                self.emit_block(body);
                if body.ty != Type::Void && body.ty != Type::Never {
                    self.code.push(0x1A);
                }

                self.code.push(0x0C);
                write_u32(self.code, 0);

                self.code.push(0x0B);
                self.control_stack.pop();
                self.code.push(0x0B);
                self.control_stack.pop();
            }
            TypedStmt::Break(span) => {
                self.record_span(*span);
                let depth = self.break_depth();
                self.code.push(0x0C);
                write_u32(self.code, depth);
            }
            TypedStmt::Continue(span) => {
                self.record_span(*span);
                let depth = self.continue_depth();
                self.code.push(0x0C);
                write_u32(self.code, depth);
            }
            TypedStmt::Return(opt, span) => {
                self.record_span(*span);
                if let Some(expr) = opt {
                    self.emit_expr(expr);
                }
                self.code.push(0x0F);
            }
            TypedStmt::Expr(expr) => {
                self.emit_expr(expr);
                if expr.ty != Type::Void && expr.ty != Type::Never {
                    self.code.push(0x1A);
                }
            }
        }
    }

    fn emit_store_at(&mut self, base_local: u32, offset: u32, ty: &Type, val: &TypedExpr) {
        self.code.push(0x20);
        write_u32(self.code, base_local);
        self.emit_expr(val);
        match ty {
            Type::I64 => {
                self.code.push(0x37); // i64.store
                write_u32(self.code, 3);
                write_u32(self.code, offset);
            }
            Type::F32 => {
                self.code.push(0x38); // f32.store
                write_u32(self.code, 2);
                write_u32(self.code, offset);
            }
            Type::F64 => {
                self.code.push(0x39); // f64.store
                write_u32(self.code, 3);
                write_u32(self.code, offset);
            }
            _ => {
                self.code.push(0x36); // i32.store
                write_u32(self.code, 2);
                write_u32(self.code, offset);
            }
        }
    }

    fn emit_load_at(&mut self, offset: u32, ty: &Type) {
        match ty {
            Type::I64 => {
                self.code.push(0x29); // i64.load
                write_u32(self.code, 3);
                write_u32(self.code, offset);
            }
            Type::F32 => {
                self.code.push(0x2A); // f32.load
                write_u32(self.code, 2);
                write_u32(self.code, offset);
            }
            Type::F64 => {
                self.code.push(0x2B); // f64.load
                write_u32(self.code, 3);
                write_u32(self.code, offset);
            }
            _ => {
                self.code.push(0x28); // i32.load
                write_u32(self.code, 2);
                write_u32(self.code, offset);
            }
        }
    }

    fn emit_trap(&mut self, why: Reason, span: crate::span::Span) {
        if let Some(trap_idx) = self.layout.trap_import_idx {
            let args = if self.coded {
                // Solo el aviso de índice necesita que el puente sepa cuál es: añade el índice.
                let kind = if why == INDEX_MSG { stops::INDEX } else { 0 };
                [kind, self.sites.number(why, span), 0]
            } else {
                let msg = match why {
                    Reason::Code(code) => code,
                    Reason::Text(at) => self.messages[at as usize] as i32,
                };
                [msg, span.line as i32, trap_place(span)]
            };
            for arg in args {
                self.code.push(0x41);
                write_i32(self.code, arg);
            }
            self.code.push(0x10);
            write_u32(self.code, trap_idx);
        }
        self.code.push(0x00); // unreachable
    }

    /// `idx >= len` (sin signo, así que también atrapa índices negativos) -> trap.
    fn emit_bounds_check(&mut self, list_loc: u32, idx_loc: u32, span: crate::span::Span) {
        self.code.push(0x20);
        write_u32(self.code, idx_loc);
        self.code.push(0x20);
        write_u32(self.code, list_loc);
        self.code.push(0x28);
        write_u32(self.code, 2);
        write_u32(self.code, 0);
        self.code.push(0x4F); // i32.ge_u
        self.code.extend_from_slice(&[0x04, 0x40]);
        self.control_stack.push(ControlFrame::If);
        if let Some(trap_idx) = self.layout.trap_import_idx {
            self.code.push(0x41);
            write_i32(self.code, NOTE_MSG);
            self.local_op(0x20, idx_loc);
            self.local_op(0x20, list_loc);
            self.code.push(0x10);
            write_u32(self.code, trap_idx);
        }
        self.emit_trap(INDEX_MSG, span);
        self.code.push(0x0B);
        self.control_stack.pop();
    }

    /// Consume la condición de la pila y se detiene si es cierta.
    fn emit_trap_if(&mut self, why: Reason, span: crate::span::Span) {
        self.code.push(0x04);
        self.code.push(0x40);
        self.control_stack.push(ControlFrame::If);
        self.emit_trap(why, span);
        self.code.push(0x0B);
        self.control_stack.pop();
    }

    fn local_op(&mut self, op: u8, idx: u32) {
        self.code.push(op);
        write_u32(self.code, idx);
    }

    /// Consume un `i64` y deja el `i32` que vale lo mismo, o se detiene si no cabe.
    fn emit_narrow(&mut self, span: crate::span::Span) {
        let wide = self.alloc_scratch(Type::I64);
        self.local_op(0x22, wide);
        self.local_op(0x20, wide);
        // i32.wrap_i64, i64.extend_i32_s, i64.ne
        self.code.extend_from_slice(&[0xA7, 0xAC, 0x52]);
        self.emit_trap_if(OVERFLOW_MSG, span);
        self.local_op(0x20, wide);
        self.code.push(0xA7);
    }

    /// Operando de una cuenta de `int`, que se hace en 64 bits.
    fn emit_widened(&mut self, e: &TypedExpr) {
        if let TypedExprKind::I32Const(v) = e.kind {
            self.code.push(0x42);
            write_i64(self.code, i64::from(v));
        } else {
            self.emit_expr(e);
            self.code.push(0xAC);
        }
    }

    /// `+`, `-` y `*` de enteros, que se detienen si el resultado no cabe. Sin `lhs` es `0 - rhs`.
    fn emit_checked_arith(&mut self, op: BinaryOp, ty: &Type, lhs: Option<&TypedExpr>, rhs: &TypedExpr, span: crate::span::Span) {
        if *ty == Type::I32 {
            match lhs {
                Some(l) => self.emit_widened(l),
                None => self.code.extend_from_slice(&[0x42, 0x00]),
            }
            self.emit_widened(rhs);
            self.emit_binary_opcode(op, &Type::I64);
            self.emit_narrow(span);
            return;
        }
        let (a, b, r) = (
            self.alloc_scratch(Type::I64),
            self.alloc_scratch(Type::I64),
            self.alloc_scratch(Type::I64),
        );
        match lhs {
            Some(l) => self.emit_expr(l),
            None => self.code.extend_from_slice(&[0x42, 0x00]),
        }
        self.local_op(0x21, a);
        self.emit_expr(rhs);
        self.local_op(0x21, b);
        self.local_op(0x20, a);
        self.local_op(0x20, b);
        self.emit_binary_opcode(op, ty);
        self.local_op(0x21, r);
        if op == BinaryOp::Mul {
            // `a == 0` no desborda; `-1 * min` se mira aparte porque `min / -1` se detiene.
            self.local_op(0x20, a);
            self.code.extend_from_slice(&[0x50, 0x04, 0x7F, 0x41, 0x00, 0x05]);
            self.local_op(0x20, a);
            self.code.extend_from_slice(&[0x42, 0x7F, 0x51, 0x04, 0x7F]);
            self.local_op(0x20, b);
            self.code.push(0x42);
            write_i64(self.code, i64::MIN);
            self.code.extend_from_slice(&[0x51, 0x05]);
            self.local_op(0x20, r);
            self.local_op(0x20, a);
            self.code.push(0x7F); // i64.div_s
            self.local_op(0x20, b);
            self.code.extend_from_slice(&[0x52, 0x0B, 0x0B]);
        } else {
            // Desborda si el signo del resultado no es posible con los de `a` y `b`:
            // `(a ^ r) & (b ^ r) < 0` al sumar y `(a ^ r) & (a ^ b) < 0` al restar.
            self.local_op(0x20, a);
            self.local_op(0x20, r);
            self.code.push(0x85); // i64.xor
            self.local_op(0x20, if op == BinaryOp::Add { r } else { a });
            self.local_op(0x20, b);
            self.code.extend_from_slice(&[0x85, 0x83, 0x42, 0x00, 0x53]);
        }
        self.emit_trap_if(OVERFLOW64_MSG, span);
        self.local_op(0x20, r);
    }

    /// `/` y `%` de enteros con su explicación. Sin puente no hay a quién dársela y basta con
    /// que WebAssembly se detenga por sí solo.
    fn emit_checked_div(&mut self, op: BinaryOp, ty: &Type, lhs: &TypedExpr, rhs: &TypedExpr, span: crate::span::Span) {
        let wide = *ty == Type::I64;
        let (a, b) = (self.alloc_scratch(ty.clone()), self.alloc_scratch(ty.clone()));
        self.emit_expr(lhs);
        self.local_op(0x21, a);
        self.emit_expr(rhs);
        self.local_op(0x22, b);
        self.code.push(if wide { 0x50 } else { 0x45 }); // eqz
        self.emit_trap_if(DIV_ZERO_MSG, span);
        if op == BinaryOp::Div {
            // El menor entero entre -1 no cabe.
            self.local_op(0x20, a);
            emit_int_eq(self.code, if wide { i64::MIN } else { i64::from(i32::MIN) }, ty);
            self.local_op(0x20, b);
            emit_int_eq(self.code, -1, ty);
            self.code.push(0x71); // i32.and
            self.emit_trap_if(if wide { OVERFLOW64_MSG } else { OVERFLOW_MSG }, span);
        }
        self.local_op(0x20, a);
        self.local_op(0x20, b);
        self.emit_binary_opcode(op, ty);
    }

    /// Consume un decimal y se detiene si, sin su parte fraccionaria, no cabe en `to`. Lo deja en la pila.
    fn emit_float_range(&mut self, from: &Type, to: &Type, span: crate::span::Span) {
        let x = self.alloc_scratch(from.clone());
        self.local_op(0x21, x);
        // `lo < x` (o `<=` si `lo` ya es el menor entero) y `x < hi`. Con `NaN` ninguna se cumple.
        let (lo, hi, closed) = match (from, to) {
            (Type::F64, Type::I32) => (-2147483649.0, 2147483648.0, false),
            (_, Type::I32) => (-2147483648.0, 2147483648.0, true),
            _ => (-9223372036854775808.0, 9223372036854775808.0, true),
        };
        let double = *from == Type::F64;
        for (limit, op) in [(lo, if closed { 4 } else { 2 }), (hi, 1)] {
            self.local_op(0x20, x);
            if double {
                self.code.push(0x44);
                write_f64(self.code, limit);
            } else {
                self.code.push(0x43);
                write_f32(self.code, limit as f32);
            }
            // lt = 1, gt = 2, ge = 4 a partir de `eq`
            self.code.push(match (double, op) {
                (true, 1) => 0x63,
                (true, 2) => 0x64,
                (true, _) => 0x66,
                (false, 1) => 0x5D,
                (false, 2) => 0x5E,
                (false, _) => 0x60,
            });
        }
        self.code.extend_from_slice(&[0x71, 0x45]); // and, eqz
        self.emit_trap_if(if *to == Type::I64 { FLOAT_I64_MSG } else { FLOAT_INT_MSG }, span);
        self.local_op(0x20, x);
    }

    fn emit_expr(&mut self, expr: &TypedExpr) {
        self.emit_expr_inner(expr);
        // Un bloque, `if` o `match` que nunca termina no deja valor en la pila.
        // `unreachable` la vuelve polimórfica y el código que sigue valida.
        if expr.ty == Type::Never && !matches!(expr.kind, TypedExprKind::Panic { .. }) {
            self.code.push(0x00);
        }
    }

    fn emit_expr_inner(&mut self, expr: &TypedExpr) {
        self.record_span(expr.span);
        match &expr.kind {
            TypedExprKind::I32Const(v) => {
                self.code.push(0x41);
                write_i32(self.code, *v);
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
            TypedExprKind::Unary { op, expr: inner } => match op {
                UnaryOp::Not => {
                    self.emit_expr(inner);
                    self.code.push(0x45);
                }
                UnaryOp::Neg => match inner.ty {
                    Type::I32 | Type::I64 => self.emit_checked_arith(BinaryOp::Sub, &inner.ty, None, inner, expr.span),
                    Type::F32 => {
                        self.emit_expr(inner);
                        self.code.push(0x8C);
                    }
                    Type::F64 => {
                        self.emit_expr(inner);
                        self.code.push(0x9A);
                    }
                    _ => self.emit_expr(inner),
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
                    self.code.push(0x04);
                    self.code.push(0x7F);
                    self.control_stack.push(ControlFrame::If);
                    self.emit_expr(rhs);
                    self.code.push(0x05);
                    self.code.push(0x41);
                    write_i32(self.code, 0);
                    self.code.push(0x0B);
                    self.control_stack.pop();
                    return;
                }
                if *op == BinaryOp::Or {
                    self.emit_expr(lhs);
                    self.code.push(0x04);
                    self.code.push(0x7F);
                    self.control_stack.push(ControlFrame::If);
                    self.code.push(0x41);
                    write_i32(self.code, 1);
                    self.code.push(0x05);
                    self.emit_expr(rhs);
                    self.code.push(0x0B);
                    self.control_stack.pop();
                    return;
                }
                if checked_arith(*op, operand_ty) {
                    self.emit_checked_arith(*op, operand_ty, Some(lhs), rhs, expr.span);
                    return;
                }
                if self.layout.trap_import_idx.is_some() && checked_div(*op, operand_ty, rhs) {
                    self.emit_checked_div(*op, operand_ty, lhs, rhs, expr.span);
                    return;
                }
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.emit_binary_opcode(*op, operand_ty);
            }
            TypedExprKind::StrConcat { lhs, rhs } => {
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_concat.unwrap());
            }
            TypedExprKind::StrEq { lhs, rhs, negate } => {
                self.emit_expr(lhs);
                self.emit_expr(rhs);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_eq.unwrap());
                if *negate {
                    self.code.push(0x45); // i32.eqz
                }
            }
            TypedExprKind::Cast {
                expr: inner,
                from,
                to,
            } => {
                self.emit_expr(inner);
                if (from, to) == (&Type::I64, &Type::I32) {
                    self.emit_narrow(expr.span);
                } else {
                    if self.layout.trap_import_idx.is_some() && checked_cast(from, to) {
                        self.emit_float_range(from, to, expr.span);
                    }
                    self.emit_cast_opcode(from, to);
                }
            }
            TypedExprKind::Call { func_idx, args } => {
                for a in args {
                    self.emit_expr(a);
                }
                let mapped = remap_func_idx(*func_idx, self.orig_imp_count, self.import_shift);
                // Una llamada de cola a JavaScript no ahorra nada, y quita de la pila la función
                // cuya línea se busca al avisar.
                let tail = self.tails.contains(expr) && *func_idx >= self.orig_imp_count;
                self.mark_call(expr.span);
                self.code.push(if tail { 0x12 } else { 0x10 }); // return_call : call
                write_u32(self.code, mapped);
            }
            TypedExprKind::CallIndirect {
                callee,
                args,
                param_tys,
                ret_ty,
            } => {
                let c_local = self.alloc_scratch(Type::I32);
                self.emit_expr(callee);
                self.code.push(0x22); // local.tee
                write_u32(self.code, c_local);
                // Primer argumento para función lifted: env_ptr (c_local)
                for a in args {
                    self.emit_expr(a);
                }
                // Cargar table_idx = i32.load(c_local)
                self.code.push(0x20);
                write_u32(self.code, c_local);
                self.code.push(0x28);
                write_u32(self.code, 2);
                write_u32(self.code, 0);

                let mut p = vec![0x7F];
                p.extend(param_tys.iter().filter_map(val_type));
                let r: Vec<u8> = val_type(ret_ty).into_iter().collect();
                let tidx = *self.indirect_sig_map.get(&(p, r)).unwrap();
                let tail = self.tails.contains(expr);
                self.mark_call(expr.span);
                self.code.push(if tail { 0x13 } else { 0x11 }); // return_call_indirect : call_indirect
                write_u32(self.code, tidx);
                self.code.push(0x00);
            }
            TypedExprKind::IntrinsicCall { intrinsic, args } => {
                self.emit_intrinsic(*intrinsic, args, expr.span);
            }
            TypedExprKind::StructNew { size, fields, .. } => {
                let ptr_loc = self.alloc_scratch(Type::I32);
                self.code.push(0x41);
                write_i32(self.code, *size as i32);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x21);
                write_u32(self.code, ptr_loc);
                for (offset, fty, fexpr) in fields {
                    self.emit_store_at(ptr_loc, *offset, fty, fexpr);
                }
                self.code.push(0x20);
                write_u32(self.code, ptr_loc);
            }
            TypedExprKind::FieldGet { target, offset, .. } => {
                self.emit_expr(target);
                self.emit_load_at(*offset, &expr.ty);
            }
            TypedExprKind::TagNew { tag, size, fields } => {
                let ptr_loc = self.alloc_scratch(Type::I32);
                self.code.push(0x41);
                write_i32(self.code, *size as i32);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x21);
                write_u32(self.code, ptr_loc);
                // Guardar tag en offset 0
                self.code.push(0x20);
                write_u32(self.code, ptr_loc);
                self.code.push(0x41);
                write_i32(self.code, *tag as i32);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
                for (offset, fty, fexpr) in fields {
                    self.emit_store_at(ptr_loc, *offset, fty, fexpr);
                }
                self.code.push(0x20);
                write_u32(self.code, ptr_loc);
            }
            TypedExprKind::ListNew { elem_ty, elems } => {
                let hdr_loc = self.alloc_scratch(Type::I32);
                let data_loc = self.alloc_scratch(Type::I32);
                let elem_bytes = if elem_ty.is_64bit() { 8u32 } else { 4u32 };
                let cap = (elems.len() as u32).max(4);
                // hdr = alloc(12)
                self.code.push(0x41);
                write_i32(self.code, 12);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x21);
                write_u32(self.code, hdr_loc);
                // data = alloc(cap * elem_bytes)
                self.code.push(0x41);
                write_i32(self.code, (cap * elem_bytes) as i32);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x21);
                write_u32(self.code, data_loc);
                // hdr[0] = len, hdr[4] = cap, hdr[8] = data
                self.code.push(0x20);
                write_u32(self.code, hdr_loc);
                self.code.push(0x41);
                write_i32(self.code, elems.len() as i32);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
                self.code.push(0x20);
                write_u32(self.code, hdr_loc);
                self.code.push(0x41);
                write_i32(self.code, cap as i32);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 4);
                self.code.push(0x20);
                write_u32(self.code, hdr_loc);
                self.code.push(0x20);
                write_u32(self.code, data_loc);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 8);

                for (i, el) in elems.iter().enumerate() {
                    self.emit_store_at(data_loc, i as u32 * elem_bytes, elem_ty, el);
                }
                self.code.push(0x20);
                write_u32(self.code, hdr_loc);
            }
            TypedExprKind::ListGet {
                target,
                index,
                elem_ty,
            } => {
                let list_loc = self.alloc_scratch(Type::I32);
                let idx_loc = self.alloc_scratch(Type::I32);
                self.emit_expr(target);
                self.code.push(0x21);
                write_u32(self.code, list_loc);
                self.emit_expr(index);
                self.code.push(0x21);
                write_u32(self.code, idx_loc);

                self.emit_bounds_check(list_loc, idx_loc, expr.span);

                let elem_bytes = if elem_ty.is_64bit() { 8i32 } else { 4i32 };
                // addr = data_ptr + idx * elem_bytes
                self.code.push(0x20);
                write_u32(self.code, list_loc);
                self.code.push(0x28);
                write_u32(self.code, 2);
                write_u32(self.code, 8);
                self.code.push(0x20);
                write_u32(self.code, idx_loc);
                self.code.push(0x41);
                write_i32(self.code, elem_bytes);
                self.code.push(0x6C);
                self.code.push(0x6A);
                self.emit_load_at(0, elem_ty);
            }
            TypedExprKind::Match {
                scrutinee,
                scrutinee_local,
                arms,
            } => {
                self.emit_expr(scrutinee);
                self.code.push(0x21);
                write_u32(self.code, *scrutinee_local);

                self.emit_match_arms(*scrutinee_local, arms, &expr.ty);
            }
            TypedExprKind::ClosureNew {
                table_idx,
                captures,
            } => {
                let mut total_size = 4u32;
                for (off, ty, _) in captures {
                    total_size = total_size.max(*off + ty.byte_size().max(4));
                }
                let size = (total_size + 7) & !7;
                let ptr_loc = self.alloc_scratch(Type::I32);
                self.code.push(0x41);
                write_i32(self.code, size as i32);
                self.mark_call(expr.span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_alloc.unwrap());
                self.code.push(0x21);
                write_u32(self.code, ptr_loc);
                // store table_idx en offset 0
                self.code.push(0x20);
                write_u32(self.code, ptr_loc);
                self.code.push(0x41);
                write_i32(self.code, *table_idx as i32);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
                for (off, cty, cexpr) in captures {
                    self.emit_store_at(ptr_loc, *off, cty, cexpr);
                }
                self.code.push(0x20);
                write_u32(self.code, ptr_loc);
            }
            TypedExprKind::Assert {
                cond,
                msg,
                ..
            } => {
                self.emit_expr(cond);
                self.code.push(0x45); // i32.eqz
                self.emit_trap_if(Reason::Text(*msg), expr.span);
            }
            TypedExprKind::Panic { msg, .. } => {
                self.emit_trap(Reason::Text(*msg), expr.span);
            }
            TypedExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.emit_expr(cond);
                self.code.push(0x04);
                self.code.push(block_type(&expr.ty));
                self.control_stack.push(ControlFrame::If);
                self.emit_block(then_branch);
                if let Some(eb) = else_branch {
                    self.code.push(0x05);
                    self.emit_expr(eb);
                }
                self.code.push(0x0B);
                self.control_stack.pop();
            }
            TypedExprKind::Block(blk) => {
                self.code.push(0x02);
                self.code.push(block_type(&expr.ty));
                self.control_stack.push(ControlFrame::Block);
                self.emit_block(blk);
                self.code.push(0x0B);
                self.control_stack.pop();
            }
        }
    }

    fn emit_load_offset_chain(&mut self, scr_local: u32, offsets: &[u32], leaf_ty: &Type) {
        self.code.push(0x20);
        write_u32(self.code, scr_local);
        if offsets.is_empty() {
            return;
        }
        for &off in &offsets[..offsets.len() - 1] {
            self.emit_load_at(off, &Type::I32);
        }
        self.emit_load_at(*offsets.last().unwrap(), leaf_ty);
    }

    fn emit_match_bindings(
        &mut self,
        scr_local: u32,
        bindings: &[(u32, Type, Vec<u32>, Vec<crate::sema::GcPathStep>)],
    ) {
        for (lidx, fty, offsets, _) in bindings {
            self.emit_load_offset_chain(scr_local, offsets, fty);
            self.code.push(0x21);
            write_u32(self.code, *lidx);
        }
    }

    fn emit_match_check(&mut self, scr_local: u32, check: &TypedMatchCheck) {
        match check {
            TypedMatchCheck::IntEq(offsets, _, v, ty) => {
                self.emit_load_offset_chain(scr_local, offsets, ty);
                emit_int_eq(self.code, *v, ty);
            }
            TypedMatchCheck::BoolEq(offsets, _, b) => {
                self.emit_load_offset_chain(scr_local, offsets, &Type::Bool);
                self.code.push(0x41);
                write_i32(self.code, i32::from(*b));
                self.code.push(0x46);
            }
            TypedMatchCheck::StrEq(offsets, _, ptr) => {
                self.emit_load_offset_chain(scr_local, offsets, &Type::Str);
                self.code.push(0x41);
                write_i32(self.code, *ptr as i32);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_eq.unwrap());
            }
            TypedMatchCheck::TagEq(offsets, _, tag) => {
                self.emit_load_offset_chain(scr_local, offsets, &Type::I32);
                self.code.push(0x41);
                write_i32(self.code, *tag as i32);
                self.code.push(0x46);
            }
        }
    }

    fn emit_match_checks(&mut self, scr_local: u32, checks: &[TypedMatchCheck]) {
        if checks.is_empty() {
            self.code.push(0x41);
            write_i32(self.code, 1);
            return;
        }
        if checks.len() == 1 {
            self.emit_match_check(scr_local, &checks[0]);
            return;
        }
        self.emit_match_check(scr_local, &checks[0]);
        self.code.push(0x04); // if (result i32)
        self.code.push(0x7F);
        self.control_stack.push(ControlFrame::If);
        self.emit_match_checks(scr_local, &checks[1..]);
        self.code.push(0x05); // else
        self.code.push(0x41);
        write_i32(self.code, 0);
        self.code.push(0x0B); // end
        self.control_stack.pop();
    }

    fn emit_match_arms(
        &mut self,
        scr_local: u32,
        arms: &[crate::sema::TypedMatchArm],
        result_ty: &Type,
    ) {
        if arms.is_empty() {
            self.code.push(0x00);
            return;
        }
        if arms.len() == 1 || arms[0].is_wildcard || arms[0].checks.is_empty() {
            self.emit_match_bindings(scr_local, &arms[0].bindings);
            self.emit_expr(&arms[0].body);
            return;
        }

        // Condición del brazo 0 (cortocircuitada para patrones anidados)
        self.emit_match_checks(scr_local, &arms[0].checks);

        self.code.push(0x04); // if
        self.code.push(block_type(result_ty));
        self.control_stack.push(ControlFrame::If);
        self.emit_match_bindings(scr_local, &arms[0].bindings);
        self.emit_expr(&arms[0].body);
        self.code.push(0x05); // else
        self.emit_match_arms(scr_local, &arms[1..], result_ty);
        self.code.push(0x0B); // end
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
            (_, BinaryOp::Eq) => 0x46,
            (_, BinaryOp::NotEq) => 0x47,
            (_, BinaryOp::Lt) => 0x48,
            (_, BinaryOp::Gt) => 0x4A,
            (_, BinaryOp::LtEq) => 0x4C,
            (_, BinaryOp::GtEq) => 0x4E,
            _ => return,
        };
        self.code.push(opcode);
    }

    fn emit_cast_opcode(&mut self, from: &Type, to: &Type) {
        if from == to || (*from == Type::Bool && *to == Type::I32) {
            return;
        }
        if *from == Type::I32 && *to == Type::Bool {
            self.code.push(0x41);
            write_i32(self.code, 0);
            self.code.push(0x47);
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

    fn emit_cmd_ensure_space(&mut self, bytes_needed: i32) {
        let g = self.layout.cmd_len_global.unwrap();
        // if cmd_len + bytes_needed > 1008 { call __rt_cmd_flush }
        self.code.push(0x23);
        write_u32(self.code, g);
        self.code.push(0x41);
        write_i32(self.code, bytes_needed);
        self.code.push(0x6A);
        self.code.push(0x41);
        write_i32(self.code, 1008);
        self.code.push(0x4A); // i32.gt_s
        self.code.push(0x04);
        self.code.push(0x40);
        self.control_stack.push(ControlFrame::If);
        self.mark_call(crate::span::Span::nowhere());
        self.code.push(0x10);
        write_u32(self.code, self.layout.fn_cmd_flush.unwrap());
        self.code.push(0x0B);
        self.control_stack.pop();
    }

    fn emit_cmd_write_header(&mut self, op: i32, bytes_needed: i32) -> u32 {
        self.emit_cmd_ensure_space(bytes_needed);
        let g = self.layout.cmd_len_global.unwrap();
        let base_loc = self.alloc_scratch(Type::I32);
        // base_loc = 16 + cmd_len
        self.code.push(0x41);
        write_i32(self.code, 16);
        self.code.push(0x23);
        write_u32(self.code, g);
        self.code.push(0x6A);
        self.code.push(0x21);
        write_u32(self.code, base_loc);
        // store8(base_loc, op)
        self.code.push(0x20);
        write_u32(self.code, base_loc);
        self.code.push(0x41);
        write_i32(self.code, op);
        self.code.push(0x3A);
        write_u32(self.code, 0);
        write_u32(self.code, 0);
        // cmd_len += bytes_needed
        self.code.push(0x23);
        write_u32(self.code, g);
        self.code.push(0x41);
        write_i32(self.code, bytes_needed);
        self.code.push(0x6A);
        self.code.push(0x24);
        write_u32(self.code, g);
        base_loc
    }

    fn emit_intrinsic(&mut self, intr: Intrinsic, args: &[TypedExpr], span: crate::span::Span) {
        match intr {
            Intrinsic::StrLen | Intrinsic::MemLoadI32 => {
                self.emit_expr(&args[0]);
                self.code.push(0x28);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
            }
            Intrinsic::StrByte => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x6A);
                self.code.push(0x2D);
                write_u32(self.code, 0);
                write_u32(self.code, 4);
            }
            Intrinsic::StrSlice => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.emit_expr(&args[2]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_slice.unwrap());
            }
            Intrinsic::StrIndexOf => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_index_of.unwrap());
            }
            Intrinsic::StrContains => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_index_of.unwrap());
                self.code.push(0x41);
                write_i32(self.code, -1);
                self.code.push(0x47); // i32.ne
            }
            Intrinsic::StrNew => {
                let (n, p) = (self.alloc_scratch(Type::I32), self.alloc_scratch(Type::I32));
                self.emit_expr(&args[0]);
                self.code.push(0x22);
                write_u32(self.code, n);
                self.code.extend_from_slice(&[0x41, 0x04, 0x6A]);
                self.mark_call(span);
                self.code.push(0x10);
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
            Intrinsic::StrStartsWith => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_starts_with.unwrap());
            }
            Intrinsic::StrTrim => {
                self.emit_expr(&args[0]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_trim.unwrap());
            }
            Intrinsic::StrToInt => {
                self.emit_expr(&args[0]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_str_to_int.unwrap());
            }
            Intrinsic::StrToFloat => unreachable!("sema.rs lo baja a una función"),
            Intrinsic::CharToStr => {
                self.emit_expr(&args[0]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_char_to_str.unwrap());
            }
            Intrinsic::IntToStr => {
                self.emit_expr(&args[0]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_int_to_str.unwrap());
            }
            Intrinsic::FloatToStr => {
                self.emit_expr(&args[0]);
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_float_to_str.unwrap());
            }
            Intrinsic::MemStoreI32 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x36);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
            }
            Intrinsic::MemLoadU8 => {
                self.emit_expr(&args[0]);
                self.code.push(0x2D);
                write_u32(self.code, 0);
                write_u32(self.code, 0);
            }
            Intrinsic::MemStoreU8 => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                self.code.push(0x3A);
                write_u32(self.code, 0);
                write_u32(self.code, 0);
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
            Intrinsic::ArenaMark => {
                self.code.push(0x23);
                write_u32(self.code, self.layout.heap_ptr_global.unwrap());
            }
            Intrinsic::ArenaReset => {
                self.emit_expr(&args[0]);
                self.code.push(0x24);
                write_u32(self.code, self.layout.heap_ptr_global.unwrap());
            }
            Intrinsic::ArenaUseTemp => {
                self.code.push(0x41);
                write_i32(self.code, 1);
                self.code.push(0x24);
                write_u32(self.code, self.layout.arena_mode_global.unwrap());
            }
            Intrinsic::ArenaUseMain => {
                self.code.push(0x41);
                write_i32(self.code, 0);
                self.code.push(0x24);
                write_u32(self.code, self.layout.arena_mode_global.unwrap());
            }
            Intrinsic::ArenaResetTemp => {
                self.code.push(0x41);
                write_i32(self.code, self.layout.temp_base as i32);
                self.code.push(0x24);
                write_u32(self.code, self.layout.temp_ptr_global.unwrap());
            }
            Intrinsic::ArenaUsed => {
                self.code.push(0x23);
                write_u32(self.code, self.layout.heap_ptr_global.unwrap());
                self.code.push(0x41);
                write_i32(self.code, self.layout.main_heap_start as i32);
                self.code.push(0x6B);
            }
            Intrinsic::ArenaTempUsed => {
                self.code.push(0x23);
                write_u32(self.code, self.layout.temp_ptr_global.unwrap());
                self.code.push(0x41);
                write_i32(self.code, self.layout.temp_base as i32);
                self.code.push(0x6B);
            }
            Intrinsic::ListLen => {
                self.emit_expr(&args[0]);
                self.code.push(0x28);
                write_u32(self.code, 2);
                write_u32(self.code, 0);
            }
            Intrinsic::ListPush => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                let is_64 = matches!(&args[0].ty, Type::List(inner) if inner.is_64bit());
                if is_64 {
                    if matches!(&args[1].ty, Type::F64) {
                        self.code.push(0xBD); // i64.reinterpret_f64
                    }
                    self.mark_call(span);
                    self.code.push(0x10);
                    write_u32(self.code, self.layout.fn_list_push_8.unwrap());
                } else {
                    if matches!(&args[1].ty, Type::F32) {
                        self.code.push(0xBC); // i32.reinterpret_f32
                    }
                    self.mark_call(span);
                    self.code.push(0x10);
                    write_u32(self.code, self.layout.fn_list_push_4.unwrap());
                }
            }
            Intrinsic::ListPop => {
                self.emit_expr(&args[0]);
                let is_64 = matches!(&args[0].ty, Type::List(inner) if inner.is_64bit());
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(
                    self.code,
                    if is_64 {
                        self.layout.fn_list_pop_8.unwrap()
                    } else {
                        self.layout.fn_list_pop_4.unwrap()
                    },
                );
            }
            Intrinsic::ListRemoveAt => {
                self.emit_expr(&args[0]);
                self.emit_expr(&args[1]);
                let is_64 = matches!(&args[0].ty, Type::List(inner) if inner.is_64bit());
                self.code.push(0x10);
                write_u32(
                    self.code,
                    if is_64 {
                        self.layout.fn_list_remove_8.unwrap()
                    } else {
                        self.layout.fn_list_remove_4.unwrap()
                    },
                );
            }
            Intrinsic::ListClear => {
                self.emit_expr(&args[0]);
                self.code.push(0x41);
                write_i32(self.code, 0);
                self.code.extend_from_slice(&[0x36, 0x02, 0x00]);
            }
            Intrinsic::ListSetAt => {
                let list_loc = self.alloc_scratch(Type::I32);
                let idx_loc = self.alloc_scratch(Type::I32);
                self.emit_expr(&args[0]);
                self.code.push(0x21);
                write_u32(self.code, list_loc);
                self.emit_expr(&args[1]);
                self.code.push(0x21);
                write_u32(self.code, idx_loc);
                let elem_ty = match &args[0].ty {
                    Type::List(inner) => inner.as_ref().clone(),
                    _ => Type::I32,
                };
                // El valor se evalúa antes de leer `len` y `data_ptr`: puede hacer `push`
                // sobre la misma lista y reubicarla.
                let val_loc = self.alloc_scratch(elem_ty.clone());
                self.emit_expr(&args[2]);
                self.code.push(0x21);
                write_u32(self.code, val_loc);
                self.emit_bounds_check(list_loc, idx_loc, span);
                let elem_bytes = if elem_ty.is_64bit() { 8i32 } else { 4i32 };
                // addr = data_ptr + idx * elem_bytes
                self.code.push(0x20);
                write_u32(self.code, list_loc);
                self.code.push(0x28);
                write_u32(self.code, 2);
                write_u32(self.code, 8);
                self.code.push(0x20);
                write_u32(self.code, idx_loc);
                self.code.push(0x41);
                write_i32(self.code, elem_bytes);
                self.code.push(0x6C);
                self.code.push(0x6A);
                self.code.push(0x20);
                write_u32(self.code, val_loc);
                match elem_ty {
                    Type::I64 => self.code.extend_from_slice(&[0x37, 0x03, 0x00]),
                    Type::F32 => self.code.extend_from_slice(&[0x38, 0x02, 0x00]),
                    Type::F64 => self.code.extend_from_slice(&[0x39, 0x03, 0x00]),
                    _ => self.code.extend_from_slice(&[0x36, 0x02, 0x00]),
                }
            }
            Intrinsic::CmdBegin => {
                self.code.push(0x41);
                write_i32(self.code, 0);
                self.code.push(0x24);
                write_u32(self.code, self.layout.cmd_len_global.unwrap());
            }
            Intrinsic::CmdSetText => {
                let base = self.emit_cmd_write_header(1, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdSetInt => {
                let base = self.emit_cmd_write_header(2, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdSetHtml => {
                let base = self.emit_cmd_write_header(3, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdAddClass => {
                let base = self.emit_cmd_write_header(4, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdRemoveClass => {
                let base = self.emit_cmd_write_header(5, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdSetAttr => {
                let base = self.emit_cmd_write_header(6, 13);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
                self.emit_store_at(base, 9, &Type::I32, &args[2]);
            }
            Intrinsic::CmdRemoveAttr => {
                let base = self.emit_cmd_write_header(9, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdSetPropValue => {
                let base = self.emit_cmd_write_header(10, 9);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
            }
            Intrinsic::CmdSetStyle => {
                let base = self.emit_cmd_write_header(11, 13);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
                self.emit_store_at(base, 9, &Type::I32, &args[2]);
            }
            Intrinsic::CmdClear => {
                let base = self.emit_cmd_write_header(7, 5);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
            }
            Intrinsic::CmdCreateAppendText => {
                let base = self.emit_cmd_write_header(8, 17);
                self.emit_store_at(base, 1, &Type::I32, &args[0]);
                self.emit_store_at(base, 5, &Type::I32, &args[1]);
                self.emit_store_at(base, 9, &Type::I32, &args[2]);
                self.emit_store_at(base, 13, &Type::I32, &args[3]);
            }
            Intrinsic::CmdFlush => {
                self.mark_call(span);
                self.code.push(0x10);
                write_u32(self.code, self.layout.fn_cmd_flush.unwrap());
            }
        }
    }
}

/// Emite la sección estándar WebAssembly `producers` (`processed-by`: `rtplus` + versión).
pub fn emit_producers_section(out: &mut Vec<u8>) {
    let mut payload = Vec::new();
    write_name(&mut payload, "producers");
    write_u32(&mut payload, 1);
    write_name(&mut payload, "processed-by");
    write_u32(&mut payload, 1);
    write_name(&mut payload, "rtplus");
    write_name(&mut payload, env!("CARGO_PKG_VERSION"));
    write_section(out, 0, &payload);
}

fn add_sig(
    type_table: &mut Vec<(Vec<u8>, Vec<u8>)>,
    type_map: &mut HashMap<(Vec<u8>, Vec<u8>), u32>,
    params: &[Type],
    ret: &Type,
) -> u32 {
    let p: Vec<u8> = params.iter().filter_map(|t| val_type(t)).collect();
    let r: Vec<u8> = val_type(ret).into_iter().collect();
    let key = (p.clone(), r.clone());
    if let Some(&idx) = type_map.get(&key) {
        return idx;
    }
    let idx = type_table.len() as u32;
    type_table.push((p, r));
    type_map.insert(key, idx);
    idx
}

/// `cabi_realloc(old_ptr, old_size, align, new_size) -> new_ptr` para Canonical ABI.
fn body_cabi_realloc(fn_alloc: u32, fn_memcpy: u32) -> Vec<u8> {
    use crate::codegen::asm::Asm;
    let mut a = Asm::new(2);
    // local 4 = new_ptr, local 5 = copy_len
    a.get(3).eqz().op(0x04).op(0x7F);
    a.get(2).num(0).gt().op(0x04).op(0x7F).get(2).else_().num(1).end();
    a.else_();
    a.get(3).call(fn_alloc).set(4);
    a.get(0).if_(); // old_ptr != 0
    a.get(1).num(0).gt().if_(); // old_size > 0
    a.get(1).get(3).lt().op(0x04).op(0x7F).get(1).else_().get(3).end().set(5);
    a.get(4).get(0).get(5).call(fn_memcpy);
    a.end().end();
    a.get(4);
    a.end().op(0x0B);
    a.0
}

/// Wrapper Canonical ABI para funciones exportadas que reciben o devuelven `str`.
fn body_wit_wrapper(
    params: &[Type],
    ret: &Type,
    orig_fn: u32,
    fn_alloc: u32,
    fn_memcpy: u32,
) -> Vec<u8> {
    use crate::codegen::asm::Asm;
    let mut cabi_param_count = 0u32;
    let mut str_count = 0u32;
    for p in params {
        if *p == Type::Str {
            cabi_param_count += 2;
            str_count += 1;
        } else {
            cabi_param_count += 1;
        }
    }
    let ret_locals = if *ret == Type::Str { 2 } else { 0 };
    let mut a = Asm::new(str_count + ret_locals);
    let mut p_idx = 0u32;
    let mut s_local = cabi_param_count;
    let mut call_locals: Vec<u32> = Vec::with_capacity(params.len());
    for p in params {
        if *p == Type::Str {
            let ptr_p = p_idx;
            let len_p = p_idx + 1;
            p_idx += 2;
            let rt_s = s_local;
            s_local += 1;
            a.get(len_p).num(4).add().call(fn_alloc).set(rt_s);
            a.get(rt_s).get(len_p).store(0);
            a.get(rt_s).num(4).add().get(ptr_p).get(len_p).call(fn_memcpy);
            call_locals.push(rt_s);
        } else {
            call_locals.push(p_idx);
            p_idx += 1;
        }
    }
    for l in call_locals {
        a.get(l);
    }
    a.call(orig_fn);
    if *ret == Type::Str {
        let rt_ret = s_local;
        let retptr = s_local + 1;
        a.set(rt_ret);
        a.num(8).call(fn_alloc).set(retptr);
        a.get(retptr).get(rt_ret).num(4).add().store(0);
        a.get(retptr).get(rt_ret).load(0).store(4);
        a.get(retptr);
    }
    a.op(0x0B);
    a.0
}
