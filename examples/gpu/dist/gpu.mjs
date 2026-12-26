// rt+ micro-bridge for "gpu_demo" (debug)
const dec = new TextDecoder("utf-8", { ignoreBOM: true });
export function readStr(memory, ptr) {
  if (!memory || !ptr) return "";
  const len = new DataView(memory.buffer).getUint32(ptr, true);
  return dec.decode(new Uint8Array(memory.buffer, ptr + 4, len));
}
const halted = (why, at) => `rt+ se detuvo${at ? ` en ${at}` : ""}: ${why}`;
const FILES = ["gpu.rt", "std/app", "std/ui", "std/dom", "std/gpu", "std/list", "std/text", "std/kit", "std/task", "std/file", "std/api", "std/http", "std/json", "std/time", "std/ref", "std/test"];
const CALLS = "mDEmTAGAmBAGA+BAOA4CAGA6JAGAUAkBFhiBKg1lBCoFCsNC0FCwCIEAGS0FEgBE0JG4JEoSEkCE4KEwLCwGCEAIG4MIgQCsWEEAKMkUC0ECwCCkBC8HCkBJEAQI0BCUCoFCsGCwBArBC45JAIACC0GAEAEC4FAEASC4FAaCfAGAGAGA5CAGAIAGACAGAqBAGApBAGAWAEDgDCs4FA", NAMES = ["ui_same_options", "ui_mount_before", "ui_unmount", "ui_patch_same", "ui_patch", "ui_render", "app_step__S13_E6", "", "app_draw__S13_E6", "", "", "app_restore__S13_E6", "", "app_redraw__S13_E6"];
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
const taskModules = new WeakMap();
const TASK_SAFE = /^(__rt_trap|console_.*|math_.*|text_.*|fmt_.*|perf_now|time_now_ms|time_format_iso|task_progress|task_result)$/;
let taskPolicy;
const taskUrl = () => {
  const url = import.meta.url;
  try { taskPolicy ??= globalThis.trustedTypes?.createPolicy("rt-task", { createScriptURL: () => url }); } catch { /* Lo dirá `new Worker`. */ }
  return taskPolicy?.createScriptURL("") ?? url;
};
const writeBytes = (i, buf) => {
  const p = i.exports.__rt_alloc_str(buf.byteLength);
  new Uint8Array(i.exports.memory.buffer, p + 4, buf.byteLength).set(new Uint8Array(buf));
  return p;
};
// Ejecuta una tarea con una memoria nueva y devuelve el mensaje para la página. No guarda nada.
export function runRtTask({ module, code, input }, onProgress, env = {}) {
  let instance = null, ok = null, last = -1;
  const { rt } = createRtImports(() => instance, {
    ...env,
    taskResult: (bytes) => { ok = bytes; },
    taskProgress: (n) => { const p = Math.max(0, Math.min(100, n)); if (p !== last) onProgress(last = p); },
  });
  const imports = {};
  for (const { module: m, name } of WebAssembly.Module.imports(module)) {
    (imports[m] ??= {})[name] = m === "rt" && TASK_SAFE.test(name) ? rt[name] : () => { throw new Error(`'${name}' no funciona dentro de una tarea: solo puede calcular con su texto de entrada`); };
  }
  try { instance = new WebAssembly.Instance(module, imports); }
  catch (e) { return { err: [e instanceof RangeError ? "memory" : "start", 0, 0, e.message] }; }
  try {
    const x = instance.exports, text = writeBytes(instance, input), p = x.__rt_alloc_str(12);
    // La función de `task_job`, que lleva dentro la de la persona.
    const dv = new DataView(x.memory.buffer);
    dv.setInt32(p + 4, code[0], true);
    dv.setInt32(p + 8, p + 12, true);
    dv.setInt32(p + 12, code[1], true);
    withFrames(() => x.__rt_invoke_str(p + 4, text));
    return { ok };
  } catch (e) {
    explain(e);
    // La línea se entiende sola si es del archivo principal; si no, hace falta decir cuál es.
    const cause = (e.rtWhy ?? e.message) + (e.rtFile ? ` (${FILES[e.rtFile]})` : "");
    return { err: [e.rtMemory ? "memory" : "fail", e.rtLine ?? 0, e.rtCol ?? 0, cause] };
  }
}
export function createRtImports(getInstance, env = {}, gc = null) {
  const doc = env.document ?? globalThis.document;
  const con = env.console ?? globalThis.console;
  let noted = null;
  if (env.extraImports?.rt) gc = null;
  const live = getInstance, held = new Set(), CBS = ["__rtClickCb", "__rtInputCb", "__rtKeyCb", "__rtSubCb"];
  const hold = (...ps) => { held.add(ps); return ps; };
  const forget = (e) => { if (e) for (const k of CBS) if (e[k]) e[k] = null; };
  let queued = false, wasmDepth = 0;
  if (gc) {
    gc.wrap = (raw) => Object.fromEntries(Object.entries(raw).map(([k, f]) => [k, typeof f !== "function" ? f : (...a) => { wasmDepth++; try { return f(...a); } finally { wasmDepth--; } }]));
    getInstance = () => {
      if (!queued) { queued = true; queueMicrotask(() => { queued = false; gc.collect?.(); }); }
      return live();
    };
  }
  const mem = () => getInstance()?.exports?.memory;
  const handles = [null];
  const reg = (el) => el ? (handles.push(el) - 1) : 0;
  if (gc) gc.collect = () => {
    if (wasmDepth > 0) { if (!queued) { queued = true; queueMicrotask(() => { queued = false; gc.collect?.(); }); } return; }
    const x = live()?.exports;
    if (!x?.__rt_gc_due()) return;
    x.__rt_gc_begin();
    for (const p of gc.pins) x.__rt_gc_mark(p);
    for (const ps of held) for (const p of ps) x.__rt_gc_mark(p);
    for (const e of handles) if (e) { for (const k of CBS) if (e[k]) x.__rt_gc_mark(e[k]); for (const s of e.__rtEv ?? []) if (s.cb) x.__rt_gc_mark(s.cb); }
    x.__rt_gc_end();
  };
  const safeTag = (t) => /^(.*:)?(script|base)$/i.test(t) ? (con?.error(`rt+: etiqueta ${t} no permitida: puede ejecutar código`), "template") : t;
  const tasks = new Map(), waiting = [];
  const TASK_MAX = Math.max(1, Math.min(4, ((env.navigator ?? globalThis.navigator)?.hardwareConcurrency ?? 2) - 1));
  let running = 0;
  const bytesAt = (p) => { const b = mem().buffer; return b.slice(p + 4, p + 4 + new DataView(b).getUint32(p, true)); };
  const taskCode = (p) => { const dv = new DataView(mem().buffer); return [dv.getInt32(p, true), dv.getInt32(dv.getInt32(p + 4, true), true)]; };
  const taskDrop = (t, reuse = false) => {
    if (t.over) return false;
    t.over = true;
    t.job = null;
    if (tasks.get(t.key) === t) tasks.delete(t.key);
    if (t.worker) {
      if (reuse && waiting.length) {
        const w = t.worker;
        t.worker = null;
        const next = waiting.shift();
        next.worker = w;
        taskSend(next, w);
        return true;
      }
      t.worker.terminate(); t.worker = null; running--;
    } else if (waiting.includes(t)) waiting.splice(waiting.indexOf(t), 1);
    held.delete(t.k); taskNext();
    return true;
  };
  const taskFail = (t, kind, line, col, cause) => { if (taskDrop(t, false)) { const i = getInstance(); i.exports.__rt_invoke_str(t.fail, writeStr(i, `${kind}\n${line}\n${col}\n${cause}`)); } };
  const taskDone = (t, bytes) => {
    const i = getInstance();
    let p;
    // Aquí no hay ninguna función a medias: si no cabe, se limpia la memoria y se repite.
    try { p = writeBytes(i, bytes); } catch (e) {
      if (!e.rtMemory) throw e;
      gc?.collect(); try { p = writeBytes(i, bytes); } catch (e2) { if (!e2.rtMemory) throw e2; gc?.collect(); return taskFail(t, "memory", 0, 0, ""); }
    }
    taskDrop(t, true);
    i.exports.__rt_invoke_str(t.ok, p);
  };
  const taskSend = (t, w) => {
    try {
      const module = taskModules.get(getInstance());
      if (!module && !env.Worker) throw new Error("hay que cargar el programa con loadRtModule");
      if (!t.job.input && !t.job.file) throw new Error("el archivo ya no está disponible");
      w.onmessage = ({ data: m }) => { if (t.over) return; if (m.p != null) getInstance().exports.__rt_invoke_i32(t.prog, m.p); else if (m.err) taskFail(t, ...m.err); else taskDone(t, m.ok); };
      w.onerror = (e) => { e.preventDefault?.(); taskFail(t, "start", 0, 0, e.message || "el navegador no pudo cargar el archivo .mjs en un Worker"); };
      w.postMessage({ module, ...t.job }, t.job.input ? [t.job.input] : []);
      t.job = null;
    } catch (e) {
      const why = /TrustedScriptURL/.test(e.message) ? "la política de seguridad no lo permite; añade `rt-task` a su directiva trusted-types" : e.message;
      (env.queueMicrotask ?? queueMicrotask)(() => taskFail(t, "start", 0, 0, why));
    }
  };
  const taskOpen = (t) => {
    try {
      const W = env.Worker ?? globalThis.Worker, module = taskModules.get(getInstance());
      if (!W) throw new Error("este navegador no tiene Web Workers");
      if (!module && !env.Worker) throw new Error("hay que cargar el programa con loadRtModule");
      if (!t.job.input && !t.job.file) throw new Error("el archivo ya no está disponible");
      const w = t.worker = new W(taskUrl(), { type: "module", name: "rt-task" });
      running++;
      taskSend(t, w);
    } catch (e) {
      const why = /TrustedScriptURL/.test(e.message) ? "la política de seguridad no lo permite; añade `rt-task` a su directiva trusted-types" : e.message;
      (env.queueMicrotask ?? queueMicrotask)(() => taskFail(t, "start", 0, 0, why));
    }
  };
  const taskNext = () => { while (running < TASK_MAX && waiting.length) taskOpen(waiting.shift()); };
  const taskPut = (key, job, prog, ok, fail) => {
    if (tasks.has(key)) taskDrop(tasks.get(key));
    const k = hold(prog, ok, fail); const t = { key, job, prog, ok, fail, worker: null, over: false, k };
    tasks.set(key, t);
    waiting.push(t);
    taskNext();
  };
  let gpuDev, gpuInit;
  const getGpu = () => gpuDev ? Promise.resolve(gpuDev) : (gpuInit ??= (async () => { try { const ad = await (env.navigator ?? globalThis.navigator)?.gpu?.requestAdapter?.(); if (!ad) throw new Error("WebGPU no está disponible en este navegador"); const dev = await ad.requestDevice(); dev.lost?.then(() => { if (gpuDev === dev) { gpuDev = null; gpuInit = null; } }); return (gpuDev = dev); } catch (e) { gpuInit = null; throw e; } })());
  const edit = (e, go) => {
    try { go(); e.__rtVal = e.value; } catch (err) {
      const v = e.__rtVal ?? e.defaultValue;
      if (e.type === "checkbox" || e.type === "radio") e.checked = e.hasAttribute("checked");
      else if (v != null && e.type !== "file") e.value = v;
      throw err;
    }
  };
  let rowsBusy = false;
  const rowsSize = (e) => {
    const r = e.querySelectorAll?.("tbody tr[aria-rowindex]") ?? [], n = r.length;
    return `${Math.round(e.scrollTop)} ${e.clientHeight} ${n ? Math.round((r[n - 1].getBoundingClientRect().bottom - r[0].getBoundingClientRect().top) * 1000 / n) : 0}`;
  };
  const rowsKeepFocus = (e, go) => {
    const had = e.contains?.(doc.activeElement);
    go();
    if (had && !e.contains(doc.activeElement)) e.focus({ preventScroll: true });
  };
  const rowsDrawn = (e, s, top) => {
    if (s.top != null && s.top !== top) e.scrollTop = 0;
    s.top = top;
    if (rowsBusy || s.due) return;
    s.due = true;
    (env.queueMicrotask ?? queueMicrotask)(() => {
      s.due = false;
      rowsBusy = true;
      try { if (e.isConnected) s.fn({ type: "scroll" }); } finally { rowsBusy = false; }
    });
  };
  let moving = false;
  const still = (go) => { const was = moving; moving = true; try { return go(); } finally { moving = was; } };
  const evValue = (e, ev, s) => s.flags & 32 ? rowsSize(e) : ev.type === "scroll" ? String(Math.round(e.scrollTop)) : ev.type.startsWith("key") ? ev.key ?? "" : ev.type !== "change" && ev.type !== "input" ? "" : e.type === "checkbox" || e.type === "radio" ? String(!!e.checked) : e.value ?? "";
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
    const v = evValue(e, ev, s);
    const go = () => i?.exports?.__rt_invoke_str(s.cb, writeStr(i, v));
    // Si el modelo no cambió, la casilla vuelve a mostrar lo que dice la vista.
    try { if (ev.type === "input" || ev.type === "change") edit(e, go); else if (s.flags & 32) rowsKeepFocus(e, go); else go(); }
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
    dom_set_event_fn(h, i, spec, flags, cb) { const e = handles[h]; if (!e) return; const [type, ...keys] = readStr(mem(), spec).split("\n"), evs = e.__rtEv ??= [], old = evs[i]; if (old?.type === type) { Object.assign(old, { keys, flags, cb }); if (flags & 32) rowsDrawn(e, old, keys.splice(0).join("\n")); return; } if (old) e.removeEventListener(old.type, old.fn); const s = evs[i] = { type, keys, flags, cb }; s.fn = (ev) => onEvent(e, s, ev ?? { type }); e.addEventListener?.(type, s.fn); if (flags & 16) showModal(e); if (flags & 32) rowsDrawn(e, s, keys.splice(0).join("\n")); },
    dom_clear_events(h, from) { const e = handles[h]; for (const s of e?.__rtEv?.splice(from) ?? []) e.removeEventListener?.(s.type, s.fn); },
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
    task_start(kp, w, ip, prog, ok, fail) { taskPut(readStr(mem(), kp), { code: taskCode(w), input: bytesAt(ip) }, prog, ok, fail); },
    task_result(p) { env.taskResult?.(bytesAt(p)); },
    gpu_check(cb) { const k = hold(cb); (async () => { let ok = 0; try { ok = (await (env.navigator ?? globalThis.navigator)?.gpu?.requestAdapter?.()) ? 1 : 0; } catch {} held.delete(k); getInstance().exports.__rt_invoke_i32(cb, ok); })(); },
    gpu_run(wPtr, iPtr, outLen, gx, okCb, errCb) { const m = mem(), wgsl = readStr(m, wPtr), raw = readStr(m, iPtr); const k = hold(okCb, errCb); (async () => { let inBuf, outBuf, readBuf; try { const dev = await getGpu(), mod = dev.createShaderModule({ code: wgsl }); if (mod.getCompilationInfo) { const info = await mod.getCompilationInfo(); const bad = info.messages?.find((x) => x.type === "error"); if (bad) throw new Error(`WGSL ${bad.lineNum}: ${bad.message}`); } dev.pushErrorScope?.("validation"); const inArr = raw ? Float32Array.from(raw.split(",").map(Number)) : new Float32Array(0), inSize = Math.max(4, inArr.byteLength), outSize = Math.max(4, outLen * 4), U = globalThis.GPUBufferUsage ?? { STORAGE: 128, COPY_SRC: 4, COPY_DST: 8, MAP_READ: 1 }; inBuf = dev.createBuffer({ size: inSize, usage: U.STORAGE | U.COPY_DST }); outBuf = dev.createBuffer({ size: outSize, usage: U.STORAGE | U.COPY_SRC }); readBuf = dev.createBuffer({ size: outSize, usage: U.MAP_READ | U.COPY_DST }); if (inArr.byteLength) dev.queue.writeBuffer(inBuf, 0, inArr); const pipe = dev.createComputePipeline({ layout: "auto", compute: { module: mod, entryPoint: "main" } }), bg = dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: inBuf } }, { binding: 1, resource: { buffer: outBuf } }] }), enc = dev.createCommandEncoder(), pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(Math.max(1, gx)); pass.end(); enc.copyBufferToBuffer(outBuf, 0, readBuf, 0, outSize); dev.queue.submit([enc.finish()]); const gpuErr = await dev.popErrorScope?.(); if (gpuErr) throw new Error(gpuErr.message || "error de validación WebGPU"); await readBuf.mapAsync(globalThis.GPUMapMode?.READ ?? 1); const vals = Array.from(new Float32Array(readBuf.getMappedRange()).slice(0, Math.max(0, outLen))).join(","); readBuf.unmap(); held.delete(k); const i = getInstance(); i.exports.__rt_invoke_str(okCb, writeStr(i, vals)); } catch (e) { held.delete(k); const i = getInstance(); i.exports.__rt_invoke_str(errCb, writeStr(i, String(e?.message ?? e))); } finally { inBuf?.destroy?.(); outBuf?.destroy?.(); readBuf?.destroy?.(); } })(); },
    page_style(p) { const css = readStr(mem(), p); if (!doc?.adoptedStyleSheets) return; const s = new CSSStyleSheet(); s.replaceSync(css); doc.adoptedStyleSheets = [...doc.adoptedStyleSheets, s]; },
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
  let instance = null, safe = null, live = null;
  const gc = { pins: new Set() }, pin = (p) => { gc.pins.add(p); return p; };
  const imports = createRtImports(() => live, options, gc);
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
  live = { exports: gc.wrap(safe.exports) };
  taskModules.set(live, res.module);
  return { instance, exports: live.exports, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p), writeStr: (s) => pin(writeStr(live, s)) };
}
if (globalThis.WorkerGlobalScope && globalThis.name === "rt-task") globalThis.onmessage = async ({ data: job }) => {
  let out;
  try {
    if (job.file) job.input = enc.encode(await job.file.text());
    out = runRtTask(job, (p) => globalThis.postMessage({ p }));
  } catch (e) { out = { err: ["fail", 0, 0, e.message] }; }
  globalThis.postMessage(out, out.ok ? [out.ok] : []);
};
