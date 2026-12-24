//! `rtplus migrate`: aplica los arreglos seguros de los avisos y lista los que quedan.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Diagnostics, Severity};
use crate::loader;
use crate::project::collect_rt_files;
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
        let mut src = fs::read_to_string(&file).map_err(|e| format!("error: no se pudo leer '{}': {}\n", file.display(), e))?;
        let inserts: Vec<(usize, &str)> = own.iter().filter_map(|d| d.insert).collect();
        for d in &own {
            let place = format!("{}:{}", file.display(), d.span.line);
            if d.insert.is_some() {
                let _ = writeln!(out, "{}: {}", place, if write { "añadido 'mut'" } else { "falta 'mut'" });
            } else {
                let _ = writeln!(out, "{}: a mano: {}", place, d.message);
                if let Some(hint) = &d.hint {
                    let _ = writeln!(out, "    {}", hint);
                }
                pending += 1;
            }
        }
        // De atrás adelante, para que cada posición siga valiendo.
        fixed += inserts.len();
        for (at, text) in inserts.iter().rev() {
            src.insert_str(*at, text);
        }
        if !inserts.is_empty() {
            changes.push((file, src));
        }
    }

    if write {
        for (file, src) in &changes {
            fs::write(file, src).map_err(|e| format!("error: no se pudo escribir '{}': {}\n", file.display(), e))?;
        }
    }
    let state = if write { "arreglados" } else { "se arreglan con --write" };
    let _ = writeln!(out, "Resumen: {} {}, {} a mano", fixed, state, pending);
    Ok(out)
}
