//! Recolector de textos para el target `wasm-gc`.
//!
//! Las estructuras, las listas y las clausuras las libera el navegador, pero los `str` están
//! en memoria lineal y solo se ven desde dentro de ellas. Este código las recorre desde las
//! raíces y marca cada texto; reservar y barrer lo hace `gc_linear`.
//!
//! No hay recursión: lo que falta por mirar espera en una lista enlazada (`GcTypeSpec::Work`),
//! así que una estructura muy anidada no agota la pila. Solo llevan campo de marca los tipos
//! desde los que se puede volver a llegar a otra estructura con textos, y las listas.

use std::collections::HashMap;

use crate::codegen::asm::Asm;
use crate::codegen::gc_linear::{self, GcLayout};
use crate::codegen::leb128::*;
use super::wasm_gc::{GcTypeRegistry, GcTypeSpec};
use crate::sema::{ExportKind, Type, TypedModule};

/// `anyref`: el puente entrega aquí cualquier valor que guardó.
const ANYREF: u8 = 0x6E;

/// Función auxiliar ya codificada: parámetros, resultado y cuerpo.
pub struct Helper {
    pub name: String,
    pub params: Vec<u8>,
    pub ret: Vec<u8>,
    pub body: Vec<u8>,
    /// La llama el puente.
    pub exported: bool,
}

/// Números que necesita el recolector dentro del módulo.
pub struct Slots {
    pub linear: GcLayout,
    /// Número de la primera función auxiliar: `__rt_mem_ensure`.
    pub first_func: u32,
    /// Global `i32` con el número de la limpieza actual.
    pub epoch: u32,
    /// Global con la lista de lo que falta por mirar.
    pub work: u32,
}

impl Asm {
    /// Locales con sus tipos ya codificados.
    fn typed(locals: &[Vec<u8>]) -> Self {
        let mut a = Self::default();
        write_u32(&mut a.0, locals.len() as u32);
        for l in locals {
            write_u32(&mut a.0, 1);
            a.0.extend_from_slice(l);
        }
        a
    }
    fn field(&mut self, code: u8, ty: u32, field: u32) -> &mut Self {
        self.op(0xFB).idx(code, ty);
        write_u32(&mut self.0, field);
        self
    }
    fn struct_get(&mut self, ty: u32, field: u32) -> &mut Self {
        self.field(0x02, ty, field)
    }
    fn struct_set(&mut self, ty: u32, field: u32) -> &mut Self {
        self.field(0x05, ty, field)
    }
    fn cast(&mut self, ty: u32) -> &mut Self {
        self.op(0xFB).op(0x17);
        write_i32(&mut self.0, ty as i32);
        self
    }
    fn is_null(&mut self) -> &mut Self {
        self.op(0xD1)
    }
    fn return_(&mut self) -> &mut Self {
        self.op(0x0F)
    }
    /// Salta según el número que deja `selector`. `targets[n]` es el caso de cada número;
    /// los que no tienen caso no hacen nada.
    fn switch(&mut self, cases: usize, targets: &[Option<usize>], selector: impl Fn(&mut Self), case: impl Fn(&mut Self, usize)) {
        for _ in 0..=cases {
            self.block();
        }
        selector(self);
        self.idx(0x0E, targets.len() as u32);
        for t in targets {
            write_u32(&mut self.0, t.unwrap_or(cases) as u32);
        }
        write_u32(&mut self.0, cases as u32);
        for i in 0..cases {
            self.end();
            case(self, i);
            self.br((cases - 1 - i) as u32);
        }
        self.end();
    }
}

fn ref_null(ty: u32) -> Vec<u8> {
    let mut v = vec![0x63];
    write_i32(&mut v, ty as i32);
    v
}

struct Tracer<'a> {
    reg: &'a GcTypeRegistry,
    slots: &'a Slots,
    /// Función que marca cada tipo.
    marks: HashMap<u32, u32>,
    /// Orden de los tipos que pasan por la lista de pendientes.
    kinds: HashMap<u32, u32>,
}

impl Tracer<'_> {
    fn linear_mark(&self) -> u32 {
        self.slots.first_func + 3
    }

    /// Consume de la pila un valor de tipo `ty` y lo marca.
    fn mark_value(&self, a: &mut Asm, ty: &Type) {
        if *ty == Type::Str {
            a.call(self.linear_mark());
        } else {
            a.call(self.marks[&self.reg.ref_idx(ty).unwrap()]);
        }
    }

    /// Marca los campos con textos de la estructura del local `x`.
    fn mark_fields(&self, a: &mut Asm, tidx: u32, x: u32) {
        let (first, fields) = self.reg.fields(tidx);
        for (i, ty) in fields.iter().enumerate().filter(|(_, ty)| self.reg.holds_text(ty)) {
            a.get(x).struct_get(tidx, first + i as u32);
            self.mark_value(a, ty);
        }
    }

    /// Mira ahora el local `x`, o lo deja pendiente si aún no lo estaba.
    fn reach(&self, a: &mut Asm, tidx: u32, x: u32) {
        let Some(mark) = self.reg.mark_field(tidx) else {
            return self.mark_fields(a, tidx, x);
        };
        a.get(x).struct_get(tidx, mark).gget(self.slots.epoch).op(0x46).if_().return_().end();
        a.get(x).gget(self.slots.epoch).struct_set(tidx, mark);
        a.get(x).num(self.kinds[&tidx] as i32).gget(self.slots.work);
        a.op(0xFB).idx(0x00, self.reg.work_idx).gset(self.slots.work);
    }

    /// Función que recibe una referencia a `tidx`, quizá nula, y la alcanza.
    fn body_mark(&self, tidx: u32, module: &TypedModule) -> Vec<u8> {
        // Subtipos con textos y el caso de cada número del campo 0.
        let (subs, targets) = match self.reg.specs[tidx as usize] {
            GcTypeSpec::EnumBase => {
                let subs = self.reg.variants(tidx);
                let cases: Vec<u32> = subs.iter().map(|&(_, s)| s).filter(|&s| self.reg.holds[s as usize]).collect();
                let len = subs.iter().map(|&(tag, _)| tag as usize + 1).max().unwrap_or(0);
                let mut targets = vec![None; len];
                for (tag, s) in subs {
                    targets[tag as usize] = cases.iter().position(|&c| c == s);
                }
                (cases, targets)
            }
            GcTypeSpec::EnvBase => {
                let imports = module.imports.len() as u32;
                let mut cases: Vec<u32> = Vec::new();
                let targets = module
                    .fn_table
                    .iter()
                    .map(|&f| {
                        let f = module.funcs.get(f.checked_sub(imports)? as usize)?;
                        let sub = *self.reg.env_sub_map.get(&f.closure_env_types)?;
                        if !f.is_closure_fn || !self.reg.holds[sub as usize] {
                            return None;
                        }
                        Some(cases.iter().position(|&c| c == sub).unwrap_or_else(|| {
                            cases.push(sub);
                            cases.len() - 1
                        }))
                    })
                    .collect();
                (cases, targets)
            }
            _ => {
                let mut a = Asm::typed(&[]);
                a.get(0).is_null().if_().return_().end();
                self.reach(&mut a, tidx, 0);
                a.end();
                return a.0;
            }
        };
        let locals: Vec<Vec<u8>> = subs.iter().map(|&s| ref_null(s)).collect();
        let mut a = Asm::typed(&locals);
        a.get(0).is_null().if_().return_().end();
        a.switch(
            subs.len(),
            &targets,
            |a| {
                a.get(0).struct_get(tidx, 0);
            },
            |a, i| {
                a.get(0).cast(subs[i]).set(1 + i as u32);
                self.reach(a, subs[i], 1 + i as u32);
            },
        );
        a.end();
        a.0
    }

    /// Mira lo que hay dentro de una estructura pendiente, que nunca es nula.
    fn body_scan(&self, tidx: u32) -> Vec<u8> {
        let GcTypeSpec::ListBox { arr_tidx } = self.reg.specs[tidx as usize] else {
            let mut a = Asm::typed(&[]);
            self.mark_fields(&mut a, tidx, 0);
            a.end();
            return a.0;
        };
        let GcTypeSpec::ListArray { elem } = &self.reg.specs[arr_tidx as usize] else { unreachable!() };
        let (i, len, arr) = (1, 2, 3);
        let mut a = Asm::typed(&[vec![0x7F], vec![0x7F], ref_null(arr_tidx)]);
        a.get(0).struct_get(tidx, 0).set(len);
        a.get(0).struct_get(tidx, 1).set(arr);
        a.block().loop_();
        a.get(i).get(len).ge().br_if(1);
        a.get(arr).get(i).op(0xFB).idx(0x0B, arr_tidx);
        self.mark_value(&mut a, elem);
        a.get(i).num(1).add().set(i).br(0);
        a.end().end().end();
        a.0
    }

    /// Vacía la lista de pendientes y termina la limpieza de la memoria lineal.
    fn body_end(&self, scans: &[(u32, u32)]) -> Vec<u8> {
        let (work, item, obj) = (self.reg.work_idx, 0, 1);
        let mut a = Asm::typed(&[ref_null(work), vec![ANYREF]]);
        a.block().loop_();
        a.gget(self.slots.work).tee(item).is_null().br_if(1);
        a.get(item).struct_get(work, 2).gset(self.slots.work);
        a.get(item).struct_get(work, 0).set(obj);
        let targets: Vec<Option<usize>> = (0..scans.len()).map(Some).collect();
        a.switch(
            scans.len(),
            &targets,
            |a| {
                a.get(item).struct_get(work, 1);
            },
            |a, i| {
                a.get(obj).cast(scans[i].0).call(scans[i].1);
            },
        );
        a.br(0).end().end();
        a.call(self.slots.first_func + 4).end();
        a.0
    }

    /// Prepara la memoria lineal y marca las globales con estructuras.
    fn body_begin(&self, globals: &[(u32, Type)]) -> Vec<u8> {
        let mut a = Asm::typed(&[]);
        a.call(self.slots.first_func + 2);
        a.gget(self.slots.epoch).num(1).add().gset(self.slots.epoch);
        // Una limpieza que falló a medias pudo dejar algo.
        a.op(0xD0);
        write_i32(&mut a.0, self.reg.work_idx as i32);
        a.gset(self.slots.work);
        for (g, ty) in globals {
            a.gget(*g);
            self.mark_value(&mut a, ty);
        }
        a.end();
        a.0
    }

    /// Marca un valor que guarda JavaScript, de cualquiera de los tipos `shared`.
    fn body_visit(&self, shared: &[u32]) -> Vec<u8> {
        let mut a = Asm::typed(&[]);
        for t in shared {
            a.get(0).op(0xFB).op(0x14);
            write_i32(&mut a.0, *t as i32);
            a.if_().get(0).cast(*t).call(self.marks[t]).return_().end();
        }
        a.end();
        a.0
    }
}

/// Funciones del recolector, en orden desde `slots.first_func`. `globals` son las que guardan
/// textos o estructuras con ellos.
pub(super) fn helpers(module: &TypedModule, reg: &GcTypeRegistry, slots: &Slots, globals: &[(u32, Type)]) -> Vec<Helper> {
    let g = slots.linear;
    let (ensure, mark) = (slots.first_func, slots.first_func + 3);
    let texts: Vec<u32> = globals.iter().filter(|(_, ty)| *ty == Type::Str).map(|(g, _)| *g).collect();
    let structs: Vec<(u32, Type)> = globals.iter().filter(|(_, ty)| *ty != Type::Str).cloned().collect();

    let held = |t: &u32| reg.holds[*t as usize];
    let all = 0..reg.specs.len() as u32;
    let marked: Vec<u32> = all
        .clone()
        .filter(held)
        .filter(|&t| matches!(reg.specs[t as usize], GcTypeSpec::Struct { .. } | GcTypeSpec::EnumBase | GcTypeSpec::EnvBase | GcTypeSpec::ListBox { .. }))
        .collect();
    let pending: Vec<u32> = all.filter(|&t| reg.mark_field(t).is_some()).collect();
    let first_mark = slots.first_func + 5;
    let first_scan = first_mark + marked.len() as u32;
    let scans: Vec<(u32, u32)> = pending.iter().zip(first_scan..).map(|(&t, f)| (t, f)).collect();
    let tracer = Tracer {
        reg,
        slots,
        marks: marked.iter().copied().zip(first_mark..).collect(),
        kinds: pending.iter().copied().zip(0..).collect(),
    };

    // Lo que puede tener JavaScript: funciones, y lo que reciben sus módulos o devuelven los `export`.
    let imports = module.imports.len() as u32;
    let returned = module.exports.iter().filter_map(|e| match e.kind {
        ExportKind::Func(f) => f.checked_sub(imports).and_then(|i| module.funcs.get(i as usize)).map(|f| &f.ret),
        ExportKind::Global(_) => None,
    });
    let given = module.imports.iter().filter(|i| i.module != "rt").flat_map(|i| &i.params);
    let mut shared: Vec<u32> = std::iter::once(reg.env_base_idx).chain(given.chain(returned).filter_map(|ty| reg.ref_idx(ty))).filter(held).collect();
    shared.sort();
    shared.dedup();

    let helper = |name: String, params: Vec<u8>, ret: Vec<u8>, body: Vec<u8>, exported: bool| Helper { name, params, ret, body, exported };
    let i32s = || vec![0x7F];
    let mut out = vec![
        helper("__rt_mem_ensure".into(), i32s(), vec![], gc_linear::body_ensure(g), false),
        helper("__rt_gc_due".into(), vec![], i32s(), gc_linear::body_due(g), true),
        // La zona estática solo tiene textos: no hay punteros que buscar.
        helper("__rt_mem_begin".into(), vec![], vec![], gc_linear::body_begin(g, ensure, mark, &texts, g.start), false),
        helper("__rt_gc_mark".into(), i32s(), vec![], gc_linear::body_mark(g), true),
        helper("__rt_mem_end".into(), vec![], vec![], gc_linear::body_end(g, mark), false),
    ];
    out.extend(marked.iter().map(|&t| helper(format!("__rt_gc_reach_{t}"), ref_null(t), vec![], tracer.body_mark(t, module), false)));
    out.extend(pending.iter().map(|&t| helper(format!("__rt_gc_scan_{t}"), ref_null(t), vec![], tracer.body_scan(t), false)));
    out.push(helper("__rt_gc_begin".into(), vec![], vec![], tracer.body_begin(&structs), true));
    out.push(helper("__rt_gc_end".into(), vec![], vec![], tracer.body_end(&scans), true));
    out.push(helper("__rt_gc_visit".into(), vec![ANYREF], vec![], tracer.body_visit(&shared), true));
    out
}
