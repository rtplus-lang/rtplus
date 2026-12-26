use std::collections::BTreeSet;
use std::fmt::Write;

use crate::sema::{ExportKind, EnumLayout, StructLayout, Type, TypedModule};

/// Convierte un identificador de RT+ (`snake_case` o `CamelCase`) a `kebab-case` válido en WIT.
pub fn to_kebab(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    let mut prev_sep = true;
    for (i, ch) in name.chars().enumerate() {
        if ch == '_' || ch == '-' || ch == ' ' {
            if !prev_sep && !out.is_empty() {
                out.push('-');
                prev_sep = true;
            }
        } else if ch.is_ascii_uppercase() {
            if i > 0 && !prev_sep {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        } else if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        format!("item-{}", out)
    } else {
        out
    }
}

fn collect_types(
    module: &TypedModule,
    ty: &Type,
    structs: &mut BTreeSet<u32>,
    enums: &mut BTreeSet<u32>,
    visiting: &mut BTreeSet<(bool, u32)>,
) -> Result<(), String> {
    match ty {
        Type::I32 | Type::I64 | Type::F32 | Type::F64 | Type::Bool | Type::Str | Type::Void => Ok(()),
        Type::List(inner) | Type::Option(inner) => {
            collect_types(module, inner, structs, enums, visiting)
        }
        Type::Result(ok, err) => {
            collect_types(module, ok, structs, enums, visiting)?;
            collect_types(module, err, structs, enums, visiting)
        }
        Type::Tuple(elems) => {
            for e in elems {
                collect_types(module, e, structs, enums, visiting)?;
            }
            Ok(())
        }
        Type::Struct(id) => {
            if !visiting.insert((false, *id)) {
                return Ok(());
            }
            structs.insert(*id);
            if let Some(st) = module.structs.get(*id as usize) {
                for (_, fty, _) in &st.fields {
                    collect_types(module, fty, structs, enums, visiting)?;
                }
            }
            Ok(())
        }
        Type::Enum(id) => {
            if !visiting.insert((true, *id)) {
                return Ok(());
            }
            enums.insert(*id);
            if let Some(en) = module.enums.get(*id as usize) {
                for v in &en.variants {
                    for (fty, _) in &v.fields {
                        collect_types(module, fty, structs, enums, visiting)?;
                    }
                }
            }
            Ok(())
        }
        Type::Fn { .. } => Err(crate::i18n::tr("WIT no soporta funciones o clausuras como parámetro o retorno exportado", "WIT does not support functions or closures as an exported parameter or result").into()),
        Type::Never | Type::Unknown => Err(crate::i18n::tr("WIT no soporta tipos 'never' o desconocidos en exportaciones", "WIT does not support 'never' or unknown types in exports").into()),
    }
}

pub fn wit_type(module: &TypedModule, ty: &Type) -> Result<String, String> {
    match ty {
        Type::I32 => Ok("s32".into()),
        Type::I64 => Ok("s64".into()),
        Type::F32 => Ok("f32".into()),
        Type::F64 => Ok("f64".into()),
        Type::Bool => Ok("bool".into()),
        Type::Str => Ok("string".into()),
        Type::List(inner) => Ok(format!("list<{}>", wit_type(module, inner)?)),
        Type::Option(inner) => Ok(format!("option<{}>", wit_type(module, inner)?)),
        Type::Result(ok, err) => {
            let ok_void = **ok == Type::Void;
            let err_void = **err == Type::Void;
            match (ok_void, err_void) {
                (true, true) => Ok("result".into()),
                (false, true) => Ok(format!("result<{}>", wit_type(module, ok)?)),
                (true, false) => Ok(format!("result<_, {}>", wit_type(module, err)?)),
                (false, false) => Ok(format!(
                    "result<{}, {}>",
                    wit_type(module, ok)?,
                    wit_type(module, err)?
                )),
            }
        }
        Type::Tuple(elems) => {
            if elems.is_empty() {
                return Err(crate::i18n::tr("WIT no soporta tuplas vacías", "WIT does not support empty tuples").into());
            }
            let parts: Vec<String> = elems
                .iter()
                .map(|e| wit_type(module, e))
                .collect::<Result<_, _>>()?;
            Ok(format!("tuple<{}>", parts.join(", ")))
        }
        Type::Struct(id) => module
            .structs
            .get(*id as usize)
            .map(|s| to_kebab(&s.name))
            .ok_or_else(|| crate::trf!("struct {} no encontrado al generar WIT", "struct {} not found when generating WIT", id)),
        Type::Enum(id) => module
            .enums
            .get(*id as usize)
            .map(|e| to_kebab(&e.name))
            .ok_or_else(|| crate::trf!("enum {} no encontrado al generar WIT", "enum {} not found when generating WIT", id)),
        Type::Void => Err(crate::i18n::tr("void no es un tipo de valor válido en WIT", "void is not a valid value type in WIT").into()),
        Type::Fn { .. } => Err(crate::i18n::tr("WIT no soporta clausuras como tipo de dato", "WIT does not support closures as a data type").into()),
        Type::Never | Type::Unknown => Err(crate::i18n::tr("tipo inválido para WIT", "invalid type for WIT").into()),
    }
}

fn emit_struct(out: &mut String, module: &TypedModule, st: &StructLayout) -> Result<(), String> {
    let _ = writeln!(out, "  record {} {{", to_kebab(&st.name));
    for (fname, fty, _) in &st.fields {
        let _ = writeln!(out, "    {}: {},", to_kebab(fname), wit_type(module, fty)?);
    }
    let _ = writeln!(out, "  }}");
    Ok(())
}

fn emit_enum(out: &mut String, module: &TypedModule, en: &EnumLayout) -> Result<(), String> {
    let simple = en.variants.iter().all(|v| v.fields.is_empty());
    if simple {
        let _ = writeln!(out, "  enum {} {{", to_kebab(&en.name));
        for v in &en.variants {
            let _ = writeln!(out, "    {},", to_kebab(&v.name));
        }
        let _ = writeln!(out, "  }}");
        return Ok(());
    }
    let _ = writeln!(out, "  variant {} {{", to_kebab(&en.name));
    for v in &en.variants {
        let vname = to_kebab(&v.name);
        if v.fields.is_empty() {
            let _ = writeln!(out, "    {},", vname);
        } else if v.fields.len() == 1 {
            let _ = writeln!(out, "    {}({}),", vname, wit_type(module, &v.fields[0].0)?);
        } else {
            let parts: Vec<String> = v
                .fields
                .iter()
                .map(|(fty, _)| wit_type(module, fty))
                .collect::<Result<_, _>>()?;
            let _ = writeln!(out, "    {}(tuple<{}>),", vname, parts.join(", "));
        }
    }
    let _ = writeln!(out, "  }}");
    Ok(())
}

/// Genera un contrato WIT (`package`, `interface exports`, `world`) a partir de `TypedModule`.
pub fn generate(module: &TypedModule) -> Result<String, String> {
    let imp_count = module.imports.len() as u32;
    let pkg = to_kebab(&module.name);
    let mut structs = BTreeSet::new();
    let mut enums = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    let mut fn_sigs = Vec::new();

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
        let mut params = Vec::with_capacity(f.params.len());
        for (i, pty) in f.params.iter().enumerate() {
            collect_types(module, pty, &mut structs, &mut enums, &mut visiting)?;
            let pname = f
                .param_names
                .get(i)
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("arg");
            params.push(format!("{}: {}", to_kebab(pname), wit_type(module, pty)?));
        }
        let ret = if f.ret == Type::Void {
            String::new()
        } else {
            collect_types(module, &f.ret, &mut structs, &mut enums, &mut visiting)?;
            format!(" -> {}", wit_type(module, &f.ret)?)
        };
        fn_sigs.push(format!(
            "  {}: func({}){};",
            to_kebab(&exp.alias),
            params.join(", "),
            ret
        ));
    }

    let mut out = String::new();
    let _ = writeln!(out, "package rtplus:{};", pkg);
    let _ = writeln!(out);
    let _ = writeln!(out, "interface exports {{");

    for sid in structs {
        if let Some(st) = module.structs.get(sid as usize) {
            emit_struct(&mut out, module, st)?;
        }
    }
    for eid in enums {
        if let Some(en) = module.enums.get(eid as usize) {
            emit_enum(&mut out, module, en)?;
        }
    }
    for sig in fn_sigs {
        let _ = writeln!(out, "{}", sig);
    }

    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    let _ = writeln!(out, "world {} {{", pkg);
    let _ = writeln!(out, "  export exports;");
    let _ = writeln!(out, "}}");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use crate::compile_source;

    #[test]
    fn generates_wit_for_structs_enums_options_and_strings() {
        let src = r#"
module pedidos
pub struct Item {
    nombre: str,
    cantidad: int,
}
pub enum Estado {
    Pendiente,
    Enviado(str),
}
export fn resumir(item: Item, estado: Estado) -> Option<str> {
    match estado {
        Estado::Pendiente => None,
        Estado::Enviado(guia) => Some(item.nombre + ":" + guia),
    }
}
"#;
        let out = compile_source("pedidos.rt", src).unwrap();
        assert!(out.wit_text.is_none());

        let mut opts = crate::CompileOptions::default();
        opts.target = crate::Target::Wasm;
        opts.wit = true;
        let wit_out = crate::compile_source_with_options("pedidos.rt", src, &opts).unwrap();
        let wit = wit_out.wit_text.expect("debe generar WIT");
        assert!(wit.contains("package rtplus:pedidos;"), "{wit}");
        assert!(wit.contains("record item {"), "{wit}");
        assert!(wit.contains("nombre: string,"), "{wit}");
        assert!(wit.contains("cantidad: s32,"), "{wit}");
        assert!(wit.contains("variant estado {"), "{wit}");
        assert!(wit.contains("pendiente,"), "{wit}");
        assert!(wit.contains("enviado(string),"), "{wit}");
        assert!(
            wit.contains("resumir: func(item: item, estado: estado) -> option<string>;"),
            "{wit}"
        );
        assert!(wit.contains("world pedidos {\n  export exports;\n}"), "{wit}");
    }

    #[test]
    fn rejects_closures_in_wit_exports() {
        let src = r#"
module bad
export fn run(cb: fn(int) -> int) -> int {
    cb(1)
}
"#;
        let mut opts = crate::CompileOptions::default();
        opts.target = crate::Target::Wasm;
        opts.wit = true;
        let err = crate::compile_source_with_options("bad.rt", src, &opts)
            .err()
            .expect("debe rechazar clausura en WIT");
        assert!(err.contains("WIT"), "{err}");
    }
}
