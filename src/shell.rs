use std::fs;
use std::path::{Path, PathBuf};

use crate::project::{ModuleChunkConfig, ProjectConfig};
use crate::{CompileOptions, Target, compile_file_with_options};

/// Contrato WIT estándar para la comunicación entre el Shell y los chunks aislados.
pub const SHELL_WIT: &str = r#"package rtplus:shell;

interface host {
  get-session: func() -> string;
  emit-global-event: func(topic: string, payload: string);
  on-context-updated: func(session: string);
}

interface chunk {
  mount: func(container-id: string);
  unmount: func();
}

world micro-frontend {
  import host;
  export chunk;
}
"#;

pub struct ChunkArtifact {
    pub name: String,
    pub route: String,
    pub wasm_rel: String,
    pub bridge_rel: String,
    pub wit_rel: Option<String>,
    pub component_rel: Option<String>,
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn manifest_json(config: &ProjectConfig, chunks: &[ChunkArtifact]) -> String {
    let events: Vec<String> = config
        .shell
        .as_ref()
        .map(|s| s.events.iter().map(|e| json_escape(e)).collect())
        .unwrap_or_default();
    let mods: Vec<String> = chunks
        .iter()
        .map(|c| {
            let wit = c
                .wit_rel
                .as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_string());
            let comp = c
                .component_rel
                .as_deref()
                .map(json_escape)
                .unwrap_or_else(|| "null".to_string());
            format!(
                "    {{ \"name\": {}, \"route\": {}, \"wasm\": {}, \"bridge\": {}, \"wit\": {}, \"component\": {} }}",
                json_escape(&c.name),
                json_escape(&c.route),
                json_escape(&c.wasm_rel),
                json_escape(&c.bridge_rel),
                wit,
                comp
            )
        })
        .collect();
    format!(
        "{{\n  \"events\": [{}],\n  \"modules\": [\n{}\n  ]\n}}\n",
        events.join(", "),
        mods.join(",\n")
    )
}

pub fn shell_orchestrator_js(manifest: &str) -> String {
    format!(
        r#"// Orquestador Micro-Frontend generado por rt+ (shared-nothing, lazy loading)
export const MANIFEST = {manifest_obj};

export function createShell(opts = {{}}) {{
  let session = String(opts.session ?? "");
  const doc = opts.doc ?? globalThis.document;
  const ctxListeners = new Set();
  const bus = new Map();
  const mounted = new Map();

  const shellApi = {{
    getSession: () => session,
    setSession(next) {{
      session = String(next ?? "");
      for (const fn of [...ctxListeners]) fn(session);
    }},
    emit(topic, payload) {{
      const list = bus.get(topic);
      if (list) for (const fn of [...list]) fn(String(payload ?? ""));
    }},
    onEvent(topic, fn) {{
      let set = bus.get(topic);
      if (!set) {{ set = new Set(); bus.set(topic, set); }}
      set.add(fn);
      return () => set.delete(fn);
    }},
    onContext(fn) {{
      ctxListeners.add(fn);
      return () => ctxListeners.delete(fn);
    }},
    resolveRoute(path) {{
      return MANIFEST.modules.find((m) => m.route && path.startsWith(m.route)) ?? null;
    }},
    async startRouter(containerSelector, routerOpts = {{}}) {{
      let active = null;
      const sync = async (rawPath) => {{
        const p = String(rawPath ?? (opts.window ?? globalThis.window)?.location?.pathname ?? "/");
        const hit = shellApi.resolveRoute(p);
        if (active && (!hit || hit.name !== active)) {{
          shellApi.unmount(active);
          active = null;
        }}
        if (hit && hit.name !== active) {{
          await shellApi.mount(hit.name, containerSelector, routerOpts.env ?? {{}});
          active = hit.name;
        }}
        routerOpts.onRoute?.(p, hit);
        return hit;
      }};
      const win = opts.window ?? globalThis.window;
      const onPop = () => {{ void sync(); }};
      win?.addEventListener?.("popstate", onPop);
      const initial = await sync(routerOpts.initialPath);
      return {{
        navigate: async (nextPath) => {{
          (opts.history ?? globalThis.history)?.pushState?.({{}}, "", nextPath);
          return sync(nextPath);
        }},
        stop: () => win?.removeEventListener?.("popstate", onPop),
        current: () => active,
        initial,
      }};
    }},
    async mount(name, containerSelector, env = {{}}) {{
      if (mounted.has(name)) shellApi.unmount(name);
      const meta = MANIFEST.modules.find((m) => m.name === name);
      if (!meta) throw new Error(`rt+ shell: módulo desconocido '${{name}}'`);
      const unsubs = [];
      const chunkShell = {{
        getSession: () => session,
        emit: (t, p) => shellApi.emit(t, p),
        onEvent: (t, fn) => {{ const u = shellApi.onEvent(t, fn); unsubs.push(u); return u; }},
        onContext: (fn) => {{ const u = shellApi.onContext(fn); unsubs.push(u); return u; }},
      }};
      const loadBridge = opts.importBridge ?? ((p) => import(p));
      const mod = await loadBridge(new URL(meta.bridge, import.meta.url).href);
      const wasmUrl = new URL(meta.wasm, import.meta.url);
      const bytes = opts.readWasm ? await opts.readWasm(meta.wasm) : await (await fetch(wasmUrl)).arrayBuffer();
      const rt = await mod.loadRtModule(bytes, {{
        document: doc,
        container: containerSelector,
        shell: chunkShell,
        ...env,
      }});
      const exp = rt.instance?.exports ?? rt;
      if (typeof exp.mount === "function" && typeof exp.__rt_alloc_str === "function") {{
        const enc = new TextEncoder().encode(String(containerSelector ?? ""));
        const ptr = exp.__rt_alloc_str(enc.length);
        new Uint8Array(exp.memory.buffer, ptr + 4, enc.length).set(enc);
        exp.mount(ptr);
      }} else if (typeof exp.init === "function") {{
        exp.init();
      }}
      mounted.set(name, {{ rt, exp, containerSelector, unsubs }});
      return rt;
    }},
    unmount(name) {{
      const entry = mounted.get(name);
      if (!entry) return false;
      mounted.delete(name);
      try {{ entry.exp?.unmount?.(); }} catch {{}}
      for (const u of entry.unsubs) try {{ u(); }} catch {{}}
      const el = doc?.querySelector?.(entry.containerSelector);
      if (el) el.textContent = "";
      return true;
    }},
    mountedCount: () => mounted.size,
  }};
  globalThis.__rtShell = shellApi;
  return shellApi;
}}
"#,
        manifest_obj = manifest.trim_end()
    )
}

/// Compila todos los chunks `[[modules]]` en `<out_dir>/chunks/` junto con `shell.wit`,
/// `manifest.json` y `rt-shell.mjs`.
pub fn build_modular_chunks(
    project_root: &Path,
    out_dir: &Path,
    config: &ProjectConfig,
    base_opts: &CompileOptions,
) -> Result<Vec<ChunkArtifact>, String> {
    let chunks_dir = out_dir.join("chunks");
    fs::create_dir_all(&chunks_dir).map_err(|e| format!("{}: {}", chunks_dir.display(), e))?;

    let mut artifacts = Vec::with_capacity(config.modules.len());
    for chunk in &config.modules {
        let entry_path = resolve_chunk_entry(project_root, chunk)?;
        let mut opts = base_opts.clone();
        if chunk.component {
            opts.target = Target::Wasm;
            opts.wit = true;
            opts.component = true;
        }
        let out = compile_file_with_options(&entry_path, &opts)?;
        if !out.warnings.is_empty() {
            eprint!("{}", out.warnings);
        }
        let wasm_file = format!("{}.wasm", chunk.name);
        let bridge_file = format!("{}.mjs", chunk.name);
        write_chunk_file(&chunks_dir.join(&wasm_file), &out.wasm_bytes)?;
        write_chunk_file(&chunks_dir.join(&bridge_file), out.js_bridge.as_bytes())?;

        let mut wit_rel = None;
        let mut component_rel = None;
        if chunk.component {
            if let Some(wit) = &out.wit_text {
                let wf = format!("{}.wit", chunk.name);
                write_chunk_file(&chunks_dir.join(&wf), wit.as_bytes())?;
                wit_rel = Some(wf);
            }
            if let Some(comp) = &out.component_bytes {
                let cf = format!("{}.component.wasm", chunk.name);
                write_chunk_file(&chunks_dir.join(&cf), comp)?;
                component_rel = Some(cf);
            }
        }
        artifacts.push(ChunkArtifact {
            name: chunk.name.clone(),
            route: chunk.route.clone().unwrap_or_default(),
            wasm_rel: wasm_file,
            bridge_rel: bridge_file,
            wit_rel,
            component_rel,
        });
    }

    write_chunk_file(&chunks_dir.join("shell.wit"), SHELL_WIT.as_bytes())?;
    let man = manifest_json(config, &artifacts);
    write_chunk_file(&chunks_dir.join("manifest.json"), man.as_bytes())?;
    let rt_js = shell_orchestrator_js(&man);
    write_chunk_file(&chunks_dir.join("rt-shell.mjs"), rt_js.as_bytes())?;
    Ok(artifacts)
}

fn resolve_chunk_entry(project_root: &Path, chunk: &ModuleChunkConfig) -> Result<PathBuf, String> {
    let path = project_root.join(&chunk.entry);
    let root = crate::paths::canonical(if project_root.as_os_str().is_empty() {
        Path::new(".")
    } else {
        project_root
    });
    match (crate::paths::canonical(&path), root) {
        (Ok(file), Ok(r)) if !file.starts_with(&r) => Err(crate::trf!(
            "el módulo '{}' ({}) está fuera de la carpeta del proyecto",
            "module '{}' ({}) is outside the project folder",
            chunk.name, chunk.entry
        )),
        (Ok(file), _) if file.is_file() => Ok(path),
        _ => Err(crate::trf!(
            "no existe la entrada '{}' del módulo '{}'",
            "entry '{}' of module '{}' does not exist",
            chunk.entry, chunk.name
        )),
    }
}

fn write_chunk_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("{}: {}", path.display(), e))
}
