// rt+ micro-bridge for "studio" (debug)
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
export function createRtImports(getInstance, env = {}, gc = null) {
  const doc = env.document ?? globalThis.document;
  const con = env.console ?? globalThis.console;
  if (env.extraImports?.rt) gc = null;
  const live = getInstance, held = new Set(), CBS = ["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"];
  const hold = (...ps) => { held.add(ps); return ps; };
  const forget = (e) => { if (e) for (const k of CBS) if (e[k]) e[k] = null; };
  let queued = false;
  if (gc) getInstance = () => {
    if (!queued) { queued = true; queueMicrotask(() => { queued = false; gc.collect(); }); }
    return live();
  };
  const mem = () => getInstance()?.exports?.memory;
  const byId = (p) => doc ? doc.getElementById(readStr(mem(), p)) : null;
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
  const httpDone = async (go, okCb, errCb) => { const k = hold(okCb, errCb); let r, text; try { r = await go(); if (r.ok) text = await r.text(); } catch { r = null; } held.delete(k); const i = getInstance(); if (r?.ok) i.exports.__rt_invoke_str(okCb, writeStr(i, text)); else i?.exports?.__rt_invoke_i32(errCb, r?.status ?? 0); };
  const httpAll = async (go, cb) => { const k = hold(cb); let raw; try { const r = await go(); let h = ""; r.headers?.forEach?.((v, n) => { h += `${n}: ${v}\n`; }); raw = `${r.status}\n${h || "\n"}\n${await r.text()}`; } catch { raw = "0\n\n\n"; } held.delete(k); const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, raw)); };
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
    dom_remove(h) { still(() => { const e = handles[h]; if (e?.open && e.localName === "dialog") e.close(); e?.remove?.(); }); for (const s of handles[h]?.__rtEv ?? []) s.cb = null; forget(handles[h]); handles[h] = null; },
    dom_on_click_fn(h, cb) { const k = hold(cb); handles[h]?.addEventListener("click", () => getInstance()?.exports?.__rt_invoke_void(cb)); },
    dom_set_click_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtClickCb = cb; if (!e.__rtClickBound) { e.__rtClickBound = true; e.addEventListener("click", () => { if (e.__rtClickCb != null) getInstance()?.exports?.__rt_invoke_void(e.__rtClickCb); }); } },
    dom_set_input_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtInputCb = cb; if (!e.__rtInputBound) { e.__rtInputBound = true; e.addEventListener("input", () => { if (e.__rtInputCb == null) return; const i = getInstance(); edit(e, () => i?.exports?.__rt_invoke_str(e.__rtInputCb, writeStr(i, e.value ?? ""))); }); } },
    dom_set_keydown_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtKeyCb = cb; if (!e.__rtKeyBound) { e.__rtKeyBound = true; e.addEventListener("keydown", (ev) => { if (e.__rtKeyCb == null) return; const i = getInstance(); i?.exports?.__rt_invoke_str(e.__rtKeyCb, writeStr(i, ev?.key ?? "")); }); } },
    dom_set_submit_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtSubCb = cb; if (!e.__rtSubBound) { e.__rtSubBound = true; e.addEventListener("submit", (ev) => { if (e.__rtSubCb == null) return; ev?.preventDefault?.(); getInstance()?.exports?.__rt_invoke_void(e.__rtSubCb); }); } },
    dom_clear_fn(h, k) { const e = handles[h]; if (e) e[["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"][k]] = null; },
    dom_set_event_fn(h, i, spec, flags, cb) { const e = handles[h]; if (!e) return; const [type, ...keys] = readStr(mem(), spec).split("\n"), evs = e.__rtEv ??= [], old = evs[i]; if (old?.type === type) { Object.assign(old, { keys, flags, cb }); return; } if (old) e.removeEventListener(old.type, old.fn); const s = evs[i] = { type, keys, flags, cb }; s.fn = (ev) => onEvent(e, s, ev ?? { type }); e.addEventListener?.(type, s.fn); if (flags & 16) showModal(e); },
    dom_clear_events(h, from) { const e = handles[h]; for (const s of e?.__rtEv?.splice(from) ?? []) e.removeEventListener?.(s.type, s.fn); },
    dom_get_value(h) { return writeStr(getInstance(), handles[h]?.value ?? ""); },
    dom_set_value(h, v) { const e = handles[h]; if (e) e.value = readStr(mem(), v); },
    canvas_get(sel) { const el = doc?.querySelector(readStr(mem(), sel)); return el ? reg(el.getContext("2d")) : 0; },
    canvas_clear(ctx, w, h) { handles[ctx]?.clearRect(0, 0, w, h); },
    canvas_fill_style(ctx, c) { const x = handles[ctx]; if (x) x.fillStyle = readStr(mem(), c); },
    canvas_fill_rect(ctx, x, y, w, h) { handles[ctx]?.fillRect(x, y, w, h); },
    canvas_fill_circle(ctx, x, y, r) { const c = handles[ctx]; if (c) { c.beginPath(); c.arc(x, y, r, 0, Math.PI * 2); c.fill(); } },
    canvas_stroke_line(ctx, x1, y1, x2, y2, w) { const c = handles[ctx]; if (c) { c.lineWidth = w; c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke(); } },
    canvas_fill_text(ctx, t, x, y) { handles[ctx]?.fillText(readStr(mem(), t), x, y); },
    router_get_hash() { const l = env.location ?? globalThis.location; return writeStr(getInstance(), l?.hash ?? ""); },
    router_set_hash(h) { const l = env.location ?? globalThis.location; if (l) l.hash = readStr(mem(), h); },
    router_on_change(cb) { const k = hold(cb); const w = env.window ?? globalThis.window, l = env.location ?? globalThis.location; w?.addEventListener?.("hashchange", () => { const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, l?.hash ?? "")); }); },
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
          if (/^(on|srcdoc$)/i.test(k) || /^javascript:/i.test(v.replace(/[\0- ]/g, ""))) { con?.error(`rt+: atributo ${k} no permitido: ejecuta código`); el?.removeAttribute?.(k); }
          else el?.setAttribute?.(k, v);
          if (el && k === "checked") el.checked = true;
          off += 13;
        }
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
    http_get(urlPtr, okCb, errCb) { const url = readStr(mem(), urlPtr), fn = env.fetch ?? globalThis.fetch; httpDone(() => fn(url), okCb, errCb); },
    http_request(mPtr, urlPtr, hdrPtr, bodyPtr, okCb, errCb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), hdrRaw = readStr(m, hdrPtr), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch; const headers = hdrRaw ? JSON.parse(hdrRaw) : {}; httpDone(() => fn(url, { method, headers, body: body || undefined }), okCb, errCb); },
    http_exchange(mPtr, urlPtr, hdrPtr, bodyPtr, cb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), hdr = readStr(m, hdrPtr), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch, headers = hdr ? JSON.parse(hdr) : {}; httpAll(() => fn(url, { method, headers, body: body || undefined }), cb); },
    text_float(x) { return writeStr(getInstance(), String(x)); },
    text_to_float(s) { return Number(readStr(mem(), s)); },
    storage_get(k) { let v; try { v = (env.localStorage ?? globalThis.localStorage)?.getItem(readStr(mem(), k)); } catch (e) { con?.warn?.(`storage_get: ${e.message}`); } return writeStr(getInstance(), v ?? ""); },
    storage_set(k, v) { try { (env.localStorage ?? globalThis.localStorage)?.setItem(readStr(mem(), k), readStr(mem(), v)); } catch (e) { con?.warn?.(`storage_set: ${e.message}`); } },
    timer_timeout(ms, cb) { const k = hold(cb); setTimeout(() => { held.delete(k); getInstance()?.exports?.__rt_invoke_void(cb); }, ms); },
    raf_request(cb) { const k = hold(cb); requestAnimationFrame(() => { held.delete(k); getInstance()?.exports?.__rt_invoke_void(cb); }); },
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
  const gc = { pins: new Set() }, pin = (p) => { gc.pins.add(p); return p; };
  const imports = createRtImports(() => instance, options, gc);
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
  return { instance, exports: instance.exports, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p), writeStr: (s) => pin(writeStr(instance, s)) };
}
