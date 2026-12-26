//! Texto `.wat` a partir del binario ya emitido.
//!
//! Desensambla el `.wasm` en vez de recorrer el IR: así el texto es exactamente el módulo
//! que se ejecuta, con sus funciones auxiliares, en los dos destinos, y se puede volver a
//! ensamblar. Del IR solo toma los nombres de funciones, globales y variables.

use std::fmt::Write;

use crate::sema::TypedModule;

/// `wasm` tiene que ser un módulo emitido por este compilador para `module`.
/// `kept` dice qué función es cada una si `shrink` las cambió.
pub fn emit(wasm: &[u8], module: &TypedModule, kept: Option<&[usize]>) -> String {
    let mut sections = Vec::new();
    let mut r = Reader { bytes: wasm, pos: 8 };
    while r.pos < wasm.len() {
        let id = r.byte();
        let len = r.u32() as usize;
        sections.push((id, r.take(len)));
    }

    let mut names = Names::default();
    let mut out = format!("(module ;; {}\n", module.name);
    let mut func_types: Vec<u32> = Vec::new();
    let mut types: Vec<FuncType> = Vec::new();
    let helpers = helper_names(&sections);

    for (id, bytes) in &sections {
        let mut r = Reader { bytes, pos: 0 };
        if *id == 0 {
            continue;
        }
        let count = r.u32();
        match id {
            1 => {
                for _ in 0..count {
                    write_rec_type(&mut out, &mut r, &mut types);
                }
            }
            2 => {
                for i in 0..count as usize {
                    let (from, field) = (r.name(), r.name());
                    r.byte(); // solo se importan funciones
                    let ty = r.u32();
                    let local = module.imports.get(i).map_or(field, |imp| imp.local_name.as_str());
                    let name = names.func(local);
                    let _ = writeln!(
                        out,
                        "  (import {} {} (func {} (;{};) (type {}){}))",
                        quoted(from.as_bytes()),
                        quoted(field.as_bytes()),
                        name,
                        i,
                        ty,
                        types[ty as usize].signature(&[])
                    );
                }
            }
            3 => {
                for i in 0..count as usize {
                    func_types.push(r.u32());
                    let index = names.funcs.len() as u32;
                    let name = match module.funcs.get(kept.map_or(i, |k| k[i])) {
                        Some(f) => f.name.clone(),
                        None => helpers
                            .iter()
                            .find(|(at, _)| *at == index)
                            .map_or_else(|| format!("f{}", index), |(_, n)| n.clone()),
                    };
                    names.func(&name);
                }
            }
            4 => {
                let ty = r.val_type();
                let limits = r.limits();
                let _ = writeln!(out, "  (table {} {})", limits, ty);
            }
            5 => {
                let _ = writeln!(out, "  (memory {})", r.limits());
            }
            6 => {
                for i in 0..count as usize {
                    let ty = r.val_type();
                    let ty = if r.byte() == 1 { format!("(mut {})", ty) } else { ty };
                    let name = module.globals.get(i).map_or_else(|| format!("g{}", i), |g| g.name.clone());
                    let name = names.global(&name);
                    let init = const_expr(&mut r, &names);
                    let _ = writeln!(out, "  (global {} {}{})", name, ty, init);
                }
            }
            7 => {
                for _ in 0..count {
                    let export = quoted(r.name().as_bytes());
                    let kind = r.byte();
                    let index = r.u32() as usize;
                    let target = match kind {
                        0 => format!("func {}", names.funcs[index]),
                        2 => format!("memory {}", index),
                        _ => format!("global {}", names.globals[index]),
                    };
                    let _ = writeln!(out, "  (export {} ({}))", export, target);
                }
            }
            9 => {
                r.byte();
                let offset = const_expr(&mut r, &names);
                let _ = write!(out, "  (elem{} func", offset);
                for _ in 0..r.u32() {
                    let _ = write!(out, " {}", names.funcs[r.u32() as usize]);
                }
                out.push_str(")\n");
            }
            10 => {
                for i in 0..count as usize {
                    let len = r.u32() as usize;
                    let mut body = Reader { bytes: r.take(len), pos: 0 };
                    let index = names.funcs.len() - count as usize + i;
                    let sig = &types[func_types[i] as usize];
                    // Con las locales repartidas de nuevo, los nombres del programa ya no valen.
                    let locals = if kept.is_some() { Vec::new() } else { local_names(module, i) };
                    let _ = writeln!(
                        out,
                        "  (func {} (;{};) (type {}){}",
                        names.funcs[index],
                        index,
                        func_types[i],
                        sig.signature(&locals)
                    );
                    write_body(&mut out, &mut body, &names, sig.params.len(), &locals);
                    out.push_str("  )\n");
                }
            }
            11 => {
                r.byte();
                let offset = const_expr(&mut r, &names);
                let len = r.u32() as usize;
                let _ = writeln!(out, "  (data{} {})", offset, quoted(r.take(len)));
            }
            _ => {}
        }
    }
    out.push_str(")\n");
    out
}

/// Firma de una función. En los tipos que no lo son queda vacía.
#[derive(Default)]
struct FuncType {
    params: Vec<String>,
    results: Vec<String>,
}

impl FuncType {
    fn signature(&self, names: &[String]) -> String {
        let mut out = String::new();
        for (i, p) in self.params.iter().enumerate() {
            let _ = match names.get(i) {
                Some(n) => write!(out, " (param {} {})", n, p),
                None => write!(out, " (param {})", p),
            };
        }
        for r in &self.results {
            let _ = write!(out, " (result {})", r);
        }
        out
    }
}

#[derive(Default)]
struct Names {
    funcs: Vec<String>,
    globals: Vec<String>,
}

impl Names {
    fn func(&mut self, name: &str) -> String {
        let id = unique_id(name, &self.funcs);
        self.funcs.push(id.clone());
        id
    }

    fn global(&mut self, name: &str) -> String {
        let id = unique_id(name, &self.globals);
        self.globals.push(id.clone());
        id
    }
}

/// Identificador `$nombre` que no está en `used`. WAT solo admite ASCII en ellos.
fn unique_id(name: &str, used: &[String]) -> String {
    let mut id = String::from("$");
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            id.push(c);
        } else {
            let _ = write!(id, "<{:x}>", c as u32);
        }
    }
    if used.contains(&id) {
        let _ = write!(id, ".{}", used.len());
    }
    id
}

fn local_names(module: &TypedModule, func: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(f) = module.funcs.get(func) {
        for name in f.param_names.iter().chain(&f.local_names) {
            let id = unique_id(name, &out);
            out.push(id);
        }
    }
    out
}

/// Nombres de función de la sección `name`; no está en `--release`.
fn helper_names(sections: &[(u8, &[u8])]) -> Vec<(u32, String)> {
    for (id, bytes) in sections {
        let mut r = Reader { bytes, pos: 0 };
        if *id != 0 || r.name() != "name" {
            continue;
        }
        while r.pos < bytes.len() {
            let sub = r.byte();
            let len = r.u32() as usize;
            let mut body = Reader { bytes: r.take(len), pos: 0 };
            if sub == 1 {
                return (0..body.u32()).map(|_| (body.u32(), body.name().to_string())).collect();
            }
        }
    }
    Vec::new()
}

fn write_rec_type(out: &mut String, r: &mut Reader, types: &mut Vec<FuncType>) {
    if r.peek() == 0x4E {
        r.byte();
        let count = r.u32();
        out.push_str("  (rec\n");
        for _ in 0..count {
            out.push_str("  ");
            write_type(out, r, types);
        }
        out.push_str("  )\n");
    } else {
        write_type(out, r, types);
    }
}

fn write_type(out: &mut String, r: &mut Reader, types: &mut Vec<FuncType>) {
    let index = types.len();
    let mut close = "";
    let _ = write!(out, "  (type (;{};) ", index);
    let form = r.peek();
    if form == 0x50 || form == 0x4F {
        r.byte();
        out.push_str(if form == 0x4F { "(sub final" } else { "(sub" });
        for _ in 0..r.u32() {
            let _ = write!(out, " {}", r.u32());
        }
        out.push(' ');
        close = ")";
    }
    let mut ty = FuncType::default();
    match r.byte() {
        0x60 => {
            ty.params = (0..r.u32()).map(|_| r.val_type()).collect();
            ty.results = (0..r.u32()).map(|_| r.val_type()).collect();
            let _ = write!(out, "(func{})", ty.signature(&[]));
        }
        0x5F => {
            out.push_str("(struct");
            for _ in 0..r.u32() {
                let _ = write!(out, " (field {})", r.field_type());
            }
            out.push(')');
        }
        _ => {
            let _ = write!(out, "(array {})", r.field_type());
        }
    }
    types.push(ty);
    let _ = writeln!(out, "{})", close);
}

/// Expresión constante de un global o de un desplazamiento: `(i32.const 8)`.
fn const_expr(r: &mut Reader, names: &Names) -> String {
    let mut out = String::new();
    while r.peek() != 0x0B {
        match instruction(r, names, &[]) {
            Some(text) => {
                let _ = write!(out, " {}", text);
            }
            None => break,
        }
    }
    r.byte();
    if out.matches(".const").count() == 1 && !out.contains("new") {
        return format!(" ({})", out.trim_start());
    }
    // Varias instrucciones seguidas (`i32.const 0 struct.new 3`) solo caben en un global.
    out
}

fn write_body(out: &mut String, r: &mut Reader, names: &Names, params: usize, locals: &[String]) {
    let mut index = params;
    let mut declared = String::new();
    for _ in 0..r.u32() {
        let count = r.u32();
        let ty = r.val_type();
        for _ in 0..count {
            let _ = match locals.get(index) {
                Some(n) => write!(declared, " (local {} {})", n, ty),
                None => write!(declared, " (local {})", ty),
            };
            index += 1;
        }
    }
    if !declared.is_empty() {
        let _ = writeln!(out, "   {}", declared);
    }

    let mut depth = 0usize;
    while r.pos < r.bytes.len() {
        let op = r.peek();
        if op == 0x0B && depth == 0 {
            break;
        }
        let text = instruction(r, names, locals);
        if matches!(op, 0x05 | 0x0B) {
            depth -= 1;
        }
        let Some(text) = text else {
            let _ = writeln!(out, "    ;; instrucción 0x{:02x} sin traducir", op);
            break;
        };
        let _ = writeln!(out, "    {}{}", "  ".repeat(depth), text);
        if matches!(op, 0x02..=0x05) {
            depth += 1;
        }
    }
}

/// Lee una instrucción con sus operandos. `None` si el compilador empieza a emitir una que
/// aquí todavía no se conoce.
fn instruction(r: &mut Reader, names: &Names, locals: &[String]) -> Option<String> {
    let op = r.byte();
    let local = |r: &mut Reader| {
        let i = r.u32();
        locals.get(i as usize).cloned().unwrap_or_else(|| i.to_string())
    };
    Some(match op {
        0x00 => "unreachable".to_string(),
        0x01 => "nop".to_string(),
        0x02 => format!("block{}", r.block_type()),
        0x03 => format!("loop{}", r.block_type()),
        0x04 => format!("if{}", r.block_type()),
        0x05 => "else".to_string(),
        0x0B => "end".to_string(),
        0x0C => format!("br {}", r.u32()),
        0x0D => format!("br_if {}", r.u32()),
        0x0E => {
            let mut text = "br_table".to_string();
            for _ in 0..=r.u32() {
                let _ = write!(text, " {}", r.u32());
            }
            text
        }
        0x0F => "return".to_string(),
        0x10 => format!("call {}", names.funcs[r.u32() as usize]),
        0x11 | 0x13 => {
            let ty = r.u32();
            r.u32(); // siempre la tabla 0
            let name = if op == 0x11 { "call_indirect" } else { "return_call_indirect" };
            format!("{} (type {})", name, ty)
        }
        0x12 => format!("return_call {}", names.funcs[r.u32() as usize]),
        0x14 => format!("call_ref {}", r.u32()),
        0x15 => format!("return_call_ref {}", r.u32()),
        0x1A => "drop".to_string(),
        0x1B => "select".to_string(),
        0x20 => format!("local.get {}", local(r)),
        0x21 => format!("local.set {}", local(r)),
        0x22 => format!("local.tee {}", local(r)),
        0x23 => format!("global.get {}", names.globals[r.u32() as usize]),
        0x24 => format!("global.set {}", names.globals[r.u32() as usize]),
        0x25 => format!("table.get {}", r.u32()),
        0x28..=0x3E => {
            let (name, natural) = MEMORY_OPS[usize::from(op - 0x28)];
            let (align, offset) = (r.u32(), r.u32());
            memory_op(name, natural, align, offset)
        }
        0x3F => {
            r.byte();
            "memory.size".to_string()
        }
        0x40 => {
            r.byte();
            "memory.grow".to_string()
        }
        0x41 => format!("i32.const {}", r.i64()),
        0x42 => format!("i64.const {}", r.i64()),
        0x43 => {
            if let Ok(bytes) = <[u8; 4]>::try_from(r.take(4)) {
                let v = f32::from_le_bytes(bytes);
                format!("f32.const {}", float(f64::from(v), format!("{:?}", v)))
            } else {
                "f32.const 0 ;; truncado".to_string()
            }
        }
        0x44 => {
            if let Ok(bytes) = <[u8; 8]>::try_from(r.take(8)) {
                let v = f64::from_le_bytes(bytes);
                format!("f64.const {}", float(v, format!("{:?}", v)))
            } else {
                "f64.const 0 ;; truncado".to_string()
            }
        }
        0x45..=0xC4 => NUMERIC_OPS[usize::from(op - 0x45)].to_string(),
        0xFC => match r.u32() {
            0x0A => {
                r.take(2); // siempre la memoria 0
                "memory.copy".to_string()
            }
            0x0B => {
                r.byte();
                "memory.fill".to_string()
            }
            _ => return None,
        },
        0xFD => match r.u32() {
            op @ (0x00 | 0x0B) => {
                let (align, offset) = (r.u32(), r.u32());
                let name = if op == 0 { "v128.load" } else { "v128.store" };
                memory_op(name, 4, align, offset)
            }
            0x0F => "i8x16.splat".to_string(),
            0x23 => "i8x16.eq".to_string(),
            0x24 => "i8x16.ne".to_string(),
            0x4E => "v128.and".to_string(),
            0x53 => "v128.any_true".to_string(),
            0x64 => "i8x16.bitmask".to_string(),
            _ => return None,
        },
        0xD0 => format!("ref.null {}", r.heap_type()),
        0xD1 => "ref.is_null".to_string(),
        0xD3 => "ref.eq".to_string(),
        0xD4 => "ref.as_non_null".to_string(),
        0xFB => match r.u32() {
            0x00 => format!("struct.new {}", r.u32()),
            0x01 => format!("struct.new_default {}", r.u32()),
            0x02 => format!("struct.get {} {}", r.u32(), r.u32()),
            0x05 => format!("struct.set {} {}", r.u32(), r.u32()),
            0x06 => format!("array.new {}", r.u32()),
            0x07 => format!("array.new_default {}", r.u32()),
            0x08 => format!("array.new_fixed {} {}", r.u32(), r.u32()),
            0x0B => format!("array.get {}", r.u32()),
            0x0E => format!("array.set {}", r.u32()),
            0x0F => "array.len".to_string(),
            0x10 => format!("array.fill {}", r.u32()),
            0x11 => format!("array.copy {} {}", r.u32(), r.u32()),
            0x14 => format!("ref.test (ref {})", r.heap_type()),
            0x15 => format!("ref.test (ref null {})", r.heap_type()),
            0x16 => format!("ref.cast (ref {})", r.heap_type()),
            0x17 => format!("ref.cast (ref null {})", r.heap_type()),
            _ => return None,
        },
        _ => return None,
    })
}

fn memory_op(name: &str, natural: u32, align: u32, offset: u32) -> String {
    let mut text = name.to_string();
    if offset != 0 {
        let _ = write!(text, " offset={}", offset);
    }
    if align != natural {
        let _ = write!(text, " align={}", 1u32 << align);
    }
    text
}

fn float(v: f64, finite: String) -> String {
    let sign = if v.is_sign_negative() { "-" } else { "" };
    if v.is_nan() {
        format!("{}nan", sign)
    } else if v.is_infinite() {
        format!("{}inf", sign)
    } else {
        finite
    }
}

fn quoted(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in bytes {
        if (0x20..0x7F).contains(&b) && b != b'"' && b != b'\\' {
            out.push(b as char);
        } else {
            let _ = write!(out, "\\{:02x}", b);
        }
    }
    out.push('"');
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> u8 {
        self.bytes.get(self.pos).copied().unwrap_or(0)
    }

    fn byte(&mut self) -> u8 {
        let b = self.bytes.get(self.pos).copied().unwrap_or(0);
        if self.pos < self.bytes.len() {
            self.pos += 1;
        }
        b
    }

    fn take(&mut self, len: usize) -> &'a [u8] {
        let start = self.pos.min(self.bytes.len());
        let end = start.saturating_add(len).min(self.bytes.len());
        self.pos = end;
        &self.bytes[start..end]
    }

    fn u32(&mut self) -> u32 {
        let mut out = 0;
        let mut shift = 0;
        loop {
            let b = self.byte();
            out |= u32::from(b & 0x7F) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                return out;
            }
        }
    }

    /// LEB128 con signo; sirve para `i32`, `i64` y los índices de tipo `s33`.
    fn i64(&mut self) -> i64 {
        let mut out = 0i64;
        let mut shift = 0;
        loop {
            let b = self.byte();
            out |= i64::from(b & 0x7F) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                if shift < 64 && b & 0x40 != 0 {
                    out |= -1 << shift;
                }
                return out;
            }
        }
    }

    fn name(&mut self) -> &'a str {
        let len = self.u32() as usize;
        std::str::from_utf8(self.take(len)).unwrap_or("?")
    }

    fn limits(&mut self) -> String {
        if self.byte() == 1 {
            format!("{} {}", self.u32(), self.u32())
        } else {
            self.u32().to_string()
        }
    }

    fn val_type(&mut self) -> String {
        match self.peek() {
            0x63 | 0x64 => {
                let null = if self.byte() == 0x63 { "null " } else { "" };
                format!("(ref {}{})", null, self.heap_type())
            }
            code => {
                self.byte();
                match code {
                    0x7F => "i32",
                    0x7E => "i64",
                    0x7D => "f32",
                    0x7C => "f64",
                    0x7B => "v128",
                    0x70 => "funcref",
                    0x6E => "anyref",
                    0x6D => "eqref",
                    0x6B => "structref",
                    _ => "arrayref",
                }
                .to_string()
            }
        }
    }

    fn heap_type(&mut self) -> String {
        match self.i64() {
            -0x10 => "func".to_string(),
            -0x12 => "any".to_string(),
            -0x13 => "eq".to_string(),
            -0x15 => "struct".to_string(),
            -0x16 => "array".to_string(),
            -0x0F => "none".to_string(),
            index => index.to_string(),
        }
    }

    fn field_type(&mut self) -> String {
        let ty = match self.peek() {
            packed @ (0x77 | 0x78) => {
                self.byte();
                if packed == 0x78 { "i8" } else { "i16" }.to_string()
            }
            _ => self.val_type(),
        };
        if self.byte() == 1 { format!("(mut {})", ty) } else { ty }
    }

    fn block_type(&mut self) -> String {
        if self.peek() == 0x40 {
            self.byte();
            String::new()
        } else {
            format!(" (result {})", self.val_type())
        }
    }
}

/// `0x28..=0x3E` con su alineación natural (log2).
const MEMORY_OPS: [(&str, u32); 23] = [
    ("i32.load", 2),
    ("i64.load", 3),
    ("f32.load", 2),
    ("f64.load", 3),
    ("i32.load8_s", 0),
    ("i32.load8_u", 0),
    ("i32.load16_s", 1),
    ("i32.load16_u", 1),
    ("i64.load8_s", 0),
    ("i64.load8_u", 0),
    ("i64.load16_s", 1),
    ("i64.load16_u", 1),
    ("i64.load32_s", 2),
    ("i64.load32_u", 2),
    ("i32.store", 2),
    ("i64.store", 3),
    ("f32.store", 2),
    ("f64.store", 3),
    ("i32.store8", 0),
    ("i32.store16", 1),
    ("i64.store8", 0),
    ("i64.store16", 1),
    ("i64.store32", 2),
];

/// `0x45..=0xC4`
#[rustfmt::skip]
const NUMERIC_OPS: [&str; 128] = [
    "i32.eqz", "i32.eq", "i32.ne", "i32.lt_s", "i32.lt_u", "i32.gt_s", "i32.gt_u", "i32.le_s",
    "i32.le_u", "i32.ge_s", "i32.ge_u",
    "i64.eqz", "i64.eq", "i64.ne", "i64.lt_s", "i64.lt_u", "i64.gt_s", "i64.gt_u", "i64.le_s",
    "i64.le_u", "i64.ge_s", "i64.ge_u",
    "f32.eq", "f32.ne", "f32.lt", "f32.gt", "f32.le", "f32.ge",
    "f64.eq", "f64.ne", "f64.lt", "f64.gt", "f64.le", "f64.ge",
    "i32.clz", "i32.ctz", "i32.popcnt", "i32.add", "i32.sub", "i32.mul", "i32.div_s",
    "i32.div_u", "i32.rem_s", "i32.rem_u", "i32.and", "i32.or", "i32.xor", "i32.shl",
    "i32.shr_s", "i32.shr_u", "i32.rotl", "i32.rotr",
    "i64.clz", "i64.ctz", "i64.popcnt", "i64.add", "i64.sub", "i64.mul", "i64.div_s",
    "i64.div_u", "i64.rem_s", "i64.rem_u", "i64.and", "i64.or", "i64.xor", "i64.shl",
    "i64.shr_s", "i64.shr_u", "i64.rotl", "i64.rotr",
    "f32.abs", "f32.neg", "f32.ceil", "f32.floor", "f32.trunc", "f32.nearest", "f32.sqrt",
    "f32.add", "f32.sub", "f32.mul", "f32.div", "f32.min", "f32.max", "f32.copysign",
    "f64.abs", "f64.neg", "f64.ceil", "f64.floor", "f64.trunc", "f64.nearest", "f64.sqrt",
    "f64.add", "f64.sub", "f64.mul", "f64.div", "f64.min", "f64.max", "f64.copysign",
    "i32.wrap_i64", "i32.trunc_f32_s", "i32.trunc_f32_u", "i32.trunc_f64_s", "i32.trunc_f64_u",
    "i64.extend_i32_s", "i64.extend_i32_u", "i64.trunc_f32_s", "i64.trunc_f32_u",
    "i64.trunc_f64_s", "i64.trunc_f64_u",
    "f32.convert_i32_s", "f32.convert_i32_u", "f32.convert_i64_s", "f32.convert_i64_u",
    "f32.demote_f64",
    "f64.convert_i32_s", "f64.convert_i32_u", "f64.convert_i64_s", "f64.convert_i64_u",
    "f64.promote_f32",
    "i32.reinterpret_f32", "i64.reinterpret_f64", "f32.reinterpret_i32", "f64.reinterpret_i64",
    "i32.extend8_s", "i32.extend16_s", "i64.extend8_s", "i64.extend16_s", "i64.extend32_s",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wat_handles_truncated_float_const_without_panic() {
        let mut r = Reader { bytes: &[0x43, 0x00, 0x00], pos: 0 };
        let text = instruction(&mut r, &Names::default(), &[]);
        assert_eq!(text.as_deref(), Some("f32.const 0 ;; truncado"));

        let mut r64 = Reader { bytes: &[0x44, 0x01, 0x02], pos: 0 };
        let text64 = instruction(&mut r64, &Names::default(), &[]);
        assert_eq!(text64.as_deref(), Some("f64.const 0 ;; truncado"));
    }
}
