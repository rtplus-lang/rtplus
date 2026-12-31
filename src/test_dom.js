// Página simulada de `rtplus test`: lo justo para pulsar, escribir y mover el foco como una
// persona. No calcula estilos ni la validación propia del navegador; las variables CSS
// se guardan con los atributos, para leerlas con `test_attr`.
let micro = [], winOn = [], saved = "";
const settle = () => { while (micro.length) micro.shift()(); };
const squash = (s) => s.replace(/\s+/g, " ").trim();
class El {
  constructor(tag) { this.localName = tag; this.attrs = new Map(); this.kids = []; this.on = {}; this.own = ""; this.parentNode = null; this.style = { setProperty: (k, v) => this.attrs.set(k, v), removeProperty: (k) => this.attrs.delete(k) }; this.checked = false; this.open = false; this.scrollTop = 0; }
  get id() { return this.attrs.get("id") ?? ""; }
  get className() { return this.attrs.get("class") ?? ""; }
  set className(v) { this.attrs.set("class", v); }
  get classList() {
    const all = () => this.className.split(/\s+/).filter(Boolean);
    return {
      add: (c) => { if (!all().includes(c)) this.className = [...all(), c].join(" "); },
      remove: (c) => { this.className = all().filter((x) => x !== c).join(" "); },
      contains: (c) => all().includes(c),
    };
  }
  get type() { return this.attrs.get("type") ?? (this.localName === "button" ? "submit" : this.localName === "input" ? "text" : ""); }
  get target() { return this.attrs.get("target") ?? ""; }
  get disabled() { return this.attrs.has("disabled"); }
  get origin() { return new URL(this.attrs.get("href") ?? "", location.origin + location.pathname).origin; }
  get value() { return this.val ?? this.attrs.get("value") ?? (this.localName === "option" ? this.text() : this.localName === "select" ? this.all().find((e) => e.localName === "option")?.value ?? "" : ""); }
  set value(v) { this.val = String(v); }
  get textContent() { return this.own + this.kids.map((k) => k.textContent).join(""); }
  set textContent(v) { for (const k of [...this.kids]) k.remove(); this.own = v; }
  set innerHTML(v) { this.textContent = v; }
  // Dos elementos seguidos se separan; un texto sin etiqueta va pegado, como en el navegador.
  text() { return squash(this.raw()); }
  raw() { return this.kids.reduce((s, k, i) => s + (k.localName && (this.kids[i - 1]?.localName ?? "x") ? " " : "") + k.raw(), this.own); }
  all() { return this.kids.flatMap((k) => [k, ...k.all()]); }
  contains(e) { for (; e; e = e.parentNode) if (e === this) return true; return false; }
  closest(test) { for (let e = this; e; e = e.parentNode) if (test(e)) return e; return null; }
  get isConnected() { return document.body.contains(this); }
  setAttribute(k, v) { this.attrs.set(k, v); }
  getAttribute(k) { return this.attrs.get(k) ?? null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  appendChild(c) { return this.insertBefore(c, null); }
  insertBefore(c, r) {
    c.remove();
    this.kids.splice(r ? this.kids.indexOf(r) : this.kids.length, 0, c);
    c.parentNode = this;
    return c;
  }
  remove() {
    if (!this.parentNode) return;
    if (this.contains(document.activeElement)) document.activeElement = document.body;
    this.parentNode.kids.splice(this.parentNode.kids.indexOf(this), 1);
    this.parentNode = null;
  }
  addEventListener(t, f) { (this.on[t] ??= []).push(f); }
  removeEventListener(t, f) { this.on[t] = (this.on[t] ?? []).filter((x) => x !== f); }
  // Devuelve `false` si alguien evitó la acción del navegador.
  fire(type, more = {}, bubbles = true) {
    let stop = false, ok = true;
    const ev = { type, target: this, button: 0, ...more, preventDefault() { ok = false; }, stopPropagation() { stop = true; } };
    for (let e = this; e && !stop; e = bubbles ? e.parentNode : null) for (const f of [...(e.on[type] ?? [])]) f(ev);
    return ok;
  }
  get focusable() {
    return !this.disabled && this.type !== "hidden"
      && (["button", "input", "select", "textarea", "summary"].includes(this.localName) || (this.localName === "a" && this.attrs.has("href")) || this.attrs.has("tabindex"));
  }
  focus() {
    const old = document.activeElement;
    if (old === this || !this.focusable || !this.isConnected || !reachable(this)) return;
    old.leave(this);
    if (document.activeElement === this) this.fire("focus", {}, false);
  }
  // Deja el foco y lo pasa a `next`.
  leave(next) {
    document.activeElement = next;
    if (this === document.body) return;
    if (this.typed) { this.typed = false; this.fire("change"); }
    this.fire("blur", {}, false);
  }
  showModal() {
    this.open = true;
    this.back = document.activeElement;
    modals.push(this);
    const inside = this.all().filter((e) => e.focusable);
    document.activeElement = document.body;
    (inside.find((e) => e.attrs.has("autofocus")) ?? inside[0])?.focus();
  }
  close() {
    if (!this.open) return;
    this.open = false;
    modals = modals.filter((m) => m !== this);
    if (this.contains(document.activeElement)) document.activeElement = document.body;
    this.back?.focus();
    micro.push(() => this.fire("close", {}, false));
  }
  getContext() { return null; }
}
let modals = [];
const document = {
  documentElement: new El("html"),
  body: new El("body"), activeElement: null, title: "",
  createElement: (t) => new El(t),
  createTextNode: (t) => { const e = new El(""); e.own = t; return e; },
  getElementById: (id) => document.body.all().find((e) => e.id === id) ?? null,
  // La página trae ya el elemento raíz que pida la aplicación.
  querySelector(sel) {
    const found = select(sel)[0];
    if (found || !/^#[\w-]+$/.test(sel)) return found ?? null;
    const e = document.body.appendChild(new El("div"));
    e.setAttribute("id", sel.slice(1));
    return e;
  },
};
const resetPage = () => {
  micro = []; winOn = []; modals = []; saved = "";
  document.documentElement = new El("html");
  document.body = new El("body"); document.activeElement = document.body; document.title = "";
};
const reachable = (e) => !modals.length || modals.at(-1).contains(e);
// Selectores sencillos: `tbody tr`, `.campo`, `#id`, `[role="alert"]`, `li.hecho`.
const select = (sel) => {
  const parts = sel.match(/(?:\[[^\]]*\]|[^\s\[])+/g) ?? [];
  const steps = parts.map((p) => {
    const m = p.match(/[#.]?[\w-]+|\*|\[[^\]]+\]/g) ?? [];
    if (!m.length || m.join("") !== p) throw new Error(`selector no admitido: ${sel}`);
    const tests = m.map((t) => {
      if (t === "*") return () => true;
      if (t[0] === "#") return (e) => e.id === t.slice(1);
      if (t[0] === ".") return (e) => e.classList.contains(t.slice(1));
      if (t[0] !== "[") return (e) => e.localName === t;
      const [, k, v] = t.match(/^\[([\w-]+)(?:="?([^"\]]*)"?)?\]$/) ?? [];
      if (!k) throw new Error(`selector no admitido: ${sel}`);
      return (e) => e.hasAttribute(k) && (v === undefined || e.getAttribute(k) === v);
    });
    return (e) => tests.every((t) => t(e));
  });
  const last = steps.at(-1);
  return !last ? [] : [document.documentElement, ...document.body.all()].filter((e) => {
    if (!last(e)) return false;
    let up = e.parentNode;
    for (const s of steps.slice(0, -1).reverse()) {
      while (up && !s(up)) up = up.parentNode;
      if (!up) return false;
      up = up.parentNode;
    }
    return true;
  });
};
const labelled = (e) => document.body.all().find((l) => l.localName === "label" && (l.attrs.get("for") ? l.attrs.get("for") === e.id : l.contains(e)));
const nameOf = (e) => squash(e.getAttribute("aria-label")
  ?? (["input", "select", "textarea"].includes(e.localName) ? labelled(e)?.text() ?? e.getAttribute("placeholder") ?? "" : e.text()));
// Un botón, enlace o campo por el nombre que se lee en pantalla; si no hay, un selector.
const find = (target) => {
  settle();
  if (!/^[#.\[]/.test(target)) {
    const named = document.body.all().filter((e) => (e.focusable || e.disabled) && nameOf(e) === target);
    const hit = named.find(reachable) ?? named[0];
    if (hit) return hit;
  }
  let hit;
  try { hit = select(target)[0]; } catch { /* era un nombre */ }
  if (!hit) throw new Error(`no hay ningún elemento «${target}»`);
  return hit;
};
const usable = (target) => {
  const e = find(target);
  if (!reachable(e)) throw new Error(`«${target}» está detrás de un diálogo abierto`);
  return e;
};
// Con el ratón. El foco se mueve al pulsar, antes del clic: a lo pulsado o a lo que lo contiene, y
// si nada admite el foco, el campo que lo tenía lo pierde. Si al perderlo la página quita lo
// pulsado, no hay clic.
const mouse = (e) => {
  if (e.closest((x) => x.disabled)) return;
  if (e.fire("mousedown")) {
    const to = e.closest((x) => x.focusable), old = document.activeElement;
    if (to) to.focus(); else if (old !== document.body) old.leave(document.body);
  }
  settle();
  if (!e.isConnected) return;
  e.fire("mouseup");
  activate(e);
};
// Con el teclado.
const press = (e) => {
  if (e.closest((x) => x.disabled)) return;
  e.focus();
  activate(e);
};
const activate = (e) => {
  const box = e.localName === "input" && (e.type === "checkbox" || e.type === "radio"), was = e.checked;
  if (box) e.checked = e.type === "radio" || !was;
  if (!e.fire("click")) { if (box) e.checked = was; return; }
  if (box) { if (e.checked !== was) { e.fire("input"); e.fire("change"); } return; }
  const link = e.closest((x) => x.localName === "a" && x.attrs.has("href"));
  const button = e.closest((x) => x.localName === "button");
  const label = e.closest((x) => x.localName === "label");
  if (link) go(link.getAttribute("href"), false);
  else if (button) { if (button.type === "submit" && button.isConnected) button.closest((x) => x.localName === "form")?.fire("submit"); }
  else if (label) {
    const field = document.body.all().find((x) => x.focusable && labelled(x) === label);
    if (field) { if (field.type === "checkbox" || field.type === "radio") press(field); else field.focus(); }
  }
};
const go = (path, traverse) => {
  const u = new URL(path, location.origin + location.pathname + location.search), hash = u.hash !== location.hash;
  Object.assign(location, { origin: u.origin, pathname: u.pathname, search: u.search, hash: u.hash });
  for (const [t, f] of [...winOn]) if ((t === "popstate" && traverse) || (t === "hashchange" && hash)) f({ type: t });
};
const keyDown = (e, key) => {
  const [name, shift] = key.startsWith("Shift+") ? [key.slice(6), true] : [key, false];
  if (!e.fire("keydown", { key: name, shiftKey: shift })) return;
  if (name === "Tab") {
    const ring = (modals.at(-1) ?? document.body).all().filter((x) => x.focusable && x.attrs.get("tabindex") !== "-1");
    const at = ring.indexOf(document.activeElement);
    ring[(shift ? (at < 0 ? ring.length : at) + ring.length - 1 : at + 1) % ring.length]?.focus();
  } else if (name === "Escape" && modals.length) {
    const d = modals.at(-1);
    if (d.fire("cancel", {}, false)) d.close();
  } else if (e.localName === "button" || (name === "Enter" && e.localName === "a")) {
    if (name === "Enter" || name === " ") press(e);
  } else if (name === " " && e.type === "checkbox") press(e);
  else if (name === "Enter" && e.localName === "input") {
    if (e.typed) { e.typed = false; e.fire("change"); }
    const form = e.closest((x) => x.localName === "form");
    const send = form?.all().find((x) => x.localName === "button" && x.type === "submit");
    if (send) { if (!send.disabled) form.fire("submit"); } else if (form?.all().filter((x) => x.localName === "input").length === 1) form.fire("submit");
  }
};
const page = {
  test_click(t) { mouse(usable(readStr(t))); settle(); },
  test_type(t, s) {
    const name = readStr(t), text = readStr(s), e = usable(name);
    if (!["input", "textarea", "select"].includes(e.localName) || e.type === "checkbox" || e.disabled || e.hasAttribute("readonly")) throw new Error(`no se puede escribir en «${name}»`);
    if (e.localName === "select" && !e.all().some((o) => o.localName === "option" && o.value === text)) throw new Error(`«${name}» no tiene la opción «${text}»`);
    e.focus();
    e.value = text;
    if (e.localName !== "select") e.typed = true;
    e.fire("input");
    if (e.localName === "select") e.fire("change");
    settle();
  },
  // Con "" la tecla llega a lo que tenga el foco.
  test_key(t, k) {
    const name = readStr(t), key = readStr(k);
    settle();
    const e = name ? usable(name) : document.activeElement;
    if (name) e.focus();
    keyDown(e, key);
    settle();
  },
  test_text: (t) => writeStr(find(readStr(t)).text()),
  test_value(t) { const e = find(readStr(t)); return writeStr(e.type === "checkbox" ? String(e.checked) : e.value); },
  test_attr: (t, a) => writeStr(find(readStr(t)).getAttribute(readStr(a)) ?? ""),
  test_count(t) { settle(); return select(readStr(t)).length; },
  // Elige un archivo en un campo, como si la persona lo buscara en su equipo.
  test_file(t, n, mime, s) {
    const e = usable(readStr(t)), text = readStr(s);
    if (e.type !== "file") throw new Error("test_file necesita un campo de archivo");
    const read = { catch() { return read; }, then(f) { micro.push(() => f(text)); } };
    e.files = [{ name: readStr(n), type: readStr(mime), size: new TextEncoder().encode(text).length, text: () => read }];
    e.fire("change");
    settle();
  },
  test_saved_file: () => writeStr(saved),
  test_focused() { settle(); const e = document.activeElement; return writeStr(e.id ? "#" + e.id : nameOf(e)); },
  test_go(p) { settle(); go(readStr(p), true); settle(); },
  test_path: () => writeStr(location.pathname + location.search + location.hash),
};
const arbolEl = (e) => {
  if (!e.localName) return { tag: "", attrs: {}, text: e.own || "", children: [] };
  const attrs = {};
  for (const [k, v] of e.attrs) attrs[k] = v;
  return { tag: e.localName, attrs, text: e.own || "", children: e.kids.map(arbolEl) };
};
const arbolPagina = () => {
  const kids = document.body.kids;
  if (kids.length === 1 && kids[0].localName === "div") return kids[0].kids.map(arbolEl);
  return kids.map(arbolEl);
};
