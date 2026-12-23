//! Copiar, comparar y buscar bytes con las instrucciones que permiten las opciones.
//!
//! Con `simd`, las funciones trabajan de 16 en 16 bytes. Nunca leen fuera del texto: el último
//! grupo se alinea con el final y repite bytes ya vistos.

use crate::codegen::asm::Asm;

/// Características de WebAssembly que puede usar el código auxiliar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    /// `memory.copy` y `memory.fill`.
    pub bulk_memory: bool,
    /// Vectores de 128 bits.
    pub simd: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self { bulk_memory: true, simd: false }
    }
}

const I8X16_SPLAT: u32 = 0x0F;
const I8X16_EQ: u32 = 0x23;
const I8X16_NE: u32 = 0x24;
const V128_AND: u32 = 0x4E;
const V128_ANY_TRUE: u32 = 0x53;
const I8X16_BITMASK: u32 = 0x64;

impl Asm {
    /// `x = x + n`
    fn step(&mut self, x: u32, n: i32) -> &mut Self {
        self.get(x).num(n).add().set(x)
    }

    /// Copia `n` bytes de `src` a `dst`; gasta los tres. Si los tramos se pisan, `dst` debe ir
    /// delante de `src`.
    fn copy(&mut self, dst: u32, src: u32, n: u32, f: Features) -> &mut Self {
        if f.bulk_memory {
            return self.get(dst).get(src).get(n).op(0xFC).op(0x0A).op(0x00).op(0x00);
        }
        for size in [16, 8, 1] {
            if size == 16 && !f.simd {
                continue;
            }
            self.block().loop_();
            self.get(n).num(size).lt().br_if(1);
            self.get(dst).get(src);
            match size {
                16 => self.load128(0).store128(0),
                8 => self.mem(0x29, 0).mem(0x37, 0),
                _ => self.mem(0x2D, 0).mem(0x3A, 0),
            };
            self.step(dst, size).step(src, size).step(n, -size).br(0);
            self.end().end();
        }
        self
    }

    /// Compara `n` bytes desde `p + 4` y `q + 4`. Si difieren salta a la etiqueta `out`; si no,
    /// sigue. Gasta `i`.
    fn compare(&mut self, p: u32, q: u32, n: u32, i: u32, out: u32) -> &mut Self {
        self.num(0).set(i);
        self.get(n).num(16).ge().if_();
        self.block().loop_();
        self.get(p).get(i).add().load128(4).get(q).get(i).add().load128(4);
        self.simd(I8X16_NE).simd(V128_ANY_TRUE).br_if(out + 3);
        self.step(i, 16).get(i).get(n).op(0x46).br_if(1);
        // i = min(i, n - 16)
        self.get(i).get(n).num(16).sub().get(i).get(n).num(16).sub().lt().op(0x1B).set(i);
        self.br(0).end().end();
        self.else_().block().loop_();
        self.get(i).get(n).ge().br_if(1);
        self.get(p).get(i).add().mem(0x2D, 4).get(q).get(i).add().mem(0x2D, 4);
        self.op(0x47).br_if(out + 3);
        self.step(i, 1).br(0);
        self.end().end().end()
    }
}

/// `__rt_memcpy(dst, src, len)`, para tramos que no se pisan.
pub fn body_memcpy(f: Features) -> Vec<u8> {
    let mut a = Asm::new(0);
    a.copy(0, 1, 2, f).end();
    a.0
}

/// `__rt_list_remove_4` o `__rt_list_remove_8`: quita el elemento `idx` si existe.
pub fn body_list_remove(elem_bytes: i32, f: Features) -> Vec<u8> {
    let (list, idx, len, dst, src) = (0, 1, 2, 3, 4);
    let mut a = Asm::new(3);
    a.get(idx).get(list).load(0).tee(len).ge().if_().op(0x0F).end();
    a.get(list).get(len).num(1).sub().tee(len).store(0);
    a.get(list).load(8).get(idx).num(elem_bytes).op(0x6C).add().tee(dst);
    a.num(elem_bytes).add().set(src);
    // len pasa a ser los bytes que van detrás
    a.get(len).get(idx).sub().num(elem_bytes).op(0x6C).set(len);
    a.copy(dst, src, len, f).end();
    a.0
}

/// `__rt_str_eq(a, b) -> i32`, con SIMD.
pub fn body_str_eq() -> Vec<u8> {
    let (p, q, n, i) = (0, 1, 2, 3);
    let mut a = Asm::new(2);
    a.get(p).get(q).op(0x46).if_().num(1).op(0x0F).end();
    a.block();
    a.get(p).load(0).tee(n).get(q).load(0).op(0x47).br_if(0);
    a.compare(p, q, n, i, 0).num(1).op(0x0F).end();
    a.num(0).end();
    a.0
}

/// `__rt_str_starts_with(s, pre) -> i32`, con SIMD.
pub fn body_str_starts_with() -> Vec<u8> {
    let (s, pre, n, i) = (0, 1, 2, 3);
    let mut a = Asm::new(2);
    a.block();
    a.get(pre).load(0).tee(n).get(s).load(0).gt().br_if(0);
    a.compare(s, pre, n, i, 0).num(1).op(0x0F).end();
    a.num(0).end();
    a.0
}

/// `__rt_str_index_of(hay, needle) -> i32`, con SIMD. Mira 16 posiciones a la vez y solo compara
/// entero el texto donde coinciden el primer byte y el último.
pub fn body_str_index_of() -> Vec<u8> {
    let (hay, needle, n, limit, i, at, j, mask, first, last) = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
    let mut a = Asm::with_v128(6, 2);
    a.get(needle).load(0).tee(n).eqz().if_().num(0).op(0x0F).end();
    a.get(n).get(hay).load(0).gt().if_().num(-1).op(0x0F).end();
    // Última posición donde cabe `needle`.
    a.get(hay).load(0).get(n).sub().set(limit);
    a.get(limit).num(15).lt().if_();

    // Menos de 16 posiciones: una por una.
    a.loop_();
    a.block();
    a.get(hay).get(i).add().tee(at).mem(0x2D, 4).get(needle).mem(0x2D, 4).op(0x47).br_if(0);
    a.compare(at, needle, n, j, 0).get(i).op(0x0F).end();
    a.step(i, 1).get(i).get(limit).op(0x4D).br_if(0);
    a.end();

    a.else_();
    a.get(needle).mem(0x2D, 4).simd(I8X16_SPLAT).set(first);
    a.get(needle).get(n).add().mem(0x2D, 3).simd(I8X16_SPLAT).set(last);
    a.loop_();
    a.get(hay).get(i).add().tee(at).load128(4).get(first).simd(I8X16_EQ);
    a.get(at).get(n).add().load128(3).get(last).simd(I8X16_EQ);
    a.simd(V128_AND).simd(I8X16_BITMASK).set(mask);
    a.block().loop_();
    a.get(mask).eqz().br_if(1);
    a.block();
    a.get(hay).get(i).get(mask).op(0x68).add().add().set(at);
    a.compare(at, needle, n, j, 0).get(at).get(hay).sub().op(0x0F).end();
    // Quita la posición más baja.
    a.get(mask).get(mask).num(1).sub().op(0x71).set(mask).br(0);
    a.end().end();
    // Las 16 siguientes; las últimas acaban justo en `limit`.
    a.step(i, 16).get(i).get(limit).op(0x4D).if_();
    a.get(i).get(limit).num(15).sub().get(i).get(limit).num(15).sub().lt().op(0x1B).set(i).br(1);
    a.end().end().end();
    a.num(-1).end();
    a.0
}
