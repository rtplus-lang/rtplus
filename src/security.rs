//! Permisos de `rt.toml` y cabeceras de seguridad de `rtplus dev`.

use crate::codegen::wasm_binary::CompileOptions;
use crate::diagnostic::Diagnostics;
use crate::manifest;
use crate::sema::{Permission, TypedModule};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CspMode {
    /// El navegador bloquea lo que no cumple la política.
    Strict,
    /// Solo lo anota en su consola. Es lo que ocurre si `rt.toml` no dice nada.
    #[default]
    Report,
    Off,
}

#[derive(Debug, Clone, Default)]
pub struct SecurityConfig {
    pub allow_html: bool,
    pub allow_memory: bool,
    pub csp: CspMode,
    /// Orígenes que el proyecto añade a la política, por directiva.
    pub csp_add: Vec<(String, Vec<String>)>,
    /// Generar `dist/_headers` en `rtplus build` (`None` = automático cuando `csp = "strict"`).
    pub emit_headers: Option<bool>,
}

/// Política de partida: todo desde el propio sitio y nada de código escrito en la página.
const BASE_POLICY: &[(&str, &str)] = &[
    ("default-src", "'none'"),
    ("script-src", "'self' 'wasm-unsafe-eval'"),
    ("style-src", "'self'"),
    ("img-src", "'self' data: blob:"),
    ("font-src", "'self'"),
    ("media-src", "'self' blob:"),
    ("connect-src", "'self'"),
    ("manifest-src", "'self'"),
    ("base-uri", "'self'"),
    ("form-action", "'self'"),
    ("frame-ancestors", "'none'"),
    ("require-trusted-types-for", "'script'"),
    // Solo la usa el puente, para crear las tareas de `std/task` desde su propio archivo.
    ("trusted-types", "rt-task"),
];

impl SecurityConfig {
    /// Lee una clave de la sección `[security]`. `value` va sin comillas, salvo la lista de `allow`.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        match key {
            "allow" => {
                let list = value
                    .strip_prefix('[')
                    .and_then(|v| v.strip_suffix(']'))
                    .ok_or(crate::i18n::tr("allow debe ser una lista, como [\"html\"]", "allow must be a list, such as [\"html\"]"))?;
                for item in manifest::split_items(list) {
                    match manifest::text(item).as_deref() {
                        Ok("html") => self.allow_html = true,
                        Ok("memory") => self.allow_memory = true,
                        _ => return Err(crate::trf!("permiso desconocido {}: usa \"html\" o \"memory\"", "unknown permission {}: use \"html\" or \"memory\"", item)),
                    }
                }
            }
            "csp" => {
                self.csp = match value {
                    "strict" => CspMode::Strict,
                    "report" => CspMode::Report,
                    "off" => CspMode::Off,
                    _ => return Err(crate::trf!("csp desconocida '{}': usa \"strict\", \"report\" o \"off\"", "unknown csp '{}': use \"strict\", \"report\" or \"off\"", value)),
                }
            }
            "csp_add" => {
                if value.chars().any(|c| c.is_control() || c == ',') || !value.is_ascii() {
                    return Err(crate::i18n::tr("csp_add solo admite directivas separadas por ';'", "csp_add only accepts directives separated by ';'").to_string());
                }
                for part in value.split(';').map(str::trim).filter(|p| !p.is_empty()) {
                    let mut words = part.split_whitespace().map(str::to_string);
                    let name = words.next().unwrap_or_default();
                    let sources: Vec<String> = words.collect();
                    if sources.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
                        return Err(crate::trf!("directiva inválida '{}' en csp_add: escribe \"connect-src https://api.ejemplo.com\"", "invalid directive '{}' in csp_add: write \"connect-src https://api.example.com\"", part));
                    }
                    self.csp_add.push((name, sources));
                }
            }
            "headers" => {
                self.emit_headers = Some(
                    value
                        .parse()
                        .map_err(|_| crate::trf!("booleano inválido '{}' en [security] headers", "invalid boolean '{}' in [security] headers", value))?,
                );
            }
            _ => return Err(crate::trf!("clave desconocida '{}' en [security]", "unknown key '{}' in [security]", key)),
        }
        Ok(())
    }

    /// Valor de `Content-Security-Policy`.
    pub fn policy(&self) -> String {
        let mut out: Vec<(&str, Vec<&str>)> = BASE_POLICY
            .iter()
            // Con permiso para insertar HTML, Trusted Types lo impediría.
            .filter(|(name, _)| !(self.allow_html && name.contains("trusted-types")))
            // El navegador no la tiene en cuenta si la política solo avisa.
            .filter(|(name, _)| self.csp == CspMode::Strict || *name != "frame-ancestors")
            .map(|(name, sources)| (*name, sources.split(' ').collect()))
            .collect();
        for (name, sources) in &self.csp_add {
            let at = out.iter().position(|(n, _)| n == name).unwrap_or_else(|| {
                out.push((name, Vec::new()));
                out.len() - 1
            });
            let list = &mut out[at].1;
            list.retain(|s| *s != "'none'");
            for s in sources {
                if !list.contains(&s.as_str()) {
                    list.push(s);
                }
            }
        }
        out.iter().map(|(name, sources)| format!("{} {}", name, sources.join(" "))).collect::<Vec<_>>().join("; ")
    }

    /// Cabeceras de las páginas que sirve `rtplus dev`, cada una con su fin de línea.
    pub fn headers(&self) -> String {
        let mut out = String::from(
            "X-Content-Type-Options: nosniff\r\nReferrer-Policy: strict-origin-when-cross-origin\r\nCross-Origin-Opener-Policy: same-origin-allow-popups\r\nCross-Origin-Resource-Policy: same-origin\r\nPermissions-Policy: camera=(), microphone=(), geolocation=()\r\n",
        );
        if self.csp == CspMode::Strict {
            out.push_str("X-Frame-Options: DENY\r\n");
        }
        let name = match self.csp {
            CspMode::Strict => "Content-Security-Policy",
            CspMode::Report => "Content-Security-Policy-Report-Only",
            CspMode::Off => return out,
        };
        out.push_str(&format!("{}: {}\r\n", name, self.policy()));
        out
    }

    pub fn should_emit_headers_file(&self) -> bool {
        self.emit_headers.unwrap_or(self.csp == CspMode::Strict)
    }

    /// Archivo `_headers` compatible con Cloudflare Pages / Netlify / hosts estáticos.
    pub fn static_headers_file(&self) -> String {
        let mut out = String::from("/*\n");
        for line in self.headers().lines() {
            if !line.is_empty() {
                out.push_str("  ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }

    /// Permite hojas de estilo y fuentes desde el origen de una librería CSS externa.
    pub fn allow_css_origin(&mut self, origin: &str) {
        self.csp_add.push(("style-src".to_string(), vec![origin.to_string()]));
        self.csp_add.push(("font-src".to_string(), vec![origin.to_string()]));
    }
}

/// Da un error por cada función que necesita un permiso que el proyecto no ha dado.
pub fn check_permissions(module: &TypedModule, options: &CompileOptions, diags: &mut Diagnostics) {
    for used in &module.restricted {
        let (allowed, why, instead) = match used.permission {
            Permission::Html => (
                options.allow_html,
                crate::i18n::tr("inserta HTML sin filtrar", "inserts unfiltered HTML"),
                crate::i18n::tr(
                    "usa `dom_set_text`, `cmd_set_text` o `std/ui`, que muestran el texto tal cual",
                    "use `dom_set_text`, `cmd_set_text`, or `std/ui`, which escape text safely",
                ),
            ),
            Permission::Memory => (
                options.allow_memory,
                crate::i18n::tr("accede a la memoria sin comprobaciones", "accesses raw memory without bounds checks"),
                crate::i18n::tr(
                    "usa listas, que comprueban cada índice",
                    "use lists, which check bounds on every access",
                ),
            ),
        };
        let key = if used.permission == Permission::Html { "html" } else { "memory" };
        if !allowed {
            let msg = if crate::i18n::is_en() {
                format!("'{}' {} and requires permission", used.name, why)
            } else {
                format!("'{}' {} y necesita permiso", used.name, why)
            };
            let hint = if crate::i18n::is_en() {
                format!("{}; if you really need it, add to rt.toml under [security]: allow = [\"{}\"]", instead, key)
            } else {
                format!("{}; si de verdad la necesitas, pon en rt.toml, dentro de [security]: allow = [\"{}\"]", instead, key)
            };
            diags.error_with_hint(msg, used.span, hint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_merges_extra_sources() {
        let mut cfg = SecurityConfig { csp: CspMode::Strict, ..Default::default() };
        assert!(cfg.policy().contains("default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; "));
        assert!(cfg.policy().ends_with("trusted-types rt-task"));
        cfg.set("csp_add", "connect-src https://a.com 'self'; frame-src https://b.com; trusted-types x").unwrap();
        let policy = cfg.policy();
        assert!(policy.contains("connect-src 'self' https://a.com;"), "{}", policy);
        assert!(policy.ends_with("trusted-types rt-task x; frame-src https://b.com"), "{}", policy);
        cfg.set("allow", "[\"html\"]").unwrap();
        assert!(!cfg.policy().contains("require-trusted-types-for"));
        for bad in ["connect-src", "x\r\nSet-Cookie: a", "a b, c", "Script-Src x"] {
            assert!(cfg.set("csp_add", bad).is_err(), "{}", bad);
        }
        assert!(cfg.set("allow", "[\"todo\"]").is_err() && cfg.set("alow", "[]").is_err());
    }
}
