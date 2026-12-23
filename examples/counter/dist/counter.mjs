// rt+ micro-bridge for "counter" (release)
const dec = new TextDecoder("utf-8", { ignoreBOM: true });
export function readStr(memory, ptr) {
  if (!memory || !ptr) return "";
  const len = new DataView(memory.buffer).getUint32(ptr, true);
  return dec.decode(new Uint8Array(memory.buffer, ptr + 4, len));
}
export function createRtImports(getInstance, env = {}) {
  const doc = env.document ?? globalThis.document;
  const con = env.console ?? globalThis.console;
  const mem = () => getInstance()?.exports?.memory;
  const byId = (p) => doc ? doc.getElementById(readStr(mem(), p)) : null;
  const rt = {
    dom_set_text(id, t) { const e = byId(id); if (e) e.textContent = readStr(mem(), t); },
    dom_set_int(id, v) { const e = byId(id); if (e) e.textContent = String(v); },
    dom_on_click(id, h) { const e = byId(id), fnName = readStr(mem(), h); if (e) e.addEventListener("click", () => getInstance()?.exports?.[fnName]?.()); },
  };
  return { rt, ...(env.extraImports ?? {}) };
}
export async function loadRtModule(src, options = {}) {
  let instance = null;
  const imports = createRtImports(() => instance, options);
  const res = (src instanceof Uint8Array || src instanceof ArrayBuffer)
    ? await WebAssembly.instantiate(src, imports)
    : await WebAssembly.instantiateStreaming(fetch(src), imports);
  instance = res.instance;
  return { instance, exports: instance.exports, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p) };
}
