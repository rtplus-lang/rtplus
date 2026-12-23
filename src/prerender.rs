use std::fs;
use std::path::Path;
use std::process::Command;

use crate::codegen::wasm_binary::{CompileOptions, Target};
use crate::compile_file_with_options;

#[derive(Debug, Clone)]
pub struct PrerenderOptions {
    pub entry_fn: String,
    pub root_selector: String,
    pub route: String,
    pub target: Target,
}

impl Default for PrerenderOptions {
    fn default() -> Self {
        Self {
            entry_fn: "init".to_string(),
            root_selector: "#app".to_string(),
            route: "/".to_string(),
            target: Target::Wasm,
        }
    }
}

/// Compila un archivo `.rt` y ejecuta su función de entrada sobre un DOM virtual serializable en Node.js.
pub fn prerender_file(path: &Path, opts: &PrerenderOptions) -> Result<String, String> {
    let compile_opts = CompileOptions {
        target: opts.target,
        ..crate::project::options_for(path)?
    };
    let compiled = compile_file_with_options(path, &compile_opts)?;

    let pid = std::process::id();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!("rtplus_ssr_{}_{}", pid, stamp));
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("no se pudo crear dir temporal '{}': {}", tmp_dir.display(), e))?;

    let wasm_path = tmp_dir.join("app.wasm");
    let mjs_path = tmp_dir.join("app.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes)
        .map_err(|e| format!("error escribiendo wasm temporal: {}", e))?;
    fs::write(&mjs_path, &compiled.js_bridge)
        .map_err(|e| format!("error escribiendo mjs temporal: {}", e))?;

    let (pathname, search) = match opts.route.split_once('?') {
        Some((p, s)) => (p.to_string(), format!("?{}", s)),
        None => (opts.route.clone(), String::new()),
    };
    let mjs_url = format!("file://{}", mjs_path.to_string_lossy());

    let runner_js = format!(
        r##"
import {{ loadRtModule }} from {mjs_url:?};

const VOID_TAGS = new Set([
  "area", "base", "br", "col", "embed", "hr", "img",
  "input", "link", "meta", "param", "source", "track", "wbr"
]);

const escHtml = (s) => String(s)
  .replace(/&/g, "&amp;")
  .replace(/</g, "&lt;")
  .replace(/>/g, "&gt;");

const escAttr = (s) => escHtml(s).replace(/"/g, "&quot;");

const makeEl = (tag) => {{
  const classes = new Set();
  let text = "", html = "";
  const clear = () => {{
    for (const c of el.children) c.parent = null;
    el.children = [];
    text = html = "";
  }};
  const el = {{
    tag: String(tag).toLowerCase(),
    value: "",
    // Como en el navegador, escribir texto o HTML sustituye a los hijos.
    get textContent() {{ return text + el.children.map(c => c.textContent).join(""); }},
    set textContent(v) {{ clear(); text = String(v ?? ""); }},
    get innerHTML() {{ return inner(el); }},
    set innerHTML(v) {{ clear(); html = String(v ?? ""); }},
    get content() {{ return html !== "" ? html : escHtml(text); }},
    get className() {{ return el.attrs["class"] ?? ""; }},
    set className(v) {{ el.setAttribute("class", v); }},
    attrs: {{}},
    style: Object.defineProperties({{}}, {{
      // Como en el navegador, un valor con `;` no es válido.
      setProperty: {{ value(k, v) {{ if (!v.includes(";")) this[k] = v; }} }},
      removeProperty: {{ value(k) {{ delete this[k]; }} }},
    }}),
    children: [],
    parent: null,
    classList: {{
      add(c) {{ String(c).split(/\s+/).filter(Boolean).forEach(x => classes.add(x)); el.attrs["class"] = Array.from(classes).join(" "); }},
      remove(c) {{ classes.delete(c); if (classes.size === 0) delete el.attrs["class"]; else el.attrs["class"] = Array.from(classes).join(" "); }},
    }},
    appendChild(c) {{
      if (!c) return;
      if (c.parent) c.parent.children = c.parent.children.filter(x => x !== c);
      c.parent = el;
      el.children.push(c);
    }},
    insertBefore(c, ref) {{
      if (!c) return;
      if (c.parent) c.parent.children = c.parent.children.filter(x => x !== c);
      c.parent = el;
      if (!ref) {{ el.children.push(c); return; }}
      const idx = el.children.indexOf(ref);
      if (idx >= 0) el.children.splice(idx, 0, c);
      else el.children.push(c);
    }},
    remove() {{
      if (el.parent) el.parent.children = el.parent.children.filter(x => x !== el);
      el.parent = null;
    }},
    setAttribute(k, v) {{
      if (k === "class") {{
        classes.clear();
        String(v).split(/\s+/).filter(Boolean).forEach(x => classes.add(x));
      }}
      el.attrs[k] = String(v);
    }},
    removeAttribute(k) {{
      if (k === "class") classes.clear();
      delete el.attrs[k];
    }},
    addEventListener() {{}},
  }};
  return el;
}};

const selectOption = (node, value) => {{
  for (const c of node.children) {{
    if (c.tag !== "option") selectOption(c, value);
    else if ((c.attrs["value"] ?? c.textContent) === value) c.attrs["selected"] = "";
  }}
}};

const renderNode = (node) => {{
  if (node.tag === "select" && node.value) selectOption(node, node.value);
  const attrs = {{ ...node.attrs }};
  if (node.tag !== "select" && node.value !== undefined && node.value !== "" && !("value" in attrs)) {{
    attrs["value"] = node.value;
  }}
  const stylePairs = Object.entries(node.style).filter(([, v]) => v !== "" && v != null);
  if (stylePairs.length > 0) {{
    const own = attrs["style"] ? [attrs["style"]] : [];
    attrs["style"] = [...own, ...stylePairs.map(([k, v]) => `${{k}}:${{v}}`)].join(";");
  }}
  const attrStr = Object.entries(attrs)
    .map(([k, v]) => ` ${{k}}="${{escAttr(v)}}"`)
    .join("");
  if (VOID_TAGS.has(node.tag)) {{
    return `<${{node.tag}}${{attrStr}} />`;
  }}
  return `<${{node.tag}}${{attrStr}}>${{inner(node)}}</${{node.tag}}>`;
}};

// El texto o HTML puesto antes de añadir hijos va delante de ellos.
const inner = (node) => node.content + node.children.map(renderNode).join("");

const rootEl = makeEl("div");
const mockDoc = {{
  querySelector(s) {{ return s === {root_sel:?} ? rootEl : null; }},
  getElementById(id) {{ return ("#" + id) === {root_sel:?} ? rootEl : null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};
const mockLoc = {{ pathname: {pathname:?}, search: {search:?}, hash: "" }};
const mockHistory = {{ pushState(_s, _t, url) {{
  const q = String(url).indexOf("?");
  mockLoc.pathname = q >= 0 ? url.slice(0, q) : url;
  mockLoc.search = q >= 0 ? url.slice(q) : "";
}} }};
const noopStorage = {{ getItem() {{ return null; }}, setItem() {{}} }};

globalThis.requestAnimationFrame ??= () => 0;
const mod = await loadRtModule({wasm:?}, {{
  document: mockDoc,
  simulated: true,
  location: mockLoc,
  history: mockHistory,
  localStorage: noopStorage,
  // La salida normal es el HTML.
  console: {{ log: console.error, warn: console.error, error: console.error }},
}});
const entry = mod.exports[{entry_fn:?}];
if (typeof entry !== "function") {{
  throw new Error("La función de entrada '" + {entry_fn:?} + "' no está exportada");
}}
entry();
const html = inner(rootEl);
// Sin `exit`, un temporizador o un socket abiertos dejarían el proceso esperando.
process.stdout.write(html, () => process.exit(0));
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy(),
        root_sel = opts.root_selector,
        pathname = pathname,
        search = search,
        entry_fn = opts.entry_fn,
    );

    let out = Command::new("node")
        .arg("--input-type=module")
        .arg("-e")
        .arg(&runner_js)
        .output()
        .map_err(|e| format!("no se pudo ejecutar node para prerender: {}", e))?;

    let _ = fs::remove_dir_all(&tmp_dir);

    if !out.status.success() {
        return Err(format!(
            "prerender falló:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Inyecta el HTML pre-renderizado en una plantilla HTML usando `<!--rt-ssr-->` o el contenedor `id="..."`.
pub fn inject_into_template(template_html: &str, root_selector: &str, rendered_html: &str) -> String {
    if template_html.contains("<!--rt-ssr-->") {
        return template_html.replace("<!--rt-ssr-->", rendered_html);
    }
    if let Some(id_name) = root_selector.strip_prefix('#') {
        for needle in [format!("id=\"{}\"", id_name), format!("id='{}'", id_name)] {
            if let Some(id_pos) = template_html.find(&needle) {
                if let Some(gt_rel) = template_html[id_pos..].find('>') {
                    let insert_at = id_pos + gt_rel + 1;
                    let mut out = String::with_capacity(template_html.len() + rendered_html.len());
                    out.push_str(&template_html[..insert_at]);
                    out.push_str(rendered_html);
                    out.push_str(&template_html[insert_at..]);
                    return out;
                }
            }
        }
    }
    format!("{}\n{}", template_html, rendered_html)
}
