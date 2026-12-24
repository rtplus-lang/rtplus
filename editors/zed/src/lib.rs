//! Conecta Zed con el servidor de lenguaje `rtplus lsp`.

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

struct RtPlus;

/// Busca en el PATH y, como la extensión de VS Code, en las carpetas de instalación habituales:
/// un Zed abierto desde el escritorio no siempre recibe el PATH de la terminal.
fn find_server(worktree: &zed::Worktree) -> Option<String> {
    worktree.which("rtplus").or_else(|| {
        let env = worktree.shell_env();
        let home = env
            .iter()
            .find(|(name, _)| name == "HOME" || name == "USERPROFILE")?
            .1
            .clone();
        [".local/bin", ".cargo/bin"]
            .iter()
            .map(|dir| format!("{home}/{dir}/rtplus"))
            // La extensión no puede mirar el disco: se comprueba ejecutándolo.
            .find(|file| {
                zed::process::Command::new(file)
                    .arg("--version")
                    .output()
                    .is_ok()
            })
    })
}

impl zed::Extension for RtPlus {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)?.binary;
        let (path, args, env) = match binary {
            Some(b) => (b.path, b.arguments, b.env),
            None => (None, None, None),
        };
        let command = path.or_else(|| find_server(worktree)).ok_or(
            "No se encuentra el programa rtplus. Instálalo o escribe su ruta en los ajustes de Zed: \"lsp\": { \"rtplus\": { \"binary\": { \"path\": \"...\" } } }",
        )?;
        Ok(zed::Command {
            command,
            args: args.unwrap_or_else(|| vec!["lsp".to_string()]),
            env: env.unwrap_or_default().into_iter().collect(),
        })
    }
}

zed::register_extension!(RtPlus);
