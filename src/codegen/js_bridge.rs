use std::collections::HashSet;

use crate::codegen::runtime_wasm::RuntimeNeeds;
use crate::codegen::sourcemap::encode_vlq;
use crate::codegen::stops::{Sites, REASONS};
use crate::codegen::wasm_binary::{CompileOptions, FuncCalls, Target};
use crate::codegen::wasm_gc;
use crate::opt;
use crate::sema::{ExportKind, Type, TypedModule};

/// Limpieza de memoria. Se hace en una microtarea, cuando no queda ninguna función WASM
/// a medias. Solo se activa con `loadRtModule`, que pasa `gc`.
const GC_BRIDGE: &str = r#"  if (env.extraImports?.rt) gc = null;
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
"#;

/// El navegador solo compila mientras descarga si el servidor dice que es `application/wasm`.
const DOWNLOAD: &str = r#"async function download(src, imports) {
  const r = await (src instanceof Promise ? src : fetch(src));
  if (!r.ok) throw new Error(`rt+: no se pudo descargar ${r.url || src} (${r.status})`);
  return /^application\/wasm$/i.test(r.headers.get("Content-Type") ?? "")
    ? WebAssembly.instantiateStreaming(r, imports)
    : WebAssembly.instantiate(await r.arrayBuffer(), imports);
}
"#;

/// Avisos de ejecución. Los códigos negativos están en `wasm_binary`; `0` es el índice de `wasm-gc`.
const TRAP_BRIDGE: &str = r#"    __rt_trap(msgPtr, line, at) {
      if (msgPtr === -4) { noted = [line, at]; return; }
      const memory = msgPtr === -2;
      if (memory) getInstance(); // Deja pedida la limpieza, aunque el programa no haya llamado a nada más.
      let why = msgPtr > 0 ? readStr(mem(), msgPtr) : memory ? "sin memoria, el programa llegó a su tope de @MAX@ MB (max_memory en rt.toml)" : { @REASONS@ }[msgPtr] ?? "índice fuera de la lista";
      if (msgPtr === -3 && noted) {
        const n = new DataView(mem().buffer).getUint32(noted[1], true);
        why = `el índice ${noted[0]} está fuera de la lista, que ${n ? `tiene ${n} elemento${n === 1 ? "" : "s"}` : "está vacía"}`;
      }
      @WHERE@const place = line ? `${FILES[at >>> 16] ?? "?"}:${line}@COL@` : "";
      const err = Object.assign(new Error(halted(why, place)), { rtWhy: why, rtAt: place, rtMemory: memory, rtLine: line, rtCol: at & 65535, rtFile: at >>> 16 });
      con?.error(err.message);
      throw err;
    },
"#;

/// `__rt_trap` de la versión para publicar: muestra un código que solo entiende quien tiene el
/// archivo de errores de esta compilación. El de índice lleva detrás el índice y el tamaño.
const CODE_BRIDGE: &str = r#"    __rt_trap(kind, id, at) {
      if (kind === -4) { noted = [id, at]; return; }
      const memory = kind === -2;
      if (memory) getInstance(); // Deja pedida la limpieza, aunque el programa no haya llamado a nada más.
      const more = kind === -3 && noted ? `:${noted[0]}/${new DataView(mem().buffer).getUint32(noted[1], true)}` : "";
      const spot = memory ? @SPOT@ : "";
      const why = memory ? `sin memoria${spot && `, ${spot}:M@MAX@`}` : `código ${id.toString(16).toUpperCase()}-@BUILD@${more}`;
      const err = Object.assign(new Error(halted(why)), { rtWhy: why, rtAt: "", rtMemory: memory });
      con?.error(err.message);
      throw err;
    },
"#;
/// Lugar de `CODE_BRIDGE` donde va `ErrorCodes::build`, que depende del `.wasm` ya terminado.
pub const BUILD_MARK: &str = "@BUILD@";

/// Dice en qué línea del programa estaba cada función de una pila de llamadas. Los navegadores
/// dan el número de la función y, salvo Safari, la posición dentro del `.wasm`: `CALLS` (la escribe
/// `call_table`) los convierte en archivo y línea. Se lee solo si hay un error.
/// `\x40` es la arroba, que aquí no puede aparecer escrita: es la marca de `hold`.
const PLACES_BRIDGE: &str = r#"let callTable;
const readCalls = () => {
  const table = new Map();
  let i = 0, func = 0, at = 0, @STATE@;
  const next = () => {
    let v = 0, s = 0, d;
    do { d = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".indexOf(CALLS[i++]); v |= (d & 31) << s; s += 5; } while (d & 32);
    return v & 1 ? -(v >>> 1) : v >>> 1;
  };
  while (i < CALLS.length) {
    const f = next();
    func += f >> 1;
@DECODE@    table.set(func, own);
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
@SHORT@    const f = callTable.get(Number(id)) @BY_NAME@;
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
const placeOf = (o) => (o ? @PLACE_OF@ : "");
"#;

/// Lo que cambia en `PLACES_BRIDGE` entre depuración y la versión para publicar, donde `CALLS` no
/// tiene archivos ni líneas: cada función y cada llamada es un número de `Sites`, y van seguidos.
const PLACES_PARTS: &[(&str, &str, &str)] = &[
    ("@STATE@", "file = 0, line = 0, names = NAMES.values()", "id = FIRST"),
    (
        "@DECODE@",
        r#"    file += next(); line += next();
    const own = { name: f & 1 ? names.next().value : null, std: FILES[file]?.startsWith("std/"), file, line, calls: [] };
    for (let n = next(); n > 0; n--) {
      const d = next();
      at += d >> 1;
      if (d & 1) file += next();
      own.calls.push([at, file, line += next()]);
    }
"#,
        r#"    let n = next();
    const own = { name: f & 1 ? hex(id) : null, std: n & 1, line: id++, calls: [] };
    for (n >>= 1; n > 0; n--) own.calls.push([at += next(), 0, id++]);
"#,
    ),
    (
        "@SHORT@",
        r#"    // Safari puede dar el nombre en vez del número.
    const short = id.replace(/^m\d+__(?=.)/, "").replace(/(?<=.)__.*$/, "");
"#,
        "",
    ),
    ("@BY_NAME@", " ?? [...callTable.values()].find((o) => o.name && o.name === short)", ""),
    ("@PLACE_OF@", "`${FILES[o.file] ?? \"?\"}:${o.line}`", "`código ${hex(o.line)}-@BUILD@`"),
];

/// Demasiadas llamadas anidadas: el error lo crea el navegador, sin decir qué función fue.
/// `explain` lo reescribe y `guard` lo aplica a todo lo que llama JavaScript. Se nombra la función
/// del programa que se repite, aunque la última sea de `std`, y la línea desde la que se llamó.
const DEEP_BRIDGE: &str = r#"export function explain(err, con) {
  if (err?.rtWhy || !/call stack|too much recursion/i.test(err?.message)) return err;
  const all = framesOf(err), own = all.filter((o) => !o.f.std);
  const again = own.filter((o, i) => own.some((p, j) => j > i && p.f === o.f));
  const last = again.find((o) => o.f.name) ?? again[0] ?? all.find((o) => o.f.name != null) ?? own[0];
  const from = own[own.indexOf(last) + 1] ?? last, name = last?.f.name;
  @WHY@
  // La consola muestra `stack`, que el navegador escribió con su propio mensaje.
  Object.assign(err, { stack: String(err.stack ?? "").replace(err.message, halted(why, place)), message: halted(why, place), rtWhy: why, rtAt: place@AT@ });
  con?.error(err.message);
  return err;
}
const guard = (exports, con) => Object.fromEntries(Object.entries(exports).map(([k, f]) =>
  [k, typeof f === "function" ? (...a) => { try { return withFrames(() => f(...a)); } catch (e) { throw explain(e, con); } } : f]));
"#;

/// Lo que cambia en `DEEP_BRIDGE`, igual que en `PLACES_PARTS`.
const DEEP_PARTS: &[(&str, &str, &str)] = &[
    (
        "@WHY@",
        r#"const place = placeOf(from), who = name ? `; la última, a '${name}'` : name === "" ? "; la última, a una función anónima" : "";
  const why = `demasiadas llamadas anidadas${who}. Revisa que ninguna función se llame a sí misma sin parar`;"#,
        r#"const place = "", code = placeOf(from);
  const why = `demasiadas llamadas anidadas${code && `, ${code}:R${name ?? ""}`}`;"#,
    ),
    ("@AT@", ", rtLine: from?.line, rtCol: 0, rtFile: from?.file", ""),
];

/// Elige en `src` la parte de depuración o la de la versión para publicar.
fn choose(src: &str, parts: &[(&str, &str, &str)], coded: bool) -> String {
    parts.iter().fold(src.to_string(), |s, (mark, debug, release)| s.replace(mark, if coded { release } else { debug }))
}

/// Lo mismo para `wasm-gc`, que no tiene `CALLS`.
const DEEP_GC_BRIDGE: &str = r#"export function explain(err, con) {
  if (err?.rtWhy || !/call stack|too much recursion/i.test(err?.message)) return err;
  const f = /(?:at (?:[^\s(]*\.)?|^)([^\s.(\x40]+)(?: \(|\x40)\S*wasm-function/m.exec(err.stack ?? "")?.[1].replace(/^m\d+__(?=.)/, "").replace(/(?<=.)__.*$/, "");
  const why = `demasiadas llamadas anidadas${f && !f.startsWith("_") ? `; la última, a '${f}'` : ""}. Revisa que ninguna función se llame a sí misma sin parar`;
  // La consola muestra `stack`, que el navegador escribió con su propio mensaje.
  Object.assign(err, { stack: String(err.stack ?? "").replace(err.message, halted(why)), message: halted(why), rtWhy: why, rtAt: "" });
  con?.error(err.message);
  return err;
}
const guard = (exports, con) => Object.fromEntries(Object.entries(exports).map(([k, f]) =>
  [k, typeof f === "function" ? (...a) => { try { return f(...a); } catch (e) { throw explain(e, con); } } : f]));
"#;

/// `CALLS` y `NAMES`. Por cada función: número y si tiene nombre, archivo, línea donde está
/// escrita y sus llamadas (posición y si cambia de archivo, archivo, línea). Todo como diferencia con lo anterior,
/// en el formato de los source maps. Solo llevan nombre las que pueden llamarse a sí mismas;
/// de `std` solo van esas. Con `only_deep` no hace falta ninguna más.
///
/// Con `coded` van a `sites` los archivos, las líneas y los nombres, porque el `.mjs` se publica. Por cada
/// función quedan su número y si puede llamarse a sí misma, cuántas llamadas tiene y si es de `std`, y
/// la posición de cada una. `FIRST` es el número en `sites` de la primera función.
fn call_table(module: &TypedModule, calls: &[FuncCalls], recursive: &[bool], only_deep: bool, coded: Option<&mut Sites>) -> String {
    let mut out = String::new();
    let mut names = Vec::new();
    let mut coded = coded;
    let first = coded.as_ref().map_or(0, |s| s.next_call());
    let (mut func, mut file, mut line, mut at) = (0i64, 0i64, 0i64, 0i64);
    for c in calls {
        let f = &module.funcs[c.func];
        let deep = recursive[c.func];
        let lambda = f.name.starts_with("__rt_lambda_");
        if f.span.line == 0 || (f.name.starts_with("__rt_") && !lambda && !f.name.starts_with("__rt_test_"))
            || (!deep && (only_deep || c.places.is_empty()))
        {
            continue;
        }
        let name = if lambda { "" } else { f.label.as_str() };
        let mut put = |last: &mut i64, now: i64, flag: Option<bool>| {
            let d = now - *last;
            encode_vlq(flag.map_or(d, |f| d * 2 + i64::from(f)), &mut out);
            *last = now;
        };
        put(&mut func, i64::from(c.index), Some(deep));
        if let Some(sites) = &mut coded {
            sites.add_call(f.span.file_id, f.span.line, name);
            let std = module.files.get(f.span.file_id as usize).is_some_and(|f| f.starts_with("std/"));
            put(&mut 0, c.places.len() as i64, Some(std));
            for &(offset, in_file, in_line) in &c.places {
                sites.add_call(in_file, in_line, "");
                put(&mut at, i64::from(offset), None);
            }
            continue;
        }
        if deep {
            names.push(name);
        }
        put(&mut file, i64::from(f.span.file_id), None);
        put(&mut line, i64::from(f.span.line), None);
        put(&mut 0, c.places.len() as i64, None);
        for &(offset, in_file, in_line) in &c.places {
            let moved = i64::from(in_file) != file;
            put(&mut at, i64::from(offset), Some(moved));
            if moved {
                put(&mut file, i64::from(in_file), None);
            }
            put(&mut line, i64::from(in_line), None);
        }
    }
    if coded.is_some() {
        return format!("const CALLS = \"{out}\", FIRST = {first};\n");
    }
    format!("const CALLS = \"{out}\", NAMES = {names:?};\n")
}

/// Avisa una vez por `id` de que el elemento que se quiere cambiar no está en la página. Espera a que
/// acabe lo que se está ejecutando, por si el programa lo crea justo después. `rtplus test` y
/// `rtplus prerender` usan una página simulada (`env.simulated`), donde falta casi todo.
const MISSING_BRIDGE: &str = r#"  const missing = new Set();
  const byId = (p) => {
    const id = doc && readStr(mem(), p), e = doc && doc.getElementById(id);
    if (e || !doc || env.simulated || missing.has(id)) return e;
    missing.add(id);
    const at = @PLACE@;
    setTimeout(() => {
      if (doc.getElementById(id)) missing.delete(id);
      else con?.warn?.(@WARN@);
    });
    return e;
  };
"#;

/// Lo que cambia en `MISSING_BRIDGE`, igual que en `PLACES_PARTS`.
const MISSING_PARTS: &[(&str, &str, &str)] = &[(
    "@WARN@",
    "`rt+: la página no tiene ningún elemento con id '${id}'; lo que se escribe en él se pierde${at && ` (${at})`}`",
    "`rt+: ${at ? `${at}:E` : \"falta un elemento\"}`",
)];

/// Funciones que pueden acabar llamándose a sí mismas.
fn recursive_funcs(module: &TypedModule) -> Vec<bool> {
    let first = module.imports.len() as u32;
    let calls: Vec<Vec<usize>> = module
        .funcs
        .iter()
        .map(|f| {
            let mut out = Vec::new();
            opt::collect_block_calls(&f.body, &module.fn_table, &mut out);
            out.iter().filter_map(|i| i.checked_sub(first)).map(|i| i as usize).collect()
        })
        .collect();
    let mut callers = vec![Vec::new(); calls.len()];
    for (i, cs) in calls.iter().enumerate() {
        for &c in cs.iter().filter(|&&c| c < calls.len()) {
            callers[c].push(i);
        }
    }
    // Se quitan las que ya no llaman a ninguna pendiente, y luego las que ninguna pendiente llama:
    // solo quedan las que están en un ciclo o entre dos.
    let mut left = vec![true; calls.len()];
    for links in [&calls, &callers] {
        loop {
            let done: Vec<usize> = (0..links.len())
                .filter(|&i| left[i] && !links[i].iter().any(|&c| left.get(c) == Some(&true)))
                .collect();
            if done.is_empty() {
                break;
            }
            for i in done {
                left[i] = false;
            }
        }
    }
    left
}

/// Eventos de `std/ui` que no son los cuatro clásicos. Cada elemento guarda en `__rtEv` una
/// casilla por evento. `moving` evita que quitar o mover un elemento con el foco llame al
/// programa a mitad de un dibujo.
const FILES_BRIDGE: &str = r#"  const files = new Map();
  let nextFile = 1;
  const keepFiles = (e, ev) => {
    const list = [...((ev.type === "drop" ? ev.dataTransfer?.files : e.files) ?? [])];
    // Permite volver a elegir el mismo archivo.
    if (ev.type !== "drop") e.value = "";
    return list.map((f) => { files.set(nextFile, f); return [nextFile++, f.size, f.type, f.name.replace(/[\t\r\n]/g, " ")].join("\t"); }).join("\n");
  };
"#;

/// Si el programa falla al recibir lo escrito, el campo vuelve a mostrar lo último que aceptó.
const EDIT_BRIDGE: &str = r#"  const edit = (e, go) => {
    try { go(); e.__rtVal = e.value; } catch (err) {
      const v = e.__rtVal ?? e.defaultValue;
      if (e.type === "checkbox" || e.type === "radio") e.checked = e.hasAttribute("checked");
      else if (v != null && e.type !== "file") e.value = v;
      throw err;
    }
  };
"#;

/// Los elementos de un dibujo fallido se olvidan: si no, sus funciones mantendrían vivo el
/// modelo que falló. Sin memoria, `undo` también falla, así que se repite tras una limpieza.
const APP_TRY: &str = r#"const x = getInstance().exports, from = handles.length;
      const drop = () => { for (let i = from; i < handles.length; i++) handles[i] = null; };
      try { x.__rt_invoke_void(draw); } catch (e) {
        drop();
        try { x.__rt_invoke_void(undo); } catch (e2) {
          if (e2.rtMemory) { drop(); {{H:again}}(env.queueMicrotask ?? queueMicrotask)(() => { {{C}}{{F}}getInstance().exports.__rt_invoke_void(again); }); }
        }
        throw e;
      }"#;

/// Etiquetas que ejecutan código o cambian a dónde apuntan los enlaces. Se crea en su lugar un
/// `template`, que no se muestra ni carga nada.
const SAFE_TAG: &str = r#"  const safeTag = (t) => /^(.*:)?(script|base)$/i.test(t) ? (con?.error(`rt+: etiqueta ${t} no permitida: puede ejecutar código`), "template") : t;
"#;

const EVENTS_BRIDGE: &str = r##"@ROWS@  let moving = false;
  const still = (go) => { const was = moving; moving = true; try { return go(); } finally { moving = was; } };
  const evValue = (e, ev@SARG@) => @FILES@@SIZE@ev.type === "toggle" ? String(!!e.open) : ev.type === "scroll" ? String(Math.round(e.scrollTop)) : ev.type.startsWith("key") ? ev.key ?? "" : ev.type !== "change" && ev.type !== "input" ? "" : e.type === "checkbox" || e.type === "radio" ? String(!!e.checked) : e.value ?? "";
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
    const v = evValue(e, ev@SVAL@);
    const go = () => i?.exports?.__rt_invoke_str(s.cb, writeStr(i, v));
    // Si el modelo no cambió, la casilla vuelve a mostrar lo que dice la vista.
    try { if (ev.type === "input" || ev.type === "change") edit(e, go); @FOCUS@else go(); }
    finally { if (s.flags & 8) e.checked = e.hasAttribute("checked"); }
  };
"##;

/// Lo que comparten la página y las tareas de `std/task`. Una tarea carga este mismo archivo en un
/// Web Worker, con el programa ya compilado, y solo dispone de los imports de `TASK_SAFE`.
/// Trusted Types exige una política para la dirección de un Worker; esta solo da la propia.
const TASK_MODULE: &str = r#"const taskModules = new WeakMap();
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
    const x = instance.exports, text = writeBytes(instance, input);
    if (x.__rt_task_run) {
      @FRAMES@x.__rt_task_run((BigInt(code[1] >>> 0) << 32n) | BigInt(code[0] >>> 0), text)@FRAMES_END@;
    } else {
      const p = x.__rt_alloc_str(12), dv = new DataView(x.memory.buffer);
      // La función de `task_job`, que lleva dentro la de la persona.
      dv.setInt32(p + 4, code[0], true);
      dv.setInt32(p + 8, p + 12, true);
      dv.setInt32(p + 12, code[1], true);
      @FRAMES@x.__rt_invoke_str(p + 4, text)@FRAMES_END@;
    }
    return { ok };
  } catch (e) {
    @EXPLAIN@// La línea se entiende sola si es del archivo principal; si no, hace falta decir cuál es.
    const cause = (e.rtWhy ?? e.message)@FILE@;
    return { err: [e.rtMemory ? "memory" : "fail", e.rtLine ?? 0, e.rtCol ?? 0, cause] };
  }
}
"#;

/// Lado de la página. Cada tarea usa un Worker propio, que se cierra al terminar o al cancelarla:
/// así devuelve toda su memoria. `held` conserva sus funciones hasta entonces.
const TASK_BRIDGE: &str = r#"  const tasks = new Map(), waiting = [];
  const TASK_MAX = Math.max(1, Math.min(4, ((env.navigator ?? globalThis.navigator)?.hardwareConcurrency ?? 2) - 1));
  let running = 0;
  const bytesAt = (p) => { const b = mem().buffer; return b.slice(p + 4, p + 4 + new DataView(b).getUint32(p, true)); };
  const taskCode = (p) => { const x = getInstance().exports; if (x.__rt_task_pack) { const v = x.__rt_task_pack(p); return [Number(v & 0xffffffffn), Number(v >> 32n)]; } const dv = new DataView(mem().buffer); return [dv.getInt32(p, true), dv.getInt32(dv.getInt32(p + 4, true), true)]; };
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
    {{T}}taskNext();
    return true;
  };
  const taskFail = (t, kind, line, col, cause) => { if (taskDrop(t, false)) { const i = getInstance(); i.exports.__rt_invoke_str(t.fail, writeStr(i, `${kind}\n${line}\n${col}\n${cause}`)); } };
  const taskDone = (t, bytes) => {
    const i = getInstance();
    let p;
    // Aquí no hay ninguna función a medias: si no cabe, se limpia la memoria y se repite.
    try { p = writeBytes(i, bytes); } catch (e) {
      if (!e.rtMemory) throw e;
      {{C}}try { p = writeBytes(i, bytes); } catch (e2) { if (!e2.rtMemory) throw e2; {{C}}return taskFail(t, "memory", 0, 0, ""); }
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
    {{H:prog, ok, fail}}const t = { key, job, prog, ok, fail, worker: null, over: false{{K}} };
    tasks.set(key, t);
    waiting.push(t);
    taskNext();
  };
"#;

/// Al final del archivo, para cuando se carga en el Worker de una tarea.
const TASK_WORKER: &str = r#"if (globalThis.WorkerGlobalScope && globalThis.name === "rt-task") globalThis.onmessage = async ({ data: job }) => {
  let out;
  try {
    if (job.file) job.input = enc.encode(await job.file.text());
    out = runRtTask(job, (p) => globalThis.postMessage({ p }));
  } catch (e) { out = { err: ["fail", 0, 0, e.message] }; }
  globalThis.postMessage(out, out.ok ? [out.ok] : []);
};
"#;

/// Tablas que solo dibujan las filas visibles (`table_view`, con `flags` 32). El programa recibe
/// lo desplazado, el alto visible y el alto medio de una fila en milésimas de píxel. También se mide tras cada dibujo,
/// porque pueden cambiar las filas o el tamaño de la ventana; `rowsBusy` evita que esa medida
/// se llame a sí misma. Si se quita la fila que tenía el foco, el foco pasa a la tabla.
const ROWS_BRIDGE: &str = r#"  let rowsBusy = false;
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
"#;

pub fn generate(module: &TypedModule) -> String {
    generate_with_options(module, &CompileOptions::default())
}

/// Funciones de los módulos de `[js]`: reciben y devuelven valores de JavaScript, no punteros.
/// Un valor de otro tipo se rechaza aquí; si no, WebAssembly lo cambiaría por otro sin avisar.
/// Una función del programa se conserva mientras JavaScript tenga la suya.
const JS_BRIDGE: &str = r#"  const js = {}, KINDS = {
    i: ["un int", (v) => (v | 0) === v],
    l: ["un bigint", (v) => typeof v === "bigint" && BigInt.asIntN(64, v) === v],
    f: ["un número", (v) => typeof v === "number"],
    b: ["true o false", (v) => typeof v === "boolean"],
    s: ["un texto", (v) => typeof v === "string"],
  };
  @KEEP@const toRt = (kind, v, who) => {
    const [name, ok] = KINDS[kind];
    if (!ok(v)) throw new TypeError(`rt+: ${who} ${name}, no ${typeof v === "string" ? JSON.stringify(v) : String(v)}`);
    return kind === "s" ? writeStr(getInstance(), v) : v;
  };
  const fromRt = (kind, v, who) => {
    if (kind === "s") return readStr(mem(), v);
    if (kind === "b") return v !== 0;
    if (kind[0] !== "(") return v;
    const arg = kind[1], call = arg === "s" ? "__rt_invoke_str" : arg ? "__rt_invoke_i32" : "__rt_invoke_void";
    const f = (x) => {
      const p = arg && toRt(arg, x, `la función que recibe ${who} espera`);
      getInstance().exports[call](v, p);
    };
    @HOLD@return f;
  };
  for (const [m, name, args, ret] of env.js || env.simulated ? [@FUNCS@] : []) {
    const fn = env.simulated ? () => ({ v: 0, l: 0n, b: false, s: "" })[ret] ?? 0 : env.js[m]?.[name], who = `${m}.${name}`;
    if (typeof fn !== "function") {
      if (env.extraImports?.[m]) continue;
      throw new Error(`rt+: falta 'export function ${name}' en el archivo de JavaScript de '${m}'`);
    }
    (js[m] ??= {})[name] = (...a) => {
      const r = fn(...a.map((v, i) => fromRt(args[i], v, who)));
      return ret === "v" ? undefined : toRt(ret, r, `${who} debe devolver`);
    };
  }
"#;

/// Letra de un tipo en `JS_BRIDGE`; las funciones llevan `(` y la de su parámetro. `None` si el
/// tipo no puede pasar a JavaScript.
pub fn js_kind(ty: &Type) -> Option<&'static str> {
    Some(match ty {
        Type::I32 => "i",
        Type::I64 => "l",
        Type::F32 | Type::F64 => "f",
        Type::Bool => "b",
        Type::Str => "s",
        Type::Fn { params, ret } if **ret == Type::Void => match params.as_slice() {
            [] => "(",
            [Type::I32] => "(i",
            [Type::Bool] => "(b",
            [Type::Str] => "(s",
            _ => return None,
        },
        _ => return None,
    })
}

/// Genera un micro-puente ES Module (`.mjs`) con tree-shaking estricto por imports reales.
pub fn generate_with_options(module: &TypedModule, options: &CompileOptions) -> String {
    generate_with_calls(module, options, &[], &mut Sites::default())
}

/// Lo mismo, con las líneas de las llamadas que da el generador del `.wasm`. En la versión para
/// publicar no se escriben: van a `sites`.
pub fn generate_with_calls(module: &TypedModule, options: &CompileOptions, calls: &[FuncCalls], sites: &mut Sites) -> String {
    let needs = RuntimeNeeds::analyze(module);
    let mut used: HashSet<String> = module
        .imports
        .iter()
        .filter(|i| i.module == "rt")
        .map(|i| i.field.clone())
        .collect();
    if needs.trap {
        used.insert("__rt_trap".to_string());
    }
    if needs.cmd_buf {
        used.insert("dom_flush".to_string());
    }

    let uses_handles = used.iter().any(|f| {
        matches!(
            f.as_str(),
            "dom_query"
                | "dom_create"
                | "dom_create_in"
                | "dom_append"
                | "dom_insert_before"
                | "dom_remove"
                | "dom_on_click_fn"
                | "dom_set_click_fn"
                | "dom_set_input_fn"
                | "dom_set_keydown_fn"
                | "dom_set_submit_fn"
                | "dom_clear_fn"
                | "dom_set_event_fn"
                | "dom_clear_events"
                | "dom_get_value"
                | "dom_set_value"
                | "dom_flush"
                | "canvas_get"
                | "canvas_clear"
                | "canvas_fill_style"
                | "canvas_fill_rect"
                | "canvas_fill_circle"
                | "canvas_stroke_line"
                | "canvas_fill_text"
                | "webgl_init"
                | "webgl_clear"
                | "webgl_viewport"
                | "webgl_buffer_f32"
                | "webgl_uniform_1f"
                | "webgl_uniform_2f"
                | "webgl_uniform_3f"
                | "webgl_uniform_mat4_csv"
                | "webgl_draw_arrays"
                | "webgl_error"
                | "ws_connect"
                | "ws_send"
                | "ws_close"
                | "ws_ready_state"
        )
    });
    let uses_by_id = used.iter().any(|f| {
        matches!(
            f.as_str(),
            "dom_set_text"
                | "dom_set_int"
                | "dom_set_float"
                | "dom_set_html"
                | "dom_add_class"
                | "dom_remove_class"
                | "dom_on_click"
                | "dom_on_input"
        )
    });
    let uses_write_str = needs.alloc_str_export;

    let gc = needs.gc && (options.target == Target::Wasm || wasm_gc::frees_texts(module));
    let gc_calls = gc && needs.gc_calls;

    // Con recolector, las funciones que JavaScript guarda para después son raíces.
    // `{{H:x}}` las anota, `{{F}}` y `{{T}}` las sueltan, `{{K}}` pasa la anotación a `timers`
    // y `{{D}}` olvida los eventos de un elemento que ya no está.
    let hold = |src: &str| -> String {
        let mut out = String::new();
        let mut rest = src;
        while let Some(at) = rest.find("{{") {
            out.push_str(&rest[..at]);
            let Some(close) = rest[at + 2..].find("}}") else {
                out.push_str(&rest[at..]);
                return out;
            };
            let mark = &rest[at + 2..at + 2 + close];
            if gc {
                out.push_str(&match mark {
                    "F" => "held.delete(k); ".to_string(),
                    "T" => "held.delete(t.k); ".to_string(),
                    "K" => ", k".to_string(),
                    "C" => "gc?.collect(); ".to_string(),
                    "D" => "forget(handles[h]); ".to_string(),
                    _ if mark.starts_with("H:") => format!("const k = hold({}); ", &mark[2..]),
                    _ => format!("{{{{{mark}}}}}"),
                });
            }
            rest = &rest[at + 2 + close + 2..];
        }
        out + rest
    };

    let uses_timers = used.contains("time_set_timeout")
        || used.contains("time_set_interval")
        || used.contains("time_clear_timer");

    let mut out = String::new();
    out.push_str(&format!(
        "// rt+ micro-bridge for \"{}\" ({}) — Built by RFJ Software\nconst dec = new TextDecoder(\"utf-8\", {{ ignoreBOM: true }});\n",
        module.name,
        if options.release { "release" } else { "debug" }
    ));
    out.push_str(
        "export function readStr(memory, ptr) {\n  if (!memory || !ptr) return \"\";\n  const len = new DataView(memory.buffer).getUint32(ptr, true);\n  return dec.decode(new Uint8Array(memory.buffer, ptr + 4, len));\n}\n",
    );

    let uses_trap = used.contains("__rt_trap");
    let recursive = recursive_funcs(module);
    let deep = recursive.contains(&true);
    let out_of_memory = uses_trap && needs.arena;
    let warn_missing = uses_by_id;
    let places = !calls.is_empty() && (deep || out_of_memory || warn_missing);
    if uses_trap || deep {
        out.push_str("const halted = (why, at) => `rt+ se detuvo${at ? ` en ${at}` : \"\"}: ${why}`;\n");
    }
    let coded = options.release;
    if (uses_trap || places) && !coded {
        let names: Vec<String> = module.files.iter().map(|f| format!("{:?}", f)).collect();
        out.push_str(&format!("const FILES = [{}];\n", names.join(", ")));
    }
    if places {
        if coded {
            out.push_str("const hex = (n) => n.toString(16).toUpperCase();\n");
        }
        out.push_str(&call_table(module, calls, &recursive, !(out_of_memory || warn_missing), coded.then_some(sites)));
        out.push_str(&choose(PLACES_BRIDGE, PLACES_PARTS, coded));
    }
    if deep {
        out.push_str(&choose(if places { DEEP_BRIDGE } else { DEEP_GC_BRIDGE }, DEEP_PARTS, coded));
    }

    if uses_write_str {
        out.push_str(
            "const enc = new TextEncoder();\nfunction writeStr(instance, str) {\n  const bytes = enc.encode(str);\n  const ptr = instance.exports.__rt_alloc_str(bytes.length);\n  new Uint8Array(instance.exports.memory.buffer, ptr + 4, bytes.length).set(bytes);\n  return ptr;\n}\n",
        );
    }

    let uses_tasks = used.contains("task_start") || used.contains("task_start_file");
    if uses_tasks {
        out.push_str(&TASK_MODULE.replace("@EXPLAIN@", if deep { "explain(e);\n    " } else { "" })
            .replace("@FILE@", if coded { "" } else { " + (e.rtFile ? ` (${FILES[e.rtFile]})` : \"\")" })
            .replace("@FRAMES@", if places && deep { "withFrames(() => " } else { "" })
            .replace("@FRAMES_END@", if places && deep { ")" } else { "" }));
    }

    out.push_str(if gc {
        "export function createRtImports(getInstance, env = {}, gc = null) {\n"
    } else {
        "export function createRtImports(getInstance, env = {}) {\n"
    });
    out.push_str("  const doc = env.document ?? globalThis.document;\n");
    out.push_str("  const con = env.console ?? globalThis.console;\n");
    if uses_trap {
        out.push_str("  let noted = null;\n");
    }
    if gc {
        out.push_str(GC_BRIDGE);
    }
    out.push_str("  const mem = () => getInstance()?.exports?.memory;\n");

    if uses_by_id {
        if warn_missing {
            out.push_str(&choose(MISSING_BRIDGE, MISSING_PARTS, coded).replace("@PLACE@", if places { "placeOf(whereNow())" } else { "\"\"" }));
        } else {
            out.push_str("  const byId = (p) => doc ? doc.getElementById(readStr(mem(), p)) : null;\n");
        }
    }
    if uses_handles {
        out.push_str("  const handles = [null];\n  const reg = (el) => el ? (handles.push(el) - 1) : 0;\n");
    }
    if gc {
        out.push_str(&format!(
            "  if (gc) gc.collect = () => {{\n    if (wasmDepth > 0) {{ if (!queued) {{ queued = true; queueMicrotask(() => {{ queued = false; gc.collect?.(); }}); }} return; }}\n    const x = live()?.exports;\n    if (!x?.__rt_gc_due()) return;\n    x.__rt_gc_begin();\n    const mark = {};\n    for (const p of gc.pins) mark(p);\n    for (const ps of held) for (const p of ps) mark(p);\n{}    x.__rt_gc_end();\n  }};\n",
            // En `wasm-gc`, una función o una lista llega como objeto; un texto, como número.
            if options.target == Target::Wasm { "x.__rt_gc_mark" } else { "(p) => typeof p === \"number\" ? x.__rt_gc_mark(p) : x.__rt_gc_visit(p)" },
            if uses_handles {
                "    for (const e of handles) if (e) { for (const k of CBS) if (e[k]) mark(e[k]); for (const s of e.__rtEv ?? []) if (s.cb) mark(s.cb); }\n"
            } else {
                ""
            }
        ));
    }
    if used.contains("dom_create") || used.contains("dom_create_in") || used.contains("dom_flush") {
        out.push_str(SAFE_TAG);
    }
    if uses_timers {
        out.push_str("  const timers = new Map();\n  let nextTimerId = 1;\n");
    }

    if used.contains("http_get") || used.contains("http_request") {
        // Solo un fallo de red llama a `errCb(0)`; un fallo dentro de `okCb` sigue su curso.
        out.push_str(&hold(
            "  const httpDone = async (go, okCb, errCb) => { {{H:okCb, errCb}}let r, text; try { r = await go(); if (r.ok) text = await r.text(); } catch { r = null; } {{F}}const i = getInstance(); if (r?.ok) i.exports.__rt_invoke_str(okCb, writeStr(i, text)); else i?.exports?.__rt_invoke_i32(errCb, r?.status ?? 0); };\n",
        ));
    }

    let uses_events = used.contains("dom_set_event_fn");
    // La clase solo está en el programa si usa `table_view`.
    let uses_rows = module.string_pool.bytes.windows(15).any(|w| w == b"rt-table-window");
    let uses_files = ["file_upload", "file_text", "file_url", "file_release", "task_start_file"].iter().any(|f| used.contains(*f));
    let uses_gpu = used.contains("gpu_check") || used.contains("gpu_run");
    if used.contains("http_exchange") {
        // Entrega `código\ncabeceras\n\ncuerpo`; `0` si no hubo respuesta completa.
        out.push_str(&hold(
            "  const httpAll = async (go, cb) => { {{H:cb}}let raw; try { const r = await go(); let h = \"\"; r.headers?.forEach?.((v, n) => { h += `${n}: ${v}\\n`; }); raw = `${r.status}\\n${h || \"\\n\"}\\n${await r.text()}`; } catch { raw = \"0\\n\\n\\n\"; } {{F}}const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, raw)); };\n",
        ));
    }
    if used.contains("http_start") || used.contains("file_upload") {
        out.push_str("  const reqs = new Map();\n  let nextReq = 1;\n");
    }
    if uses_files {
        out.push_str(FILES_BRIDGE);
    }
    if uses_tasks {
        out.push_str(&hold(TASK_BRIDGE));
    }
    if uses_gpu {
        out.push_str("  let gpuDev, gpuInit;\n  const gpuPipes = new Map();\n  const getGpu = () => gpuDev ? Promise.resolve(gpuDev) : (gpuInit ??= (async () => { try { const ad = await (env.navigator ?? globalThis.navigator)?.gpu?.requestAdapter?.(); if (!ad) throw new Error(\"WebGPU no está disponible en este navegador\"); const dev = await ad.requestDevice(); dev.addEventListener?.(\"uncapturederror\", (ev) => { (env.console ?? globalThis.console)?.error?.(\"[rt+ gpu]\", ev?.error?.message ?? ev); }); dev.lost?.then(() => { if (gpuDev === dev) { gpuDev = null; gpuInit = null; gpuPipes.clear(); } }); return (gpuDev = dev); } catch (e) { gpuInit = null; throw e; } })());\n");
    }
    if used.contains("http_start") {
        // Como `http_exchange`, con límite de tiempo (`-1`) y sin aviso si se cancela.
        out.push_str(&hold(
            "  const httpStart = async (id, ac, ms, go, cb) => { {{H:cb}}let raw, late = false; const t = ms > 0 ? setTimeout(() => { late = true; ac.abort(); }, ms) : 0; try { const r = await go(); let h = \"\"; r.headers?.forEach?.((v, n) => { h += `${n}: ${v}\\n`; }); raw = `${r.status}\\n${h || \"\\n\"}\\n${await r.text()}`; } catch { raw = late ? \"-1\\n\\n\\n\" : \"0\\n\\n\\n\"; } clearTimeout(t); {{F}}if (!reqs.delete(id)) return; const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, raw)); };\n",
        ));
    }
    if used.iter().any(|f| f.starts_with("fmt_")) {
        // Crear un formato de `Intl` es lento, así que se guardan (con límite de 64 entradas).
        out.push_str("  const intl = new Map();\n  const fmt = (kind, locale, opts) => { const k = kind + locale + JSON.stringify(opts); let f = intl.get(k); if (!f) { f = new Intl[kind](locale || undefined, opts); if (intl.size >= 64) intl.delete(intl.keys().next().value); intl.set(k, f); } return f; };\n");
    }
    if used.contains("router_on_change") {
        out.push_str(if gc {
            "  let routerHashK = 0, routerHashFn = null;\n"
        } else {
            "  let routerHashFn = null;\n"
        });
    }
    if used.contains("router_on_popstate") {
        out.push_str(if gc {
            "  let routerPopK = 0, routerPopFn = null;\n"
        } else {
            "  let routerPopFn = null;\n"
        });
    }
    if uses_events || used.contains("dom_set_input_fn") {
        out.push_str(EDIT_BRIDGE);
    }
    if uses_events {
        // Un archivo se queda en JavaScript; el programa recibe su ficha, con un número.
        let files = "ev.type === \"drop\" || e.type === \"file\" ? keepFiles(e, ev) : ";
        let mut src = EVENTS_BRIDGE.replace("@FILES@", if uses_files { files } else { "" });
        for (mark, code) in [
            ("@ROWS@", ROWS_BRIDGE),
            ("@SARG@", ", s"),
            ("@SVAL@", ", s"),
            ("@SIZE@", "s.flags & 32 ? rowsSize(e) : "),
            ("@FOCUS@", "else if (s.flags & 32) rowsKeepFocus(e, go); "),
        ] {
            src = src.replace(mark, if uses_rows { code } else { "" });
        }
        out.push_str(&src);
    }

    if used.contains("page_report") || used.contains("page_report_note") {
        out.push_str("  let note = () => false;\n");
    }
    if used.contains("page_theme") {
        out.push_str("  let themeQuery = null;\n");
    }
    out.push_str("  const rt = {\n");
    if used.contains("dom_set_text") {
        out.push_str("    dom_set_text(id, t) { const e = byId(id); if (e) e.textContent = readStr(mem(), t); },\n");
    }
    if used.contains("dom_set_int") {
        out.push_str("    dom_set_int(id, v) { const e = byId(id); if (e) e.textContent = String(v); },\n");
    }
    if used.contains("dom_set_float") {
        out.push_str("    dom_set_float(id, v) { const e = byId(id); if (e) e.textContent = String(v); },\n");
    }
    if used.contains("dom_set_html") {
        out.push_str("    dom_set_html(id, h) { const e = byId(id); if (e) e.innerHTML = readStr(mem(), h); },\n");
    }
    if used.contains("dom_add_class") {
        out.push_str("    dom_add_class(id, c) { const e = byId(id); e?.classList?.add(readStr(mem(), c)); },\n");
    }
    if used.contains("dom_remove_class") {
        out.push_str("    dom_remove_class(id, c) { const e = byId(id); e?.classList?.remove(readStr(mem(), c)); },\n");
    }
    if used.contains("dom_on_click") {
        out.push_str("    dom_on_click(id, h) { const e = byId(id), fnName = readStr(mem(), h); if (e) e.addEventListener(\"click\", () => getInstance()?.exports?.[fnName]?.()); },\n");
    }
    if used.contains("dom_on_input") {
        out.push_str("    dom_on_input(id, h) { const e = byId(id), fnName = readStr(mem(), h); if (e) e.addEventListener(\"input\", () => getInstance()?.exports?.[fnName]?.()); },\n");
    }
    if used.contains("app_try") {
        // `undo` rehace la pantalla y `again` lo repite si faltó memoria; el fallo sigue su curso para que la consola y `std/report` lo vean.
        out.push_str("    app_try(draw, undo, again) { @TRY@ },\n".replace("@TRY@", &hold(APP_TRY)).as_str());
    }
    if used.contains("dom_query") {
        out.push_str("    dom_query(sel) { return doc ? reg(doc.querySelector(readStr(mem(), sel))) : 0; },\n");
    }
    if used.contains("dom_create") {
        out.push_str("    dom_create(tag) { return doc ? reg(doc.createElement(safeTag(readStr(mem(), tag)))) : 0; },\n");
    }
    if used.contains("dom_create_in") {
        // Dentro de un SVG o MathML los elementos necesitan su espacio de nombres para dibujarse.
        out.push_str("    dom_create_in(p, tag) { if (!doc) return 0; const t = safeTag(readStr(mem(), tag)); if (!t) return reg(doc.createTextNode(\"\")); const pe = handles[p], ns = t === \"svg\" ? \"http://www.w3.org/2000/svg\" : t === \"math\" ? \"http://www.w3.org/1998/Math/MathML\" : pe?.localName !== \"foreignObject\" && pe?.localName !== \"annotation-xml\" && (pe?.namespaceURI?.endsWith(\"/svg\") || pe?.namespaceURI?.endsWith(\"/MathML\")) ? pe.namespaceURI : null; return reg(ns && doc.createElementNS ? doc.createElementNS(ns, t) : doc.createElement(t)); },\n");
    }
    if used.contains("dom_append") {
        out.push_str("    dom_append(p, c) { handles[p]?.appendChild?.(handles[c]); },\n");
    }
    if used.contains("dom_insert_before") {
        let src = "    dom_insert_before(p, c, r) { const pe = handles[p], ce = handles[c], re = r ? handles[r] : null; if (pe && ce) { const act = globalThis.document?.activeElement, foc = act && ce.contains?.(act); if (re && typeof pe.insertBefore === \"function\") pe.insertBefore(ce, re); else pe.appendChild?.(ce); if (foc && document.activeElement !== act) act.focus?.({ preventScroll: true }); } },\n";
        out.push_str(&if uses_events {
            src.replace("if (pe && ce) {", "if (pe && ce) still(() => {")
                .replace("preventScroll: true }); } }", "preventScroll: true }); }); }")
        } else {
            src.to_string()
        });
    }
    if used.contains("dom_remove") {
        out.push_str(&hold(if uses_events {
            "    dom_remove(h) { still(() => { const e = handles[h]; if (e?.open && e.localName === \"dialog\") e.close(); e?.remove?.(); }); for (const s of handles[h]?.__rtEv ?? []) s.cb = null; {{D}}handles[h] = null; },\n"
        } else {
            "    dom_remove(h) { handles[h]?.remove?.(); {{D}}handles[h] = null; },\n"
        }));
    }
    if used.contains("dom_on_click_fn") {
        out.push_str(&hold(
            "    dom_on_click_fn(h, cb) { {{H:cb}}handles[h]?.addEventListener(\"click\", () => getInstance()?.exports?.__rt_invoke_void(cb)); },\n",
        ));
    }
    if used.contains("dom_set_click_fn") {
        out.push_str("    dom_set_click_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtClickCb = cb; if (!e.__rtClickBound) { e.__rtClickBound = true; e.addEventListener(\"click\", () => { if (e.__rtClickCb != null) getInstance()?.exports?.__rt_invoke_void(e.__rtClickCb); }); } },\n");
    }
    if used.contains("dom_set_input_fn") {
        out.push_str("    dom_set_input_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtInputCb = cb; if (!e.__rtInputBound) { e.__rtInputBound = true; e.addEventListener(\"input\", () => { if (e.__rtInputCb == null) return; const i = getInstance(); edit(e, () => i?.exports?.__rt_invoke_str(e.__rtInputCb, writeStr(i, e.value ?? \"\"))); }); } },\n");
    }
    if used.contains("dom_set_keydown_fn") {
        out.push_str("    dom_set_keydown_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtKeyCb = cb; if (!e.__rtKeyBound) { e.__rtKeyBound = true; e.addEventListener(\"keydown\", (ev) => { if (e.__rtKeyCb == null) return; const i = getInstance(); i?.exports?.__rt_invoke_str(e.__rtKeyCb, writeStr(i, ev?.key ?? \"\")); }); } },\n");
    }
    if used.contains("dom_set_submit_fn") {
        out.push_str("    dom_set_submit_fn(h, cb) { const e = handles[h]; if (!e) return; e.__rtSubCb = cb; if (!e.__rtSubBound) { e.__rtSubBound = true; e.addEventListener(\"submit\", (ev) => { if (e.__rtSubCb == null) return; ev?.preventDefault?.(); getInstance()?.exports?.__rt_invoke_void(e.__rtSubCb); }); } },\n");
    }
    if used.contains("dom_clear_fn") {
        out.push_str("    dom_clear_fn(h, k) { const e = handles[h]; if (e) e[[\"__rtClickCb\", \"__rtInputCb\", \"__rtKeyCb\", \"__rtSubCb\"][k]] = null; },\n");
    }
    if uses_events {
        out.push_str(&"    dom_set_event_fn(h, i, spec, flags, cb) { const e = handles[h]; if (!e) return; const [type, ...keys] = readStr(mem(), spec).split(\"\\n\"), evs = e.__rtEv ??= [], old = evs[i]; if (old?.type === type) { Object.assign(old, { keys, flags, cb });@OLD@ return; } if (old) e.removeEventListener(old.type, old.fn); const s = evs[i] = { type, keys, flags, cb }; s.fn = (ev) => onEvent(e, s, ev ?? { type }); e.addEventListener?.(type, s.fn); if (flags & 16) showModal(e);@NEW@ },\n"
            .replace("@OLD@", if uses_rows { " if (flags & 32) rowsDrawn(e, old, keys.splice(0).join(\"\\n\"));" } else { "" })
            .replace("@NEW@", if uses_rows { " if (flags & 32) rowsDrawn(e, s, keys.splice(0).join(\"\\n\"));" } else { "" }));
    }
    if used.contains("dom_clear_events") {
        out.push_str("    dom_clear_events(h, from) { const e = handles[h]; for (const s of e?.__rtEv?.splice(from) ?? []) e.removeEventListener?.(s.type, s.fn); },\n");
    }
    if used.contains("dom_get_value") {
        out.push_str("    dom_get_value(h) { return writeStr(getInstance(), handles[h]?.value ?? \"\"); },\n");
    }
    if used.contains("dom_set_value") {
        out.push_str("    dom_set_value(h, v) { const e = handles[h]; if (e) e.value = readStr(mem(), v); },\n");
    }
    if used.contains("canvas_get") {
        out.push_str("    canvas_get(sel) { const el = doc?.querySelector(readStr(mem(), sel)), ctx = el?.getContext?.(\"2d\"); return ctx ? (ctx.__rtH ??= reg(ctx)) : 0; },\n");
    }
    if used.contains("canvas_clear") {
        out.push_str("    canvas_clear(ctx, w, h) { handles[ctx]?.clearRect(0, 0, w, h); },\n");
    }
    if used.contains("canvas_fill_style") {
        out.push_str("    canvas_fill_style(ctx, c) { const x = handles[ctx]; if (x) x.fillStyle = readStr(mem(), c); },\n");
    }
    if used.contains("canvas_fill_rect") {
        out.push_str("    canvas_fill_rect(ctx, x, y, w, h) { handles[ctx]?.fillRect(x, y, w, h); },\n");
    }
    if used.contains("canvas_fill_circle") {
        out.push_str("    canvas_fill_circle(ctx, x, y, r) { const c = handles[ctx]; if (c) { c.beginPath(); c.arc(x, y, r, 0, Math.PI * 2); c.fill(); } },\n");
    }
    if used.contains("canvas_stroke_line") {
        out.push_str("    canvas_stroke_line(ctx, x1, y1, x2, y2, w) { const c = handles[ctx]; if (c) { c.lineWidth = w; c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2, y2); c.stroke(); } },\n");
    }
    if used.contains("canvas_fill_text") {
        out.push_str("    canvas_fill_text(ctx, t, x, y) { handles[ctx]?.fillText(readStr(mem(), t), x, y); },\n");
    }
    if used.contains("webgl_init") {
        out.push_str("    webgl_init(sel, vs, fs) { const el = doc?.querySelector(readStr(mem(), sel)), gl = el?.getContext?.(\"webgl2\") ?? el?.getContext?.(\"webgl\"); if (!gl) return 0; const comp = (tp, src) => { const sh = gl.createShader(tp); gl.shaderSource(sh, src); gl.compileShader(sh); return gl.getShaderParameter(sh, gl.COMPILE_STATUS) ? sh : { err: gl.getShaderInfoLog(sh) || \"shader error\" }; }; const v = comp(gl.VERTEX_SHADER, readStr(mem(), vs)), f = comp(gl.FRAGMENT_SHADER, readStr(mem(), fs)); if (v.err || f.err) return 0; const prog = gl.createProgram(); gl.attachShader(prog, v); gl.attachShader(prog, f); gl.linkProgram(prog); if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return 0; gl.enable(gl.DEPTH_TEST); gl.useProgram(prog); return reg({ gl, prog, locs: {}, bufs: {}, err: \"\" }); },\n");
    }
    if used.contains("webgl_clear") {
        out.push_str("    webgl_clear(ctx, r, g, b, a) { const s = handles[ctx]; if (s) { s.gl.clearColor(r, g, b, a); s.gl.clear(s.gl.COLOR_BUFFER_BIT | s.gl.DEPTH_BUFFER_BIT); } },\n");
    }
    if used.contains("webgl_viewport") {
        out.push_str("    webgl_viewport(ctx, w, h) { handles[ctx]?.gl.viewport(0, 0, w, h); },\n");
    }
    if used.contains("webgl_buffer_f32") {
        out.push_str("    webgl_buffer_f32(ctx, name, data, size) { const s = handles[ctx]; if (!s) return; const n = readStr(mem(), name), arr = new Float32Array(readStr(mem(), data).split(\",\").filter(Boolean).map(Number)); const loc = s.gl.getAttribLocation(s.prog, n); if (loc < 0) return; const buf = (s.bufs[n] ??= s.gl.createBuffer()); s.gl.bindBuffer(s.gl.ARRAY_BUFFER, buf); s.gl.bufferData(s.gl.ARRAY_BUFFER, arr, s.gl.STATIC_DRAW); s.gl.enableVertexAttribArray(loc); s.gl.vertexAttribPointer(loc, size, s.gl.FLOAT, false, 0, 0); },\n");
    }
    if used.contains("webgl_uniform_1f") {
        out.push_str("    webgl_uniform_1f(ctx, name, v) { const s = handles[ctx]; if (!s) return; const n = readStr(mem(), name), loc = (s.locs[n] ??= s.gl.getUniformLocation(s.prog, n)); if (loc) { s.gl.useProgram(s.prog); s.gl.uniform1f(loc, v); } },\n");
    }
    if used.contains("webgl_uniform_2f") {
        out.push_str("    webgl_uniform_2f(ctx, name, x, y) { const s = handles[ctx]; if (!s) return; const n = readStr(mem(), name), loc = (s.locs[n] ??= s.gl.getUniformLocation(s.prog, n)); if (loc) { s.gl.useProgram(s.prog); s.gl.uniform2f(loc, x, y); } },\n");
    }
    if used.contains("webgl_uniform_3f") {
        out.push_str("    webgl_uniform_3f(ctx, name, x, y, z) { const s = handles[ctx]; if (!s) return; const n = readStr(mem(), name), loc = (s.locs[n] ??= s.gl.getUniformLocation(s.prog, n)); if (loc) { s.gl.useProgram(s.prog); s.gl.uniform3f(loc, x, y, z); } },\n");
    }
    if used.contains("webgl_uniform_mat4_csv") {
        out.push_str("    webgl_uniform_mat4_csv(ctx, name, csv) { const s = handles[ctx]; if (!s) return; const n = readStr(mem(), name), loc = (s.locs[n] ??= s.gl.getUniformLocation(s.prog, n)); if (loc) { s.gl.useProgram(s.prog); s.gl.uniformMatrix4fv(loc, false, new Float32Array(readStr(mem(), csv).split(\",\").filter(Boolean).map(Number))); } },\n");
    }
    if used.contains("webgl_draw_arrays") {
        out.push_str("    webgl_draw_arrays(ctx, mode, first, count) { const s = handles[ctx]; if (s) { s.gl.useProgram(s.prog); s.gl.drawArrays(mode, first, count); } },\n");
    }
    if used.contains("webgl_error") {
        out.push_str("    webgl_error(ctx) { return writeStr(getInstance(), handles[ctx]?.err ?? \"\"); },\n");
    }
    if used.contains("router_get_hash") {
        out.push_str("    router_get_hash() { const l = env.location ?? globalThis.location; return writeStr(getInstance(), l?.hash ?? \"\"); },\n");
    }
    if used.contains("router_set_hash") {
        out.push_str("    router_set_hash(h) { const l = env.location ?? globalThis.location; if (l) l.hash = readStr(mem(), h); },\n");
    }
    if used.contains("router_on_change") {
        let hold_swap = if gc {
            "if (routerHashK) held.delete(routerHashK); routerHashK = hold(cb); "
        } else {
            ""
        };
        out.push_str(&format!(
            "    router_on_change(cb) {{ {hold_swap}const w = env.window ?? globalThis.window, l = env.location ?? globalThis.location; if (w) {{ if (routerHashFn) w.removeEventListener?.(\"hashchange\", routerHashFn); routerHashFn = () => {{ const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, l?.hash ?? \"\")); }}; w.addEventListener?.(\"hashchange\", routerHashFn); }} }},\n"
        ));
    }
    if used.contains("router_get_path") {
        out.push_str("    router_get_path() { const l = env.location ?? globalThis.location; return writeStr(getInstance(), (l?.pathname ?? \"/\") + (l?.search ?? \"\")); },\n");
    }
    if used.contains("router_push") {
        out.push_str("    router_push(p) { const path = readStr(mem(), p); (env.history ?? globalThis.history)?.pushState?.({}, \"\", path); const l = env.location; if (l && typeof l === \"object\") { const q = path.indexOf(\"?\"); l.pathname = q >= 0 ? path.slice(0, q) : path; l.search = q >= 0 ? path.slice(q) : \"\"; } },\n");
    }
    if used.contains("router_back_history") {
        out.push_str("    router_back_history() { (env.history ?? globalThis.history)?.back?.(); },\n");
    }
    if used.contains("router_on_popstate") {
        let hold_swap = if gc {
            "if (routerPopK) held.delete(routerPopK); routerPopK = hold(cb); "
        } else {
            ""
        };
        out.push_str(&format!(
            "    router_on_popstate(cb) {{ {hold_swap}const w = env.window ?? globalThis.window, l = env.location ?? globalThis.location; if (w) {{ if (routerPopFn) w.removeEventListener?.(\"popstate\", routerPopFn); routerPopFn = () => {{ const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, (l?.pathname ?? \"/\") + (l?.search ?? \"\"))); }}; w.addEventListener?.(\"popstate\", routerPopFn); }} }},\n"
        ));
    }
    if used.contains("shell_get_session") {
        out.push_str("    shell_get_session() { const s = env.shell ?? globalThis.__rtShell; return writeStr(getInstance(), s?.getSession?.() ?? \"\"); },\n");
    }
    if used.contains("shell_emit_event") {
        out.push_str("    shell_emit_event(t, p) { const m = mem(), s = env.shell ?? globalThis.__rtShell; s?.emit?.(readStr(m, t), readStr(m, p)); },\n");
    }
    if used.contains("shell_on_context") {
        out.push_str(&hold(
            "    shell_on_context(cb) { {{H:cb}}const s = env.shell ?? globalThis.__rtShell; s?.onContext?.((ctx) => { const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, String(ctx ?? \"\"))); }); },\n",
        ));
    }
    if used.contains("shell_on_event") {
        out.push_str(&hold(
            "    shell_on_event(t, cb) { {{H:cb}}const s = env.shell ?? globalThis.__rtShell; s?.onEvent?.(readStr(mem(), t), (p) => { const i = getInstance(); i?.exports?.__rt_invoke_str(cb, writeStr(i, String(p ?? \"\"))); }); },\n",
        ));
    }
    if used.contains("dom_flush") {
        // `--x` es una variable CSS (`ui_var`), no un atributo.
        // Un enlace `javascript:`, un `on...` o un `srcdoc` ejecutan lo que lleven dentro.
        let set_attr = if needs.set_attr {
            r#"        else if (op === 6) {
          const k = readStr(m, dv.getInt32(off + 5, true)), v = readStr(m, dv.getInt32(off + 9, true));
          if (k.startsWith("--")) el?.style?.setProperty(k, v);
          else if (/^(on|srcdoc$|http-equiv$)/i.test(k) || /^(javascript:|vbscript:|data:text\/html|data:image\/svg\+xml|data:application\/xhtml\+xml|data:(text|application)\/xml)/i.test(v.replace(/[\0- ]/g, ""))) { con?.error(`rt+: atributo ${k} no permitido: ejecuta código`); el?.removeAttribute?.(k); }
          else el?.setAttribute?.(k, v);
          if (el && (k === "checked" || k === "selected" || k === "muted" || k === "open")) el[k] = true;
          off += 13;
        }
"#
        } else {
            ""
        };
        out.push_str(&r#"    dom_flush(ptr, len) {
      const m = mem(), dv = new DataView(m.buffer);
      let off = ptr, end = ptr + len;
      while (off < end) {
        const op = dv.getUint8(off), h = dv.getInt32(off + 1, true), el = handles[h];
        if (op === 1) { if (el) el.textContent = readStr(m, dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 2) { if (el) el.textContent = String(dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 3) { if (el) el.innerHTML = readStr(m, dv.getInt32(off + 5, true)); off += 9; }
        else if (op === 4) { el?.classList?.add(readStr(m, dv.getInt32(off + 5, true))); off += 9; }
        else if (op === 5) { el?.classList?.remove(readStr(m, dv.getInt32(off + 5, true))); off += 9; }
@ATTR@        else if (op === 7) { if (el) el.textContent = ""; off += 5; }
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
          if (el && (k === "checked" || k === "selected" || k === "muted" || k === "open")) el[k] = false;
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
"#
        .replace("@ATTR@", set_attr));
    }
    if used.contains("http_get") {
        out.push_str(
            "    http_get(urlPtr, okCb, errCb) { const url = readStr(mem(), urlPtr), fn = env.fetch ?? globalThis.fetch; httpDone(() => fn(url), okCb, errCb); },\n",
        );
    }
    if used.contains("http_request") {
        out.push_str(
            "    http_request(mPtr, urlPtr, hdrPtr, bodyPtr, okCb, errCb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), hdrRaw = readStr(m, hdrPtr), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch; httpDone(() => fn(url, { method, headers: hdrRaw ? JSON.parse(hdrRaw) : {}, body: body || undefined }), okCb, errCb); },\n",
        );
    }
    if used.contains("http_exchange") {
        out.push_str("    http_exchange(mPtr, urlPtr, hdrPtr, bodyPtr, cb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), hdr = readStr(m, hdrPtr), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch; httpAll(() => fn(url, { method, headers: hdr ? JSON.parse(hdr) : {}, body: body || undefined }), cb); },\n");
    }
    if used.contains("http_start") {
        out.push_str("    http_start(mPtr, urlPtr, hdrPtr, bodyPtr, ms, cb) { const m = mem(), method = readStr(m, mPtr), url = readStr(m, urlPtr), hdr = readStr(m, hdrPtr), body = readStr(m, bodyPtr), fn = env.fetch ?? globalThis.fetch, id = nextReq++, ac = new AbortController(); reqs.set(id, ac); httpStart(id, ac, ms, () => fn(url, { method, headers: hdr ? JSON.parse(hdr) : {}, body: body || undefined, signal: ac.signal }), cb); return id; },\n");
    }
    if used.contains("http_abort") {
        out.push_str(if used.contains("http_start") || used.contains("file_upload") {
            "    http_abort(id) { const ac = reqs.get(id); reqs.delete(id); ac?.abort(); },\n"
        } else {
            "    http_abort() {},\n"
        });
    }
    if used.contains("file_upload") {
        // `fetch` no informa del progreso de un envío.
        out.push_str(&hold(
            "    file_upload(mPtr, uPtr, hPtr, fid, fPtr, xPtr, ms, prog, cb) { const m = mem(), id = nextReq++, x = new XMLHttpRequest(), form = new FormData(), f = files.get(fid), method = readStr(m, mPtr), url = readStr(m, uPtr), hRaw = readStr(m, hPtr), fName = readStr(m, fPtr), xRaw = readStr(m, xPtr); {{H:prog, cb}}const end = (raw) => { {{F}}if (!reqs.delete(id)) return; const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, raw)); }; reqs.set(id, x); try { const headers = JSON.parse(hRaw || \"{}\"); for (const [k, v] of Object.entries(JSON.parse(xRaw || \"{}\"))) form.append(k, String(v)); if (f) form.append(fName, f, f.name); x.open(method, url); for (const [k, v] of Object.entries(headers)) x.setRequestHeader(k, v); } catch { setTimeout(() => end(\"0\\n\\n\\n\"), 0); return id; } x.timeout = ms; let last = -1; x.upload.onprogress = (e) => { const p = e.total ? Math.floor(e.loaded * 100 / e.total) : 0; if (p !== last && reqs.has(id)) { last = p; getInstance().exports.__rt_invoke_i32(prog, p); } }; x.onload = () => { const h = x.getAllResponseHeaders().replace(/\\r/g, \"\"); end(`${x.status}\\n${h || \"\\n\"}\\n${x.responseText}`); }; x.onerror = x.onabort = () => end(\"0\\n\\n\\n\"); x.ontimeout = () => end(\"-1\\n\\n\\n\"); if (f) x.send(form); else setTimeout(() => end(\"0\\n\\n\\n\"), 0); return id; },\n",
        ));
    }
    if used.contains("file_text") {
        out.push_str(&hold(
            "    file_text(id, cb) { {{H:cb}}const done = (t) => { {{F}}const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, t)); }; (files.get(id)?.text() ?? Promise.resolve(\"\")).catch(() => \"\").then(done); },\n",
        ));
    }
    if used.contains("page_report") {
        out.push_str(&hold(
            "    page_report(uPtr, vPtr, cb) { {{H:cb}}const m = mem(), url = readStr(m, uPtr), version = readStr(m, vPtr), w = env.window ?? globalThis.window, seen = new Set(); let busy = false; note = (message) => { if (seen.size >= 10 || seen.has(message)) return false; seen.add(message); const l = env.location ?? globalThis.location; (env.fetch ?? globalThis.fetch)(url, { method: \"POST\", keepalive: true, headers: { \"Content-Type\": \"application/json\" }, body: JSON.stringify({ message: message.slice(0, 500), path: l?.pathname ?? \"\", version, agent: globalThis.navigator?.userAgent ?? \"\", time: new Date().toISOString() }) }).catch(() => {}); return true; }; const fail = (e) => { const text = String(e?.message ?? e); if (!note(text) || busy) return; setTimeout(() => { busy = true; try { const i = getInstance(); i.exports.__rt_invoke_str(cb, writeStr(i, text)); } finally { busy = false; } }, 0); }; w?.addEventListener?.(\"error\", (e) => fail(e.error ?? e.message)); w?.addEventListener?.(\"unhandledrejection\", (e) => fail(e.reason)); },\n",
        ));
    }
    if uses_tasks {
        out.push_str("    task_start(kp, w, ip, prog, ok, fail) { taskPut(readStr(mem(), kp), { code: taskCode(w), input: bytesAt(ip) }, prog, ok, fail); },\n");
        if used.contains("task_start_file") {
            out.push_str("    task_start_file(kp, w, id, prog, ok, fail) { taskPut(readStr(mem(), kp), { code: taskCode(w), file: files.get(id) }, prog, ok, fail); },\n");
        }
        out.push_str("    task_result(p) { env.taskResult?.(bytesAt(p)); },\n");
    }
    if used.contains("task_cancel") {
        out.push_str(if uses_tasks {
            "    task_cancel(kp) { const t = tasks.get(readStr(mem(), kp)); if (t) taskDrop(t); },\n"
        } else {
            "    task_cancel() {},\n"
        });
    }
    if used.contains("task_progress") {
        // Fuera de una tarea no hay a quién avisar.
        out.push_str("    task_progress(n) { env.taskProgress?.(n); },\n");
    }
    if used.contains("gpu_check") {
        out.push_str(&hold(
            "    gpu_check(cb) { {{H:cb}}(async () => { let ok = 0; try { ok = (await (env.navigator ?? globalThis.navigator)?.gpu?.requestAdapter?.()) ? 1 : 0; } catch {} {{F}}getInstance().exports.__rt_invoke_i32(cb, ok); })(); },\n",
        ));
    }
    if used.contains("gpu_run") {
        out.push_str(&hold(
            "    gpu_run(wPtr, iPtr, outLen, gx, okCb, errCb) { const m = mem(), wgsl = readStr(m, wPtr), raw = readStr(m, iPtr); {{H:okCb, errCb}}(async () => { let inBuf, outBuf, readBuf; try { if (outLen <= 0 || gx <= 0) throw new Error(\"out_len y workgroups_x deben ser mayores que 0\"); const dev = await getGpu(), inArr = raw ? Float32Array.from(raw.split(\",\").map(Number)) : new Float32Array(0), inSize = Math.max(4, inArr.byteLength), outSize = Math.max(4, outLen * 4), lim = dev.limits, maxBuf = lim?.maxStorageBufferBindingSize ?? Infinity, maxWg = lim?.maxComputeWorkgroupsPerDimension ?? Infinity; if (inSize > maxBuf || outSize > maxBuf) throw new Error(\"el buffer supera maxStorageBufferBindingSize del adaptador WebGPU\"); if (gx > maxWg) throw new Error(\"workgroups_x supera maxComputeWorkgroupsPerDimension del adaptador WebGPU\"); dev.pushErrorScope?.(\"validation\"); let pipe = gpuPipes.get(wgsl); if (!pipe) { const mod = dev.createShaderModule({ code: wgsl }); if (mod.getCompilationInfo) { const info = await mod.getCompilationInfo(); const bad = info.messages?.find((x) => x.type === \"error\"); if (bad) throw new Error(`WGSL ${bad.lineNum}: ${bad.message}`); } pipe = dev.createComputePipeline({ layout: \"auto\", compute: { module: mod, entryPoint: \"main\" } }); if (gpuPipes.size >= 32) gpuPipes.delete(gpuPipes.keys().next().value); gpuPipes.set(wgsl, pipe); } const U = globalThis.GPUBufferUsage ?? { STORAGE: 128, COPY_SRC: 4, COPY_DST: 8, MAP_READ: 1 }; inBuf = dev.createBuffer({ size: inSize, usage: U.STORAGE | U.COPY_DST }); outBuf = dev.createBuffer({ size: outSize, usage: U.STORAGE | U.COPY_SRC }); readBuf = dev.createBuffer({ size: outSize, usage: U.MAP_READ | U.COPY_DST }); if (inArr.byteLength) dev.queue.writeBuffer(inBuf, 0, inArr); const bg = dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: inBuf } }, { binding: 1, resource: { buffer: outBuf } }] }), enc = dev.createCommandEncoder(), pass = enc.beginComputePass(); pass.setPipeline(pipe); pass.setBindGroup(0, bg); pass.dispatchWorkgroups(gx); pass.end(); enc.copyBufferToBuffer(outBuf, 0, readBuf, 0, outSize); dev.queue.submit([enc.finish()]); const gpuErr = await dev.popErrorScope?.(); if (gpuErr) throw new Error(gpuErr.message || \"error de validación WebGPU\"); await readBuf.mapAsync(globalThis.GPUMapMode?.READ ?? 1); const vals = Array.from(new Float32Array(readBuf.getMappedRange()).slice(0, outLen)).join(\",\"); readBuf.unmap(); {{F}}const i = getInstance(); i.exports.__rt_invoke_str(okCb, writeStr(i, vals)); } catch (e) { {{F}}const i = getInstance(); i.exports.__rt_invoke_str(errCb, writeStr(i, String(e?.message ?? e))); } finally { inBuf?.destroy?.(); outBuf?.destroy?.(); readBuf?.destroy?.(); } })(); },\n",
        ));
    }
    for (field, js) in [
        ("page_report_note", "page_report_note(p) { note(readStr(mem(), p)); }"),
        ("file_url", "file_url(id) { const f = files.get(id); if (f && !f.__rtUrl) f.__rtUrl = URL.createObjectURL(f); return writeStr(getInstance(), f?.__rtUrl ?? \"\"); }"),
        ("file_release", "file_release(id) { const f = files.get(id); if (f?.__rtUrl) { URL.revokeObjectURL(f.__rtUrl); f.__rtUrl = null; } files.delete(id); }"),
        ("file_save", "file_save(n, t, s) { if (!doc || !globalThis.URL?.createObjectURL) return; const m = mem(), a = doc.createElement(\"a\"), url = URL.createObjectURL(new Blob([readStr(m, s)], { type: readStr(m, t) })); a.href = url; a.download = readStr(m, n); a.click(); setTimeout(() => URL.revokeObjectURL(url), 60000); }"),
        ("page_langs", "page_langs() { const n = env.navigator ?? globalThis.navigator; return writeStr(getInstance(), (n?.languages ?? []).join(\"\\n\")); }"),
        ("page_set_lang", "page_set_lang(p) { const l = readStr(mem(), p), r = doc?.documentElement; if (r) { r.setAttribute(\"lang\", l); r.setAttribute(\"dir\", /^(ar|he|fa|ur)\\b/i.test(l) ? \"rtl\" : \"ltr\"); } }"),
        ("page_theme", "page_theme(p) { const t = readStr(mem(), p), r = doc?.documentElement, q = globalThis.matchMedia?.(\"(prefers-color-scheme: dark)\"); const set = () => r?.setAttribute(\"data-theme\", t === \"auto\" ? (q?.matches ? \"dark\" : \"light\") : t); if (themeQuery) themeQuery.onchange = null; themeQuery = q; if (q) q.onchange = t === \"auto\" ? set : null; set(); }"),
        ("page_print", "page_print() { (env.window ?? globalThis.window)?.print?.(); }"),
        // Una hoja construida funciona con una política de seguridad que prohíba estilos en línea.
        ("page_style", "page_style(p) { const css = readStr(mem(), p); if (!doc?.adoptedStyleSheets) return; const s = new CSSStyleSheet(); s.replaceSync(css); doc.adoptedStyleSheets = [...doc.adoptedStyleSheets, s]; }"),
        ("fmt_plural", "fmt_plural(n, l) { try { return writeStr(getInstance(), fmt(\"PluralRules\", readStr(mem(), l), {}).select(n)); } catch { return writeStr(getInstance(), \"other\"); } }"),
        ("fmt_relative", "fmt_relative(n, u, l) { const m = mem(); try { return writeStr(getInstance(), fmt(\"RelativeTimeFormat\", readStr(m, l), { numeric: \"auto\" }).format(Math.round(n), readStr(m, u))); } catch { return writeStr(getInstance(), \"\"); } }"),
        ("fmt_decimal", "fmt_decimal(s, d, l) { try { return writeStr(getInstance(), fmt(\"NumberFormat\", readStr(mem(), l), { minimumFractionDigits: d, maximumFractionDigits: d }).format(readStr(mem(), s))); } catch { return writeStr(getInstance(), \"\"); } }"),
        ("fmt_number", "fmt_number(x, d, l) { try { return writeStr(getInstance(), fmt(\"NumberFormat\", readStr(mem(), l), { minimumFractionDigits: d, maximumFractionDigits: d }).format(x)); } catch { return writeStr(getInstance(), \"\"); } }"),
        ("fmt_money", "fmt_money(x, c, l) { try { const f = fmt(\"NumberFormat\", readStr(mem(), l), { style: \"currency\", currency: readStr(mem(), c) }); return writeStr(getInstance(), f.format(x / 10 ** f.resolvedOptions().maximumFractionDigits)); } catch { return writeStr(getInstance(), \"\"); } }"),
        // La parte entera y los céntimos por separado: juntos no caben en un número de JavaScript,
        // y dar el texto a `format` solo es exacto en navegadores recientes.
        ("fmt_money_big", "fmt_money_big(n, c, l) { const m = mem(), loc = readStr(m, l); try { const f = fmt(\"NumberFormat\", loc, { style: \"currency\", currency: readStr(m, c) }), d = f.resolvedOptions().maximumFractionDigits, v = BigInt(readStr(m, n)), u = BigInt(10 ** d), q = v / u, r = Number(v % u), whole = (v < 0n && q === 0n) ? -0 : q; return writeStr(getInstance(), f.formatToParts(whole).map((p) => p.type === \"fraction\" ? fmt(\"NumberFormat\", loc, { minimumIntegerDigits: d, useGrouping: false }).format(Math.abs(r)) : p.value).join(\"\")); } catch { return writeStr(getInstance(), \"\"); } }"),
        // Un día de más en cada extremo: la zona puede cambiarlo de año.
        ("fmt_day", "fmt_day(ms, z) { const o = { timeZone: readStr(mem(), z) || undefined, year: \"numeric\", month: \"2-digit\", day: \"2-digit\" }; if (!(ms > -62135510400000 && ms < 253402214400000)) return writeStr(getInstance(), \"\"); const p = {}; try { for (const { type, value } of fmt(\"DateTimeFormat\", \"en-US\", o).formatToParts(ms)) p[type] = value; } catch { return writeStr(getInstance(), \"\"); } return writeStr(getInstance(), `${p.year.padStart(4, \"0\")}-${p.month}-${p.day}`); }"),
        ("fmt_date", "fmt_date(ms, d, t, l, z) { if (!Number.isFinite(ms) || Math.abs(ms) > 8.64e15) return writeStr(getInstance(), \"\"); const m = mem(), o = { dateStyle: readStr(m, d), timeStyle: readStr(m, t) || undefined, timeZone: readStr(m, z) || undefined }; try { return writeStr(getInstance(), fmt(\"DateTimeFormat\", readStr(m, l), o).format(ms)); } catch { return writeStr(getInstance(), \"\"); } }"),
        ("page_reveal", "page_reveal(id) { doc?.getElementById(readStr(mem(), id))?.scrollIntoView?.({ block: \"nearest\" }); }"),
        ("page_part_repeated", "page_part_repeated(n, k) { con?.error(`rt+: hay más de un componente '${readStr(mem(), n)}' con la clave '${readStr(mem(), k)}' en el mismo sitio`); }"),
        ("page_title", "page_title(t) { if (doc) doc.title = readStr(mem(), t); }"),
        ("page_meta", "page_meta(n, c) { const h = doc?.head; if (!h) return; const m = mem(), name = readStr(m, n), val = readStr(m, c), attr = /^(og|article):/i.test(name) ? \"property\" : \"name\"; let el = null; try { el = h.querySelector?.(`meta[${attr}=\"${name.replace(/[\"\\\\\\n\\r]/g, \"\\\\$&\")}\"]`); } catch {} if (!val) { el?.remove?.(); return; } if (!el) { el = doc.createElement(\"meta\"); el.setAttribute(attr, name); h.appendChild(el); } el.setAttribute(\"content\", val); }"),
        ("page_canonical", "page_canonical(u) { const h = doc?.head; if (!h) return; const url = readStr(mem(), u); let el = h.querySelector?.(\"link[rel=\\\"canonical\\\"]\"); if (!url) { el?.remove?.(); return; } if (!el) { el = doc.createElement(\"link\"); el.setAttribute(\"rel\", \"canonical\"); h.appendChild(el); } el.setAttribute(\"href\", url); }"),
        ("page_json_ld", "page_json_ld(j) { const h = doc?.head; if (!h) return; const raw = readStr(mem(), j); let el = doc?.getElementById?.(\"rt-json-ld\"); if (!raw) { el?.remove?.(); return; } if (!el) { el = doc.createElement(\"script\"); el.setAttribute(\"id\", \"rt-json-ld\"); el.setAttribute(\"type\", \"application/ld+json\"); h.appendChild(el); } el.textContent = raw; }"),
        ("page_warn", "page_warn(on) { const w = env.window ?? globalThis.window; if (w) w.onbeforeunload = on ? (ev) => { ev.preventDefault(); return \"\"; } : null; }"),
        ("dom_focus", "dom_focus(id) { const k = readStr(mem(), id); (env.queueMicrotask ?? queueMicrotask)(() => doc?.getElementById(k)?.focus()); }"),
        ("router_replace", "router_replace(p) { const path = readStr(mem(), p); (env.history ?? globalThis.history)?.replaceState?.({}, \"\", path); }"),
        // `String` da las cifras justas para que `Number` devuelva el mismo decimal.
        ("text_float", "text_float(x) { return writeStr(getInstance(), String(x)); }"),
        ("text_to_float", "text_to_float(s) { return Number(readStr(mem(), s)); }"),
        ("text_url_encode", "text_url_encode(s) { return writeStr(getInstance(), encodeURIComponent(readStr(mem(), s))); }"),
        ("text_url_decode", "text_url_decode(s) { let t = readStr(mem(), s); try { t = decodeURIComponent(t); } catch {} return writeStr(getInstance(), t); }"),
        ("text_query_decode", "text_query_decode(s) { let t = readStr(mem(), s).replace(/\\+/g, \" \"); try { t = decodeURIComponent(t); } catch {} return writeStr(getInstance(), t); }"),
    ] {
        if used.contains(field) {
            out.push_str(&format!("    {js},\n"));
        }
    }
    let mut test_only: Vec<&String> = used.iter().filter(|f| f.starts_with("test_")).collect();
    test_only.sort();
    for field in test_only {
        out.push_str(&format!("    {field}() {{ throw new Error(\"std/test solo funciona en rtplus test\"); }},\n"));
    }
    for (field, method) in [("text_lower", "toLowerCase"), ("text_upper", "toUpperCase")] {
        if used.contains(field) {
            out.push_str(&format!("    {field}(s) {{ return writeStr(getInstance(), readStr(mem(), s).{method}()); }},\n"));
        }
    }
    if used.contains("storage_get") {
        out.push_str("    storage_get(k) { let v; try { v = (env.localStorage ?? globalThis.localStorage)?.getItem(readStr(mem(), k)); } catch (e) { con?.warn?.(`storage_get: ${e.message}`); } return writeStr(getInstance(), v ?? \"\"); },\n");
    }
    if used.contains("storage_set") {
        out.push_str("    storage_set(k, v) { try { (env.localStorage ?? globalThis.localStorage)?.setItem(readStr(mem(), k), readStr(mem(), v)); } catch (e) { con?.warn?.(`storage_set: ${e.message}`); } },\n");
    }
    if used.contains("timer_timeout") {
        out.push_str(&hold(
            "    timer_timeout(ms, cb) { {{H:cb}}setTimeout(() => { {{F}}getInstance()?.exports?.__rt_invoke_void(cb); }, ms); },\n",
        ));
    }
    if used.contains("raf_request") {
        out.push_str(&hold(
            "    raf_request(cb) { {{H:cb}}requestAnimationFrame(() => { {{F}}getInstance()?.exports?.__rt_invoke_void(cb); }); },\n",
        ));
    }
    if used.contains("console_log") {
        out.push_str("    console_log(p) { con?.log(readStr(mem(), p)); },\n");
    }
    if used.contains("console_log_i32") {
        out.push_str("    console_log_i32(v) { con?.log(v); },\n");
    }
    if used.contains("console_log_f64") {
        out.push_str("    console_log_f64(v) { con?.log(v); },\n");
    }
    if used.contains("perf_now") {
        out.push_str("    perf_now() { return (env.performance ?? globalThis.performance)?.now() ?? Date.now(); },\n");
    }
    if used.contains("math_sin") {
        out.push_str("    math_sin(x) { return Math.sin(x); },\n");
    }
    if used.contains("math_cos") {
        out.push_str("    math_cos(x) { return Math.cos(x); },\n");
    }
    if used.contains("math_tan") {
        out.push_str("    math_tan(x) { return Math.tan(x); },\n");
    }
    if used.contains("math_atan2") {
        out.push_str("    math_atan2(y, x) { return Math.atan2(y, x); },\n");
    }
    if used.contains("math_pow") {
        out.push_str("    math_pow(a, b) { return Math.pow(a, b); },\n");
    }
    if used.contains("math_log") {
        out.push_str("    math_log(x) { return Math.log(x); },\n");
    }
    if used.contains("math_exp") {
        out.push_str("    math_exp(x) { return Math.exp(x); },\n");
    }
    if used.contains("math_random") {
        out.push_str("    math_random() { return Math.random(); },\n");
    }
    if used.contains("time_now_ms") {
        out.push_str("    time_now_ms() { return (env.Date ?? globalThis.Date).now(); },\n");
    }
    if used.contains("time_format_iso") {
        out.push_str("    time_format_iso(ms) { const D = env.Date ?? globalThis.Date; return writeStr(getInstance(), new D(ms).toISOString()); },\n");
    }
    if used.contains("time_set_timeout") {
        out.push_str(&hold(
            "    time_set_timeout(ms, cb) { {{H:cb}}const st = env.setTimeout ?? globalThis.setTimeout; const id = nextTimerId++; const raw = st(() => { timers.delete(id); {{F}}getInstance()?.exports?.__rt_invoke_void(cb); }, ms); timers.set(id, { kind: 0, raw{{K}} }); return id; },\n",
        ));
    }
    if used.contains("time_set_interval") {
        out.push_str(&hold(
            "    time_set_interval(ms, cb) { {{H:cb}}const si = env.setInterval ?? globalThis.setInterval; const id = nextTimerId++; const raw = si(() => { getInstance()?.exports?.__rt_invoke_void(cb); }, ms); timers.set(id, { kind: 1, raw{{K}} }); return id; },\n",
        ));
    }
    if used.contains("time_clear_timer") {
        out.push_str(&hold(
            "    time_clear_timer(id) { const t = timers.get(id); if (!t) return; timers.delete(id); {{T}}if (t.kind === 0) (env.clearTimeout ?? globalThis.clearTimeout)(t.raw); else (env.clearInterval ?? globalThis.clearInterval)(t.raw); },\n",
        ));
    }
    if used.contains("ws_connect") {
        out.push_str(&hold(
            "    ws_connect(urlPtr, onOpen, onMsg, onClose) { const WS = env.WebSocket ?? globalThis.WebSocket; if (!WS) return 0; let ws; try { ws = new WS(readStr(mem(), urlPtr)); } catch { return 0; } const h = reg(ws); {{H:onOpen, onMsg, onClose}}ws.onopen = () => getInstance()?.exports?.__rt_invoke_void(onOpen); ws.onmessage = (ev) => { const i = getInstance(); i?.exports?.__rt_invoke_str(onMsg, writeStr(i, String(ev?.data ?? \"\"))); }; ws.onclose = (ev) => { handles[h] = null; {{F}}getInstance()?.exports?.__rt_invoke_i32(onClose, ev?.code ?? 1000); }; return h; },\n",
        ));
    }
    if used.contains("ws_send") {
        out.push_str("    ws_send(h, msgPtr) { const ws = handles[h]; if (!ws || ws.readyState !== 1) return 0; try { ws.send(readStr(mem(), msgPtr)); return 1; } catch { return 0; } },\n");
    }
    if used.contains("ws_close") {
        out.push_str("    ws_close(h) { handles[h]?.close?.(); },\n");
    }
    if used.contains("ws_ready_state") {
        out.push_str("    ws_ready_state(h) { return handles[h]?.readyState ?? 3; },\n");
    }
    if used.contains("__rt_trap") {
        if coded {
            let spot = if places && out_of_memory { "placeOf(whereNow())" } else { "\"\"" };
            out.push_str(&CODE_BRIDGE.replace("@SPOT@", spot).replace("@MAX@", &options.max_memory.to_string()));
        } else {
            let reasons: Vec<String> = REASONS.iter().map(|(code, text)| format!("\"{}\": {:?}", code, text)).collect();
            let mut src = TRAP_BRIDGE.replace("@MAX@", &options.max_memory.to_string()).replace("@REASONS@", &reasons.join(", "));
            for (mark, code) in [
                ("@WHERE@", "const spot = memory ? whereNow() : null;\n      if (spot) { why += \". Ahí se agotó, pero lo que la ocupa puede estar en otra parte\"; line = spot.line; at = spot.file << 16; }\n      "),
                ("@COL@", "${at & 65535 ? `:${at & 65535}` : \"\"}"),
            ] {
                let plain = if mark == "@COL@" { ":${at & 65535}" } else { "" };
                src = src.replace(mark, if places && out_of_memory { code } else { plain });
            }
            out.push_str(&src);
        }
    }
    out.push_str("  };\n");

    if !options.release {
        out.push_str("  if (env.debug) {\n    for (const k of Object.keys(rt)) {\n      const orig = rt[k];\n      rt[k] = (...a) => { con?.log(`[rt+ ${k}]`, ...a); return orig(...a); };\n    }\n  }\n");
    }
    let js_funcs: Vec<String> = module
        .imports
        .iter()
        .filter(|i| module.js_modules.contains(&i.module))
        .map(|i| {
            let args: Vec<&str> = i.params.iter().map(|p| js_kind(p).unwrap_or("i")).collect();
            format!("[{:?}, {:?}, {:?}, {:?}]", i.module, i.field, args, js_kind(&i.ret).unwrap_or("v"))
        })
        .collect();
    let js = if js_funcs.is_empty() { "" } else { ", ...js" };
    if !js_funcs.is_empty() {
        out.push_str(
            &JS_BRIDGE
                .replace("@KEEP@", if gc { "const kept = new FinalizationRegistry((k) => held.delete(k));\n  " } else { "" })
                .replace("@HOLD@", if gc { "kept.register(f, hold(v));\n    " } else { "" })
                .replace("@FUNCS@", &js_funcs.join(", ")),
        );
    }
    let mut pinned_exports: Vec<String> = Vec::new();
    if gc {
        // Lo que una función propia de JavaScript recibe puede guardarlo para siempre.
        let pinned: Vec<String> = module
            .imports
            .iter()
            .filter(|i| i.module != "rt")
            .filter_map(|i| {
                let args: Vec<usize> = (0..i.params.len()).filter(|&k| i.params[k].is_heap()).collect();
                (!args.is_empty()).then(|| format!("[{:?}, {:?}, {:?}]", i.module, i.field, args))
            })
            .collect();
        if !pinned.is_empty() {
            out.push_str(&format!(
                "  const extra = {{ ...env.extraImports }};\n  for (const [m, f, at] of [{}]) {{\n    const fn = extra[m]?.[f];\n    if (typeof fn === \"function\") extra[m] = {{ ...extra[m], [f]: (...a) => {{ for (const i of at) gc?.pins.add(a[i]); return fn(...a); }} }};\n  }}\n  return {{ rt{js}, ...extra }};\n}}\n",
                pinned.join(", ")
            ));
        } else {
            out.push_str(&format!("  return {{ rt{js}, ...(env.extraImports ?? {{}}) }};\n}}\n"));
        }
        let imports = module.imports.len() as u32;
        pinned_exports = module
            .exports
            .iter()
            .filter(|e| match e.kind {
                ExportKind::Func(idx) => idx
                    .checked_sub(imports)
                    .and_then(|i| module.funcs.get(i as usize))
                    .is_some_and(|f| f.ret.is_heap()),
                ExportKind::Global(_) => false,
            })
            .map(|e| format!("{:?}", e.alias))
            .collect();
    } else {
        out.push_str(&format!("  return {{ rt{js}, ...(env.extraImports ?? {{}}) }};\n}}\n"));
    }

    out.push_str(DOWNLOAD);
    let loader = if options.release {
        r#"export async function loadRtModule(src, options = {}) {
  let instance = null@SAFE@;
  @GC@const imports = createRtImports(() => @LIVE@, options@GCARG@);
  const res = (src instanceof Uint8Array || src instanceof ArrayBuffer)
    ? await WebAssembly.instantiate(src, imports)
    : await download(src, imports);
  instance = res.instance;
  @GUARD@@PIN@@TASKS@return { instance, exports@EXP@, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p)@WS@ };
}
"#
    } else {
        r#"export async function loadRtModule(src, options = {}) {
  let instance = null@SAFE@;
  @GC@const imports = createRtImports(() => @LIVE@, options@GCARG@);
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
  @GUARD@@PIN@@TASKS@return { instance, exports@EXP@, memory: instance.exports.memory, readStr: (p) => readStr(instance.exports.memory, p)@WS@ };
}
"#
    };
    let exports = if pinned_exports.is_empty() {
        if deep { ": safe.exports" } else { ": instance.exports" }
    } else {
        ""
    };
    let live = if deep { "safe" } else { "instance" };
    let pin = if pinned_exports.is_empty() {
        String::new()
    } else {
        // Un texto o una lista que devuelve el programa vale mientras dure la página.
        format!(
            "const exports = {{ ...{live}.exports }};\n  for (const f of [{}]) exports[f] = (...a) => pin({live}.exports[f](...a));\n  ",
            pinned_exports.join(", ")
        )
    };
    // Limpia al acabar la llamada de fuera: dentro de otra, la de fuera puede tener datos a medias que
    // solo están en la pila. Por eso `live`, lo que usa el puente, también cuenta sus llamadas.
    // `m.instance` da las funciones sin contar, así que desde que se pide no se limpia más.
    let track = if gc_calls {
        format!(
            "let depth = 0;\n  const freeing = (f) => (...a) => {{ depth++; try {{ return f(...a); }} finally {{ if (!--depth) gc.collect?.(); }} }};\n  \
             const raw = {live}.exports, keep = new Set([{}]);\n  \
             live = {{ exports: Object.fromEntries(Object.entries(raw).map(([k, f]) => [k, typeof f !== \"function\" || k.startsWith(\"__rt_\") ? f : freeing(keep.has(k) ? (...a) => pin(f(...a)) : f)])) }};\n  \
             const exports = {{ ...live.exports }};\n  if (raw.__rt_alloc_str) exports.__rt_alloc_str = (n) => pin(raw.__rt_alloc_str(n));\n  ",
            pinned_exports.join(", ")
        )
    } else {
        String::new()
    };
    let (live, pin, exports) = if gc_calls {
        ("live", track, "")
    } else if gc {
        let wrap = format!("live = {{ exports: gc.wrap({live}.exports) }};\n  {pin}");
        ("live", wrap, if pinned_exports.is_empty() { ": live.exports" } else { "" })
    } else {
        (live, pin, exports)
    };
    let loader = if gc_calls {
        loader.replace("return { instance, exports", "return { get instance() { gc.collect = null; return instance; }, exports")
    } else {
        loader.to_string()
    };
    out.push_str(
        &loader
            .replace(
                "@GC@",
                match (gc, gc_calls || uses_write_str || !pinned_exports.is_empty()) {
                    (true, true) => "const gc = { pins: new Set() }, pin = (p) => { gc.pins.add(p); return p; };\n  ",
                    (true, false) => "const gc = { pins: new Set() };\n  ",
                    _ => "",
                },
            )
            .replace("@SAFE@", match (deep, gc || gc_calls) {
                (true, true) => ", safe = null, live = null",
                (true, false) => ", safe = null",
                (false, true) => ", live = null",
                _ => "",
            })
            .replace("@GUARD@", if deep { "safe = { exports: guard(instance.exports, options.console ?? globalThis.console) };\n  " } else { "" })
            .replace("@TASKS@", if uses_tasks { "taskModules.set(@LIVE@, res.module);\n  " } else { "" })
            .replace("@GCARG@", if gc { ", gc" } else { "" })
            .replace("@PIN@", &pin)
            .replace("@EXP@", exports)
            .replace(
                "@WS@",
                match (uses_write_str, gc) {
                    (true, true) => ", writeStr: (s) => pin(writeStr(@LIVE@, s))",
                    (true, false) => ", writeStr: (s) => writeStr(@LIVE@, s)",
                    _ => "",
                },
            )
            .replace("@LIVE@", live),
    );
    if uses_tasks {
        out.push_str(TASK_WORKER);
    }

    out
}

/// Función con la que arranca la aplicación: `init` o, si no la hay, `main`. Debe estar
/// exportada y no recibir parámetros.
pub fn start_function(module: &TypedModule) -> Option<&'static str> {
    let imports = module.imports.len() as u32;
    ["init", "main"].into_iter().find(|name| {
        module.exports.iter().any(|e| match e.kind {
            ExportKind::Func(idx) => {
                e.alias == *name
                    && idx
                        .checked_sub(imports)
                        .and_then(|i| module.funcs.get(i as usize))
                        .is_some_and(|f| f.params.is_empty())
            }
            ExportKind::Global(_) => false,
        })
    })
}

/// Archivo de JavaScript de `[js]` que necesita la página.
pub struct JsFile {
    pub module: String,
    /// Ruta desde la carpeta de salida, con `/`.
    pub path: String,
    /// Huella de su contenido.
    pub version: String,
}

/// Contenido de `<stem>.start.js`, que carga el programa y llama a `start`. Es lo único que
/// necesita la página. Si no se puede arrancar, explica en la consola qué falta.
///
/// Con `version`, la de publicar, pide a la vez todos los archivos, y su dirección cambia con
/// el contenido: el navegador puede guardarlos sin volver a preguntar por ellos.
pub fn start_script(stem: &str, wasm_file: &str, start: Option<&str>, version: Option<&str>, js: Result<&[JsFile], &str>) -> String {
    const HEAD: &str = "// Generado por rtplus (RFJ Software): no lo edites.\n";
    let fail = |why: &str| format!("{HEAD}throw new Error({:?});\n", format!("rt+: {why}"));
    let Some(start) = start else {
        return fail(crate::i18n::tr("falta una función 'export fn init()' sin parámetros para arrancar la aplicación", "there is no function 'export fn init()' without parameters to start the application"));
    };
    let js = match js {
        Ok(js) => js,
        Err(why) => return fail(why),
    };
    let (stem, wasm_file) = (url_encode(stem), url_encode(wasm_file));
    let tag = |v: &str| if version.is_some() { format!("?v={v}") } else { String::new() };
    let (mjs, wasm) = match version {
        Some(v) => (format!("./{stem}.mjs?v={v}"), format!("./{wasm_file}?v={v}")),
        None => (format!("./{stem}.mjs"), format!("./{wasm_file}")),
    };
    let wasm = format!("new URL(\"{wasm}\", import.meta.url)");
    let names: String = (0..js.len()).map(|i| format!(", js{i}")).collect();
    let files: String = js
        .iter()
        .map(|f| {
            let path: Vec<String> = f.path.split('/').map(url_encode).collect();
            format!(", import(\"{}{}\")", path.join("/"), tag(&f.version))
        })
        .collect();
    let options = match js {
        [] => String::new(),
        _ => format!(", {{ js: {{ {} }} }}", js.iter().enumerate().map(|(i, f)| format!("{:?}: js{i}", f.module)).collect::<Vec<_>>().join(", ")),
    };
    let load = match (js.is_empty(), version.is_some()) {
        (true, false) => format!("import {{ loadRtModule }} from \"{mjs}\";\n"),
        (true, true) => format!("const {{ loadRtModule }} = await import(\"{mjs}\");\n"),
        (false, _) => format!("const [{{ loadRtModule }}{names}] = await Promise.all([import(\"{mjs}\"){files}]);\n"),
    };
    if version.is_some() {
        return format!(
            "{HEAD}const wasm = fetch({wasm});\nwasm.catch(() => {{}}); // El fallo lo dice loadRtModule.\n{load}const {{ exports }} = await loadRtModule(wasm{options});\nexports.{start}();\n"
        );
    }
    format!("{HEAD}{load}const {{ exports }} = await loadRtModule({wasm}{options});\nexports.{start}();\n")
}

/// Nombre de archivo escrito como parte de una URL.
fn url_encode(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{:02X}", b),
        })
        .collect()
}
