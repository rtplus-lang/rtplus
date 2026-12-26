//! `rtplus migrate`: aplica los arreglos seguros de los avisos y lista los que quedan.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Diagnostics, Severity};
use crate::loader;
use crate::lsp::import_edit;
use crate::project::{ProjectConfig, collect_rt_files, project_root_from};
use crate::sema;

/// Revisa un archivo o todos los de una carpeta. Solo escribe si `write`; los errores de
/// cualquiera lo detienen antes de cambiar nada.
pub fn run(path: &Path, write: bool) -> Result<String, String> {
    let mut files = Vec::new();
    if path.is_dir() {
        collect_rt_files(path, &mut files);
    } else {
        files.push(path.to_path_buf());
    }

    let mut out = String::new();
    let mut changes: Vec<(PathBuf, String)> = Vec::new();
    let mut fixed = 0;
    let mut pending = 0;
    for file in files {
        let mut diags = Diagnostics::new();
        let (prog, sources) = loader::load_program_from_file(&file, &mut diags);
        if !diags.has_errors() {
            sema::check_with_tests(&prog, true, &mut diags);
        }
        if diags.has_errors() {
            return Err(diags.render_all_files(&sources));
        }
        // El archivo 0 es el propio; los que importa se revisan por su cuenta.
        let mut own: Vec<&Diagnostic> =
            diags.items().iter().filter(|d| d.severity == Severity::Warning && d.span.file_id == 0).collect();
        own.sort_by_key(|d| d.span.start);
        let mut src = fs::read_to_string(&file).map_err(|e| crate::trf!("error: no se pudo leer '{}': {}\n", "error: could not read '{}': {}\n", file.display(), e))?;
        let mut edits = Vec::new();
        let mut imports: Vec<&str> = Vec::new();
        for d in &own {
            let place = format!("{}:{}", file.display(), d.span.line);
            if let Some(fix) = &d.fix {
                let _ = writeln!(out, "{}: {}", place, if write { &fix.done } else { &fix.pending });
                edits.extend(fix.edits.iter().cloned());
                imports.extend(fix.import);
                fixed += 1;
            } else {
                let _ = writeln!(out, "{}: {}: {}", place, crate::i18n::tr("a mano", "by hand"), d.message);
                if let Some(hint) = &d.hint {
                    let _ = writeln!(out, "    {}", hint);
                }
                pending += 1;
            }
        }
        if edits.is_empty() {
            continue;
        }
        imports.sort_unstable();
        imports.dedup();
        edits.extend(import_edit(&src, &imports));
        // De atrás adelante, para que cada posición siga valiendo.
        edits.sort_by_key(|e| std::cmp::Reverse(e.0));
        for (start, end, text) in edits {
            src.replace_range(start..end, &text);
        }
        changes.push((file, src));
    }

    if write {
        for (file, src) in &changes {
            fs::write(file, src).map_err(|e| crate::trf!("error: no se pudo escribir '{}': {}\n", "error: could not write '{}': {}\n", file.display(), e))?;
        }
    }
    let state = if write { crate::i18n::tr("arreglados", "fixed") } else { crate::i18n::tr("se arreglan con --write", "can be fixed with --write") };
    let _ = writeln!(out, "{}", crate::trf!("Resumen: {} {}, {} a mano", "Summary: {} {}, {} by hand", fixed, state, pending));
    if pending == 0 && (write || fixed == 0) && could_be_strict(path) {
        out.push_str(crate::i18n::tr("No queda ningún aviso. Puedes poner `strict = true` en [check] de rt.toml, para que un aviso nuevo sea un error\n", "No warnings left. You can set `strict = true` in [check] of rt.toml, so that a new warning is an error\n"));
    }
    Ok(out)
}

/// ¿Es `path` la carpeta con el programa de un proyecto que aún no usa el modo estricto?
fn could_be_strict(path: &Path) -> bool {
    let Some(root) = path.is_dir().then(|| project_root_from(path)).flatten() else { return false };
    let Ok(Some((config, _))) = ProjectConfig::load(&root) else { return false };
    let whole = match (crate::paths::canonical(root.join(&config.entry)), crate::paths::canonical(path)) {
        (Ok(entry), Ok(path)) => entry.starts_with(path),
        _ => false,
    };
    whole && !config.strict
}
