use std::fs;
use std::path::Path;
use std::process::Command;

use crate::codegen::wasm_binary::WasmFlags;
use crate::compile_file_with_options;

#[derive(Debug, Clone)]
pub struct PrerenderOptions {
    pub entry_fn: String,
    pub root_selector: String,
    pub route: String,
    pub wasm: WasmFlags,
}

impl Default for PrerenderOptions {
    fn default() -> Self {
        Self {
            entry_fn: "init".to_string(),
            root_selector: "#app".to_string(),
            route: "/".to_string(),
            wasm: WasmFlags::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PrerenderResult {
    pub html: String,
    pub title: String,
    pub head_html: String,
}

/// Compila un archivo `.rt` y ejecuta su función de entrada sobre un DOM virtual serializable en Node.js.
pub fn prerender_file(path: &Path, opts: &PrerenderOptions) -> Result<String, String> {
    prerender_with_head(path, opts).map(|r| r.html)
}

/// Como `prerender_file`, devolviendo también el `<title>` y metadatos de `<head>` emitidos.
pub fn prerender_with_head(path: &Path, opts: &PrerenderOptions) -> Result<PrerenderResult, String> {
    let compile_opts = opts.wasm.apply(crate::project::options_for(path)?);
    let compiled = compile_file_with_options(path, &compile_opts)?;

    let pid = std::process::id();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!("rtplus_ssr_{}_{}", pid, stamp));
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| crate::trf!("no se pudo crear dir temporal '{}': {}", "could not create temporary directory '{}': {}", tmp_dir.display(), e))?;

    let wasm_path = tmp_dir.join("app.wasm");
    let mjs_path = tmp_dir.join("app.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes)
        .map_err(|e| crate::trf!("error escribiendo wasm temporal: {}", "error writing temporary wasm: {}", e))?;
    fs::write(&mjs_path, &compiled.js_bridge)
        .map_err(|e| crate::trf!("error escribiendo mjs temporal: {}", "error writing temporary mjs: {}", e))?;

    let (pathname, search) = match opts.route.split_once('?') {
        Some((p, s)) => (p.to_string(), format!("?{}", s)),
        None => (opts.route.clone(), String::new()),
    };
    let mjs_url = crate::paths::to_url(&mjs_path);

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
    get rawText() {{ return text; }},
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

const arbolEl = (node) => {{
  if (!node.tag) return {{ tag: "", attrs: {{}}, text: String(node.rawText ?? node.textContent ?? ""), children: [] }};
  const attrs = {{ ...node.attrs }};
  return {{ tag: node.tag, attrs, text: String(node.rawText ?? ""), children: node.children.map(arbolEl) }};
}};
const arbolPagina = () => rootEl.children.map(arbolEl);

const renderNode = (node) => {{
  if (!node.tag) return node.content;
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
  if (node.tag === "script") {{
    return `<script${{attrStr}}>${{node.rawText.replace(/<\/script/gi, "<\\/script")}}</script>`;
  }}
  return `<${{node.tag}}${{attrStr}}>${{inner(node)}}</${{node.tag}}>`;
}};

// El texto o HTML puesto antes de añadir hijos va delante de ellos.
const inner = (node) => node.content + node.children.map(renderNode).join("");

const rootEl = makeEl("div");
const headEl = makeEl("head");
headEl.querySelector = (sel) => {{
  const m = String(sel).match(/^([a-z]+)\[([a-z-]+)="([^"]*)"\]$/i);
  if (!m) return null;
  const [, tag, attr, val] = m;
  return headEl.children.find((c) => c.tag === tag && c.attrs[attr] === val) ?? null;
}};
const mockDoc = {{
  title: "",
  head: headEl,
  querySelector(s) {{ return s === {root_sel:?} ? rootEl : null; }},
  getElementById(id) {{
    if (("#" + id) === {root_sel:?}) return rootEl;
    return headEl.children.find((c) => c.attrs["id"] === id) ?? null;
  }},
  createElement(tag) {{ return makeEl(tag); }},
  createTextNode(t) {{ const n = makeEl(""); n.textContent = t; return n; }},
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
process.stderr.write("RTPLUS_ARBOL " + JSON.stringify(arbolPagina()) + "\n");
const payload = JSON.stringify({{
  html: inner(rootEl),
  title: String(mockDoc.title || ""),
  head: headEl.children.map(renderNode).join("\n  "),
}});
// Sin `exit`, un temporizador o un socket abiertos dejarían el proceso esperando.
process.stdout.write(payload, () => process.exit(0));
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
        .map_err(|e| crate::trf!("no se pudo ejecutar node para prerender: {}", "could not run node for prerender: {}", e))?;

    let _ = fs::remove_dir_all(&tmp_dir);

    if !out.status.success() {
        return Err(crate::trf!(
            "prerender falló:\n{}",
            "prerender failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let (stderr, arboles) = crate::html::arbol::partir_stderr(&String::from_utf8_lossy(&out.stderr));
    eprint!("{stderr}");
    let mut avisos = Vec::new();
    for json in &arboles {
        avisos.extend(crate::html::arbol::avisos_json(json, &opts.route));
    }
    if !avisos.is_empty() {
        eprint!("{}", crate::html::comprobar::texto_avisos(&avisos));
        if compile_opts.strict {
            return Err(crate::i18n::tr(
                "la página dibujada tiene HTML inválido",
                "the rendered page has invalid HTML",
            )
            .to_string());
        }
    }
    let raw = String::from_utf8_lossy(&out.stdout);
    let get_str = |key: &str| -> String {
        let pat = format!("\"{}\":\"", key);
        let Some(start) = raw.find(&pat) else { return String::new() };
        let bytes = raw.as_bytes();
        let mut i = start + pat.len();
        let mut out = String::new();
        while i < bytes.len() {
            match bytes[i] {
                b'"' => break,
                b'\\' if i + 1 < bytes.len() => {
                    i += 1;
                    match bytes[i] {
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'u' if i + 4 < bytes.len() => {
                            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 5])
                                && let Ok(cp) = u16::from_str_radix(hex, 16)
                                && let Some(ch) = char::from_u32(u32::from(cp))
                            {
                                out.push(ch);
                            }
                            i += 4;
                        }
                        other => out.push(other as char),
                    }
                }
                _ => {
                    let rest = &raw[i..];
                    let ch = rest.chars().next().unwrap();
                    out.push(ch);
                    i += ch.len_utf8();
                    continue;
                }
            }
            i += 1;
        }
        out
    };
    Ok(PrerenderResult {
        html: get_str("html"),
        title: get_str("title"),
        head_html: get_str("head"),
    })
}

/// Inyecta también `<title>` y etiquetas de `<head>` emitidas durante el SSR.
pub fn inject_into_template_with_head(
    template_html: &str,
    root_selector: &str,
    res: &PrerenderResult,
) -> String {
    let mut html = inject_into_template(template_html, root_selector, &res.html);
    if !res.title.is_empty()
        && let Some(t0) = html.find("<title>")
        && let Some(t1) = html[t0..].find("</title>")
    {
        let esc = res.title.replace('&', "&amp;").replace('<', "&lt;");
        html.replace_range(t0..t0 + t1 + 8, &format!("<title>{}</title>", esc));
    }
    if !res.head_html.is_empty() {
        if res.head_html.contains("name=\"description\"")
            && let Some(d0) = html.find("<meta name=\"description\"")
            && let Some(d1) = html[d0..].find('>')
        {
            html.replace_range(d0..d0 + d1 + 1, "");
        }
        if let Some(pos) = html.find("</head>") {
            html.insert_str(pos, &format!("  {}\n", res.head_html));
        }
    }
    html
}

/// Inyecta el HTML pre-renderizado en una plantilla HTML usando `<!--rt-ssr-->` o el contenedor `id="..."`.
pub fn inject_into_template(template_html: &str, root_selector: &str, rendered_html: &str) -> String {
    if template_html.contains("<!--rt-ssr-->") {
        return template_html.replace("<!--rt-ssr-->", rendered_html);
    }
    if let Some(id_name) = root_selector.strip_prefix('#') {
        for needle in [format!("id=\"{}\"", id_name), format!("id='{}'", id_name)] {
            if let Some(id_pos) = template_html.find(&needle)
                && let Some(gt_rel) = template_html[id_pos..].find('>') {
                    let insert_at = id_pos + gt_rel + 1;
                    let mut out = String::with_capacity(template_html.len() + rendered_html.len());
                    out.push_str(&template_html[..insert_at]);
                    out.push_str(rendered_html);
                    out.push_str(&template_html[insert_at..]);
                    return out;
                }
        }
    }
    format!("{}\n{}", template_html, rendered_html)
}
