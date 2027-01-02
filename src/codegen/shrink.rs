//! Reduce el código WebAssembly ya generado, sin cambiar lo que hace. Solo en `--release`.
//!
//! - Quita lo que nunca se ejecuta y los valores que nadie lee.
//! - Reparte las variables locales: dos que no se usan a la vez ocupan el mismo sitio. Es lo que
//!   más ahorra, porque el código repetido queda igual y se comprime mejor.
//! - Une las funciones idénticas y quita las que nadie llama.
//!
//! Trabaja con los bytes que emite `wasm_binary`. Si encuentra una instrucción que no conoce,
//! deja el programa como estaba.

use std::collections::HashMap;

use crate::codegen::leb128::{write_i32, write_u32};

type ValType = Vec<u8>;

/// Una función: su firma, sus locales sin los parámetros y sus instrucciones.
struct Func {
    ty: u32,
    params: Vec<ValType>,
    locals: Vec<ValType>,
    code: Vec<Instr>,
}

#[derive(Debug, Clone, PartialEq)]
enum Op {
    Get(u32),
    Set(u32),
    Tee(u32),
    Const(i32),
    /// `true` si es `return_call`.
    Call(u32, bool),
    /// Abren un bloque; los bytes son su tipo.
    Block(Vec<u8>),
    Loop(Vec<u8>),
    If(Vec<u8>),
    Else,
    End,
    Br(u32),
    BrIf(u32),
    BrTable(Vec<u32>, u32),
    /// `return`, `unreachable`, `return_call_indirect` y `return_call_ref`: lo que sigue no se ejecuta.
    Stop(Vec<u8>),
    Drop,
    /// Cualquier otra, tal cual.
    Raw(Vec<u8>),
}

#[derive(Debug, Clone)]
struct Instr {
    op: Op,
    /// Posición en el cuerpo original, para el mapa de código.
    at: u32,
}

pub struct Shrunk {
    /// Firma y cuerpo de cada función que queda.
    pub funcs: Vec<(u32, Vec<u8>)>,
    /// Número final de cada función original, contando los imports. Las quitadas no aparecen.
    pub index: HashMap<u32, u32>,
    /// Por cada función que queda, cuál era y a dónde fue cada posición: `(antes, después)`.
    pub moved: Vec<(usize, Vec<(u32, u32)>)>,
}

/// Lugares del código fuente en un cuerpo que `shrink` cambió: `at` es su posición. Lo que quitó
/// pasa a la instrucción siguiente.
pub fn moved_places<T>(mut marks: Vec<T>, moved: &[(u32, u32)], at: impl Fn(&mut T) -> &mut u32) -> Vec<T> {
    marks.retain_mut(|m| {
        let at = at(m);
        let next = moved.partition_point(|(was, _)| was < at);
        moved.get(next).map(|(_, now)| *at = *now).is_some()
    });
    marks
}

/// `types` son las firmas (parámetros y resultado) a partir de `type_base`, `funcs` la firma y el
/// cuerpo de cada función, y `roots` las que se llaman desde fuera o por la tabla. Los números de
/// `roots` y de las llamadas cuentan antes los `imports`.
pub fn shrink(
    types: &[(Vec<u8>, Vec<u8>)],
    type_base: u32,
    funcs: &[(u32, Vec<u8>)],
    imports: u32,
    roots: &[u32],
) -> Option<Shrunk> {
    let mut decoded = Vec::with_capacity(funcs.len());
    for (ty, body) in funcs {
        let sig_idx = ty.checked_sub(type_base)? as usize;
        let params = parse_val_types(&types.get(sig_idx)?.0)?;
        let mut f = decode(*ty, params, body)?;
        simplify(&mut f);
        share_locals(&mut f);
        simplify(&mut f);
        decoded.push(f);
    }

    // Unir dos funciones puede hacer iguales a las que las llaman: se repite hasta que no cambie.
    let mut target: Vec<usize> = (0..decoded.len()).collect();
    loop {
        let mut seen: HashMap<(u32, Vec<u8>), usize> = HashMap::new();
        let mut merged = false;
        for i in 0..decoded.len() {
            if target[i] != i {
                continue;
            }
            let first = *seen.entry((decoded[i].ty, encode(&decoded[i]).0)).or_insert(i);
            if first != i {
                target[i] = first;
                merged = true;
            }
        }
        if !merged {
            break;
        }
        for t in 0..target.len() {
            target[t] = target[target[t]];
        }
        for f in &mut decoded {
            for i in &mut f.code {
                if let Op::Call(to, _) = &mut i.op
                    && *to >= imports {
                        *to = target[(*to - imports) as usize] as u32 + imports;
                    }
            }
        }
    }

    let mut used = vec![false; decoded.len()];
    let mut pending: Vec<usize> =
        roots.iter().filter_map(|r| r.checked_sub(imports)).map(|r| target[r as usize]).collect();
    while let Some(i) = pending.pop() {
        if std::mem::replace(&mut used[i], true) {
            continue;
        }
        for instr in &decoded[i].code {
            if let Op::Call(to, _) = instr.op {
                pending.extend(to.checked_sub(imports).map(|t| t as usize));
            }
        }
    }

    let mut place = vec![None; decoded.len()];
    let mut next = imports;
    for i in (0..decoded.len()).filter(|&i| used[i]) {
        place[i] = Some(next);
        next += 1;
    }
    let mut index: HashMap<u32, u32> = (0..imports).map(|i| (i, i)).collect();
    index.extend((0..decoded.len()).filter_map(|i| Some((i as u32 + imports, place[target[i]]?))));

    let mut out = Shrunk { funcs: Vec::new(), index, moved: Vec::new() };
    for (i, mut f) in decoded.into_iter().enumerate().filter(|(i, _)| used[*i]) {
        for instr in &mut f.code {
            if let Op::Call(to, _) = &mut instr.op {
                *to = out.index[to];
            }
        }
        let (bytes, moved) = encode(&f);
        out.funcs.push((f.ty, bytes));
        out.moved.push((i, moved));
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// Bytes
// ---------------------------------------------------------------------------

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        self.pos += 1;
        self.bytes.get(self.pos - 1).copied()
    }

    /// LEB128 de hasta 32 bits, con o sin signo.
    fn leb(&mut self, signed: bool) -> Option<i64> {
        let (mut out, mut shift) = (0i64, 0);
        loop {
            let b = self.byte()?;
            out |= i64::from(b & 0x7F) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                return Some(if signed && b & 0x40 != 0 { out | (-1 << shift) } else { out });
            }
            if shift > 28 {
                // El quinto byte es el último.
                let b = self.byte()?;
                out |= i64::from(b & 0x7F) << shift;
                return (b & 0x80 == 0).then_some(if signed { i64::from(out as i32) } else { out });
            }
        }
    }

    fn u32(&mut self) -> Option<u32> {
        self.leb(false)?.try_into().ok()
    }

    fn skip_leb(&mut self) -> Option<()> {
        while self.byte()? & 0x80 != 0 {}
        Some(())
    }
}

fn read_val_type(r: &mut Reader) -> Option<ValType> {
    let from = r.pos;
    let first = r.byte()?;
    if first == 0x63 || first == 0x64 {
        r.skip_leb()?;
    }
    r.bytes.get(from..r.pos).map(|s| s.to_vec())
}

fn parse_val_types(bytes: &[u8]) -> Option<Vec<ValType>> {
    let mut r = Reader { bytes, pos: 0 };
    let mut out = Vec::new();
    while r.pos < bytes.len() {
        out.push(read_val_type(&mut r)?);
    }
    Some(out)
}

fn decode(ty: u32, params: Vec<ValType>, body: &[u8]) -> Option<Func> {
    let mut r = Reader { bytes: body, pos: 0 };
    let mut locals = Vec::new();
    for _ in 0..r.u32()? {
        let count = r.u32()? as usize;
        let ty = read_val_type(&mut r)?;
        locals.resize(locals.len() + count, ty);
    }
    let mut code = Vec::new();
    while r.pos < body.len() {
        let at = r.pos;
        let op = r.byte()?;
        let op = match op {
            0x02..=0x04 => {
                let from = r.pos;
                let first = r.byte()?;
                if first == 0x63 || first == 0x64 || first & 0x80 != 0 {
                    r.skip_leb()?;
                }
                let ty = body[from..r.pos].to_vec();
                match op {
                    0x02 => Op::Block(ty),
                    0x03 => Op::Loop(ty),
                    _ => Op::If(ty),
                }
            }
            0x05 => Op::Else,
            0x0B => Op::End,
            0x0C => Op::Br(r.u32()?),
            0x0D => Op::BrIf(r.u32()?),
            0x0E => {
                let count = r.u32()? as usize;
                let mut targets = Vec::with_capacity(count);
                for _ in 0..count {
                    targets.push(r.u32()?);
                }
                let default = r.u32()?;
                Op::BrTable(targets, default)
            }
            0x10 | 0x12 => Op::Call(r.u32()?, op == 0x12),
            0x1A => Op::Drop,
            0x20 => Op::Get(r.u32()?),
            0x21 => Op::Set(r.u32()?),
            0x22 => Op::Tee(r.u32()?),
            0x41 => Op::Const(r.leb(true)? as i32),
            _ => {
                match op {
                    0x00 | 0x01 | 0x0F | 0x1B | 0x45..=0xC4 | 0xD1 | 0xD3 | 0xD4 => {}
                    0x14 | 0x15 | 0x23..=0x26 | 0x42 | 0x3F | 0x40 | 0xD0 => r.skip_leb()?,
                    0x11 | 0x13 | 0x28..=0x3E => {
                        r.skip_leb()?;
                        r.skip_leb()?;
                    }
                    0x43 => r.pos += 4,
                    0x44 => r.pos += 8,
                    0xFB => match r.u32()? {
                        0x0F => {}
                        0x00 | 0x01 | 0x06 | 0x07 | 0x0B..=0x0E | 0x10 | 0x14..=0x17 => r.skip_leb()?,
                        0x02..=0x05 | 0x08 | 0x11 => {
                            r.skip_leb()?;
                            r.skip_leb()?;
                        }
                        _ => return None,
                    },
                    0xFC => match r.u32()? {
                        0x0A => r.pos += 2,
                        0x0B => r.pos += 1,
                        _ => return None,
                    },
                    // SIMD: con dirección, con 16 bytes fijos, con número de carril o sin nada.
                    0xFD => match r.u32()? {
                        0x00..=0x0B | 0x5C | 0x5D => {
                            r.skip_leb()?;
                            r.skip_leb()?;
                        }
                        0x54..=0x5B => {
                            r.skip_leb()?;
                            r.skip_leb()?;
                            r.pos += 1;
                        }
                        0x0C | 0x0D => r.pos += 16,
                        0x15..=0x22 => r.pos += 1,
                        0x0E..=0xFF => {}
                        _ => return None,
                    },
                    _ => return None,
                }
                let bytes = body.get(at..r.pos)?.to_vec();
                if matches!(op, 0x00 | 0x0F | 0x13 | 0x15) { Op::Stop(bytes) } else { Op::Raw(bytes) }
            }
        };
        code.push(Instr { op, at: at as u32 });
    }
    Some(Func { ty, params, locals, code })
}

/// Cuerpo de la función y a dónde fue cada posición del original.
fn encode(f: &Func) -> (Vec<u8>, Vec<(u32, u32)>) {
    let mut groups: Vec<(u32, &ValType)> = Vec::new();
    for ty in &f.locals {
        match groups.last_mut() {
            Some((count, last)) if *last == ty => *count += 1,
            _ => groups.push((1, ty)),
        }
    }
    let mut out = Vec::new();
    write_u32(&mut out, groups.len() as u32);
    for (count, ty) in groups {
        write_u32(&mut out, count);
        out.extend_from_slice(ty);
    }
    let mut moved = Vec::with_capacity(f.code.len());
    for i in &f.code {
        moved.push((i.at, out.len() as u32));
        let (code, arg) = match &i.op {
            Op::Get(x) => (0x20, Some(*x)),
            Op::Set(x) => (0x21, Some(*x)),
            Op::Tee(x) => (0x22, Some(*x)),
            Op::Call(x, tail) => (if *tail { 0x12 } else { 0x10 }, Some(*x)),
            Op::Br(x) => (0x0C, Some(*x)),
            Op::BrIf(x) => (0x0D, Some(*x)),
            Op::BrTable(targets, default) => {
                out.push(0x0E);
                write_u32(&mut out, targets.len() as u32);
                for &t in targets {
                    write_u32(&mut out, t);
                }
                write_u32(&mut out, *default);
                continue;
            }
            Op::Else => (0x05, None),
            Op::End => (0x0B, None),
            Op::Drop => (0x1A, None),
            Op::Const(v) => {
                out.push(0x41);
                write_i32(&mut out, *v);
                continue;
            }
            Op::Block(ty) | Op::Loop(ty) | Op::If(ty) => {
                out.push(match i.op {
                    Op::Block(_) => 0x02,
                    Op::Loop(_) => 0x03,
                    _ => 0x04,
                });
                out.extend_from_slice(ty);
                continue;
            }
            Op::Stop(bytes) | Op::Raw(bytes) => {
                out.extend_from_slice(bytes);
                continue;
            }
        };
        out.push(code);
        if let Some(arg) = arg {
            write_u32(&mut out, arg);
        }
    }
    (out, moved)
}

// ---------------------------------------------------------------------------
// Qué locales se leen después de cada instrucción
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq)]
struct Set(Vec<u64>);

impl Set {
    fn new(len: usize) -> Self {
        Set(vec![0; len.div_ceil(64)])
    }
    fn has(&self, i: u32) -> bool {
        self.0[i as usize / 64] >> (i % 64) & 1 == 1
    }
    fn add(&mut self, i: u32) {
        self.0[i as usize / 64] |= 1 << (i % 64);
    }
    fn remove(&mut self, i: u32) {
        self.0[i as usize / 64] &= !(1 << (i % 64));
    }
    fn join(&mut self, other: &Set) {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a |= b);
    }
    fn meets(&self, other: &Set) -> bool {
        self.0.iter().zip(&other.0).any(|(a, b)| a & b != 0)
    }
    fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.0.len() as u32 * 64).filter(|&i| self.has(i))
    }
}

/// Recorre el código de atrás adelante. `visit` recibe cada posición y los locales que se leen
/// después. Devuelve los que se leen sin haberlos escrito antes, o `None` si la estructura no
/// cuadra.
fn liveness(code: &[Instr], locals: usize, mut visit: impl FnMut(usize, &Set)) -> Option<Set> {
    // A dónde lleva cada salto (el `loop` o el `end`), y el `end` de cada `if` y `else`.
    let mut goes = vec![0usize; code.len()];
    let mut table_goes: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut open: Vec<usize> = Vec::new();
    let mut waiting: Vec<Vec<usize>> = vec![Vec::new()];
    let mut table_waiting: Vec<Vec<(usize, usize)>> = vec![Vec::new()];
    for (i, instr) in code.iter().enumerate() {
        match &instr.op {
            Op::Block(_) | Op::Loop(_) | Op::If(_) => {
                open.push(i);
                waiting.push(if matches!(instr.op, Op::If(_)) { vec![i] } else { Vec::new() });
                table_waiting.push(Vec::new());
            }
            Op::Else => waiting.last_mut()?.push(i),
            Op::Br(d) | Op::BrIf(d) => {
                let depth = open.len().checked_sub(*d as usize)?;
                match depth.checked_sub(1).and_then(|k| open.get(k).copied()) {
                    Some(start) if matches!(code[start].op, Op::Loop(_)) => goes[i] = start,
                    _ => waiting.get_mut(depth)?.push(i),
                }
            }
            Op::BrTable(targets, default) => {
                let mut dests = vec![0usize; targets.len() + 1];
                for (slot, &d) in targets.iter().chain(std::iter::once(default)).enumerate() {
                    let depth = open.len().checked_sub(d as usize)?;
                    match depth.checked_sub(1).and_then(|k| open.get(k).copied()) {
                        Some(start) if matches!(code[start].op, Op::Loop(_)) => dests[slot] = start,
                        _ => table_waiting.get_mut(depth)?.push((i, slot)),
                    }
                }
                table_goes.insert(i, dests);
            }
            Op::End => {
                for w in waiting.pop()? {
                    goes[w] = i;
                }
                for (w, slot) in table_waiting.pop()? {
                    table_goes.get_mut(&w)?[slot] = i;
                }
                open.pop();
            }
            _ => {}
        }
    }

    let mut at: HashMap<usize, Set> = HashMap::new();
    let none = Set::new(locals);
    // Con bucles hacen falta varias vueltas; la última, ya sin cambios, es la que se visita.
    let mut settled = !code.iter().any(|i| matches!(i.op, Op::Loop(_)));
    loop {
        let mut live = none.clone();
        let mut after_else: Vec<Option<Set>> = Vec::new();
        let mut changed = false;
        for (i, instr) in code.iter().enumerate().rev() {
            if settled {
                visit(i, &live);
            }
            match &instr.op {
                Op::Get(x) => live.add(*x),
                Op::Set(x) | Op::Tee(x) => live.remove(*x),
                Op::End => {
                    at.insert(i, live.clone());
                    after_else.push(None);
                }
                Op::Else => {
                    *after_else.last_mut()? = Some(live);
                    live = at.get(&goes[i])?.clone();
                }
                Op::If(_) => {
                    let other = after_else.pop()?;
                    live.join(other.as_ref().unwrap_or(at.get(&goes[i])?));
                }
                Op::Block(_) => {
                    after_else.pop();
                }
                Op::Loop(_) => {
                    after_else.pop();
                    if at.get(&i) != Some(&live) {
                        at.insert(i, live.clone());
                        changed = true;
                    }
                }
                Op::Br(_) => live = at.get(&goes[i]).unwrap_or(&none).clone(),
                Op::BrIf(_) => live.join(at.get(&goes[i]).unwrap_or(&none)),
                Op::BrTable(..) => {
                    live = none.clone();
                    if let Some(dests) = table_goes.get(&i) {
                        for &dest in dests {
                            live.join(at.get(&dest).unwrap_or(&none));
                        }
                    }
                }
                Op::Stop(_) | Op::Call(_, true) => live = none.clone(),
                _ => {}
            }
        }
        if settled {
            return Some(live);
        }
        settled = !changed;
    }
}

// ---------------------------------------------------------------------------
// Pasadas
// ---------------------------------------------------------------------------

fn simplify(f: &mut Func) {
    remove_unreachable(&mut f.code);
    let locals = f.params.len() + f.locals.len();
    loop {
        let before = f.code.len();
        remove_dead_writes(&mut f.code, locals);
        peephole(&mut f.code);
        invert_eqz_if(&mut f.code);
        remove_unused_blocks(&mut f.code);
        if f.code.len() == before {
            return;
        }
    }
}

/// Convierte `i32.eqz; if <ty> A else B end` en `if <ty> B else A end` (ahorra 1 byte y 1 op).
fn invert_eqz_if(code: &mut Vec<Instr>) {
    let mut i = 0;
    while i + 1 < code.len() {
        let is_eqz = matches!(&code[i].op, Op::Raw(b) if b.as_slice() == [0x45]);
        let is_if = matches!(&code[i + 1].op, Op::If(_));
        if is_eqz && is_if {
            let mut depth = 0u32;
            let mut else_pos = None;
            let mut end_pos = None;
            for (j, instr) in code.iter().enumerate().skip(i + 2) {
                match instr.op {
                    Op::Block(_) | Op::Loop(_) | Op::If(_) => depth += 1,
                    Op::Else if depth == 0 && else_pos.is_none() => else_pos = Some(j),
                    Op::End if depth == 0 => {
                        end_pos = Some(j);
                        break;
                    }
                    Op::End => depth -= 1,
                    _ => {}
                }
            }
            if let (Some(e), Some(end)) = (else_pos, end_pos) {
                let then_part: Vec<Instr> = code[i + 2..e].to_vec();
                let else_part: Vec<Instr> = code[e + 1..end].to_vec();
                let if_instr = code[i + 1].clone();
                let else_instr = code[e].clone();
                let end_instr = code[end].clone();
                let mut replacement = Vec::with_capacity(end - i);
                replacement.push(if_instr);
                replacement.extend(else_part);
                replacement.push(else_instr);
                replacement.extend(then_part);
                replacement.push(end_instr);
                code.splice(i..=end, replacement);
                continue;
            }
        }
        i += 1;
    }
}

/// Quita `block ... end` a los que ningún salto apunta, ajustando las profundidades de los saltos
/// que atraviesan un bloque eliminado.
fn remove_unused_blocks(code: &mut Vec<Instr>) {
    let mut open: Vec<(usize, bool, bool)> = Vec::new(); // (start_idx, is_block, targeted)
    let mut drop_at = vec![false; code.len()];
    for (i, instr) in code.iter().enumerate() {
        match &instr.op {
            Op::Block(_) => open.push((i, true, false)),
            Op::Loop(_) | Op::If(_) => open.push((i, false, false)),
            Op::Br(d) | Op::BrIf(d) => {
                if let Some(pos) = open.len().checked_sub(*d as usize + 1) {
                    open[pos].2 = true;
                }
            }
            Op::BrTable(targets, default) => {
                for &d in targets.iter().chain(std::iter::once(default)) {
                    if let Some(pos) = open.len().checked_sub(d as usize + 1) {
                        open[pos].2 = true;
                    }
                }
            }
            Op::End => {
                if let Some((start, is_block, targeted)) = open.pop()
                    && is_block && !targeted
                {
                    drop_at[start] = true;
                    drop_at[i] = true;
                }
            }
            _ => {}
        }
    }
    if !drop_at.iter().any(|&d| d) {
        return;
    }
    let mut frames: Vec<bool> = Vec::new(); // true si el marco abierto será eliminado
    let mut out = Vec::with_capacity(code.len());
    for (i, mut instr) in code.drain(..).enumerate() {
        let drop_this = drop_at[i];
        match &mut instr.op {
            Op::Block(_) | Op::Loop(_) | Op::If(_) => frames.push(drop_this),
            Op::Br(d) | Op::BrIf(d) => {
                if let Some(pos) = frames.len().checked_sub(*d as usize + 1) {
                    let removed = frames[pos + 1..].iter().filter(|&&r| r).count() as u32;
                    *d -= removed;
                }
            }
            Op::BrTable(targets, default) => {
                for d in targets.iter_mut().chain(std::iter::once(default)) {
                    if let Some(pos) = frames.len().checked_sub(*d as usize + 1) {
                        let removed = frames[pos + 1..].iter().filter(|&&r| r).count() as u32;
                        *d -= removed;
                    }
                }
            }
            Op::End => {
                frames.pop();
            }
            _ => {}
        }
        if !drop_this {
            out.push(instr);
        }
    }
    *code = out;
}

/// Quita lo que sigue a un salto sin condición, hasta el final de su bloque.
fn remove_unreachable(code: &mut Vec<Instr>) {
    let mut skipping = None;
    code.retain(|i| {
        if let Some(depth) = &mut skipping {
            match i.op {
                Op::Block(_) | Op::Loop(_) | Op::If(_) => *depth += 1,
                Op::End if *depth > 0 => *depth -= 1,
                Op::End | Op::Else if *depth == 0 => skipping = None,
                _ => {}
            }
            // El `end` o `else` que termina lo inalcanzable se queda.
            return skipping.is_none();
        }
        if matches!(i.op, Op::Br(_) | Op::BrTable(..) | Op::Stop(_) | Op::Call(_, true)) {
            skipping = Some(0u32);
        }
        true
    });
}

/// Un valor que nadie lee después no se guarda.
fn remove_dead_writes(code: &mut Vec<Instr>, locals: usize) {
    let mut dead = Vec::new();
    if liveness(code, locals, |i, live| {
        if let Op::Set(x) | Op::Tee(x) = code[i].op
            && !live.has(x) {
                dead.push(i);
            }
    })
    .is_none()
    {
        return;
    }
    // `dead` va de atrás adelante, así que quitar uno no mueve los que faltan.
    for i in dead {
        match code[i].op {
            Op::Set(_) => code[i].op = Op::Drop,
            _ => {
                code.remove(i);
            }
        }
    }
}

fn peephole(code: &mut Vec<Instr>) {
    let mut out: Vec<Instr> = Vec::with_capacity(code.len());
    for i in code.drain(..) {
        let last = out.last().map(|l| &l.op);
        match (last, &i.op) {
            (Some(Op::Set(a)), Op::Get(b)) if a == b => {
                let a = *a;
                if let Some(prev) = out.last_mut() {
                    prev.op = Op::Tee(a);
                }
            }
            (Some(Op::Tee(a)), Op::Drop) => {
                let a = *a;
                if let Some(prev) = out.last_mut() {
                    prev.op = Op::Set(a);
                }
            }
            (Some(Op::Get(_) | Op::Const(_)), Op::Drop) => {
                out.pop();
            }
            // `i32.const 0; i32.eq` equivale a `i32.eqz` (ahorra 2 bytes).
            (Some(Op::Const(0)), Op::Raw(bytes)) if bytes.as_slice() == [0x46] => {
                if let Some(prev) = out.last_mut() {
                    prev.op = Op::Raw(vec![0x45]);
                }
            }
            // Identidades aritméticas y bit a bit: `+ 0`, `- 0`, `* 1`, `| 0`, `^ 0`, `& -1`.
            (Some(Op::Const(0)), Op::Raw(bytes))
                if matches!(bytes.as_slice(), [0x6A] | [0x6B] | [0x72] | [0x73]) =>
            {
                out.pop();
            }
            (Some(Op::Const(1)), Op::Raw(bytes)) if bytes.as_slice() == [0x6C] => {
                out.pop();
            }
            (Some(Op::Const(-1)), Op::Raw(bytes)) if bytes.as_slice() == [0x71] => {
                out.pop();
            }
            // Guardar una variable en sí misma: aparece al compartir sitio.
            (Some(Op::Get(a)), Op::Set(b)) if a == b => {
                out.pop();
            }
            (Some(Op::Get(a) | Op::Tee(a)), Op::Tee(b)) if a == b => {}
            _ => out.push(i),
        }
    }
    *code = out;
}

/// Da el mismo sitio a locales del mismo tipo que nunca guardan a la vez un valor que se vaya a
/// leer.
fn share_locals(f: &mut Func) {
    let params = f.params.len();
    let types: Vec<ValType> = f.params.iter().chain(&f.locals).cloned().collect();
    let n = types.len();
    // La tabla de conflictos crece con el cuadrado.
    if f.locals.is_empty() || n > 8000 {
        return;
    }

    let mut clash = vec![Set::new(n); n];
    let mut uses = vec![0u32; n];
    let mut copies: Vec<(u32, u32)> = Vec::new();
    let code = &f.code;
    let Some(unwritten) = liveness(code, n, |i, live| match code[i].op {
        Op::Get(x) => {
            if (x as usize) < n {
                uses[x as usize] += 1;
            }
        }
        Op::Set(x) | Op::Tee(x) => {
            let xu = x as usize;
            if xu < n {
                uses[xu] += 1;
                let mut others = live.clone();
                others.remove(x);
                // Tras `x = y` valen lo mismo: pueden compartir sitio mientras no cambie ninguna.
                if let Some(Op::Get(y)) = i.checked_sub(1).map(|p| &code[p].op) {
                    others.remove(*y);
                    copies.push((x, *y));
                }
                clash[xu].join(&others);
            }
        }
        _ => {}
    }) else {
        return;
    };
    // Un parámetro llega con su valor, y un local que se lee sin escribirlo tiene que valer 0.
    for x in unwritten.iter().filter(|&x| x as usize >= params) {
        (0..params as u32).for_each(|p| clash[x as usize].add(p));
    }
    for x in 0..n as u32 {
        let row: Vec<u32> = clash[x as usize].iter().collect();
        row.into_iter().for_each(|y| clash[y as usize].add(x));
    }

    struct Slot {
        ty: ValType,
        members: Set,
        uses: u32,
    }
    let mut slots: Vec<Slot> = Vec::new();
    let mut slot_of: Vec<Option<usize>> = vec![None; n];
    let new_slot = |x: usize, slots: &mut Vec<Slot>| {
        let mut members = Set::new(n);
        members.add(x as u32);
        slots.push(Slot { ty: types[x].clone(), members, uses: uses[x] });
        slots.len() - 1
    };
    for x in 0..params {
        slot_of[x] = Some(new_slot(x, &mut slots));
    }
    let mut order: Vec<usize> = (params..n).filter(|&x| uses[x] > 0).collect();
    order.sort_by_key(|&x| std::cmp::Reverse(uses[x]));
    for x in order {
        let fits = |s: usize, slots: &[Slot]| slots[s].ty == types[x] && !slots[s].members.meets(&clash[x]);
        let friend = copies
            .iter()
            .filter_map(|&(a, b)| if a as usize == x { Some(b) } else if b as usize == x { Some(a) } else { None })
            .filter_map(|y| slot_of[y as usize])
            .find(|&s| fits(s, &slots));
        let slot = friend.or_else(|| (0..slots.len()).find(|&s| fits(s, &slots)));
        let slot = match slot {
            Some(s) => {
                slots[s].members.add(x as u32);
                slots[s].uses += uses[x];
                s
            }
            None => new_slot(x, &mut slots),
        };
        slot_of[x] = Some(slot);
    }

    // Los del mismo tipo van seguidos, porque así se declaran juntos; antes, los más usados.
    let mut total: HashMap<&ValType, u32> = HashMap::new();
    for s in &slots[params..] {
        *total.entry(&s.ty).or_default() += s.uses;
    }
    let mut sorted: Vec<usize> = (params..slots.len()).collect();
    sorted.sort_by_key(|&s| (std::cmp::Reverse((total[&slots[s].ty], &slots[s].ty)), std::cmp::Reverse(slots[s].uses)));
    let mut number: Vec<u32> = (0..slots.len() as u32).collect();
    for (k, &s) in sorted.iter().enumerate() {
        number[s] = (params + k) as u32;
    }
    if f.code.iter().any(|i| matches!(i.op, Op::Get(x) | Op::Set(x) | Op::Tee(x) if slot_of.get(x as usize).and_then(|s| *s).is_none())) {
        return;
    }
    f.locals = sorted.iter().map(|&s| slots[s].ty.clone()).collect();
    for i in &mut f.code {
        if let Op::Get(x) | Op::Set(x) | Op::Tee(x) = &mut i.op
            && let Some(Some(slot)) = slot_of.get(*x as usize) {
                *x = number[*slot];
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liveness_ignores_malformed_control_flow_without_panic() {
        let bad = vec![
            Instr { op: Op::Br(5), at: 0 },
            Instr { op: Op::Else, at: 0 },
            Instr { op: Op::End, at: 0 },
        ];
        assert!(liveness(&bad, 1, |_, _| {}).is_none());
    }

    #[test]
    fn decode_and_encode_gc_ref_types_and_blocktype() {
        // 1 local group: 2 x (ref null 5)
        // block (result (ref null 5))
        //   local.get 0
        //   ref.is_null
        //   drop
        //   local.get 1
        // end
        // end
        let body = [
            0x01, 0x02, 0x63, 0x05,
            0x02, 0x63, 0x05,
            0x20, 0x00,
            0xD1,
            0x1A,
            0x20, 0x01,
            0x0B,
            0x0B,
        ];
        let params = parse_val_types(&[0x63, 0x05]).unwrap();
        let f = decode(10, params.clone(), &body).unwrap();
        assert_eq!(f.params, vec![vec![0x63, 0x05]]);
        assert_eq!(f.locals, vec![vec![0x63, 0x05], vec![0x63, 0x05]]);
        assert_eq!(f.code[0].op, Op::Block(vec![0x63, 0x05]));
        let (encoded, _) = encode(&f);
        assert_eq!(encoded, body);
    }

    #[test]
    fn br_table_liveness_and_unreachable() {
        // block
        //   block
        //     local.get 0
        //     br_table 0 1
        //     local.get 1   ;; inalcanzable
        //     drop
        //   end
        //   local.get 2     ;; alcanzado por target 0
        //   drop
        // end
        // local.get 3       ;; alcanzado por default 1
        // drop
        // end
        let mut f = Func {
            ty: 0,
            params: vec![vec![0x7F], vec![0x7F], vec![0x7F], vec![0x7F]],
            locals: vec![],
            code: vec![
                Instr { op: Op::Block(vec![0x40]), at: 0 },
                Instr { op: Op::Block(vec![0x40]), at: 1 },
                Instr { op: Op::Get(0), at: 2 },
                Instr { op: Op::BrTable(vec![0], 1), at: 3 },
                Instr { op: Op::Get(1), at: 4 },
                Instr { op: Op::Drop, at: 5 },
                Instr { op: Op::End, at: 6 },
                Instr { op: Op::Get(2), at: 7 },
                Instr { op: Op::Drop, at: 8 },
                Instr { op: Op::End, at: 9 },
                Instr { op: Op::Get(3), at: 10 },
                Instr { op: Op::Drop, at: 11 },
                Instr { op: Op::End, at: 12 },
            ],
        };
        let unwritten = liveness(&f.code, 4, |_, _| {}).unwrap();
        assert!(unwritten.has(0));
        assert!(unwritten.has(2));
        assert!(unwritten.has(3));
        remove_unreachable(&mut f.code);
        assert!(!f.code.iter().any(|i| i.op == Op::Get(1)));
    }

    #[test]
    fn share_locals_merges_same_ref_type_only() {
        // local 0: ref null 3 (used early)
        // local 1: ref null 3 (used after local 0 dies -> should share)
        // local 2: ref null 4 (different type -> must NOT share)
        let mut f = Func {
            ty: 0,
            params: vec![],
            locals: vec![vec![0x63, 0x03], vec![0x63, 0x03], vec![0x63, 0x04]],
            code: vec![
                Instr { op: Op::Raw(vec![0xD0, 0x03]), at: 0 },
                Instr { op: Op::Set(0), at: 1 },
                Instr { op: Op::Get(0), at: 2 },
                Instr { op: Op::Drop, at: 3 },
                Instr { op: Op::Raw(vec![0xD0, 0x03]), at: 4 },
                Instr { op: Op::Set(1), at: 5 },
                Instr { op: Op::Get(1), at: 6 },
                Instr { op: Op::Drop, at: 7 },
                Instr { op: Op::Raw(vec![0xD0, 0x04]), at: 8 },
                Instr { op: Op::Set(2), at: 9 },
                Instr { op: Op::Get(2), at: 10 },
                Instr { op: Op::Drop, at: 11 },
                Instr { op: Op::End, at: 12 },
            ],
        };
        share_locals(&mut f);
        assert_eq!(f.locals.len(), 2);
        assert!(f.locals.contains(&vec![0x63, 0x03]));
        assert!(f.locals.contains(&vec![0x63, 0x04]));
    }

    #[test]
    fn peephole_drops_arith_identities() {
        let mut code = vec![
            Instr { op: Op::Get(0), at: 0 },
            Instr { op: Op::Const(0), at: 1 },
            Instr { op: Op::Raw(vec![0x6A]), at: 2 }, // i32.add
            Instr { op: Op::Const(0), at: 3 },
            Instr { op: Op::Raw(vec![0x6B]), at: 4 }, // i32.sub
            Instr { op: Op::Const(1), at: 5 },
            Instr { op: Op::Raw(vec![0x6C]), at: 6 }, // i32.mul
            Instr { op: Op::End, at: 7 },
        ];
        peephole(&mut code);
        assert_eq!(code.len(), 2);
        assert_eq!(code[0].op, Op::Get(0));
        assert_eq!(code[1].op, Op::End);
    }
}
