//! Recolector de la memoria lineal para el target `wasm`.
//!
//! Marca y barrido sin mover nada. Es conservador: toda palabra que coincide con el
//! inicio de un bloque lo mantiene vivo, así que no necesita conocer los tipos.
//!
//! Solo lo llama el puente `.mjs`, en una microtarea: entonces no hay ninguna función
//! WASM a medias y no hace falta mirar la pila. Quien use el `.wasm` sin el puente
//! reserva memoria igual que siempre y nunca libera.
//!
//! Bloque: `[u32 tamaño, cabecera incluida][u32 estado][datos...]`, en múltiplos de 8.
//! Un tramo libre de 16 bytes o más guarda en `+8` el siguiente de su lista.

use crate::codegen::leb128::*;
use crate::codegen::wasm_binary::OOM_MSG;

/// Desde este tamaño, un tramo libre va a la lista de los grandes.
const BIG_RUN: i32 = 8192;
/// Desde este tamaño, una reserva busca solo entre los tramos grandes.
const BIG_ALLOC: i32 = 1024;
/// Desde este tamaño compensa `memory.fill`, que es una llamada al navegador.
const FILL_FROM: i32 = 128;
/// Memoria nueva mínima entre dos limpiezas.
const MIN_LIMIT: i32 = 4 << 20;

const FREE: i32 = 0;
const USED: i32 = 1;
const MARKED: i32 = 2;

/// Globales `i32` mutables del recolector, seguidas a partir de `base`.
pub const GLOBAL_COUNT: u32 = 8;

#[derive(Debug, Clone, Copy)]
pub struct GcLayout {
    /// Final del montón: `__rt_heap_ptr`.
    pub top: u32,
    pub base: u32,
    /// Inicio del montón, alineado a 8.
    pub start: i32,
    /// Tope de la memoria, en bytes.
    pub max: u32,
    /// Import `__rt_trap`, para avisar de que se llegó al tope.
    pub trap: Option<u32>,
}

impl GcLayout {
    /// Hasta dónde puede crecer el montón. La cuarta parte que falta es para el mapa de bits
    /// y la pila de la limpieza: sin ella, una memoria llena no se podría limpiar.
    fn top_limit(self) -> i32 {
        (self.max / 4 * 3) as i32
    }
    /// Tramo del que se reserva ahora: `[cur, end)`.
    fn cur(self) -> u32 {
        self.base
    }
    fn end(self) -> u32 {
        self.base + 1
    }
    fn small(self) -> u32 {
        self.base + 2
    }
    fn big(self) -> u32 {
        self.base + 3
    }
    /// Bytes reservados desde la última limpieza.
    fn fresh(self) -> u32 {
        self.base + 4
    }
    pub fn limit(self) -> u32 {
        self.base + 5
    }
    /// Mapa de bits temporal: un bit por cada posición donde empieza un bloque sin marcar.
    fn bitmap(self) -> u32 {
        self.base + 6
    }
    fn stack(self) -> u32 {
        self.base + 7
    }

    /// Valor inicial de cada global, en orden.
    pub fn global_inits(self) -> [i32; GLOBAL_COUNT as usize] {
        [0, 0, 0, 0, 0, MIN_LIMIT, 0, 0]
    }
}

#[derive(Default)]
struct Asm(Vec<u8>);

impl Asm {
    fn new(locals: u32) -> Self {
        let mut a = Self::default();
        write_u32(&mut a.0, 1);
        write_u32(&mut a.0, locals);
        a.0.push(0x7F);
        a
    }
    fn op(&mut self, code: u8) -> &mut Self {
        self.0.push(code);
        self
    }
    fn idx(&mut self, code: u8, i: u32) -> &mut Self {
        self.0.push(code);
        write_u32(&mut self.0, i);
        self
    }
    fn get(&mut self, l: u32) -> &mut Self {
        self.idx(0x20, l)
    }
    fn set(&mut self, l: u32) -> &mut Self {
        self.idx(0x21, l)
    }
    fn tee(&mut self, l: u32) -> &mut Self {
        self.idx(0x22, l)
    }
    fn gget(&mut self, g: u32) -> &mut Self {
        self.idx(0x23, g)
    }
    fn gset(&mut self, g: u32) -> &mut Self {
        self.idx(0x24, g)
    }
    fn call(&mut self, f: u32) -> &mut Self {
        self.idx(0x10, f)
    }
    fn num(&mut self, v: i32) -> &mut Self {
        self.0.push(0x41);
        write_i32(&mut self.0, v);
        self
    }
    fn mem(&mut self, code: u8, offset: u32) -> &mut Self {
        self.0.push(code);
        write_u32(&mut self.0, 0); // sin exigir alineación
        write_u32(&mut self.0, offset);
        self
    }
    fn load(&mut self, offset: u32) -> &mut Self {
        self.mem(0x28, offset)
    }
    fn store(&mut self, offset: u32) -> &mut Self {
        self.mem(0x36, offset)
    }
    fn add(&mut self) -> &mut Self {
        self.op(0x6A)
    }
    fn sub(&mut self) -> &mut Self {
        self.op(0x6B)
    }
    fn block(&mut self) -> &mut Self {
        self.op(0x02).op(0x40)
    }
    fn loop_(&mut self) -> &mut Self {
        self.op(0x03).op(0x40)
    }
    fn if_(&mut self) -> &mut Self {
        self.op(0x04).op(0x40)
    }
    fn else_(&mut self) -> &mut Self {
        self.op(0x05)
    }
    fn end(&mut self) -> &mut Self {
        self.op(0x0B)
    }
    fn br(&mut self, d: u32) -> &mut Self {
        self.idx(0x0C, d)
    }
    fn br_if(&mut self, d: u32) -> &mut Self {
        self.idx(0x0D, d)
    }
    /// Comparaciones sin signo: las direcciones pasan de 2 GB.
    fn lt(&mut self) -> &mut Self {
        self.op(0x49)
    }
    fn gt(&mut self) -> &mut Self {
        self.op(0x4B)
    }
    fn ge(&mut self) -> &mut Self {
        self.op(0x4F)
    }
    fn eqz(&mut self) -> &mut Self {
        self.op(0x45)
    }

    /// Pone a cero desde `from`, que puede avanzar, hasta `to`. En los bloques pequeños, que son
    /// casi todos, el bucle tarda menos que `memory.fill`.
    fn zero(&mut self, from: u32, to: u32) -> &mut Self {
        self.get(to).get(from).sub().num(FILL_FROM).gt().if_();
        self.get(from).num(0).get(to).get(from).sub().op(0xFC).op(0x0B).op(0x00);
        self.else_().block().loop_();
        self.get(from).get(to).ge().br_if(1);
        self.get(from).op(0x42).op(0x00).mem(0x37, 0);
        self.get(from).num(8).add().set(from).br(0);
        self.end().end().end()
    }

    /// Detiene el programa por falta de memoria. La próxima limpieza será obligatoria.
    fn out_of_memory(&mut self, g: GcLayout) -> &mut Self {
        self.num(i32::MIN).gset(g.fresh());
        self.0.extend(out_of_memory(g.trap));
        self
    }

    /// Cierra lo que sobra del tramo actual como bloque libre.
    fn seal(&mut self, g: GcLayout) -> &mut Self {
        self.gget(g.cur()).gget(g.end()).lt().if_();
        self.gget(g.cur()).gget(g.end()).gget(g.cur()).sub().store(0);
        self.gget(g.cur()).num(FREE).store(4);
        self.end()
    }
}

/// Instrucciones que avisan al puente, si lo hay, y detienen el programa.
pub fn out_of_memory(trap: Option<u32>) -> Vec<u8> {
    let mut a = Asm::default();
    if let Some(f) = trap {
        a.num(OOM_MSG).num(0).num(0).call(f);
    }
    a.op(0x00);
    a.0
}

/// `__rt_mem_ensure(end)`: crece hasta que la memoria llegue a `end`, o se detiene.
pub fn body_ensure(g: GcLayout) -> Vec<u8> {
    // local 1 = páginas necesarias
    let mut a = Asm::new(1);
    a.get(0).num(1).sub().num(16).op(0x76).num(1).add().tee(1);
    a.op(0x3F).op(0x00).gt().if_();
    a.get(1).op(0x3F).op(0x00).sub().op(0x40).op(0x00);
    a.num(-1).op(0x46).if_().out_of_memory(g).end();
    a.end().end();
    a.0
}

/// `__rt_alloc(size) -> ptr`, con los datos a cero.
pub fn body_alloc(g: GcLayout, fn_ensure: u32) -> Vec<u8> {
    let (size, p, q) = (0, 1, 2);
    let mut a = Asm::new(2);
    // size = redondeo a 8 + cabecera
    a.get(size).num(15).add().num(-8).op(0x71).set(size);
    a.gget(g.fresh()).get(size).add().gset(g.fresh());

    a.block(); // 'hecho: sale con p asignado
    a.loop_();
    // ¿Cabe en el tramo actual?
    a.gget(g.end()).gget(g.cur()).sub().get(size).ge().if_();
    a.gget(g.cur()).tee(p).get(size).add().gset(g.cur()).br(2);
    a.end();
    a.get(size).num(BIG_ALLOC).gt().if_();
    // Grande: se corta del final de un tramo grande, que sigue en su lista.
    a.gget(g.big()).set(q);
    a.block().loop_();
    a.get(q).eqz().br_if(1);
    a.get(q).load(0).get(size).num(16).add().ge().if_();
    a.get(q).get(q).load(0).get(size).sub().tee(p).store(0);
    a.get(q).get(p).add().set(p).br(5);
    a.end();
    a.get(q).load(8).set(q).br(0);
    a.end().end();
    a.else_();
    // Pequeña: se pasa al siguiente tramo libre.
    a.seal(g);
    a.gget(g.small()).tee(q).if_();
    a.get(q).load(8).gset(g.small());
    a.else_();
    a.gget(g.big()).tee(q).if_();
    a.get(q).load(8).gset(g.big());
    a.end().end();
    a.get(q).gset(g.cur());
    a.get(q).if_();
    a.get(q).get(q).load(0).add().gset(g.end()).br(2);
    a.end();
    a.num(0).gset(g.end());
    a.end();
    // No hay hueco: se amplía el montón.
    a.gget(g.top).tee(p).get(size).add().tee(q);
    a.get(p).lt().get(q).num(g.top_limit()).gt().op(0x72).if_().out_of_memory(g).end();
    a.get(q).call(fn_ensure);
    a.get(q).gset(g.top);
    a.end().end();

    a.get(p).get(size).store(0);
    a.get(p).num(USED).store(4);
    // size pasa a ser el final del bloque; q recorre los datos
    a.get(p).get(size).add().set(size);
    a.get(p).num(8).add().tee(p).set(q);
    a.zero(q, size);
    a.get(p).end();
    a.0
}

/// `__rt_gc_due() -> i32`: 1 si ya se reservó bastante como para limpiar.
pub fn body_due(g: GcLayout) -> Vec<u8> {
    let mut a = Asm::new(0);
    a.gget(g.fresh()).gget(g.limit()).gt().end();
    a.0
}

/// `__rt_gc_begin()`: prepara el mapa de bits y la pila detrás del montón, y marca
/// las raíces propias: datos estáticos, Command Buffer y globales de `roots`.
pub fn body_begin(g: GcLayout, fn_ensure: u32, fn_mark: u32, roots: &[u32], static_base: i32) -> Vec<u8> {
    let (q, n, i, bits) = (0, 1, 2, 3);
    let mut a = Asm::new(4);
    a.seal(g);
    a.num(0).gset(g.cur()).num(0).gset(g.end());
    // bitmap = [top, stack), con un bit por cada 8 bytes de montón
    a.gget(g.top).tee(q).gset(g.bitmap());
    a.get(q).gget(g.top).num(g.start).sub().num(6).op(0x76).add();
    a.num(15).add().num(-8).op(0x71).tee(i).gset(g.stack());
    a.get(i).call(fn_ensure);
    a.zero(q, i);
    // Un bit por bloque usado; n los cuenta para saber cuánta pila hace falta.
    a.num(g.start).set(q);
    a.block().loop_();
    a.get(q).gget(g.top).ge().br_if(1);
    a.get(q).load(4).if_();
    a.get(n).num(1).add().set(n);
    a.get(q).num(g.start).sub().num(3).op(0x76).set(i);
    a.gget(g.bitmap()).get(i).num(3).op(0x76).add().tee(bits);
    a.get(bits).mem(0x2D, 0).num(1).get(i).num(7).op(0x71).op(0x74).op(0x72).mem(0x3A, 0);
    a.end();
    a.get(q).get(q).load(0).add().set(q).br(0);
    a.end().end();
    a.gget(g.stack()).get(n).num(2).op(0x74).add().call(fn_ensure);
    for &r in roots {
        a.gget(r).call(fn_mark);
    }
    // Command Buffer: sus punteros no están alineados.
    for (from, to, step) in [(16, 1021, 1), (static_base, g.start - 3, 4)] {
        a.num(from).set(q);
        a.block().loop_();
        a.get(q).num(to).ge().br_if(1);
        a.get(q).load(0).call(fn_mark);
        a.get(q).num(step).add().set(q).br(0);
        a.end().end();
    }
    a.end();
    a.0
}

/// `__rt_gc_mark(ptr)`: si `ptr` es un bloque sin marcar, lo marca y lo deja en la pila.
/// Admite cualquier valor.
pub fn body_mark(g: GcLayout) -> Vec<u8> {
    let (p, i, addr, byte, bit) = (0, 1, 2, 3, 4);
    let mut a = Asm::new(4);
    a.get(p).num(7).op(0x71).if_().op(0x0F).end();
    a.get(p).num(g.start + 8).lt().if_().op(0x0F).end();
    // `>`: un bloque sin datos al final del montón apunta justo a `top`.
    a.get(p).gget(g.top).gt().if_().op(0x0F).end();
    a.get(p).num(8).sub().tee(p).num(g.start).sub().num(3).op(0x76).set(i);
    a.gget(g.bitmap()).get(i).num(3).op(0x76).add().tee(addr).mem(0x2D, 0).tee(byte);
    a.num(1).get(i).num(7).op(0x71).op(0x74).tee(bit).op(0x71).eqz().if_().op(0x0F).end();
    a.get(addr).get(byte).get(bit).op(0x73).mem(0x3A, 0);
    a.get(p).num(MARKED).store(4);
    a.gget(g.stack()).get(p).store(0);
    a.gget(g.stack()).num(4).add().gset(g.stack());
    a.end();
    a.0
}

/// `__rt_gc_end(base)`: recorre lo alcanzable y convierte el resto en tramos libres.
pub fn body_end(g: GcLayout, fn_mark: u32) -> Vec<u8> {
    let (bottom, q, to, run, live, size) = (0, 1, 2, 3, 4, 5);
    let mut a = Asm::new(6);
    // La pila empieza donde acaba el mapa de bits (mismo cálculo que en `begin`).
    a.gget(g.bitmap()).gget(g.top).num(g.start).sub().num(6).op(0x76).add();
    a.num(15).add().num(-8).op(0x71).set(bottom);
    a.block().loop_();
    a.gget(g.stack()).get(bottom).op(0x46).br_if(1);
    a.gget(g.stack()).num(4).sub().tee(q).gset(g.stack());
    a.get(q).load(0).tee(q).get(q).load(0).add().set(to);
    a.get(q).num(8).add().set(q);
    a.block().loop_();
    a.get(q).get(to).ge().br_if(1);
    a.get(q).load(0).call(fn_mark);
    a.get(q).num(4).add().set(q).br(0);
    a.end().end();
    a.br(0).end().end();

    // Barrido: une los bloques libres seguidos.
    a.num(0).gset(g.small()).num(0).gset(g.big());
    a.num(g.start).set(q);
    a.block().loop_();
    a.get(q).gget(g.top).ge().br_if(1);
    a.get(q).load(0).set(size);
    a.get(q).load(4).num(MARKED).op(0x46).if_();
    a.get(q).num(USED).store(4);
    a.get(live).get(size).add().set(live);
    a.get(run).if_();
    a.get(run).get(q).get(run).sub().tee(to).store(0);
    a.get(run).num(FREE).store(4);
    a.get(to).num(BIG_RUN).ge().if_();
    a.get(run).gget(g.big()).store(8).get(run).gset(g.big());
    a.else_().get(to).num(16).ge().if_();
    a.get(run).gget(g.small()).store(8).get(run).gset(g.small());
    a.end().end();
    a.num(0).set(run);
    a.end();
    a.else_();
    a.get(run).eqz().if_().get(q).set(run).end();
    a.end();
    a.get(q).get(size).add().set(q).br(0);
    a.end().end();
    // Lo libre del final vuelve a estar fuera del montón.
    a.get(run).if_().get(run).gset(g.top).end();

    a.num(0).gset(g.fresh());
    // limit = max(MIN_LIMIT, live * 2): limpiar cuesta según lo vivo, así que se espera
    // a que lo nuevo lo duplique. Con más de 1 GB vivo no se dobla, para no desbordar.
    // Cerca del tope se limpia antes: cuando lo nuevo ocupe la mitad de lo que queda.
    a.num(g.top_limit()).get(live).sub().num(0).get(live).num(g.top_limit()).lt().op(0x1B).num(1).op(0x76).set(size);
    a.get(live).get(live).num(1 << 30).lt().op(0x74).set(live);
    a.get(live).get(size).get(live).get(size).lt().op(0x1B).set(live);
    a.get(live).num(MIN_LIMIT).get(live).num(MIN_LIMIT).gt().op(0x1B).gset(g.limit());
    a.end();
    a.0
}
