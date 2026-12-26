use crate::codegen::leb128::{write_name, write_u32};
use crate::codegen::wit::to_kebab;
use crate::sema::{ExportKind, Type, TypedModule};

fn write_component_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    write_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

fn wit_prim_byte(ty: &Type) -> Result<u8, String> {
    match ty {
        Type::Bool => Ok(0x7F),
        Type::F64 => Ok(0x73),
        Type::F32 => Ok(0x74),
        Type::I64 => Ok(0x75),
        Type::I32 => Ok(0x77),
        Type::Str => Ok(0x72),
        _ => Err(format!(
            "el emisor binario de Component Model soporta escalares y `str` en funciones exportadas (encontrado {:?})",
            ty
        )),
    }
}

/// Emite un binario WebAssembly Component Model (`\0asm\x0d\x00\x01\x00`) que envuelve
/// el módulo Core WASM (con `cabi_realloc` y wrappers Canonical ABI) y exporta sus funciones.
pub fn emit_component(
    module: &TypedModule,
    core_wasm: &[u8],
    wit_text: Option<&str>,
) -> Result<Vec<u8>, String> {
    let imp_count = module.imports.len() as u32;
    struct CompExport {
        wit_name: String,
        core_name: String,
        params: Vec<(String, u8)>,
        ret: Option<u8>,
    }

    let mut exports = Vec::new();
    for exp in &module.exports {
        let ExportKind::Func(idx) = exp.kind else {
            continue;
        };
        let Some(fidx) = idx.checked_sub(imp_count) else {
            continue;
        };
        let Some(f) = module.funcs.get(fidx as usize) else {
            continue;
        };
        let uses_str = f.params.iter().any(|p| *p == Type::Str) || f.ret == Type::Str;
        let wit_name = to_kebab(&exp.alias);
        let core_name = if uses_str {
            format!("__wit_{}", wit_name)
        } else {
            exp.alias.clone()
        };
        let mut params = Vec::with_capacity(f.params.len());
        for (i, pty) in f.params.iter().enumerate() {
            let pname = f
                .param_names
                .get(i)
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("arg");
            params.push((to_kebab(pname), wit_prim_byte(pty)?));
        }
        let ret = if f.ret == Type::Void {
            None
        } else {
            Some(wit_prim_byte(&f.ret)?)
        };
        exports.push(CompExport {
            wit_name,
            core_name,
            params,
            ret,
        });
    }

    let mut out = Vec::new();
    // Cabecera Component Model: magic `\0asm`, versión `0x0d 0x00`, capa `0x01 0x00`
    out.extend_from_slice(b"\0asm\x0d\x00\x01\x00");

    // Sección 1: CoreModule
    write_component_section(&mut out, 1, core_wasm);

    // Sección 2: CoreInstance (instancia 0 del módulo core 0 sin argumentos)
    write_component_section(&mut out, 2, &[0x01, 0x00, 0x00, 0x00]);

    // Sección 6: Alias (memory 0, cabi_realloc = core func 0, funciones exportadas = core func 1..)
    {
        let mut sec = Vec::new();
        write_u32(&mut sec, 2 + exports.len() as u32);
        // Alias memory: core sort (0x00), memory (0x02), CoreInstanceExport (0x01), inst 0, "memory"
        sec.extend_from_slice(&[0x00, 0x02, 0x01, 0x00]);
        write_name(&mut sec, "memory");
        // Alias cabi_realloc: core sort (0x00), func (0x00), CoreInstanceExport (0x01), inst 0, "cabi_realloc"
        sec.extend_from_slice(&[0x00, 0x00, 0x01, 0x00]);
        write_name(&mut sec, "cabi_realloc");
        for exp in &exports {
            sec.extend_from_slice(&[0x00, 0x00, 0x01, 0x00]);
            write_name(&mut sec, &exp.core_name);
        }
        write_component_section(&mut out, 6, &sec);
    }

    // Sección 7: Type (una FuncType por cada función exportada)
    if !exports.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, exports.len() as u32);
        for exp in &exports {
            sec.push(0x40); // component FuncType
            write_u32(&mut sec, exp.params.len() as u32);
            for (pname, pbyte) in &exp.params {
                write_name(&mut sec, pname);
                sec.push(*pbyte);
            }
            match exp.ret {
                Some(rbyte) => {
                    sec.push(0x00); // single unnamed result
                    sec.push(rbyte);
                }
                None => {
                    sec.push(0x01); // named result list
                    sec.push(0x00); // empty
                }
            }
        }
        write_component_section(&mut out, 7, &sec);
    }

    // Sección 8: Canonical (`canon lift` para cada función exportada)
    if !exports.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, exports.len() as u32);
        for (k, _) in exports.iter().enumerate() {
            sec.extend_from_slice(&[0x00, 0x00]); // canon lift
            write_u32(&mut sec, 1 + k as u32); // core func index (0 = cabi_realloc)
            // Opciones canónicas: utf8 (0x00), memory 0 (0x03 0x00), realloc 0 (0x04 0x00)
            write_u32(&mut sec, 3);
            sec.push(0x00);
            sec.extend_from_slice(&[0x03, 0x00]);
            sec.extend_from_slice(&[0x04, 0x00]);
            write_u32(&mut sec, k as u32); // component type index
        }
        write_component_section(&mut out, 8, &sec);
    }

    // Sección 11: Export
    if !exports.is_empty() {
        let mut sec = Vec::new();
        write_u32(&mut sec, exports.len() as u32);
        for (k, exp) in exports.iter().enumerate() {
            sec.push(0x00); // extern-name kebab
            write_name(&mut sec, &exp.wit_name);
            sec.push(0x01); // sort: component func
            write_u32(&mut sec, k as u32);
            sec.push(0x00); // no type annotation override
        }
        write_component_section(&mut out, 11, &sec);
    }

    // Sección personalizada "wit" con el contrato textual si está disponible
    if let Some(wit) = wit_text {
        let mut sec = Vec::new();
        write_name(&mut sec, "wit");
        sec.extend_from_slice(wit.as_bytes());
        write_component_section(&mut out, 0, &sec);
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn emits_valid_component_header_and_sections() {
        let src = r#"
module saludo
export fn doble(n: int) -> int { n * 2 }
export fn saludar(nombre: str) -> str { "Hola, " + nombre }
"#;
        let mut opts = crate::CompileOptions::default();
        opts.target = crate::Target::Wasm;
        opts.wit = true;
        opts.component = true;
        let out = crate::compile_source_with_options("saludo.rt", src, &opts).unwrap();
        let comp = out.component_bytes.expect("debe emitir binario component");
        assert_eq!(&comp[0..8], b"\0asm\x0d\x00\x01\x00");
        assert!(out.wit_text.unwrap().contains("saludar: func(nombre: string) -> string;"));
    }
}
