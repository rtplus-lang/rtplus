//! Ensamblador mínimo para el código auxiliar del `.wasm`.

use crate::codegen::leb128::*;

#[derive(Default)]
pub struct Asm(pub Vec<u8>);

impl Asm {
    pub fn new(locals: u32) -> Self {
        let mut a = Self::default();
        write_u32(&mut a.0, 1);
        write_u32(&mut a.0, locals);
        a.0.push(0x7F);
        a
    }
    /// Como `new`, con `vectors` locales `v128` detrás de las `i32`.
    pub fn with_v128(locals: u32, vectors: u32) -> Self {
        let mut a = Self::default();
        write_u32(&mut a.0, 2);
        write_u32(&mut a.0, locals);
        a.0.push(0x7F);
        write_u32(&mut a.0, vectors);
        a.0.push(0x7B);
        a
    }
    pub fn op(&mut self, code: u8) -> &mut Self {
        self.0.push(code);
        self
    }
    pub fn idx(&mut self, code: u8, i: u32) -> &mut Self {
        self.0.push(code);
        write_u32(&mut self.0, i);
        self
    }
    pub fn get(&mut self, l: u32) -> &mut Self {
        self.idx(0x20, l)
    }
    pub fn set(&mut self, l: u32) -> &mut Self {
        self.idx(0x21, l)
    }
    pub fn tee(&mut self, l: u32) -> &mut Self {
        self.idx(0x22, l)
    }
    pub fn gget(&mut self, g: u32) -> &mut Self {
        self.idx(0x23, g)
    }
    pub fn gset(&mut self, g: u32) -> &mut Self {
        self.idx(0x24, g)
    }
    pub fn call(&mut self, f: u32) -> &mut Self {
        self.idx(0x10, f)
    }
    pub fn num(&mut self, v: i32) -> &mut Self {
        self.0.push(0x41);
        write_i32(&mut self.0, v);
        self
    }
    pub fn mem(&mut self, code: u8, offset: u32) -> &mut Self {
        self.0.push(code);
        write_u32(&mut self.0, 0); // sin exigir alineación
        write_u32(&mut self.0, offset);
        self
    }
    pub fn load(&mut self, offset: u32) -> &mut Self {
        self.mem(0x28, offset)
    }
    pub fn store(&mut self, offset: u32) -> &mut Self {
        self.mem(0x36, offset)
    }
    pub fn add(&mut self) -> &mut Self {
        self.op(0x6A)
    }
    pub fn sub(&mut self) -> &mut Self {
        self.op(0x6B)
    }
    pub fn block(&mut self) -> &mut Self {
        self.op(0x02).op(0x40)
    }
    pub fn loop_(&mut self) -> &mut Self {
        self.op(0x03).op(0x40)
    }
    pub fn if_(&mut self) -> &mut Self {
        self.op(0x04).op(0x40)
    }
    pub fn else_(&mut self) -> &mut Self {
        self.op(0x05)
    }
    pub fn end(&mut self) -> &mut Self {
        self.op(0x0B)
    }
    pub fn br(&mut self, d: u32) -> &mut Self {
        self.idx(0x0C, d)
    }
    pub fn br_if(&mut self, d: u32) -> &mut Self {
        self.idx(0x0D, d)
    }
    /// Comparaciones sin signo: las direcciones pasan de 2 GB.
    pub fn lt(&mut self) -> &mut Self {
        self.op(0x49)
    }
    pub fn gt(&mut self) -> &mut Self {
        self.op(0x4B)
    }
    pub fn ge(&mut self) -> &mut Self {
        self.op(0x4F)
    }
    pub fn eqz(&mut self) -> &mut Self {
        self.op(0x45)
    }
    /// Instrucción vectorial sin operandos.
    pub fn simd(&mut self, code: u32) -> &mut Self {
        self.idx(0xFD, code)
    }
    pub fn load128(&mut self, offset: u32) -> &mut Self {
        self.simd(0x00).idx(0x00, offset)
    }
    pub fn store128(&mut self, offset: u32) -> &mut Self {
        self.simd(0x0B).idx(0x00, offset)
    }
}
