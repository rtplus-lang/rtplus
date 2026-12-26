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

/// Una función: su firma, sus locales sin los parámetros y sus instrucciones.
struct Func {
    ty: u32,
    params: Vec<u8>,
    locals: Vec<u8>,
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
    /// `return`, `unreachable` y `return_call_indirect`: lo que sigue no se ejecuta.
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

/// `types` son las firmas (parámetros y resultado), `funcs` la firma y el cuerpo de cada función,
/// y `roots` las que se llaman desde fuera o por la tabla. Los números de `roots` y de las
/// llamadas cuentan antes los `imports`.
pub fn shrink(types: &[(Vec<u8>, Vec<u8>)], funcs: &[(u32, Vec<u8>)], imports: u32, roots: &[u32]) -> Option<Shrunk> {
    let mut decoded = Vec::with_capacity(funcs.len());
    for (ty, body) in funcs {
        let mut f = decode(*ty, types[*ty as usize].0.clone(), body)?;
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
                if let Op::Call(to, _) = &mut i.op {
                    if *to >= imports {
                        *to = target[(*to - imports) as usize] as u32 + imports;
                    }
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

fn decode(ty: u32, params: Vec<u8>, body: &[u8]) -> Option<Func> {
    let mut r = Reader { bytes: body, pos: 0 };
    let mut locals = Vec::new();
    for _ in 0..r.u32()? {
        let count = r.u32()? as usize;
        let ty = r.byte()?;
        locals.resize(locals.len() + count, ty);
    }
    let mut code = Vec::new();
    while r.pos < body.len() {
        let at = r.pos;
        let op = r.byte()?;
        let op = match op {
            0x02..=0x04 => {
                let from = r.pos;
                r.skip_leb()?;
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
            0x10 | 0x12 => Op::Call(r.u32()?, op == 0x12),
            0x1A => Op::Drop,
            0x20 => Op::Get(r.u32()?),
            0x21 => Op::Set(r.u32()?),
            0x22 => Op::Tee(r.u32()?),
            0x41 => Op::Const(r.leb(true)? as i32),
            _ => {
                match op {
                    0x00 | 0x01 | 0x0F | 0x1B | 0x45..=0xC4 => {}
                    0x23 | 0x24 | 0x42 | 0x3F | 0x40 => r.skip_leb()?,
                    0x11 | 0x13 | 0x28..=0x3E => {
                        r.skip_leb()?;
                        r.skip_leb()?;
                    }
                    0x43 => r.pos += 4,
                    0x44 => r.pos += 8,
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
                if matches!(op, 0x00 | 0x0F | 0x13) { Op::Stop(bytes) } else { Op::Raw(bytes) }
            }
        };
        code.push(Instr { op, at: at as u32 });
    }
    Some(Func { ty, params, locals, code })
}

/// Cuerpo de la función y a dónde fue cada posición del original.
fn encode(f: &Func) -> (Vec<u8>, Vec<(u32, u32)>) {
    let mut groups: Vec<(u32, u8)> = Vec::new();
    for &ty in &f.locals {
        match groups.last_mut() {
            Some((count, last)) if *last == ty => *count += 1,
            _ => groups.push((1, ty)),
        }
    }
    let mut out = Vec::new();
    write_u32(&mut out, groups.len() as u32);
    for (count, ty) in groups {
        write_u32(&mut out, count);
        out.push(ty);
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
    let mut open: Vec<usize> = Vec::new();
    let mut waiting: Vec<Vec<usize>> = vec![Vec::new()];
    for (i, instr) in code.iter().enumerate() {
        match &instr.op {
            Op::Block(_) | Op::Loop(_) | Op::If(_) => {
                open.push(i);
                waiting.push(if matches!(instr.op, Op::If(_)) { vec![i] } else { Vec::new() });
            }
            Op::Else => waiting.last_mut()?.push(i),
            Op::Br(d) | Op::BrIf(d) => {
                let depth = open.len().checked_sub(*d as usize)?;
                match depth.checked_sub(1).and_then(|k| open.get(k).copied()) {
                    Some(start) if matches!(code[start].op, Op::Loop(_)) => goes[i] = start,
                    _ => waiting.get_mut(depth)?.push(i),
                }
            }
            Op::End => {
                for w in waiting.pop()? {
                    goes[w] = i;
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
        if f.code.len() == before {
            return;
        }
    }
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
        if matches!(i.op, Op::Br(_) | Op::Stop(_) | Op::Call(_, true)) {
            skipping = Some(0u32);
        }
        true
    });
}

/// Un valor que nadie lee después no se guarda.
fn remove_dead_writes(code: &mut Vec<Instr>, locals: usize) {
    let mut dead = Vec::new();
    if liveness(code, locals, |i, live| {
        if let Op::Set(x) | Op::Tee(x) = code[i].op {
            if !live.has(x) {
                dead.push(i);
            }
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
    let types: Vec<u8> = f.params.iter().chain(&f.locals).copied().collect();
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
        ty: u8,
        members: Set,
        uses: u32,
    }
    let mut slots: Vec<Slot> = Vec::new();
    let mut slot_of: Vec<Option<usize>> = vec![None; n];
    let new_slot = |x: usize, slots: &mut Vec<Slot>| {
        let mut members = Set::new(n);
        members.add(x as u32);
        slots.push(Slot { ty: types[x], members, uses: uses[x] });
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
    let mut total: HashMap<u8, u32> = HashMap::new();
    for s in &slots[params..] {
        *total.entry(s.ty).or_default() += s.uses;
    }
    let mut sorted: Vec<usize> = (params..slots.len()).collect();
    sorted.sort_by_key(|&s| (std::cmp::Reverse((total[&slots[s].ty], slots[s].ty)), std::cmp::Reverse(slots[s].uses)));
    let mut number: Vec<u32> = (0..slots.len() as u32).collect();
    for (k, &s) in sorted.iter().enumerate() {
        number[s] = (params + k) as u32;
    }
    if f.code.iter().any(|i| matches!(i.op, Op::Get(x) | Op::Set(x) | Op::Tee(x) if slot_of.get(x as usize).and_then(|s| *s).is_none())) {
        return;
    }
    f.locals = sorted.iter().map(|&s| slots[s].ty).collect();
    for i in &mut f.code {
        if let Op::Get(x) | Op::Set(x) | Op::Tee(x) = &mut i.op {
            if let Some(Some(slot)) = slot_of.get(*x as usize) {
                *x = number[*slot];
            }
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
}
