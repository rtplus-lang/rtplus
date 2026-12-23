// rt+ micro-bridge for "tasks" (debug)
const dec = new TextDecoder("utf-8", { ignoreBOM: true });
export function readStr(memory, ptr) {
  if (!memory || !ptr) return "";
  const len = new DataView(memory.buffer).getUint32(ptr, true);
  return dec.decode(new Uint8Array(memory.buffer, ptr + 4, len));
}
const enc = new TextEncoder();
function writeStr(instance, str) {
  const bytes = enc.encode(str);
  const ptr = instance.exports.__rt_alloc_str(bytes.length);
  new Uint8Array(instance.exports.memory.buffer, ptr + 4, bytes.length).set(bytes);
  return ptr;
}
export function createRtImports(getInstance, env = {}) {
  const doc = env.document ?? globalThis.document;
  const con = env.console ?? globalThis.console;
  const mem = () => getInstance()?.exports?.memory;
  const byId = (p) => doc ? doc.getElementById(readStr(mem(), p)) : null;
  const handles = [null];
  const reg = (el) => el ? (handles.push(el) - 1) : 0;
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
    dom_set_text(id, t) { const e = byId(id); if (e) e.textContent = readStr(mem(), t); },
    dom_set_int(id, v) { const e = byId(id); if (e) e.textContent = String(v); },
    dom_set_float(id, v) { const e = byId(id); if (e) e.textContent = String(v); },
    dom_set_html(id, h) { const e = byId(id); if (e) e.innerHTML = readStr(mem(), h); },
    dom_add_class(id, c) { const e = byId(id); e?.classList?.add(readStr(mem(), c)); },
    dom_remove_class(id, c) { const e = byId(id); e?.classList?.remove(readStr(mem(), c)); },
    dom_on_click(id, h) { const e = byId(id), fnName = readStr(mem(), h); if (e) e.addEventListener("click", () => getInstance()?.exports?.[fnName]?.()); },
    dom_on_input(id, h) { const e = byId(id), fnName = readStr(mem(), h); if (e) e.addEventListener("input", () => getInstance()?.exports?.[fnName]?.()); },
    dom_query(sel) { return doc ? reg(doc.querySelector(readStr(mem(), sel))) : 0; },
    dom_create(tag) { return doc ? reg(doc.createElement(readStr(mem(), tag))) : 0; },
    dom_create_in(p, tag) { if (!doc) return 0; const t = readStr(mem(), tag), pe = handles[p], ns = t === "svg" ? "http://www.w3.org/2000/svg" : pe?.localName !== "foreignObject" && pe?.namespaceURI?.endsWith("/svg") ? pe.namespaceURI : null; return reg(ns && doc.createElementNS ? doc.createElementNS(ns, t) : doc.createElement(t)); },
    dom_append(p, c) { handles[p]?.appendChild?.(handles[c]); },
    dom_insert_before(p, c, r) { const pe = handles[p], ce = handles[c], re = r ? handles[r] : null; if (pe && ce) still(() => { const act = globalThis.document?.activeElement, foc = act && ce.contains?.(act); if (re && typeof pe.insertBefore === "function") pe.insertBefore(ce, re); else pe.appendChild?.(ce); if (foc && document.activeElement !== act) act.focus?.({ preventScroll: true }); }); },
    dom_remove(h) { still(() => { const e = handles[h]; if (e?.open && e.localName === "dialog") e.close(); e?.remove?.(); }); for (const s of handles[h]?.__rtEv ?? []) s.cb = null; handles[h] = null; },
    dom_on_click_fn(h, cb) { handles[h]?.addEventListener("click", () => getInstance()?.exports?.__rt_invoke_void(cb)); },
    dom_set_click_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtClickCb = cb; if (!e.__rtClickBound) { e.__rtClickBound = true; e.addEventListener("click", () => { if (e.__rtClickCb != null) getInstance()?.exports?.__rt_invoke_void(e.__rtClickCb); }); } },
    dom_set_input_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtInputCb = cb; if (!e.__rtInputBound) { e.__rtInputBound = true; e.addEventListener("input", () => { if (e.__rtInputCb == null) return; const i = getInstance(); edit(e, () => i?.exports?.__rt_invoke_str(e.__rtInputCb, writeStr(i, e.value ?? ""))); }); } },
    dom_set_keydown_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtKeyCb = cb; if (!e.__rtKeyBound) { e.__rtKeyBound = true; e.addEventListener("keydown", (ev) => { if (e.__rtKeyCb == null) return; const i = getInstance(); i?.exports?.__rt_invoke_str(e.__rtKeyCb, writeStr(i, ev?.key ?? "")); }); } },
    dom_set_submit_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtSubCb = cb; if (!e.__rtSubBound) { e.__rtSubBound = true; e.addEventListener("submit", (ev) => { if (e.__rtSubCb == null) return; ev?.preventDefault?.(); getInstance()?.exports?.__rt_invoke_void(e.__rtSubCb); }); } },
    dom_clear_fn(h, k) { const e = handles[h]; if (e) e[["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"][k]] = null; },
    dom_set_event_fn(h, i, spec, flags, cb) { const e = handles[h]; if (!e) return; const [type, ...keys] = readStr(mem(), spec).split("\n"), evs = e.__rtEv ??= [], old = evs[i]; if (old?.type === type) { Object.assign(old, { keys, flags, cb }); return; } if (old) e.removeEventListener(old.type, old.fn); const s = evs[i] = { type, keys, flags, cb }; s.fn = (ev) => onEvent(e, s, ev ?? { type }); e.addEventListener?.(type, s.fn); if (flags & 16) showModal(e); },
    dom_clear_events(h, from) { const e = handles[h]; for (const s of e?.__rtEv?.splice(from) ?? []) e.removeEventListener?.(s.type, s.fn); },
    dom_get_value(h) { return writeStr(getInstance(), handles[h]?.value ?? ""); },
    dom_set_value(h, v) { const e = handles[h]; if (e) e.value = readStr(mem(), v); },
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
        else if (op === 7) { if (el) el.textContent = ""; off += 5; }
        else if (op === 8) {
          if (doc && el) {
            const c = doc.createElement(readStr(m, dv.getInt32(off + 5, true)));
            c.textContent = readStr(m, dv.getInt32(off + 9, true));
            const cls = readStr(m, dv.getInt32(off + 13, true));
            if (cls) c.className = cls;
            el.appendChild(c);
          }
          off += 17;
        } else if (op === 9) {
          const k = readStr(m, dv.getInt32(off + 5, true));
          el?.removeAttribute?.(k);
          if (el && k === "checked") el.checked = false;
          off += 9;
        } else if (op === 10) {
          if (el) el.__rtVal = el.value = readStr(m, dv.getInt32(off + 5, true));
          off += 9;
        } else if (op === 11) {
          if (el?.style) el.style[readStr(m, dv.getInt32(off + 5, true))] = readStr(m, dv.getInt32(off + 9, true));
          off += 13;
        } else break;
      }
    },
    __rt_trap(msgPtr, line, col) { const m = msgPtr === -1 ? "integer overflow" : msgPtr ? readStr(mem(), msgPtr) : "bounds/assert trap"; const err = new Error(`rt+ trap at ${line}:${col}: ${m}`); con?.error(err.message); throw err; },
  };
  if (env.debug) {
    for (const k of Object.keys(rt)) {
      const orig = rt[k];
      rt[k] = (...a) => { con?.log(`[rt+ ${k}]`, ...a); return orig(...a); };
    }
  }
  return { rt, ...(env.extraImports ?? {}) };
}
export async function loadRtModule(src, options = {}) {
  let instance = null;
  const imports = createRtImports(() => instance, options);
  let res;
  if (src instanceof Uint8Array || src instanceof ArrayBuffer) {
    res = await WebAssembly.instantiate(src, imports);
  } else if (typeof process !== "undefined" && process.versions?.node) {
    const fs = await import("node:fs/promises");
    res = await WebAssembly.instantiate(await fs.readFile(src), imports);
  } else if (typeof WebAssembly.instantiateStreaming === "function") {
    try { res = await WebAssembly.instantiateStreaming(fetch(src), imports); }
    catch { res = await WebAssembly.instantiate(await (await fetch(src)).arrayBuffer(), imports); }
  } else {
    res = await WebAssembly.instantiate(await (await fetch(src)).arrayBuffer(), imports);
  }
  instance = res.instance;
  return { instance, exports: instance.exports, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p), writeStr: (s) => writeStr(instance, s) };
}
