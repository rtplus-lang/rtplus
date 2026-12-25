// rt+ micro-bridge for "shop" (debug)
const dec = new TextDecoder("utf-8", { ignoreBOM: true });
export function readStr(memory, ptr) {
  if (!memory || !ptr) return "";
  const len = new DataView(memory.buffer).getUint32(ptr, true);
  return dec.decode(new Uint8Array(memory.buffer, ptr + 4, len));
}
const halted = (why, at) => `rt+ se detuvo${at ? ` en ${at}` : ""}: ${why}`;
const FILES = ["shop.rt", "std/api", "std/http", "std/json", "std/time", "std/app", "std/ui", "std/dom", "std/list", "std/router", "std/test"];
const CALLS = "qDGkFAGAOAaAuLAGA+BAGAuBAGAqCAOF5QAGA4BAGA0BAmBKyJAGAmBAGA+BAOA4CAGA6JAGAUAMN7gBQoplCEwKCgKC8KCgKCoPCwbC4ICEAIKgJCsCKoGCgGvBkEwBEAgBiB8JCsJCsBGwUG8FCoDCoEFkCKkFC8BC4EvDgCwDgCC8HCwCDoCGcPEAWO8BCgEC4FK4CCwCLkCO0DREAgBQgCCoFC8BCkFCkFC4EF8CIoCNEAUSoBCYCkDGsECoFCoFC8FE8FEkGCSCtCAGAIAcDvDI8xGAoGCsGCsGCIAcC8fAEAgBC0GAEAOC4FAQAcCwgBAEACC8GAEAEKgGA4GC0CCsCCoEHEAGC0DAIASC0cAEACC8FAaKhEAGAGAGA5CAGAIAGACAGAqBAGApBAGAWAEL2GCgzGA", NAMES = ["json_stringify", "json_write", "json_parse_val", "json_parse_arr", "json_parse_obj", "json_parse", "api_try", "api_result", "api_fields", "ui_same_options", "ui_mount_before", "ui_unmount", "ui_patch_same", "ui_patch", "ui_render", "", "", "app_step", "", "app_draw", "", "", "app_restore", "", "app_redraw"];
let callTable;
const readCalls = () => {
  const table = new Map();
  let i = 0, func = 0, at = 0, file = 0, line = 0, names = NAMES.values();
  const next = () => {
    let v = 0, s = 0, d;
    do { d = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".indexOf(CALLS[i++]); v |= (d & 31) << s; s += 5; } while (d & 32);
    return v & 1 ? -(v >>> 1) : v >>> 1;
  };
  while (i < CALLS.length) {
    const f = next();
    func += f >> 1;
    file += next(); line += next();
    const own = { name: f & 1 ? names.next().value : null, std: FILES[file]?.startsWith("std/"), file, line, calls: [] };
    for (let n = next(); n > 0; n--) {
      const d = next();
      at += d >> 1;
      if (d & 1) file += next();
      own.calls.push([at, file, line += next()]);
    }
    table.set(func, own);
  }
  return table;
};
// Funciones del programa que hay en la pila de un error, de la última llamada a la primera.
const framesOf = (err) => {
  const out = [];
  let from;
  for (const [, url, id, pos] of String(err?.stack ?? "").matchAll(/([^\s(\x40]*)wasm-function\[([^\]]+)\](?::0x([\da-f]+))?/g)) {
    // En la pila puede haber otro módulo, con otros números.
    if (url !== (from ??= url)) continue;
    callTable ??= readCalls();
    // Safari puede dar el nombre en vez del número.
    const short = id.replace(/^m\d+__(?=.)/, "").replace(/(?<=.)__.*$/, "");
    const f = callTable.get(Number(id))  ?? [...callTable.values()].find((o) => o.name && o.name === short);
    if (!f) continue;
    let { file, line } = f;
    for (const [at, inFile, inLine] of pos ? f.calls : []) if (at <= parseInt(pos, 16)) { file = inFile; line = inLine; }
    out.push({ f, file, line });
  }
  return out;
};
// `go` con sitio en los errores para más llamadas que las diez de Chrome.
const canFrames = Error.stackTraceLimit < 100 && Reflect.set(Error, "stackTraceLimit", Error.stackTraceLimit);
const withFrames = (go) => {
  const was = Error.stackTraceLimit;
  if (!canFrames || was >= 100) return go();
  Error.stackTraceLimit = 100;
  try { return go(); } finally { Error.stackTraceLimit = was; }
};
// Línea del programa que se está ejecutando, si se sabe.
const whereNow = () => withFrames(() => framesOf(new Error())).find((o) => !o.f.std);
const placeOf = (o) => (o ? `${FILES[o.file] ?? "?"}:${o.line}` : "");
export function explain(err, con) {
  if (err?.rtWhy || !/call stack|too much recursion/i.test(err?.message)) return err;
  const all = framesOf(err), own = all.filter((o) => !o.f.std);
  const again = own.filter((o, i) => own.some((p, j) => j > i && p.f === o.f));
  const last = again.find((o) => o.f.name) ?? again[0] ?? all.find((o) => o.f.name != null) ?? own[0];
  const from = own[own.indexOf(last) + 1] ?? last, name = last?.f.name;
  const place = placeOf(from), who = name ? `; la última, a '${name}'` : name === "" ? "; la última, a una función anónima" : "";
  const why = `demasiadas llamadas anidadas${who}. Revisa que ninguna función se llame a sí misma sin parar`;
  // La consola muestra `stack`, que el navegador escribió con su propio mensaje.
  Object.assign(err, { stack: String(err.stack ?? "").replace(err.message, halted(why, place)), message: halted(why, place), rtWhy: why, rtAt: place, rtLine: from?.line, rtCol: 0, rtFile: from?.file });
  con?.error(err.message);
  return err;
}
const guard = (exports, con) => Object.fromEntries(Object.entries(exports).map(([k, f]) =>
  [k, typeof f === "function" ? (...a) => { try { return withFrames(() => f(...a)); } catch (e) { throw explain(e, con); } } : f]));
const enc = new TextEncoder();
function writeStr(instance, str) {
  const bytes = enc.encode(str);
  const ptr = instance.exports.__rt_alloc_str(bytes.length);
  new Uint8Array(instance.exports.memory.buffer, ptr + 4, bytes.length).set(bytes);
  return ptr;
}
export function createRtImports(getInstance, env = {}, gc = null) {
  const doc = env.document ?? globalThis.document;
  const con = env.console ?? globalThis.console;
  let noted = null;
  if (env.extraImports?.rt) gc = null;
  const live = getInstance, held = new Set(), CBS = ["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"];
  const hold = (...ps) => { held.add(ps); return ps; };
  const forget = (e) => { if (e) for (const k of CBS) if (e[k]) e[k] = null; };
  let queued = false;
  if (gc) getInstance = () => {
    if (!queued) { queued = true; queueMicrotask(() => { queued = false; gc.collect?.(); }); }
    return live();
  };
  const mem = () => getInstance()?.exports?.memory;
  const handles = [null];
  const reg = (el) => el ? (handles.push(el) - 1) : 0;
  if (gc) gc.collect = () => {
    const x = live()?.exports;
    if (!x?.__rt_gc_due()) return;
    x.__rt_gc_begin();
    for (const p of gc.pins) x.__rt_gc_mark(p);
    for (const ps of held) for (const p of ps) x.__rt_gc_mark(p);
    for (const e of handles) if (e) { for (const k of CBS) if (e[k]) x.__rt_gc_mark(e[k]); for (const s of e.__rtEv ?? []) if (s.cb) x.__rt_gc_mark(s.cb); }
    x.__rt_gc_end();
  };
  const safeTag = (t) => /^(.*:)?(script|base)$/i.test(t) ? (con?.error(`rt+: etiqueta ${t} no permitida: puede ejecutar código`), "template") : t;
  const timers = new Map();
  let nextTimerId = 1;
  const reqs = new Map();
  let nextReq = 1;
  const httpStart = async (id, ac, ms, go, cb) => { const k = hold(cb); let raw, late = false; const t = ms > 0 ? setTimeout(() => { late = true; ac.abort(); }, ms) : 0; try { const r = await go(); let h = ""; r.headers?.forEach?.((v, n) => { h += `${n}: ${v}\n`; }); raw = `${r.status}\n${h || "\n"}\n${await r.text()}`; } catch { raw = late ? "-1\n\n\n" : "0\n\n\n"; } clearTimeout(t); held.delete(k); if (!reqs.delete(id)) return; const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, raw)); };
  const edit = (e, go) => {
    try { go(); e.__rtVal = e.value; } catch (err) {
      const v = e.__rtVal ?? e.defaultValue;
      if (e.type === "checkbox" || e.type === "radio") e.checked = e.hasAttribute("checked");
      else if (v != null && e.type !== "file") e.value = v;
      throw err;
    }
  };
  let moving = false;
  const still = (go) => { const was = moving; moving = true; try { return go(); } finally { moving = was; } };
  const evValue = (e, ev) => ev.type === "scroll" ? String(Math.round(e.scrollTop)) : ev.type.startsWith("key") ? ev.key ?? "" : ev.type !== "change" && ev.type !== "input" ? "" : e.type === "checkbox" || e.type === "radio" ? String(!!e.checked) : e.value ?? "";
  // El diálogo se abre cuando el dibujo ha terminado, porque mueve el foco.
  const showModal = (e) => (env.queueMicrotask ?? queueMicrotask)(() => { if (e.isConnected && !e.open) e.showModal?.(); });
  // Un enlace `#...`, a otro sitio o abierto con Ctrl, Mayús... sigue su curso normal.
  const inApp = (e) => { const l = env.location ?? globalThis.location; return !(e.getAttribute?.("href") ?? "").startsWith("#") && (!e.target || e.target === "_self") && e.origin === l?.origin; };
  const onEvent = (e, s, ev) => {
    if (moving || s.cb == null || (s.keys.length && !s.keys.includes(ev.key))) return;
    if (s.flags & 4) {
      if (ev.button || ev.ctrlKey || ev.metaKey || ev.shiftKey || ev.altKey) return;
      if (inApp(e)) ev.preventDefault?.();
    }
    if (s.flags & 1) ev.preventDefault?.();
    if (s.flags & 2) { ev.stopPropagation?.(); return; }
    const i = getInstance();
    const v = evValue(e, ev);
    const go = () => i?.exports?.__rt_invoke_str(s.cb, writeStr(i, v));
    // Si el modelo no cambió, la casilla vuelve a mostrar lo que dice la vista.
    try { if (ev.type === "input" || ev.type === "change") edit(e, go); else go(); }
    finally { if (s.flags & 8) e.checked = e.hasAttribute("checked"); }
  };
  const rt = {
    app_try(draw, undo, again) { const x = getInstance().exports, from = handles.length;
      const drop = () => { for (let i = from; i < handles.length; i++) handles[i] = null; };
      try { x.__rt_invoke_void(draw); } catch (e) {
        drop();
        try { x.__rt_invoke_void(undo); } catch (e2) {
          if (e2.rtMemory) { drop(); const k = hold(again); (env.queueMicrotask ?? queueMicrotask)(() => { gc?.collect(); held.delete(k); getInstance().exports.__rt_invoke_void(again); }); }
        }
        throw e;
      } },
    dom_query(sel) { return doc ? reg(doc.querySelector(readStr(mem(), sel))) : 0; },
    dom_create_in(p, tag) { if (!doc) return 0; const t = safeTag(readStr(mem(), tag)), pe = handles[p], ns = t === "svg" ? "http://www.w3.org/2000/svg" : pe?.localName !== "foreignObject" && pe?.namespaceURI?.endsWith("/svg") ? pe.namespaceURI : null; return reg(ns && doc.createElementNS ? doc.createElementNS(ns, t) : doc.createElement(t)); },
    dom_append(p, c) { handles[p]?.appendChild?.(handles[c]); },
    dom_insert_before(p, c, r) { const pe = handles[p], ce = handles[c], re = r ? handles[r] : null; if (pe && ce) still(() => { const act = globalThis.document?.activeElement, foc = act && ce.contains?.(act); if (re && typeof pe.insertBefore === "function") pe.insertBefore(ce, re); else pe.appendChild?.(ce); if (foc && document.activeElement !== act) act.focus?.({ preventScroll: true }); }); },
    dom_remove(h) { still(() => { const e = handles[h]; if (e?.open && e.localName === "dialog") e.close(); e?.remove?.(); }); for (const s of handles[h]?.__rtEv ?? []) s.cb = null; forget(handles[h]); handles[h] = null; },
    dom_set_click_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtClickCb = cb; if (!e.__rtClickBound) { e.__rtClickBound = true; e.addEventListener("click", () => { if (e.__rtClickCb != null) getInstance()?.exports?.__rt_invoke_void(e.__rtClickCb); }); } },
    dom_set_input_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtInputCb = cb; if (!e.__rtInputBound) { e.__rtInputBound = true; e.addEventListener("input", () => { if (e.__rtInputCb == null) return; const i = getInstance(); edit(e, () => i?.exports?.__rt_invoke_str(e.__rtInputCb, writeStr(i, e.value ?? ""))); }); } },
    dom_set_keydown_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtKeyCb = cb; if (!e.__rtKeyBound) { e.__rtKeyBound = true; e.addEventListener("keydown", (ev) => { if (e.__rtKeyCb == null) return; const i = getInstance(); i?.exports?.__rt_invoke_str(e.__rtKeyCb, writeStr(i, ev?.key ?? "")); }); } },
    dom_set_submit_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtSubCb = cb; if (!e.__rtSubBound) { e.__rtSubBound = true; e.addEventListener("submit", (ev) => { if (e.__rtSubCb == null) return; ev?.preventDefault?.(); getInstance()?.exports?.__rt_invoke_void(e.__rtSubCb); }); } },
    dom_clear_fn(h, k) { const e = handles[h]; if (e) e[["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"][k]] = null; },
    dom_set_event_fn(h, i, spec, flags, cb) { const e = handles[h]; if (!e) return; const [type, ...keys] = readStr(mem(), spec).split("\n"), evs = e.__rtEv ??= [], old = evs[i]; if (old?.type === type) { Object.assign(old, { keys, flags, cb }); return; } if (old) e.removeEventListener(old.type, old.fn); const s = evs[i] = { type, keys, flags, cb }; s.fn = (ev) => onEvent(e, s, ev ?? { type }); e.addEventListener?.(type, s.fn); if (flags & 16) showModal(e); },
    dom_clear_events(h, from) { const e = handles[h]; for (const s of e?.__rtEv?.splice(from) ?? []) e.removeEventListener?.(s.type, s.fn); },
    router_get_path() { const l = env.location ?? globalThis.location; return writeStr(getInstance(), (l?.pathname ?? "/") + (l?.search ?? "")); },
    router_push(p) { const path = readStr(mem(), p); (env.history ?? globalThis.history)?.pushState?.({}, "", path); const l = env.location; if (l && typeof l === "object") { const q = path.indexOf("?"); l.pathname = q >= 0 ? path.slice(0, q) : path; l.search = q >= 0 ? path.slice(q) : ""; } },
    router_on_popstate(cb) { const k = hold(cb); const w = env.window ?? globalThis.window, l = env.location ?? globalThis.location; w?.addEventListener?.("popstate", () => { const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, (l?.pathname ?? "/") + (l?.search ?? ""))); }); },
    dom_flush(ptr, len) {
      const m = mem(), dv = new DataView(m.buffer);
      let off = ptr, end = ptr + len;
      while (off < end) {
        const op = dv.getUint8(off), h = dv.getInt32(off + 1, true), el = handles[h];
        if (op === 1) { if (el) el.textContent = readStr(m, dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 2) { if (el) el.textContent = String(dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 3) { if (el) el.innerHTML = readStr(m, dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 4) { el?.classList?.add(readStr(m, dv.getInt32(off + 5, true))); off += 9; }
        else if (op === 5) { el?.classList?.remove(readStr(m, dv.getInt32(off + 5, true))); off += 9; }
        else if (op === 6) {
          const k = readStr(m, dv.getInt32(off + 5, true)), v = readStr(m, dv.getInt32(off + 9, true));
          if (k.startsWith("--")) el?.style?.setProperty(k, v);
          else if (/^(on|srcdoc$)/i.test(k) || /^javascript:/i.test(v.replace(/[\0- ]/g, ""))) { con?.error(`rt+: atributo ${k} no permitido: ejecuta código`); el?.removeAttribute?.(k); }
          else el?.setAttribute?.(k, v);
          if (el && k === "checked") el.checked = true;
          off += 13;
        }
        else if (op === 7) { if (el) el.textContent = ""; off += 5; }
        else if (op === 8) {
          if (doc && el) {
            const c = doc.createElement(safeTag(readStr(m, dv.getInt32(off + 5, true))));
            c.textContent = readStr(m, dv.getInt32(off + 9, true));
            const cls = readStr(m, dv.getInt32(off + 13, true));
            if (cls) c.className = cls;
            el.appendChild(c);
          }
          off += 17;
        } else if (op === 9) {
          const k = readStr(m, dv.getInt32(off + 5, true));
          if (k.startsWith("--")) el?.style?.removeProperty(k);
          else el?.removeAttribute?.(k);
          if (el && k === "checked") el.checked = false;
          off += 9;
        } else if (op === 10) {
          if (el) el.__rtVal = el.value = readStr(m, dv.getInt32(off + 5, true));
          off += 9;
        } else if (op === 11) {
          const k = readStr(m, dv.getInt32(off + 5, true)), v = readStr(m, dv.getInt32(off + 9, true));
          if (k.startsWith("--")) el?.style?.setProperty(k, v);
          else if (el?.style) el.style[k] = v;
          off += 13;
        } else break;
      }
    },
    http_start(mPtr, urlPtr, hdrPtr, bodyPtr, ms, cb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), headers = JSON.parse(readStr(m, hdrPtr) || "{}"), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch, id = nextReq++, ac = new AbortController(); reqs.set(id, ac); httpStart(id, ac, ms, () => fn(url, { method, headers, body: body || undefined, signal: ac.signal }), cb); return id; },
    text_float(x) { return writeStr(getInstance(), String(x)); },
    text_to_float(s) { return Number(readStr(mem(), s)); },
    text_query_decode(s) { let t = readStr(mem(), s).replace(/\+/g, " "); try { t = decodeURIComponent(t); } catch {} return writeStr(getInstance(), t); },
    time_set_timeout(ms, cb) { const k = hold(cb); const st = env.setTimeout ?? globalThis.setTimeout; const id = nextTimerId++; const raw = st(() => { timers.delete(id); held.delete(k); getInstance()?.exports?.__rt_invoke_void(cb); }, ms); timers.set(id, { kind: 0, raw, k }); return id; },
    __rt_trap(msgPtr, line, at) {
      if (msgPtr === -4) { noted = [line, at]; return; }
      const memory = msgPtr === -2;
      if (memory) getInstance(); // Deja pedida la limpieza, aunque el programa no haya llamado a nada más.
      let why = msgPtr > 0 ? readStr(mem(), msgPtr) : memory ? "sin memoria, el programa llegó a su tope de 512 MB (max_memory en rt.toml)" : { "-1": "el resultado no cabe en 'int' (de -2147483648 a 2147483647)", "-3": "índice fuera de la lista", "-5": "división entre cero", "-6": "el resultado no cabe en 'i64'", "-7": "el decimal no cabe en 'int' o no es un número (NaN)", "-8": "el decimal no cabe en 'i64' o no es un número (NaN)" }[msgPtr] ?? "índice fuera de la lista";
      if (msgPtr === -3 && noted) {
        const n = new DataView(mem().buffer).getUint32(noted[1], true);
        why = `el índice ${noted[0]} está fuera de la lista, que ${n ? `tiene ${n} elemento${n === 1 ? "" : "s"}` : "está vacía"}`;
      }
      const spot = memory ? whereNow() : null;
      if (spot) { why += ". Ahí se agotó, pero lo que la ocupa puede estar en otra parte"; line = spot.line; at = spot.file << 16; }
      const place = line ? `${FILES[at >>> 16] ?? "?"}:${line}${at & 65535 ? `:${at & 65535}` : ""}` : "";
      const err = Object.assign(new Error(halted(why, place)), { rtWhy: why, rtAt: place, rtMemory: memory, rtLine: line, rtCol: at & 65535, rtFile: at >>> 16 });
      con?.error(err.message);
      throw err;
    },
  };
  if (env.debug) {
    for (const k of Object.keys(rt)) {
      const orig = rt[k];
      rt[k] = (...a) => { con?.log(`[rt+ ${k}]`, ...a); return orig(...a); };
    }
  }
  return { rt, ...(env.extraImports ?? {}) };
}
async function download(src, imports) {
  const r = await (src instanceof Promise ? src : fetch(src));
  if (!r.ok) throw new Error(`rt+: no se pudo descargar ${r.url || src} (${r.status})`);
  return /^application\/wasm$/i.test(r.headers.get("Content-Type") ?? "")
    ? WebAssembly.instantiateStreaming(r, imports)
    : WebAssembly.instantiate(await r.arrayBuffer(), imports);
}
export async function loadRtModule(src, options = {}) {
  let instance = null, safe = null;
  const gc = { pins: new Set() }, pin = (p) => { gc.pins.add(p); return p; };
  const imports = createRtImports(() => safe, options, gc);
  let res;
  if (src instanceof Uint8Array || src instanceof ArrayBuffer) {
    res = await WebAssembly.instantiate(src, imports);
  } else if (typeof process !== "undefined" && process.versions?.node) {
    const fs = await import("node:fs/promises");
    res = await WebAssembly.instantiate(await fs.readFile(src), imports);
  } else {
    res = await download(src, imports);
  }
  instance = res.instance;
  safe = { exports: guard(instance.exports, options.console ?? globalThis.console) };
  return { instance, exports: safe.exports, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p), writeStr: (s) => pin(writeStr(safe, s)) };
}
