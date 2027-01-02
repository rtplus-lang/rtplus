use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use rtplus::project::{TestOptions, TestSummary};
use rtplus::{CompileOptions, Features, Target, WasmFlags};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("rtplus_e2e_{}_{}", tag, nanos));
    fs::create_dir_all(&dir).unwrap();
    // La carpeta temporal es un enlace en macOS, y en Windows puede llevar un nombre abreviado.
    rtplus::paths::canonical(&dir).unwrap()
}

/// Rutas con `/`, como se comparan en las pruebas, también en Windows.
fn slashes(text: &str) -> String {
    if cfg!(windows) { text.replace('\\', "/") } else { text.to_string() }
}

/// En Windows, `import` no acepta `C:\...`: hace falta una dirección `file://`.
fn importable(script: &str) -> String {
    if !cfg!(windows) {
        return script.to_string();
    }
    let mut out = script.to_string();
    for start in ["from \"", "import(\""] {
        let mut parts = out.split(start);
        let mut next = parts.next().unwrap_or("").to_string();
        for part in parts {
            next.push_str(start);
            match part.split_once('"') {
                Some((path, rest)) if path.get(1..3) == Some(":\\") => {
                    next.push_str(&format!("file:///{}\"{}", path.replace("\\\\", "/"), rest));
                }
                _ => next.push_str(part),
            }
        }
        out = next;
    }
    out
}

fn run_node(script: &str) -> String {
    let output = Command::new("node")
        .arg("--input-type=module")
        .arg("-e")
        .arg(importable(script))
        .output()
        .expect("node debe estar disponible en PATH");

    if !output.status.success() {
        panic!(
            "Node.js falló (status {:?}):\nSTDOUT:\n{}\nSTDERR:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// JavaScript que envuelve `exports` como `e` y, en la versión para publicar, cambia cada código
/// de error por lo que dice de él `rtplus error`. `say` hace lo mismo con un texto.
fn decoded_exports(dir: &Path, out: &rtplus::CompileOutput) -> String {
    if let Some(codes) = &out.error_codes {
        fs::write(dir.join(codes.file_name("app")), &codes.text).unwrap();
    }
    format!(
        r#"
import {{ execFileSync }} from "node:child_process";
const say = (m) => m.replace(/: (?:[^:,]+, )?código (\S+)$/, (_, c) => " en " + execFileSync({bin:?}, ["error", c, "--dir", {dir:?}], {{ encoding: "utf8" }}).trim());
const decoded = (exports) => Object.fromEntries(Object.entries(exports).map(([k, f]) => [k, typeof f !== "function" ? f : (...a) => {{
  try {{ return f(...a); }} catch (err) {{ const m = say(err.message); err.stack = err.stack.replace(err.message, m); err.message = m; throw err; }}
}}]));
"#,
        bin = env!("CARGO_BIN_EXE_rtplus"),
    )
}

#[test]
fn e2e_math_example_validates_and_runs_in_v8() {
    let src = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/math/math.rt"))
        .expect("leer math.rt");
    let compiled = rtplus::compile_source_with_options(
        "math.rt",
        &src,
        &CompileOptions { target: Target::Wasm, ..CompileOptions::default() },
    )
    .expect("compilación exitosa");
    assert!(compiled.wat_text.contains("(func $fib"));

    let dir = temp_dir("math");
    let wasm_path = dir.join("math.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";

const bytes = fs.readFileSync({wasm:?});
assert.equal(WebAssembly.validate(bytes), true, "WASM debe validar en V8");

const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
const e = instance.exports;

assert.equal(e.fib(0), 0);
assert.equal(e.fib(1), 1);
assert.equal(e.fib(10), 55);
assert.equal(e.factorial(0), 1);
assert.equal(e.factorial(6), 720);
assert.equal(e.gcd(48, 18), 6);
assert.ok(Math.abs(e.newton_sqrt(2.0) - Math.SQRT2) < 1e-9);
assert.equal(e.pipe_demo(3), 22);
assert.equal(e.bitwise_mix(0x12, 0x05), (0x12 << 4) | (0x05 ^ 0x0F));
assert.equal(e.sum_i64(3_000_000_000n, 4_000_000_000n), 7_000_000_000n);
assert.equal(e.greeting_len(), 8);
console.log("MATH_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );

    let out = run_node(&script);
    assert_eq!(out, "MATH_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_control_flow_short_circuit_shadowing_and_memory() {
    let src = r#"
module test_cf

mut side_effects: int = 0

fn bump() -> bool {
    side_effects = side_effects + 1
    true
}

export fn test_short_circuit() -> int {
    side_effects = 0
    let a = false and bump()
    let b = true or bump()
    let c = true and bump()
    if a or not b or not c {
        return -1
    }
    side_effects
}

export fn nested_break() -> int {
    let mut i = 0
    let mut sum = 0
    while i < 100 {
        i = i + 1
        if i == 6 {
            break
        }
        sum = sum + i
    }
    sum
}

export fn shadow_test() -> int {
    let x = 10
    let y = {
        let x = 25
        x + 5
    }
    x + y
}

export fn mem_and_str() -> int {
    mem_store_i32(64, 123456)
    let v = mem_load_i32(64)
    let s = "Hola"
    v + str_len(s) + str_byte(s, 0)
}
"#;
    let options = CompileOptions { allow_memory: true, ..CompileOptions::default() };
    let compiled = rtplus::compile_source_with_options("test_cf.rt", src, &options).expect("compilación exitosa");
    let dir = temp_dir("cf");
    let wasm_path = dir.join("test_cf.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";

const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{ rt: {{ __rt_trap() {{ throw new Error("trap"); }} }} }});
const e = instance.exports;

assert.equal(e.test_short_circuit(), 1);
assert.equal(e.nested_break(), 15);
assert.equal(e.shadow_test(), 40);
assert.equal(e.mem_and_str(), 123456 + 4 + 72);
console.log("CF_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );

    let out = run_node(&script);
    assert_eq!(out, "CF_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_counter_web_bridge_with_mock_dom() {
    let src = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v0/counter.rt"
    ))
    .expect("leer counter.rt");
    let compiled = rtplus::compile_source("counter.rt", &src).expect("compilación exitosa");

    let dir = temp_dir("counter");
    let wasm_path = dir.join("counter.wasm");
    let mjs_path = dir.join("counter.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const makeEl = () => ({{
  textContent: "",
  innerHTML: "",
  listeners: {{}},
  addEventListener(ev, fn) {{ this.listeners[ev] = fn; }},
}});

const elements = {{
  "title": makeEl(),
  "counter-value": makeEl(),
  "fib-value": makeEl(),
  "btn-inc": makeEl(),
  "btn-reset": makeEl(),
}};

const mockDoc = {{
  getElementById(id) {{ return elements[id] ?? null; }},
}};

const mod = await loadRtModule({wasm:?}, {{ document: mockDoc }});
mod.exports.init();

assert.equal(elements["title"].textContent, "rt+ — WebAssembly nativo para la web");
assert.equal(elements["counter-value"].textContent, "0");
assert.equal(elements["fib-value"].textContent, "0");

for (let i = 0; i < 6; i++) {{
  elements["btn-inc"].listeners["click"]();
}}
assert.equal(elements["counter-value"].textContent, "6");
assert.equal(elements["fib-value"].textContent, "8");

elements["btn-reset"].listeners["click"]();
assert.equal(elements["counter-value"].textContent, "0");
assert.equal(elements["fib-value"].textContent, "0");
console.log("COUNTER_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );

    let out = run_node(&script);
    assert_eq!(out, "COUNTER_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn negative_diagnostics_report_file_line_and_reason() {
    let err1 = rtplus::compile_source("bad.rt", "fn f() -> int { let x = 1\n x = 2\n x }")
        .err()
        .expect("debe fallar");
    assert!(err1.contains("bad.rt:2:"));
    assert!(err1.contains("inmutable"));

    let err2 = rtplus::compile_source("bad2.rt", "fn f() { break }")
        .err()
        .expect("debe fallar");
    assert!(err2.contains("bad2.rt:1:"));
    assert!(err2.contains("break"));

    let err3 = rtplus::compile_source("bad3.rt", "fn f(a: int) -> int { a + 1.5 }")
        .err()
        .expect("debe fallar");
    assert!(err3.contains("bad3.rt:1:"));
}

#[test]
fn e2e_v02_structs_enums_match_lists_strings_and_closures() {
    let src = r#"
module v02_all

struct Point {
    x: int,
    y: int,
}

enum Msg {
    Inc(int),
    Reset,
}

fn apply(f: fn(int) -> int, v: int) -> int {
    f(v)
}

export fn test_struct_spread() -> int {
    let p1 = Point { x: 10, y: 20 }
    let p2 = Point { ..p1, x: p1.x + 5 }
    p2.x + p2.y
}

export fn test_enum_option_match(flag: bool) -> int {
    let m = if flag { Msg::Inc(7) } else { Msg::Reset }
    let base = match m {
        Msg::Inc(v) => v * 2,
        Msg::Reset => 100,
    }
    let opt: Option<int> = if flag { Some(base) } else { None }
    match opt {
        Some(n) => n + 1,
        None => -1,
    }
}

export fn test_str_dynamic_and_match() -> int {
    let mark = arena_mark()
    let s = "num=" + int_to_str(42)
    let ok = s == "num=42"
    let score = match s {
        "otro" => 0,
        "num=42" => str_len(s),
        _ => -1,
    }
    arena_reset(mark)
    if ok { score } else { 0 }
}

export fn test_list_growth() -> int {
    let xs = [1, 2]
    push(xs, 3)
    push(xs, 4)
    push(xs, 5)
    push(xs, 6)
    set_at(xs, 0, 10)
    len(xs) * 100 + xs[0] + xs[5]
}

export fn test_closures(factor: int) -> int {
    let add_factor = |x: int| -> int x + factor
    apply(add_factor, 12)
}
"#;

    let compiled = rtplus::compile_source("v02_all.rt", src).expect("compilación v0.2");
    let dir = temp_dir("v02_all");
    let wasm_path = dir.join("v02_all.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";

const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{ rt: {{ __rt_trap() {{ throw new Error("trap"); }} }} }});
const e = instance.exports;

assert.equal(e.test_struct_spread(), 35);
assert.equal(e.test_enum_option_match(true), 15);
assert.equal(e.test_enum_option_match(false), -1);
assert.equal(e.test_str_dynamic_and_match(), 6);
assert.equal(e.test_list_growth(), 616);
assert.equal(e.test_closures(30), 42);
console.log("V02_ALL_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );

    assert_eq!(run_node(&script), "V02_ALL_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_tasks_multifile_command_buffer_and_closure_click() {
    let tasks_path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v0/tasks/tasks.rt"
    ));
    let opts = CompileOptions {
        source_map: true,
        ..CompileOptions::default()
    };
    let compiled = rtplus::compile_file_with_options(tasks_path, &opts).expect("compilar tasks.rt");
    assert!(compiled.source_map.as_ref().unwrap().contains("\"version\": 3"));

    let dir = temp_dir("tasks");
    let wasm_path = dir.join("tasks.wasm");
    let mjs_path = dir.join("tasks.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const makeEl = (tag) => ({{
  tag,
  textContent: "",
  className: "",
  children: [],
  listeners: {{}},
  appendChild(c) {{ this.children.push(c); }},
  addEventListener(ev, fn) {{ this.listeners[ev] = fn; }},
}});

const bySel = {{
  "#task-list": makeEl("ul"),
  "#status": makeEl("span"),
  "#btn-add": makeEl("button"),
}};

const mockDoc = {{
  querySelector(s) {{ return bySel[s] ?? null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};

const mod = await loadRtModule({wasm:?}, {{ document: mockDoc }});
mod.exports.init();

assert.equal(bySel["#status"].textContent, "Todas: 2");
assert.equal(bySel["#task-list"].children.length, 2);
assert.equal(bySel["#task-list"].children[0].textContent, "[x] #1 Compilar rt+ a WASM");

bySel["#btn-add"].listeners["click"]();
assert.equal(bySel["#status"].textContent, "Todas: 3");
assert.equal(bySel["#task-list"].children.length, 3);
assert.equal(bySel["#task-list"].children[2].textContent, "[ ] #3 Tarea WebAssembly #3");
console.log("TASKS_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );

    assert_eq!(run_node(&script), "TASKS_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_debug_name_section_dce_treeshake_and_trap() {
    let src = r#"
module opt_test

fn dead_helper(x: int) -> int {
    x * 999
}

export fn check_positive(n: int) -> int {
    assert(n > 0, "debe ser positivo")
    n + 1
}
"#;
    let dbg = rtplus::compile_source_with_options(
        "opt_test.rt",
        src,
        &CompileOptions::default(),
    )
    .expect("debug");
    let rel = rtplus::compile_source_with_options(
        "opt_test.rt",
        src,
        &CompileOptions {
            release: true,
            ..CompileOptions::default()
        },
    )
    .expect("release");

    assert_eq!(dbg.stats.opt.funcs_before, 2);
    assert_eq!(dbg.stats.opt.funcs_after, 1); // dead_helper eliminada por DCE
    assert!(dbg.wasm_bytes.windows(4).any(|w| w == b"name"));
    assert!(!rel.wasm_bytes.windows(4).any(|w| w == b"name"));
    assert!(rel.wasm_bytes.len() < dbg.wasm_bytes.len());
    assert!(rel.js_bridge.len() < dbg.js_bridge.len());

    let dir = temp_dir("trap");
    let wasm_path = dir.join("opt_test.wasm");
    let mjs_path = dir.join("opt_test.mjs");
    fs::write(&wasm_path, &dbg.wasm_bytes).unwrap();
    fs::write(&mjs_path, &dbg.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const mod = await loadRtModule({wasm:?}, {{ console: {{ log() {{}}, error() {{}} }} }});
assert.equal(mod.exports.check_positive(5), 6);
assert.throws(() => mod.exports.check_positive(0), /debe ser positivo/);
console.log("TRAP_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "TRAP_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wasm_gc_target_validates_and_runs_in_v8() {
    let src = r#"
module gc_demo

struct Vec2 {
    x: int,
    y: int,
}

export fn sum_vec(a: int, b: int) -> int {
    let v = Vec2 { x: a, y: b }
    let xs = [v.x, v.y, 10]
    v.x + v.y + len(xs)
}
"#;
    let opts = CompileOptions {
        target: Target::WasmGc,
        ..CompileOptions::default()
    };
    let compiled = rtplus::compile_source_with_options("gc_demo.rt", src, &opts)
        .expect("compilar wasm-gc");

    let dir = temp_dir("wasm_gc");
    let wasm_path = dir.join("gc_demo.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";

const bytes = fs.readFileSync({wasm:?});
assert.equal(WebAssembly.validate(bytes), true, "WasmGC debe validar en Node v24");
const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
assert.equal(instance.exports.sum_vec(7, 8), 18);
console.log("WASM_GC_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "WASM_GC_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_fmt_and_lsp_session() {
    let raw = "module demo\nstruct P{x:int,y:int}\nexport fn f(a:int)->int{let p=P{x:a,y:2}\np.x+p.y}\n";
    let fmt1 = rtplus::format_source("demo.rt", raw).expect("fmt1");
    let fmt2 = rtplus::format_source("demo.rt", &fmt1).expect("fmt2");
    assert_eq!(fmt1, fmt2, "fmt debe ser idempotente");

    // Probar sesión LSP real por stdin/stdout contra el binario compilado o subproceso
    let bin = env!("CARGO_BIN_EXE_rtplus");
    let mut child = Command::new(bin)
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn rtplus lsp");

    let req1 = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
    let req2 = r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///a.rt","text":"fn f() { break }"}}}"#;
    let req3 = r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#;
    let req4 = r#"{"jsonrpc":"2.0","method":"exit"}"#;

    let payload = format!(
        "Content-Length: {}\r\n\r\n{}Content-Length: {}\r\n\r\n{}Content-Length: {}\r\n\r\n{}Content-Length: {}\r\n\r\n{}",
        req1.len(),
        req1,
        req2.len(),
        req2,
        req3.len(),
        req3,
        req4.len(),
        req4
    );

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"textDocumentSync\":1"));
    assert!(stdout.contains("publishDiagnostics"));
    assert!(stdout.contains("break"));
}

#[test]
fn e2e_for_in_strings_and_static_none_global() {
    let src = r#"
module str_for_demo

mut maybe_total: Option<int> = None

export fn sum_for(limit: int) -> int {
    let xs = [10, 20, 30, 40]
    let mut sum = 0
    for x in xs {
        if x > limit {
            break
        }
        sum = sum + x
    }
    maybe_total = Some(sum)
    match maybe_total {
        Some(v) => v,
        None => 0,
    }
}

export fn test_str_utils() -> int {
    let raw = "  hola rtplus!  "
    let t = str_trim(raw)
    let sub = str_slice(t, 5, 11)
    let idx = str_index_of(t, "rtplus")
    let has = str_contains(t, "hola")
    let pre = str_starts_with(t, "hola")
    let parsed = match str_to_int("  -123" |> str_trim) {
        Some(n) => n,
        None => 0,
    }
    let bad = match str_to_int("12a") {
        Some(n) => n,
        None => 99,
    }
    if sub == "rtplus" and has and pre {
        idx * 1000 + parsed + bad
    } else {
        -1
    }
}
"#;
    let compiled = rtplus::compile_source("str_for_demo.rt", src).expect("compilación");
    let dir = temp_dir("str_for");
    let wasm_path = dir.join("str_for_demo.wasm");
    let mjs_path = dir.join("str_for_demo.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const mod = await loadRtModule({wasm:?});
const e = mod.exports;
assert.equal(e.sum_for(25), 30);
assert.equal(e.test_str_utils(), 5 * 1000 - 123 + 99);
console.log("STR_FOR_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "STR_FOR_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_std_json_roundtrip_and_errors() {
    let src = r#"
module json_test

import "std/json"

export fn test_json() -> int {
    let doc = Json::Obj([
        JsonEntry { key: "app", val: Json::Str("rt+\n\"web\"") },
        JsonEntry { key: "ver", val: Json::Num(-7) },
        JsonEntry { key: "ok", val: Json::Bool(true) },
        JsonEntry { key: "tags", val: Json::Arr([Json::Str("wasm"), Json::Null]) },
    ])
    let encoded = json_stringify(doc)
    match json_parse(encoded) {
        Ok(parsed) => {
            let ver = match json_get(parsed, "ver") {
                Some(v) => match json_as_int(v) {
                    Some(n) => n,
                    None => 0,
                },
                None => 0,
            }
            let ok = match json_get(parsed, "ok") {
                Some(v) => match json_as_bool(v) {
                    Some(b) => if b { 1 } else { 0 },
                    None => 0,
                },
                None => 0,
            }
            let app_len = match json_get(parsed, "app") {
                Some(v) => match json_as_str(v) {
                    Some(s) => str_len(s),
                    None => 0,
                },
                None => 0,
            }
            ver * 100 + ok * 10 + app_len
        },
        Err(_) => -999,
    }
}

export fn test_bad_json() -> int {
    match json_parse("{\"a\": ") {
        Ok(_) => 0,
        Err(_) => 1,
    }
}
"#;
    let compiled = rtplus::compile_source("json_test.rt", src).expect("compilar json_test");
    let dir = temp_dir("json_test");
    let wasm_path = dir.join("json_test.wasm");
    let mjs_path = dir.join("json_test.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const mod = await loadRtModule({wasm:?});
assert.equal(mod.exports.test_json(), -7 * 100 + 10 + 9); // "rt+\n\"web\"" = 9 bytes
assert.equal(mod.exports.test_bad_json(), 1);
console.log("JSON_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "JSON_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_std_ui_diffing_reuses_dom_nodes() {
    let src = r##"
module ui_diff_test

import "std/ui"

mut root: int = 0
mut mounted: Option<MountedNode> = None
mut step: int = 0

fn render() {
    let items = if step == 0 {
        [
            ui_leaf("li", "item", "Uno"),
            ui_leaf("li", "item", "Dos"),
        ]
    } else {
        [
            ui_leaf("li", "item active", "Uno editado"),
            ui_leaf("li", "item", "Dos"),
            ui_leaf("li", "item", "Tres"),
        ]
    }
    let tree = ui_el("div", "box", [
        ui_leaf("h1", "title", "Hola"),
        ui_el("ul", "list", items),
    ])
    mounted = Some(ui_render(root, mounted, tree))
}

export fn init() {
    root = dom_query("#root")
    render()
}

export fn next_step() {
    step = 1
    render()
}
"##;
    let compiled = rtplus::compile_source("ui_diff_test.rt", src).expect("compilar ui_diff");
    let dir = temp_dir("ui_diff");
    let wasm_path = dir.join("ui_diff_test.wasm");
    let mjs_path = dir.join("ui_diff_test.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

let createdCount = 0;
const makeEl = (tag) => {{
  createdCount += 1;
  return {{
    tag,
    textContent: "",
    attrs: {{}},
    children: [],
    parent: null,
    appendChild(c) {{ c.parent = this; this.children.push(c); }},
    remove() {{ if (this.parent) this.parent.children = this.parent.children.filter(x => x !== this); }},
    setAttribute(k, v) {{ this.attrs[k] = v; }},
  }};
}};

const rootEl = makeEl("div");
createdCount = 0;

const mockDoc = {{
  querySelector(s) {{ return s === "#root" ? rootEl : null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};

const mod = await loadRtModule({wasm:?}, {{ document: mockDoc }});
mod.exports.init();
assert.equal(createdCount, 5); // div, h1, ul, li, li
const firstDiv = rootEl.children[0];
const firstLi = firstDiv.children[1].children[0];
assert.equal(firstLi.textContent, "Uno");

mod.exports.next_step();
// Solo se debe haber creado 1 nodo nuevo (el tercer <li>)!
assert.equal(createdCount, 6);
assert.equal(rootEl.children[0], firstDiv);
assert.equal(firstDiv.children[1].children[0], firstLi);
assert.equal(firstLi.textContent, "Uno editado");
assert.equal(firstLi.attrs["class"], "item active");
assert.equal(firstDiv.children[1].children.length, 3);
assert.equal(firstDiv.children[1].children[2].textContent, "Tres");
console.log("UI_DIFF_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "UI_DIFF_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_studio_standalone_spa_in_v8() {
    let studio_path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v0/studio.rt"
    ));
    let compiled = rtplus::compile_file_with_options(studio_path, &CompileOptions::default())
        .expect("compilar studio.rt");

    let dir = temp_dir("studio");
    let wasm_path = dir.join("studio.wasm");
    let mjs_path = dir.join("studio.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const makeEl = (tag) => ({{
  tag,
  value: "",
  textContent: "",
  attrs: {{}},
  children: [],
  parent: null,
  listeners: {{}},
  appendChild(c) {{ c.parent = this; this.children.push(c); }},
  remove() {{ if (this.parent) this.parent.children = this.parent.children.filter(x => x !== this); }},
  setAttribute(k, v) {{ this.attrs[k] = v; }},
  addEventListener(ev, fn) {{ this.listeners[ev] = fn; }},
}});

const canvasDraws = [];
const mockCtx = {{
  fillStyle: "",
  clearRect(x, y, w, h) {{ canvasDraws.push(["clear", w, h]); }},
  fillRect(x, y, w, h) {{ canvasDraws.push(["rect", this.fillStyle, x, y, w, h]); }},
  fillText(t, x, y) {{ canvasDraws.push(["text", t]); }},
}};

const rootEl = makeEl("div");
const inputEl = makeEl("input");
const canvasEl = {{ getContext() {{ return mockCtx; }} }};

const store = {{}};
const mockStorage = {{
  getItem(k) {{ return store[k] ?? null; }},
  setItem(k, v) {{ store[k] = v; }},
}};
const mockLoc = {{ hash: "#/notes" }};
const winListeners = {{}};
const mockWin = {{
  addEventListener(ev, fn) {{ winListeners[ev] = fn; }},
}};

const mockDoc = {{
  querySelector(s) {{
    if (s === "#app-root") return rootEl;
    if (s === "#note-input") return inputEl;
    if (s === "#chart-canvas") return canvasEl;
    return null;
  }},
  createElement(tag) {{ return makeEl(tag); }},
}};

const mod = await loadRtModule({wasm:?}, {{
  document: mockDoc,
  localStorage: mockStorage,
  location: mockLoc,
  window: mockWin,
}});

mod.exports.init();

// 2 notas iniciales en #/notes
const ul = rootEl.children[0].children[2].children[1];
assert.equal(ul.children.length, 2);

// Simular escribir una nota y pulsar "Agregar nota"
inputEl.value = "  Mi nota en rt+  ";
inputEl.listeners["input"]();
const addBtn = rootEl.children[0].children[2].children[0];
addBtn.listeners["click"]();

assert.equal(inputEl.value, "");
assert.equal(ul.children.length, 3);
assert.equal(ul.children[2].textContent, "Mi nota en rt+");
assert.ok(store["rt_studio_notes"].includes("Mi nota en rt+"));

// Navegar a #/chart vía hashchange y verificar dibujo en Canvas 2D
mockLoc.hash = "#/chart";
winListeners["hashchange"]();
assert.ok(canvasDraws.some(d => d[0] === "rect" && d[1] === "#38bdf8"));
assert.ok(canvasDraws.some(d => d[0] === "text" && d[1] === "Notas: 3"));
console.log("STUDIO_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "STUDIO_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v04_void_drop_lists_floats_and_map() {
    let src = r#"
module v04_data

import "std/json"
import "std/map"

fn helper_ret_int() -> int {
    42
}

export fn void_tail_drop() {
    helper_ret_int()
}

export fn test_lists_and_floats() -> int {
    let xs = [10, 20, 30, 40]
    remove_at(xs, 1) // [10, 30, 40]
    let popped = match pop(xs) {
        Some(v) => v,
        None => -1,
    }
    let s = float_to_str(-12.34)
    let parsed = match str_to_float(s) {
        Some(x) => (x * 100.0) as int,
        None => 0,
    }
    let j = json_stringify(Json::Float(19.25))
    let jf = match json_parse(j) {
        Ok(doc) => match json_as_float(doc) {
            Some(v) => (v * 100.0) as int,
            None => 0,
        },
        Err(_) => 0,
    }
    clear_list(xs)
    void_tail_drop()
    popped * 10000 + len(xs) + parsed + jf
}

export fn test_map() -> int {
    let m = map_new()
    map_set(m, "a", "uno")
    map_set(m, "b", "dos")
    map_set(m, "a", "uno_v2")
    map_remove(m, "b")
    let ok = match map_get(m, "a") {
        Some(v) => v == "uno_v2",
        None => false,
    }
    if ok and not map_has(m, "b") { map_len(m) } else { -1 }
}
"#;
    let compiled = rtplus::compile_source("v04_data.rt", src).expect("compilar v04_data");
    let dir = temp_dir("v04_data");
    let wasm_path = dir.join("v04_data.wasm");
    let mjs_path = dir.join("v04_data.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const mod = await loadRtModule({wasm:?});
assert.equal(mod.exports.test_lists_and_floats(), 40 * 10000 + 0 - 1234 + 1925);
assert.equal(mod.exports.test_map(), 1);
console.log("V04_DATA_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "V04_DATA_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v04_http_post_and_router_history() {
    let src = r#"
module v04_net

import "std/http"
import "std/router"

mut last_resp: str = ""
mut last_path: str = ""

export fn send_order() {
    http_post_auth(
        "/api/orders",
        "tok_123",
        "{\"ok\":true}",
        |resp: str| {
            last_resp = resp
        },
        |code: int| {
            last_resp = "err:" + int_to_str(code)
        },
    )
}

export fn check_router() -> str {
    router_push("/carrito?promo=rt50")
    last_path = router_get_path()
    match router_query_param(last_path, "promo") {
        Some(v) => v,
        None => "",
    }
}

export fn get_last_resp() -> str {
    last_resp
}
"#;
    let compiled = rtplus::compile_source("v04_net.rt", src).expect("compilar v04_net");
    let dir = temp_dir("v04_net");
    let wasm_path = dir.join("v04_net.wasm");
    let mjs_path = dir.join("v04_net.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

let fetched = null;
const mockFetch = async (url, init) => {{
  fetched = {{ url, init }};
  return {{ ok: true, status: 200, async text() {{ return "ORD-99"; }} }};
}};

const mockLoc = {{ pathname: "/", search: "" }};
const pushed = [];
const mockHistory = {{
  pushState(_s, _t, u) {{ pushed.push(u); }},
}};

const mod = await loadRtModule({wasm:?}, {{
  fetch: mockFetch,
  location: mockLoc,
  history: mockHistory,
}});

const promoPtr = mod.exports.check_router();
assert.equal(mod.readStr(promoPtr), "rt50");
assert.deepEqual(pushed, ["/carrito?promo=rt50"]);

mod.exports.send_order();
await new Promise(r => setTimeout(r, 20));
assert.equal(fetched.url, "/api/orders");
assert.equal(fetched.init.method, "POST");
assert.equal(fetched.init.headers["Authorization"], "Bearer tok_123");
assert.equal(mod.readStr(mod.exports.get_last_resp()), "ORD-99");
console.log("V04_NET_OK");
"#,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "V04_NET_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v04_ui_attrs_keys_forms_and_dual_arena() {
    let src = r##"
module v04_ui

import "std/ui"

mut root: int = 0
mut mounted: Option<MountedNode> = None
mut phase: int = 0
mut submitted: int = 0

fn render() {
    arena_use_temp()
    let attrs = if phase == 0 {
        [ui_attr("data-state", "open"), ui_attr("title", "inicio")]
    } else {
        [ui_attr("data-state", "closed")]
    }
    let tree = ui_form("f", || { submitted = submitted + 1 }, [
        ui_keyed("k-" + int_to_str(phase), ui_el_attrs("div", "box", attrs, [
            ui_input("inp", "Escribe", "hola", |s: str| {}, |k: str| {}),
        ])),
    ])
    arena_use_main()
    mounted = Some(ui_render(root, mounted, tree))
    arena_reset_temp()
}

export fn init() {
    root = dom_query("#root")
    render()
}

export fn run_50_frames() -> int {
    phase = 1
    let mut i = 0
    while i < 50 {
        render()
        i = i + 1
    }
    arena_temp_used()
}

export fn get_submitted() -> int {
    submitted
}
"##;
    let compiled = rtplus::compile_source("v04_ui.rt", src).expect("compilar v04_ui");
    let dir = temp_dir("v04_ui");
    let wasm_path = dir.join("v04_ui.wasm");
    let mjs_path = dir.join("v04_ui.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const makeEl = (tag) => ({{
  tag,
  value: "",
  textContent: "",
  attrs: {{}},
  children: [],
  parent: null,
  listeners: {{}},
  appendChild(c) {{ c.parent = this; this.children.push(c); }},
  remove() {{ if (this.parent) this.parent.children = this.parent.children.filter(x => x !== this); }},
  setAttribute(k, v) {{ this.attrs[k] = v; }},
  removeAttribute(k) {{ delete this.attrs[k]; }},
  addEventListener(ev, fn) {{ this.listeners[ev] = fn; }},
}});

const rootEl = makeEl("div");
const mockDoc = {{
  querySelector(s) {{ return s === "#root" ? rootEl : null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};

const mod = await loadRtModule({wasm:?}, {{ document: mockDoc }});
mod.exports.init();
const formEl = rootEl.children[0];
assert.equal(formEl.children[0].attrs["data-state"], "open");
assert.equal(formEl.children[0].attrs["title"], "inicio");

let prevented = false;
formEl.listeners["submit"]({{ preventDefault() {{ prevented = true; }} }});
assert.equal(prevented, true);
assert.equal(mod.exports.get_submitted(), 1);

const tempUsedAfter = mod.exports.run_50_frames();
assert.equal(tempUsedAfter, 0);
assert.equal(formEl.children[0].attrs["data-state"], "closed");
assert.equal(formEl.children[0].attrs["title"], undefined);
console.log("V04_UI_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "V04_UI_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v04_shop_spa_in_v8() {
    let shop_path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/v0/shop.rt"
    ));
    let compiled = rtplus::compile_file_with_options(shop_path, &CompileOptions::default())
        .expect("compilar shop.rt");

    let dir = temp_dir("shop");
    let wasm_path = dir.join("shop.wasm");
    let mjs_path = dir.join("shop.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

const makeEl = (tag) => ({{
  tag,
  value: "",
  textContent: "",
  attrs: {{}},
  children: [],
  parent: null,
  listeners: {{}},
  appendChild(c) {{ c.parent = this; this.children.push(c); }},
  remove() {{ if (this.parent) this.parent.children = this.parent.children.filter(x => x !== this); }},
  setAttribute(k, v) {{ this.attrs[k] = v; }},
  removeAttribute(k) {{ delete this.attrs[k]; }},
  addEventListener(ev, fn) {{ this.listeners[ev] = fn; }},
}});

const rootEl = makeEl("div");
const mockDoc = {{
  querySelector(s) {{ return s === "#shop-root" ? rootEl : null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};
const mockLoc = {{ pathname: "/productos", search: "" }};
const mockHistory = {{ pushState() {{}} }};
let postBody = null;
const mockFetch = async (_u, init) => {{
  postBody = JSON.parse(init.body);
  return {{ ok: true, status: 200, async text() {{ return "OK-777"; }} }};
}};

const mod = await loadRtModule({wasm:?}, {{
  document: mockDoc,
  location: mockLoc,
  history: mockHistory,
  fetch: mockFetch,
}});

mod.exports.init();
const shopDiv = rootEl.children[0];
const grid = shopDiv.children[2].children[1];
assert.equal(grid.children.length, 3);

// Añadir producto 1 y producto 2 al carrito
grid.children[0].children[2].listeners["click"]();
grid.children[1].children[2].listeners["click"]();

// Navegar a /carrito?promo=rt
const navCartBtn = shopDiv.children[1].children[1];
assert.equal(navCartBtn.textContent, "Carrito (2)");
navCartBtn.listeners["click"]();

const cartSection = shopDiv.children[2];
assert.equal(cartSection.children[0].textContent, "Promo activa: rt");
assert.equal(cartSection.children[1].children.length, 2);

// Quitar el primer producto del carrito usando remove_at
cartSection.children[1].children[0].children[1].listeners["click"]();
assert.equal(cartSection.children[1].children.length, 1);

// Enviar pedido por POST JSON
const formEl = cartSection.children[3];
formEl.listeners["submit"]({{ preventDefault() {{}} }});
await new Promise(r => setTimeout(r, 20));
assert.equal(postBody.items.length, 1);
assert.equal(postBody.items[0].name, "Monitor 4K");
assert.equal(cartSection.children[4].textContent, "Pedido confirmado: OK-777");
console.log("SHOP_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "SHOP_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v05_file_id_and_module_namespaces() {
    let dir = temp_dir("v05_ns");
    fs::write(
        dir.join("a.rt"),
        r#"module a
fn helper() -> i32 { 10 }
pub const BASE: i32 = 100
pub struct Punto { x: i32, y: i32 }
pub enum Estado { Activo, Inactivo }
pub fn calc(v: i32) -> i32 { helper() + BASE + v }
"#,
    )
    .unwrap();
    fs::write(
        dir.join("b.rt"),
        r#"module b
fn helper() -> i32 { 25 }
pub fn calc(v: i32) -> i32 { helper() * v }
"#,
    )
    .unwrap();
    let main_path = dir.join("main.rt");
    fs::write(
        &main_path,
        r#"module main
import "./a.rt" as a
import "./b.rt" as b

export fn run() -> i32 {
    let p = a.Punto { x: 2, y: 3 }
    let s = match a.Estado::Activo {
        a.Estado::Activo => 1,
        _ => 0,
    }
    a.calc(p.x + p.y) + b.calc(2) + s
}
"#,
    )
    .unwrap();

    let opts = CompileOptions {
        source_map: true,
        ..CompileOptions::default()
    };
    let compiled = rtplus::compile_file_with_options(&main_path, &opts)
        .expect("compilación multi-archivo con namespaces debe funcionar");
    let sm = compiled.source_map.as_ref().expect("source map");
    assert!(sm.contains("a.rt"));
    assert!(sm.contains("b.rt"));
    assert!(sm.contains("main.rt"));

    let wasm_path = dir.join("main.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
assert.equal(instance.exports.run(), 166);
console.log("NS_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "NS_OK");

    let bad_path = dir.join("bad.rt");
    fs::write(
        &bad_path,
        r#"module bad
import "./a.rt" as a
export fn fail() -> i32 { a.helper() }
"#,
    )
    .unwrap();
    let err = rtplus::compile_file_with_options(&bad_path, &CompileOptions::default())
        .err()
        .expect("acceder a símbolo privado debe fallar");
    assert!(err.contains("bad.rt"));
    assert!(err.contains("privado") || err.contains("helper"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v05_continue_interpolation_tuples_nested_match() {
    let src = r#"
module erg

enum Boxed {
    Val(i32),
    Txt(str),
    Empty,
}

fn par() -> (i32, str) {
    (7, "rt")
}

export fn sum_odds_while(limit: i32) -> i32 {
    let mut i = 0
    let mut acc = 0
    while i < limit {
        i = i + 1
        if i % 2 == 0 {
            continue
        }
        acc = acc + i
    }
    acc
}

export fn sum_odds_for(xs: [i32]) -> i32 {
    let mut acc = 0
    for x in xs {
        if x % 2 == 0 {
            continue
        }
        acc = acc + x
    }
    acc
}

export fn run_for_test() -> i32 {
    let xs = [1, 2, 3, 4, 5, 6, 7]
    sum_odds_for(xs)
}

export fn test_interp() -> str {
    let nombre = "Ana"
    let n = 5
    "hola ${nombre}, n=${n}, esc=\${ok}"
}

export fn test_tuple() -> i32 {
    let t = par()
    let (a, b) = t
    a + str_len(b) + t.0
}

fn eval_nested(opt: Option<Boxed>) -> i32 {
    match opt {
        Some(Boxed::Val(42)) => 100,
        Some(Boxed::Val(n)) => n,
        Some(Boxed::Txt("ok")) => 77,
        Some(Boxed::Txt(_)) => 55,
        Some(Boxed::Empty) => 1,
        None => -1,
        _ => 0,
    }
}

export fn test_nested_match() -> i32 {
    let a = eval_nested(Some(Boxed::Val(42)))
    let b = eval_nested(Some(Boxed::Val(9)))
    let c = eval_nested(Some(Boxed::Txt("ok")))
    let d = eval_nested(Some(Boxed::Txt("no")))
    let e = eval_nested(Some(Boxed::Empty))
    let f = eval_nested(None)
    a + b + c + d + e + f
}
"#;
    let compiled = rtplus::compile_source("erg.rt", src).expect("compilar erg.rt");
    let dir = temp_dir("v05_erg");
    let wasm_path = dir.join("erg.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{
  rt: {{ __rt_trap() {{ throw new Error("trap"); }} }}
}});
const e = instance.exports;
const td = new TextDecoder();
const readStr = (p) => {{
  const dv = new DataView(e.memory.buffer);
  const len = dv.getUint32(p, true);
  return td.decode(new Uint8Array(e.memory.buffer, p + 4, len));
}};
assert.equal(e.sum_odds_while(6), 9); // 1 + 3 + 5
assert.equal(e.run_for_test(), 16);   // 1 + 3 + 5 + 7
assert.equal(readStr(e.test_interp()), "hola Ana, n=5, esc=${{ok}}");
assert.equal(e.test_tuple(), 16);     // 7 + 2 + 7
assert.equal(e.test_nested_match(), 100 + 9 + 77 + 55 + 1 - 1);
console.log("ERG_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "ERG_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v05_generics_and_std_list_pipelines() {
    let src = r#"
module gen
import "std/list"

struct Par<A, B> {
    first: A,
    second: B,
}

enum Caja<T> {
    Llena(T),
    Vacia,
}

fn identidad<T>(x: T) -> T {
    x
}

export fn run() -> i32 {
    let p = Par<i32, str> { first: 10, second: "hola" }
    let c = Caja<i32>::Llena(identidad<i32>(p.first + str_len(p.second)))
    let base = match c {
        Caja::Llena(v) => v,
        Caja::Vacia => 0,
    }

    let xs = [1, 2, 3, 4, 5]
    let suma_pares_doble = xs
        |> list_filter(_, |x: i32| -> bool { x % 2 == 0 })
        |> list_map(_, |x: i32| -> i32 { x * 10 })
        |> list_reverse(_)
        |> list_fold(_, 0, |acc: i32, x: i32| -> i32 { acc + x })

    let tiene_cuatro = list_any(xs, |x: i32| -> bool { x == 4 })
    let encontrado = match list_find(xs, |x: i32| -> bool { x > 3 }) {
        Some(v) => v,
        None => 0,
    }
    let bonus = if tiene_cuatro { 1 } else { 0 }
    base + suma_pares_doble + encontrado + bonus
}
"#;
    let compiled = rtplus::compile_source("gen.rt", src).expect("compilar gen.rt");
    let dir = temp_dir("v05_gen");
    let wasm_path = dir.join("gen.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{
  rt: {{ __rt_trap() {{ throw new Error("trap"); }} }}
}});
// base = 10 + 4 = 14; suma_pares_doble = 20 + 40 = 60; encontrado = 4; bonus = 1 => 79
assert.equal(instance.exports.run(), 79);
console.log("GEN_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "GEN_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v05_project_new_and_native_rtplus_test() {
    let dir = temp_dir("v05_proj");

    let app_dir = rtplus::project::create_new_project(&dir, "mi_app", "app").expect("new app");
    let (cfg_app, _) = rtplus::project::ProjectConfig::load(&app_dir)
        .expect("load rt.toml")
        .expect("rt.toml existe");
    assert_eq!(cfg_app.name, "mi_app");
    assert_eq!(cfg_app.entry, "src/main.rt");
    assert!(cfg_app.js && cfg_app.port == 8080);
    // Todas las opciones comentadas en rt.toml de `app` deben ser válidas al descomentarlas.
    let raw_toml = fs::read_to_string(app_dir.join("rt.toml")).unwrap();
    let uncommented = raw_toml
        .lines()
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("# [") || t.starts_with("# \"") || t.starts_with("# dts")
                || t.starts_with("# source_map") || t.starts_with("# max_memory")
                || t.starts_with("# tail_calls") || t.starts_with("# bulk_memory")
                || t.starts_with("# simd") || t.starts_with("# wasm_gc")
                || t.starts_with("# release") || t.starts_with("# theme")
                || t.starts_with("# ignore") || t.starts_with("# csp_add")
                || t.starts_with("# allow") || t.starts_with("# mapa")
            {
                t.trim_start_matches("# ").to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let parsed_all = rtplus::project::ProjectConfig::parse(&uncommented).expect("rt.toml descomentado");
    assert!(parsed_all.dts && parsed_all.source_map && parsed_all.max_memory == Some(512));
    assert!(!parsed_all.tail_calls && parsed_all.css_theme.as_deref() == Some("light"));
    assert_eq!(parsed_all.proxy.len(), 1);
    assert_eq!(parsed_all.js_files.len(), 1);
    let opts = TestOptions::default();
    let summary = |passed, failed| TestSummary { passed, failed, broken: 0 };
    let ran = rtplus::project::run_tests(Some(&app_dir), &opts).expect("run_tests app");
    assert_eq!(ran, summary(1, 0));

    let lib_dir = rtplus::project::create_new_project(&dir, "mi_lib", "lib").expect("new lib");
    let ran = rtplus::project::run_tests(Some(&lib_dir), &opts).expect("run_tests lib");
    assert_eq!(ran, summary(1, 0));

    // Verificar que compile_source normal NO exporta __rt_test_* (pay-as-you-go)
    let lib_src = fs::read_to_string(lib_dir.join("src/lib.rt")).unwrap();
    let compiled_prod = rtplus::compile_source("lib.rt", &lib_src).expect("compile prod");
    assert!(!compiled_prod.wat_text.contains("__rt_test_"));

    // Verificar que un test que falla reporta failed == 1
    let fail_rt = dir.join("fail.rt");
    fs::write(
        &fail_rt,
        r#"module fail_mod
test "debe fallar" {
    assert(1 == 2, "uno no es dos")
}
"#,
    )
    .unwrap();
    let ran = rtplus::project::run_tests(Some(&fail_rt), &opts).expect("run_tests fail");
    assert_eq!(ran, summary(0, 1));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v06_wasm_gc_structs_enums_lists_closures_and_match() {
    let src = r#"
module gc_full

struct Punto {
    x: i32,
    y: i32,
}

enum Expr {
    Num(i32),
    Par(Punto),
    Wrap(Option<Expr>),
}

fn eval(e: Expr) -> i32 {
    match e {
        Expr::Num(n) => n,
        Expr::Par(p) => p.x + p.y,
        Expr::Wrap(Some(Expr::Num(42))) => 1000,
        Expr::Wrap(Some(inner)) => eval(inner) + 1,
        Expr::Wrap(None) => -1,
        _ => 0,
    }
}

fn aplicar(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

export fn run_all() -> i32 {
    let mut xs: [i32] = [10, 20]
    push(xs, 30)
    push(xs, 40)
    set_at(xs, 1, 25)
    remove_at(xs, 0)
    let popped = match pop(xs) {
        Some(v) => v,
        None => 0,
    }
    let suma_lista = xs[0] + xs[1] + popped // 25 + 30 + 40 = 95
    clear_list(xs)
    let len_vacia = len(xs)

    let t = (7, "ok")
    let (ta, tb) = t
    let tup_val = ta + str_len(tb) + t.0 // 7 + 2 + 7 = 16

    let factor = 3
    let fn_cap = |v: i32| -> i32 { v * factor + 1 }
    let clos_val = aplicar(fn_cap, 5) // 16

    let e1 = eval(Expr::Wrap(Some(Expr::Num(42)))) // 1000
    let e2 = eval(Expr::Wrap(Some(Expr::Par(Punto { x: 4, y: 6 })))) // 11
    let e3 = eval(Expr::Wrap(None)) // -1

    let s = "hola_" + int_to_str(len_vacia)
    let str_ok = if s == "hola_0" { 5 } else { 0 }

    let res: Result<i32, str> = Ok(9)
    let r_val = match res {
        Ok(v) => v,
        Err(_) => 0,
    }

    suma_lista + tup_val + clos_val + e1 + e2 + e3 + str_ok + r_val
}
"#;
    let opts = CompileOptions {
        target: Target::WasmGc,
        ..CompileOptions::default()
    };
    let compiled = rtplus::compile_source_with_options("gc_full.rt", src, &opts)
        .expect("compilar gc_full.rt con --target wasm-gc");
    let dir = temp_dir("v06_gc_full");
    let wasm_path = dir.join("gc_full.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true, "WasmGC debe validar en V8");
const {{ instance }} = await WebAssembly.instantiate(bytes, {{
  rt: {{ __rt_trap() {{ throw new Error("trap"); }} }}
}});
// 95 + 16 + 16 + 1000 + 11 - 1 + 5 + 9 = 1151
assert.equal(instance.exports.run_all(), 1151);
console.log("GC_FULL_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "GC_FULL_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v06_wasm_gc_long_session_no_linear_memory_growth() {
    let src = r#"
module gc_stress

struct Item {
    id: i32,
    val: i32,
}

export fn stress(iters: i32) -> i32 {
    let mut i = 0
    let mut acc = 0
    while i < iters {
        let xs: [Item] = []
        push(xs, Item { id: i, val: i + 1 })
        push(xs, Item { id: i + 1, val: i + 2 })
        let f = |k: i32| -> i32 { xs[0].val + k }
        let opt = pop(xs)
        let v = match opt {
            Some(it) => it.val + f(1),
            None => 0,
        }
        acc = (acc + v) % 1000003
        i = i + 1
    }
    acc
}
"#;
    let opts = CompileOptions {
        target: Target::WasmGc,
        ..CompileOptions::default()
    };
    let compiled = rtplus::compile_source_with_options("gc_stress.rt", src, &opts)
        .expect("compilar gc_stress.rt");
    let dir = temp_dir("v06_gc_stress");
    let wasm_path = dir.join("gc_stress.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
await WebAssembly.compile(bytes);
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{
  rt: {{ __rt_trap() {{ throw new Error("trap"); }} }}
}});
const memBefore = instance.exports.memory.buffer.byteLength;
const res = instance.exports.stress(5000);
const memAfter = instance.exports.memory.buffer.byteLength;
assert.ok(res > 0);
assert.equal(memBefore, 65536);
assert.equal(memAfter, memBefore, "WasmGC no debe crecer memoria lineal para structs/listas/clausuras");
console.log("GC_STRESS_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "GC_STRESS_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v06_std_ui_keyed_reconciliation_moves_and_reuses_dom() {
    let src = r##"
module ui_keyed_test
import "std/dom"
import "std/ui"

mut mounted: Option<MountedNode> = None

fn render_keys(keys: [str]) {
    let root = dom_query("#root")
    let children: [VNode] = []
    for k in keys {
        push(children, ui_keyed(k, ui_leaf("li", "item", "item_" + k)))
    }
    let tree = ui_el("ul", "list", children)
    mounted = Some(ui_render(root, mounted, tree))
}

export fn step1() {
    render_keys(["A", "B", "C"])
}

export fn step2() {
    render_keys(["C", "A", "D"])
}
"##;
    let compiled = rtplus::compile_source("ui_keyed_test.rt", src).expect("compilar ui_keyed_test");
    let dir = temp_dir("v06_ui_keyed");
    let wasm_path = dir.join("ui_keyed_test.wasm");
    let mjs_path = dir.join("ui_keyed_test.mjs");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    fs::write(&mjs_path, &compiled.js_bridge).unwrap();

    let mjs_url = rtplus::paths::to_url(&mjs_path);
    let script = format!(
        r##"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

let nextId = 1;
const makeEl = (tag) => ({{
  id: nextId++,
  tag,
  textContent: "",
  attrs: {{}},
  children: [],
  parent: null,
  removed: false,
  appendChild(c) {{
    if (c.parent) c.parent.children = c.parent.children.filter(x => x !== c);
    c.parent = this;
    this.children.push(c);
  }},
  insertBefore(c, ref) {{
    if (c.parent) c.parent.children = c.parent.children.filter(x => x !== c);
    c.parent = this;
    if (!ref) {{ this.children.push(c); return; }}
    const idx = this.children.indexOf(ref);
    if (idx >= 0) this.children.splice(idx, 0, c);
    else this.children.push(c);
  }},
  remove() {{
    this.removed = true;
    if (this.parent) this.parent.children = this.parent.children.filter(x => x !== this);
    this.parent = null;
  }},
  setAttribute(k, v) {{ this.attrs[k] = v; }},
  removeAttribute(k) {{ delete this.attrs[k]; }},
}});

const rootEl = makeEl("div");
const mockDoc = {{
  querySelector(s) {{ return s === "#root" ? rootEl : null; }},
  createElement(tag) {{ return makeEl(tag); }},
}};

const mod = await loadRtModule({wasm:?}, {{ document: mockDoc }});
mod.exports.step1();
const ul = rootEl.children[0];
assert.equal(ul.children.length, 3);
const nodeA = ul.children[0];
const nodeB = ul.children[1];
const nodeC = ul.children[2];
nodeA._marker = "KEEP_A";
nodeC._marker = "KEEP_C";

mod.exports.step2();
assert.equal(ul.children.length, 3);
assert.equal(nodeB.removed, true, "B debe desmontarse");
assert.equal(ul.children[0], nodeC, "C debe moverse al índice 0 reutilizando el mismo nodo DOM");
assert.equal(ul.children[1], nodeA, "A debe moverse al índice 1 reutilizando el mismo nodo DOM");
assert.equal(ul.children[0]._marker, "KEEP_C");
assert.equal(ul.children[1]._marker, "KEEP_A");
assert.equal(ul.children[2].textContent, "item_D");
console.log("UI_KEYED_OK");
"##,
        mjs_url = mjs_url,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "UI_KEYED_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v06_std_math_time_and_ws() {
    let src = r#"
module web_std
import "std/math"
import "std/time"
import "std/ws"

mut ws_h: int = 0
mut ws_events: str = ""
mut timer_hits: int = 0

export fn check_math() -> float {
    let a = math_floor(3.9) + math_ceil(2.1) + math_round(2.6) + math_trunc(-1.9)
    let b = math_min(10.0, 4.0) + math_max(1.0, 5.0) + math_clamp(15.0, 0.0, 8.0)
    let c = math_pow(2.0, 3.0) + math_sqrt(9.0) + math_abs(-2.0)
    a + b + c
}

export fn check_time() -> str {
    let now = time_now_ms()
    let iso = time_format_iso(now)
    let id = time_set_interval(5, || {
        timer_hits = timer_hits + 1
    })
    let _t = time_set_timeout(1, || {
        time_clear_timer(id)
    })
    iso
}

export fn get_timer_hits() -> int {
    timer_hits
}

export fn start_ws() -> int {
    ws_h = ws_connect(
        "wss://echo.rt",
        || {
            ws_events = ws_events + "open|"
            let _ok = ws_send(ws_h, "hola")
        },
        |msg: str| {
            ws_events = ws_events + "msg:" + msg + "|"
        },
        |code: int| {
            ws_events = ws_events + "close:" + int_to_str(code)
        }
    )
    ws_ready_state(ws_h)
}

export fn stop_ws() {
    ws_close(ws_h)
}

export fn get_ws_events() -> str {
    ws_events
}
"#;

    for (tag, target) in [("wasm", Target::Wasm), ("wasm_gc", Target::WasmGc)] {
        let opts = CompileOptions {
            target,
            ..CompileOptions::default()
        };
        let compiled = rtplus::compile_source_with_options("web_std.rt", src, &opts)
            .unwrap_or_else(|e| panic!("compilar web_std ({}): {}", tag, e));
        let dir = temp_dir(&format!("v06_web_std_{}", tag));
        let wasm_path = dir.join("web_std.wasm");
        let mjs_path = dir.join("web_std.mjs");
        fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
        fs::write(&mjs_path, &compiled.js_bridge).unwrap();

        let mjs_url = rtplus::paths::to_url(&mjs_path);
        let script = format!(
            r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs_url:?};

let lastWs = null;
class MockWS {{
  constructor(url) {{
    this.url = url;
    this.readyState = 0;
    this.sent = [];
    lastWs = this;
  }}
  send(m) {{ this.sent.push(m); }}
  close() {{ this.readyState = 3; this.onclose?.({{ code: 1000 }}); }}
}}

const mod = await loadRtModule({wasm:?}, {{ WebSocket: MockWS }});
// 3+3+3-1 + 4+5+8 + 8+3+2 = 8 + 17 + 13 = 38
assert.equal(mod.exports.check_math(), 38);

const iso = mod.readStr(mod.exports.check_time());
assert.ok(iso.includes("T") && iso.endsWith("Z"), "ISO válido: " + iso);
await new Promise(r => setTimeout(r, 35));
assert.ok(mod.exports.get_timer_hits() <= 1, "interval cancelado por timeout");

assert.equal(mod.exports.start_ws(), 0);
lastWs.readyState = 1;
lastWs.onopen();
assert.deepEqual(lastWs.sent, ["hola"]);
lastWs.onmessage({{ data: "eco" }});
mod.exports.stop_ws();
assert.equal(mod.readStr(mod.exports.get_ws_events()), "open|msg:eco|close:1000");
console.log("WEB_STD_OK");
"#,
            mjs_url = mjs_url,
            wasm = wasm_path.to_string_lossy()
        );
        assert_eq!(run_node(&script), "WEB_STD_OK");
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn e2e_v07_lsp_hover_definition_completion_and_formatting() {
    let dir = temp_dir("v07_lsp");
    let lib_path = dir.join("lib.rt");
    let main_path = dir.join("main.rt");
    fs::write(
        &lib_path,
        "module lib\npub struct Item { id: int }\npub fn doble(x: int) -> int { x * 2 }\n",
    )
    .unwrap();
    let main_src = "module main\nimport \"./lib.rt\" as lib\nexport fn run() -> int {\n    let v = lib.doble(21)\n    lib.\n    v\n}\n";
    fs::write(&main_path, main_src).unwrap();

    let main_uri = rtplus::paths::to_url(&main_path);
    let lib_uri = rtplus::paths::to_url(&lib_path);

    let msg_init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.to_string();
    let msg_open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":{:?},"languageId":"rtplus","version":1,"text":{:?}}}}}}}"#,
        main_uri, main_src
    );
    let msg_hover = format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{{"textDocument":{{"uri":{:?}}},"position":{{"line":3,"character":17}}}}}}"#,
        main_uri
    );
    let msg_def = format!(
        r#"{{"jsonrpc":"2.0","id":3,"method":"textDocument/definition","params":{{"textDocument":{{"uri":{:?}}},"position":{{"line":3,"character":17}}}}}}"#,
        main_uri
    );
    let msg_comp = format!(
        r#"{{"jsonrpc":"2.0","id":4,"method":"textDocument/completion","params":{{"textDocument":{{"uri":{:?}}},"position":{{"line":4,"character":8}}}}}}"#,
        main_uri
    );
    let msg_fmt = format!(
        r#"{{"jsonrpc":"2.0","id":5,"method":"textDocument/formatting","params":{{"textDocument":{{"uri":{:?}}}}}}}"#,
        main_uri
    );
    let msg_shut = r#"{"jsonrpc":"2.0","id":6,"method":"shutdown"}"#.to_string();
    let msg_exit = r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string();

    let mut payload = String::new();
    for m in [
        msg_init, msg_open, msg_hover, msg_def, msg_comp, msg_fmt, msg_shut, msg_exit,
    ] {
        payload.push_str(&format!("Content-Length: {}\r\n\r\n{}", m.len(), m));
    }

    let bin = env!("CARGO_BIN_EXE_rtplus");
    let mut child = Command::new(bin)
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn rtplus lsp");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"hoverProvider\":true"));
    assert!(stdout.contains("fn doble(x: int) -> int"));
    assert!(stdout.contains(&lib_uri));
    assert!(stdout.contains("\"label\":\"Item\""));
    assert!(stdout.contains("\"label\":\"doble\""));
    assert!(stdout.contains("\"newText\":"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_v07_dts_generation_matches_exports_and_bridge() {
    let src = r#"
module dts_mod
import "std/dom"
export fn suma(a: i32, b: i32) -> i32 { a + b }
export fn grande(x: i64) -> i64 { x + 1i64 }
export fn saludar(s: str) { dom_set_text("out", s) }
"#;
    let out_wasm = rtplus::compile_source("dts_mod.rt", src).expect("compile dts wasm");
    assert!(out_wasm.dts_text.contains("export interface RtExports"));
    assert!(out_wasm
        .dts_text
        .contains("suma(a_0: number, b_1: number): number;"));
    assert!(out_wasm
        .dts_text
        .contains("grande(x_0: bigint): bigint;"));
    assert!(out_wasm
        .dts_text
        .contains("saludar(s_0: number /* str ptr */): void;"));
    assert!(out_wasm
        .dts_text
        .contains("export function loadRtModule("));
    assert!(out_wasm
        .dts_text
        .contains("export function readStr(memory: WebAssembly.Memory, ptr: number): string;"));

    let out_gc = rtplus::compile_source_with_options(
        "dts_mod.rt",
        src,
        &CompileOptions {
            target: Target::WasmGc,
            ..CompileOptions::default()
        },
    )
    .expect("compile dts wasm-gc");
    assert!(out_gc.dts_text.contains("export interface RtModule"));
}

#[test]
fn e2e_v07_prerender_ssr_shop_spa_to_html() {
    let shop_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/shop/shop.rt");
    let opts = rtplus::prerender::PrerenderOptions {
        entry_fn: "init".to_string(),
        root_selector: "#shop-root".to_string(),
        route: "/productos".to_string(),
        ..Default::default()
    };
    let html = rtplus::prerender::prerender_file(&shop_path, &opts)
        .expect("prerender de shop.rt debe funcionar");
    assert!(html.contains("<div"), "HTML SSR: {}", html);
    assert!(html.contains("Monitor 4K"));
    assert!(html.contains("<button"));

    let tpl = "<html><body><div id=\"shop-root\"></div></body></html>";
    let full = rtplus::prerender::inject_into_template(tpl, "#shop-root", &html);
    assert!(full.contains("<div id=\"shop-root\"><div"));
    assert!(full.contains("Monitor 4K"));
}

#[test]
fn e2e_v07_opt_inlining_and_extended_const_folding() {
    let src = r#"
module opt_v07

fn doble(x: i32) -> i32 {
    x + x
}

fn inc_doble(x: i32) -> i32 {
    doble(x) + 1
}

export fn run(x: i32) -> i32 {
    let c64 = if 10i64 + 32i64 == 42i64 { 1 } else { 0 }
    let cf64 = if 1.5 + 2.5 == 4.0 { 2 } else { 0 }
    let b = if (true and (x > 0)) or false { 10 } else { 20 }
    inc_doble(x) + c64 + cf64 + b
}
"#;
    let compiled = rtplus::compile_source("opt_v07.rt", src).expect("compilar opt_v07");
    assert!(
        compiled.stats.opt.inlined_calls >= 2,
        "se esperaba inlining, got {}",
        compiled.stats.opt.inlined_calls
    );
    assert!(
        compiled.stats.opt.folded_exprs >= 4,
        "se esperaba plegado extendido, got {}",
        compiled.stats.opt.folded_exprs
    );
    assert_eq!(compiled.stats.opt.funcs_after, 1, "helpers eliminados por DCE");

    let dir = temp_dir("v07_opt");
    let wasm_path = dir.join("opt_v07.wasm");
    fs::write(&wasm_path, &compiled.wasm_bytes).unwrap();
    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const bytes = fs.readFileSync({wasm:?});
assert.equal(WebAssembly.validate(bytes), true);
const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
assert.equal(instance.exports.run(5), 24); // (5*2+1) + 1 + 2 + 10 = 24
assert.equal(instance.exports.run(-1), 22); // (-2+1) + 1 + 2 + 20 = 22
console.log("OPT_OK");
"#,
        wasm = wasm_path.to_string_lossy()
    );
    assert_eq!(run_node(&script), "OPT_OK");
    let _ = fs::remove_dir_all(&dir);
}

/// Servidor `rtplus dev` en un proceso aparte que se detiene al salir de la prueba.
struct DevServer {
    child: std::process::Child,
    port: u16,
}

impl Drop for DevServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl DevServer {
    /// Arranca `rtplus dev [args] --port <libre>` en `cwd` y espera a que responda.
    fn start(cwd: &Path, args: &[&str]) -> Self {
        Self::start_cmd(cwd, "dev", args)
    }

    fn start_cmd(cwd: &Path, cmd: &str, args: &[&str]) -> Self {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let child = Command::new(env!("CARGO_BIN_EXE_rtplus"))
            .arg(cmd)
            .args(args)
            .args(["--port", &port.to_string()])
            .current_dir(cwd)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let server = DevServer { child, port };
        for _ in 0..100 {
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return server;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("el servidor dev no respondió en el puerto {}", port);
    }

    fn open(&self, method: &str, path: &str) -> std::net::TcpStream {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        write!(s, "{} {} HTTP/1.1\r\nHost: localhost\r\n\r\n", method, path).unwrap();
        s
    }

    fn request(&self, method: &str, path: &str) -> (u16, String) {
        use std::io::Read;
        let mut raw = Vec::new();
        self.open(method, path).read_to_end(&mut raw).unwrap();
        let text = String::from_utf8_lossy(&raw).into_owned();
        let status = text.split(' ').nth(1).unwrap().parse().unwrap();
        (status, text)
    }

    /// Indica si llega el aviso de recarga tras ejecutar `change`.
    fn reloads_after(&self, change: impl FnOnce()) -> bool {
        use std::io::{BufRead, BufReader};
        let mut lines = BufReader::new(self.open("GET", "/__rt_reload")).lines();
        // La cabecera completa confirma que el servidor ya está escuchando cambios.
        while lines.next().unwrap().unwrap() != "" {}
        std::thread::sleep(std::time::Duration::from_millis(100));
        change();
        matches!(lines.next(), Some(Ok(l)) if l == "data: reload")
    }
}

#[test]
fn e2e_new_app_template_works_when_served_by_dev() {
    let dir = temp_dir("new_app");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    // Sin archivo: el valor de --port no debe tomarse como archivo de entrada.
    let server = DevServer::start(&proj, &[]);

    let (status, html) = server.request("GET", "/");
    assert_eq!(status, 200);
    assert!(html.contains("id=\"app\""));
    assert_eq!(server.request("GET", "/dist/main.wasm").0, 200);
    assert_eq!(server.request("GET", "/dist/main.mjs").0, 200);

    // La página solo lleva la línea que carga el arranque generado.
    assert!(html.contains("<script type=\"module\" src=\"./dist/main.start.js\"></script>"));
    assert!(!html.contains("loadRtModule"));
    assert_eq!(server.request("GET", "/dist/main.start.js").0, 200);

    // Lo ejecuta con un DOM mínimo.
    let script = format!(
        r#"{MINI_DOM}
globalThis.document = document;
await import({start:?});
const main = root.kids[0], cuenta = () => main.kids[1].text();
assert.equal(cuenta(), "Cuenta: 0");
main.kids[2].fire("click");
main.kids[2].fire("click");
assert.equal(cuenta(), "Cuenta: 2");
console.log("ok");
"#,
        start = rtplus::paths::to_url(&proj.join("dist/main.start.js"))
    );
    assert_eq!(run_node(&script), "ok");
    drop(server);

    // También al indicar el archivo desde fuera del proyecto.
    let outside = DevServer::start(&dir, &["mi_app/src/main.rt"]);
    assert_eq!(outside.request("GET", "/").0, 200);
    assert_eq!(outside.request("GET", "/dist/main.mjs").0, 200);
    drop(outside);
    assert!(!proj.join("src/dist").exists());
    let _ = fs::remove_dir_all(dir);
}

/// El arranque carga los archivos de `[js]`, y sus funciones reciben y devuelven valores normales.
#[test]
fn e2e_start_script_loads_javascript_modules() {
    let dir = temp_dir("modulos_js");
    let src = r#"module app
import rt.console_log(m: str)
import bib.junta(t: str, n: int, g: i64, f: float, b: bool) -> str
import bib.doble(n: int) -> int
import bib.grande(g: i64) -> i64
import bib.mitad(f: float) -> float
import bib.no(b: bool) -> bool
import bib.avisa(a: fn(), b: fn(str), c: fn(int), d: fn(bool))
import bib.guarda(f: fn(str))
import "otro mundo".nada()
export fn init() {
    console_log(junta("año", 7, 9007199254740993i64, 1.5, true))
    console_log("${doble(4)} ${mitad(3.0)} ${no(false)} ${grande(9007199254740993i64) == 9007199254740994i64}")
    let quien = "yo" + int_to_str(1)
    avisa(|| console_log("nada ${quien}"), |t: str| console_log("texto ${t} ${quien}"), |n: int| console_log("int ${n}"), |b: bool| console_log("bool ${b}"))
    nada()
}
export fn llena(n: int) {
    let mut i = 0
    while i < n {
        let peso = str_concat(["x${i}", "yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"])
        guarda(|t: str| console_log(peso + t))
        i = i + 1
    }
}
"#;
    let toml = "[build]\nentry = \"src/app.rt\"\njs = true\n[js]\nbib = \"js/mi bib.js\"\n\"otro mundo\" = 'js/otro.mjs'\n";
    let bib = r#"import { sufijo } from "./otro.mjs";
export const junta = (...a) => a.map((v) => `${typeof v} ${v}`).join() + sufijo;
export const doble = (n) => globalThis.malo ?? n * 2;
export const grande = (g) => g + 1n;
export const mitad = (f) => f / 2;
export const no = (b) => !b;
export const avisa = (a, b, c, d) => { a(); b("ñ"); c(-3); d(true); try { c("x"); } catch (e) { console.log(e.message); } };
export const guarda = (f) => { globalThis.ultima = f; };
"#;
    for sub in ["src", "js"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    fs::write(dir.join("src/app.rt"), src).unwrap();
    fs::write(dir.join("rt.toml"), toml).unwrap();
    fs::write(dir.join("js/mi bib.js"), bib).unwrap();
    fs::write(dir.join("js/otro.mjs"), "export const sufijo = \"!\";\nexport function nada() {}\n").unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let start = |before: &str| {
        run_node(&format!(
            "import fs from \"node:fs\";\nimport {{ pathToFileURL }} from \"node:url\";\nglobalThis.fetch = async (u) => new Response(fs.readFileSync(u), {{ headers: {{ \"Content-Type\": \"application/wasm\" }} }});\n{before}\ntry {{ await import(pathToFileURL({:?}).href); }} catch (e) {{ console.log(e.message); }}",
            dir.join("dist/app.start.js")
        ))
    };
    let expected = "string año,number 7,bigint 9007199254740993,number 1.5,boolean true!\n8 1.5 true true\nnada yo1\ntexto ñ yo1\nint -3\nbool true\nrt+: la función que recibe bib.avisa espera un int, no \"x\"";
    for mode in ["--debug", "--release"] {
        let (ok, text) = run(&["build", "--no-wasm-gc", mode]);
        assert!(ok && !text.contains("Aviso"), "{}", text);
        assert_eq!(start(""), expected, "{}", mode);
        // WebAssembly convertiría estos valores en un número sin avisar.
        for (bad, shown) in [("2.5", "2.5"), ("\"8\"", "\"8\""), ("NaN", "NaN")] {
            assert!(start(&format!("globalThis.malo = {bad};")).ends_with(&format!("rt+: bib.doble debe devolver un int, no {shown}")));
        }
        // Al soltar JavaScript una función del programa, se libera su memoria.
        let script = format!(
            r#"
import fs from "node:fs";
import v8 from "node:v8";
import vm from "node:vm";
import {{ pathToFileURL }} from "node:url";
v8.setFlagsFromString("--expose-gc");
const gc = vm.runInNewContext("gc"), url = (f) => pathToFileURL({:?} + f).href;
const [{{ loadRtModule }}, bib, otro] = await Promise.all([import(url("/dist/app.mjs")), import(url("/js/mi bib.js")), import(url("/js/otro.mjs"))]);
let dicho = "";
const m = await loadRtModule(new Uint8Array(fs.readFileSync({:?} + "/dist/app.wasm")), {{ js: {{ bib, "otro mundo": otro }}, console: {{ log: (t) => {{ dicho = t; }}, error: console.error }} }});
for (let i = 0; i < 300; i++) {{
  m.exports.llena(1000);
  const f = globalThis.ultima;
  gc();
  await new Promise((r) => setTimeout(r, 0));
  f("fin");
  if (!/^x999y+fin$/.test(dicho)) throw new Error(dicho);
  await null;
}}
const mb = m.memory.buffer.byteLength / 1048576;
console.log(mb < 30 ? "ok" : mb);
"#,
            dir, dir
        );
        assert_eq!(run_node(&script), "ok", "{}", mode);
    }
    // Cada archivo cambia de dirección solo cuando cambia su contenido.
    let text = fs::read_to_string(dir.join("dist/app.start.js")).unwrap();
    assert!(text.contains("import(\"./js/mi%20bib.js?v=") && text.contains("\"otro mundo\":js1"), "{}", text);
    assert!(dir.join("dist/js/mi bib.js").is_file());
    fs::write(dir.join("js/mi bib.js"), bib.replace("export const mitad", "const mitad")).unwrap();
    run(&["build"]);
    assert_ne!(text, fs::read_to_string(dir.join("dist/app.start.js")).unwrap());
    assert_eq!(start(""), "rt+: falta 'export function mitad' en el archivo de JavaScript de 'bib'");
    // `prerender` no tiene esos archivos: las funciones dan un valor vacío.
    let (ok, text) = run(&["prerender"]);
    assert!(ok, "{}", text);

    // Sin el archivo, la página dice qué falta en vez de un error de WebAssembly.
    fs::write(dir.join("js/fuera.rt"), "").unwrap();
    let inner = dir.join("js");
    for (line, why) in [
        ("", "di cuál es su archivo en la sección [js] de rt.toml, como bib = \"js/bib.js\""),
        ("bib = \"js/nada.js\"", "el archivo 'js/nada.js' de [js] en rt.toml no existe"),
        ("bib = \"js/otro.mjs/..\\\\x.js\"", "no existe"),
    ] {
        fs::write(dir.join("rt.toml"), toml.replace("bib = \"js/mi bib.js\"", line)).unwrap();
        let (ok, text) = run(&["build"]);
        assert!(ok && text.contains(why), "{}", text);
        assert!(start("").contains(why), "{}", why);
    }
    // Un proyecto no puede cargar un archivo de fuera de su carpeta.
    let (config, _) = rtplus::project::ProjectConfig::load(&dir).unwrap().unwrap();
    let config = rtplus::project::ProjectConfig { js_files: vec![("bib".to_string(), "../rt.js".to_string())], ..config };
    fs::write(dir.join("rt.js"), "").unwrap();
    let error = config.js_for(&inner, &inner, &["bib".to_string()]).err().unwrap();
    assert!(error.contains("está fuera de la carpeta del proyecto"), "{}", error);

    for (line, why) in [("bib = \"js/bib.ts\"", "rt.toml:5: 'js/bib.ts' debe ser un archivo .js o .mjs"), ("rt = \"js/bib.js\"", "'rt' es el módulo de RT+")] {
        fs::write(dir.join("rt.toml"), toml.replace("bib = \"js/mi bib.js\"", line)).unwrap();
        let (ok, text) = run(&["check"]);
        assert!(!ok && text.contains(why), "{}", text);
    }
    fs::write(dir.join("rt.toml"), toml).unwrap();
    let (ok, text) = run(&["check", "--target", "wasm-gc"]);
    assert!(ok, "{}", text);
    for (import, why) in [
        ("import bib.f(n: int, xs: [int])", "el parámetro 2 de 'bib.f' tiene un tipo que no puede pasar a JavaScript"),
        ("import bib.f(g: fn(int, int))", "el parámetro 1 de 'bib.f'"),
        ("import bib.f(g: fn() -> int)", "el parámetro 1 de 'bib.f'"),
        ("import bib.f() -> fn()", "el resultado de 'bib.f'"),
    ] {
        fs::write(dir.join("src/app.rt"), format!("module app\n{import}\nexport fn init() {{}}\n")).unwrap();
        let (ok, text) = run(&["check"]);
        assert!(!ok && text.contains(why), "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// El arranque publicado pide los dos archivos a la vez, con una dirección que cambia con ellos.
#[test]
fn e2e_published_start_versions_its_files() {
    let dir = temp_dir("version");
    let build = |text: &str, extra: &[&str]| -> String {
        let src = format!("module app\nimport rt.console_log(m: str)\nexport fn init() {{ console_log(\"{text}\") }}\n");
        fs::write(dir.join("app.rt"), src).unwrap();
        let args = ["build", "app.rt", "--js", "--out-dir", "dist"];
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).args(extra).current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        fs::read_to_string(dir.join("dist/app.start.js")).unwrap()
    };
    assert!(!build("hola", &["--debug"]).contains("?v="));
    let first = build("hola", &[]);
    assert_eq!(first, build("hola", &[]));
    let changed = build("adiós", &[]);
    assert_ne!(first, changed);
    assert_eq!(changed.matches("?v=").count(), 2);
    let script = format!(
        r#"
import fs from "node:fs";
import {{ pathToFileURL }} from "node:url";
const asked = [];
globalThis.fetch = async (url) => {{
  asked.push(url.pathname.split("/").pop() + (/^\?v=\w+$/.test(url.search) ? "+v" : ""));
  const body = globalThis.missing ? null : fs.readFileSync(url);
  const r = new Response(body, {{ status: body ? 200 : 404, headers: {{ "Content-Type": "application/wasm" }} }});
  return Object.defineProperty(r, "url", {{ value: url.href }});
}};
const start = pathToFileURL({:?}).href;
await import(start);
globalThis.missing = true;
await import(start + "?otra").catch((e) => console.log(e.message.replace(/file:.*\/|=\w+/g, "")));
console.log(asked.join());
"#,
        dir.join("dist/app.start.js")
    );
    assert_eq!(run_node(&script), "adiós\nrt+: no se pudo descargar app.wasm?v (404)\napp.wasm+v,app.wasm+v");
}

/// Reducir el código para publicar no cambia lo que hace.
#[test]
fn e2e_release_shrinks_the_code() {
    let src = r#"module reducir
import "std/dom"

enum Forma { Circulo(float), Rect(float, float), Nada }

fn area(f: Forma) -> float {
    match f { Forma::Circulo(r) => r * r * 3.0, Forma::Rect(a, b) => a * b, Forma::Nada => 0.0 }
}
export fn uno(n: int) -> int { let a = n * 7
    let b = a - 3
    if b > 20 { b * a } else { a - b * 2 } }
export fn dos(n: int) -> int { let a = n > 20
    if a and n < 90 { 5 } else if a { 6 } else { 7 } }
export fn tres(x: int) -> int { let b = x > 20
    if b and x < 90 { 5 } else if b { 6 } else { 7 } }
export fn formas(n: int) -> float {
    let mut total = 0.0
    let mut i = 0
    while i < n {
        let f = if i % 3 == 0 { Forma::Circulo(2.0) } else if i % 3 == 1 { Forma::Rect(1.5, 4.0) } else { Forma::Nada }
        total = total + area(f)
        i = i + 1
    }
    total
}
export fn textos(n: int) -> str {
    let mut out = ""
    let mut i = 0
    while i < n {
        let mut j = 0
        while j < i {
            if (i + j) % 4 == 3 { out = "${out}${i}-${j};" }
            j = j + 1
        }
        i = i + 1
    }
    out
}
fn aplicar(xs: [int], f: fn(int) -> int) -> int {
    let mut suma = 0
    for x in xs { suma = suma + f(x) }
    suma
}
export fn cierres(k: int) -> int { aplicar([1, 2, 3], |x: int| x * k) - aplicar([4, 5], |x: int| x + k) }
"#;
    let dir = temp_dir("reducir");
    let calls = r#"
const e = m.exports, out = [];
for (const n of [-9, 0, 3, 4, 50]) out.push(e.uno(n), e.dos(n), e.tres(n), e.formas(n), m.readStr(e.textos(n % 12)), e.cierres(n));
let error = "";
try { e.uno(2000000000); } catch (err) { error = "se detuvo"; }
console.log(JSON.stringify([...out, error]));
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        let run = |release: bool| -> (String, usize, usize) {
            let options = CompileOptions { release, target, ..CompileOptions::default() };
            let out = rtplus::compile_source_with_options("reducir.rt", src, &options).unwrap();
            let name = format!("r{release}_{target:?}.mjs");
            let wasm_name = format!("a_{target:?}.wasm");
            fs::write(dir.join(&name), &out.js_bridge).unwrap();
            fs::write(dir.join(&wasm_name), &out.wasm_bytes).unwrap();
            let script = format!(
                "import fs from 'node:fs'; import {{ loadRtModule }} from {:?};\nconst m = await loadRtModule(fs.readFileSync({:?}));{calls}",
                dir.join(&name), dir.join(&wasm_name)
            );
            // Los imports que `std/dom` declara y nadie usa no llegan al programa.
            if target == Target::Wasm {
                assert!(!out.wat_text.contains("dom_create"));
            }
            (run_node(&script), out.wat_text.matches("\n  (func").count(), out.wasm_bytes.len())
        };
        let (debug, all, debug_bytes) = run(false);
        let (release, kept, release_bytes) = run(true);
        assert!(debug.contains("se detuvo"), "{target:?}: {debug}");
        assert_eq!(debug, release, "{target:?}");
        // `dos` y `tres` son iguales.
        assert!(kept < all, "{target:?}: {kept} de {all}");
        assert!(release_bytes < debug_bytes, "{target:?}: {release_bytes} de {debug_bytes}");
    }
}

/// Lo que `build` deja en la carpeta de salida no revela el código, salvo con `--debug`.
#[test]
fn e2e_build_publishes_no_debug_data() {
    let dir = temp_dir("publicar");
    fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[security]\ncsp = \"strict\"\n[build]\nentry = \"src/app.rt\"\nout_dir = \"dist\"\n";
    fs::write(dir.join("rt.toml"), toml).unwrap();
    fs::write(
        dir.join("src/app.rt"),
        "module app\nimport rt.console_log(m: str)\nfn total_secreto(n: int) -> int {\n    if n < 2 { n } else { total_secreto(n - 1) + total_secreto(n - 2) }\n}\nexport fn init() { console_log(\"${total_secreto(9)}\") }\n",
    )
    .unwrap();
    let build = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("build").args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    // Todo el contenido de una carpeta, como texto.
    let all = |folder: &str| -> String {
        let files = fs::read_dir(dir.join(folder)).unwrap();
        files.map(|f| String::from_utf8_lossy(&fs::read(f.unwrap().path()).unwrap()).into_owned()).collect()
    };
    let here = dir.to_string_lossy().into_owned();

    assert!(build(&["--js", "--debug", "--source-map"]).0);
    let debug = all("dist");
    assert!(debug.contains("total_secreto") && debug.contains("sourceMappingURL") && debug.contains("sourcesContent"));
    assert!(!debug.contains(&here), "el mapa no lleva la ruta del equipo");

    // El mapa que dejó la compilación anterior también se va.
    assert_eq!(build(&["--js", "--source-map"]), (true, String::new()));
    let public = all("dist");
    for secret in ["total_secreto", "app.rt", "sourceMappingURL", "sourcesContent", &here] {
        assert!(!public.contains(secret), "{secret}");
    }
    let map = fs::read_to_string(dir.join("logs/app.wasm.map")).unwrap();
    assert!(map.contains("total_secreto") && !map.contains(&here));

    fs::write(dir.join("rt.toml"), format!("{toml}release = false\n")).unwrap();
    let (ok, warning) = build(&["--js"]);
    assert!(ok && warning.contains("release = false"), "{warning}");

    // Un código se explica desde la carpeta del proyecto, y solo con el archivo de su versión.
    let errors: Vec<String> = fs::read_dir(dir.join("logs")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    let build_id = errors.iter().find_map(|n| n.strip_suffix(".errores.txt")).unwrap().rsplit('.').next().unwrap();
    let explain = |code: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["error", code]).current_dir(&dir).output().unwrap();
        String::from_utf8_lossy(&if out.status.success() { out.stdout } else { out.stderr }).into_owned()
    };
    assert!(explain(&format!("1-{}", build_id.to_lowercase())).starts_with("src/app.rt:4:") || explain(&format!("1-{build_id}")).starts_with("app.rt:4:"));
    assert!(explain(&format!("FFF-{build_id}")).contains("no tiene el error FFF"));
    assert!(explain("1-000000").contains("no están los errores de la compilación 000000"));
    assert!(explain("hola").contains("no es un código de error"));
    assert!(!all("dist").contains("total_secreto"));
    assert!(!build(&["--debug", "--release"]).0);

    // Sin el tipo `application/wasm` también carga, y un archivo que falta dice cuál es.
    let script = format!(
        r#"
import fs from "node:fs";
import {{ pathToFileURL }} from "node:url";
const {{ loadRtModule }} = await import(pathToFileURL({mjs:?}).href);
const bytes = fs.readFileSync({wasm:?});
const out = [];
for (const type of ["application/wasm", "application/octet-stream", null]) {{
  globalThis.fetch = async () => new Response(bytes, {{ headers: type ? {{ "Content-Type": type }} : {{}} }});
  const m = await loadRtModule("app.wasm", {{ console: {{ log: (t) => out.push(t) }} }});
  m.exports.init();
}}
globalThis.fetch = async () => new Response("", {{ status: 404 }});
await loadRtModule("app.wasm").catch((e) => out.push(e.message));
console.log(out.join("|"));
"#,
        mjs = dir.join("dist/app.mjs"),
        wasm = dir.join("dist/app.wasm"),
    );
    assert_eq!(run_node(&script), "34|34|34|rt+: no se pudo descargar app.wasm (404)");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn e2e_build_writes_the_start_script() {
    let dir = temp_dir("start_script");
    let src = |name: &str, body: &str| {
        fs::write(dir.join(name), format!("module m\nimport rt.console_log(m: str)\n{}", body)).unwrap()
    };
    let build = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["build", "--debug"]).args(args).current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    // Lo que escribe el programa al cargar su `.start.js`.
    let start = |file: &str| {
        run_node(&format!(
            "import {{ pathToFileURL }} from \"node:url\";\ntry {{ await import(pathToFileURL({:?}).href); }} catch (e) {{ console.log(e.message); }}",
            dir.join(file).to_string_lossy()
        ))
    };
    let init = "export fn init() { console_log(\"init\") }\n";
    let main = "export fn main() { console_log(\"main\") }\n";

    // Gana `init`; sin ella sirve `main`, que usaba la plantilla anterior.
    src("dos.rt", &format!("{}{}", main, init));
    build(&["dos.rt", "--js"]);
    assert_eq!(start("dos.start.js"), "init");
    build(&["dos.rt", "--js", "--out-dir", "sal", "-o", "sal/otro.wasm"]);
    assert_eq!(start("sal/dos.start.js"), "init");
    src("con_main.rt", &format!("{}export fn init(n: int) -> int {{ n }}\n", main));
    build(&["con_main.rt", "--js", "-o", "con_main.wasm"]);
    assert_eq!(start("con_main.start.js"), "main");

    // El nombre del archivo puede llevar signos que en una URL significan otra cosa.
    src("mi año #1 100%.rt", init);
    build(&["mi año #1 100%.rt", "--js"]);
    assert_eq!(start("mi año #1 100%.start.js"), "init");

    // Una biblioteca no lo recibe, pero uno anterior deja de llamar a lo que ya no existe.
    src("lib.rt", "export fn doble(n: int) -> int { n * 2 }\n");
    build(&["lib.rt", "--js"]);
    assert!(!dir.join("lib.start.js").exists());
    src("dos.rt", "export fn doble(n: int) -> int { n * 2 }\n");
    build(&["dos.rt", "--js"]);
    assert!(start("dos.start.js").contains("falta una función 'export fn init()'"));

    // Sin `--js` no hay puente que cargar, y con el `.wasm` en otra carpeta no se encontraría.
    src("sin.rt", init);
    build(&["sin.rt"]);
    assert!(!dir.join("sin.start.js").exists());
    fs::create_dir_all(dir.join("aparte")).unwrap();
    let text = build(&["sin.rt", "--js", "--out-dir", "js", "-o", "aparte/sin.wasm"]);
    assert!(text.contains("Aviso:") && !dir.join("js/sin.start.js").exists());

    // Lo que genera `dev` no cuenta como un cambio, aunque quede en la carpeta que sirve.
    fs::write(dir.join("index.html"), "<body></body>").unwrap();
    let server = DevServer::start(&dir, &["sin.rt", "--out-dir", "."]);
    assert!(server.reloads_after(|| src("sin.rt", main)));
    assert!(!server.reloads_after(|| ()));
    assert_eq!(start("sin.start.js"), "main");
    drop(server);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_dev_server_client_routes_and_live_reload() {
    let dir = temp_dir("dev_routes");
    let proj = rtplus::project::create_new_project(&dir, "rutas", "app").unwrap();
    fs::create_dir_all(proj.join("css")).unwrap();
    fs::write(proj.join("css/app.css"), "body {}").unwrap();
    fs::write(dir.join("secreto"), "fuera del proyecto").unwrap();
    let server = DevServer::start(&proj, &[]);

    let (status, body) = server.request("GET", "/productos?x=1");
    assert_eq!(status, 200);
    assert!(body.contains("id=\"app\"") && !body.contains("<base"));
    let (status, body) = server.request("GET", "/productos/7");
    assert_eq!(status, 200);
    assert!(body.contains("<head><base href=\"/\">"));

    for (method, path) in [
        ("GET", "/dist/falta.mjs"),
        ("GET", "/api/items"),
        ("POST", "/productos"),
    ] {
        assert_eq!(server.request(method, path).0, 404, "{} {}", method, path);
    }
    assert!(!server.request("GET", "/../secreto").1.contains("fuera del proyecto"));

    let edit = |rel: &str, extra: &str| {
        let p = proj.join(rel);
        let old = fs::read_to_string(&p).unwrap();
        fs::write(&p, old + extra).unwrap();
    };
    assert!(server.reloads_after(|| edit("index.html", "<!-- x -->")));
    assert!(server.reloads_after(|| edit("css/app.css", "p {}")));
    assert!(server.reloads_after(|| edit("src/main.rt", "\nexport fn nueva() -> i32 { 7 }\n")));
    assert!(
        String::from_utf8_lossy(&fs::read(proj.join("dist/main.wasm")).unwrap()).contains("nueva")
    );
    drop(server);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn e2e_wasm_gc_examples_and_dom_without_closures_validate() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = temp_dir("wasm_gc_examples");

    // Sin clausuras: los helpers `__rt_invoke_*` igual necesitan una tabla declarada.
    let no_closures = dir.join("no_closures.rt");
    fs::write(
        &no_closures,
        r#"module no_closures
import "std/dom"

export fn paint(h: int) {
    cmd_begin()
    cmd_set_text(h, "hola")
    cmd_set_attr(h, "data-n", "7")
    cmd_flush()
}
"#,
    )
    .unwrap();

    let inputs = [
        root.join("examples/counter/counter.rt"),
        root.join("examples/math/math.rt"),
        root.join("examples/tasks/tasks.rt"),
        root.join("examples/studio/studio.rt"),
        root.join("examples/shop/shop.rt"),
        root.join("tests/fixtures/v0/counter.rt"),
        no_closures.clone(),
    ];
    for input in &inputs {
        let opts = CompileOptions {
            target: Target::WasmGc,
            ..CompileOptions::default()
        };
        let out = rtplus::compile_file_with_options(input, &opts)
            .unwrap_or_else(|_| panic!("compilar {} con wasm-gc", input.display()));
        let stem = input.file_stem().unwrap().to_string_lossy();
        let wasm_path = dir.join(format!("{}.wasm", stem));
        fs::write(&wasm_path, &out.wasm_bytes).unwrap();
        fs::write(dir.join(format!("{}.mjs", stem)), &out.js_bridge).unwrap();
        // El constructor lanza el error de V8, más útil que `validate`.
        let script = format!(
            r#"
import fs from "node:fs";
new WebAssembly.Module(fs.readFileSync({:?}));
console.log("VALID");
"#,
            wasm_path.to_string_lossy()
        );
        assert_eq!(run_node(&script), "VALID", "{}", input.display());
    }

    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
import {{ createRtImports }} from {mjs:?};

const el = {{ textContent: "", attrs: {{}}, setAttribute(k, v) {{ this.attrs[k] = v; }} }};
let instance = null;
const imports = createRtImports(() => instance, {{ document: {{ createElement: () => el }} }});
({{ instance }} = await WebAssembly.instantiate(fs.readFileSync({wasm:?}), imports));
const h = imports.rt.dom_create(0);
instance.exports.paint(h);
assert.equal(el.textContent, "hola");
assert.equal(el.attrs["data-n"], "7");
console.log("PAINT_OK");
"#,
        mjs = dir.join("no_closures.mjs").to_string_lossy(),
        wasm = dir.join("no_closures.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&script), "PAINT_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_std_app_model_update_view_in_both_targets() {
    // Mini DOM suficiente para `std/ui` (crear, insertar, quitar y disparar eventos).
    const DOM: &str = r#"
class El {
  constructor(t) { this.tag = t; this.kids = []; this.on = {}; this.attrs = {}; this.value = ""; this.textContent = ""; }
  appendChild(c) { this.insertBefore(c, null); }
  insertBefore(c, r) { c.remove(); c.parent = this; const i = r ? this.kids.indexOf(r) : -1; i < 0 ? this.kids.push(c) : this.kids.splice(i, 0, c); }
  remove() { if (this.parent) { this.parent.kids = this.parent.kids.filter(k => k !== this); this.parent = null; } }
  setAttribute(k, v) { this.attrs[k] = v; }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(k, f) { (this.on[k] ??= []).push(f); }
  fire(k, ev = {}) { for (const f of this.on[k] ?? []) f(ev); }
  all(cls, out = []) { if ((this.attrs.class ?? "").split(" ").includes(cls)) out.push(this); for (const k of this.kids) k.all(cls, out); return out; }
}
const store = new Map();
const mount = async (mjs, wasm) => {
  const { loadRtModule } = await import((await import("node:url")).pathToFileURL(mjs).href);
  const root = new El("root");
  const mod = await loadRtModule(new Uint8Array(fs.readFileSync(wasm)), {
    document: { querySelector: () => root, createElement: (t) => new El(t) },
    localStorage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) },
  });
  mod.exports.init();
  return { root, mod };
};
"#;
    // `effect` puede enviar mensajes, y `init` puede usar el `send` devuelto.
    let fx_src = r##"
module fx
import "std/app"

enum Msg { Inc, Double }

fn update(n: int, msg: Msg) -> int {
    match msg {
        Msg::Inc => n + 1,
        Msg::Double => n * 2,
    }
}

fn view(n: int, _send: fn(Msg)) -> VNode {
    ui_leaf("p", "count", int_to_str(n))
}

fn effect(n: int, msg: Msg, send: fn(Msg)) {
    match msg {
        Msg::Inc => if n < 10 { send(Msg::Double) },
        Msg::Double => {},
    }
}

export fn init() {
    let send = app_run_fx("#root", 3, update, view, effect)
    send(Msg::Inc)
    app_run("#root", 100, update, view)
}
"##;
    // Funciones globales llamadas `update`, `view` y `effect` no deben colarse en el runtime.
    let names_src = r##"
module names
import "std/app"

enum Msg { Inc }

fn update(n: int, _m: Msg) -> int { n + 100 }
fn view(_n: int, _s: fn(Msg)) -> VNode { ui_leaf("p", "count", "global") }
fn effect(_n: int, _m: Msg, _s: fn(Msg)) { panic("effect global") }
fn my_update(n: int, _m: Msg) -> int { n + 1 }
fn my_view(n: int, _s: fn(Msg)) -> VNode { ui_leaf("p", "count", "mine ${n}") }

export fn init() {
    let send = app_run("#root", 0, my_update, my_view)
    send(Msg::Inc)
}
"##;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    for (tag, target) in [("wasm", Target::Wasm), ("wasm_gc", Target::WasmGc)] {
        let dir = temp_dir(&format!("std_app_{}", tag));
        let fx_path = dir.join("fx.rt");
        fs::write(&fx_path, fx_src).unwrap();
        let names_path = dir.join("names.rt");
        fs::write(&names_path, names_src).unwrap();
        for input in [root.join("examples/notes/notes.rt"), fx_path.clone(), names_path] {
            let opts = CompileOptions {
                target,
                ..CompileOptions::default()
            };
            let out = rtplus::compile_file_with_options(&input, &opts)
                .unwrap_or_else(|_| panic!("compilar {} ({})", input.display(), tag));
            let stem = input.file_stem().unwrap().to_string_lossy();
            fs::write(dir.join(format!("{}.wasm", stem)), &out.wasm_bytes).unwrap();
            fs::write(dir.join(format!("{}.mjs", stem)), &out.js_bridge).unwrap();
        }

        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
{dom}
const dir = {dir:?};
const open = () => mount(dir + "/notes.mjs", dir + "/notes.wasm");
let {{ root }} = await open();
const texts = () => root.all("toggle").map((e) => e.textContent);
const status = () => root.all("status")[0].textContent;
const add = (t) => {{ const i = root.all("draft")[0]; i.value = t; i.fire("input"); root.all("add-form")[0].fire("submit"); }};

add("uno"); add("  "); add("dos"); add("piñata €"); 
assert.deepEqual(texts(), ["uno", "dos", "piñata €"]);
assert.equal(root.all("draft")[0].value, "", "el borrador se limpia");
assert.equal(status(), "Pendientes: 3");
const last = root.all("note")[2];
root.all("toggle")[2].fire("click");
assert.equal(status(), "Pendientes: 2");
root.all("remove")[0].fire("click");
assert.deepEqual(texts(), ["dos", "piñata €"]);
assert.equal(root.all("note")[1], last, "ui_keyed conserva el nodo DOM");

({{ root }} = await open());
assert.deepEqual(texts(), ["dos", "piñata €"], "se restaura desde localStorage");
assert.equal(root.all("done").length, 1);

const fx = await mount(dir + "/fx.mjs", dir + "/fx.wasm");
assert.deepEqual(fx.root.all("count").map((e) => e.textContent), ["8", "100"], "(3+1)*2 y app independiente");
const names = await mount(dir + "/names.mjs", dir + "/names.wasm");
assert.deepEqual(names.root.all("count").map((e) => e.textContent), ["mine 1"]);
console.log("APP_OK");
"#,
            dom = DOM,
            dir = dir.to_string_lossy()
        );
        assert_eq!(run_node(&script), "APP_OK", "{}", tag);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn e2e_tail_calls_do_not_grow_the_stack_in_both_targets() {
    // Un caso por cada forma de posición de cola.
    let src = r#"
module tail

enum L { Nil, Cons(int, L) }

mut hits: int = 0

fn count(n: int, acc: int) -> int {
    if n == 0 { acc } else { count(n - 1, acc + 1) }
}
fn is_even(n: int) -> bool { if n == 0 { true } else { is_odd(n - 1) } }
fn is_odd(n: int) -> bool { if n == 0 { false } else { is_even(n - 1) } }

fn build(n: int, l: L) -> L { if n == 0 { l } else { build(n - 1, L::Cons(n, l)) } }
fn size(l: L, acc: int) -> int {
    match l {
        L::Nil => acc,
        L::Cons(_, rest) => size(rest, acc + 1),
    }
}

fn early(n: int) -> int {
    while true {
        if n > 0 { return early(n - 1) }
        break
    }
    7
}

fn all_down(n: int) -> bool { n == 0 or (n > 0 and all_down(n - 1)) }

fn tick(n: int) {
    if n > 0 {
        hits = hits + 1
        tick(n - 1)
    }
}

// Llamada indirecta: `go` viaja como valor y `step` la invoca.
fn step(n: int, k: fn(int) -> int) -> int { if n == 0 { 42 } else { k(n - 1) } }
fn go(n: int) -> int { step(n, go) }

fn down<T>(x: T, n: int) -> T { if n == 0 { x } else { down(x, n - 1) } }

export fn t_count(n: int) -> int { count(n, 0) }
export fn t_mutual(n: int) -> bool { is_even(n) }
export fn t_match(n: int) -> int { size(build(n, L::Nil), 0) }
export fn t_return(n: int) -> int { early(n) }
export fn t_logic(n: int) -> bool { all_down(n) }
export fn t_void(n: int) -> int {
    hits = 0
    tick(n)
    hits
}
export fn t_closure(n: int) -> int { go(n) }
export fn t_generic(n: int) -> int { down(5, n) }

fn deep(n: int) -> int { if n == 0 { 0 } else { 1 + deep(n - 1) } }
export fn t_not_tail(n: int) -> int { deep(n) }
"#;

    for (tag, target) in [("wasm", Target::Wasm), ("wasm_gc", Target::WasmGc)] {
        for tail_calls in [true, false] {
            let opts = CompileOptions {
                target,
                tail_calls,
                ..CompileOptions::default()
            };
            let out = rtplus::compile_source_with_options("tail.rt", src, &opts)
                .unwrap_or_else(|e| panic!("compilar tail.rt ({}): {}", tag, e));
            assert_eq!(out.wat_text.contains("return_call"), tail_calls);
            let indirect_tail = if target == Target::WasmGc { "return_call_ref" } else { "return_call_indirect" };
            assert_eq!(out.wat_text.contains(indirect_tail), tail_calls);

            let dir = temp_dir(&format!("tail_{}_{}", tag, tail_calls));
            let wasm_path = dir.join("tail.wasm");
            fs::write(&wasm_path, &out.wasm_bytes).unwrap();
            fs::write(dir.join("tail.mjs"), &out.js_bridge).unwrap();
            let script = format!(
                r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const load = async () => (await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})))).exports;
const N = 1_000_000;
const cases = [
  ["t_count", N], ["t_mutual", 1], ["t_match", N], ["t_return", 7],
  ["t_logic", 1], ["t_void", N], ["t_closure", 42], ["t_generic", 5],
];
if ({tail}) {{
  for (const [name, want] of cases) assert.equal((await load())[name](N), want, name);
}} else {{
  for (const [name, want] of cases) assert.equal((await load())[name](10), name.match(/count|match|void/) ? 10 : want, name);
  const e = await load();
  assert.throws(() => e.t_count(N), RangeError);
}}
const e = await load();
assert.equal(e.t_not_tail(100), 100);
assert.throws(() => e.t_not_tail(N), RangeError);
console.log("TAIL_OK");
"#,
                mjs = dir.join("tail.mjs").to_string_lossy(),
                wasm = wasm_path.to_string_lossy(),
                tail = tail_calls
            );
            assert_eq!(run_node(&script), "TAIL_OK", "{} tail={}", tag, tail_calls);
            let _ = fs::remove_dir_all(&dir);
        }
    }
}

#[test]
fn e2e_local_names_shadow_global_and_module_symbols_in_both_targets() {
    let dir = temp_dir("shadowing");
    fs::write(
        dir.join("lib.rt"),
        r#"
pub mut total: int = 0

fn twice(_x: int) -> int { 1000 }

pub fn apply(twice: fn(int) -> int) -> int { twice(1) }
pub fn local_value() -> int {
    let twice = 5
    twice
}
pub fn loop_and_match() -> int {
    let mut sum = 0
    for twice in [1, 2] { sum = sum + twice }
    match Some(3) {
        Some(twice) => sum + twice,
        None => 0,
    }
}
pub fn add_total() -> int {
    total = total + 1
    total
}
pub fn lambda_param() -> int { apply(|twice: int| twice + 4) }
"#,
    )
    .unwrap();
    let main_path = dir.join("main.rt");
    fs::write(
        &main_path,
        r#"
module main
import "std/list"
import "./lib.rt" as lib

struct Box { val: int }

fn f(_x: int) -> int { 1000 }
fn pred(_x: int) -> bool { false }
fn apply_f(f: fn(int) -> int) -> int { f(1) }

export fn param() -> int { apply_f(|n: int| n + 1) }
export fn let_bound() -> int {
    let f = |n: int| n + 2
    f(1)
}
export fn captured() -> int {
    let f = |n: int| n + 3
    let g = || f(1)
    g()
}
// Una local que no es función no oculta a la función global.
export fn not_a_fn() -> int {
    let f = 5
    f(f)
}
export fn std_list() -> int {
    len(list_filter(list_map([1, 2, 3], |n: int| -> int { n * 2 }), |n: int| -> bool { n > 2 }))
}
export fn module_param() -> int { lib.apply(|n: int| n * 7) }
export fn module_value() -> int { lib.local_value() }
export fn module_binds() -> int { lib.loop_and_match() }
export fn module_assign() -> int { lib.add_total() }
export fn module_lambda() -> int { lib.lambda_param() }
export fn alias_name_as_local() -> int {
    let lib = Box { val: 9 }
    lib.val
}
"#,
    )
    .unwrap();

    for target in [Target::Wasm, Target::WasmGc] {
        let opts = CompileOptions {
            target,
            ..CompileOptions::default()
        };
        let out = rtplus::compile_file_with_options(&main_path, &opts)
            .unwrap_or_else(|e| panic!("compilar main.rt: {}", e));
        let wasm_path = dir.join("main.wasm");
        fs::write(&wasm_path, &out.wasm_bytes).unwrap();
        fs::write(dir.join("main.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const e = (await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})))).exports;
const want = {{
  param: 2, let_bound: 3, captured: 4, not_a_fn: 1000, std_list: 2,
  module_param: 7, module_value: 5, module_binds: 6, module_assign: 1,
  module_lambda: 5, alias_name_as_local: 9,
}};
for (const [name, value] of Object.entries(want)) assert.equal(e[name](), value, name);
console.log("SHADOW_OK");
"#,
            mjs = dir.join("main.mjs").to_string_lossy(),
            wasm = wasm_path.to_string_lossy()
        );
        assert_eq!(run_node(&script), "SHADOW_OK");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_global_lists_are_independent_and_int_limits() {
    let src = r#"
module limits
import "std/json"

struct P { v: int }

mut xs: [int] = []
mut ys: [int] = []
mut ps: [P] = []
mut names: [str] = []
const fixed: [int] = []

export fn lists() -> int {
    push(xs, 1)
    push(xs, 2)
    push(ps, P { v: 3 })
    push(fixed, 4)
    len(ys) * 1000 + len(names) * 100 + len(xs) * 10 + len(ps)
}

fn parsed(t: str) -> str {
    match str_to_int(t) {
        Some(v) => int_to_str(v),
        None => "none",
    }
}

fn json(t: str) -> str {
    match json_parse(t) {
        Ok(v) => json_stringify(v),
        Err(e) => e,
    }
}

test "str_to_int en los limites de int" {
    assert(parsed("2147483647") == "2147483647", "max")
    assert(parsed("2147483648") == "none", "max + 1")
    assert(parsed("-2147483648") == "-2147483648", "min")
    assert(parsed("-2147483649") == "none", "min - 1")
    assert(parsed("4294967297") == "none", "no da la vuelta")
    assert(parsed("1790000000000") == "none", "milisegundos")
    assert(parsed("0000000000042") == "42", "ceros a la izquierda")
}

export fn t_int() -> bool {
    parsed("2147483647") == "2147483647" and parsed("2147483648") == "none"
        and parsed("-2147483648") == "-2147483648" and parsed("-2147483649") == "none"
        and parsed("4294967297") == "none" and parsed("0000000000042") == "42"
}
export fn t_json() -> bool {
    json("[2147483647]") == "[2147483647]" and json("{\"id\":4294967297}") == "{\"id\":4294967297}"
        and str_contains(json("[9223372036854775808]"), "fuera de rango")
}
"#;

    for (tag, target) in [("wasm", Target::Wasm), ("wasm_gc", Target::WasmGc)] {
        let opts = CompileOptions {
            target,
            ..CompileOptions::default()
        };
        let out = rtplus::compile_source_with_options("limits.rt", src, &opts)
            .unwrap_or_else(|e| panic!("compilar limits.rt ({}): {}", tag, e));
        let dir = temp_dir(&format!("limits_{}", tag));
        fs::write(dir.join("l.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("l.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const e = (await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})))).exports;
assert.equal(e.lists(), 21, "cada lista global es independiente");
assert.equal(e.t_int(), 1, "str_to_int");
assert.equal(e.t_json(), 1, "json_parse");
console.log("LIMITS_OK");
"#,
            mjs = dir.join("l.mjs").to_string_lossy(),
            wasm = dir.join("l.wasm").to_string_lossy()
        );
        assert_eq!(run_node(&script), "LIMITS_OK", "{}", tag);
        let _ = fs::remove_dir_all(&dir);
    }

    // Un literal fuera de rango en un patrón de `match` también es un error.
    let bad = "module b\nexport fn h(x: int) -> int { match x { 4294967297 => 1, _ => 0, } }\n";
    let err = rtplus::compile_source("bad.rt", bad).err().expect("debe fallar");
    assert!(err.contains("fuera de rango"), "{}", err);
}

#[test]
fn e2e_fmt_write_keeps_comments_and_meaning() {
    let src = "// uno\nmodule f\n/* dos */\nexport fn g(a:int)->int{\n// tres\n(a+1)*2 // cuatro\n}\n";
    let dir = temp_dir("fmt_write");
    let path = dir.join("f.rt");
    fs::write(&path, src).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("fmt")
        .arg(&path)
        .arg("--write")
        .status()
        .expect("rtplus fmt");
    assert!(status.success());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "// uno\nmodule f\n/* dos */\nexport fn g(a: int) -> int {\n    // tres\n    (a + 1) * 2 // cuatro\n}\n"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_equality_set_at_dead_lambdas_and_diverging_branches_in_both_targets() {
    let src = r#"
module fixes

enum F { Todas, Hechas, N(int, str) }
enum L { Nil, C(int, L) }
struct P { x: int, y: float, n: str }
struct V { ps: [P], o: Option<P> }

mut xs: [int] = []

fn p(x: int) -> P { P { x: x, y: 1.5, n: "n${x}" } }
fn v(x: int) -> V { V { ps: [p(1), p(x)], o: Some(p(3)) } }
fn mk(n: int, l: L) -> L { if n == 0 { l } else { mk(n - 1, L::C(n, l)) } }
fn has<T>(ts: [T], t: T) -> bool {
    for x in ts { if x == t { return true } }
    false
}
fn div(n: int) -> Result<int, str> { if n > 0 { Ok(n) } else { Err("m" + "al") } }

export fn eq_enum() -> bool {
    let f = F::Todas
    f == F::Todas and not (f != F::Todas) and f != F::Hechas
        and F::N(1, "a" + "b") == F::N(1, "ab") and F::N(1, "a") != F::N(1, "b")
        and mk(5000, L::Nil) == mk(5000, L::Nil) and mk(3, L::Nil) != mk(4, L::Nil)
}
export fn eq_data() -> bool {
    let o: Option<int> = Some(3)
    v(2) == v(2) and v(2) != v(4) and (1, "a") == (1, "a") and (1, "a") != (1, "b")
        and [1, 2] == [1, 2] and [1, 2] != [1, 2, 3] and [1.5] != [2.5]
        and o == Some(3) and o != None and div(0) == Err("mal") and div(1) != div(2)
        and has([p(1), p(2)], p(2)) and not has([p(1)], p(2))
}

fn grow(ys: [int]) -> int {
    let mut i = 0
    while i < 10 { push(ys, 5)
        i = i + 1 }
    9
}
export fn set_grow() -> int {
    let ys = [1, 2]
    set_at(ys, 0, grow(ys))
    ys[0]
}
export fn set_out(i: int) { set_at([1, 2], i, 7) }

fn ap(f: fn(int) -> int) -> int { f(1) }
fn dead() -> int { ap(|x: int| -> int { x + 100 }) }
export fn lambdas() -> int { ap(|x: int| -> int { x + 18 }) }

fn drop_last() { pop(xs) }
export fn void_tail() -> int {
    push(xs, 1)
    push(xs, 2)
    drop_last()
    len(xs)
}

fn both(a: int) -> int { if a > 0 { return 1 } else { return 2 } }
fn arm(o: Option<int>) -> int {
    let r = match o { None => { return 9 }, Some(x) => x }
    r
}
fn never_local(a: bool) -> float {
    if a { let x = { return 1.5 }
        let z = 3.0
        return z }
    let w = 5.5
    w
}
export fn diverge() -> int {
    both(1) * 1000 + both(0) * 100 + arm(None) * 10 + (never_local(true) + never_local(false)) as int
}
"#;
    for (tag, target) in [("wasm", Target::Wasm), ("wasm_gc", Target::WasmGc)] {
        for release in [false, true] {
            let opts = CompileOptions {
                target,
                release,
                ..CompileOptions::default()
            };
            let out = rtplus::compile_source_with_options("fixes.rt", src, &opts)
                .unwrap_or_else(|e| panic!("compilar fixes.rt ({}): {}", tag, e));
            let dir = temp_dir(&format!("fixes_{}_{}", tag, release));
            fs::write(dir.join("f.wasm"), &out.wasm_bytes).unwrap();
            fs::write(dir.join("f.mjs"), &out.js_bridge).unwrap();
            let script = format!(
                r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const e = (await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ console: {{ error() {{}}, log() {{}} }} }})).exports;
assert.equal(e.eq_enum(), 1, "enums por contenido");
assert.equal(e.eq_data(), 1, "datos por contenido");
assert.equal(e.set_grow(), 9, "set_at tras reubicar la lista");
assert.equal(e.lambdas(), 19, "tabla reindexada");
assert.equal(e.void_tail(), 1, "valor descartado al integrar");
assert.equal(e.diverge(), 1297, "ramas que terminan en return");
if (!{release} || {tag:?} === "wasm") for (const i of [2, -1]) assert.throws(() => e.set_out(i), /se detuvo(: código| en fixes.rt:)/, "set_at " + i);
console.log("FIXES_OK");
"#,
                mjs = dir.join("f.mjs").to_string_lossy(),
                wasm = dir.join("f.wasm").to_string_lossy(),
            );
            assert_eq!(run_node(&script), "FIXES_OK", "{} release={}", tag, release);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    let bad = "module b\nstruct Q { f: fn(int) -> int }\nexport fn t(a: int) -> bool { let q = Q { f: |x: int| -> int { x + a } }\n q == q }\n";
    let err = rtplus::compile_source("bad.rt", bad).err().expect("debe fallar");
    assert!(err.contains("contienen funciones"), "{}", err);
}

#[test]
fn e2e_ui_keyed_keeps_focus_and_only_moves_what_changed() {
    let src = r##"
module focus
import "std/dom"
import "std/ui"

mut mounted: Option<MountedNode> = None

fn show(keys: [str]) {
    let children: [VNode] = []
    for k in keys {
        push(children, ui_keyed(k, ui_input(k, "", "", |_s: str| {}, |_k: str| {})))
    }
    mounted = Some(ui_render(dom_query("#root"), mounted, ui_el("main", "", children)))
}

export fn abc() { show(["a", "b", "c"]) }
export fn xabc() { show(["x", "a", "b", "c"]) }
export fn bca() { show(["b", "c", "a"]) }
"##;
    let compiled = rtplus::compile_source("focus.rt", src).expect("compilar focus");
    let dir = temp_dir("ui_focus");
    fs::write(dir.join("f.wasm"), &compiled.wasm_bytes).unwrap();
    fs::write(dir.join("f.mjs"), &compiled.js_bridge).unwrap();
    let script = format!(
        r##"
import assert from "node:assert/strict";
// Como el navegador: insertar un nodo que ya está en la página le quita el foco.
const doc = {{ activeElement: null, moves: 0, querySelector: () => root, createElement: (t) => el(t) }};
const el = (tag) => ({{
  tag, attrs: {{}}, children: [], parent: null,
  contains(n) {{ return n === this || this.children.some((c) => c.contains(n)); }},
  focus() {{ doc.activeElement = this; }},
  addEventListener() {{}},
  detach(c) {{
    if (!c.parent) return;
    doc.moves++;
    if (c.contains(doc.activeElement)) doc.activeElement = null;
    c.parent.children.splice(c.parent.children.indexOf(c), 1);
  }},
  appendChild(c) {{ this.detach(c); c.parent = this; this.children.push(c); }},
  insertBefore(c, r) {{ this.detach(c); c.parent = this; this.children.splice(this.children.indexOf(r), 0, c); }},
  remove() {{ this.parent?.children.splice(this.parent.children.indexOf(this), 1); this.parent = null; }},
  setAttribute(k, v) {{ this.attrs[k] = v; }},
}});
const root = el("div");
globalThis.document = doc;
const {{ loadRtModule }} = await import({mjs:?});
const app = (await loadRtModule({wasm:?}, {{ document: doc }})).exports;
const order = () => root.children[0].children.map((c) => c.attrs.class).join("");
app.abc();
const [a] = root.children[0].children;
a.focus();
app.abc();
app.xabc();
assert.equal(order(), "xabc");
assert.equal(doc.moves, 0, "lo que ya está en orden no se mueve");
assert.equal(doc.activeElement, a);
app.bca();
assert.equal(order(), "bca");
assert.equal(doc.activeElement, a, "el foco vuelve si se mueve su nodo");
app.abc();
assert.equal(order(), "abc");
assert.equal(doc.activeElement, a);
console.log("FOCUS_OK");
"##,
        mjs = dir.join("f.mjs").to_string_lossy(),
        wasm = dir.join("f.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&script), "FOCUS_OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_import_aliases_are_per_file_and_modules_load_once() {
    let dir = temp_dir("aliases");
    let files = [
        // `u` es x.rt aquí e y.rt en b.rt; store.rt se importa con dos alias y sin alias.
        ("main.rt", "module main\nimport \"./x.rt\" as u\nimport \"./b.rt\" as b\nimport \"./store.rt\" as st\nimport \"./plain.rt\"\n\
          export fn who() -> int { u.f() * 10 + b.g() }\n\
          export fn count() -> int {\n    st.bump()\n    b.bump()\n    plain_bump()\n    st.get()\n}\n\
          export fn types() -> int { st.value(b.make()) }\n\
          test \"main\" { assert(who() == 12, \"alias\") }\n"),
        ("x.rt", "module x\npub fn f() -> int { 1 }\n"),
        ("y.rt", "module y\nfn dos() -> int { 2 }\npub fn f() -> int { dos() }\ntest \"y\" { assert(dos() == 2, \"privada\") }\n"),
        ("b.rt", "module b\nimport \"./y.rt\" as u\nimport \"./store.rt\" as s\n\
          pub fn g() -> int { u.f() }\npub fn bump() { s.bump() }\npub fn make() -> s.P { s.P { v: 5 } }\n"),
        ("store.rt", "module store\npub struct P { v: int }\nmut n: int = 0\n\
          pub fn bump() { n = n + 1 }\npub fn get() -> int { n }\npub fn value(p: P) -> int { p.v }\n"),
        ("plain.rt", "module plain\nimport \"./store.rt\"\nfn plain_bump() { bump() }\n"),
        ("leak.rt", "module leak\nimport \"./b.rt\" as b\nexport fn t() -> int { u.f() + b.g() }\n"),
        ("twice.rt", "module twice\nimport \"./x.rt\" as a\nimport \"./y.rt\" as a\nexport fn t() -> int { a.f() }\n"),
        ("private.rt", "module private\nimport \"./y.rt\" as y\nexport fn t() -> int { y.dos() }\n"),
    ];
    for (name, src) in files {
        fs::write(dir.join(name), src).unwrap();
    }
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = CompileOptions {
            target,
            ..CompileOptions::default()
        };
        let out = rtplus::compile_file_with_options(&dir.join("main.rt"), &opts)
            .unwrap_or_else(|e| panic!("compilar main.rt: {}", e));
        fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ instance }} = await WebAssembly.instantiate(fs.readFileSync({wasm:?}), {{}});
const e = instance.exports;
assert.equal(e.who(), 12, "cada archivo usa su alias");
assert.equal(e.count(), 3, "un solo estado");
assert.equal(e.types(), 5, "un solo tipo");
console.log("ALIAS_OK");
"#,
            wasm = dir.join("m.wasm").to_string_lossy()
        );
        assert_eq!(run_node(&script), "ALIAS_OK");
    }
    for (file, expected) in [
        ("leak.rt", "'u'"),
        ("twice.rt", "ya se usa para otro módulo"),
        ("private.rt", "privado"),
    ] {
        let err = rtplus::compile_file_with_options(&dir.join(file), &CompileOptions::default())
            .err()
            .unwrap_or_else(|| panic!("{} debe fallar", file));
        assert!(err.contains(expected), "{}: {}", file, err);
    }
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("test")
        .arg(dir.join("main.rt"))
        .output()
        .expect("rtplus test");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && text.contains("2 pasaron"), "{}", text);
    let _ = fs::remove_dir_all(&dir);
}

/// Compila `src` en los dos targets y ejecuta `checks` con `e` (exports), `m` (módulo),
/// `str` (lee un texto) y `assert` disponibles. `env` son las opciones de `loadRtModule`.
fn check_in_both_targets(tag: &str, src: &str, env: &str, checks: &str) {
    for target in [Target::Wasm, Target::WasmGc] {
        check_with_options(tag, src, &CompileOptions { target, ..CompileOptions::default() }, env, checks);
    }
}

fn check_with_options(tag: &str, src: &str, opts: &CompileOptions, env: &str, checks: &str) {
    let dir = temp_dir(tag);
    let out = rtplus::compile_source_with_options("m.rt", src, opts)
        .unwrap_or_else(|e| panic!("compilar {} ({:?}): {}", tag, opts, e));
    fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("m.mjs"), &out.js_bridge).unwrap();
    // Publicado, el puente no carga rutas de archivo.
    let wasm = dir.join("m.wasm");
    let source = if opts.release {
        format!("(await import(\"node:fs\")).readFileSync({:?})", wasm.to_string_lossy())
    } else {
        format!("{:?}", wasm.to_string_lossy())
    };
    let script = format!(
        r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs:?};
{env}
const m = await loadRtModule({source}, env);
const e = m.exports, str = (p) => m.readStr(p);
{checks}
console.log("OK");
process.exit(0);
"#,
        mjs = dir.join("m.mjs").to_string_lossy(),
    );
    assert_eq!(run_node(&script), "OK", "{} ({:?})", tag, opts);
    let _ = fs::remove_dir_all(&dir);
}

fn expect_compile_error(src: &str, expected: &str) {
    let err = rtplus::compile_source("m.rt", src)
        .err()
        .unwrap_or_else(|| panic!("debe fallar: {}", src));
    assert!(err.contains(expected), "{}\n{}", src, err);
}

#[test]
fn e2e_lambda_returns_i64_match_comparisons_and_nested_exhaustiveness() {
    let src = r#"
module m
import "std/list"

enum E { A(Option<int>), B }
enum P { P(bool, Option<bool>) }
struct Box<T> { v: T }

fn comp<A, B, C>(a: A, f: fn(A) -> B, g: fn(B) -> C) -> C { g(f(a)) }
fn dup<T>(xs: [T]) -> [(T, T)] { list_map(xs, |v: T| (v, v)) }
fn two(p: bool, q: bool) -> int { (if p { 10 } else { 0 }) + (if q { 1 } else { 0 }) }
fn id<T>(x: T) -> T { x }

export fn floats() -> float { list_map([2], |x: int| (x as float) * 2.5)[0] }
export fn texts() -> str { list_map([2], |x: int| "${x}-x")[0] }
export fn early() -> float {
    let ys = list_map([1, 5], |x: int| {
        if x > 3 { return 2.5 }
        4.5
    })
    ys[0] + ys[1]
}
export fn chained() -> int { comp(4, |x: int| x as float + 0.5, |y: float| (y * 4.0) as int + 3) }
export fn in_generic() -> int { len(dup(["a", "b"])) }

export fn big(x: i64) -> int { match x { 5000000000i64 => 20, 1i64 => 1, _ => 0 } }
export fn big_nested(x: i64) -> int { match Some(x) { Some(7) => 9, Some(_) => 1, None => 0 } }

export fn compare(a: int, b: int, c: int) -> int {
    if (a < b) and c > (a) { two(a < b, c > (a)) } else { 0 - 1 }
}
export fn explicit() -> int { id<int>(1) + id < int > (2) + Box<int> { v: 3 }.v + id < Box<int> > (Box<int> { v: 4 }).v }

fn e(x: E) -> int { match x { E::A(Some(n)) => n, E::A(None) => 20, E::B => 3 } }
fn p(x: P) -> int {
    match x { P::P(true, _) => 1, P::P(false, Some(true)) => 2, P::P(_, None) => 3, P::P(_, Some(false)) => 4 }
}
export fn nested() -> int { e(E::A(Some(100))) + e(E::A(None)) + e(E::B) }
export fn columns() -> int {
    p(P::P(true, None)) * 1000 + p(P::P(false, Some(true))) * 100 + p(P::P(false, None)) * 10 + p(P::P(false, Some(false)))
}
"#;
    check_in_both_targets(
        "lang",
        src,
        "const env = {};",
        r#"
assert.equal(e.floats(), 5);
assert.equal(str(e.texts()), "2-x");
assert.equal(e.early(), 7);
assert.equal(e.chained(), 21);
assert.equal(e.in_generic(), 2);
assert.deepEqual([5000000000n, 705032704n, 1n, 4294967297n].map((x) => e.big(x)), [20, 0, 1, 0]);
assert.deepEqual([7n, 4294967303n].map((x) => e.big_nested(x)), [9, 1]);
assert.equal(e.compare(1, 2, 3), 11);
assert.equal(e.explicit(), 10);
assert.equal(e.nested(), 123);
assert.equal(e.columns(), 1234);
"#,
    );

    expect_compile_error(
        "module m\nimport \"std/list\"\nexport fn t() -> int { len(list_map([2], |x: int| -> int { 2.5 })) }",
        "la función anónima devuelve 'float'",
    );
    for arms in ["Some(3) => 1, None => 2", "Some(_) => 1"] {
        let src = format!("module m\nexport fn t() -> int {{ match Some(3) {{ {} }} }}", arms);
        expect_compile_error(&src, "no es exhaustivo");
    }
    for src in [
        "module m\nstruct B<T> { v: T }\nfn f<T>(x: T, n: int) -> int { if n == 0 { 0 } else { f(B { v: x }, n - 1) } }\nexport fn t() -> int { f(1, 3) }",
        "module m\nstruct N<T> { next: Option<N<N<T> > > }\nexport fn t() -> int { let n: Option<N<int> > = None\n 1 }",
    ] {
        expect_compile_error(src, "con un tipo cada vez mayor");
    }
}

#[test]
fn e2e_same_names_in_several_files_do_not_clash() {
    let dir = temp_dir("names");
    for (name, src) in [
        ("main.rt", "module main\nimport \"./a.rt\"\nimport \"./b.rt\"\nimport \"std/ui\"\n\
          struct Attr { n: int }\nfn dom_query(_s: str) -> int { 4 }\nfn local() -> int { 1000 }\n\
          export fn sum() -> int { fa() * 10 + fb() + local() }\n\
          export fn picks_pub() -> int { shared() }\n\
          export fn std_names() -> int {\n    let _v = ui_input(\"c\", \"p\", \"v\", |_s: str| {}, |_s: str| {})\n    Attr { n: 3 }.n + dom_query(\"x\")\n}\n"),
        ("a.rt", "module a\nstruct Caja { n: int }\nmut total: int = 3\nfn helper() -> int { Caja { n: total }.n }\n\
          fn local() -> int { 1 }\nfn shared() -> int { 1 }\npub fn fa() -> int { helper() * local() }\n"),
        ("b.rt", "module b\nenum Caja { X(int), Y }\nmut total: int = 7\n\
          fn helper() -> int { match Caja::X(total) { Caja::X(n) => n, Caja::Y => 0 } }\n\
          pub fn shared() -> int { 2 }\npub fn fb() -> int { helper() }\n"),
        ("ambiguous.rt", "module amb\nimport \"./a.rt\"\nimport \"./b.rt\"\nexport fn t() -> int { helper() }\n"),
        ("exports.rt", "module exp\nimport \"./x.rt\"\nexport fn x() -> int { 1 }\n"),
        ("x.rt", "module x\nexport fn x() -> int { 2 }\n"),
    ] {
        fs::write(dir.join(name), src).unwrap();
    }
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = CompileOptions {
            target,
            ..CompileOptions::default()
        };
        let out = rtplus::compile_file_with_options(&dir.join("main.rt"), &opts)
            .unwrap_or_else(|e| panic!("compilar main.rt: {}", e));
        fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("m.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import assert from "node:assert/strict";
import {{ loadRtModule }} from {mjs:?};
const e = (await loadRtModule({wasm:?})).exports;
assert.equal(e.sum(), 1037, "cada archivo usa lo suyo");
assert.equal(e.picks_pub(), 2, "gana lo público");
assert.equal(e.std_names(), 7, "los nombres de std quedan libres");
console.log("OK");
"#,
            mjs = dir.join("m.mjs").to_string_lossy(),
            wasm = dir.join("m.wasm").to_string_lossy()
        );
        assert_eq!(run_node(&script), "OK");
    }
    for (file, expected) in [
        ("ambiguous.rt", "está en a.rt y en b.rt"),
        ("exports.rt", "función duplicada 'x'"),
    ] {
        let err = rtplus::compile_file_with_options(&dir.join(file), &CompileOptions::default())
            .err()
            .unwrap_or_else(|| panic!("{} debe fallar", file));
        assert!(err.contains(expected), "{}: {}", file, err);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_json_escapes_and_unusual_floats() {
    let src = r#"
module m
import "std/json"

export fn quote(s: str) -> str { json_stringify(Json::Str(s)) }
export fn read(s: str) -> str {
    match json_parse(s) { Ok(Json::Str(t)) => t, Ok(_) => "otro", Err(e) => e }
}
export fn show(x: float) -> str { "${x}" }
export fn num(x: float) -> str { json_stringify(Json::Float(x)) }
"#;
    check_in_both_targets(
        "json",
        src,
        "const env = {};",
        r#"
const w = (s) => m.writeStr(s);
let all = "";
for (let i = 0; i < 300; i++) all += String.fromCodePoint(i);
all += "€😀";
assert.equal(JSON.parse(str(e.quote(w(all)))), all, "JSON válido con cualquier carácter");
const ascii = '"' + [...all].map((c) => [...Array(c.length).keys()].map((i) => "\\u" + c.charCodeAt(i).toString(16).padStart(4, "0")).join("")).join("") + '"';
assert.equal(str(e.read(w(ascii))), all, "\\uXXXX");
assert.equal(str(e.read(w('"\\b\\f\\n\\r\\t\\/\\\\\\""'))), "\b\f\n\r\t/\\\"");
assert.equal(str(e.read(w('"\\ud83dz\\uDE00"'))), "\ufffdz\ufffd", "mitades sueltas");
assert.match(str(e.read(w('"\\u12"'))), /inválido/);
assert.match(str(e.read(w('"\\x"'))), /desconocido/);

const show = (x) => str(e.show(x));
for (const x of [0, -1.5, 0.0001, 12345.6789, 9e14, -1e15, 2 ** 53, NaN, Infinity, -Infinity, 1e21, 1e100, 1.5e300])
  assert.equal(show(x), String(x));
assert.equal(show(900000000000000.125), "900000000000000.125");
assert.equal(show(2 ** 62), "4611686018427387904");
assert.equal(show(-1.7976931348623157e308), "-1.7977e+308");
assert.equal(show(9.99999e20), "1e+21", "redondeo que añade una cifra");
assert.deepEqual([NaN, -Infinity, 2.5].map((x) => str(e.num(x))), ["null", "null", "2.5"]);
"#,
    );
}

#[test]
fn e2e_ui_events_text_svg_select_and_host_failures() {
    let src = r##"
module m
import "std/ui"
import "std/http"

mut mounted: Option<MountedNode> = None
mut log: str = ""

fn show(v: VNode) { mounted = Some(ui_render(dom_query("#app"), mounted, v)) }
fn field(on: bool) -> VNode {
    let base = ui_leaf("button", "", "x")
    if not on { return base }
    VNode {
        ..base,
        on_click: Some(|| { log = log + "c" }),
        on_input: Some(|_s: str| { log = log + "i" }),
        on_keydown: Some(|_k: str| { log = log + "k" }),
        on_submit: Some(|| { log = log + "s" }),
    }
}
export fn events(on: bool) { show(field(on)) }
export fn text(n: int) {
    if n == 0 { show(ui_leaf("div", "", "cargando")) } else {
        show(ui_el("div", "", [ui_leaf("b", "", "hijo")]))
    }
}
export fn svg() {
    show(ui_el("svg", "", [ui_el("g", "", [ui_el("foreignObject", "", [ui_leaf("p", "", "")])])]))
}
fn opt(v: str) -> VNode { ui_el_attrs("option", "", [ui_attr("value", v)], []) }
export fn choose(n: int) {
    let opts = [opt("a")]
    if n > 1 { push(opts, opt("b")) }
    show(VNode { ..ui_el("select", "", opts), value: "b" })
}
export fn get(url: str) {
    http_get(url, |t: str| { log = log + "ok"
        assert(t == "", "fallo propio") }, |c: int| { log = log + "err${c}" })
}
export fn save() -> int {
    storage_set("k", "v")
    str_len(storage_get("k"))
}
export fn take_log() -> str {
    let l = log
    log = ""
    l
}
"##;
    let env = r#"
const SVG = "http://www.w3.org/2000/svg";
const el = (t, ns) => ({
  localName: t, namespaceURI: ns, attrs: {}, kids: [], on: {}, _text: "", _value: "",
  addEventListener(k, f) { (this.on[k] ??= []).push(f); },
  fire(k) { let stopped = false; this.on[k]?.forEach((f) => f({ key: "a", preventDefault() { stopped = true; } })); return stopped; },
  appendChild(c) { this.kids.push(c); c.parent = this; },
  insertBefore(c, r) { this.kids.splice(this.kids.indexOf(r), 0, c); c.parent = this; },
  remove() { this.parent.kids = this.parent.kids.filter((x) => x !== this); },
  setAttribute(k, v) { this.attrs[k] = v; },
  removeAttribute(k) { delete this.attrs[k]; },
  set textContent(t) { this._text = t; this.kids = []; },
  // Como en el navegador: un `select` ignora un valor que no está entre sus opciones.
  set value(v) { if (t !== "select" || this.kids.some((o) => o.attrs.value === v)) this._value = v; },
});
let root = el("div", "html");
const document = {
  querySelector: () => root,
  createElement: (t) => el(t, "html"),
  createElementNS: (ns, t) => el(t, ns),
};
const warnings = [], rejected = [];
process.on("unhandledRejection", (r) => rejected.push(r.message));
const full = () => { throw new Error("lleno"); };
const env = {
  document,
  console: { log() {}, error() {}, warn: (w) => warnings.push(w) },
  localStorage: { setItem: full, getItem: full },
  fetch: async (u) => {
    if (u === "/caida") throw new Error("sin red");
    return { ok: u !== "/404", status: u === "/404" ? 404 : 200, text: async () => "cuerpo" };
  },
};
"#;
    let checks = r#"
const log = () => str(e.take_log());
const fire = () => ["click", "input", "keydown", "submit"].map((k) => root.kids[0].fire(k));
e.events(1);
assert.deepEqual(fire(), [false, false, false, true]);
assert.equal(log(), "ciks");
e.events(0);
assert.deepEqual(fire(), [false, false, false, false], "sin on_submit no se frena el envío");
assert.equal(log(), "", "los eventos retirados no se ejecutan");
e.events(1);
fire();
assert.equal(log(), "ciks", "y se pueden volver a poner una sola vez");

e.text(0);
const div = root.kids[0];
assert.equal(div._text, "cargando");
e.text(1);
assert.deepEqual([root.kids[0] === div, div._text, div.kids.map((k) => k._text)], [true, "", ["hijo"]]);
e.text(0);
assert.deepEqual([div._text, div.kids.length], ["cargando", 0]);

e.svg();
const ns = [];
for (let n = root.kids[0]; n; n = n.kids[0]) ns.push([n.localName, n.namespaceURI]);
assert.deepEqual(ns, [["svg", SVG], ["g", SVG], ["foreignObject", SVG], ["p", "html"]]);

e.choose(2);
assert.equal(root.kids[0]._value, "b", "valor inicial");
e.text(0);
e.choose(1);
assert.equal(root.kids[0]._value, "");
e.choose(2);
assert.equal(root.kids[0]._value, "b", "las opciones llegan después");

const get = async (u) => { e.get(m.writeStr(u)); await new Promise((r) => setTimeout(r, 5)); return log(); };
assert.equal(await get("/caida"), "err0");
assert.equal(await get("/404"), "err404");
assert.equal(await get("/bien"), "ok", "un fallo en on_ok no llama a on_err");
assert.equal(rejected.length, 1);
assert.match(rejected[0], /fallo propio/);

assert.equal(e.save(), 0, "la función sigue aunque falle el almacenamiento");
assert.deepEqual(warnings, ["storage_set: lleno", "storage_get: lleno"]);
"#;
    check_in_both_targets("ui_host", src, env, checks);
}

#[test]
fn e2e_tools_write_str_dts_prerender_timers_and_dev_server() {
    // Sin parámetros `str` exportados no se paga nada.
    let plain = rtplus::compile_source("m.rt", "module m\nexport fn t() -> int { 1 }").unwrap();
    assert!(!plain.js_bridge.contains("writeStr") && !plain.dts_text.contains("writeStr"));
    let takes = rtplus::compile_source("m.rt", "module m\nexport fn t(s: str) -> int { str_len(s) }").unwrap();
    assert!(takes.dts_text.contains("writeStr(text: string): number;"));

    let dir = temp_dir("tools");
    let bin = env!("CARGO_BIN_EXE_rtplus");
    let web = dir.join("web");
    fs::create_dir_all(web.join("sub dir")).unwrap();
    fs::create_dir_all(dir.join("shared")).unwrap();
    fs::write(dir.join("shared/s.rt"), "module s\nfn sv() -> int { 1 }\n").unwrap();
    fs::write(
        web.join("main.rt"),
        "module main\nimport \"../shared/s.rt\"\nimport \"std/ui\"\nimport \"std/time\"\n\
         fn opt(v: str) -> VNode { ui_el_attrs(\"option\", \"\", [ui_attr(\"value\", v)], []) }\n\
         export fn init() {\n    time_set_interval(1000, || {})\n    raf_request(|| {})\n\
         \x20   ui_render(dom_query(\"#app\"), None, VNode { ..ui_el(\"select\", \"\", [opt(\"a\"), opt(\"b\")]), value: \"b\" })\n}\n",
    )
    .unwrap();
    fs::write(web.join("index.html"), "<html><body>hola</body></html>").unwrap();
    fs::write(web.join("i.svg"), "<svg/>").unwrap();
    fs::write(web.join("sub dir/ñ.txt"), "contenido").unwrap();
    fs::write(web.join("x.js"), "1").unwrap();
    fs::write(dir.join("secreto.txt"), "no").unwrap();

    let html = rtplus::prerender::prerender_file(
        &web.join("main.rt"),
        &rtplus::prerender::PrerenderOptions::default(),
    )
    .expect("prerender con temporizadores");
    assert_eq!(
        html,
        "<select><option value=\"a\"></option><option value=\"b\" selected=\"\"></option></select>"
    );

    let built = Command::new(bin)
        .args(["build", "--js", "--dts", "--out-dir"])
        .arg(dir.join("out"))
        .arg(web.join("main.rt"))
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    assert!(dir.join("out/main.d.mts").is_file(), "TypeScript busca .d.mts para un .mjs");

    let server = DevServer::start(&web, &["main.rt"]);
    assert!(server.request("GET", "/i.svg").1.contains("Content-Type: image/svg+xml"));
    assert!(server.request("GET", "/sub%20dir/%C3%B1.txt").1.ends_with("contenido"));
    assert_eq!(server.request("GET", "/%2e%2e/secreto.txt").0, 404);
    assert_eq!(server.request("GET", "/..%2fsecreto.txt").0, 404);
    assert!(server.reloads_after(|| fs::write(web.join("x.js"), "22").unwrap()), ".js");
    assert!(
        server.reloads_after(|| {
            fs::write(dir.join("shared/s.rt"), "module s\nfn sv() -> int { 22 }\n").unwrap()
        }),
        "../shared"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_nested_generics_guards_alternatives_and_early_return_arms() {
    let src = r#"
module m
struct P<T> { v: T }
enum F { Circ(int), Cuad(int), Rect(int, int), nada }
struct Niño { año: int }
const A: int = 4 + 4 * 8
const B: str = "n" + "=${A}"

fn id<T>(x: T) -> T { x }
fn mapa<X, Y>(xs: [X], f: fn(X) -> Y) -> [Y] {
    let out: [Y] = []
    for x in xs { push(out, f(x)) }
    out
}
fn lado(f: F) -> int {
    match f {
        F::Circ(n) | F::Cuad(n) if n > 10 => 100 + n,
        F::Circ(n) | F::Cuad(n) | F::Rect(n, 1 | 2) => n,
        nada => 7,
        _ => return -1,
    }
}
fn cuenta(n: int) -> int { match n { 0 => 0, k if k > 0 => cuenta(k - 1), resto => resto } }

export fn nested() -> int {
    let x: Option<Option<int>> = Some(Some(1))
    let p = P<P<P<int>>> { v: P<P<int>> { v: P<int> { v: 2 } } }
    let a = match x { Some(Some(n)) => n, _ => 0 }
    let y: Option<int>= None
    a + p.v.v.v + (32 >> 2 >> 1) + (match y { Some(n) => n, None => 0 })
}
export fn alternatives() -> str {
    "${lado(F::Circ(11))} ${lado(F::Cuad(3))} ${lado(F::Rect(5, 2))} ${lado(F::Rect(5, 3))} ${lado(F::nada)} ${cuenta(9)} ${cuenta(-4)}"
}
export fn loops() -> int {
    let mut i = 0
    let mut s = 0
    while true {
        i = i + 1
        match i { 1 => continue, 5 => break, _ => { s = s + i } }
    }
    s
}
export fn misc() -> str {
    let t = (1, (2, (3, 5)))
    let menor: int = -2147483648
    let grande: i64 = -9223372036854775808
    let corto: f32 = 1.5
    let niño = Niño { año: 3 }
    let f: fn(str) -> str = id
    "${t.1.0}${t.1.1.1} ${menor} ${grande} ${corto} ${niño.año} ${B} ${f("z")}${len(mapa([1, 2], id))} ${"a" < "aa"} ${"b" <= "a"}"
}
"#;
    check_in_both_targets(
        "syntax",
        src,
        "const env = {};",
        r#"
assert.equal(e.nested(), 7);
assert.equal(str(e.alternatives()), "111 3 5 -1 7 0 -4");
assert.equal(e.loops(), 9);
assert.equal(str(e.misc()), "25 -2147483648 -9223372036854775808 1.5 3 n=36 z2 true false");
"#,
    );
    for (body, expected) in [
        ("export fn t() -> int { match true { true if 1 == 1 => 1, false => 2 } }", "no es exhaustivo"),
        ("enum F { A(int), B(int) }\nexport fn t(f: F) -> int { match f { F::A(n) | F::B(m) => 1 } }", "los mismos nombres"),
        ("export fn t() -> int { 2147483648 }", "fuera de rango"),
        ("const A: int = 4 / 0", "cero"),
    ] {
        expect_compile_error(&format!("module m\n{}", body), expected);
    }
}

#[test]
fn e2e_type_arguments_are_deduced_from_generic_structs_and_enums() {
    let src = r#"
module m
struct G { x: int }
struct B<T> { v: T }
struct Env<T> { b: B<T> }
enum E<T> { Uno(T), Nada }
fn abrir<T>(b: B<T>) -> T { b.v }
fn uno<T>(e: E<T>, d: T) -> T { match e { E::Uno(v) => v, E::Nada => d } }
fn primero<T>(bs: [B<T>]) -> T { bs[0].v }
fn dentro<T>(b: B<B<T>>) -> T { b.v.v }
fn aplica<T, R>(b: B<T>, f: fn(T) -> R) -> R { f(b.v) }

export fn t() -> str {
    let g = G { x: 7 }
    let f: fn(B<str>) -> str = abrir
    let e = Env { b: B { v: "e" } }
    "${abrir(B { v: g }).x}${abrir(B { v: "a" })}${uno(E<G>::Nada, g).x}${primero([B { v: "b" }])}${dentro(B { v: B { v: "c" } })}${aplica(B { v: g }, |y: G| y.x + 1)}${f(B { v: "d" })}${e.b.v}"
}
"#;
    check_in_both_targets("deduce", src, "const env = {};", "assert.equal(str(e.t()), \"7a7bc8de\");");

    // El tipo también se deduce a través de un alias de módulo.
    let dir = temp_dir("deduce_alias");
    fs::write(dir.join("caja.rt"), "module caja\npub struct Caja<T> { v: T }\npub fn abrir<T>(c: Caja<T>) -> T { c.v }\n").unwrap();
    let path = dir.join("app.rt");
    fs::write(
        &path,
        r#"module app
import "./caja.rt" as c
fn mia<T>(x: c.Caja<T>) -> T { x.v }
test "alias" {
    assert(c.abrir(c.Caja { v: "a" }) == "a", "función del módulo")
    assert(mia(c.Caja { v: "b" }) == "b", "función propia")
}
"#,
    )
    .unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(ok, "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_repeated_names_exports_and_impossible_structs_are_errors() {
    for (body, expected) in [
        ("struct P { a: int, a: int }", "'a'"),
        ("enum P { A, A }", "'A'"),
        ("fn f(a: int, a: int) -> int { a }", "'a'"),
        ("struct P { a: int }\nfn f() -> P { P { a: 1, a: 2 } }", "'a'"),
        ("enum F { A(int, int) }\nfn f(x: F) -> int { match x { F::A(n, n) => n } }", "el mismo nombre a dos valores"),
        ("struct N { next: N }", "'N'"),
        ("struct A { b: (int, B) }\nenum B { X(A) }", "'A'"),
        ("fn a() -> int { 1 }\nexport fn t() -> int { 1 }\nexport a as \"t\"", "'t'"),
        ("export fn memory() -> int { 1 }", "'memory'"),
        ("export fn __rt_x() -> int { 1 }", "'__rt_x'"),
    ] {
        expect_compile_error(&format!("module m\n{}", body), expected);
    }
    // Los recursivos que sí se pueden construir siguen valiendo.
    rtplus::compile_source(
        "m.rt",
        "module m\nstruct A { b: Option<A>, l: [A] }\nenum L { Fin, Mas(L) }\nexport fn t() -> A { A { b: None, l: [] } }",
    )
    .expect("recursivos construibles");
}

#[test]
fn e2e_struct_fields_run_in_written_order_and_std_conversions() {
    let src = r#"
module m
import "std/json"
import "std/router"
struct P { a: int, b: int, c: int }
mut log: str = ""
fn n(x: str, v: int) -> int { log = log + x
    v }
export fn order() -> str {
    let p = P { c: n("a", 2), a: n("b", 3), b: n("c", 1) }
    let q = P { ..p, c: n("d", 7), a: n("e", 8) }
    "${log} ${p.a}${p.b}${p.c} ${q.a}${q.b}${q.c}"
}
export fn float(s: str) -> float { match str_to_float(s) { Some(x) => x, None => 0.0 / 0.0 } }
export fn chars() -> str {
    char_to_str(65) + char_to_str(233) + char_to_str(8364) + char_to_str(128512) + char_to_str(-1) + char_to_str(55296)
}
export fn json(s: str) -> str { match json_parse(s) { Ok(j) => json_stringify(j), Err(_) => "error" } }
export fn param(path: str) -> str { match router_query_param(path, "x") { Some(v) => v, None => "-" } }
"#;
    check_in_both_targets(
        "conversions",
        src,
        "const env = {};",
        r##"
assert.equal(str(e.order()), "abcde 312 817");
for (const t of ["1e5", "-1.5E-3", "1e22", "0.1", "3.14159", "+7", "1.", ".5", "0e999", "1e-7", "123456789012345"])
  assert.equal(e.float(m.writeStr(t)), Number(t), t);
assert.equal(e.float(m.writeStr("1e999")), Infinity);
for (const t of ["", "1e", "e5", "1e+", "1e5x", "-", ".", "1.2.3"])
  assert.ok(Number.isNaN(e.float(m.writeStr(t))), t);
assert.equal(str(e.chars()), "Aé€😀\ufffd\ufffd");
const json = (t) => str(e.json(m.writeStr(t)));
for (const t of ["007", "-01", "1.", "-", "1e", "[1,]"]) assert.equal(json(t), "error", t);
assert.equal(json("[0, -0.5, 1e5, 2.5E1]"), "[0,-0.5,100000,25]");
const raw = "\"ñ€😀\\n\\\"\\u0001\"";
assert.equal(json(raw), raw);
assert.equal(json("\"\\ud83d\\ude00\\ud83d\""), "\"😀\ufffd\"");
const param = (t) => str(e.param(m.writeStr(t)));
assert.equal(param("/a?x=1#top"), "1");
assert.equal(param("#/r?y=2&x=3"), "3");
assert.equal(param("/a?y=1#x=3"), "-");
"##,
    );
}

#[test]
fn e2e_wat_is_the_emitted_module_in_both_targets() {
    let src = "module m\nstruct P { a: int, s: str }\nfn f(p: P) -> str { \"${p.a}\" + p.s }\n\
               export fn año() -> str { f(P { a: 1, s: \"\\\"ñ\" }) }\n";
    for (target, expected) in [
        (Target::Wasm, "i32.load"),
        (Target::WasmGc, "struct.new"),
    ] {
        for release in [false, true] {
            let opts = CompileOptions { target, release, ..CompileOptions::default() };
            let wat = rtplus::compile_source_with_options("m.rt", src, &opts).unwrap().wat_text;
            assert!(wat.contains(expected), "{}", wat);
            assert!(!wat.contains("sin traducir"), "{}", wat);
            // El ensamblador necesita las auxiliares definidas, no solo llamadas.
            for line in wat.lines().filter_map(|l| l.trim().strip_prefix("call ")) {
                assert!(wat.contains(&format!("(func {} ", line)), "{} no está definida", line);
            }
            assert!(wat.contains("(export \"a\\c3\\b1o\" (func $a<f1>o))"), "{}", wat);
            assert!(wat.contains("\\22\\c3\\b1"), "{}", wat);
        }
    }
}

#[test]
fn e2e_huge_expressions_compile_or_report_the_limit() {
    let sum = vec!["a"; 4000].join(" + ");
    let nested = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = CompileOptions { target, ..CompileOptions::default() };
        let src = format!(
            "module m\nexport fn s(a: str) -> int {{ str_len({}) }}\nexport fn p() -> int {{ {} }}",
            sum,
            nested(3000)
        );
        rtplus::compile_source_with_options("m.rt", &src, &opts).expect("expresión grande");
    }
    expect_compile_error(
        &format!("module m\nexport fn p() -> int {{ {} }}", nested(50_000)),
        "el límite son 10000 niveles",
    );
}

#[test]
fn e2e_cli_checks_tests_options_and_projects() {
    let dir = temp_dir("cli");
    let bin = env!("CARGO_BIN_EXE_rtplus");
    let run = |cwd: &Path, args: &[&str]| {
        let out = Command::new(bin).current_dir(cwd).args(args).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.into_owned())
    };

    // `check` revisa los `test`, y `test` sigue tras un archivo roto o una prueba sin fin.
    let t = dir.join("t");
    fs::create_dir(&t).unwrap();
    fs::write(
        t.join("a.rt"),
        "test \"fin\" { while true {} }\ntest \"mal\" { assert(1 == 2, \"no\") }\ntest \"bien\" { assert(1 == 1, \"x\") }\n",
    )
    .unwrap();
    fs::write(t.join("b.rt"), "test \"tipos\" { let x: int = \"a\" }\n").unwrap();
    fs::write(t.join("c.rt"), "test \"otra\" { assert(1 == 1, \"x\") }\n").unwrap();
    let (ok, text) = run(&t, &["check", "b.rt"]);
    assert!(!ok && text.contains("se esperaba 'int'"), "{}", text);
    for target in ["wasm", "wasm-gc"] {
        let (ok, text) = run(&t, &["test", ".", "--timeout", "1", "--target", target]);
        assert!(!ok && text.contains("FAIL fin: no terminó en 1 s"), "{}", text);
        assert!(text.contains("2 pasaron, 2 fallaron, 1 archivo(s) con errores"), "{}", text);
    }

    for args in [
        &["check", "t/c.rt", "--nada"][..],
        &["build", "t/c.rt", "--out-dir"],
        &["build", "t/c.rt", "--target", "otro"],
        &["test", "t/c.rt", "--timeout", "x"],
    ] {
        assert!(!run(&dir, args).0, "{:?}", args);
    }

    for name in ["mi app", "año", "3d", "fn"] {
        for template in ["lib", "app"] {
            let at = dir.join(format!("{}-{}", name, template));
            fs::create_dir(&at).unwrap();
            let (ok, text) = run(&at, &["new", name, "--template", template]);
            assert!(ok, "{}", text);
            let (ok, text) = run(&at.join(name), &["test"]);
            assert!(ok && text.contains("1 pasaron, 0 fallaron"), "{} {}: {}", name, template, text);
        }
    }

    // `build` desde otra carpeta usa el `rt.toml` del proyecto, y uno inválido es un error.
    let project = dir.join("año-app/año");
    let entry = project.join("src/main.rt");
    let (ok, text) = run(&dir, &["build", entry.to_str().unwrap()]);
    assert!(ok && project.join("dist/main.wasm").is_file(), "{}", text);
    fs::write(project.join("rt.toml"), "[build]\nport = muchos\n").unwrap();
    let (ok, text) = run(&dir, &["build", entry.to_str().unwrap()]);
    assert!(!ok && text.contains("rt.toml:2: puerto inválido"), "{}", text);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_prerender_follows_the_dom_for_text_html_and_clear() {
    let dir = temp_dir("prerender_dom");
    fs::write(dir.join("rt.toml"), "[security]\nallow = [\"html\"]\n").unwrap();
    let file = dir.join("m.rt");
    fs::write(
        &file,
        r##"module m
import "std/dom"
export fn html() { dom_set_html("app", "<b>hola</b> &amp;") }
export fn text() { dom_set_text("app", "1 < 2") }
export fn clear() {
    let r = dom_query("#app")
    dom_set_html("app", "<i>fuera</i>")
    cmd_clear(r)
    cmd_create_append_text(r, "p", "uno", "x y")
    cmd_flush()
}
export fn mixed() {
    let r = dom_query("#app")
    dom_set_text("app", "texto ")
    let p = dom_create("p")
    dom_append(r, p)
    dom_append(p, dom_create("span"))
    cmd_set_int(p, 7)
    cmd_flush()
}
"##,
    )
    .unwrap();
    for (entry, expected) in [
        ("html", "<b>hola</b> &amp;"),
        ("text", "1 &lt; 2"),
        ("clear", "<p class=\"x y\">uno</p>"),
        ("mixed", "texto <p>7</p>"),
    ] {
        let opts = rtplus::prerender::PrerenderOptions {
            entry_fn: entry.to_string(),
            ..Default::default()
        };
        assert_eq!(rtplus::prerender::prerender_file(&file, &opts).unwrap(), expected);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_dev_proxy_forwards_requests_events_and_websockets() {
    let dir = temp_dir("proxy");
    fs::write(dir.join("main.rt"), "module main\nexport fn t() -> int { 1 }\n").unwrap();
    fs::write(dir.join("index.html"), "<html><body>inicio</body></html>").unwrap();
    let script = format!(
        r##"
import assert from "node:assert/strict";
import http from "node:http";
import net from "node:net";
import fs from "node:fs";
import crypto from "node:crypto";
import {{ spawn }} from "node:child_process";

const seen = [];
let finishEvents;
const backend = http.createServer((q, r) => {{
  seen.push(q.headers);
  if (q.url === "/api/eventos") {{
    r.writeHead(200, {{ "content-type": "text/event-stream" }});
    r.write("data: uno\n\n");
    finishEvents = () => r.end("data: dos\n\n");
    return;
  }}
  const parts = [];
  q.on("data", (d) => parts.push(d)).on("end", () => {{
    const body = Buffer.concat(parts);
    r.writeHead(q.url.includes("falla") ? 418 : 200, {{ "set-cookie": ["a=1", "b=2"], "x-ruta": encodeURIComponent(q.url) }});
    r.write(`${{q.method}} ${{body.length}} `);
    r.end(crypto.createHash("sha1").update(body).digest("hex"));
  }});
}});
backend.on("upgrade", (q, sock) => {{
  const key = crypto.createHash("sha1").update(q.headers["sec-websocket-key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").digest("base64");
  sock.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${{key}}\r\n\r\n`);
  // Devuelve lo recibido (texto corto y enmascarado).
  sock.on("data", (d) => {{
    if ((d[0] & 15) !== 1) return sock.end();
    const n = d[1] & 127, mask = d.subarray(2, 6);
    const text = Buffer.from(d.subarray(6, 6 + n)).map((b, i) => b ^ mask[i % 4]);
    sock.write(Buffer.concat([Buffer.from([0x81, n]), text]));
  }}).on("error", () => {{}});
}});
const listen = (s) => new Promise((r) => s.listen(0, "127.0.0.1", () => r(s.address().port)));
const target = await listen(backend);
const free = net.createServer(), dead = net.createServer();
const [port, closed] = [await listen(free), await listen(dead)];
await Promise.all([free, dead].map((s) => new Promise((r) => s.close(r))));

fs.writeFileSync({toml:?}, `[build]
entry = "main.rt"
[dev]
proxy = {{ "/api" = "http://127.0.0.1:${{target}}", "/viejo" = "http://localhost:${{target}}/base/" }}
[dev.proxy]
"/api/caido" = "http://127.0.0.1:${{closed}}" # el prefijo más largo gana
`);
const dev = spawn({bin:?}, ["dev", "--port", String(port)], {{ cwd: {dir:?}, stdio: "ignore" }});
try {{
  const base = `http://127.0.0.1:${{port}}`;
  for (let i = 0; ; i++) {{
    try {{ await fetch(base); break; }} catch (e) {{ if (i > 100) throw e; await new Promise((r) => setTimeout(r, 50)); }}
  }}
  const route = (r) => decodeURIComponent(r.headers.get("x-ruta"));

  let r = await fetch(base + "/api/a%20b?x=1&y=%C3%B1", {{ headers: {{ "x-mia": "si" }} }});
  assert.equal(r.status, 200);
  assert.equal(route(r), "/api/a%20b?x=1&y=%C3%B1");
  assert.deepEqual(r.headers.getSetCookie(), ["a=1", "b=2"]);
  assert.equal(seen.at(-1)["x-mia"], "si");
  assert.equal(seen.at(-1).host, `127.0.0.1:${{port}}`);
  assert.match(await r.text(), /^GET 0 /);

  const big = crypto.randomBytes(3_000_000);
  const sha = crypto.createHash("sha1").update(big).digest("hex");
  for (const extra of [{{ body: big }}, {{ body: new Blob([big]).stream(), duplex: "half" }}]) {{
    r = await fetch(base + "/api/falla", {{ method: "POST", ...extra }});
    assert.equal(r.status, 418);
    assert.equal(await r.text(), `POST 3000000 ${{sha}}`);
  }}

  r = await fetch(base + "/viejo/z");
  assert.equal(route(r), "/base/viejo/z");
  r = await fetch(base + "/api/caido/x");
  assert.equal(r.status, 502);
  assert.match(await r.text(), /no se pudo conectar/);
  // El resto sigue siendo del servidor de desarrollo.
  for (const path of ["/", "/apis", "/viejos"]) assert.match(await (await fetch(base + path)).text(), /inicio/);

  // Los eventos llegan según salen, no al terminar.
  r = await fetch(base + "/api/eventos");
  const reader = r.body.getReader();
  const next = async () => new TextDecoder().decode((await reader.read()).value);
  assert.equal(await next(), "data: uno\n\n");
  finishEvents();
  assert.equal(await next(), "data: dos\n\n");
  assert.equal((await reader.read()).done, true);

  const ws = new WebSocket(`ws://127.0.0.1:${{port}}/api/ws`);
  const reply = await new Promise((ok, fail) => {{
    ws.onopen = () => ws.send("hola");
    ws.onmessage = (e) => ok(e.data);
    ws.onerror = () => fail(new Error("ws"));
  }});
  assert.equal(reply, "hola");
  console.log("OK");
}} finally {{
  dev.kill();
}}
process.exit(0);
"##,
        toml = dir.join("rt.toml").to_string_lossy(),
        bin = env!("CARGO_BIN_EXE_rtplus"),
        dir = dir.to_string_lossy(),
    );
    assert_eq!(run_node(&script), "OK");

    use rtplus::project::ProjectConfig;
    let hosts = |target: &str| {
        ProjectConfig::parse(&format!("[dev.proxy]\n\"/api\" = \"{}\"", target))
            .map(|c| format!("{}|{}", c.proxy[0].host, c.proxy[0].base))
    };
    assert_eq!(hosts("http://api.test").unwrap(), "api.test:80|");
    assert_eq!(hosts("http://[::1]:3000/v1/").unwrap(), "[::1]:3000|/v1");
    assert_eq!(hosts("http://[::1]").unwrap(), "[::1]:80|");
    for bad in ["https://a.test", "a.test:80", "http://", "http://:80", "http://a:x", "http://a b", "http://u@a"] {
        assert!(hosts(bad).unwrap_err().starts_with("rt.toml:2: "), "{}", bad);
    }
    for bad in ["proxy = \"http://a\"", "proxy = { \"api\" = \"http://a\" }", "proxy = { \"/api\" }"] {
        let err = ProjectConfig::parse(&format!("[dev]\n{}", bad)).unwrap_err();
        assert!(err.starts_with("rt.toml:2: "), "{}: {}", bad, err);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_builtin_names_generic_literals_and_replaced_tags() {
    // `len` del programa no afecta a `std/json`, y un literal genérico se comprueba una vez.
    let src = r#"
module m
import "std/json"
import "std/ui"
struct P<T> { v: T }
fn len(x: int) -> int { x * 10 }
export fn own() -> int { len(4) }
export fn json() -> str { json_stringify(Json::Arr([Json::Num(1), Json::Num(2)])) }
export fn nested() -> int {
    let p = P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: P { v: 7 } } } } } } } } } } } } } } } } } } } } } } } }
    p.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v.v
}
"#;
    let start = std::time::Instant::now();
    check_in_both_targets(
        "builtin_names",
        src,
        "const env = {};",
        r#"
assert.equal(e.own(), 40);
assert.equal(str(e.json()), "[1,2]");
assert.equal(e.nested(), 7);
"#,
    );
    assert!(start.elapsed().as_secs() < 20, "comprobar anidados no debe ser exponencial");
    let err = rtplus::compile_source("m.rt", "module m\nstruct P<T> { v: T }\nexport fn t() -> int { P { v: nada }.v }")
        .err()
        .unwrap();
    assert_eq!(err.matches("'nada'").count(), 1, "{}", err);

    // Un elemento sin clave que cambia de etiqueta conserva su sitio.
    let dir = temp_dir("tags con espacio ñ");
    let file = dir.join("m.rt");
    fs::write(
        &file,
        r##"module m
import "std/ui"
import rt.console_log(s: str)
fn vista(tag: str) -> VNode { ui_el("main", "", [ui_leaf(tag, "", "a"), ui_leaf("i", "", "b")]) }
export fn init() {
    let r = dom_query("#app")
    let m = ui_render(r, None, vista("p"))
    let _n = ui_render(r, Some(m), vista("b"))
    console_log("mensaje")
}
"##,
    )
    .unwrap();
    let html = rtplus::prerender::prerender_file(&file, &Default::default()).unwrap();
    assert_eq!(html, "<main><b>a</b><i>b</i></main>");

    // El editor manda las rutas con los espacios y tildes codificados.
    fs::write(dir.join("otro.rt"), "module otro\nfn ayuda() -> int { 1 }\n").unwrap();
    let encoded = rtplus::paths::to_url(&dir);
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for msg in [
        format!(r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}/n.rt","languageId":"rt","version":1,"text":"import \"./otro.rt\"\nfn t() -> int {{ ayuda() }}\n"}}}}}}"#, encoded),
        format!(r#"{{"jsonrpc":"2.0","id":1,"method":"textDocument/definition","params":{{"textDocument":{{"uri":"{}/n.rt"}},"position":{{"line":1,"character":18}}}}}}"#, encoded),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ] {
        write!(input, "Content-Length: {}\r\n\r\n{}", msg.len(), msg).unwrap();
    }
    drop(input);
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert!(out.contains("\"diagnostics\":[]"), "{}", out);
    assert!(out.contains(&format!("{}/otro.rt", encoded)), "{}", out);
    let _ = fs::remove_dir_all(&dir);
}

/// DOM mínimo para `std/ui`, con los eventos que usan las pruebas de memoria y listas.
const MINI_DOM: &str = r#"
import fs from "node:fs";
import assert from "node:assert/strict";
// Los hijos van enlazados, como en un navegador: insertar y quitar no recorre la lista.
class El {
  constructor(t) { this.tag = t; this.on = {}; this.attrs = {}; this.value = ""; this.textContent = ""; }
  get kids() { const a = []; for (let e = this.first; e; e = e.next) a.push(e); return a; }
  appendChild(c) { this.insertBefore(c, null); }
  insertBefore(c, r) {
    c.remove();
    [c.parent, c.next, c.prev] = [this, r, r ? r.prev : this.last];
    if (c.prev) c.prev.next = c; else this.first = c;
    if (r) r.prev = c; else this.last = c;
  }
  remove() {
    if (!this.parent) return;
    if (this.prev) this.prev.next = this.next; else this.parent.first = this.next;
    if (this.next) this.next.prev = this.prev; else this.parent.last = this.prev;
    this.parent = this.prev = this.next = null;
  }
  setAttribute(k, v) { this.attrs[k] = v; }
  removeAttribute(k) { delete this.attrs[k]; }
  addEventListener(k, f) { (this.on[k] ??= []).push(f); }
  fire(k, ev = {}) { for (const f of this.on[k] ?? []) f(ev); }
  text() { return this.kids.length ? this.kids.map(k => k.text()).join("|") : this.textContent; }
}
const root = new El("root");
const document = { querySelector: () => root, createElement: (t) => new El(t) };
const turn = () => new Promise((r) => setImmediate(r));
const calls = [], avisos = [];
"#;

/// Compila `src` con el puente y ejecuta `checks` con `mod` ya cargado.
fn check_with_dom(tag: &str, src: &str, target: Target, env: &str, checks: &str) {
    check_with_dom_options(tag, src, &CompileOptions { target, ..CompileOptions::default() }, env, checks);
}

fn check_with_dom_options(tag: &str, src: &str, options: &CompileOptions, env: &str, checks: &str) {
    let dir = temp_dir(tag);
    let path = dir.join("app.rt");
    fs::write(&path, src).unwrap();
    let out = rtplus::compile_file_with_options(&path, options)
        .unwrap_or_else(|d| panic!("{}: {}", tag, d));
    fs::write(dir.join("app.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("app.mjs"), &out.js_bridge).unwrap();
    let script = format!(
        r#"{MINI_DOM}
const {{ loadRtModule }} = await import({mjs:?});
const mod = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document, {env} }});
const app = mod.exports, mb = () => mod.memory.buffer.byteLength / 1048576;
{checks}
console.log("OK");
process.exit(0);
"#,
        mjs = dir.join("app.mjs").to_string_lossy(),
        wasm = dir.join("app.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&script), "OK", "{} {:?}", tag, options.target);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wasm_frees_memory_between_events_and_keeps_what_is_in_use() {
    let src = r##"
module app
import "std/app"
import "std/list"
import "std/http"
import "std/time"
import host.guardar(t: str, f: fn(int) -> int)

struct Row { id: int, name: str, peso: float }
struct Model { rows: [Row], sel: int }
enum Msg { Sel(int), Add(str) }

mut registro: [str] = []
mut ultimo: Option<str> = None
mut turnos: int = 0

fn fila(i: int) -> Row { Row { id: i, name: "fila " + int_to_str(i), peso: 0.5 } }

fn update(m: Model, msg: Msg) -> Model {
    match msg {
        Msg::Sel(id) => Model { ..m, sel: id },
        Msg::Add(t) => {
            let rows = list_map(m.rows, |r: Row| -> Row { r })
            push(rows, Row { id: len(rows), name: t, peso: 1.5 })
            Model { ..m, rows: rows }
        },
    }
}

fn view(m: Model, send: fn(Msg)) -> VNode {
    ui_el("ul", "", list_map(m.rows, |r: Row| -> VNode {
        ui_keyed(int_to_str(r.id), ui_btn(if r.id == m.sel { "sel" } else { "" }, "${r.name} ${r.peso}", || send(Msg::Sel(r.id))))
    }))
}

export fn init() {
    let rows: [Row] = []
    let mut i = 0
    while i < 300 { push(rows, fila(i)) i = i + 1 }
    let send = app_run("#app", Model { rows: rows, sel: 0 }, update, view)
    push(registro, "inicio " + int_to_str(len(rows)))
    ultimo = Some("u" + int_to_str(7))
    let etiqueta = "red " + int_to_str(1)
    http_get("/x", |b: str| { send(Msg::Add(etiqueta + " " + b)) }, |_c: int| {})
    let aviso = "reloj " + int_to_str(2)
    time_set_timeout(5, || { send(Msg::Add(aviso)) })
    let cada = "cada " + int_to_str(3)
    time_set_interval(1, || { if str_len(cada) == 6 { turnos = turnos + 1 } })
    let suma = [i, 1]
    guardar("texto " + int_to_str(i), |n: int| -> int { n + suma[0] + suma[1] })
}

export fn estado() -> str {
    registro[0] + ", " + (match ultimo { Some(u) => u, None => "nada" }) + ", ${len(registro)}"
}
export fn eco(t: str) -> str { t + "!" }
export fn cuantos() -> int { turnos }
"##;
    let env = r#"
  fetch: async () => { await new Promise((r) => { globalThis.responder = r; }); return { ok: true, text: async () => "ok" }; },
  extraImports: { host: { guardar(t, f) { globalThis.guardado = [t, f]; } } },
"#;
    let checks = r#"
app.init();
const nota = mod.writeStr("desde JS"), eco = app.eco(nota);
const ul = root.kids[0];
for (let i = 0; i < 4000; i++) {
  ul.kids[i % 300].fire("click");
  if (i % 8 === 0) await turn();
}
assert.equal(ul.kids[3999 % 300].attrs.class, "sel");
// Antes, cada clic dejaba más de 200 KB: aquí serían unos 800 MB.
assert.ok(mb() < 24, `memoria: ${mb()} MB`);
// Lo que esperaba a la red, al reloj o a JavaScript sigue intacto.
globalThis.responder();
await new Promise((r) => setTimeout(r, 30));
assert.equal(ul.kids.length, 302);
assert.deepEqual(ul.kids.slice(300).map((k) => k.textContent).sort(), ["red 1 ok 1.5", "reloj 2 1.5"]);
assert.equal(ul.kids[0].textContent, "fila 0 0.5");
assert.equal(mod.readStr(app.estado()), "inicio 300, u7, 1");
assert.equal(mod.readStr(eco), "desde JS!");
assert.equal(mod.readStr(app.eco(nota)), "desde JS!");
assert.equal(mod.readStr(globalThis.guardado[0]), "texto 300");
assert.ok(app.cuantos() > 0, "el intervalo sigue vivo");
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        check_with_dom("gc_linear", src, target, env, checks);
    }

    // Un módulo de cuentas, uno que comparte una lista en una global, o uno con arenas no lleva recolector.
    let names = |src: &str| {
        let out = rtplus::compile_source_with_options("m.rt", src, &CompileOptions { target: Target::Wasm, ..CompileOptions::default() }).expect("compilar");
        (out.wat_text, out.js_bridge)
    };
    for src in [
        "module m\nexport fn f(n: int) -> int { n + 1 }",
        "module m\nmut xs: [int] = []\nexport xs\nexport fn f(n: int) { push(xs, n) }",
    ] {
        let (wat, js) = names(src);
        assert!(!wat.contains("__rt_gc_") && !js.contains("queueMicrotask"), "{src}");
    }
    let (wat, js) = names(
        "module m\nimport rt.raf_request(cb: fn())\nexport fn f(n: int) { let m = arena_mark() raf_request(|| { let _x = int_to_str(n) }) arena_reset(m) }",
    );
    assert!(!wat.contains("__rt_gc_") && !js.contains("queueMicrotask"));
}

/// En `wasm-gc`, los textos se liberan aunque los guarde el navegador dentro de estructuras, y
/// ninguno de los que siguen en uso se pierde, esté donde esté: también en una estructura que se
/// contiene a sí misma, en una muy larga o en una a la que se llega por muchos caminos.
#[test]
fn e2e_wasm_gc_frees_texts_and_finds_them_inside_every_structure() {
    let src = r##"
module app
import "std/ref"
import host.guarda(xs: [str], f: fn() -> str)
import rt.raf_request(cb: fn())

struct Hoja { t: str, n: int }
struct Rama { a: Hoja, b: Option<Rama>, pesos: [float] }
enum Cadena { Fin, Paso(str, Cadena) }
enum Forma { Punto, Nombre(str), Par(Hoja, int), Dentro([Forma]) }
struct Nodo { nombre: str, vecinos: [Nodo] }
struct Doble { x: Option<Doble>, y: Option<Doble>, t: str }

mut texto: str = ""
mut hoja: Option<Hoja> = None
mut rama: Option<Rama> = None
mut cadena: Option<Cadena> = None
mut formas: [Forma] = []
mut nodos: [Nodo] = []
mut doble: Option<Doble> = None
mut pares: [(str, int)] = []
mut res: [Result<str, Hoja>] = []
mut funs: [fn() -> str] = []
mut caja: [Ref<str>] = []
mut listas: [[str]] = []

fn nuevo(s: str, n: int) -> str { s + int_to_str(n) }

fn anillo(n: int) {
    let a = Nodo { nombre: nuevo("a", n), vecinos: [] }
    let b = Nodo { nombre: nuevo("b", n), vecinos: [a] }
    push(a.vecinos, b)
    push(a.vecinos, a)
    nodos = [b]
}

fn larga(n: int) -> Cadena {
    let mut c = Cadena::Fin
    let mut i = 0
    while i < n { c = Cadena::Paso(nuevo("c", i), c) i = i + 1 }
    c
}

fn suma(c: Cadena, n: int) -> str {
    let mut resto = c
    let mut i = 0
    let mut t = ""
    while i < n {
        match resto { Cadena::Paso(s, sigue) => { t = s resto = sigue }, Cadena::Fin => {} }
        i = i + 1
    }
    t
}

fn compartida(n: int) -> Doble {
    let mut d = Doble { x: None, y: None, t: nuevo("d", n) }
    let mut i = 0
    while i < 60 { d = Doble { x: Some(d), y: Some(d), t: nuevo("d", i) } i = i + 1 }
    d
}

fn fondo(d: Doble) -> str { match d.y { Some(h) => fondo(h), None => d.t } }

export fn llena(n: int) {
    texto = nuevo("texto", n)
    hoja = Some(Hoja { t: nuevo("hoja", n), n: n })
    rama = Some(Rama { a: Hoja { t: nuevo("r", n), n: n }, b: Some(Rama { a: Hoja { t: nuevo("s", n), n: n }, b: None, pesos: [] }), pesos: [1.5] })
    cadena = Some(larga(200000))
    formas = [Forma::Punto, Forma::Nombre(nuevo("f", n)), Forma::Dentro([Forma::Par(Hoja { t: nuevo("g", n), n: n }, n)])]
    anillo(n)
    doble = Some(compartida(n))
    pares = [(nuevo("p", n), n)]
    res = [Ok(nuevo("ok", n)), Err(Hoja { t: nuevo("err", n), n: n })]
    let capturado = nuevo("cap", n)
    let otra = || capturado + "!"
    funs = [|| otra() + capturado]
    caja = [ref_new(nuevo("caja", n))]
    listas = [[nuevo("l", n)], []]
    guarda([nuevo("js", n)], || nuevo(capturado, 0))
    raf_request(|| { texto = texto + capturado })
}

export fn todo() -> str {
    let t: [str] = [texto]
    match hoja { Some(h) => push(t, h.t), None => {} }
    match rama { Some(r) => { push(t, r.a.t) match r.b { Some(s) => push(t, s.a.t), None => {} } }, None => {} }
    match cadena { Some(c) => { push(t, suma(c, 200000)) push(t, suma(c, 1)) }, None => {} }
    for f in formas { match f {
        Forma::Nombre(s) => push(t, s),
        Forma::Dentro(xs) => { match xs[0] { Forma::Par(h, _) => push(t, h.t), _ => {} } },
        _ => {},
    } }
    let a = nodos[0].vecinos[0]
    push(t, nodos[0].nombre + a.nombre + a.vecinos[0].nombre + a.vecinos[1].vecinos[1].nombre)
    match doble { Some(d) => push(t, fondo(d)), None => {} }
    push(t, pares[0].0)
    for r in res { match r { Ok(s) => push(t, s), Err(h) => push(t, h.t) } }
    push(t, funs[0]())
    push(t, ref_get(caja[0]))
    push(t, listas[0][0])
    let mut junto = ""
    for s in t { junto = junto + s + " " }
    junto
}

export fn primera(xs: [str]) -> str { xs[0] }

export fn tira(n: int) -> int {
    let mut i = 0
    let mut k = 0
    while i < n { k = k + str_len("un texto que nadie guarda ${i}") i = i + 1 }
    k
}
"##;
    let env = r#"extraImports: { host: { guarda(xs, f) { globalThis.dado = [xs, f]; } } }, "#;
    let checks = r#"
globalThis.requestAnimationFrame = (f) => { globalThis.cuadro = f; };
const esperado = (n, extra = "") => `texto${n}${extra} hoja${n} r${n} s${n} c0 c199999 f${n} g${n} b${n}a${n}b${n}a${n} d${n} p${n} ok${n} err${n} cap${n}!cap${n} caja${n} l${n} `;
const topes = [];
for (let n = 0; n < 12; n++) {
  app.llena(n);
  // Cada vuelta tira unos 100 MB: lo que se perdiera quedaría escrito encima.
  for (let i = 0; i < 20; i++) { app.tira(60000); await turn(); }
  assert.equal(mod.readStr(app.todo()), esperado(n));
  assert.equal(mod.readStr(app.primera(globalThis.dado[0])), `js${n}`);
  globalThis.cuadro();
  for (let i = 0; i < 5; i++) { app.tira(60000); await turn(); }
  assert.equal(mod.readStr(app.todo()), esperado(n, `cap${n}`));
  topes.push(mb());
}
assert.ok(topes.at(-1) <= topes[2] + 1, `la memoria crece: ${topes}`);
assert.ok(topes.at(-1) < 200, `memoria: ${topes}`);
"#;
    for (release, target) in [(false, Target::Wasm), (false, Target::WasmGc), (true, Target::WasmGc)] {
        check_with_dom_options("textos_gc", src, &CompileOptions { release, target, ..CompileOptions::default() }, env, checks);
    }

    // Lo que no crea textos no lleva el recolector.
    for src in ["module m\nexport fn f(n: int) -> int { n + 1 }", "module m\nexport fn f(n: int) -> int { let xs = [n] push(xs, 1) len(xs) }"] {
        let out = rtplus::compile_source("m.rt", src).unwrap();
        assert!(!out.wat_text.contains("__rt_gc_due") && !out.js_bridge.contains("__rt_gc_due"), "{src}");
    }
}

/// Miles de clics en una lista larga, como una app abierta todo el día: la memoria no crece.
#[test]
fn e2e_wasm_gc_memory_stays_flat_after_thousands_of_clicks() {
    let src = r##"
module app
import "std/app"
fn fila(i: int, n: int) -> VNode { ui_keyed(int_to_str(i), ui_leaf("li", "", "fila ${i} de ${n}")) }
fn view(n: int, send: fn(int)) -> VNode {
    let filas: [VNode] = [ui_btn("mas", "${n}", || send(1))]
    let mut i = 0
    while i < 1000 { push(filas, fila(i, n / 100)) i = i + 1 }
    ui_el("ul", "", filas)
}
export fn init() { let _s = app_run("#app", 0, |n: int, g: int| n + g, view) }
"##;
    let checks = r#"
app.init();
const boton = root.kids[0].first;
const clics = async (n) => { for (let i = 0; i < n; i++) { boton.fire("click"); await null; } await turn(); return mb(); };
const antes = await clics(1000), despues = await clics(4000);
assert.equal(boton.textContent, "5000");
assert.equal(root.kids[0].last.textContent, "fila 999 de 50");
assert.equal(despues, antes);
assert.ok(despues < 16, `memoria: ${despues} MB`);
"#;
    check_with_dom_options("clics_gc", src, &CompileOptions { release: true, ..CompileOptions::default() }, "", checks);
}

/// Un módulo sin eventos libera la memoria al acabar cada llamada de JavaScript, sin perder nada
/// de lo que el programa o JavaScript siguen usando.
#[test]
fn e2e_modules_without_events_free_memory_after_each_call() {
    let src = r##"
module app
import host.avisa(n: int, t: str) -> int
import rt.dom_on_click(id: str, f: str)
import rt.dom_set_text(id: str, t: str)
mut notas: [str] = []
export fn junta(n: int) -> int {
    let mut t = ""
    let mut i = 0
    while i < n { t = t + "x" i = i + 1 }
    str_len(t)
}
export fn apunta(s: str) { push(notas, s + "!") }
export fn todas() -> str { str_concat(notas) }
export fn lista(n: int) -> [str] { let xs: [str] = [] let mut i = 0 while i < n { push(xs, "e${i}") i = i + 1 } xs }
export fn cuenta(xs: [str]) -> str { "${len(xs)} ${xs[len(xs) - 1]}" }
// Datos que solo están en la pila mientras JavaScript vuelve a llamar al programa.
export fn dentro(n: int) -> str {
    let xs = lista(n)
    let r = avisa(n, "hola ${n}")
    "${r} ${str_concat(xs)}"
}
export fn falla(i: int) -> int { let xs = lista(3) str_len(xs[i]) }
export fn escucha() { dom_on_click("boton", "clic") }
export fn clic() { let xs = lista(4) let r = avisa(4, "clic") dom_set_text("boton", "${r} ${str_concat(xs)}") }
"##;
    let dir = temp_dir("sin_eventos");
    for (release, target) in [(false, Target::Wasm), (true, Target::Wasm), (false, Target::WasmGc), (true, Target::WasmGc)] {
        let opts = CompileOptions { release, max_memory: 64, target, ..CompileOptions::default() };
        let out = rtplus::compile_source_with_options("app.rt", src, &opts).unwrap();
        fs::write(dir.join("app.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("app.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const boton = {{ addEventListener(_t, f) {{ this.fire = f; }} }}, recibido = [];
let app;
const host = {{ avisa(n, t) {{ recibido.push(t); for (let i = 0; i < 4; i++) app.junta(3000); return n; }} }};
const carga = () => loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document: {{ getElementById: () => boton }}, console: {{ error() {{}} }}, extraImports: {{ host }} }});
const m = await carga(), mb = () => m.memory.buffer.byteLength / 1048576;
app = m.exports;
// Todo ocurre seguido, sin dejar paso a ninguna microtarea. Sin limpiar, serían unos 900 MB.
const xs = app.lista(200), antes = m.writeStr("uno");
const suelto = app.__rt_alloc_str(3);
for (let i = 0; i < 200; i++) {{
  app.junta(3000);
  if (i % 10 === 0) {{ app.apunta(antes); app.apunta(m.writeStr("dos")); }}
}}
assert.ok(mb() < 40, `memoria: ${{mb()}} MB`);
assert.equal(m.readStr(app.todas()), "uno!dos!".repeat(20));
assert.equal(m.readStr(app.cuenta(xs)), "200 e199");
new Uint8Array(m.memory.buffer, suelto + 4, 3).set([97, 98, 99]);
app.apunta(suelto);
assert.ok(m.readStr(app.todas()).endsWith("abc!"));
// JavaScript llama al programa a mitad de otra llamada, también desde un clic.
const quedan = Array.from({{ length: 50 }}, () => app.dentro(5));
for (const p of quedan) assert.equal(m.readStr(p), "5 e0e1e2e3e4");
app.escucha();
for (let i = 0; i < 100; i++) {{ boton.fire(); assert.equal(boton.textContent, "4 e0e1e2e3"); if (i % 5 === 0) await null; }}
assert.ok(recibido.every((p, i) => m.readStr(p) === (i < 50 ? "hola 5" : "clic")));
// Una llamada que falla no impide limpiar después.
for (let i = 0; i < 20; i++) assert.throws(() => app.falla(9), /índice (9|fuera)|código \S+(:9\/3)?$/);
for (let i = 0; i < 100; i++) app.junta(3000);
assert.throws(() => app.junta(30000), /sin memoria/);
assert.equal(app.junta(3000), 3000);
assert.ok(m.readStr(app.todas()).startsWith("uno!dos!"));

// `m.instance` da las funciones sin preparar: lo que devuelven no se libera nunca.
const s = await carga();
const crudo = s.instance.exports.lista(10);
for (let i = 0; i < 8; i++) s.exports.junta(2000);
assert.equal(s.readStr(s.exports.cuenta(crudo)), "10 e9");
console.log("OK");
"#,
            mjs = dir.join("app.mjs").to_string_lossy(),
            wasm = dir.join("app.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "OK", "release={} {:?}", release, target);
    }
    // Sin imports, el módulo se carga también sin el puente.
    let pure = rtplus::compile_source("p.rt", "module p\nexport fn f(n: int) -> int { str_len(\"n\" + int_to_str(n)) }\n").unwrap();
    fs::write(dir.join("p.wasm"), &pure.wasm_bytes).unwrap();
    let script = format!("import fs from 'node:fs'; console.log((await WebAssembly.instantiate(fs.readFileSync({:?}))).instance.exports.f(12))", dir.join("p.wasm").to_string_lossy());
    assert_eq!(run_node(&script), "3");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_keyed_lists_match_the_reference_and_stay_fast_when_large() {
    let src = r##"
module app
import "std/ui"

mut mounted: Option<MountedNode> = None
mut keys: [str] = []

export fn clave(k: str) { push(keys, k) }
export fn pintar() {
    let hijos: [VNode] = []
    for k in keys { push(hijos, ui_keyed(k, ui_leaf("li", "", k))) }
    mounted = Some(ui_render(dom_query("#app"), mounted, ui_el("ul", "", hijos)))
    keys = []
}
"##;
    let checks = r#"
const show = (ks) => { for (const k of ks) app.clave(mod.writeStr(k)); app.pintar(); return root.kids[0].kids; };
let seed = 7;
const rnd = (n) => (seed = (seed * 48271) % 2147483647) % n;
let old = [...show(["a", "b"])], oldKeys = ["a", "b"];
for (let i = 0; i < 400; i++) {
  // Con pocas claves hay repetidas y vacías; cada hijo reutiliza el primero libre igual.
  const ks = Array.from({ length: rnd(12) }, () => ["", "a", "b", "c", "d", "e", "f"][rnd(7)]);
  const used = new Set(), expected = ks.map((k) => {
    const at = oldKeys.findIndex((o, j) => o === k && !used.has(j));
    if (at >= 0) used.add(at);
    return at >= 0 ? old[at] : null;
  });
  const now = [...show(ks)];
  if (ks.some(Boolean) || oldKeys.some(Boolean)) {
    assert.equal(now.length, ks.length);
    now.forEach((e, j) => expected[j] ? assert.equal(e, expected[j]) : assert.ok(!old.includes(e)));
  }
  [old, oldKeys] = [now, ks];
}
const big = (p) => Array.from({ length: 30000 }, (_, i) => p + i);
show(big("x"));
const t0 = performance.now();
show(big("x"));
show(big("y"));
show(big("y").reverse());
const ms = performance.now() - t0;
// Con la búsqueda lineal son cientos de millones de comparaciones de texto.
assert.ok(ms < 1500, `tardó ${ms} ms`);
assert.equal(root.kids[0].kids[0].textContent, "y29999");
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        check_with_dom("keyed_ref", src, target, "", checks);
    }
}

/// Biblioteca nueva probada con el propio `rtplus test`, que simula reloj, red y almacén.
#[test]
fn e2e_rtplus_test_simulates_browser_text_sort_and_big_json() {
    let src = r##"module t2
import "std/test"
import "std/math"
import "std/time"
import "std/http"
import "std/json"
import "std/text"
import "std/list"
import "std/router"

struct P { n: int, s: str }
mut log: str = ""
fn add(s: str) { log = log + s + ";" }

test "matemáticas y hora" {
    assert(math_pow(2.0, 3.0) == 8.0, "pow")
    assert(time_format_iso(time_now_ms()) == "2026-01-01T00:00:00.000Z", "hora fija")
    test_wait(1500)
    assert(perf_now() == 1500.0, "avanza")
}
test "http" {
    log = ""
    test_http("GET", "/a", 200, "hola")
    test_http("POST", "/a", 422, "{\"campo\":\"rfc\"}")
    http_get("/a", |s: str| add(s), |c: int| add("e${c}"))
    http_post_json("/a", "{}", |s: str| add(s), |c: int| add("e${c}"))
    http_get("/nada", |s: str| add(s), |c: int| add("e${c}"))
    http_send("POST", "/a", "", "cuerpo", |r: HttpResponse| add("${r.status} ${http_ok(r)} ${r.body}"))
    assert(log == "", "no llega antes de test_wait")
    test_wait(0)
    assert(log == "hola;e422;e0;422 false {\"campo\":\"rfc\"};", "log")
    assert(test_sent_body() == "cuerpo", "cuerpo enviado")
}
test "respuestas seguidas" {
    log = ""
    test_http("GET", "/x", 503, "")
    test_http("GET", "/x", 200, "ya")
    http_get("/x", |s: str| add(s), |c: int| { add("e${c}")
        http_get("/x", |s: str| add(s), |c: int| add("e${c}")) })
    test_wait(0)
    assert(log == "e503;ya;", "log")
}
test "temporizadores" {
    log = ""
    let id = time_set_interval(100, || add("i"))
    let _t = time_set_timeout(250, || add("t"))
    timer_timeout(50, || add("a"))
    test_wait(350)
    time_clear_timer(id)
    test_wait(500)
    assert(log == "a;i;i;t;i;", "log")
}
test "almacén vacío" { assert(storage_get("k") == "", "vacío")
    storage_set("k", "v")
    assert(storage_get("k") == "v", "guarda")
    router_push("/a?b=1")
    assert(router_get_path() == "/a?b=1", "ruta") }
test "almacén vacío otra vez" { assert(storage_get("k") == "", "vacío") }
test "texto" {
    assert(str_lower("ÁRBOL Ñ") == "árbol ñ" and str_upper("año") == "AÑO", "mayúsculas")
    assert(str_split("a,b,,c", ",") == ["a", "b", "", "c"], "split")
    assert(str_split("", ",") == [""] and str_split("ab", "") == ["ab"], "split límites")
    assert(str_join(["a", "b"], "--") == "a--b" and str_join([], ",") == "", "join")
    assert(str_replace("aXbXc", "X", "XX") == "aXXbXXc", "replace")
    assert(str_ends_with("hola.rt", ".rt") and not str_ends_with("t", ".rt"), "ends")
}
test "separar por los bordes" {
    assert(str_split(",a,", ",") == ["", "a", ""], "separador al principio y al final")
    assert(str_split("aaa", "aa") == ["", "a"], "sin solapar")
    assert(str_split("aab", "ab") == ["a", ""], "coincidencia a medias")
    assert(str_split("a", "abc") == ["a"], "separador más largo")
    assert(str_split("año→mes→", "→") == ["año", "mes", ""], "varios bytes")
}
// Copiar el resto del texto en cada parte agotaba los 512 MB con 60 KB de texto.
test "separar un texto con 100 000 partes" {
    let xs: [str] = []
    while len(xs) < 100000 { push(xs, "ab,") }
    let s = str_concat(xs)
    assert(len(str_split(s, ",")) == 100001, "split")
    assert(str_len(str_replace(s, ",", "--")) == 400000, "replace")
}
test "orden" {
    let ps = [P { n: 3, s: "a" }, P { n: 1, s: "b" }, P { n: 3, s: "c" }, P { n: 1, s: "d" }, P { n: 2, s: "e" }]
    let r = list_sort(ps, |a: P, b: P| a.n < b.n)
    assert(str_join(list_map(r, |p: P| p.s), "") == "bdeac", "estable")
    assert(ps[0].s == "a", "no cambia la original")
    let none: [int] = []
    assert(list_sort(none, |a: int, b: int| a < b) == none, "vacía")
    let mut xs: [int] = []
    let mut v = 7
    while len(xs) < 1001 { v = (v * 1103 + 12345) % 10007
        push(xs, v) }
    let ys = list_sort(xs, |a: int, b: int| a < b)
    let mut i = 1
    while i < len(ys) { assert(ys[i - 1] <= ys[i], "orden")
        i = i + 1 }
    assert(len(ys) == 1001, "mismo tamaño")
}
fn rt(s: str) -> str { match json_parse(s) { Ok(j) => json_stringify(j), Err(e) => e } }
test "json grande" {
    for n in ["1798002512000", "2147483648", "-2147483649", "9223372036854775807", "-9223372036854775808", "-1", "0"] { assert(rt(n) == n, "n") }
    for n in ["9223372036854775808", "-9223372036854775809", "99999999999999999999"] { assert(str_contains(rt(n), "rango"), "n") }
    match json_parse("5000000000") {
        Ok(j) => {
            assert(json_as_int(j) == None, "no cabe")
            assert(json_as_i64(j) == Some(5000000000), "i64")
            assert(json_as_float(j) == Some(5000000000.0), "float")
        },
        Err(e) => panic("json"),
    }
}
"##;
    let dir = temp_dir("sim");
    fs::write(dir.join("t.rt"), src).unwrap();
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = TestOptions {
            wasm: WasmFlags { target: Some(target), ..WasmFlags::default() },
            ..TestOptions::default()
        };
        let summary = rtplus::project::run_tests(Some(&dir.join("t.rt")), &opts).unwrap();
        assert_eq!(summary, TestSummary { passed: 11, failed: 0, broken: 0 }, "{:?}", target);
    }
    // Fuera de las pruebas, lo que solo sirve para probar no llega al programa.
    let app = rtplus::compile_source(
        "m.rt",
        "module m\nimport \"std/test\"\nimport \"std/text\"\nimport \"std/math\"\nexport fn f(x: float) -> float { math_pow(x, 2.0) + (len(str_split(\"a,b\", \",\")) as float) }\ntest \"t\" { test_wait(1) }",
    )
    .unwrap();
    assert!(!app.wat_text.contains("test_") && !app.wat_text.contains("text_"));
    assert!(!app.js_bridge.contains("test_wait"));
    fs::write(dir.join("m.wasm"), &app.wasm_bytes).unwrap();
    fs::write(dir.join("m.mjs"), &app.js_bridge).unwrap();
    let script = format!(
        "import {{ loadRtModule }} from {:?};\nconsole.log((await loadRtModule({:?})).exports.f(3));",
        dir.join("m.mjs").to_string_lossy(),
        dir.join("m.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&script), "11");
    let _ = fs::remove_dir_all(&dir);
}

/// Los eventos usan `EventTarget` de Node.js; el foco se comprueba con un `blur` que, como en
/// el navegador, salta al quitar o mover el elemento.
#[test]
fn e2e_ui_events_links_checkboxes_and_full_http_response() {
    let src = r##"module ui
import "std/app"
import "std/ui"
import "std/http"
import "std/router"

struct M { log: str, all: bool, no: bool, gone: bool, order: bool, top: int }
enum G { L(str), All(bool), Todos, Gone, Swap, Top(int) }
fn update(m: M, g: G) -> M {
    match g {
        G::L(s) => M { ..m, log: m.log + "[" + s + "]" },
        G::All(b) => M { ..m, all: b, log: m.log + "[all ${b}]" },
        G::Todos => M { ..m, all: true },
        G::Gone => M { ..m, gone: true },
        G::Swap => M { ..m, order: not m.order },
        G::Top(n) => M { ..m, top: n },
    }
}
fn field(id: str, send: fn(G)) -> VNode {
    let i = ui_el_attrs("input", "", [ui_attr("id", id)], [])
    ui_keyed(id, ui_on_change(ui_on_blur(ui_on_focus(i, || send(G::L("focus " + id))), || send(G::L("blur " + id))), |v: str| send(G::L("change " + v))))
}
fn view(m: M, send: fn(G)) -> VNode {
    let a = field("a", send)
    let b = field("b", send)
    ui_el("main", "", [
        ui_leaf("p", "log", m.log),
        ui_link("own", "/otra", "x", || send(G::L("own"))),
        ui_link("hash", "#/h", "x", || send(G::L("hash"))),
        ui_link("ext", "https://example.com/", "x", || send(G::L("ext"))),
        ui_checkbox("all", m.all, |b: bool| send(G::All(b))),
        ui_checkbox("no", false, |_b: bool| send(G::L("no"))),
        VNode { ..ui_el("div", "row", [
            ui_leaf("i", "in", "x"),
            ui_stop(ui_btn("del", "Borrar", || send(G::L("del")))),
        ]), on_click: Some(|| send(G::L("row"))) },
        ui_el("div", "fs", if m.gone { [b] } else if m.order { [b, a] } else { [a, b] }),
        ui_on_keys(ui_el_attrs("div", "menu", [ui_attr("tabindex", "0")], []), ["ArrowDown", " "], |k: str| send(G::L("k" + k))),
        ui_on_scroll(ui_el_attrs("div", "sc", [ui_attr("style", "height:50px;overflow:auto")], [ui_el_attrs("div", "", [ui_attr("style", "height:900px")], [])]), |t: int| send(G::Top(t))),
        ui_leaf("p", "top", "${m.top}"),
        if m.gone { ui_btn("sw", "x", || {}) } else { ui_on_change(ui_btn("sw", "x", || {}), |_s: str| send(G::L("viejo"))) },
    ])
}
mut send_g: Option<fn(G)> = None
fn go(g: G) { match send_g { Some(s) => s(g), None => {} } }
export fn init() { send_g = Some(app_run("#app", M { log: "", all: false, no: false, gone: false, order: false, top: 0 }, update, view)) }
export fn todos() { go(G::Todos) }
export fn quitar() { go(G::Gone) }
export fn mover() { go(G::Swap) }
export fn pide() { http_send("GET", "/api/422", "", "", |r: HttpResponse| {
    let l = match http_header(r, "content-length") { Some(v) => v, None => "?" }
    go(G::L("${r.status} ${l} ${r.body}"))
}) }
"##;
    let env = r##"
class El extends EventTarget {
  constructor(tag) { super(); Object.assign(this, { tag, attrs: {}, children: [], parent: null, value: "", textContent: "", checked: false }); }
  get type() { return this.attrs.type ?? ""; }
  get origin() { return new URL(this.attrs.href ?? "", "http://app.test/").origin; }
  setAttribute(k, v) { this.attrs[k] = v; }
  getAttribute(k) { return this.attrs[k] ?? null; }
  hasAttribute(k) { return k in this.attrs; }
  removeAttribute(k) { delete this.attrs[k]; }
  remove() {
    if (!this.parent) return;
    this.parent.children = this.parent.children.filter((c) => c !== this);
    this.parent = null;
    this.dispatchEvent(new Event("blur"));
  }
  appendChild(c) { c.remove(); c.parent = this; this.children.push(c); }
  insertBefore(c, r) { c.remove(); c.parent = this; this.children.splice(this.children.indexOf(r), 0, c); }
}
const el = (tag) => new El(tag);
const app = el("div");
const env = {
  document: { querySelector: () => app, createElement: el },
  location: { origin: "http://app.test" },
  fetch: async () => new Response("mal\n\ncampo", { status: 422, headers: { "content-length": "10" } }),
};
const find = (c, n = app) => n.attrs.class === c || n.attrs.id === c ? n : n.children.map((x) => find(c, x)).find(Boolean);
const fire = (c, type, props = {}) => {
  const ev = Object.assign(new Event(type, { cancelable: true }), props);
  let stopped = false;
  const stop = ev.stopPropagation.bind(ev);
  ev.stopPropagation = () => { stopped = true; stop(); };
  find(c).dispatchEvent(ev);
  return { prevented: ev.defaultPrevented, stopped };
};
let mark = 0;
const log = () => { const t = find("log").textContent, r = t.slice(mark); mark = t.length; return r; };
"##;
    let checks = r##"
e.init();
// Enlaces: solo se cancela un clic normal a otra página del mismo sitio.
assert.deepEqual([fire("own", "click").prevented, log()], [true, "[own]"]);
assert.deepEqual([fire("hash", "click").prevented, log()], [false, "[hash]"]);
assert.deepEqual([fire("ext", "click").prevented, log()], [false, "[ext]"]);
assert.deepEqual([fire("own", "click", { ctrlKey: true }).prevented, log()], [false, ""]);
// Casillas: la propiedad sigue al modelo, también si este rechaza el cambio.
const check = (c, v) => { find(c).checked = v; fire(c, "change"); };
check("all", true); check("all", false);
assert.equal(log(), "[all true][all false]");
e.todos();
assert.equal(find("all").checked, true);
check("no", true);
assert.deepEqual([find("no").checked, log()], [false, "[no]"]);
// Clic interior.
assert.deepEqual([fire("del", "click").stopped, log()], [true, "[del]"]);
assert.deepEqual([fire("row", "click").stopped, log()], [false, "[row]"]);
// Foco, cambio, teclas y desplazamiento.
fire("a", "focus"); find("a").value = "z"; fire("a", "change"); fire("a", "blur");
assert.equal(log(), "[focus a][change z][blur a]");
e.mover();
assert.equal(log(), "", "mover un campo no llama al programa");
assert.deepEqual([fire("menu", "keydown", { key: "ArrowDown" }).prevented, log()], [true, "[kArrowDown]"]);
assert.deepEqual([fire("menu", "keydown", { key: "a" }).prevented, log()], [false, ""]);
find("sc").scrollTop = 120.4; fire("sc", "scroll");
assert.equal(find("top").textContent, "120");
// Los eventos siguen vivos después de limpiar la memoria.
e.pide();
for (let i = 0; i < 3000; i++) { e.mover(); if (i % 50 === 0) await new Promise((r) => setTimeout(r)); }
assert.equal(log(), "[422 10 mal\n\ncampo]");
fire("a", "focus"); fire("del", "click"); fire("own", "click");
assert.equal(log(), "[focus a][del][own]");
if (m.instance.exports.__rt_gc_due) assert.ok(m.memory.buffer.byteLength < 24 << 20, "memoria " + m.memory.buffer.byteLength);
// Lo que se quita deja de avisar.
fire("sw", "change");
assert.equal(log(), "[viejo]");
const gone = find("a");
e.quitar(); gone.dispatchEvent(new Event("focus")); fire("sw", "change");
assert.equal(log(), "");
"##;
    check_in_both_targets("ui_events", src, env, checks);
}

/// Ejecuta `rtplus test` en los dos modos y devuelve la salida de cada uno.
fn rtplus_test_both(path: &std::path::Path) -> [(bool, String); 2] {
    ["wasm", "wasm-gc"].map(|target| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
            .arg("test")
            .arg(path)
            .args(["--target", target])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.into_owned())
    })
}

#[test]
fn e2e_business_modules_and_shipments_example() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in ["tests/fixtures/empresa.rt", "tests/fixtures/gestion.rt", "examples/gastos/gastos.rt"] {
        for (ok, text) in rtplus_test_both(&root.join(file)) {
            assert!(ok, "{}:\n{}", file, text);
        }
    }
    // `envios` usa `std/combo`, y `grafico` la sección `[js]`: `wasm-gc` no admite ninguna de las dos.
    for file in ["examples/envios/envios.rt", "examples/grafico/grafico.rt"] {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("test").arg(root.join(file)).output().unwrap();
        assert!(out.status.success(), "{}:\n{}", file, String::from_utf8_lossy(&out.stdout));
    }
}

#[test]
fn e2e_simulated_page_rejects_what_a_person_cannot_do() {
    let src = r##"module p
import "std/app"
import "std/test"
fn view(m: int, send: fn(int)) -> VNode {
    ui_el("main", "", [
        ui_btn("", "Detrás", || send(m + 1)),
        ui_el_attrs("input", "", [ui_attr("aria-label", "Fijo"), ui_attr("readonly", "")], []),
        ui_dialog("d", "Aviso", [ui_btn("", "Vale", || {})], || {}),
    ])
}
fn start() { let _s = app_run("#app", 0, |_m: int, n: int| -> int { n }, view) }
test "a" { start() test_click("Detrás") }
test "b" { start() test_click("Nada") }
test "c" { start() test_key("", "Escape") test_key("", "Tab") assert(test_focused() == "Vale", "sigue abierto") }
"##;
    let dir = temp_dir("page_limits");
    let path = dir.join("p.rt");
    fs::write(&path, src).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(!ok);
        assert!(text.contains("FAIL a: «Detrás» está detrás de un diálogo abierto"), "{}", text);
        assert!(text.contains("FAIL b: no hay ningún elemento «Nada»"), "{}", text);
        assert!(text.contains("PASS c"), "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_api_client_cancels_and_times_out_in_the_real_bridge() {
    let src = r##"
module app
import "std/api"
import "std/dom"
mut log: str = ""
mut last: Option<ApiCall> = None
fn show(r: Result<Json, ApiError>) -> str {
    match r {
        Ok(j) => json_stringify(j),
        Err(ApiError::Timeout) => "tiempo",
        Err(ApiError::Offline) => "red",
        Err(_) => "otro",
    }
}
export fn ask(limit: int) {
    let tag = "p" + int_to_str(limit)
    let api = Api { ..api_new("/api"), timeout_ms: limit, retries: 0, headers: [json_entry("X-T", Json::Str("1"))] }
    last = Some(api_get(api, "/" + tag, |r: Result<Json, ApiError>| { log = log + tag + "=" + show(r) + ";" }))
}
export fn stop() {
    match last { Some(c) => api_cancel(c), None => {} }
}
export fn read() -> str { log }
"##;
    let env = r#"fetch: (url, o) => new Promise((ok, no) => {
        calls.push([url, o.headers]);
        o.signal.addEventListener("abort", () => no(new Error("abort")));
        if (url === "/api/p5000") setTimeout(() => ok(new Response("[1]")), 10);
        if (url === "/api/p4000") no(new Error("red"));
    })"#;
    let checks = r#"
app.ask(5000); app.ask(4000); app.ask(20); app.ask(3000); app.stop();
for (let i = 0; i < 100 && !/p20=/.test(mod.readStr(app.read())); i++) await new Promise((r) => setTimeout(r, 10));
const got = mod.readStr(app.read()).split(";").sort().join(";");
assert.equal(got, ";p20=tiempo;p4000=red;p5000=[1]");
assert.deepEqual(calls[0], ["/api/p5000", { Accept: "application/json", "X-T": "1" }]);
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        check_with_dom("api", src, target, env, checks);
    }
}

#[test]
fn e2e_unused_business_imports_do_not_reach_the_module() {
    let src = "module m\nimport \"std/ui\"\nimport \"std/form\"\nimport \"std/api\"\nimport \"std/format\"\nimport \"std/router\"\nexport fn f() -> int { 1 }\n";
    for target in [Target::Wasm, Target::WasmGc] {
        let dir = temp_dir("unused");
        let path = dir.join("m.rt");
        fs::write(&path, src).unwrap();
        let options = CompileOptions { target, ..CompileOptions::default() };
        let js = rtplus::compile_file_with_options(&path, &options).unwrap().js_bridge;
        for name in ["fmt_money", "page_warn", "http_start", "http_abort", "dom_focus", "router_replace", "Intl"] {
            assert!(!js.contains(name), "{} no debería estar", name);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn e2e_decimal_overflow_stops_instead_of_giving_a_wrong_number() {
    let src = r##"module d
import "std/decimal"
import "std/test"
fn d(s: str) -> Decimal { match dec_parse(s) { Some(x) => x, None => panic("mal") } }
test "producto" { let _x = dec_mul(d("999999999999999999"), d("100")) }
test "suma" { let m: i64 = 9223372036854775807 let _x = dec_add(dec(m, 0), dec_int(1)) }
"##;
    let path = temp_dir("decimal_overflow").join("d.rt");
    fs::write(&path, src).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(!ok);
        assert_eq!(text.matches("el decimal es demasiado grande").count(), 2, "{}", text);
    }
}

#[test]
fn e2e_json_types_explain_what_they_cannot_convert() {
    for (src, wanted) in [
        ("json struct A<T> { a: T }", "no puede ser genérico"),
        ("json enum A { X(int) }", "lleva datos y no se puede pasar a JSON"),
        ("json struct A { a: (int, int) }", "tiene un tipo que no se puede pasar a JSON"),
        ("json struct A { a: int as \"z\", b: int as \"z\" }", "ya se usa en este JSON"),
        ("struct D { q: int }\njson struct A { d: D }", "d_from_json"),
    ] {
        let path = temp_dir("json_types").join("j.rt");
        fs::write(&path, format!("module j\n{src}\n")).unwrap();
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("check").arg(&path).output().unwrap();
        let text = String::from_utf8_lossy(&out.stderr) + String::from_utf8_lossy(&out.stdout);
        assert!(!out.status.success() && text.contains(wanted), "{src}:\n{text}");
    }
}

#[test]
fn e2e_unused_business_modules_add_no_bridge_code() {
    let dir = temp_dir("unused_modules");
    let path = dir.join("u.rt");
    fs::write(&path, "module u\nimport \"std/kit\"\nimport \"std/file\"\nimport \"std/report\"\nimport \"std/i18n\"\nexport fn f() -> int { 1 }\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["build", "--js", "--out-dir"]).arg(&dir).arg(&path).output().unwrap();
    assert!(out.status.success());
    let js = fs::read_to_string(dir.join("u.mjs")).unwrap();
    for name in ["file_upload", "keepFiles", "page_style", "page_report", "PluralRules"] {
        assert!(!js.contains(name), "{name}");
    }
}

#[test]
fn e2e_silent_failures_stop_the_program_also_in_release() {
    let src = r#"module s
export fn at(i: int) -> int { let xs = [10, 20, 30] xs[i] }
export fn put(i: int) -> int { let xs = [1, 2, 3] let ys = [7, 8, 9] set_at(xs, i, 0) ys[0] + ys[1] + ys[2] }
export fn positive(x: int) -> int { assert(x > 0, "debe ser positivo") x }
export fn add(a: int, b: int) -> int { a + b }
export fn sub(a: int, b: int) -> int { a - b }
export fn mul(a: int, b: int) -> int { a * b }
export fn neg(a: int) -> int { -a }
export fn folded() -> int { 2147483647 + 1 }
export fn add64(a: i64, b: i64) -> i64 { a + b }
export fn sub64(a: i64, b: i64) -> i64 { a - b }
export fn mul64(a: i64, b: i64) -> i64 { a * b }
export fn neg64(a: i64) -> i64 { -a }
export fn narrow(a: i64) -> int { a as int }
"#;
    for release in [false, true] {
        let opts = CompileOptions { release, target: Target::Wasm, ..CompileOptions::default() };
        let out = rtplus::compile_source_with_options("s.rt", src, &opts).unwrap();
        let dir = temp_dir("silent");
        fs::write(dir.join("s.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("s.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
{helper}const e = decoded((await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ console: {{ error() {{}}, log() {{}} }} }})).exports);
assert.equal(e.at(2), 30);
assert.equal(e.put(2), 24);
for (const i of [3, -1, 1e6]) {{
  assert.throws(() => e.at(i), new RegExp(`en s.rt:2:\\d+: el índice ${{i}} está fuera de la lista, que tiene 3 elementos`));
  assert.throws(() => e.put(i), /en s.rt:3:\d+: el índice/);
}}
assert.equal(e.positive(1), 1);
assert.throws(() => e.positive(0), /debe ser positivo/);
const over = /el resultado no cabe en '(int|i64)'/, [lo, hi] = [-(2 ** 31), 2 ** 31 - 1], [min, max] = [-(2n ** 63n), 2n ** 63n - 1n];
const same = [[e.add, hi - 1, 1, hi], [e.sub, lo + 1, 1, lo], [e.mul, 46340, 46340, 2147395600], [e.mul, lo, 1, lo],
  [e.add64, max - 1n, 1n, max], [e.sub64, -1n, max, min], [e.mul64, min, 1n, min], [e.mul64, 0n, min, 0n], [e.mul64, -1n, max, -max],
  [e.mul64, 3037000499n, 3037000499n, 9223372030926249001n]];
for (const [f, a, b, r] of same) assert.equal(f(a, b), r);
const stops = [[e.add, hi, 1], [e.add, lo, -1], [e.sub, lo, 1], [e.sub, 0, lo], [e.mul, 46341, 46341], [e.mul, lo, -1], [e.neg, lo], [e.folded],
  [e.add64, max, 1n], [e.add64, min, -1n], [e.sub64, min, 1n], [e.sub64, 0n, min], [e.mul64, -1n, min], [e.mul64, min, -1n],
  [e.mul64, 3037000500n, 3037000500n], [e.neg64, min], [e.narrow, 2n ** 31n], [e.narrow, 2n ** 32n], [e.narrow, -(2n ** 31n) - 1n]];
stops.forEach(([f, ...a], i) => assert.throws(() => f(...a), over, `caso ${{i}}`));
assert.equal(e.neg(5), -5);
assert.equal(e.neg64(max), -max);
assert.equal(e.narrow(-(2n ** 31n)), lo);
console.log("STOP_OK");
"#,
            helper = decoded_exports(&dir, &out),
            mjs = dir.join("s.mjs").to_string_lossy(),
            wasm = dir.join("s.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "STOP_OK", "release={}", release);
        let _ = fs::remove_dir_all(&dir);
    }

    // Un módulo que solo hace cuentas sigue cargándose sin imports.
    let pure = rtplus::compile_source("p.rt", "module p\nexport fn f(a: int) -> int { a * 3 }\n").unwrap();
    assert!(!pure.wat_text.contains("(import"), "{}", pure.wat_text);

    for bad in ["const A: int = 2147483647 + 1", "const A: int = 65536 * 65536", "const B: i64 = 4294967296\nconst A: int = B as int"] {
        let err = rtplus::compile_source("c.rt", &format!("module c\n{bad}\nexport fn f() -> int {{ A }}\n")).err().unwrap();
        assert!(err.contains("se sale del rango"), "{bad}:\n{err}");
    }
}

#[test]
fn e2e_json_keeps_decimals_and_writes_in_linear_memory() {
    let src = r#"module j
import "std/json"
import "std/text"
export fn back(s: str) -> str { match json_parse(s) { Ok(j) => json_stringify(j), Err(e) => "ERR " + e, } }
export fn join(n: int) -> str {
    let xs: [str] = []
    let mut i = 0
    while i < n { push(xs, "${i}") i = i + 1 }
    str_join(xs, ", ") + "|" + str_concat(xs) + "|" + str_concat([])
}
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        let dir = temp_dir("json_exact");
        let path = dir.join("j.rt");
        fs::write(&path, src).unwrap();
        let opts = CompileOptions { target, ..CompileOptions::default() };
        let out = rtplus::compile_file_with_options(&path, &opts).unwrap();
        fs::write(dir.join("j.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("j.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const m = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})));
const back = (s) => m.readStr(m.exports.back(m.writeStr(s)));
for (const x of [0.00004, 19.4326077, -99.1332083, 0.1, 1e-7, 1.5e300, 5e-324, 123456789.123456789, -0.5]) {{
  assert.equal(back(JSON.stringify([x])), JSON.stringify([x]));
}}
for (const v of ["", "a\"b\\c\n\t\r\u0001ñ😀", "\n", {{ "": [], b: {{}}, "c\"": [null, true, false, -1, 9007199254740993] }}]) {{
  assert.equal(back(JSON.stringify(v)), JSON.stringify(v));
}}
assert.equal(m.readStr(m.exports.join(3)), "0, 1, 2|012|");
assert.equal(m.readStr(m.exports.join(0)), "||");
const rows = JSON.stringify(Array.from({{ length: 20000 }}, (_, id) => ({{ id, cliente: `Cliente ${{id}}`, peso: 1.25 }})));
assert.equal(back(rows), rows);
const mb = m.memory.buffer.byteLength / 2 ** 20;
assert.ok(mb < 100, `${{mb}} MB`);
console.log("JSON_OK");
"#,
            mjs = dir.join("j.mjs").to_string_lossy(),
            wasm = dir.join("j.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "JSON_OK", "{:?}", target);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn e2e_attributes_that_run_code_are_refused() {
    let src = r#"module a
import rt.dom_create(tag: str) -> int
export fn set(k: str, v: str) { let h = dom_create("a") cmd_set_attr(h, k, v) cmd_flush() }
"#;
    let dir = temp_dir("attrs");
    let out = rtplus::compile_source("a.rt", src).unwrap();
    fs::write(dir.join("a.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("a.mjs"), &out.js_bridge).unwrap();
    let script = format!(
        r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
let last, errors = 0;
const document = {{ createElement: () => (last = {{ attrs: {{}}, setAttribute(k, v) {{ this.attrs[k] = v; }}, removeAttribute(k) {{ delete this.attrs[k]; }} }}) }};
const m = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document, console: {{ log() {{}}, error() {{ errors++; }} }} }});
const set = (k, v) => {{ m.exports.set(m.writeStr(k), m.writeStr(v)); return last.attrs[k]; }};
for (const [k, v] of [["href", "javascript:alert(1)"], ["href", " \u0001JaVa\n\tScript:alert(1)"], ["formaction", "javascript:x"],
  ["onclick", "x()"], ["ONERROR", "x()"], ["srcdoc", "<script>x()</script>"],
  ["data", "data:image/svg+xml,<svg onload=alert(1)>"], ["src", "data:application/xhtml+xml,<html/>"], ["http-equiv", "refresh"]]) {{
  assert.equal(set(k, v), undefined, k + "=" + v);
}}
assert.equal(errors, 9);
for (const [k, v] of [["href", "/ventas?q=javascript:"], ["href", "https://a.mx"], ["href", "mailto:a@b.mx"], ["href", "data:text/csv,a"],
  ["title", "Curso de JavaScript: nivel 1"], ["data-on", "1"], ["src", "data:image/png;base64,AA"]]) {{
  assert.equal(set(k, v), v);
}}
assert.equal(errors, 9);
console.log("ATTR_OK");
"#,
        mjs = dir.join("a.mjs").to_string_lossy(),
        wasm = dir.join("a.wasm").to_string_lossy(),
    );
    assert_eq!(run_node(&script), "ATTR_OK");
    let _ = fs::remove_dir_all(&dir);
}

/// Un fallo en `update`, la vista, el dibujo o un efecto no deja la aplicación inservible, y la
/// pantalla sigue mostrando el último modelo que se pudo dibujar.
#[test]
fn e2e_app_keeps_working_after_a_failure() {
    let root = env!("CARGO_MANIFEST_DIR");
    let page = fs::read_to_string(format!("{root}/src/test_dom.js")).unwrap();
    for target in [Target::Wasm, Target::WasmGc] {
        for release in [false, true] {
            if target == Target::WasmGc && release {
                continue;
            }
            let opts = CompileOptions { target, release, ..CompileOptions::default() };
            let out = rtplus::compile_file_with_options(std::path::Path::new(&format!("{root}/tests/fixtures/fallos.rt")), &opts).unwrap();
            let dir = temp_dir("failures");
            fs::write(dir.join("f.wasm"), &out.wasm_bytes).unwrap();
            fs::write(dir.join("f.mjs"), &out.js_bridge).unwrap();
            let script = format!(
                r#"
import fs from "node:fs";
import assert from "node:assert/strict";
globalThis.location = {{ origin: "http://x", pathname: "/", search: "", hash: "" }};
{page}
const set = El.prototype.setAttribute;
El.prototype.setAttribute = function (k, v) {{ if (/\s/.test(k)) throw new Error("nombre no válido"); set.call(this, k, v); }};
const {{ loadRtModule }} = await import({mjs:?});
const m = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document, queueMicrotask: (f) => micro.push(f), console: {{ log() {{}}, error() {{}} }} }});
m.exports.init(0);
settle();
const el = (id) => document.getElementById(id);
const click = (id) => {{ el(id).fire("click"); settle(); }};
const list = () => el("lista").all().map((e) => e.text()).join("|");
const app = () => document.body.kids[0];
const start = app().all().length;
click("up");
assert.equal(list(), "n=1 x=5|");
for (const id of ["bad_update", "bad_view", "bad_attr"]) {{
  const before = list();
  for (let i = 0; i < 2; i++) {{
    assert.throws(() => click(id), undefined, id);
    assert.equal(list(), before, id);
    assert.equal(app().all().length, start, id + " deja restos");
  }}
  click("up");
  assert.equal(list(), before.replace(/\d+/, (n) => +n + 1), id);
}}
// El efecto va después de dibujar: ese cambio ya se ha mostrado y se conserva.
assert.throws(() => click("bad_effect"));
assert.equal(list(), "n=14 x=5|");
const type = (v) => {{ el("texto").value = v; el("texto").fire("input"); settle(); }};
type("abc");
assert.throws(() => type("abcd"));
assert.equal(el("texto").value, "abc", "el campo muestra lo que guarda el modelo");
const box = app().all().find((e) => e.type === "checkbox");
box.checked = true;
assert.throws(() => box.fire("change"));
assert.equal(box.checked, false);
click("up");
assert.equal(list(), "n=15 x=5|");
assert.equal(el("texto").value, "abc");
console.log("FAIL_OK");
"#,
                mjs = dir.join("f.mjs").to_string_lossy(),
                wasm = dir.join("f.wasm").to_string_lossy(),
            );
            assert_eq!(run_node(&script), "FAIL_OK", "{:?} release={}", target, release);
            let _ = fs::remove_dir_all(&dir);
        }
    }
}

/// Componentes de `std/part`: estado por clave, props, orden, anidación y cierre.
#[test]
fn e2e_parts_keep_their_state_by_key() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let [(ok, text), (gc_ok, gc_text)] = rtplus_test_both(&root.join("tests/fixtures/piezas.rt"));
    assert!(ok, "{}", text);
    assert!(!text.contains("aviso"), "{}", text);
    assert!(gc_ok, "{}", gc_text);

    // `..` completa los tipos que los campos escritos no dicen, y manda lo escrito.
    check_in_both_targets(
        "spread_generic",
        "module m\nstruct Par<A, B> { a: A, b: B }\nfn par<A, B>(a: A, b: B) -> Par<A, B> { Par { a: a, b: b } }\n\
         export fn f() -> int { let p = Par { ..par(1, \"abc\"), a: 7 }\n p.a + str_len(p.b) }\n",
        "const env = {};",
        "assert.equal(e.f(), 10);",
    );
}

/// Una app que no los usa no lleva nada de ellos.
#[test]
fn e2e_apps_without_parts_do_not_pay_for_them() {
    let build = |part: &str| {
        let src = format!(
            "module m\nimport \"std/app\"\n{part}export fn init() {{ let _s = app_run(\"#a\", 0, |m: int, g: int| m + g, |m: int, _s: fn(int)| ui_leaf(\"p\", \"\", \"${{m}}\")) }}\n"
        );
        let opts = CompileOptions { release: false, ..CompileOptions::default() };
        let bytes = rtplus::compile_source_with_options("m.rt", &src, &opts).unwrap().wasm_bytes;
        String::from_utf8_lossy(&bytes).into_owned()
    };
    for name in ["app_run_parts", "app_expand", "rt-part"] {
        assert!(!build("").contains(name), "{}", name);
        assert!(build("import \"std/part\"\n").contains(name), "{}", name);
    }
}

/// Si falla la vista de la app, la de un componente, la de otro que lleva dentro o el dibujo, se
/// conservan todos los estados. Un `stop` que falla no impide los demás ni el efecto, y los
/// componentes que se quitan liberan su memoria.
#[test]
fn e2e_parts_survive_failures_and_free_their_memory() {
    let page = fs::read_to_string(format!("{}/src/test_dom.js", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let src = r##"module m
import "std/app"
import "std/list"
import "std/part"
import rt.console_log(s: str)

struct M { ids: [str], modo: str, fragiles: [str] }
enum Msg { Modo(str), Poner([str]), Fragiles([str]) }

fn cuenta(id: str) -> VNode {
    let view = |p: str, n: int, send: fn(int)| {
        if n == 3 { panic("vista del componente") }
        ui_el("li", "", [ui_leaf("b", "", "${p}${n}"), ui_btn("mas-" + p, "+", || send(1))])
    }
    app_part(part_new("cuenta", |_p: str| 0, |_p: str, n: int, g: int| n + g, view), id, id)
}

// Lleva otro dentro. Con 3 falla su vista; con 2 falla la del de dentro.
fn grupo() -> VNode {
    let dentro = part_new("dentro", |_p: int| 0, |_p: int, n: int, g: int| n + g, |p: int, n: int, send: fn(int)| {
        if p == 2 or n == 2 { panic("vista del de dentro") }
        ui_el("p", "", [ui_leaf("u", "", "${p}-${n}"), ui_btn("dentro", "+", || send(1))])
    })
    app_part(part_new("grupo", |_p: str| 0, |_p: str, _n: int, g: int| g, |_p: str, n: int, send: fn(int)| {
        if n == 3 { panic("vista del grupo") }
        ui_el("div", "", [
            app_part(dentro, "x", n), ui_btn("grupo-1", "", || send(1)), ui_btn("grupo-2", "", || send(2)), ui_btn("grupo-3", "", || send(3)),
        ])
    }), "g", "")
}

// Su `stop` falla con las claves que empiezan por `mal`.
fn fragil(id: str) -> VNode {
    app_part(Part {
        ..part_new("fragil", |p: str| p, |_p: str, s: str, _g: int| s, |_p: str, s: str, _e: fn(int)| ui_leaf("s", "", s)),
        stop: |s: str| {
            console_log("stop " + s)
            assert(not str_starts_with(s, "mal"), "stop que falla")
        },
    }, id, id)
}

// Al recibir un mensaje se quita a sí mismo, y su efecto se ejecuta aunque un `stop` falle.
fn suicida(quitar: fn()) -> VNode {
    app_part(Part {
        ..part_new("suicida", |_p: int| 0, |_p: int, n: int, _g: int| n + 1, |_p: int, n: int, send: fn(int)| {
            ui_el("div", "", if n == 0 { [ui_btn("cambia", "", || send(1)), fragil("mal-hijo")] } else { [] })
        }),
        effect: |_p: int, n: int, _g: int, _send: fn(int)| {
            console_log("efecto del componente ${n}")
            quitar()
        },
    }, "s", 0)
}

fn update(m: M, g: Msg) -> M {
    match g { Msg::Modo(s) => M { ..m, modo: s }, Msg::Poner(ids) => M { ..m, ids: ids }, Msg::Fragiles(ids) => M { ..m, fragiles: ids } }
}

fn effect(_m: M, g: Msg, _send: fn(Msg)) {
    match g { Msg::Fragiles(_) => console_log("efecto de la app"), _ => {} }
}

fn view(m: M, send: fn(Msg)) -> VNode {
    if m.modo == "vista" { panic("vista de la app") }
    let boton = |s: str| ui_btn(s, s, || send(Msg::Modo(s)))
    let mut hijos = [
        boton("vista"), boton("dibujo"), boton("repetida"), boton("adorno"),
        ui_btn("llenar", "", || send(Msg::Poner(["a", "b", "c", "d"]))),
        ui_btn("vaciar", "", || send(Msg::Poner([]))),
        ui_btn("fragiles", "", || send(Msg::Fragiles(["mal-1", "bien-1", "mal-2", "bien-2"]))),
        ui_btn("sin-fragiles", "", || send(Msg::Fragiles([]))),
        boton("suicida"),
        ui_el("ul", "", list_map(m.ids, cuenta)),
        grupo(),
        ui_el("div", "", list_map(m.fragiles, fragil)),
        ui_el_attrs("i", "", if m.modo == "dibujo" { [ui_attr("a b", "x")] } else { [] }, []),
    ]
    if m.modo == "repetida" { push(hijos, cuenta("a")) }
    if m.modo == "suicida" { push(hijos, suicida(|| send(Msg::Modo("")))) }
    if m.modo == "adorno" { push(hijos, ui_on(cuenta("z"), "click", |_v| {})) }
    ui_el("main", "", hijos)
}

export fn init() {
    app_run_fx("#app", M { ids: ["a", "b"], modo: "", fragiles: [] }, update, view, effect)
}
"##;
    for (release, target) in [(false, Target::Wasm), (true, Target::Wasm), (false, Target::WasmGc), (true, Target::WasmGc)] {
        let opts = CompileOptions { release, target, ..CompileOptions::default() };
        let out = rtplus::compile_source_with_options("m.rt", src, &opts).unwrap();
        let dir = temp_dir("parts");
        fs::write(dir.join("p.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("p.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
globalThis.location = {{ origin: "http://x", pathname: "/", search: "", hash: "" }};
{page}
const set = El.prototype.setAttribute;
El.prototype.setAttribute = function (k, v) {{ if (/\s/.test(k)) throw new Error("nombre no válido"); set.call(this, k, v); }};
document.activeElement = document.body;
const logs = [], errors = [];
const {{ loadRtModule }} = await import({mjs:?});
const m = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document, queueMicrotask: (f) => micro.push(f), console: {{ log: (s) => logs.push(s), error: (s) => errors.push(String(s)) }} }});
m.exports.init();
settle();
const click = (cls) => {{ select("." + cls)[0].fire("click"); settle(); }};
const list = () => select("b").map((e) => e.text()).join(" ");
click("mas-a"); click("mas-b"); click("mas-b");
assert.equal(list(), "a1 b2");
click("dentro");
const inside = () => select("u").map((e) => e.text()).join(" ");
assert.equal(inside(), "0-1");
const size = document.body.all().length;
for (const what of ["vista", "dibujo", "repetida", "adorno", "mas-b", "grupo-2", "grupo-3", "dentro"]) {{
  for (let i = 0; i < 2; i++) {{
    assert.throws(() => click(what), undefined, what);
    assert.equal(list(), "a1 b2", what);
    assert.equal(inside(), "0-1", what);
    assert.equal(document.body.all().length, size, what + " deja restos");
  }}
}}
click("mas-a");
assert.equal(list(), "a2 b2");
click("grupo-1");
assert.equal(inside(), "1-1");
assert.ok(errors.some((e) => e.includes("más de un componente 'cuenta' con la clave 'a'")), errors.join());

// Fallan dos de los cuatro `stop`: se ejecutan todos una vez, y después el efecto.
click("fragiles"); logs.length = errors.length = 0;
assert.throws(() => click("sin-fragiles"));
assert.deepEqual(logs, ["stop mal-1", "stop bien-1", "stop mal-2", "stop bien-2", "efecto de la app"]);
assert.equal(select("s").length, 0);
click("fragiles"); click("suicida"); logs.length = 0;
assert.throws(() => click("cambia"));
assert.deepEqual(logs, ["stop mal-hijo", "efecto del componente 1"]);
assert.equal(select("cambia").length, 0);
click("llenar");
assert.equal(list(), "a2 b2 c0 d0");

const memory = async (times) => {{
  for (let i = 0; i < times; i++) {{
    click("llenar"); click("mas-c"); click("vaciar");
    if (i % 25 === 0) await new Promise((r) => setImmediate(r));
  }}
  return m.memory.buffer.byteLength;
}};
const before = await memory(10000);
assert.equal(await memory(30000), before, "la memoria crece");
console.log("PARTS_OK");
"#,
            mjs = dir.join("p.mjs").to_string_lossy(),
            wasm = dir.join("p.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "PARTS_OK", "release={}", release);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn e2e_combo_searches_and_leaves_the_choice_to_its_owner() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let [(ok, text), (gc_ok, gc_text)] = rtplus_test_both(&root.join("tests/fixtures/combo.rt"));
    assert!(ok && !text.contains("aviso"), "{}", text);
    assert!(gc_ok, "{}", gc_text);

    // El kit no arrastra los componentes: solo los lleva quien usa el campo.
    let kit = "module k\nimport \"std/app\"\nimport \"std/form\"\nimport \"std/kit\"\nexport fn init() { kit_start() let _s = app_run(\"#a\", 0, |m: int, _g: int| m, |_m: int, _s: fn(int)| kit_title(\"a\")) }\n";
    let out = rtplus::compile_source("k.rt", kit).unwrap();
    assert!(!out.js_bridge.contains("page_reveal") && !String::from_utf8_lossy(&out.wasm_bytes).contains("rt-part"));
}

/// Pulsar con el ratón mueve el foco antes del clic. `ui_keep_focus` lo evita, y sin él se pierde
/// el clic en algo que desaparece al salir del campo.
#[test]
fn e2e_keep_focus_lets_a_press_leave_the_field_alone() {
    let src = r##"module k
import "std/app"
import "std/test"

struct M { abierta: bool, elegido: str, salidas: int }
enum Msg { Entrar, Salir, Elegir(str) }

fn update(m: M, g: Msg) -> M {
    match g {
        Msg::Entrar => M { ..m, abierta: true },
        Msg::Salir => M { ..m, abierta: false, salidas: m.salidas + 1 },
        Msg::Elegir(s) => M { ..m, elegido: s },
    }
}

fn arranca(cuidar: fn(VNode) -> VNode) {
    let view = |m: M, send: fn(Msg)| {
        let campo = ui_on_blur(ui_on_focus(ui_input("campo", "Campo", "", |_s| {}, |_k| {}), || send(Msg::Entrar)), || send(Msg::Salir))
        let opcion = |s: str| cuidar(VNode { ..ui_el("li", s, [ui_leaf("b", "", s)]), on_click: Some(|| send(Msg::Elegir(s))) })
        ui_el("main", "", [
            campo,
            ui_el("ul", "", if m.abierta { [opcion("uno"), opcion("dos")] } else { [] }),
            ui_leaf("p", "estado", "${m.elegido} ${m.salidas}"),
            ui_btn("otro", "Otro", || {}),
        ])
    }
    app_run("#app", M { abierta: false, elegido: "", salidas: 0 }, update, view)
}

test "con ui_keep_focus" {
    arranca(ui_keep_focus)
    test_click("Campo")
    test_click(".dos b")
    assert(test_text(".estado") == "dos 0" and test_focused() == "Campo" and test_count("li") == 2, "sigue en el campo")
    test_click("Otro")
    assert(test_text(".estado") == "dos 1" and test_focused() == "Otro" and test_count("li") == 0, "lo demás sí lo saca")
}

test "sin ui_keep_focus" {
    arranca(|n: VNode| n)
    test_click("Campo")
    test_click(".dos")
    assert(test_text(".estado") == "1", "se pierde el clic")
    assert(test_focused() != "Campo" and test_focused() != "Otro", "nadie tiene el foco")
}
"##;
    let dir = temp_dir("keep_focus");
    let path = dir.join("k.rt");
    fs::write(&path, src).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(ok, "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `ui_var` entrega valores al CSS sin usar el atributo `style`, que una CSP estricta bloquea.
#[test]
fn e2e_css_variables_reach_the_style_and_change_with_the_view() {
    let src = r##"module v
import "std/app"
import "std/dom"
import "std/test"
fn bar(m: int) -> VNode {
    let node = ui_leaf("i", "barra", "x")
    if m == 2 { node } else { ui_var(ui_var(node, "--v-avance", "0%"), "--v-avance", "${m * 40}%") }
}
fn view(m: int, send: fn(int)) -> VNode {
    ui_el("main", "", [bar(m), ui_btn("", "Más", || send(m + 1))])
}
export fn init() { let _s = app_run("#app", 0, |_m: int, n: int| -> int { n }, view) }
fn mal() { let _n = ui_var(ui_leaf("i", "", ""), "color", "red") }
test "cambia" {
    init()
    assert(test_attr(".barra", "--v-avance") == "0%", "inicio")
    test_click("Más") assert(test_attr(".barra", "--v-avance") == "40%", "cambio")
    test_click("Más") assert(test_attr(".barra", "--v-avance") == "", "sin variable")
}
test "nombre" { mal() }
"##;
    let dir = temp_dir("css_vars");
    let path = dir.join("v.rt");
    fs::write(&path, src).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(!ok);
        assert!(!text.contains("FAIL cambia"), "{}", text);
        assert!(text.contains("FAIL nombre") && text.contains("1 "), "{}", text);
    }
    let html = rtplus::prerender::prerender_file(&path, &rtplus::prerender::PrerenderOptions::default()).unwrap();
    assert!(html.contains(r#"<i class="barra" style="--v-avance:0%">x</i>"#), "{}", html);

    // `cmd_set_style` también admite variables, además de las propiedades de siempre.
    let src = "module s\nimport rt.dom_create(tag: str) -> int\n\
        export fn set(k: str, v: str) { let h = dom_create(\"a\") cmd_set_style(h, k, v) cmd_flush() }\n";
    let out = rtplus::compile_source("s.rt", src).unwrap();
    assert!(out.js_bridge.contains("setProperty(k, v)"));
    let _ = fs::remove_dir_all(&dir);
}

/// Las clases del kit llevan `rt-`, y quien use una antigua recibe un aviso, no un error.
#[test]
fn e2e_kit_classes_have_a_prefix_and_old_names_warn() {
    let root = env!("CARGO_MANIFEST_DIR");
    let css = fs::read_to_string(format!("{root}/src/std/kit.css")).unwrap();
    let mut classes = 0;
    // La primera línea es la de la capa, `rt.kit`.
    for part in css.split_once('\n').unwrap().1.split('.').skip(1) {
        if part.starts_with(|c: char| c.is_ascii_alphabetic()) {
            assert!(part.starts_with("rt-"), "clase sin prefijo: .{}", part.split('{').next().unwrap());
            classes += 1;
        }
    }
    assert!(classes > 50);

    let body = "fn v() -> VNode { ui_el(\"div\", \"card mia\", [ui_link(\"btn primary\", \"/\", \"a\", || {}), ui_leaf(\"p\", \"rt-card\", \"card\")]) }\n\
        export fn init() { ui_render(dom_query(\"#app\"), None, v()) }\n";
    let kit = rtplus::compile_source("k.rt", &format!("module k\nimport \"std/kit\"\nimport \"std/dom\"\n{body}")).unwrap();
    assert_eq!(kit.warnings.matches(": aviso: ").count(), 3, "{}", kit.warnings);
    assert!(kit.warnings.contains("k.rt:4:32: aviso: la clase 'card' ya no es del kit: ahora se llama 'rt-card'"), "{}", kit.warnings);
    // Sin el kit, esos nombres son de la aplicación.
    let own = rtplus::compile_source("k.rt", &format!("module k\nimport \"std/ui\"\nimport \"std/dom\"\n{body}")).unwrap();
    assert_eq!(own.warnings, "");
}

/// Al salir de un campo aparece su error. Si no tuviera el hueco reservado, los botones de debajo
/// bajarían antes de soltar el ratón y el clic se perdería.
#[test]
fn e2e_kit_keeps_room_for_the_field_error() {
    let css = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/std/kit.css")).unwrap();
    let rule = css.split(".rt-field-error {").nth(1).unwrap().split('}').next().unwrap();
    assert!(rule.contains("min-height: 1lh"), "{}", rule);

    // El elemento del error está siempre, también vacío.
    let src = r##"module f
import "std/app"
import "std/form"
import "std/test"
fn view(f: Form, send: fn(FormMsg)) -> VNode {
    ui_el("main", "", [form_input(f, "a", "Dato", [], send), form_checkbox(f, "b", "Casilla", send)])
}
test "hueco" {
    let f = form_new("f", [form_field("a", ""), form_field("b", "")])
    let _s = app_run("#app", f, |f: Form, m: FormMsg| form_update(f, [rule_required("a", "Falta")], m), view)
    assert(test_count(".rt-field-error") == 2 and test_text("#f-a-error") == "", "vacío")
}
"##;
    let dir = temp_dir("error_room");
    let path = dir.join("f.rt");
    fs::write(&path, src).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(ok, "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Una clase que no está en el CSS del proyecto suele ser una errata, así que se avisa.
#[test]
fn e2e_classes_without_css_warn() {
    let dir = std::env::temp_dir().join(format!("rtplus_css_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("estilos")).unwrap();
    let app = dir.join("app.rt");
    let body = |cls: &str| {
        format!(
            "module app\nimport \"std/ui\"\nimport \"std/dom\"\nimport \"std/test\"\n\
             fn v(tipo: str) -> VNode {{ ui_el(\"div\", \"{cls}\", [ui_leaf(\"p\", \"rt-card fila-\" + tipo, \"x\"), ui_leaf(\"p\", \"app-${{tipo}}\", \"x\")]) }}\n\
             export fn init() {{ ui_render(dom_query(\"#app\"), None, v(\"a\")) }}\n\
             test \"t\" {{ init() assert(test_count(\".solo-prueba\") == 0, \"n\") }}\n"
        )
    };
    let warnings = |cls: &str| {
        fs::write(&app, body(cls)).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("check").arg(&app).output().unwrap();
        assert!(out.status.success(), "un aviso no impide compilar");
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout)
    };
    let count = |cls: &str| warnings(cls).matches("no está en ningún .css").count();

    // Sin `rt.toml` o sin ningún `.css` no hay con qué comparar.
    fs::write(dir.join("estilos/app.css"), "/* .app-nota */ .app-total { & .app-hija { } }").unwrap();
    assert_eq!(count("app-totla"), 0);
    fs::write(dir.join("rt.toml"), "[build]\nentry = \"app.rt\"\n").unwrap();

    let text = warnings("app-totla app-hija");
    assert!(text.contains("app.rt:5:41: aviso: la clase 'app-totla' no está en ningún .css del proyecto"), "{}", text);
    assert!(text.contains("nota: ¿querías decir 'app-total'?"), "{}", text);
    assert_eq!(text.matches("no está en ningún .css").count(), 1, "{}", text);
    // Compartir el inicio no basta para parecerse, y lo que dice un comentario no es CSS.
    let text = warnings("app-nota");
    assert!(text.contains("'app-nota' no está") && text.contains("sección [css] de rt.toml"), "{}", text);
    // Se avisa una vez por clase; las que buscan las pruebas y las del kit valen, pero no sus erratas.
    assert_eq!(count("app-x app-x app-y"), 2);
    assert_eq!(count("solo-prueba rt-loading rt-btn"), 0);
    // También en las ramas de un `if` o un `match`, pero no los textos de su condición.
    fs::write(&app, "module app\nimport \"std/ui\"\nfn f(t: str, n: int) -> VNode { ui_leaf(\"p\", if t == \"cond\" { \"rama-a\" } else { \"app-total\" }, \"x\") }\n\
        fn g(n: int) -> VNode { ui_leaf(\"p\", match n { 0 => \"rama-b\", _ => \"rama-c\" }, \"x\") }\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("check").arg(&app).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && ["rama-a", "rama-b", "rama-c"].iter().all(|c| text.contains(&format!("'{c}' no está"))), "{}", text);
    assert_eq!(text.matches("no está en ningún .css").count(), 3, "{}", text);
    assert!(warnings("rt-buttns").contains("¿querías decir 'rt-buttons'"), "kit");

    fs::write(dir.join("rt.toml"), "[css]\nignore = [\"js-*\", \"suelta\"]\n").unwrap();
    assert_eq!(count("js-abrir suelta sueltas"), 1);
    fs::write(dir.join("rt.toml"), "").unwrap();

    // Tailwind: sin el CSS que genera no se puede saber; con él, las clases llevan escapes.
    fs::write(dir.join("estilos/entrada.css"), "@import \"tailwindcss\";").unwrap();
    assert_eq!(count("hover:w-1/2 p-1.5"), 0);
    fs::write(dir.join("app.css"), "/*! tailwindcss v4.3.5 */ .hover\\:w-1\\/2:hover { } .p-1\\.5 { }").unwrap();
    assert_eq!(count("group hover:w-1/2 p-1.5 p-2"), 1);

    let bad = rtplus::project::ProjectConfig::parse("[css]\nignore = \"a\"").unwrap_err();
    assert!(bad.contains("rt.toml:2: ignore debe ser una lista"), "{}", bad);
    assert!(rtplus::project::ProjectConfig::parse("[css]\nignorar = []").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_std_ref_shares_a_value_and_compares_by_identity() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (ok, text) in rtplus_test_both(&root.join("tests/fixtures/ref.rt")) {
        assert!(ok, "{}", text);
    }

    // También con alias, y un `Ref` propio se sigue comparando por contenido.
    check_in_both_targets(
        "ref_alias",
        "module m\nimport \"std/ref\" as caja\n\
         struct Ref<T> { valor: T }\n\
         export fn propia() -> bool { Ref { valor: 1 } == Ref { valor: 1 } }\n\
         export fn de_std() -> bool { caja.ref_new(1) == caja.ref_new(1) }\n\
         export fn tipo(n: int) -> int { let r: caja.Ref<int> = caja.ref_new(n)\n caja.ref_set(r, n * 2)\n caja.ref_get(r) }\n",
        "const env = {};",
        "assert.equal(e.propia(), 1); assert.equal(e.de_std(), 0); assert.equal(e.tipo(4), 8);",
    );

    expect_compile_error(
        "module m\nexport fn f() -> int { let mut n = 0\n let g = || { n = n + 1 }\n g()\n n }\n",
        "guárdala en una caja con 'ref_new' (std/ref)",
    );
    expect_compile_error(
        "module m\nexport fn f() { let n = 0\n n = 1 }\n",
        "declárala como 'let mut n = ...'",
    );
    expect_compile_error(
        "module m\nimport \"std/ref\"\njson struct A { x: Ref<int> }\nexport fn f() -> int { 1 }\n",
        "guarda el valor en lugar de la caja: 'ref_get' lo lee",
    );
}

/// `None` y `[]` toman su tipo de `<...>` o de un argumento anterior.
#[test]
fn e2e_empty_arguments_of_generic_functions_take_the_known_type() {
    check_in_both_targets(
        "generic_empty",
        r#"module m
import "std/ref"
struct N { a: str }
fn id<T>(x: T) -> T { x }
fn cual<T>(x: T, otro: Option<T>, xs: [T]) -> int { match otro { Some(_) => 1, None => len(xs) } }
export fn explicito() -> bool { id<Option<N>>(None) == None and len(id<[N]>([])) == 0 }
export fn deducido() -> int { cual(N { a: "x" }, None, []) }
export fn vaciar() -> bool {
    let r = ref_new(Some(N { a: "x" }))
    ref_set(r, None)
    ref_get(r) == None
}
"#,
        "const env = {};",
        "assert.equal(e.explicito(), 1); assert.equal(e.deducido(), 0); assert.equal(e.vaciar(), 1);",
    );
}

/// Los ciclos se liberan, y una caja que solo guarda un temporizador sobrevive a la limpieza.
#[test]
fn e2e_std_ref_cycles_are_freed_and_timers_keep_their_ref() {
    let src = r#"module m
import "std/ref"
import "std/time"
struct Nodo { nombre: str, sig: Ref<Option<Nodo>> }
mut vueltas: int = 0
mut visto: int = 0
fn ciclos() {
    let mut i = 0
    while i < 2000 {
        let a = Nodo { nombre: "a${i}", sig: ref_new<Option<Nodo>>(None) }
        let b = Nodo { nombre: "b${i}", sig: ref_new(Some(a)) }
        ref_set(a.sig, Some(b))
        i = i + 1
    }
}
fn tic(cuenta: Ref<int>) {
    ciclos()
    ref_update(cuenta, |n: int| n + 1)
    vueltas = vueltas + 1
    if vueltas < 300 {
        let _id = time_set_timeout(0, || tic(cuenta))
    } else {
        visto = ref_get(cuenta)
    }
}
export fn init() { tic(ref_new(1000)) }
export fn resultado() -> int { visto }
"#;
    let dir = temp_dir("ref_gc");
    for (release, tail_calls) in [(false, true), (true, true), (true, false)] {
        let opts = CompileOptions { release, tail_calls, target: Target::Wasm, ..CompileOptions::default() };
        let out = rtplus::compile_source_with_options("m.rt", src, &opts).unwrap();
        fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("m.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import assert from "node:assert/strict";
import fs from "node:fs";
import {{ loadRtModule }} from {mjs:?};
const m = await loadRtModule(fs.readFileSync({wasm:?}));
m.exports.init();
for (let i = 0; i < 5000 && !m.exports.resultado(); i++) await new Promise((r) => setTimeout(r, 2));
assert.equal(m.exports.resultado(), 1300);
const mb = m.exports.memory.buffer.byteLength / 2 ** 20;
assert.ok(mb < 16, `memoria: ${{mb}} MB`);
console.log("OK");
"#,
            mjs = dir.join("m.mjs").to_string_lossy(),
            wasm = dir.join("m.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "OK", "release {release}, tail_calls {tail_calls}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Un programa que agota su memoria lo dice, conserva el último modelo y sigue respondiendo.
#[test]
fn e2e_memory_cap_stops_with_its_own_error_and_the_app_recovers() {
    let src = r##"
module app
import "std/app"

struct M { n: int, datos: [str], filas: int }
enum G { Mas, Lleno, Vista, Fuera }

fn texto(n: int) -> str {
    let mut t = "0123456789abcdef"
    let mut i = 0
    while i < n { t = t + t i = i + 1 }
    t
}
fn update(m: M, g: G) -> M {
    match g {
        G::Mas => M { ..m, n: m.n + 1 },
        G::Lleno => {
            let xs: [str] = []
            let mut i = 0
            while i < 100000 { push(xs, texto(12) + int_to_str(i)) i = i + 1 }
            M { ..m, datos: xs }
        },
        G::Vista => M { ..m, filas: 1000000 },
        G::Fuera => M { ..m, filas: 0 },
    }
}
fn view(m: M, send: fn(G)) -> VNode {
    let hijos: [VNode] = [ui_btn("mas", "${m.n}", || send(G::Mas)), ui_btn("lleno", "x", || send(G::Lleno)), ui_btn("vista", "x", || send(G::Vista))]
    let mut i = 0
    while i < m.filas { push(hijos, ui_leaf("p", "", "fila ${i}")) i = i + 1 }
    ui_el("main", "", hijos)
}
export fn init() { let _s = app_run("#app", M { n: 0, datos: [], filas: 0 }, update, view) }
export fn guarda() -> int { let xs: [str] = [] let mut i = 0 while i < 60 { push(xs, texto(12)) i = i + 1 } len(xs) }
"##;
    let checks = r#"
app.init();
const boton = (i) => root.kids[0].kids[i];
const sinMemoria = (f) => assert.throws(f, (e) => e.rtMemory === true && /sin memoria($|, código \S+:M16$|, .* tope de 16 MB \(max_memory en rt.toml\))/.test(e.message));
for (let vuelta = 0; vuelta < 6; vuelta++) {
  for (const i of [1, 2]) {
    sinMemoria(() => boton(i).fire("click"));
    await turn();
    assert.ok(mb() <= 16, `memoria: ${mb()} MB`);
    assert.equal(root.kids.length, 1);
    assert.equal(root.kids[0].kids.length, 3);
    const antes = Number(boton(0).textContent);
    boton(0).fire("click");
    assert.equal(boton(0).textContent, String(antes + 1));
    await turn();
    // La memoria del intento fallido vuelve a estar libre.
    assert.equal(app.guarda(), 60);
    await turn();
  }
}
assert.equal(boton(0).textContent, "12");
"#;
    for (release, target) in [(false, Target::Wasm), (true, Target::Wasm), (false, Target::WasmGc), (true, Target::WasmGc)] {
        let options = CompileOptions { release, max_memory: 16, target, ..CompileOptions::default() };
        check_with_dom_options("tope", src, &options, "console: { error() {}, log() {} }", checks);
    }
}

/// Según cuánta memoria falte, falla la vista, el dibujo o hasta rehacer la pantalla. En todos
/// los casos vuelve el último modelo.
#[test]
fn e2e_memory_cap_recovers_wherever_it_runs_out() {
    let src = r##"
module app
import "std/app"

struct M { n: int, filas: int }
enum G { Mas, Filas(int) }
fn update(m: M, g: G) -> M { match g { G::Mas => M { ..m, n: m.n + 1 }, G::Filas(f) => M { ..m, filas: f } } }
fn view(m: M, send: fn(G)) -> VNode {
    let hijos: [VNode] = [ui_btn("mas", "${m.n}", || send(G::Mas))]
    let mut i = 0
    while i < m.filas { push(hijos, ui_leaf("p", "", "fila ${i}")) i = i + 1 }
    ui_el("main", "", hijos)
}
mut envia: Option<fn(G)> = None
export fn init() { envia = Some(app_run("#app", M { n: 0, filas: 2000 }, update, view)) }
export fn filas(n: int) { match envia { Some(s) => s(G::Filas(n)), None => {} } }
"##;
    let env = r#"
  console: { error() {}, log() {} },
  queueMicrotask: (f) => { calls.push(1); queueMicrotask(f); },
"#;
    let checks = r#"
app.init();
await turn();
let clics = 0, fallos = 0;
for (let n = 34000; n < 80000; n += 3000) {
  try { app.filas(n); } catch (e) { assert.ok(e.rtMemory, e.message); fallos++; }
  await turn();
  if (root.kids[0].kids.length !== 2001) { app.filas(2000); await turn(); }
  assert.equal(root.kids.length, 1);
  assert.equal(root.kids[0].kids.length, 2001);
  root.kids[0].kids[0].fire("click");
  assert.equal(root.kids[0].kids[0].textContent, String(++clics));
  await turn();
  assert.ok(mb() <= 16, `memoria: ${mb()} MB`);
}
assert.ok(calls.length > 0 && fallos > calls.length, `${fallos} fallos, ${calls.length} sin poder rehacer la pantalla`);
"#;
    let options = CompileOptions { max_memory: 16, target: Target::Wasm, ..CompileOptions::default() };
    check_with_dom_options("tope_fases", src, &options, env, checks);
}

/// Cerca del tope se limpia más a menudo, pero un programa que cabe sigue funcionando.
#[test]
fn e2e_memory_cap_is_declared_and_long_loops_fit_under_it() {
    let src = r#"module m
export fn vuelve(n: int) -> int {
    let vivos: [str] = []
    let mut i = 0
    while i < 20000 { push(vivos, "vivo ${i}") i = i + 1 }
    let mut suma = 0
    i = 0
    while i < n { let t = "texto que se tira ${i}" suma = (suma + str_len(t)) % 1000 i = i + 1 }
    str_len(vivos[19999]) + suma * 0
}
export fn nada() -> int { let mut xs: [int] = [] while true { push(xs, 1) } len(xs) }
"#;
    let dir = temp_dir("tope_puro");
    let options = CompileOptions { max_memory: 16, target: Target::Wasm, ..CompileOptions::default() };
    let out = rtplus::compile_source_with_options("m.rt", src, &options).unwrap();
    fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
    let script = format!(
        r#"
import assert from "node:assert/strict";
import fs from "node:fs";
const {{ instance: {{ exports: e }} }} = await WebAssembly.instantiate(fs.readFileSync({:?}), {{ rt: {{ __rt_trap(m) {{ throw new Error("aviso " + m); }} }} }});
assert.equal(e.vuelve(1000), 10);
// El módulo declara su tope: ni JavaScript puede pasar de él.
assert.throws(() => e.memory.grow(256), RangeError);
assert.throws(() => e.nada(), /aviso -2/);
assert.ok(e.memory.buffer.byteLength <= 16 << 20);
console.log("OK");
"#,
        dir.join("m.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&script), "OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_unfiltered_html_and_raw_memory_need_a_permission() {
    let html = "module m\nimport rt.dom_set_html(id: str, h: str)\n";
    let memory = "'mem_load_i32' accede a la memoria sin comprobaciones";
    let cases = [
        (format!("{html}export fn f() {{ dom_set_html(\"a\", \"<b>\") }}"), "'dom_set_html' inserta HTML sin filtrar"),
        (format!("{html}fn usa(g: fn(str, str)) {{ g(\"a\", \"b\") }}\nexport fn f() {{ usa(dom_set_html) }}"), "'dom_set_html' inserta HTML"),
        ("module m\nimport rt.dom_set_html(id: str, h: str) as pon\nexport fn f() { pon(\"a\", \"b\") }".to_string(), "HTML sin filtrar"),
        ("module m\nexport fn f() { cmd_set_html(1, \"<b>\") }".to_string(), "'cmd_set_html' inserta HTML"),
        ("module m\nexport fn f() -> i32 { mem_load_i32(8) }".to_string(), memory),
        ("module m\nexport fn f() { mem_store_i32(8, 1) }".to_string(), "'mem_store_i32' accede a la memoria"),
    ];
    for (src, expected) in &cases {
        expect_compile_error(src, expected);
        expect_compile_error(src, "allow = [");
        let allowed = CompileOptions { allow_html: true, allow_memory: true, ..CompileOptions::default() };
        if let Err(e) = rtplus::compile_source_with_options("m.rt", src, &allowed) {
            panic!("con permiso debe compilar: {}\n{}", src, e);
        }
    }
    // Declararla sin usarla no molesta.
    rtplus::compile_source("m.rt", &format!("{html}export fn f() -> int {{ 1 }}")).unwrap();
}

#[test]
fn e2e_project_permissions_reach_check_build_and_test() {
    let dir = temp_dir("permisos");
    fs::write(
        dir.join("app.rt"),
        "module app\nimport rt.dom_set_html(id: str, h: str)\nexport fn f() { dom_set_html(\"a\", \"<b>x</b>\") }\ntest \"suma\" { assert(1 + 1 == 2, \"suma\") }\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.into_owned())
    };
    let commands: [&[&str]; 3] = [&["check", "app.rt"], &["build", "app.rt", "--out-dir", "dist"], &["test", "app.rt"]];
    for args in commands {
        let (ok, text) = run(args);
        assert!(!ok && text.contains("allow = [\"html\"]"), "{:?}\n{}", args, text);
    }
    fs::write(dir.join("rt.toml"), "[build]\nmax_memory = 64\n\n[security]\nallow = [\"html\"]\n").unwrap();
    for args in commands {
        let (ok, text) = run(args);
        assert!(ok, "{:?}\n{}", args, text);
    }
    for (bad, expected) in [
        ("[build]\nmax_memory = 8\n", "entre 16 y 4095"),
        ("[build]\nmax_memory = mucho\n", "entre 16 y 4095"),
        ("[security]\nallow = [\"todo\"]\n", "permiso desconocido"),
        ("[security]\ncsp = \"fuerte\"\n", "csp desconocida"),
        ("[security]\npermitir = 1\n", "clave desconocida"),
    ] {
        fs::write(dir.join("rt.toml"), bad).unwrap();
        let (ok, text) = run(&["build", "app.rt", "--out-dir", "dist"]);
        assert!(!ok && text.contains(expected), "{}\n{}", bad, text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `script` y `base` no se crean ni con el nombre calculado al ejecutar.
#[test]
fn e2e_dangerous_tags_are_replaced_by_an_inert_one() {
    let src = r##"
module app
import "std/ui"
import rt.dom_create(tag: str) -> int
import rt.dom_append(p: int, c: int)

export fn init(tag: str) {
    let _m = ui_render(dom_query("#app"), None, ui_el("main", "", [ui_leaf(tag, "", "x"), ui_leaf("i", "", "y")]))
    dom_append(dom_query("#app"), dom_create(tag))
}
"##;
    let checks = r#"
for (const [tag, esperado] of [["script", "template"], ["SCRIPT", "template"], ["svg:script", "template"], ["base", "template"], ["basefont", "basefont"], ["b", "b"]]) {
  root.first = root.last = null; avisos.length = 0;
  app.init(mod.writeStr(tag));
  assert.deepEqual([root.kids[0].kids[0].tag, root.kids[1].tag], [esperado, esperado], tag);
  assert.equal(avisos.length, esperado === "template" ? 2 : 0);
}
"#;
    let env = "console: { error(t) { avisos.push(t); }, log() {} }";
    check_with_dom("etiquetas", src, Target::Wasm, env, checks);
}

#[test]
fn e2e_dev_server_sends_security_headers() {
    let dir = temp_dir("cabeceras");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    let toml = fs::read_to_string(proj.join("rt.toml")).unwrap();
    for (csp, enforced, report) in [("strict", true, false), ("report", false, true), ("off", false, false)] {
        fs::write(proj.join("rt.toml"), toml.replace("\"strict\"", &format!("{:?}", csp))).unwrap();
        let server = DevServer::start(&proj, &[]);
        let (_, page) = server.request("GET", "/");
        assert_eq!(page.contains("\r\nContent-Security-Policy: default-src 'none'"), enforced, "{}", csp);
        assert_eq!(page.contains("\r\nContent-Security-Policy-Report-Only: "), report, "{}", csp);
        assert!(page.contains("\r\nX-Content-Type-Options: nosniff\r\n"));
        // La recarga va en su archivo: la política bloquea el código escrito en la página.
        assert!(page.contains("<script src=\"/__rt_reload.js\"></script>") && !page.contains("<script>"));
        let (status, js) = server.request("GET", "/__rt_reload.js");
        assert!(status == 200 && js.contains("EventSource"));
        assert!(server.request("GET", "/dist/main.wasm").1.contains("nosniff"));
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `memory.copy` mueve bien tramos que se pisan, textos vacíos y listas de 4 y 8 bytes.
#[test]
fn e2e_bulk_memory_copies_texts_and_lists() {
    let src = r#"module m
fn rep(n: int) -> str { let mut t = "" let mut i = 0 while i < n { t = t + char_to_str(97 + i % 26) i = i + 1 } t }
export fn textos() -> str {
    let a = rep(300)
    let b = str_slice(a, 1, 299) + "" + a + str_concat(["", "ñ", a, "fin"])
    "${str_len(b)} ${str_slice(b, 296, 302)} ${str_slice(b, 595, 602)} ${str_slice(a, 5, 5) == ""} ${a == rep(300)}"
}
export fn listas() -> str {
    let xs: [int] = []
    let ys: [float] = []
    let mut i = 0
    while i < 100 { push(xs, i) push(ys, (i as float) / 2.0) i = i + 1 }
    remove_at(xs, 0)
    remove_at(xs, 50)
    remove_at(xs, len(xs) - 1)
    remove_at(ys, 10)
    remove_at(ys, 98)
    let mut suma = 0
    for x in xs { suma = suma + x }
    "${len(xs)} ${xs[0]} ${xs[49]} ${xs[50]} ${suma} ${len(ys)} ${ys[9]} ${ys[10]} ${ys[97]}"
}
"#;
    // 4950 menos 0, 51 y 99.
    let checks = r#"
const a = "abcdefghijklmnopqrstuvwxyz".repeat(12).slice(0, 300);
const b = Buffer.from(a.slice(1, 299) + a + "ñ" + a + "fin");
assert.equal(str(e.textos()), `${b.length} ${b.subarray(296, 302)} ${b.subarray(595, 602)} true true`);
assert.equal(str(e.listas()), "97 1 50 52 4800 98 4.5 5.5 49");
"#;
    check_in_both_targets("bloque", src, "const env = {};", checks);
    let out = rtplus::compile_source("m.rt", src).unwrap();
    assert!(out.wat_text.contains("memory.copy") && !out.wat_text.contains("sin traducir"));
}

/// Una tabla con `table_state_scroll` solo dibuja las filas a la vista, y lo dice a los lectores
/// de pantalla. La página simulada mide 20 px por fila y 200 px de tabla.
#[test]
fn e2e_table_scroll_draws_only_visible_rows() {
    let src = r##"
module app
import "std/app"
import "std/table"

struct M { t: TableState, n: int }
enum G { T(TableMsg), N(int) }
fn update(m: M, g: G) -> M { match g { G::T(x) => M { ..m, t: table_update(m.t, x) }, G::N(n) => M { ..m, n: n } } }
fn view(m: M, send: fn(G)) -> VNode {
    let rows: [int] = []
    let mut i = 0
    while i < m.n { push(rows, i) i = i + 1 }
    let t = Table<int> {
        id: "t", caption: "Números",
        columns: [table_col("n", "N", |x: int| ui_leaf("b", "", int_to_str(x)), |a: int, b: int| a < b)],
        row_key: |x: int| int_to_str(x), row_name: |x: int| int_to_str(x), selectable: true, labels: table_labels_es(),
    }
    table_view<int>(t, m.t, table_local<int>(t, m.t, rows, |x: int, q: str| str_contains(int_to_str(x), q)), |x: TableMsg| send(G::T(x)))
}
mut envia: Option<fn(G)> = None
fn manda(g: G) { match envia { Some(s) => s(g), None => {} } }
export fn init() { envia = Some(app_run("#app", M { t: table_state_scroll("n", false), n: 10000 }, update, view)) }
export fn cuantas(n: int) { manda(G::N(n)) }
export fn busca(q: str) { manda(G::T(TableMsg::Query(q))) }
export fn paginas() { manda(G::T(TableMsg::Page(1))) }
"##;
    let env = r#"console: { error(t) { avisos.push(t); }, log() {} },"#;
    let checks = r#"
const todos = (e) => e.kids.flatMap((k) => [k, ...todos(k)]);
const de = (f) => todos(root).filter(f);
Object.defineProperty(El.prototype, "isConnected", { get() { return true; } });
El.prototype.contains = function (e) { for (; e; e = e.parent) if (e === this) return true; return false; };
El.prototype.hasAttribute = function (k) { return k in this.attrs; };
El.prototype.focus = function () { document.activeElement = this; };
El.prototype.querySelectorAll = () => de((e) => e.tag === "tr" && e.attrs["aria-rowindex"]);
El.prototype.getBoundingClientRect = function () { const top = 20 * Number(this.attrs["aria-rowindex"]); return { top, bottom: top + 20 }; };
app.init();
const caja = de((e) => e.attrs.class?.includes("rt-table-window"))[0];
Object.assign(caja, { scrollTop: 0, clientHeight: 200 });
const filas = () => de((e) => e.tag === "tr" && e.attrs["aria-rowindex"]).map((e) => Number(e.attrs["aria-rowindex"]) - 2);
const huecos = () => de((e) => e.attrs.class === "rt-table-gap").map((e) => Number(e.vars["--rt-table-gap"].replace("px", "")));
const mide = async () => { const f = filas(); assert.ok(f.every((x, i) => x === f[0] + i), "seguidas"); return [f[0], f.length, huecos()]; };
await turn();
assert.deepEqual(await mide(), [0, 31, [9969 * 20]]);
assert.equal(de((e) => e.tag === "table")[0].attrs["aria-rowcount"], "10001");
assert.deepEqual([caja.attrs.tabindex, caja.attrs.role, caja.attrs["aria-label"]], ["0", "region", "Números"]);
// Un desplazamiento corto no vuelve a dibujar; uno largo, sí.
caja.scrollTop = 100; caja.fire("scroll", { type: "scroll" });
assert.equal(filas()[0], 0);
caja.scrollTop = 100000; caja.fire("scroll", { type: "scroll" }); await turn();
assert.deepEqual(await mide(), [4980, 51, [4980 * 20, 4969 * 20]]);
// La fila con el foco se va: el foco pasa a la tabla.
document.activeElement = de((e) => e.tag === "input")[3];
caja.scrollTop = 0; caja.fire("scroll", { type: "scroll" });
assert.equal(document.activeElement, caja);
// Marcar todas marca también las que no están dibujadas.
const todas = de((e) => e.tag === "input")[0];
todas.checked = true; todas.type = "checkbox"; todas.fire("change", { type: "change" }); await turn();
assert.equal(de((e) => e.attrs.class === "rt-selected").length, filas().length);
// Buscar vuelve arriba. Si llegan menos filas, no queda ninguna zona vacía.
caja.scrollTop = 150000; caja.fire("scroll", { type: "scroll" }); await turn();
app.busca(mod.writeStr("99")); await turn();
assert.equal(caja.scrollTop, 0);
assert.equal(filas()[0], 0);
assert.equal(de((e) => e.attrs.role === "status")[0].textContent, "1 a 280 de 280");
app.busca(mod.writeStr("")); await turn();
caja.scrollTop = 150000; caja.fire("scroll", { type: "scroll" }); await turn();
app.cuantas(100); caja.scrollTop = 1800; await turn();
assert.ok(filas()[0] <= 90 && filas().at(-1) === 99, `${filas()}`);
app.cuantas(0); await turn();
assert.equal(de((e) => e.attrs.class === "rt-table-empty").length, 1);
assert.deepEqual(avisos, []);
"#;
    // El DOM mínimo guarda las variables CSS aparte.
    let vars = "Object.defineProperty(El.prototype, \"style\", { get() { const v = this.vars ??= {}; return { setProperty: (k, x) => { v[k] = x; }, removeProperty: (k) => { delete v[k]; } }; } });";
    check_with_dom("tabla_visible", src, Target::Wasm, env, &format!("{vars}\n{checks}"));

    // Quien no usa tablas no recibe el código de las filas visibles.
    let js = |src: &str| rtplus::compile_source("m.rt", src).unwrap().js_bridge;
    let other = "module m\nimport \"std/app\"\nfn v(_m: int, s: fn(int)) -> VNode { ui_on_focus(ui_btn(\"\", \"\", || s(1)), || {}) }\nexport fn init() { let _s = app_run(\"#app\", 0, |a: int, _g: int| a, v) }";
    assert!(js(src).contains("rowsDrawn") && !js(other).contains("rows") && !js(other).contains('@'));
}

/// Los errores de ejecución dicen archivo, línea, columna y causa. En la versión para publicar
/// lo dice `rtplus error` a partir del código.
#[test]
fn e2e_runtime_errors_say_file_place_and_reason() {
    let dir = temp_dir("errores");
    fs::create_dir_all(dir.join("app")).unwrap();
    fs::write(
        dir.join("util.rt"),
        "module util\n\npub fn tercero(xs: [int]) -> int {\n    xs[2]\n}\n",
    )
    .unwrap();
    let main = r#"module app
import "../util.rt"
import "std/decimal"
import rt.dom_set_text(id: str, t: str)
export fn otro(n: int) -> int { let mut xs: [int] = [] while len(xs) < n { push(xs, 1) } tercero(xs) }
export fn div(a: int, b: int) -> int { a / b }
export fn resto(a: int, b: int) -> int { a % b }
export fn div64(a: i64, b: i64) -> i64 { a / b }
export fn resto64(a: i64, b: i64) -> i64 { a % b }
export fn menos(a: int) -> int { a / -1 }
export fn tercio(a: int) -> int { a / 3 }
export fn entero(x: float) -> int { x as int }
export fn largo(x: float) -> i64 { x as i64 }
export fn grande() -> str { dec_text(dec_add(dec(9223372036854775807, 0), dec_int(1))) }
fn baja(n: int) -> int { if n < 0 { 0 } else { 1 + baja(n + 1) } }
export fn hondo() -> int { baja(0) }
export fn hola() { dom_set_text("a", "b") }
"#;
    fs::write(dir.join("app/app.rt"), main).unwrap();
    for release in [false, true] {
        let opts = CompileOptions { release, target: Target::Wasm, ..CompileOptions::default() };
        let out = rtplus::compile_file_with_options(&dir.join("app/app.rt"), &opts).unwrap();
        // La ruta del equipo donde se compila no llega a la página.
        assert!(!out.js_bridge.contains(&*dir.to_string_lossy()), "{}", out.js_bridge);
        // Lo que se publica no dice de qué archivo es cada fallo, ni el texto de los avisos.
        let public = out.js_bridge.clone() + &String::from_utf8_lossy(&out.wasm_bytes);
        for secret in ["util.rt", "app.rt", "std/decimal", "el decimal es demasiado grande"] {
            assert_eq!(public.contains(secret), !release, "{secret}");
        }
        fs::write(dir.join("a.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("a.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
{helper}const seen = [];
const e = decoded((await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ console: {{ error: (m) => seen.push(say(m)), log() {{}} }} }})).exports);
const lo = -(2 ** 31), min = -(2n ** 63n), INT = "no cabe en 'int' (de -2147483648 a 2147483647)", NAN = "o no es un número (NaN)";
const bad = [
  [() => e.otro(2), "../util.rt:4:5: el índice 2 está fuera de la lista, que tiene 2 elementos"],
  [() => e.otro(1), "../util.rt:4:5: el índice 2 está fuera de la lista, que tiene 1 elemento"],
  [() => e.otro(0), "../util.rt:4:5: el índice 2 está fuera de la lista, que está vacía"],
  [() => e.div(1, 0), "app.rt:6:40: división entre cero"],
  [() => e.div(lo, -1), "app.rt:6:40: el resultado " + INT],
  [() => e.resto(1, 0), "app.rt:7:42: división entre cero"],
  [() => e.div64(1n, 0n), "app.rt:8:42: división entre cero"],
  [() => e.div64(min, -1n), "app.rt:8:42: el resultado no cabe en 'i64'"],
  [() => e.resto64(1n, 0n), "app.rt:9:44: división entre cero"],
  [() => e.menos(lo), "app.rt:10:34: el resultado " + INT],
  ...[2147483648, -2147483649, NaN, Infinity].map((x) => [() => e.entero(x), "app.rt:12:37: el decimal no cabe en 'int' " + NAN]),
  ...[2 ** 63, -(2 ** 63) - 2048, NaN, -Infinity].map((x) => [() => e.largo(x), "app.rt:13:36: el decimal no cabe en 'i64' " + NAN]),
  [() => e.grande(), "std/decimal:48:9: el decimal es demasiado grande"],
];
for (const [f, text] of bad) {{
  assert.throws(f, {{ message: "rt+ se detuvo en " + text }});
  assert.equal(seen.pop(), "rt+ se detuvo en " + text);
}}
// Los valores del borde siguen siendo válidos.
assert.deepEqual([e.otro(3), e.div(lo, 1), e.div(-7, 2), e.resto(lo, -1), e.resto(-7, 2), e.menos(5), e.tercio(lo)], [1, lo, -3, 0, -1, -5, -715827882]);
assert.deepEqual([e.div64(min, 1n), e.resto64(min, -1n)], [min, 0n]);
assert.deepEqual([e.entero(2147483647.9), e.entero(-2147483648.9), e.entero(-0.5)], [2147483647, lo, 0]);
assert.deepEqual([e.largo(-(2 ** 63)), e.largo(2 ** 62)], [min, 2n ** 62n]);
assert.throws(() => e.hondo(), (err) => err instanceof RangeError && err.stack.includes(err.message)
  && err.message.startsWith("rt+ se detuvo en app.rt:15: demasiadas llamadas anidadas; la última, a 'baja'."));
assert.equal(seen.length, 1);
console.log("OK");
"#,
            helper = decoded_exports(&dir, &out),
            mjs = dir.join("a.mjs").to_string_lossy(),
            wasm = dir.join("a.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "OK", "release={}", release);
    }

    // Una división no obliga a cargar el puente en un módulo que solo hace cuentas.
    let pure = rtplus::compile_source("p.rt", "module p\nexport fn f(a: int, x: float) -> int { a / (x as int) }\n").unwrap();
    assert!(!pure.wat_text.contains("(import"), "{}", pure.wat_text);
    assert!(!pure.js_bridge.contains("se detuvo"), "{}", pure.js_bridge);

    for bad in ["1 / 0", "a % 0", "(a as i64 / 0) as int"] {
        let err = rtplus::compile_source("c.rt", &format!("module c\nexport fn f(a: int) -> int {{ {bad} }}\n")).err().unwrap();
        assert_eq!(err.matches("error:").count(), 1, "{err}");
        assert!(err.contains("c.rt:2:") && err.contains("división entre cero"), "{bad}:\n{err}");
    }

    // `rtplus test` da la misma causa y el mismo lugar.
    let tests = dir.join("t.rt");
    fs::write(&tests, "module t\nimport \"./util.rt\"\nfn baja(n: int) -> int { 1 + baja(n + 1) }\ntest \"lista\" { let _n = tercero([1]) }\ntest \"honda\" { let _n = baja(0) }\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["test", "--no-wasm-gc"]).arg(&tests).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("FAIL lista: el índice 2 está fuera de la lista, que tiene 1 elemento (util.rt:4:5)"), "{text}");
    assert!(text.contains("FAIL honda: demasiadas llamadas anidadas; la última, a 'baja'"), "{text}");
    assert!(text.contains("sin parar (t.rt:3)"), "{text}");
    assert!(out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let _ = fs::remove_dir_all(&dir);
}

/// La recursión sin fin y la memoria agotada dicen archivo y línea del programa, también con
/// `--release` y aunque ocurran dentro de `std`. En la versión para publicar lo dice `rtplus error`.
#[test]
fn e2e_deep_recursion_and_memory_say_where() {
    let dir = temp_dir("lugares");
    fs::write(dir.join("otro.rt"), r#"module otro
fn sube(n: int) -> int { 1 + baja(n) }
pub fn baja(n: int) -> int {
    let m = n * 0

    1 + sube(m)
}
"#).unwrap();
    let main = r#"module app
import "./otro.rt"
import "std/list"
import rt.dom_set_text(id: str, t: str)
fn arbol(xs: [int]) -> int {
    let n = list_filter(xs, |x: int| x >= arbol(xs))
    len(n)
}
export fn cruzada() -> int { baja(0) }
export fn en_std() -> int { arbol([1]) }
export fn propia() -> int {
    let mut xs: [str] = []
    let mut i = 0
    while i >= 0 {
        push(xs, int_to_str(i))
        i = i + 1
    }
    i
}
export fn de_std() -> int {
    let mut xs: [[int]] = []
    while len(xs) >= 0 {
        push(xs, list_map([1, 2, 3, 4], |x: int| x + 1))
    }
    0
}
export fn hola() { dom_set_text("a", "b") }
"#;
    fs::write(dir.join("app.rt"), main).unwrap();
    for release in [false, true] {
        let opts = CompileOptions { release, max_memory: 16, target: Target::Wasm, ..CompileOptions::default() };
        let out = rtplus::compile_file_with_options(&dir.join("app.rt"), &opts).unwrap();
        // Lo que se publica no dice los archivos ni las funciones que no se exportan.
        let public = out.js_bridge.clone() + &String::from_utf8_lossy(&out.wasm_bytes);
        for secret in ["app.rt", "otro.rt", "std/list", "sube", "baja", "arbol", "list_filter"] {
            assert!(!release || !public.contains(secret), "{secret}");
        }
        fs::write(dir.join("a.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("a.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule, explain }} = await import({mjs:?});
{helper}const e = decoded((await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ console: {{ error() {{}}, warn() {{}}, log() {{}} }} }})).exports);
const deja = Error.stackTraceLimit;
assert.throws(e.cruzada, (x) => /^rt\+ se detuvo en otro\.rt:[26]: demasiadas llamadas anidadas; la última, a '(sube|baja)'\./.test(x.message) && x.rtCol === ({release} ? undefined : 0));
assert.throws(e.en_std, /^RangeError: rt\+ se detuvo en app\.rt:6: demasiadas llamadas anidadas; la última, a /);
for (const [f, line] of [["propia", 15], ["de_std", 23]]) {{
  const exports = decoded((await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ console: {{ error() {{}}, log() {{}} }} }})).exports);
  assert.throws(exports[f], {{ message: `rt+ se detuvo en app.rt:${{line}}: sin memoria, el programa llegó a su tope de 16 MB (max_memory en rt.toml). Ahí se agotó, pero lo que la ocupa puede estar en otra parte` }});
}}
assert.equal(Error.stackTraceLimit, deja);

// Los mismos errores con la pila que escriben Firefox y Safari, y con una que no se entiende.
let real;
try {{ (await WebAssembly.instantiate(fs.readFileSync({wasm:?}), {{ rt: new Proxy({{}}, {{ get: () => () => {{}} }}) }})).instance.exports.cruzada(); }} catch (x) {{ real = x.stack; }}
const marcos = [...real.matchAll(/wasm-function\[(\d+)\]:(0x[\da-f]+)/g)];
assert.ok(marcos.length > 2);
const con = (message, stack) => say(explain(Object.assign(new Error(message), {{ stack }})).message);
const firefox = con("too much recursion", marcos.map((m) => `sube@http://localhost/a.wasm:${{m[0]}}`).join("\n"));
assert.match(firefox, /^rt\+ se detuvo en otro\.rt:[26]: demasiadas llamadas anidadas; la última, a '(sube|baja)'\./);
const safari = con("Maximum call stack size exceeded.", marcos.map((m) => `<?>.wasm-function[${{m[1]}}]@[wasm code]`).join("\n"));
assert.match(safari, /^rt\+ se detuvo en otro\.rt:[23]: demasiadas llamadas anidadas; la última, a '(sube|baja)'\./);
// Con los nombres dentro del `.wasm`, Safari da el nombre en vez del número.
if (!{release}) assert.match(con("Maximum call stack size exceeded.", "<?>.wasm-function[m1__baja]@[wasm code]\n".repeat(3)), /en otro\.rt:3: .* a 'baja'\./);
for (const rara of ["", "nada", undefined, "wasm-function[999]:0x1", "wasm-function[zz]"])
  assert.equal(con("too much recursion", rara), "rt+ se detuvo: demasiadas llamadas anidadas" + ({release} ? "" : ". Revisa que ninguna función se llame a sí misma sin parar"));
console.log("OK");
"#,
            mjs = dir.join("a.mjs").to_string_lossy(),
            wasm = dir.join("a.wasm").to_string_lossy(),
            helper = decoded_exports(&dir, &out),
        );
        assert_eq!(run_node(&script), "OK", "release={}", release);
    }
    // Un módulo que solo hace cuentas y no se llama a sí mismo no lleva la tabla.
    let pure = rtplus::compile_source("p.rt", "module p\nfn g(a: int) -> int { a + 1 }\nexport fn f(a: int) -> int { g(g(a)) }\n").unwrap();
    assert!(!pure.js_bridge.contains("CALLS"), "{}", pure.js_bridge);
    let _ = fs::remove_dir_all(&dir);
}

/// El navegador admite 50 000 variables por función, contando parámetros y las del compilador.
#[test]
fn e2e_too_many_variables_is_a_compile_error() {
    let src = |n: usize| {
        let sums = "a + 1, ".repeat(n);
        format!("module m\nexport fn muchas(a: int) -> int {{\n  let xs = [{sums}]\n  len(xs)\n}}\n")
    };
    // Las cuatro que faltan: `a`, `xs` y dos del compilador. Cada suma añade otra.
    let ok = rtplus::compile_source_with_options("m.rt", &src(49_996), &CompileOptions { target: Target::Wasm, ..CompileOptions::default() }).unwrap();
    let file = temp_dir("variables").join("m.wasm");
    fs::write(&file, &ok.wasm_bytes).unwrap();
    let script = format!("import fs from 'node:fs'; console.log(WebAssembly.validate(fs.readFileSync({:?})))", file.to_string_lossy());
    assert_eq!(run_node(&script), "true");
    let err = rtplus::compile_source_with_options("m.rt", &src(49_997), &CompileOptions { target: Target::Wasm, ..CompileOptions::default() }).err().unwrap();
    assert!(err.contains("m.rt:2:8: error: la función 'muchas' tiene 50001 variables, contando sus parámetros y las que añade el compilador; el máximo es 50000"), "{err}");
    assert_eq!(err.matches("error:").count(), 1, "{err}");
    let _ = fs::remove_dir_all(file.parent().unwrap());
}

/// Las cantidades grandes salen con todos sus céntimos, y las normales igual que siempre.
#[test]
fn e2e_format_money_is_exact_for_any_i64() {
    let src = "module m\nimport \"std/format\"\nimport rt.dom_set_text(id: str, t: str)\nexport fn f(n: i64, c: str, l: str) { dom_set_text(l, format_money(n, c, l)) }\n";
    for release in [false, true] {
        let out = rtplus::compile_source_with_options("m.rt", src, &CompileOptions { release, ..CompileOptions::default() }).unwrap();
        let dir = temp_dir("dinero");
        fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("m.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
let visto;
const document = {{ getElementById: () => ({{ set textContent(t) {{ visto = t; }} }}) }};
const {{ exports: e }} = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document }});
const texto = (t) => {{ const p = e.__rt_alloc_str(t.length); new Uint8Array(e.memory.buffer, p + 4).set(new TextEncoder().encode(t)); return p; }};
const da = (n, c, l) => {{ e.f(n, texto(c), texto(l)); return visto; }};
const casos = [
  [9007199254740993n, "MXN", "es-MX", "$90,071,992,547,409.93"],
  [-9007199254740993n, "MXN", "es-MX", "-$90,071,992,547,409.93"],
  [2n ** 63n - 1n, "MXN", "es-MX", "$92,233,720,368,547,758.07"],
  [-(2n ** 63n), "MXN", "es-MX", "-$92,233,720,368,547,758.08"],
  [2n ** 63n - 1n, "JPY", "en-US", "¥9,223,372,036,854,775,807"],
  [-(2n ** 63n), "JPY", "en-US", "-¥9,223,372,036,854,775,808"],
  [2n ** 63n - 1n, "KWD", "en-US", "KWD\u00a09,223,372,036,854,775.807"],
  [-(2n ** 63n), "KWD", "en-US", "-KWD\u00a09,223,372,036,854,775.808"],
  [1000000000000001n, "KWD", "en-US", "KWD\u00a01,000,000,000,000.001"],
  [1000000000000007n, "EUR", "de-DE", "10.000.000.000.000,07\u00a0€"],
];
for (const [n, c, l, t] of casos) assert.equal(da(n, c, l), t);
assert.match(da(2n ** 63n - 1n, "EGP", "ar-EG"), /٩٢٬٢٣٣٬٧٢٠٬٣٦٨٬٥٤٧٬٧٥٨٫٠٧/);
// `format` recibe el texto exacto en Node.js: los dos caminos dan lo mismo a cada lado del límite.
for (const l of ["es-MX", "en-US", "de-DE", "ar-EG", "hi-IN", "ja-JP"]) for (const [c, d] of [["MXN", 2], ["JPY", 0], ["KWD", 3]]) {{
  const f = new Intl.NumberFormat(l, {{ style: "currency", currency: c }});
  for (const n of [0n, 1n, -1n, 99n, -100n, 125050n, 999999999999999n, -999999999999999n, 10n ** 15n, -(10n ** 15n), 2n ** 53n + 1n, 10n ** 18n, 123456789012345678n]) {{
    const s = String(n < 0n ? -n : n).padStart(d + 1, "0"), exacto = (n < 0n ? "-" : "") + s.slice(0, s.length - d) + (d ? "." + s.slice(-d) : "");
    assert.equal(da(n, c, l), f.format(exacto));
    if (n < 10n ** 15n && n > -(10n ** 15n)) assert.equal(da(n, c, l), f.format(Number(n) / 10 ** d));
  }}
}}
console.log("OK");
"#,
            mjs = dir.join("m.mjs").to_string_lossy(),
            wasm = dir.join("m.wasm").to_string_lossy(),
        );
        assert_eq!(run_node(&script), "OK", "release={}", release);
        let _ = fs::remove_dir_all(&dir);
    }
}

/// Escribir en un `id` que no está en la página avisa una vez, con la línea, y no detiene nada.
#[test]
fn e2e_missing_element_warns_once_with_its_line() {
    let ops = [
        ("dom_set_text", "t: str", "\"x\""), ("dom_set_int", "v: int", "1"), ("dom_set_float", "v: float", "1.5"),
        ("dom_set_html", "h: str", "\"x\""), ("dom_add_class", "c: str", "\"x\""), ("dom_remove_class", "c: str", "\"x\""),
        ("dom_on_click", "f: str", "\"init\""), ("dom_on_input", "f: str", "\"init\""),
    ];
    let mut src = "module m\n".to_string();
    for (op, param, _) in ops {
        src += &format!("import rt.{op}(id: str, {param})\n");
    }
    src += "export fn init() {\n";
    for (op, _, value) in ops {
        src += &format!("    {op}(\"no-{op}\", {value}) {op}(\"si\", {value})\n");
    }
    src += "}\nexport fn sola() { dom_set_int(\"sola\", 1) }\nexport fn pronto() { dom_set_int(\"pronto\", 1) }\n";
    let dir = temp_dir("falta");
    for release in [false, true] {
        let out = rtplus::compile_source_with_options("m.rt", &src, &CompileOptions { release, allow_html: true, ..CompileOptions::default() }).unwrap();
        fs::write(dir.join("m.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("m.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
import assert from "node:assert/strict";
const {{ loadRtModule }} = await import({mjs:?});
const ops = {ops:?};
const carga = async (extra) => {{
  const avisos = [], ids = new Set(["si"]), si = {{ classList: {{ add() {{}}, remove() {{}} }}, addEventListener() {{}} }};
  const document = {{ getElementById: (id) => ids.has(id) ? si : null }};
  const {{ exports: e }} = await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})), {{ document, console: {{ warn: (m) => avisos.push(say(m)) }}, ...extra }});
  return {{ e, avisos, ids, si, espera: () => new Promise((r) => setTimeout(r, 5)) }};
}};
{helper}const aviso = (id, line) => {release}
  ? `rt+ en m.rt:${{line}}: la página no tiene el elemento que se quiere cambiar; lo que se escribe en él se pierde`
  : `rt+: la página no tiene ningún elemento con id '${{id}}'; lo que se escribe en él se pierde (m.rt:${{line}})`;
const p = await carga();
p.e.init(); p.e.init(); p.e.sola();
assert.equal(p.si.textContent, "1.5");
await p.espera();
p.e.init();
await p.espera();
assert.deepEqual(p.avisos.splice(0), [...ops.map((op, i) => aviso("no-" + op, 11 + i)), aviso("sola", 20)]);
// Si el elemento aparece antes de acabar lo que se está ejecutando, no hay aviso; si luego falta, sí.
p.e.pronto(); p.ids.add("pronto");
await p.espera();
assert.deepEqual(p.avisos, []);
p.ids.delete("pronto"); p.e.pronto();
await p.espera();
assert.deepEqual(p.avisos, [aviso("pronto", 21)]);
// Una página simulada, o ninguna, no avisa.
for (const extra of [{{ simulated: true }}, {{ document: undefined }}]) {{
  const q = await carga(extra);
  q.e.init();
  await q.espera();
  assert.deepEqual(q.avisos, []);
}}
console.log("OK");
"#,
            mjs = dir.join("m.mjs").to_string_lossy(),
            wasm = dir.join("m.wasm").to_string_lossy(),
            ops = ops.map(|o| o.0),
            helper = decoded_exports(&dir, &out),
        );
        assert_eq!(run_node(&script), "OK", "release={}", release);
    }
    let tests = dir.join("t.rt");
    fs::write(&tests, "module t\nimport rt.dom_set_int(id: str, v: int)\nexport fn init() { dom_set_int(\"nada\", 1) }\ntest \"a\" { init() }\n").unwrap();
    let cli = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).arg(&tests).output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    cli(&["test"]);
    cli(&["prerender", "--entry", "init"]);
    let _ = fs::remove_dir_all(&dir);
}

/// Web Worker sobre los hilos de Node.js: carga el mismo `.mjs` que cargaría el navegador.
const NODE_WORKER: &str = r#"
const { Worker: Hilo } = await import("node:worker_threads");
let vivos = 0, masVivos = 0;
globalThis.Worker = class {
  constructor(url, { name }) {
    masVivos = Math.max(masVivos, ++vivos);
    this.hilo = new Hilo(`const { parentPort, workerData: d } = require("node:worker_threads");
      globalThis.WorkerGlobalScope = class {}; globalThis.name = d.name; globalThis.postMessage = (m, t) => parentPort.postMessage(m, t);
      console.error = () => {};
      import(d.url).then(() => parentPort.on("message", (data) => globalThis.onmessage({ data })));`, { eval: true, execArgv: [], workerData: { url, name } });
    this.hilo.on("message", (data) => this.onmessage({ data }));
    this.hilo.on("error", (e) => this.onerror({ message: e.message }));
  }
  postMessage(m, t) { this.hilo.postMessage(m, t); }
  terminate() { vivos--; this.hilo.terminate(); }
};
const hasta = async (f) => { for (let i = 0; i < 1000 && !f(); i++) await new Promise((r) => setTimeout(r, 10)); assert.ok(f(), "no llegó a tiempo"); };
"#;

/// Las tareas entregan resultado, avances y fallos con su línea; se cancelan y no comparten nada.
#[test]
fn e2e_tasks_run_in_a_worker_and_report_everything() {
    let src = r##"module app
import "std/app"
import "std/task"

struct M { log: [str] }
enum G { Dice(str) }
mut visto: int = 7

fn doble(s: str) -> str { visto = visto + 1 "${s}|${s}|${visto}" }
fn pasos(s: str) -> str { let mut i = -5 while i <= 210 { task_progress(i / 2) i = i + 1 } s }
fn indice(_s: str) -> str {
    let xs = [1]
    "${xs[3]}"
}
fn desborda(_s: str) -> str { let mut n = 2147483647 n = n + 1 "${n}" }
fn aborta(_s: str) -> str { panic("sin\ndatos") }
fn llena(_s: str) -> str { let xs: [str] = [] let mut i = 0 while true { push(xs, "texto ${i}") i = i + 1 } "" }
fn enorme(_s: str) -> str { let mut t = "0123456789abcdef" let mut i = 0 while i < 19 { t = t + t i = i + 1 } t }
fn pantalla(_s: str) -> str { dom_set_text("x", "y") "" }
fn eterna(_s: str) -> str { while true {} "" }
fn hondo(n: int) -> int { if n < 0 { 0 } else { 1 + hondo(n + 1) } }
fn pila(_s: str) -> str { "${hondo(0)}" }

mut envia: Option<fn(G)> = None
fn di(t: str) { match envia { Some(s) => s(G::Dice(t)), None => {} } }
fn fin(k: str) -> fn(Result<str, TaskError>) {
    |r: Result<str, TaskError>| di(k + ": " + match r {
        Ok(t) => if str_len(t) > 100 { "${str_len(t)}" } else { t },
        Err(TaskError::OutOfMemory) => "memoria",
        Err(TaskError::Unavailable(c)) => "no: " + c,
        Err(TaskError::Failed(c, l, col)) => "${c} @${l}:${col}",
    })
}
fn update(m: M, g: G) -> M { match g { G::Dice(t) => { let xs: [str] = [] for x in m.log { push(xs, x) } push(xs, t) M { log: xs } } } }
fn view(m: M, _s: fn(G)) -> VNode { let ps: [VNode] = [] for x in m.log { push(ps, ui_leaf("p", "", x)) } ui_el("div", "", ps) }
export fn init() { envia = Some(app_run("#app", M { log: [] }, update, view)) }
export fn haz(k: str) {
    let d = fin(k)
    if k == "doble" { task_run(k, doble, "ñandú", d) }
    if k == "vacio" { task_run(k, |s: str| s, "", d) }
    if k == "pasos" { task_run_progress(k, pasos, "ya", |p: int| { if p == 0 or p == 50 or p == 100 { di("p${p}") } }, d) }
    if k == "indice" { task_run(k, indice, "", d) }
    if k == "desborda" { task_run(k, desborda, "", d) }
    if k == "aborta" { task_run(k, aborta, "", d) }
    if k == "llena" { task_run(k, llena, "", d) }
    if k == "enorme" { task_run(k, enorme, "", d) }
    if k == "pantalla" { task_run(k, pantalla, "", d) }
    if k == "pila" { task_run(k, pila, "", d) }
    if k == "archivo" { task_run_file(k, doble, FileRef { id: 99, name: "", size: 0.0, mime: "" }, |_p: int| {}, d) }
}
export fn repite(n: int) { task_run("misma", if false { doble } else { doble }, "${n}", fin("misma")) }
export fn eternas(n: int) { let mut i = 0 while i < n { task_run("e${i}", eterna, "", fin("e")) i = i + 1 } }
export fn cancela(n: int) { let mut i = 0 while i < n { task_cancel("e${i}") i = i + 1 } task_cancel("no existe") }
"##;
    // Una función elegida con `if` no se sabe cuál es.
    let err = rtplus::compile_source("m.rt", src).err().expect("debe fallar");
    assert!(err.contains("debe escribirse en la propia llamada"), "{}", err);
    let src = src.replace("if false { doble } else { doble }", "doble");

    let checks = format!("{NODE_WORKER}{}", r#"
app.init();
const log = () => root.kids[0].kids.map((k) => k.textContent);
const haz = async (k) => { const n = log().length; app.haz(mod.writeStr(k)); assert.equal(log().length, n, "nunca responde dentro de la llamada"); await hasta(() => log().slice(n).some((t) => t.startsWith(k + ": "))); return log().slice(n).find((t) => t.startsWith(k + ": ")).slice(k.length + 2); };
// Cada tarea empieza con las variables globales en su valor inicial.
assert.equal(await haz("doble"), "ñandú|ñandú|8");
assert.equal(await haz("vacio"), "");
assert.equal(await haz("pasos"), "ya");
assert.deepEqual(log().slice(-4), ["p0", "p50", "p100", "pasos: ya"]);
assert.match(await haz("indice"), /^el índice 3 está fuera de la lista, que tiene 1 elemento @13:\d+$/);
assert.match(await haz("desborda"), /^el resultado no cabe en 'int'.* @15:\d+$/);
assert.match(await haz("aborta"), /^sin\ndatos @16:\d+$/);
assert.equal(await haz("llena"), "memoria");
assert.match(await haz("pantalla"), /^'dom_set_text' no funciona dentro de una tarea.* @0:0$/);
assert.match(await haz("pila"), /^demasiadas llamadas anidadas; la última, a 'hondo'\. .* @21:0$/);
assert.match(await haz("archivo"), /^no: el archivo ya no/);
// 8 MB de resultado, varias veces, con un tope de 32: la página libera los anteriores.
for (let i = 0; i < 6; i++) { const n = log().length; app.haz(mod.writeStr("enorme")); await hasta(() => log().length > n); assert.equal(log().at(-1), "enorme: 8388608"); await turn(); }
assert.ok(mb() <= 32, `${mb()} MB`);
// La misma clave cancela la anterior: solo llega la última.
let n = log().length;
for (let i = 1; i <= 5; i++) app.repite(i);
await hasta(() => log().length > n);
await new Promise((r) => setTimeout(r, 100));
assert.deepEqual(log().slice(n), ["misma: 5|5|8"]);
// Un bucle sin fin no bloquea la página, las demás esperan su turno y cancelar las corta.
n = log().length; masVivos = 0;
app.eternas(9);
await new Promise((r) => setTimeout(r, 100));
assert.ok(masVivos >= 1 && masVivos <= 4 && vivos === masVivos, `${vivos} ${masVivos}`);
app.cancela(9);
assert.equal(vivos, 0);
assert.equal(log().length, n);
assert.equal(await haz("vacio"), "");
assert.equal(log().length, n + 1);
await hasta(() => vivos === 0);
// Sin Workers se dice, no se congela la página.
globalThis.Worker = undefined;
n = log().length; app.repite(1);
await hasta(() => log().length > n);
assert.match(log().at(-1), /^misma: no: este navegador/);
"#);
    for release in [false, true] {
        let options = CompileOptions { release, max_memory: 32, target: Target::Wasm, ..CompileOptions::default() };
        // En la versión para publicar, la tarea dice el código y no la causa ni el lugar.
        let checks = if release {
            checks
                .replace(r"/^el índice 3 está fuera de la lista, que tiene 1 elemento @13:\d+$/", r"/^código [0-9A-F]+-[0-9A-F]{6}:3\/1 @0:0$/")
                .replace(r"/^el resultado no cabe en 'int'.* @15:\d+$/", r"/^código [0-9A-F]+-[0-9A-F]{6} @0:0$/")
                .replace(r"/^sin\ndatos @16:\d+$/", r"/^código [0-9A-F]+-[0-9A-F]{6} @0:0$/")
                .replace(r"/^demasiadas llamadas anidadas; la última, a 'hondo'\. .* @21:0$/", r"/^demasiadas llamadas anidadas, código [0-9A-F]+-[0-9A-F]{6}:R[0-9A-F]+ @0:0$/")
        } else {
            checks.clone()
        };
        check_with_dom_options("tareas", &src, &options, "console: { error() {}, log() {} }", &checks);
    }

    let js = |src: &str| rtplus::compile_source("m.rt", src).unwrap().js_bridge;
    let other = "module m\nimport \"std/app\"\nimport \"std/task\"\nexport fn init() { let _s = app_run(\"#app\", 0, |a: int, _g: int| a, |_m: int, _s: fn(int)| ui_el(\"p\", \"\", [])) }";
    assert!(js(&src).contains("runRtTask") && !js(other).contains("rt-task") && !js(other).contains("taskPut") && !js(&src).contains('@'));
    let gc = CompileOptions { target: Target::WasmGc, ..CompileOptions::default() };
    assert!(rtplus::compile_source_with_options("m.rt", &src, &gc).is_ok());
    let captura = "module m\nimport \"std/task\"\nexport fn f(n: int) { task_run(\"a\", |s: str| \"${n}${s}\", \"\", |_r: Result<str, TaskError>| {}) }";
    let err = rtplus::compile_source("m.rt", captura).err().unwrap();
    assert!(err.contains("no puede usar variables de fuera") && err.contains("3:"), "{}", err);
}

/// En `rtplus test` una tarea corre con su propia memoria cuando avanza el reloj.
#[test]
fn e2e_tasks_work_in_rtplus_test() {
    let dir = temp_dir("tareas_test");
    fs::write(dir.join("app.rt"), r##"module app
import "std/app"
import "std/task"
import "std/test"

struct M { texto: str, avance: int }
enum G { Cuenta, Archivo(FileRef), Para, Avance(int), Listo(Result<str, TaskError>) }
mut veces: int = 0

fn cuenta(s: str) -> str {
    veces = veces + 1
    task_progress(40)
    assert(s != "malo", "falla")
    "${len(str_split(s, ","))} ${veces}"
}
fn update(m: M, g: G) -> M {
    match g {
        G::Avance(p) => M { ..m, avance: p },
        G::Listo(Ok(t)) => M { ..m, texto: t },
        G::Listo(Err(e)) => M { ..m, texto: task_error_text(e) },
        _ => M { ..m, texto: "contando" },
    }
}
fn efecto(_m: M, g: G, send: fn(G)) {
    match g {
        G::Cuenta => task_run("cuenta", cuenta, "malo", |r: Result<str, TaskError>| send(G::Listo(r))),
        G::Archivo(f) => task_run_file("cuenta", cuenta, f, |p: int| send(G::Avance(p)), |r: Result<str, TaskError>| send(G::Listo(r))),
        G::Para => task_cancel("cuenta"),
        _ => {},
    }
}
fn view(m: M, send: fn(G)) -> VNode {
    ui_el("main", "", [
        ui_btn("", "Contar", || send(G::Cuenta)), ui_btn("", "Parar", || send(G::Para)),
        file_input("f", "Archivo", ".csv", false, |fs: [FileRef]| send(G::Archivo(fs[0]))),
        ui_el_attrs("p", "", [ui_attr("id", "r")], [ui_leaf("span", "", "${m.texto} ${m.avance}")]),
    ])
}
export fn init() { let _s = app_run_fx("#app", M { texto: "", avance: 0 }, update, view, efecto) }
test "archivo, fallo y cancelación" {
    init()
    test_file("Archivo", "a.csv", "text/csv", "a,ñ,c")
    assert(test_text("#r") == "contando 0", "falla")
    test_wait(1)
    assert(test_text("#r") == "3 1 40", "falla")
    assert(veces == 0, "falla")
    test_click("Contar")
    test_wait(1)
    assert(test_text("#r") == "falla (línea 13) 40", "falla")
    test_click("Contar")
    test_click("Parar")
    test_wait(1)
    assert(test_text("#r") == "contando 40", "falla")
}
"##).unwrap();
    let opts = TestOptions::default();
    let s = rtplus::project::run_tests(Some(&dir), &opts).unwrap();
    assert_eq!((s.passed, s.failed, s.broken), (1, 0, 0));
    let _ = fs::remove_dir_all(&dir);
}

/// Un fallo da un solo error: ni repetidos ni consecuencias suyas. Los demás del archivo siguen saliendo.
#[test]
fn e2e_each_mistake_gives_one_error() {
    let dir = temp_dir("un_error");
    fs::write(
        dir.join("util.rt"),
        "module util\nfn secreta(a: int) -> int { a }\nconst CLAVE: int = 3\nstruct Oculto { x: int }\npub struct Caja { x: int }\n",
    )
    .unwrap();
    let main = r#"module app
import "./util.rt" as u
struct P { x: int }
fn doble(n: int) -> int { n * 2 }
fn raro(a: Raro) -> int { a.campo + 1 }
export fn f() -> int {
    let r = u.secreta(doble("mal"))
    let q = u.CLAVE + 1
    let o = u.Oculto { x: nada }
    let z = noexiste(2, tampoco)
    let w: str = z
    let k = match z { Some(v) => v + 1, None => 2 }
    for e in z { doble(e) }
    let (a, b) = z
    if a > b { doble(a) } else { 1 }
    let t = if q > 1 { 1 } else { "a" }
    let y = P { x: 1 }.y + t
    let c = u.Caja
    let l: [int] = ["uno"]
    r + o.x + k + y + c + len(z)
}
fn id<T>(x: T) -> T { perdido
    x }
fn usa() -> int { let _a = id(1) let _b = id("a") let _c = id(1.5) id(2) }
"#;
    let app = dir.join("app.rt");
    fs::write(&app, main).unwrap();
    let err = rtplus::compile_file_with_options(&app, &CompileOptions::default()).err().unwrap();
    let got: Vec<String> = err
        .lines()
        .filter_map(|l| l.split_once("app.rt:").map(|(_, r)| r.to_string()))
        .filter(|l| l.contains(": error: "))
        .collect();
    let want = [
        "5:9: error: tipo desconocido 'Raro'",
        "7:13: error: el símbolo 'secreta' en el módulo 'u' es privado",
        "7:29: error: argumento 1 de 'doble': se esperaba 'int', se encontró 'str'",
        "8:13: error: el símbolo 'CLAVE' en el módulo 'u' es privado",
        "9:13: error: el símbolo 'Oculto' en el módulo 'u' es privado",
        "9:27: error: identificador no definido 'nada'",
        "10:13: error: identificador no definido 'noexiste'",
        "10:25: error: identificador no definido 'tampoco'",
        "16:13: error: las ramas 'if' y 'else' tienen tipos incompatibles: 'int' vs 'str'",
        "17:13: error: el struct 'P' no tiene el campo 'y'",
        "18:13: error: 'u.Caja' es un tipo, no un valor",
        "19:21: error: elemento de lista incompatible: se esperaba 'int', se encontró 'str'",
        "22:23: error: identificador no definido 'perdido'",
    ];
    assert_eq!(got, want, "{}", err);

    // El editor recibe los mismos.
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let text = "import \\\"./util.rt\\\" as u\\nfn t() -> int { u.secreta(1) + noexiste(2) }\\n";
    for msg in [
        format!(r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}/n.rt","languageId":"rt","version":1,"text":"{}"}}}}}}"#, rtplus::paths::to_url(&dir), text),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ] {
        write!(input, "Content-Length: {}\r\n\r\n{}", msg.len(), msg).unwrap();
    }
    drop(input);
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    assert_eq!(out.matches("\"message\"").count(), 2, "{}", out);
    assert!(out.contains("es privado") && out.contains("no definido 'noexiste'"), "{}", out);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_match_errors_name_the_missing_cases() {
    let falta = |head: &str, body: &str| {
        let src = format!("module m\nenum Color {{ Rojo, Verde, Azul(int) }}\nenum Letra {{ A, B, C, D, E, F, G, H }}\nenum Caja<T> {{ Llena(T), Vacia }}\nfn f({head}) -> int {{ match x {{ {body} }} }}\n");
        rtplus::compile_source("m.rt", &src).err().unwrap_or_default()
    };
    for (head, body, want) in [
        ("x: Color", "Color::Rojo => 1", "'match' sobre 'Color' no es exhaustivo: faltan 'Color::Verde' y 'Color::Azul(_)'; añade esos casos o un brazo '_ => ...'"),
        ("x: Letra", "Letra::B | Letra::C => 1", "faltan 'Letra::A', 'Letra::D', 'Letra::E', 'Letra::F', 'Letra::G' y 'Letra::H'; añade"),
        ("x: Letra", "Letra::B => 1", "faltan 'Letra::A', 'Letra::C', 'Letra::D', 'Letra::E', 'Letra::F' y 2 más; añade"),
        ("x: Option<int>", "Some(v) => v", "falta 'None'; añade ese caso o un brazo"),
        ("x: Option<int>", "Some(1) => 1, None => 2", "falta 'Some(_)'; añade"),
        ("x: Result<int, str>", "Ok(v) => v", "falta 'Err(_)'; añade"),
        ("x: bool", "true => 1", "falta 'false'; añade"),
        ("x: int", "1 => 1", "'match' sobre 'int' no es exhaustivo: no cubre todos sus valores; añade un brazo '_ => ...'"),
        ("x: str", "\"a\" => 1", "no cubre todos sus valores"),
        ("x: Caja<bool>", "Caja::Llena(true) => 1", "faltan 'Caja::Llena(false)' y 'Caja::Vacia'; añade"),
        ("x: Result<Option<bool>, Color>", "Ok(Some(true)) => 1, Err(Color::Azul(_) | Color::Rojo) => 1", "faltan 'Ok(None)', 'Ok(Some(false))' y 'Err(Color::Verde)'; añade"),
        ("x: Color", "Color::Rojo if 1 > 0 => 1", "faltan 'Color::Rojo', 'Color::Verde' y 'Color::Azul(_)'; añade"),
        ("x: Option<int>", "Some(v) if v > 0 => v, None => 2", "un brazo con condición ('if') no cuenta"),
    ] {
        let err = falta(head, body);
        assert!(err.contains(want), "{body}: {err}");
        assert_eq!(err.matches(": error: ").count(), 1, "{body}: {err}");
    }
    assert_eq!(falta("x: Result<Option<bool>, Color>", "Ok(Some(true)) => 1, Ok(_) => 2, Err(_) => 1"), "");
}

/// Las cuatro combinaciones de `bulk_memory` y `simd`.
fn all_features() -> impl Iterator<Item = Features> {
    [(true, false), (true, true), (false, false), (false, true)]
        .into_iter()
        .map(|(bulk_memory, simd)| Features { bulk_memory, simd })
}

/// Cada característica apagada no deja ninguna instrucción suya en el módulo. El texto sale del
/// binario, y «sin traducir» avisaría de una instrucción que no conoce.
#[test]
fn e2e_disabled_wasm_features_leave_no_instructions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let dir = temp_dir("caracteristicas");
    let mut count = 0;
    for name in ["math", "counter", "tasks", "studio", "shop", "notes", "envios", "gastos", "grafico"] {
        for target in [Target::Wasm, Target::WasmGc] {
            // Lleva un componente con estado propio.
            if name == "envios" && target == Target::WasmGc {
                continue;
            }
            for (features, release) in all_features().flat_map(|f| [(f, false), (f, true)]) {
                let opts = CompileOptions { target, features, release, ..CompileOptions::default() };
                let out = rtplus::compile_file_with_options(&root.join(name).join(format!("{}.rt", name)), &opts).unwrap();
                let tag = format!("{} {:?} {:?} release: {}", name, target, features, release);
                let has = |words: &[&str]| {
                    out.wat_text.lines().map(str::trim_start).any(|l| words.iter().any(|w| l.starts_with(w)))
                };
                assert!(!has(&[";; instrucción"]), "{}", tag);
                let (bulk, simd) = (has(&["memory.copy", "memory.fill"]), out.wat_text.contains("v128"));
                assert!(features.bulk_memory || !bulk, "{}", tag);
                assert!(features.simd || !simd, "{}", tag);
                // Este ejemplo usa las dos cosas en cuanto se le permite.
                if name == "envios" {
                    assert_eq!((bulk, simd), (features.bulk_memory, features.simd), "{}", tag);
                }
                let gc = has(&["struct.new", "array.new", "ref.cast"]);
                assert!(target == Target::WasmGc || !gc, "{}", tag);
                fs::write(dir.join(format!("{}.wasm", count)), &out.wasm_bytes).unwrap();
                count += 1;
            }
        }
    }
    let script = format!(
        "import fs from \"node:fs\";\nfor (let i = 0; i < {}; i++) if (!WebAssembly.validate(fs.readFileSync({:?} + `/${{i}}.wasm`))) throw new Error(`módulo ${{i}}`);\nconsole.log(\"OK\");",
        count,
        dir.to_string_lossy()
    );
    assert_eq!(run_node(&script), "OK");
    let _ = fs::remove_dir_all(&dir);
}

/// Con y sin cada característica, comparar, buscar, cortar y quitar dan lo mismo que JavaScript:
/// en todos los tamaños alrededor de 16 y con el texto pegado al final de la memoria.
#[test]
fn e2e_wasm_features_do_not_change_results() {
    let src = r#"module m
export fn igual(a: str, b: str) -> bool { a == b }
export fn empieza(a: str, b: str) -> bool { str_starts_with(a, b) }
export fn busca(a: str, b: str) -> int { str_index_of(a, b) }
export fn corta(a: str, i: int, j: int) -> str { str_slice(a, i, j) }
// Usar arenas quita el recolector: las comprobaciones escriben en la memoria a mano.
export fn marca() -> int { arena_mark() }
export fn quita(n: int, i: int) -> str {
    let xs: [int] = []
    let ys: [float] = []
    let mut k = 0
    while k < n { push(xs, k) push(ys, k as float) k = k + 1 }
    remove_at(xs, i)
    remove_at(ys, i)
    let mut t = ""
    for x in xs { t = t + "${x}," }
    for y in ys { t = t + "${y}," }
    t
}
"#;
    let checks = r#"
const mem = () => m.instance.exports.memory.buffer;
// Un texto que acaba en el último byte de la memoria: leer uno más detiene el programa.
const alFinal = (t) => {
  const p = m.writeStr(""), sitio = mem().byteLength - (p + 8) - 4;
  if (sitio < t.length) { m.writeStr("x".repeat(sitio + 65536 - (sitio % 65536))); return alFinal(t); }
  const q = m.writeStr("-".repeat(sitio - t.length) + t);
  assert.equal(q + 4 + sitio, mem().byteLength);
  // La longitud va delante: se escribe donde empieza `t`, que queda alineado o no.
  const ini = mem().byteLength - t.length - 4;
  new DataView(mem()).setUint32(ini, t.length, true);
  return ini;
};
const s = (n) => "abcdefghijklmnopqrstuvwxyz0123456789".repeat(3).slice(0, n);
for (let n = 0; n <= 70; n++) {
  const t = s(n), a = m.writeStr(t), b = alFinal(t);
  assert.ok(e.igual(a, b) && e.igual(b, a) && e.empieza(a, b) && e.empieza(b, a), `iguales ${n}`);
  assert.equal(e.busca(b, a), 0);
  const mas = m.writeStr(t + "!");
  assert.ok(!e.igual(mas, b) && e.empieza(mas, b) && !e.empieza(b, mas), `prefijo ${n}`);
  assert.equal(e.busca(b, mas), -1);
  assert.equal(e.busca(alFinal(t + "!"), m.writeStr("!")), n);
  for (let i = 0; i < n; i++) {
    const otro = m.writeStr(t.slice(0, i) + "?" + t.slice(i + 1));
    assert.ok(!e.igual(otro, b) && !e.empieza(b, otro) && e.busca(b, otro) === -1, `distintos ${n} ${i}`);
  }
}
// Un alfabeto corto da muchas coincidencias parciales.
let semilla = 7;
const azar = (n) => (semilla = (semilla * 1103515245 + 12345) % 2147483648) % n;
const letras = (n) => Array.from({ length: n }, () => "ab"[azar(8) ? 0 : 1]).join("");
for (let k = 0; k < 3000; k++) {
  const h = letras(azar(90)), i = azar(90), x = azar(3) ? h.slice(i, i + azar(40)) : letras(1 + azar(20));
  const ph = m.writeStr(h), px = m.writeStr(x);
  assert.equal(e.busca(ph, px), h.indexOf(x), `${x} en ${h}`);
  assert.equal(Boolean(e.empieza(ph, px)), h.startsWith(x));
  assert.equal(str(e.corta(ph, i, i + 20)), h.slice(i, i + 20));
}
for (const n of [1, 2, 3, 4, 5, 9, 17, 40]) for (let i = 0; i <= n; i++) {
  const l = Array.from({ length: n }, (_, k) => k).filter((k) => k !== i).map((k) => `${k},`).join("");
  assert.equal(str(e.quita(n, i)), l + l);
}
const enie = m.writeStr("ñandú y cigüeña"), g = m.writeStr("güeña");
assert.equal(e.busca(enie, g), Buffer.from("ñandú y ci").length);
"#;
    for target in [Target::Wasm, Target::WasmGc] {
        for (features, release) in all_features().flat_map(|f| [(f, false), (f, true)]) {
            let opts = CompileOptions { target, features, release, ..CompileOptions::default() };
            check_with_options("resultados", src, &opts, "const env = {};", checks);
        }
    }
}

/// `rt.toml` elige las instrucciones y la línea de comandos manda sobre él.
#[test]
fn e2e_wasm_features_from_toml_and_flags() {
    let dir = temp_dir("opciones_wasm");
    fs::write(
        dir.join("m.rt"),
        "module m\nexport fn f(a: str, b: str) -> str { if a == b { a + b } else { str_concat([a, b]) } }\nstruct P { x: int }\nexport fn g(n: int) -> int { let p = P { x: n } p.x }\ntest \"f\" { assert(f(\"a\", \"b\") == \"ab\", \"ab\") }\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    // (memoria en bloque, SIMD, GC)
    let uses = |args: &[&str]| {
        let (ok, wat) = run(&[&["emit-wat"], args].concat());
        assert!(ok, "{:?}: {}", args, wat);
        (wat.contains("memory.copy"), wat.contains("v128"), wat.contains("struct.new"))
    };
    let toml = |lines: &str| fs::write(dir.join("rt.toml"), format!("[build]\nentry = \"m.rt\"\n{}", lines)).unwrap();

    toml("");
    assert_eq!(uses(&[]), (true, false, true));
    assert_eq!(uses(&["--simd", "--no-bulk-memory", "--wasm-gc"]), (false, true, true));
    assert_eq!(uses(&["--simd", "--no-simd"]), (true, false, true), "vale la última");
    assert_eq!(uses(&["--wasm-gc", "--target", "wasm"]), (true, false, false));
    assert_eq!(run(&["emit-wat", "--wasm-gc"]), run(&["emit-wat", "--target", "wasm-gc"]));

    toml("simd = true\nbulk_memory = false\nwasm_gc = true\n");
    assert_eq!(uses(&[]), (false, true, true));
    assert_eq!(uses(&["--no-simd", "--bulk-memory", "--no-wasm-gc"]), (true, false, false));
    assert_eq!(uses(&["--target", "wasm"]), (false, true, false));
    // `build`, `test`, `stats` y `prerender` leen lo mismo.
    assert!(run(&["build", "--wat"]).0);
    let wat = fs::read_to_string(dir.join("dist/m.wat")).unwrap();
    assert!(!wat.contains("memory.copy") && wat.contains("v128") && wat.contains("struct.new"));
    for args in [&["test"][..], &["test", "--no-simd", "--target", "wasm"], &["stats", "--simd"], &["prerender", "--entry", "g"]] {
        let (ok, text) = run(args);
        assert!(ok, "{:?}: {}", args, text);
    }

    toml("simd = 1\n");
    let (ok, text) = run(&["check"]);
    assert!(!ok && text.contains("rt.toml:3: booleano inválido '1'"), "{}", text);
    toml("");
    for (args, error) in [
        (&["fmt", "m.rt", "--simd"][..], "opción desconocida '--simd' en 'fmt'"),
        (&["build", "--target", "gc"], "target desconocido 'gc'"),
    ] {
        let (ok, text) = run(args);
        assert!(!ok && text.contains(error), "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Ningún error de `rt.toml` pasa en silencio, y cada uno dice su línea y cómo arreglarlo.
#[test]
fn e2e_toml_mistakes_are_errors() {
    let base = temp_dir("toml_errores");
    let dir = base.join("app");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("m.rt"), "module m\nexport fn f() -> int { 1 }\ntest \"f\" { assert(f() == 1, \"uno\") }\n").unwrap();
    fs::write(base.join("fuera.rt"), "module fuera\nexport fn f() -> int { 1 }\n").unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    for (toml, expected) in [
        ("[build]\nsimdd = true\n", "rt.toml:2: clave desconocida 'simdd' en [build]: ¿querías decir 'simd'?"),
        ("[build]\ncolor = 1\n", "en [build]: usa entry, out_dir"),
        ("[biuld]\nsimd = true\n", "rt.toml:2: sección desconocida [biuld]: ¿querías decir [build]?"),
        ("[dev]\nsimd = true\n", "en [dev]: va en [build]"),
        ("simd = true\n", "rt.toml:1: clave desconocida 'simd' fuera de una sección: va en [build]"),
        ("[build]\nsimd = true\n[security]\n[build]\nsimd = false\n", "rt.toml:5: 'simd' ya está en la línea 2"),
        ("[package]\nentry = \"m.rt\"\n[build]\nentry = \"m.rt\"\n", "rt.toml:4: 'entry' ya está en la línea 2"),
        ("[build]\nout_dir = dist\n", "rt.toml:2: falta poner entre comillas el texto: \"dist\""),
        ("[build]\nout_dir = \"C:\\dist\"\n", "'\\d' no vale"),
        ("[security]\ncsp = strict\n", "falta poner entre comillas"),
        ("[dev]\nproxy = { \"/a\" = \"http://x\", \"/a\" = \"http://y\" }\n", "'/a' de proxy está repetida"),
        ("[build]\nentry = \"no.rt\"\n", "la entrada 'no.rt' no existe"),
        ("[build]\nentry = \"../fuera.rt\"\n", "la entrada '../fuera.rt' está fuera"),
    ] {
        fs::write(dir.join("rt.toml"), toml).unwrap();
        for command in ["check", "test"] {
            let (ok, text) = run(&[command]);
            assert!(!ok && text.contains(expected), "{} {}\n{}", command, toml, text);
        }
    }

    // Lo que es TOML correcto se lee bien.
    fs::write(
        dir.join("rt.toml"),
        "\u{feff}[build]\r\nentry = 'm.rt'\r\nout_dir = 'sal'\r\n[security]\r\nallow = [\r\n  \"html\", # uno\r\n  'memory',\r\n]\r\n",
    )
    .unwrap();
    let (ok, text) = run(&["build"]);
    assert!(ok && dir.join("sal/m.wasm").is_file(), "{}", text);

    fs::write(dir.join("rt.toml"), "[build]\nentry = \"m.rt\"\nmax_memory = 64\nwasm_gc = true\n").unwrap();
    assert!(!run(&["check"]).1.contains("Aviso: max_memory"));
    assert!(!run(&["stats", "--no-wasm-gc"]).1.contains("Aviso"));

    // El editor también lo dice.
    fs::write(dir.join("rt.toml"), "[build]\nsimdd = true\n").unwrap();
    let uri = rtplus::paths::to_url(&dir.join("m.rt"));
    let out = lsp_session(&uri, "module m\nexport fn f() -> int { 1 }\n", &[]);
    assert!(out.contains("rt.toml:2: clave desconocida 'simdd'"), "{}", out);
    let _ = fs::remove_dir_all(&base);
}

/// Lo que solo se podía pedir en la línea de comandos, desde `rt.toml`, y al revés para una vez.
#[test]
fn e2e_toml_chooses_what_build_writes() {
    let dir = temp_dir("toml_salidas");
    fs::write(
        dir.join("m.rt"),
        "module m\nfn f(n: int) -> int { if n == 0 { 0 } else { f(n - 1) } }\nexport fn init() { f(3) }\ntest \"f\" { assert(f(9) == 0, \"cero\") }\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{:?}: {}", args, String::from_utf8_lossy(&out.stderr));
        slashes(&format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    let toml = |lines: &str| fs::write(dir.join("rt.toml"), format!("[build]\nentry = \"m.rt\"\n{}", lines)).unwrap();
    let files = |sub: &str| {
        let mut names: Vec<_> = fs::read_dir(dir.join(sub)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    };

    toml("js = true\ndts = true\nsource_map = true\n");
    run(&["build"]);
    assert_eq!(files("dist"), ["m.d.mts", "m.mjs", "m.start.js", "m.wasm"]);
    assert!(files("logs").contains(&"m.wasm.map".to_string()));
    run(&["build", "--js", "--no-js", "--no-dts", "--no-source-map", "--out-dir", "solo"]);
    assert_eq!(files("solo"), ["m.wasm"]);

    // Renovar solo el `.wasm` dejaría la página con el puente anterior.
    toml("");
    assert!(run(&["build"]).contains("Aviso: dist/m.mjs es de otra compilación"));
    assert!(!run(&["build", "--js"]).contains("Aviso"));
    assert!(!run(&["build", "--out-dir", "solo"]).contains("Aviso"));

    let tail = |args: &[&str]| run(&[&["emit-wat"], args].concat()).contains("return_call");
    assert!(tail(&[]) && !tail(&["--no-tail-calls"]));
    toml("tail_calls = false\n");
    assert!(!tail(&[]) && tail(&["--tail-calls"]) && !tail(&["--wasm-gc"]));
    run(&["build", "--wat"]);
    assert!(!fs::read_to_string(dir.join("dist/m.wat")).unwrap().contains("return_call"));
    for command in ["test", "stats", "check"] {
        run(&[command, "--no-tail-calls"]);
        run(&[command]);
    }

    let port = |toml: &str| rtplus::project::ProjectConfig::parse(toml).map(|c| c.port);
    assert_eq!(port("[dev]\nport = 3000\n"), Ok(3000));
    assert_eq!(port("[build]\nport = 3000\n"), Ok(3000));
    assert!(port("[build]\nport = 1\n[dev]\nport = 2\n").unwrap_err().contains("rt.toml:4: 'port' ya está en la línea 2: deja solo la de [dev]"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_ai_bank_solutions_pass_their_tests() {
    let tasks = Path::new(env!("CARGO_MANIFEST_DIR")).join("bench/ia/encargos");
    let dir = temp_dir("bench_ia");
    let mut count = 0;
    for task in fs::read_dir(&tasks).unwrap() {
        let task = task.unwrap().path();
        fs::copy(task.join("solucion.rt"), dir.join("app.rt")).unwrap();
        fs::copy(task.join("prueba.rt"), dir.join("prueba.rt")).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("test").arg(dir.join("prueba.rt")).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{}:\n{}", task.display(), text);
        assert!(!text.contains(" aviso: "), "{}:\n{}", task.display(), text);
        count += 1;
    }
    assert_eq!(count, 20);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_common_mistakes_say_how_to_fix_them() {
    let cases = [
        ("let mut x = 1\n    x++", "no hay `++`: escribe `x += 1`"),
        ("let mut x = 1\n    x--", "no hay `--`: escribe `x -= 1`"),
        ("for i in 0..=10 { push(xs, i) }", "para llegar a `b`, escribe `a..b + 1`"),
        ("xs.push(2)", "`list_add(xs, valor)`"),
        ("let n = xs.len()", "usa `len(xs)`"),
        ("let t = s.trim()", "`str_trim(s, ...)`"),
        ("let t = s.split(\",\")", "`str_split(s, ...)`, de `std/text`"),
        ("p.x = 2", "`p = Tipo { ..p, x: ... }`"),
        ("xs[0] = 2", "`list_set(lista, i, valor)`"),
        ("let n = null", "se escribe `None`"),
        ("let f = |x| x", "`|x: int|`"),
        ("let t = s + 1", "`\"texto ${valor}\"`"),
        ("let l = list_map(xs, |x: int| x)", "añade `import \"std/list\"`"),
        ("let t = str_splt(s, \",\")", "`str_split`, de `std/text`"),
        ("let t = str_slize(s, 0, 1)", "¿querías decir `str_slice`?"),
        ("let n = p.equis", "sus campos son: x, largo"),
        ("let n = p.lago", "¿querías decir `largo`?"),
        ("let m = M::Suma", "¿querías decir `Sumar`?"),
        ("let m = M::Otra", "sus variantes son: Sumar, Quitar"),
        ("let q = P { x: 1 }", "es de tipo `int`"),
        ("let q: string = s", "es `str`"),
        ("let q: Vec<int> = xs", "se escribe `[T]`"),
        ("var y = 1", "usa `let x = ...`"),
        ("const Y = 1", "usa `let x = ...`"),
        ("let t = 'a'", "comillas dobles"),
        ("let b = true && false", "se escribe `and`"),
        ("let b = true || false", "se escribe `or`"),
        ("let g = |a| a", "`|a: int|`"),
        ("let l = xs + xs", "`list_concat(a, b)`"),
        ("let l = [..xs, 1]", "`list_add(lista, valor)`"),
        ("let n: float = 1.5 + xs[0]", "`valor as float`"),
        ("total = 1", "`let mut total = ...`"),
        ("doble(1.5)", "conviértelo con `valor as int`"),
        ("quiza(1)", "envuélvelo en `Some(...)`"),
    ];
    for (code, hint) in cases {
        let src = format!(
            "module m\nstruct P {{ x: int, largo: int }}\nenum M {{ Sumar, Quitar }}\n\
             fn doble(n: int) {{}}\nfn quiza(n: Option<int>) {{}}\n\
             export fn main() {{\n    let xs = [1]\n    let s = \"a\"\n    let mut p = P {{ x: 1, largo: 2 }}\n    {}\n}}\n",
            code
        );
        let text = rtplus::compile_source_with_options("m.rt", &src, &CompileOptions::default()).err().expect("debía fallar").to_string();
        let notes: Vec<&str> = text.lines().filter(|l| l.starts_with("nota: ")).collect();
        assert!(notes.iter().any(|n| n.contains(hint)), "{}:\n{}", code, text);
    }
    // Una función que devuelve otra no es un «o».
    let nested = "module m\nexport fn main() -> int {\n    let g = || || 1\n    let h = |x: int| |y: int| x + y\n    g()() + h(1)(2)\n}\n";
    assert!(rtplus::compile_source_with_options("m.rt", nested, &CompileOptions::default()).is_ok());
    // Una función propia con el nombre de una de `std` no recibe la firma de la otra.
    let own = "module m\nfn list_map(a: int, b: str) {}\nexport fn main() { list_map(\"a\", 1) }\n";
    let text = rtplus::compile_source_with_options("m.rt", own, &CompileOptions::default()).err().expect("debía fallar").to_string();
    assert!(!text.contains("se usa así"), "{}", text);
}

#[test]
fn e2e_list_helpers_return_new_lists() {
    let dir = temp_dir("list_helpers");
    let path = dir.join("l.rt");
    fs::write(
        &path,
        r#"module l
import "std/list"

test "no cambian la lista" {
    let xs = [1, 2, 3]
    assert(list_add(xs, 4) == [1, 2, 3, 4], "add")
    assert(list_concat(xs, [9]) == [1, 2, 3, 9], "concat")
    assert(list_concat([], xs) == xs, "concat vacía")
    assert(list_set(xs, 1, 7) == [1, 7, 3], "set")
    assert(list_remove(xs, 0) == [2, 3], "remove")
    assert(list_remove(xs, 3) == xs, "remove fuera")
    assert(list_slice(xs, 1, 2) == [2], "slice")
    assert(list_slice(xs, -5, 99) == xs, "slice fuera")
    assert(len(list_slice(xs, 2, 1)) == 0, "slice al revés")
    let ys = list_slice(xs, 0, 3)
    push(ys, 4)
    assert(xs == [1, 2, 3], "la original sigue igual")
}

test "posición que no existe" {
    let _x = list_set([1], 1, 2)
}
"#,
    )
    .unwrap();
    for (_, text) in rtplus_test_both(&path) {
        assert!(text.contains("PASS no cambian la lista"), "{}", text);
    }
    let (_, wasm) = &rtplus_test_both(&path)[0];
    assert!(wasm.contains("FAIL posición que no existe: el índice 1 está fuera de la lista"), "{}", wasm);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_guide_is_short_and_its_examples_work() {
    let guide = rtplus::guide::text(None).unwrap();
    assert!(guide.chars().count() <= 7_000, "{}", guide.chars().count());
    let blocks: Vec<&str> = guide.split("```rust\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
    let dir = temp_dir("guide");
    fs::write(dir.join("app.rt"), blocks[0]).unwrap();
    fs::write(dir.join("lenguaje.rt"), format!("module lenguaje\nimport \"std/json\"\n{}", blocks[2])).unwrap();
    fs::write(dir.join("prueba.rt"), format!("module prueba\n{}", blocks[3])).unwrap();
    for (cmd, file) in [("check", "app.rt"), ("check", "lenguaje.rt"), ("test", "prueba.rt")] {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg(cmd).arg(dir.join(file)).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && !text.contains(" aviso: "), "{}: {}", file, text);
    }
    let _ = fs::remove_dir_all(&dir);

    let table = rtplus::guide::text(Some("table")).unwrap();
    assert!(table.contains("table_update(s: TableState, msg: TableMsg) -> TableState\n    Aplica un clic."), "{}", table);
    assert_eq!(rtplus::guide::text(Some("std/table")).unwrap(), table);
    assert!(rtplus::guide::text(Some("nada")).unwrap_err().contains("table"));
    // La tabla de nombres anteriores cita funciones que ya explica otra fila.
    assert!(rtplus::guide::text(Some("time")).unwrap().contains("time_perf_ms() -> float\n    Reloj preciso"));
    for module in rtplus::loader::STD_MODULES {
        assert!(rtplus::guide::text(Some(module)).unwrap().lines().count() > 2, "{}", module);
        // La guía corta los nombra todos, menos el de pruebas, que está en su ejemplo.
        let name = module.trim_start_matches("std/");
        assert!(guide.contains(&format!("`{}`", name)) || guide.contains(module), "{}", module);
    }
}

/// Avisos de `src`, uno por línea: `línea:columna: mensaje`.
fn warnings(src: &str) -> String {
    let mut diags = rtplus::diagnostic::Diagnostics::new();
    rtplus::loader::load_program_from_str("m.rt", src, None, &mut diags);
    assert!(!diags.has_errors(), "{}", src);
    diags.items().iter().map(|d| format!("{}:{}: {}\n", d.span.line, d.span.col, d.message)).collect()
}

#[test]
fn e2e_warns_about_state_changed_from_outside() {
    // Una global `mut` da un aviso, en su declaración, por mucho que se use.
    let out = warnings("module m\nmut total: int = 0\nmut xs: [int] = []\nfn f() { total = 1\n push(xs, 1) }\n");
    assert_eq!(out.lines().count(), 2, "{}", out);
    assert!(out.starts_with("2:1: cualquier función puede cambiar la variable global 'total'"), "{}", out);

    let shared = "'push' cambia una lista que no se creó en esta función";
    let head = "module m\nimport \"std/list\"\nimport \"std/ref\"\nstruct M { xs: [int] }\n";
    for code in [
        "fn f(m: M) { push(m.xs, 1) }",
        "fn f(xs: [int]) { push(xs, 1) }",
        "fn f(xs: [int]) { let mut ys = xs push(ys, 1) }",
        "fn f(m: M) { let mut ys = if true { m.xs } else { [] } push(ys, 1) }",
        "fn f(o: Option<[int]>) { let mut ys = match o { Some(v) => v, None => [] } push(ys, 1) }",
        "fn f(m: M) { let mut ys = [1] ys = m.xs push(ys, 1) }",
        "fn f(o: Option<[int]>) { match o { Some(v) => push(v, 1), None => {} } }",
        "fn f(xss: [[int]]) { for xs in xss { push(xs, 1) } }",
        "fn f(xss: [[int]]) { xss[0] |> push(_, 1) }",
        "fn f() { let mut xs = [1] let g = |x: int| push(xs, x) g(1) }",
    ] {
        let out = warnings(&format!("{}{}\n", head, code));
        assert!(out.lines().count() == 1 && out.contains(shared), "{}: {}", code, out);
    }
    // Falta `mut`: un aviso por variable, en su `let`.
    let out = warnings(&format!("{}fn f() {{\n let xs = [1]\n push(xs, 1)\n pop(xs) }}\n", head));
    assert_eq!(out, "6:2: 'push' cambia la lista 'xs', que no está declarada con 'mut'\n");
    for code in [
        "fn f() { let mut xs = [1] push(xs, 1) }",
        "fn f(m: M) { let mut xs = list_add(m.xs, 1) push(xs, 1) }",
        "fn f(m: M) { let mut xs = m.xs |> list_map(_, |x: int| x) pop(xs) }",
        "fn f() { let r = ref_new([1]) push(ref_get(r), 1) }",
        "fn f() { let g = |n: int| { let mut xs = [n] push(xs, 1) } g(1) }",
        // `push` es aquí otra función.
        "fn push(xs: [int], n: int) {}\nfn f(xs: [int]) { push(xs, 1) }",
        "fn f(xs: [int], push: fn([int], int)) { push(xs, 1) }",
        "json struct J { a: int, b: [int] }",
    ] {
        let import = if code.starts_with("json") { "module m\nimport \"std/json\"\n" } else { head };
        assert_eq!(warnings(&format!("{}{}\n", import, code)), "", "{}", code);
    }
}

/// Avisos de todo el compilador, también los que necesitan conocer los tipos.
fn all_warnings(src: &str) -> String {
    let mut diags = rtplus::diagnostic::Diagnostics::new();
    let (prog, sources) = rtplus::loader::load_program_from_str("m.rt", src, None, &mut diags);
    rtplus::sema::check_with_tests(&prog, true, &mut diags);
    assert!(!diags.has_errors(), "{}{}", src, diags.render_all_files(&sources));
    diags.items().iter().map(|d| format!("{}:{}: {}\n", d.span.line, d.span.col, d.message)).collect()
}

/// Cada caso da un solo aviso, que contiene `text`.
fn assert_warns(head: &str, text: &str, cases: &[&str]) {
    for code in cases {
        let out = all_warnings(&format!("{}{}\n", head, code));
        assert!(out.lines().count() == 1 && out.contains(text), "{}: {}", code, out);
    }
}

#[test]
fn e2e_warns_about_a_list_kept_in_two_places() {
    let head = "module m\nimport \"std/list\"\nstruct M { xs: [int] }\nfn same(xs: [int]) -> [int] { xs }\n";
    assert_warns(head, "que está en dos sitios desde la línea 5", &[
        "fn f() { let mut a = [1] let mut b = a push(b, 1) }",
        "fn f() { let mut a = [1] let mut b = a push(a, 1) }",
        "fn f() { let mut a = [1] let mut b = [2] a = b push(a, 1) }",
        "fn f() { let a = [1] let mut b = same(a) push(b, 1) }",
        "fn f() { let a = [1] let mut b = if true { a } else { [] } push(b, 1) }",
        "fn f() { let mut a = [1] let (b, _n) = (a, 1) push(b, 1) }",
        "fn f() -> M { let mut a = [1] let m = M { xs: a } push(a, 1) m }",
        "fn f() -> [[int]] { let mut a = [1] let all = [a] push(a, 1) all }",
        "fn f() -> Option<[int]> { let mut a = [1] let o = Some(a) push(a, 1) o }",
        "fn f() { let mut all: [[int]] = [] let mut a = [1] push(all, a) push(a, 1) }",
        "fn f(c: bool) -> M { let mut a = [1] let mut m = M { xs: [] } if c { m = M { xs: a } } push(a, 1) m }",
        // Lo guarda una vuelta y lo cambia la siguiente.
        "fn f() { let mut all: [[int]] = [] let mut a = [1] for i in [1, 2] { push(a, i) push(all, a) } }",
        // Un aviso por variable.
        "fn f() { let mut a = [1] let mut b = a push(b, 1) push(b, 2) }",
    ]);
    for code in [
        "fn f() -> M { let mut a = [1] push(a, 1) M { xs: a } }",
        "fn f(c: bool) -> M { let mut a = [1] if c { return M { xs: a } } push(a, 1) M { xs: a } }",
        "fn f(o: Option<int>) -> M { let mut a = [1] match o { Some(_) => { return M { xs: a } }, None => {} } push(a, 1) M { xs: a } }",
        "fn f() { let mut all: [[int]] = [] let mut a = [1] for i in [1, 2] { push(a, i) push(all, a) a = [] } }",
        "fn f() { let mut all: [[int]] = [] for i in [1, 2] { let mut a = [i] push(a, i) push(all, a) } }",
        "fn f() { let a = [1] let mut b = list_add(a, 1) push(b, 1) }",
        "fn f() { let mut b = same([1]) push(b, 1) }",
        "fn f() -> int { let mut a = [1] push(a, len(a)) len(a) }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
}

#[test]
fn e2e_warns_about_a_foreign_list_returned_by_a_function() {
    let head = "module m\nimport \"std/list\"\nstruct M { xs: [int] }\nfn same(xs: [int]) -> [int] { xs }\nfn field(m: M) -> [int] { m.xs }\n";
    assert_warns(head, "'push' cambia una lista que no se creó en esta función", &[
        "fn f(m: M) { let mut a = field(m) push(a, 1) }",
        "fn f(m: M) { push(field(m), 1) }",
        "fn f(m: M) { let mut a = same(m.xs) push(a, 1) }",
        "fn f(p: ([int], int)) { let (a, _n) = p push(a, 1) }",
        "fn f(m: M) { let (a, _n) = (m.xs, 1) push(a, 1) }",
        // Pasa por dos funciones, y la segunda sale con `return`.
        "fn again(m: M) -> [int] { if true { return field(m) }\n [] }\nfn f(m: M) { let mut a = again(m) push(a, 1) }",
    ]);
    for code in [
        "fn fresh(m: M) -> [int] { list_add(m.xs, 1) }\nfn f(m: M) { let mut a = fresh(m) push(a, 1) }",
        "fn count(n: int) -> [int] { if n == 0 { [] } else { let mut a = count(n - 1) push(a, n) a } }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
}

#[test]
fn e2e_warns_about_a_dictionary_changed_from_outside() {
    let head = "module m\nimport \"std/map\"\nstruct M { d: StrMap }\n";
    let foreign = "cambia un diccionario que no se creó en esta función";
    assert_warns(head, foreign, &[
        "fn f(d: StrMap) { map_set(d, \"a\", \"b\") }",
        "fn f(m: M) { map_remove(m.d, \"a\") }",
    ]);
    assert_warns(head, "el diccionario 'd', que no está declarado con 'mut'", &["fn f() { let d = map_new() map_set(d, \"a\", \"b\") }"]);
    assert_warns(head, "el diccionario 'd', que está en dos sitios desde la línea 4", &[
        "fn f() -> M { let mut d = map_new() let m = M { d: d } map_set(d, \"a\", \"b\") m }",
    ]);
    for code in [
        "fn f() { let mut d = map_new() map_set(d, \"a\", \"b\") }",
        "fn f(m: M) -> M { M { d: map_with(m.d, \"a\", \"b\") } }",
        "fn f(m: M) { let mut d = map_without(m.d, \"a\") map_set(d, \"a\", \"b\") }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
    // Una función propia con ese nombre no es la del diccionario.
    assert_eq!(all_warnings("module m\nfn map_set(_xs: [int]) {}\nfn f(xs: [int]) { map_set(xs) }\n"), "");
}

#[test]
fn e2e_std_map_with_and_without_return_another_map() {
    let dir = temp_dir("map_with");
    let path = dir.join("m.rt");
    fs::write(
        &path,
        r#"module m
import "std/map"
test "no cambian el diccionario" {
    let a = map_with(map_with(map_new(), "x", "1"), "y", "2")
    let b = map_with(a, "x", "3")
    let c = map_without(b, "x")
    assert(map_len(a) == 2 and map_len(b) == 2 and map_len(c) == 1, "claves")
    assert(map_get(a, "x") == Some("1") and map_get(b, "x") == Some("3"), "cada uno el suyo")
    assert(not map_has(c, "x") and map_len(map_without(c, "nada")) == 1, "sin la clave")
}
"#,
    )
    .unwrap();
    for (_, text) in rtplus_test_both(&path) {
        assert!(text.contains("PASS no cambian el diccionario"), "{}", text);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_warns_about_a_lost_result() {
    let head = "module m\nimport \"std/list\"\nimport \"std/text\"\nstruct M { n: int }\nfn save(n: int) -> Result<int, str> { if n > 0 { Ok(n) } else { Err(\"no\") } }\nfn send(n: int) -> int { n }\n";
    assert_warns(head, "se pierde el resultado de 'save': si falla, no se sabrá", &[
        "fn f() { save(1) }",
        "fn f() -> int { save(1)\n 2 }",
        "fn f() { for i in [1] { save(i) } }",
        "fn f() { let g = || -> void { save(1) } g() }",
        "test \"t\" { save(1)\n assert(true, \"\") }",
    ]);
    assert_warns(head, "que no hace nada más", &[
        "fn f(xs: [int]) { list_add(xs, 1) }",
        "fn f(s: str) -> int { str_trim(s)\n 1 }",
        "fn f(xs: [int]) { len(xs) }",
        "fn f(xs: [int]) { for x in xs { list_add(xs, x) } }",
        "fn f(xs: [int]) { if true { list_add(xs, 1) } else { list_map(xs, |x: int| send(x)) } }",
    ]);
    assert_warns(head, "esta línea no hace nada: calcula un valor que nadie usa", &[
        "fn f(m: M) { M { ..m, n: 1 } }",
        "fn f(n: int) -> int { n == 1\n n }",
        "fn f(n: int) -> int { let x = n\n (n + 1)\n x }",
        "fn f() -> int { let xs = [1]\n [2]\n len(xs) }",
    ]);
    for code in [
        "fn f() { let _r = save(1) }",
        "fn f() { match save(1) { Ok(_) => {}, Err(_) => {} } }",
        // Una función del programa puede hacer algo más que devolver.
        "fn f() { send(1) }",
        "fn f(xs: [int]) { list_map(xs, |x: int| send(x)) }",
        "fn f(xs: [int]) { let mut a = [1] pop(a) }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
}

#[test]
fn e2e_warns_about_code_that_never_runs() {
    let head = "module m\nenum E { A, B(int) }\n";
    assert_warns(head, "esta línea no se ejecuta nunca: está después de un 'return'", &[
        "fn f(n: int) -> int { return n\n n + 1 }",
        "fn f(n: int) -> int { if n > 0 { return n\n let x = 1\n return x }\n n }",
    ]);
    assert_warns(head, "está después de un 'break'", &["fn f() { while true { break\n f() } }"]);
    assert_warns(head, "está después de un 'continue'", &["fn f() { while true { continue\n f() } }"]);
    assert_warns(head, "este caso no se usa nunca", &[
        "fn f(e: E) -> int { match e { _ => 1, E::A => 2 } }",
        "fn f(n: int) -> int { match n { otro => otro, 1 => 2 } }",
    ]);
    for code in [
        "fn f(e: E) -> int { match e { E::A => 2, _ => 1 } }",
        "fn f(n: int) -> int { match n { x if x > 1 => x, _ => 1 } }",
        "fn f(n: int) -> int { return n }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
}

#[test]
fn e2e_strict_mode_turns_warnings_into_errors() {
    let dir = temp_dir("estricto");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    let toml = |check: &str| fs::write(dir.join("rt.toml"), format!("[build]\nentry = \"m.rt\"\n{}", check)).unwrap();
    // El aviso está en un archivo importado. `std` no cuenta.
    fs::write(dir.join("otro.rt"), "module otro\npub fn add(xs: [int]) { push(xs, 1) }\n").unwrap();
    let main = "module m\nimport \"std/app\"\nimport \"./otro.rt\"\nexport fn f() -> int { let xs = [1] add(xs) len(xs) }\ntest \"f\" { assert(f() == 2, \"dos\") }\n";
    fs::write(dir.join("m.rt"), main).unwrap();
    let commands: &[&[&str]] = &[&["check"], &["build"], &["test"], &["stats"], &["emit-wat"], &["prerender", "--entry", "f"]];
    let expect = |extra: &[&str], strict: bool| {
        for command in commands {
            let (ok, text) = run(&[*command, extra].concat());
            let kind = if strict { "error" } else { "aviso" };
            // Estos no enseñan los avisos.
            let quiet = matches!(command[0], "stats" | "emit-wat" | "prerender");
            assert_eq!(ok, !strict, "{:?} {:?}: {}", command, extra, text);
            assert!(text.contains(&format!("otro.rt:2:25: {}: 'push' cambia una lista", kind)) || (quiet && !strict), "{:?}: {}", command, text);
            assert_eq!(text.contains("en modo estricto los avisos son errores"), strict, "{:?}: {}", command, text);
        }
    };
    toml("");
    expect(&[], false);
    let relaxed = fs::read(dir.join("dist/m.wasm")).unwrap();
    expect(&["--strict"], true);
    toml("[check]\nstrict = true\n");
    expect(&[], true);
    expect(&["--no-strict"], false);
    expect(&["--no-strict", "--strict"], true);

    // El editor lo muestra como error, también lo del archivo importado.
    let uri = rtplus::paths::to_url(&dir.join("m.rt"));
    let out = lsp_session(&uri, main, &[]);
    assert!(out.contains("\"severity\":1") && out.contains("otro.rt:2: 'push' cambia una lista"), "{}", out);
    toml("");
    assert!(lsp_session(&uri, main, &[]).contains("\"diagnostics\":[]"));

    // Sin avisos compila, y da el mismo `.wasm` que sin el modo estricto.
    toml("[check]\nstrict = true\n");
    fs::write(dir.join("otro.rt"), "module otro\npub fn add(_xs: [int]) {}\n").unwrap();
    assert!(run(&["build"]).0);
    let strict = fs::read(dir.join("dist/m.wasm")).unwrap();
    assert!(run(&["build", "--no-strict"]).0);
    assert!(strict == fs::read(dir.join("dist/m.wasm")).unwrap() && strict != relaxed);

    toml("[check]\nstrict = si\n");
    assert!(run(&["check"]).1.contains("rt.toml:4: booleano inválido 'si'"));
    toml("[check]\nestrict = true\n");
    assert!(run(&["check"]).1.contains("¿querías decir 'strict'?"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_strict_mode_in_new_projects_and_migrate() {
    let dir = temp_dir("estricto_nuevo");
    let run = |cwd: &Path, args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(cwd).output().unwrap();
        (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    };
    for template in ["app", "lib"] {
        assert!(run(&dir, &["new", template, "--template", template]).0);
        let project = dir.join(template);
        assert!(fs::read_to_string(project.join("rt.toml")).unwrap().contains("[check]\n# Los avisos del compilador son errores.\nstrict = true\n"));
        for command in ["check", "test"] {
            let (ok, text) = run(&project, &[command]);
            assert!(ok && !text.contains("aviso:"), "{}", text);
        }
    }

    // `migrate` lista los avisos también en un proyecto estricto.
    let project = dir.join("lib");
    fs::write(project.join("src/lib.rt"), "module lib\npub fn f() -> [int] {\n    let xs = [1]\n    push(xs, 2)\n    xs\n}\n").unwrap();
    assert!(!run(&project, &["check"]).0);
    let (ok, text) = run(&project, &["migrate", "src"]);
    assert!(ok && text.ends_with("Resumen: 1 se arreglan con --write, 0 a mano\n"), "{}", text);
    // Sin la clave, invita a ponerla solo cuando no queda ninguno en todo el programa.
    let toml = fs::read_to_string(project.join("rt.toml")).unwrap().replace("strict = true\n", "");
    fs::write(project.join("rt.toml"), &toml).unwrap();
    assert!(!run(&project, &["migrate", "src"]).1.contains("strict = true"));
    assert!(run(&project, &["migrate", "src", "--write"]).1.contains("Puedes poner `strict = true` en [check]"));
    assert!(run(&project, &["migrate", "."]).1.contains("Puedes poner `strict = true` en [check]"));
    assert!(!run(&project, &["migrate", "src/lib.rt"]).1.contains("strict = true"));
    assert_eq!(fs::read_to_string(project.join("rt.toml")).unwrap(), toml, "no cambia rt.toml");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_migrate_also_lists_what_needs_the_types() {
    let dir = temp_dir("migrate_tipos");
    let app = "module app\nimport \"std/map\"\nfn save() -> Result<int, str> { Ok(1) }\nexport fn f() -> int {\n    let d = map_new()\n    map_set(d, \"a\", \"b\")\n    save()\n    map_len(d)\n}\n";
    fs::write(dir.join("app.rt"), app).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["migrate", "app.rt", "--write"]).current_dir(&dir).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("app.rt:7: a mano: se pierde el resultado de 'save'"), "{}", text);
    assert!(text.ends_with("Resumen: 1 arreglados, 1 a mano\n"), "{}", text);
    assert_eq!(fs::read_to_string(dir.join("app.rt")).unwrap(), app.replace("let d", "let mut d"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_migrate_adds_mut_and_lists_the_rest() {
    let dir = temp_dir("migrate");
    let app = "module app\nimport \"./otro.rt\"\nmut n: int = 0\nexport fn f() -> int {\n    // ñandú\n    let xs: [int] = [] let ys = [1]\n    push(xs, n)\n    push(ys, 1)\n    len(xs) + otro()\n}\n";
    let other = "pub fn otro() -> int {\n    let zs = [1]\n    push(zs, 1)\n    len(zs)\n}\n";
    fs::write(dir.join("app.rt"), app).unwrap();
    fs::write(dir.join("otro.rt"), other).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("migrate").args(args).current_dir(&dir).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), slashes(&text))
    };

    let (ok, text) = run(&["."]);
    assert!(ok && text.contains("./app.rt:6: falta 'mut'") && text.contains("app.rt:3: a mano:"), "{}", text);
    assert!(text.ends_with("Resumen: 3 se arreglan con --write, 1 a mano\n"), "{}", text);
    assert_eq!(fs::read_to_string(dir.join("app.rt")).unwrap(), app, "sin --write no cambia nada");

    // De un archivo solo cambia ese, no los que importa.
    assert!(run(&["app.rt", "--write"]).0);
    let fixed = fs::read_to_string(dir.join("app.rt")).unwrap();
    assert_eq!(fixed, app.replace("let xs", "let mut xs").replace("let ys", "let mut ys"));
    assert_eq!(fs::read_to_string(dir.join("otro.rt")).unwrap(), other);
    assert!(run(&[".", "--write"]).0);
    assert!(run(&["."]).1.ends_with("Resumen: 0 se arreglan con --write, 1 a mano\n"));

    // Con un error en cualquier archivo no escribe ninguno.
    fs::write(dir.join("otro.rt"), other).unwrap();
    fs::write(dir.join("z_mal.rt"), "fn f( {").unwrap();
    assert!(!run(&[".", "--write"]).0);
    assert_eq!(fs::read_to_string(dir.join("otro.rt")).unwrap(), other);
    let _ = fs::remove_dir_all(&dir);
}

/// El tutorial de gastos se escribe por partes, que deben ser las del ejemplo.
#[test]
fn e2e_expenses_tutorial_matches_the_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let chapter = fs::read_to_string(root.join("docs/manual/09-tutorial-gastos.md")).unwrap();
    let example = fs::read_to_string(root.join("examples/gastos/gastos.rt")).unwrap();
    let blocks: Vec<&str> = chapter.split("```rust\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
    assert!(blocks.len() >= 7, "{}", blocks.len());
    for block in blocks {
        assert!(example.contains(block.trim()), "no está en examples/gastos/gastos.rt:\n{}", block);
    }
}

#[test]
fn e2e_warns_about_a_subtraction_lost_in_a_new_line() {
    let text = "esta línea no continúa la resta: empieza otra expresión";
    for code in [
        "let x = a\n - 3\n x",
        "let x = a\n -b\n x",
        "let x = a\n - b * 2 + 1\n x",
        "let mut x = 0\n x = a\n - b\n - 2\n x",
        "a\n - b",
        "a\n -b",
        "a * 2\n - b\n - 1",
        "let x = a\n - b",
        "let x = a\n -b",
        "return a\n -b",
        "if a > 1 { let y = a\n - 1\n return y }\n b",
    ] {
        let out = warnings(&format!("module m\nfn f(a: int, b: int) -> int {{\n {}\n}}\n", code));
        assert!(out.lines().count() == 1 && out.contains(text), "{}: {}", code, out);
    }
    // Un número negativo como resultado, o una resta bien partida.
    for code in [
        "let x = a -\n b\n x",
        "let x = a\n -x",
        "let _x = a\n -b",
        "let x = a\n -(x + b)",
        "for x in [a] { if x > b { return x } }\n -1",
        "for x in [a] { if x > b { return x } }\n - 1",
        "g(a)\n -1",
        "-a - b",
        "- a",
        "if a > b { -1 } else { - b }",
    ] {
        let out = warnings(&format!("module m\nfn g(_n: int) {{}}\nfn f(a: int, b: int) -> int {{\n {}\n}}\n", code));
        assert_eq!(out, "", "{}", code);
    }
}

/// Guarda en `dir` los programas completos del manual, en una carpeta por capítulo y con el nombre
/// de su módulo, para que puedan importarse. Los `error_*` enseñan un error y no se guardan.
fn write_manual_programs(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for chapter in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/manual")).unwrap() {
        let chapter = chapter.unwrap().path();
        if chapter.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let text = fs::read_to_string(&chapter).unwrap();
        let out = dir.join(chapter.file_stem().unwrap());
        fs::create_dir_all(&out).unwrap();
        for (i, block) in text.split("```rust\nmodule ").skip(1).enumerate() {
            let name = block.lines().next().unwrap();
            if name.starts_with("error_") {
                continue;
            }
            let mut file = out.join(format!("{}.rt", name));
            if file.exists() {
                file = out.join(format!("{}_{}.rt", name, i));
            }
            fs::write(&file, format!("module {}", block.split("```").next().unwrap())).unwrap();
            files.push(file);
        }
    }
    files
}

/// Los ejemplos y los programas completos del manual siguen lo que recomiendan los avisos.
#[test]
fn e2e_examples_and_manual_give_no_warnings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rtplus::project::collect_rt_files(&root.join("examples"), &mut files);
    let dir = temp_dir("manual");
    files.extend(write_manual_programs(&dir));
    assert!(files.len() > 50, "{}", files.len());
    for file in files {
        let mut diags = rtplus::diagnostic::Diagnostics::new();
        let (program, sources) = rtplus::loader::load_program_from_file(&file, &mut diags);
        rtplus::sema::check(&program, &mut diags);
        assert!(diags.items().is_empty(), "{}: {}", file.display(), diags.render_all_files(&sources));
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Las pruebas que enseña el manual pasan, también las soluciones de los ejercicios.
#[test]
fn e2e_manual_programs_pass_their_tests() {
    let dir = temp_dir("manual_pruebas");
    for file in write_manual_programs(&dir) {
        // El capítulo de comandos enseña con este cómo se ve una prueba que falla.
        if file.ends_with("05-comandos/pruebas.rt") {
            fs::remove_file(file).unwrap();
        }
    }
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("test").arg(&dir).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}{}", text, String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("PASS falla y se reintenta"), "{}", text);
    let _ = fs::remove_dir_all(&dir);
}

/// Abre `text` en `rtplus lsp` como `uri`, envía `requests` y devuelve todo lo que responde.
fn lsp_session(uri: &str, text: &str, requests: &[String]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\u{1}', "\\u0001");
    let open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}","languageId":"rtplus","version":1,"text":"{}"}}}}}}"#,
        uri, escaped
    );
    let exit = r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string();
    for msg in [&open].into_iter().chain(requests).chain([&exit]) {
        write!(input, "Content-Length: {}\r\n\r\n{}", msg.len(), msg).unwrap();
    }
    drop(input);
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

#[test]
fn e2e_lsp_reports_positions_as_editors_count_them() {
    let dir = temp_dir("lsp_posiciones");
    let uri = rtplus::paths::to_url(&dir.join("m.rt"));
    let range = |a: (u32, u32), b: (u32, u32)| {
        format!(
            r#""range":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}}"#,
            a.0, a.1, b.0, b.1
        )
    };
    // El emoji ocupa dos columnas para el editor, y cada `ñ`, una.
    let out = lsp_session(&uri, "module m\nfn f() -> str { \"🎉\" + añoño }\n", &[]);
    assert!(out.contains(&range((1, 23), (1, 28))), "{}", out);
    // Un error de varias líneas se subraya entero.
    let out = lsp_session(&uri, "module m\nfn f() -> int {\n    if true {\n        \"a\"\n    } else {\n        1\n    }\n}\n", &[]);
    assert!(out.contains(&range((2, 4), (6, 5))), "{}", out);
    // Un carácter de control en el mensaje no rompe el JSON.
    let out = lsp_session(&uri, "module m\nfn f() -> int { \u{1} }\n", &[]);
    assert!(out.contains("carácter inesperado '\\u0001'") && !out.contains('\u{1}'), "{}", out);

    // Lo de un archivo importado: el error va en su `import`; el aviso, solo al abrirlo.
    fs::write(dir.join("roto.rt"), "module roto\npub fn x() -> int { nada }\n").unwrap();
    fs::write(dir.join("aviso.rt"), "module aviso\npub fn y(xs: [int]) { push(xs, 1) }\n").unwrap();
    let out = lsp_session(&uri, "module m\n\nimport \"./roto.rt\"\nfn f() -> int { x() }\n", &[]);
    assert!(out.contains(&range((2, 0), (2, 18))) && out.contains("\"roto.rt:2: identificador"), "{}", out);
    let out = lsp_session(&uri, "module m\nimport \"./aviso.rt\"\nfn f() { y([1]) }\n", &[]);
    assert!(out.contains("\"diagnostics\":[]"), "{}", out);

    // El `rt.toml` cuenta igual que en `rtplus check`.
    fs::write(dir.join("rt.toml"), "[build]\nwasm_gc = true\n").unwrap();
    fs::write(dir.join("m.rt"), "").unwrap();
    let out = lsp_session(&uri, "module m\nimport \"std/task\"\nfn f() -> int { 1 }\n", &[]);
    assert!(out.contains("\"diagnostics\":[]"), "{}", out);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_lsp_offers_fixes_and_current_names() {
    let uri = "file:///no-existe/m.rt";
    let fixes = |text: &str, line: u32, character: u32| {
        let at = format!(r#"{{"line":{},"character":{}}}"#, line, character);
        let ask = format!(
            r#"{{"jsonrpc":"2.0","id":7,"method":"textDocument/codeAction","params":{{"textDocument":{{"uri":"{}"}},"range":{{"start":{},"end":{}}},"context":{{"diagnostics":[]}}}}}}"#,
            uri, at, at
        );
        let out = lsp_session(uri, text, &[ask]);
        out.split_once("\"id\":7,\"result\":").unwrap().1.to_string()
    };
    let edit = |line: u32, from: u32, to: u32, text: &str| {
        format!(
            r#"[{{"range":{{"start":{{"line":{},"character":{}}},"end":{{"line":{},"character":{}}}}},"newText":"{}"}}]"#,
            line, from, line, to, text
        )
    };
    for (text, at, want) in [
        ("module m\nfn f() {\n    let xs = [1]\n    push(xs, 2)\n}\n", (2, 5), edit(2, 7, 7, " mut")),
        ("module m\nfn suma() -> int { 1 }\nfn f() -> int { sumo() }\n", (2, 17), edit(2, 16, 20, "suma")),
        ("module m\nimport \"std/ui\"\nfn f() -> [int] { list_add([1], 2) }\n", (2, 20), edit(1, 15, 15, "\\nimport \\\"std/list\\\"")),
        ("module m\nfn f() -> [int] { list_add([1], 2) }\n", (1, 20), edit(0, 8, 8, "\\n\\nimport \\\"std/list\\\"")),
        ("fn f() -> [int] { list_add([1], 2) }\n", (0, 20), edit(0, 0, 0, "import \\\"std/list\\\"\\n\\n")),
    ] {
        let out = fixes(text, at.0, at.1);
        assert!(out.contains(&want), "{}\n{}", want, out);
    }
    // Lejos del error no hay nada que ofrecer.
    assert!(fixes("module m\nfn suma() -> int { 1 }\nfn f() -> int { sumo() }\n", 0, 0).starts_with("[]"));

    let ask = |id: u32, method: &str, line: u32, character: u32| {
        format!(
            r#"{{"jsonrpc":"2.0","id":{},"method":"textDocument/{}","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":{},"character":{}}}}}}}"#,
            id, method, uri, line, character
        )
    };
    let text = "module m\nimport \"std/list\"\nimport \"std/app\" as app\nfn f() -> int {\n    let xs = list_add([1], 2)\n    \n    len(xs)\n}\n";
    let out = lsp_session(uri, text, &[ask(1, "completion", 5, 4), ask(2, "hover", 4, 15), ask(3, "hover", 4, 9), ask(4, "definition", 4, 15)]);
    for name in ["panic", "and", "Some", "str_trim", "set_at", "list_add", "app"] {
        assert!(out.contains(&format!("{{\"label\":\"{}\"", name)), "falta {}", name);
    }
    // Ni funciones internas de `std` ni nombres que aquí se escriben con alias.
    for name in ["app_redraw", "app_run", "ui_key_hash"] {
        assert!(!out.contains(&format!("{{\"label\":\"{}\"", name)), "sobra {}", name);
    }
    assert!(out.contains("Copia con `v` al final"), "{}", out);
    assert!(out.contains("```rt\\nlet xs\\n```"), "{}", out);
    assert!(out.contains("\"id\":4,\"result\":null"), "{}", out);
}

/// Las variables de `for` y los parámetros de una función anónima existen solo dentro de ellos.
#[test]
fn e2e_lsp_knows_loop_variables_and_lambda_parameters() {
    let uri = "file:///no/existe/m.rt";
    let text = "module m\nimport \"std/list\"\nstruct P { n: int }\nfn f(x: str) -> [int] {\n    for i in 0..3 {\n        assert(str_len(x) > i, \"s\")\n    }\n    let g = |p: P| p.n\n    list_map([g(P { n: 1 })], |x| x + 1)\n}\ntest \"t\" {\n    for j in [\"a\"] { assert(j == \"a\", \"m\") }\n}\n";
    let at = |method: &str, line: u32, character: u32| {
        let ask = format!(
            r#"{{"jsonrpc":"2.0","id":7,"method":"textDocument/{}","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":{},"character":{}}}}}}}"#,
            method, uri, line, character
        );
        let out = lsp_session(uri, text, &[ask]);
        assert!(out.contains("\"diagnostics\":[]"), "{}", out);
        out.split_once("\"id\":7,\"result\":").unwrap().1.to_string()
    };
    for (line, character, want) in [
        (5, 28, "for i: int"),
        (5, 23, "param x: str"),
        (7, 19, "param p: P"),
        (8, 34, "param x"),
        (11, 28, "for j"),
    ] {
        let out = at("hover", line, character);
        assert!(out.contains(&format!("```rt\\n{}\\n```", want)), "{}: {}", want, out);
    }
    assert!(at("definition", 8, 34).contains(r#""start":{"line":8,"character":31}"#));
    assert!(at("completion", 5, 15).contains("{\"label\":\"i\""));
    assert!(!at("completion", 7, 4).contains("{\"label\":\"i\""));
}

/// Un `import` no lee nada de fuera del proyecto, ni archivos que no sean `.rt`.
#[test]
fn e2e_imports_stay_inside_the_project() {
    let dir = temp_dir("import_seguro");
    let app = dir.join("app");
    fs::create_dir_all(app.join("src/std")).unwrap();
    fs::create_dir_all(app.join("src/carpeta.rt")).unwrap();
    let module = "module x\npub fn x() -> int { 7 }\n";
    for file in ["fuera.rt", "app/comun.rt", "app/src/x.rt", "app/src/std/x.rt", "app/src/ñandú 日本.rt"] {
        fs::write(dir.join(file), module).unwrap();
    }
    fs::write(app.join("src/claves.conf"), "CLAVE=secreta\n").unwrap();
    let absolute = app.join("src/x.rt").display().to_string().replace('\\', "/");
    let main = app.join("src/main.rt");
    let check = |path: &str| {
        fs::write(&main, format!("module main\nimport \"{}\"\nexport fn main() -> int {{ x() }}\n", path)).unwrap();
        rtplus::compile_file_with_options(&main, &CompileOptions::default()).map(|_| ())
    };
    let rejects = |path: &str, why: &str| {
        let err = check(path).expect_err(path);
        assert!(err.contains(why) && err.contains("main.rt:2:1") && !err.contains("secreta"), "{path:?}: {err}");
    };

    // Sin rt.toml no hay carpeta de proyecto: vale cualquier ruta relativa a un `.rt`.
    check("../../fuera.rt").unwrap();
    rejects(&absolute, "ruta absoluta");
    rejects("./claves.conf", "no es un archivo .rt");

    fs::write(app.join("rt.toml"), "[package]\nname = \"app\"\n").unwrap();
    for path in ["./x.rt", "./x", "../comun.rt", "./../src/.././src/x.rt", "./std/x", "./ñandú 日本.rt"] {
        check(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
    rejects("../../fuera.rt", "sale de la carpeta del proyecto");
    rejects("./std/../../../fuera", "sale de la carpeta del proyecto");
    rejects("std/../../../fuera.rt", "no tiene el módulo");
    rejects("std/x", "no tiene el módulo");
    rejects(&absolute, "ruta absoluta");
    rejects("//servidor/x.rt", "ruta absoluta");
    rejects("https://ejemplo.com/x.rt", "es una URL");
    rejects("./claves.conf", "no es un archivo .rt");
    rejects("./carpeta.rt", "no es un archivo .rt");
    rejects("./x\\0.rt", "caracteres que no se ven");
    rejects("", "está vacía");
    rejects("./main.rt", "ciclo de importación");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink("../comun.rt", app.join("src/dentro.rt")).unwrap();
        symlink(dir.join("fuera.rt"), app.join("src/enlace.rt")).unwrap();
        symlink(&dir, app.join("src/arriba")).unwrap();
        symlink("claves.conf", app.join("src/claves.rt")).unwrap();
        check("./dentro.rt").unwrap();
        rejects("./enlace.rt", "sale de la carpeta del proyecto");
        rejects("./arriba/fuera.rt", "sale de la carpeta del proyecto");
        rejects("./claves.rt", "no es un archivo .rt");
    }

    // El editor analiza el texto que tiene abierto, aunque el archivo aún no exista.
    let mut diags = rtplus::diagnostic::Diagnostics::new();
    let src = "module n\nimport \"../../fuera.rt\"\n";
    rtplus::loader::load_program_from_str("nuevo.rt", src, Some(&app.join("src")), &mut diags);
    assert!(diags.items()[0].message.contains("sale de la carpeta"), "{:?}", diags.items());
    let _ = fs::remove_dir_all(&dir);
}

/// `rtplus dev` no sirve archivos ocultos ni lo que un enlace simbólico trae de fuera.
#[cfg(unix)]
#[test]
fn e2e_dev_server_hides_secrets_and_outside_links() {
    use std::os::unix::fs::symlink;
    let dir = temp_dir("dev_seguro");
    let app = rtplus::project::create_new_project(&dir, "app", "app").unwrap();
    fs::write(dir.join("clave.txt"), "secreta").unwrap();
    fs::create_dir_all(app.join(".git")).unwrap();
    fs::create_dir_all(app.join(".well-known")).unwrap();
    for file in [".env", ".git/config.txt", "visible.txt", ".well-known/a.txt"] {
        fs::write(app.join(file), "contenido").unwrap();
    }
    symlink(dir.join("clave.txt"), app.join("enlace.txt")).unwrap();
    symlink(&dir, app.join("arriba")).unwrap();
    symlink(".env", app.join("env.txt")).unwrap();
    symlink("visible.txt", app.join("dentro.txt")).unwrap();

    let server = DevServer::start(&app, &[]);
    for path in ["/visible.txt", "/dentro.txt", "/.well-known/a.txt"] {
        assert!(server.request("GET", path).1.ends_with("contenido"), "{path}");
    }
    for path in ["/.env", "/%2eenv", "/.git/config.txt", "/env.txt", "/enlace.txt", "/arriba/clave.txt", "/../clave.txt"] {
        assert_eq!(server.request("GET", path).0, 404, "{path}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// El nombre de un módulo de JavaScript no puede convertirse en código del ejecutor de pruebas.
#[test]
fn e2e_test_runner_escapes_import_module_names() {
    let dir = temp_dir("test_seguro");
    let file = dir.join("a.rt");
    let made = dir.join("hecho").display().to_string().replace('\\', "/");
    let src = r#"module a
import "\\\": 0, y: require('fs').writeFileSync('HECHO', 'x') }; //".f()
test "a" { f() assert(1 == 1, "ok") }
"#;
    fs::write(&file, src.replace("HECHO", &made)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("test").arg(&file).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!Path::new(&made).exists());
    let _ = fs::remove_dir_all(&dir);
}

/// Lo que un programa puede usar de `std` es lo que lleva `pub`, y eso es lo que explica el manual.
#[test]
fn e2e_std_shows_only_what_the_manual_explains() {
    use rtplus::hints::{RENAMED, is_offered, std_items};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/manual");
    let mut words = HashSet::new();
    let chapters = ["04-referencia-std.md", "07-aplicaciones-de-gestion.md", "18-uso-avanzado.md"];
    for chapter in chapters {
        let text = fs::read_to_string(root.join(chapter)).unwrap();
        words.extend(text.split(|c: char| !c.is_alphanumeric() && c != '_').map(str::to_string));
    }
    let ident = |c: char| !c.is_alphanumeric() && c != '_';
    for item in std_items() {
        if item.is_pub && !item.is_type {
            assert!(words.contains(&item.name), "{} es `pub` y no está en el manual", item.name);
        }
        // Un tipo que pide o devuelve una función pública se tiene que poder escribir.
        for word in item.signature.split(ident).filter(|_| item.is_pub && !item.is_type) {
            let private = std_items().iter().any(|t| t.module == item.module && t.is_type && t.name == word && !t.is_pub);
            assert!(!private, "'{}' usa el tipo interno {}", item.signature, word);
        }
    }
    for r in RENAMED.iter().filter(|r| !r.module.is_empty()) {
        assert!(std_items().iter().any(|i| i.module == r.module && i.name == r.new && is_offered(i)), "{}", r.new);
    }
    let http = rtplus::guide::text(Some("http")).unwrap();
    assert!(http.contains("http_send(") && !http.contains("timer_timeout") && !http.contains("storage_get"), "{}", http);
}

#[test]
fn e2e_programs_do_not_see_std_internals() {
    let check = |src: &str| {
        let mut diags = rtplus::diagnostic::Diagnostics::new();
        let (program, sources) = rtplus::loader::load_program_from_str("m.rt", src, None, &mut diags);
        rtplus::sema::check(&program, &mut diags);
        diags.render_all_files(&sources)
    };
    let out = check("module m\nimport \"std/json\"\nfn f() -> str { json_hex_digit(1) }\n");
    assert!(out.contains("'json_hex_digit' es una pieza interna de `std/json`") && out.contains("rtplus guide json"), "{}", out);
    let out = check("module m\nimport \"std/app\"\nfn f(_x: AppRt<int, int>) {}\n");
    assert!(out.contains("'AppRt' es una pieza interna de `std/app`"), "{}", out);
    let out = check("module m\nimport \"std/json\" as j\nfn f() -> str { j.json_hex_digit(1) }\n");
    assert!(out.contains("es privado") && out.contains("rtplus guide"), "{}", out);
    // Con alias se llega a todo lo público, y un nombre propio puede coincidir con uno interno.
    for src in [
        "module m\nimport \"std/map\" as d\nfn f() -> int { d.map_len(d.map_new()) }\n",
        "module m\nimport \"std/json\"\njson struct P { x: int }\nfn json_field(n: int) -> int { n }\nfn f() -> Json { p_to_json(P { x: json_field(1) }) }\n",
        "module m\nimport \"std/json\"\nfn f(json_ok: int) -> int { json_ok }\n",
    ] {
        assert_eq!(check(src), "", "{}", src);
    }
}

#[test]
fn e2e_old_names_warn_and_migrate_changes_them() {
    let dir = temp_dir("nombres");
    let app = "module app\nimport \"std/auth\"\nimport \"std/http\"\nimport \"std/router\"\n\
        export fn f(n: int, x: float) -> str {\n    let _a = can([\"a\"], \"a\")\n    timer_timeout(1, || {})\n\
        \x20   let _q = router_query_param(\"/\", \"q\")\n    \"${int_to_str(n)} \" + float_to_str(sqrt_f64(x)) + int_to_str(n) + int_to_str(n + 1)\n}\n";
    fs::write(dir.join("app.rt"), app).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.into_owned())
    };
    let (ok, text) = run(&["check", "app.rt"]);
    assert!(ok && text.contains("'can' es el nombre anterior de `auth_can`"), "{}", text);
    let (ok, text) = run(&["migrate", "app.rt", "--write"]);
    assert!(ok && text.ends_with("Resumen: 4 arreglados, 4 a mano\n"), "{}", text);
    let want = app
        .replace("import \"std/router\"\n", "import \"std/router\"\nimport \"std/math\"\n")
        .replace("can(", "auth_can(")
        .replace("${int_to_str(n)}", "${n}")
        .replace("sqrt_f64", "math_sqrt")
        .replace("+ int_to_str(n) +", "+ \"${n}\" +");
    assert_eq!(fs::read_to_string(dir.join("app.rt")).unwrap(), want);
    assert!(run(&["check", "app.rt"]).0);
    // Una función propia con ese nombre no es la de antes.
    assert_eq!(warnings("module m\nfn int_to_str(n: int) -> str { \"${n}\" }\nfn f() -> str { int_to_str(1) }\n"), "");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_calendar_dates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (ok, text) in rtplus_test_both(&root.join("tests/fixtures/fechas.rt")) {
        assert!(ok, "{}", text);
    }
    // Salirse de los años 1 a 9999 detiene el programa.
    let dir = std::env::temp_dir().join(format!("rtplus_fechas_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let first = "Date { year: 1, month: 1, day: 1 }";
    let last = "Date { year: 9999, month: 12, day: 31 }";
    for (i, call) in [
        format!("date_add_days({first}, -1)"),
        format!("date_add_days({last}, 1)"),
        format!("date_add_months({first}, -1)"),
        format!("date_add_months({last}, 1)"),
        "date_of(0.0 / 0.0, \"UTC\")".to_string(),
        "date_of(1.0e18, \"UTC\")".to_string(),
    ]
    .iter()
    .enumerate()
    {
        let path = dir.join(format!("f{i}.rt"));
        fs::write(&path, format!("module f\nimport \"std/date\"\ntest \"t\" {{ let _d = {call} }}\n")).unwrap();
        for (ok, text) in rtplus_test_both(&path) {
            assert!(!ok && text.contains("la fecha se sale de los años 1 a 9999"), "{call}: {text}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_ranges_and_lambdas_without_types() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (ok, text) in rtplus_test_both(&root.join("tests/fixtures/breve.rt")) {
        assert!(ok, "{}", text);
    }
    let error = |src: &str| {
        let src = format!("module m\nimport \"std/list\"\n{src}\n");
        let mut diags = rtplus::diagnostic::Diagnostics::new();
        let (program, sources) = rtplus::loader::load_program_from_str("m.rt", &src, None, &mut diags);
        rtplus::sema::check(&program, &mut diags);
        assert_eq!(diags.error_count(), 1, "{}", diags.render_all_files(&sources));
        diags.render_all_files(&sources)
    };
    for (src, want) in [
        ("fn f() -> int { let g = |x| x + 1 g(2) }", "aquí no se puede saber el tipo de 'x'"),
        ("fn f(xs: [int]) -> [int] { list_map(xs, |a, b| a + b) }", "sobra el parámetro 'b'"),
        ("fn f(xs: [int]) -> [str] { list_map(xs, |a| a.nombre) }", "se encontró 'int'"),
        ("fn f(xs: [int]) -> [int] { list_map(nada, |x| x + 1) }", "'nada'"),
        ("fn f(n: i64) { for _i in 0..n { } }", "un rango va de 'int' a 'int', se encontró 'i64'"),
        ("fn f(n: int) { for _i in 0..=n { } }", "`a..b + 1`"),
        ("fn f(n: int) { for _i in n { } }", "`for i in 0..n`"),
        ("fn f() { let _r = 0..3 }", "solo se escribe en un bucle"),
        ("fn f(a) -> int { a }", "se esperaba ':'"),
    ] {
        let out = error(src);
        assert!(out.contains(want), "{}", out);
    }
}

#[test]
fn e2e_warns_about_lists_kept_by_a_call_or_a_lambda() {
    let head = "module m\nimport \"std/list\"\nimport \"std/ref\"\nimport \"std/ui\"\nimport \"std/map\"\n\
        struct C { xs: [int], n: int }\nstruct F { leer: fn() -> int }\n\
        fn guarda(xs: [int]) -> C { C { xs: xs, n: len(xs) } }\n\
        fn otra(xs: [int]) -> C { let c = guarda(xs) C { ..c, n: 0 } }\n\
        fn quiza(xs: [int], si: bool) -> Option<C> { if si { return Some(otra(xs)) } None }\n\
        fn fila(xs: [int]) -> [[int]] { let mut out: [[int]] = [] push(out, xs) out }\n\
        fn fuera(r: Ref<[int]>, xs: [int]) { ref_set(r, xs) }\n\
        fn lector(xs: [int]) -> fn() -> int { || len(xs) }\n\
        fn cuenta(xs: [int]) -> int { let c = guarda(xs) len(c.xs) }\n\
        fn llama(f: fn() -> int) -> int { f() }\n";
    let out = |code: &str| warnings(&format!("{head}{code}\n"));
    // Se cambia una lista que otra variable, o algo de fuera, sigue teniendo dentro.
    for code in [
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) push(ys, 2) c.n }",
        "fn f() -> int { let mut ys = [1] let c = otra(ys) push(ys, 2) c.n }",
        "fn f() -> bool { let mut ys = [1] let c = quiza(ys, true) set_at(ys, 0, 2) c == None }",
        "fn f() -> int { let mut ys = [1] let c = fila(ys) push(ys, 2) len(c) }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) let d = c push(ys, 2) d.n }",
        "fn f() -> int { let mut ys = [1] let mut c = guarda([]) c = guarda(ys) push(ys, 2) c.n }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) if true { push(ys, 2) } c.n }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) let mut n = 0 for _i in 0..3 { n = n + c.n push(ys, 2) } n }",
        "fn f(r: Ref<[int]>) { let mut ys = [1] fuera(r, ys) push(ys, 2) }",
        "fn f() -> VNode { let mut ys = [ui_leaf(\"li\", \"\", \"a\")] let v = ui_el(\"ul\", \"\", ys) push(ys, v) v }",
    ] {
        let got = out(code);
        assert!(got.lines().count() == 1 && got.contains("que está en dos sitios desde la línea 16"), "{}\n{}", code, got);
    }
    for code in [
        "fn f() -> int { let mut ys = [1] let leer = || len(ys) push(ys, 2) leer() }",
        "fn f() -> int { let mut ys = [1] let leer = || len(ys) push(ys, 2) llama(leer) }",
    ] {
        let got = out(code);
        assert!(got.lines().count() == 1 && got.contains("que usa la función anónima de la línea 16"), "{}\n{}", code, got);
    }
    for code in [
        "fn f() -> F { let mut ys = [1] let r = F { leer: || len(ys) } push(ys, 2) r }",
        "fn f() -> int { let mut ys = [1] let leer = lector(ys) push(ys, 2) leer() }",
        "fn f() -> VNode { let mut ys = [1] let b = ui_btn(\"\", \"\", || { let _n = len(ys) }) push(ys, 2) b }",
    ] {
        assert!(out(code).contains("'push' cambia la lista 'ys'"), "{}", code);
    }
    // Aquí nadie nota el cambio.
    for code in [
        "fn f() -> int { let mut ys = [1] let n = cuenta(ys) push(ys, 2) n + len(ys) }",
        "fn f() -> int { let mut ys = [1] let n = guarda(ys).n push(ys, 2) n + len(ys) }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) let n = c.n push(ys, 2) n }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) if c.n > 1 { push(ys, 2) } else { return c.n } len(ys) }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) if true { push(ys, 2) return 1 } c.n }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) if true { push(ys, 2) } else { return c.n } len(ys) }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) ys = [] push(ys, 2) c.n }",
        "fn f() -> int { let mut ys = [1] let mut c = guarda(ys) push(ys, 2) c = guarda([]) c.n }",
        "fn f() -> [int] { let mut ys = [1] push(ys, len(list_map(ys, |x| x + len(ys)))) push(ys, 2) ys }",
        "fn f() -> int { let mut ys = [1] let n = llama(|| len(ys)) push(ys, 2) n }",
        "fn f() -> [int] { let mut ys: [int] = [] for i in 0..9 { let esta = |k: int| list_any(ys, |y| y == k) if not esta(i) { push(ys, i) } } ys }",
        "fn f() -> int { let mut ys = [1] let c = guarda(list_add(ys, 3)) push(ys, 2) c.n }",
        "fn f() -> int { let mut ys = [1] let c = guarda(ys) ys = list_add(ys, 2) c.n + len(ys) }",
    ] {
        assert_eq!(out(code), "", "{}", code);
    }
}

#[test]
fn e2e_warns_about_lists_given_to_an_unknown_function() {
    let head = "module m\nimport \"std/list\"\nstruct M { xs: [int], n: int }\nenum Msg { Lista([int]), Nada }\n\
        fn guarda(xs: [int]) -> M { M { xs: xs, n: 0 } }\n\
        fn largo(xs: [int]) -> int { len(xs) }\n\
        fn pasa(f: fn([int]), xs: [int]) { f(xs) }\n\
        fn crea(f: fn([int]) -> M, xs: [int]) -> M { f(xs) }\n\
        fn aplica<A, B>(f: fn(A) -> B, x: A) -> B { f(x) }\n\
        fn emisor() -> fn([int]) { |_xs| {} }\n";
    assert_warns(head, "que puede haber guardado la función llamada en la línea 11", &[
        // Lo que devuelve puede llevar la lista dentro.
        "fn f(g: fn([int]) -> M) -> int { let mut xs = [1] let m = g(xs) push(xs, 2) len(m.xs) }",
        "fn f(g: fn([int]) -> [[int]]) -> int { let mut xs = [1] let m = g(xs) set_at(xs, 0, 2) len(m) }",
        "fn f(g: fn([int]) -> Option<M>) -> bool { let mut xs = [1] let m = g(xs) push(xs, 2) m == None }",
        "fn f(g: fn([int]) -> M) -> int { let mut xs = [1] let h = g let m = h(xs) push(xs, 2) m.n }",
        "fn f(g: fn([int]) -> M) -> int { let mut xs = [1] let m = crea(g, xs) push(xs, 2) m.n }",
        // No devuelve nada: si recibe la lista es para usarla fuera.
        "fn f(send: fn(Msg)) { let mut xs = [1] send(Msg::Lista(xs)) push(xs, 2) }",
        "fn f(send: fn([int])) { let mut xs = [1] for i in 0..3 { push(xs, i) send(xs) } }",
        "fn f(g: fn([int])) { let mut xs = [1] pasa(g, xs) push(xs, 2) }",
        "fn f() { let mut xs = [1] let g = emisor() g(xs) push(xs, 2) }",
        "fn f() { let mut xs = [1] let g: fn([int]) = emisor() g(xs) push(xs, 2) }",
    ]);
    // De estas se sabe qué hacen.
    assert_warns(head, "que está en dos sitios desde la línea 11", &[
        "fn f() -> int { let mut xs = [1] let g = guarda let m = g(xs) push(xs, 2) m.n }",
        "fn f() -> int { let mut xs = [1] let g = |ys: [int]| M { xs: ys, n: 1 } let m = g(xs) push(xs, 2) m.n }",
    ]);
    for code in [
        "fn f(send: fn(Msg)) { let mut xs = [1] push(xs, 2) send(Msg::Lista(xs)) }",
        "fn f(send: fn([int])) { let mut xs = [1] send(list_add(xs, 3)) push(xs, 2) }",
        "fn f(send: fn([int])) { let mut xs = [1] for i in 0..3 { push(xs, i) send(xs) xs = [] } }",
        "fn f(send: fn(int)) { let mut xs = [1] send(len(xs)) push(xs, 2) }",
        "fn f(g: fn([int]) -> M) -> int { let mut xs = [1] let m = g(xs) let n = m.n push(xs, 2) n }",
        "fn f(g: fn([int]) -> int) -> int { let mut xs = [1] let n = g(xs) push(xs, 2) n }",
        "fn f(g: fn([int]) -> Result<int, str>) -> bool { let mut xs = [1] let n = g(xs) push(xs, 2) n == Ok(1) }",
        "fn f() -> int { let mut xs = [1] let g = largo let n = g(xs) push(xs, 2) n }",
        "fn f() -> int { let mut xs = [1] let g = |ys: [int]| len(ys) let n = g(xs) push(xs, 2) n }",
        "fn f() -> int { let mut xs = [1] let n = aplica(largo, xs) push(xs, 2) n }",
        "fn f() -> [int] { let mut xs = [3, 1] let menor = |a: int, b: int| a < b let ys = list_sort(xs, menor) push(xs, 2) ys }",
    ] {
        assert_eq!(all_warnings(&format!("{}{}\n", head, code)), "", "{}", code);
    }
}

#[test]
fn e2e_warns_about_a_ref_in_the_model() {
    let program = |types: &str, init: &str| {
        format!(
            "module m\nimport \"std/app\"\nimport \"std/form\"\nimport \"std/ref\"\nenum Msg {{ Nada }}\n{types}\n\
             fn update(m: M, _g: Msg) -> M {{ m }}\n\
             fn view(_m: M, _s: fn(Msg)) -> VNode {{ ui_leaf(\"p\", \"\", \"\") }}\n\
             fn efecto(_m: M, _g: Msg, _s: fn(Msg)) {{}}\n\
             export fn init() {{\n{init}\n}}\n"
        )
    };
    let run = "app_run(\"#app\", M { c: ref_new(1) }, update, view)";
    for (types, init, place) in [
        ("struct M { c: Ref<int> }", run, " en 'M.c'"),
        ("struct M { c: Ref<int> }", "app_run_fx(\"#app\", M { c: ref_new(1) }, update, view, efecto)", " en 'M.c'"),
        ("struct M { c: Ref<int> }", "let m = M { c: ref_new(1) }\nlet _s = app_run(\"#app\", m, update, view)", " en 'M.c'"),
        ("struct D { v: Ref<int> }\nstruct M { c: [D] }", "app_run(\"#app\", M { c: [] }, update, view)", " en 'D.v'"),
        ("struct M { c: Option<[Ref<int>]> }", "app_run(\"#app\", M { c: None }, update, view)", " en 'M.c'"),
        ("enum P { Vacia, Con(Ref<int>) }\nstruct M { c: P }", "app_run(\"#app\", M { c: P::Vacia }, update, view)", " en 'P::Con'"),
        ("struct Caja<T> { v: T }\nstruct M { c: Caja<Ref<int>> }", "app_run(\"#app\", M { c: Caja { v: ref_new(1) } }, update, view)", ".v'"),
    ] {
        let out = all_warnings(&program(types, init));
        assert!(out.lines().count() == 1 && out.contains("el modelo de la app lleva una caja `Ref`") && out.contains(place), "{}\n{}", types, out);
    }
    // En el estado de un componente, igual. En sus `props`, no.
    let part = |props: &str, state: &str, p: &str, s: &str| {
        all_warnings(&format!(
            "module m\nimport \"std/app\"\nimport \"std/api\"\nimport \"std/part\"\nimport \"std/ref\"\nstruct P {{ {props} }}\nstruct E {{ {state} }}\n\
             pub fn caja() -> VNode {{\n    app_part(part_new(\"c\", |_p: P| E {{ {s} }}, |_p: P, e: E, _g: int| e, |_p: P, _e: E, _s: fn(int)| ui_leaf(\"p\", \"\", \"\")), \"k\", P {{ {p} }})\n}}\n\
             export fn init() {{ app_run(\"#a\", 0, |m: int, _g: int| m, |_m: int, _s: fn(int)| caja()) }}\n"
        ))
    };
    let out = part("n: int", "c: Ref<int>", "n: 1", "c: ref_new(1)");
    assert!(out.contains("9:14: el estado del componente lleva una caja `Ref` en 'E.c'"), "{}", out);
    let out = part("c: Ref<int>", "a: ApiLatest", "c: ref_new(1)", "a: api_latest()");
    assert!(!out.contains("caja `Ref`"), "{}", out);

    for (types, init) in [
        // La caja de `Form` es de `std`, que la usa solo en `form_effect`.
        ("struct M { c: Form }", "app_run(\"#app\", M { c: form_new(\"f\", []) }, update, view)"),
        // Fuera del modelo es lo recomendado.
        ("struct M { c: int }", "let veces = ref_new(0)\napp_run_fx(\"#app\", M { c: 1 }, update, view, |_m, _g, _s| ref_set(veces, 1))"),
        ("struct M { c: int, sig: Option<M> }", "app_run(\"#app\", M { c: 1, sig: None }, update, view)"),
    ] {
        assert_eq!(all_warnings(&program(types, init)), "", "{}", types);
    }
    // Un `app_run` del programa no es el de `std/app`.
    let own = "module m\nimport \"std/ref\"\nfn app_run<T>(_s: str, _m: T) {}\nexport fn init() { app_run(\"\", ref_new(1)) }\n";
    assert_eq!(all_warnings(own), "");
}

/// `x += y` es `x = x + y`: con las mismas reglas, las mismas comprobaciones y el mismo código.
#[test]
fn e2e_compound_assignment_is_the_long_form() {
    let short = r#"module cuentas

mut total: int = 0
mut veces: int = 0

fn siguiente() -> int {
    veces += 1
    veces
}

export fn enteros(n: int) -> int {
    let mut x = n
    x += 5
    x -= 2
    x *= 1 + 2
    x /= 4
    x %= 7
    x
}
export fn largos(n: i64) -> i64 {
    let mut x = n
    x += 3000000000
    x *= 2
    x -= 1
    x /= 3
    x %= 1000
    x
}
export fn decimales(n: float) -> float {
    let mut x = n
    x += 1.5
    x -= 0.5
    x *= 1.0 + 1.0
    x /= 4.0
    x
}
export fn global(n: int) -> int {
    total += n
    total *= 2
    total
}
export fn una_vez() -> int {
    let mut x = 10
    x += siguiente()
    x -= siguiente()
    x * 100 + veces
}
export fn negativos() -> int {
    let mut x = 5
    x -= -1
    x += -3
    for i in 0..3 { x += i; x -= 1 }
    let x = x
    x
}
export fn sumar(a: int, b: int) -> int {
    let mut x = a
    x += b
    x
}
export fn dividir(a: int, b: int) -> int {
    let mut x = a
    x /= b
    x
}
export fn resto(a: int, b: int) -> int {
    let mut x = a
    x %= b
    x
}
// Con una lista, el módulo también comprueba las divisiones.
export fn elemento(i: int) -> int { [1, 2][i] }

test "cuentas" {
    assert(enteros(10) == 2, "39 / 4 % 7")
    assert(largos(0 as i64) == (999 as i64), "5999999999 / 3 % 1000")
    assert(decimales(2.0) == 1.5, "3.0 * 2.0 / 4.0")
    assert(global(3) == 6 and global(1) == 14, "la global")
    assert(una_vez() == 902, "10 + 1 - 2, con dos llamadas")
    assert(negativos() == 3, "5 + 1 - 3 + 3 - 3")
}
"#;
    // La forma larga, con paréntesis donde hay una cuenta a la derecha.
    let mut long = String::new();
    for line in short.lines() {
        let mut line = line.to_string();
        for sign in ["+", "-", "*", "/", "%"] {
            let mark = format!(" {sign}= ");
            while let Some(at) = line.find(&mark) {
                let start = line[..at].rfind(|c: char| !c.is_alphanumeric() && c != '_').map_or(0, |i| i + 1);
                let name = line[start..at].to_string();
                let from = at + mark.len();
                let to = line[from..].find([';', '}']).map_or(line.len(), |i| from + i);
                let value = line[from..to].trim().to_string();
                line.replace_range(start..to, &format!("{name} = {name} {sign} ({value})"));
            }
        }
        long.push_str(&line);
        long.push('\n');
    }
    assert!(!long.contains("+=") && long.contains("x = x * (1 + 2)"), "{long}");

    let dir = temp_dir("compuesta");
    let path = dir.join("cuentas.rt");
    fs::write(&path, short).unwrap();
    for (ok, text) in rtplus_test_both(&path) {
        assert!(ok, "{text}");
    }
    let build = |src: &str, release: bool, wasm_gc: bool| {
        let mut options = CompileOptions { release, ..CompileOptions::default() };
        if wasm_gc {
            options.target = Target::WasmGc;
        }
        rtplus::compile_source_with_options("cuentas.rt", src, &options).map(|out| out.wasm_bytes).unwrap()
    };
    assert!(build(short, true, false) == build(&long, true, false), "el .wasm publicado es el mismo");
    assert!(build(short, true, true) == build(&long, true, true), "y el de wasm-gc");

    // Las mismas comprobaciones al ejecutar, con su línea.
    for release in [false, true] {
        let options = CompileOptions { release, ..CompileOptions::default() };
        let out = rtplus::compile_source_with_options("cuentas.rt", short, &options).unwrap();
        fs::write(dir.join("cuentas.wasm"), &out.wasm_bytes).unwrap();
        fs::write(dir.join("cuentas.mjs"), &out.js_bridge).unwrap();
        let script = format!(
            r#"
import fs from "node:fs";
const {{ loadRtModule }} = await import({mjs:?});
{helper}const e = decoded((await loadRtModule(new Uint8Array(fs.readFileSync({wasm:?})))).exports);
for (const f of [() => e.sumar(2147483647, 1), () => e.dividir(1, 0), () => e.resto(1, 0)]) {{
  try {{ console.log("siguió", f()); }} catch (err) {{ console.log(err.message); }}
}}
"#,
            mjs = dir.join("cuentas.mjs").to_string_lossy(),
            wasm = dir.join("cuentas.wasm").to_string_lossy(),
            helper = decoded_exports(&dir, &out),
        );
        let text = run_node(&script);
        let lines: Vec<&str> = text.lines().collect();
        for (line, at, why) in [(0, "cuentas.rt:58:5", "no cabe"), (1, "cuentas.rt:63:5", "cero"), (2, "cuentas.rt:68:5", "cero")] {
            assert!(lines[line].contains(at) && lines[line].contains(why), "release {release}: {text}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_compound_assignment_errors_format_and_editor() {
    let compile = |body: &str| {
        let src = format!(
            "module m\nconst C: int = 1\nstruct P {{ x: int }}\nexport fn f(a: int, p: P, xs: [int]) {{\n    let q = 1\n    let mut n = 1\n    let mut d = 1.5\n    let mut s = \"a\"\n    let mut l = [1]\n    let mut b = true\n    let mut o: Option<int> = None\n    {body}\n}}\n"
        );
        rtplus::compile_source_with_options("m.rt", &src, &CompileOptions::default()).map(|_| ()).map_err(|e| e.to_string())
    };
    for (body, at, message, note) in [
        ("q += 1", 5, "no se puede reasignar la variable inmutable 'q'", "declárala como 'let mut q = ...'"),
        ("a += 1", 5, "no se puede reasignar la variable inmutable 'a'", "declárala como 'let mut a = ...'"),
        ("C += 1", 5, "no se puede reasignar la constante global 'C'", "declárala como 'mut C: ...'"),
        ("z += 1", 5, "variable 'z' no declarada", "`let mut z = ...`"),
        ("let g = || { n += 1 }", 18, "no se puede reasignar la variable inmutable 'n'", "std/ref"),
        ("s += \"b\"", 5, "`+=` solo funciona con números, y 's' es de tipo 'str'", "escribe `s = s + ...`"),
        ("s += 1", 5, "`+=` solo funciona con números, y 's' es de tipo 'str'", "escribe `s = s + ...`"),
        ("l += [2]", 5, "`+=` solo funciona con números, y 'l' es de tipo '[int]'", "`l = list_concat(l, ...)`"),
        ("b *= true", 5, "`*=` solo funciona con números, y 'b' es de tipo 'bool'", "`b = ...`"),
        ("o += 1", 5, "`+=` solo funciona con números, y 'o' es de tipo 'Option<int>'", "léelo antes con `match`"),
        ("n += 1.5", 5, "operandos de tipos distintos: 'int' y 'float'", "`valor as int`"),
        ("d -= 1", 5, "operandos de tipos distintos: 'float' y 'int'", "`valor as float`"),
        ("p.x += 1", 9, "se esperaba una expresión", "`p = Tipo { ..p, x: p.x + ... }`"),
        ("xs[0] *= 2", 11, "se esperaba una expresión", "`list_set(lista, i, lista[i] * ...)`"),
        ("let y = n += 1", 15, "se esperaba una expresión", "`n += ...` no da un valor"),
        ("match a { 1 => n += 1, _ => {} }", 22, "patrón inválido en 'match'", "va entre llaves"),
        ("n--", 1, "se esperaba una expresión", "no hay `--`: escribe `n -= 1`"),
    ] {
        let text = compile(body).expect_err(body);
        let line = if body == "n--" { 13 } else { 12 };
        assert!(text.contains(&format!("m.rt:{line}:{at}: error: {message}")), "{body}:\n{text}");
        assert!(text.lines().any(|l| l.starts_with("nota: ") && l.contains(note)), "{body}:\n{text}");
    }
    assert!(compile("n /= 0").unwrap_err().contains("división entre cero"));
    assert!(compile("d %= 2.0").unwrap_err().contains("inválido para tipo 'float'"));
    // Un solo error por nombre sin declarar.
    assert_eq!(compile("z += 1").unwrap_err().matches("error:").count(), 1);

    // Mismos avisos que la forma larga, también con el modo estricto.
    let warnings = |line: &str| {
        let src = format!("module m\nmut g: int = 0\nexport fn f() {{\n    {line}\n}}\n");
        let mut diags = rtplus::diagnostic::Diagnostics::new();
        let (program, sources) = rtplus::loader::load_program_from_str("m.rt", &src, None, &mut diags);
        rtplus::sema::check(&program, &mut diags);
        diags.make_strict();
        assert!(diags.has_errors(), "el modo estricto lo rechaza");
        diags.render_all_files(&sources).lines().filter(|l| l.contains("m.rt:") || l.starts_with("nota")).collect::<Vec<_>>().join("\n")
    };
    assert_eq!(warnings("g += 1"), warnings("g = g + 1"));

    // Formato: un espacio a cada lado, sin perder comentarios ni saltos.
    let raw = "module m\nexport fn f() -> int {\nlet mut n=1\nn+=1 // uno\nn-=-1\nn  *=  2;n/=2\n/* dos */ n%=5\nn +=\n// tres\n2\nn\n}\n";
    let want = "module m\nexport fn f() -> int {\n    let mut n = 1\n    n += 1 // uno\n    n -= -1\n    n *= 2; n /= 2\n    /* dos */ n %= 5\n    n +=\n    // tres\n        2\n    n\n}\n";
    assert_eq!(rtplus::format_source("m.rt", raw).unwrap(), want);
    assert_eq!(rtplus::format_source("m.rt", want).unwrap(), want);

    // El editor conoce la variable a los dos lados.
    let uri = "file:///no/existe/m.rt";
    let text = "module m\nexport fn f(paso: int) -> int {\n    let mut n = 1\n    n += paso\n    n\n}\n";
    for (character, want) in [(4, "let mut n"), (9, "param paso: int")] {
        let ask = format!(
            r#"{{"jsonrpc":"2.0","id":7,"method":"textDocument/hover","params":{{"textDocument":{{"uri":"{uri}"}},"position":{{"line":3,"character":{character}}}}}}}"#
        );
        let out = lsp_session(uri, text, &[ask]);
        assert!(out.contains("\"diagnostics\":[]") && out.contains(want), "{out}");
    }

    // `migrate` cambia los nombres anteriores también a la derecha.
    let dir = temp_dir("compuesta_migrate");
    let path = dir.join("app.rt");
    fs::write(&path, "module app\nexport fn f(x: float) -> float {\n    let mut d = 1.0\n    d += abs_f64(x)\n    d\n}\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(["migrate", "app.rt", "--write"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success());
    assert!(fs::read_to_string(&path).unwrap().contains("    d += math_abs(x)\n"));
    let _ = fs::remove_dir_all(&dir);
}

/// Variables de la regla que empieza por `selector {`, si está.
fn css_vars(css: &str, selector: &str) -> std::collections::BTreeMap<String, String> {
    css.split(&format!("\n{selector} {{"))
        .skip(1)
        .flat_map(|rule| rule.split('}').next().unwrap().split(';'))
        .filter_map(|line| line.trim().split_once(": "))
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

/// Contraste entre dos colores `#rgb` o `#rrggbb`, como lo mide WCAG.
fn contrast(a: &str, b: &str) -> f64 {
    let light = |color: &str| {
        let hex = color.strip_prefix('#').unwrap_or_else(|| panic!("color {color}"));
        let hex = if hex.len() == 3 { hex.chars().flat_map(|c| [c, c]).collect() } else { hex.to_string() };
        let part = |i: usize| {
            let v = u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(0) + 0.7152 * part(2) + 0.0722 * part(4)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Los temas solo usan lo que es del kit, van en su capa y se leen bien en claro y en oscuro.
#[test]
fn e2e_themes_are_readable_and_only_touch_the_kit() {
    let kit = include_str!("../src/std/kit.css");
    let (light, dark) = (css_vars(kit, ":root"), css_vars(kit, ":root[data-theme=\"dark\"]"));
    assert!(light.len() > 25 && dark.len() > 15 && kit.starts_with("@layer rt.kit {\n"));
    let light_theme = rtplus::themes::css("light").unwrap();
    assert_eq!(css_vars(light_theme, ":root"), light, "light es el aspecto normal del kit");
    assert_eq!(css_vars(light_theme, ":root[data-theme=\"dark\"]"), dark);
    let dark_theme = css_vars(rtplus::themes::css("dark").unwrap(), ":root:not([data-theme=\"light\"])");
    assert_eq!(dark_theme, dark, "dark son los colores oscuros del kit");

    for (name, _, css) in rtplus::themes::THEMES {
        assert!(css.contains("*/\n@layer rt.kit, rt.theme;\n@layer rt.theme {\n"), "{name}: capas");
        assert_eq!(css.matches("@layer").count(), 2, "{name}");
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{name}: llaves");
        assert!(!css.contains("url(") && !css.contains("@import") && !css.contains("!important"), "{name}");
        // Al imprimir no se aplican los colores: están todos detrás de `@media screen`.
        let (always, screen) = css.split_once("@media screen {").unwrap();
        assert!(!always.split_once("@layer rt.theme {").unwrap().1.contains('#'), "{name}: color al imprimir");
        for class in screen.split('.').skip(1).filter(|p| p.starts_with(|c: char| c.is_ascii_alphabetic())) {
            let class = class.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').next().unwrap();
            assert!(kit.contains(&format!(".{class}")), "{name}: .{class} no es del kit");
        }

        let (own, own_dark) = (css_vars(css, ":root"), css_vars(css, ":root[data-theme=\"dark\"]"));
        for var in own.keys().chain(own_dark.keys()) {
            assert!(light.contains_key(var), "{name}: {var} no es del kit");
        }
        // Un color cambiado solo en claro quedaría también en oscuro.
        for var in own.iter().filter(|(_, value)| value.starts_with('#')).map(|(var, _)| var) {
            assert!(own_dark.contains_key(var), "{name}: falta {var} en oscuro");
        }
        let mut day = light.clone();
        day.extend(own.clone());
        let mut night = light.clone();
        night.extend(dark.clone());
        night.extend(own);
        night.extend(own_dark);
        for (mode, vars) in [("claro", day), ("oscuro", night)] {
            let check = |front: &str, back: &str, least: f64| {
                let found = contrast(&vars[front], &vars[back]);
                assert!(found >= least, "{name} {mode}: {front} sobre {back} tiene {found:.2} de contraste");
            };
            for back in ["--rt-bg", "--rt-panel", "--rt-pick"] {
                for front in ["--rt-ink", "--rt-soft", "--rt-accent", "--rt-bad"] {
                    check(front, back, 4.5);
                }
            }
            for front in ["--rt-edge", "--rt-focus"] {
                check(front, "--rt-panel", 3.0);
                check(front, "--rt-bg", 3.0);
            }
            check("--rt-on-accent", "--rt-accent", 4.5);
            for tone in ["bad", "good", "warn", "info"] {
                check(&format!("--rt-{tone}"), &format!("--rt-{tone}-bg"), 4.5);
            }
        }
        // Un color fijo de fondo lleva al lado el de su texto.
        for rule in screen.split('{').filter_map(|r| r.split_once('}')).map(|(rule, _)| rule) {
            let value = |key: &str| rule.split(';').find_map(|d| d.trim().strip_prefix(key)?.strip_prefix(": "));
            if let Some(back) = value("background").filter(|b| b.starts_with('#')) {
                let front = value("color").unwrap_or_else(|| panic!("{name}: falta el color en {rule}"));
                assert!(contrast(front, back) >= 4.5, "{name}: {rule}");
            }
        }
    }
}

/// `[css] theme` mete el tema en el programa, en todos los comandos; sin él no ocupa nada.
#[test]
fn e2e_theme_in_rt_toml_reaches_the_program() {
    let dir = temp_dir("tema");
    let app = dir.join("app.rt");
    fs::write(&app, "module app\nimport \"std/kit\"\nexport fn init() { kit_start() }\ntest \"t\" { init() }\n").unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    };
    let mut sizes = Vec::new();
    for (toml, inside) in [("", false), ("[css]\ntheme = \"bootstrap\"\n", true)] {
        fs::write(dir.join("rt.toml"), format!("[build]\nentry = \"app.rt\"\n{toml}")).unwrap();
        let (ok, text) = run(&["build", "app.rt", "--js"]);
        assert!(ok, "{text}");
        let wasm = fs::read(dir.join("dist/app.wasm")).unwrap();
        let css = String::from_utf8_lossy(&wasm).into_owned();
        assert!(css.contains("@layer rt.kit {"));
        assert_eq!(css.contains("@layer rt.kit, rt.theme; @layer rt.theme {"), inside);
        assert_eq!(css.contains("#6c757d"), inside);
        assert!(!css.contains("Imita el aspecto"), "sin comentarios");
        sizes.push(wasm.len());
        let (ok, text) = run(&["test", "app.rt"]);
        assert!(ok, "{text}");
    }
    assert!(sizes[1] > sizes[0]);

    for (name, want) in [("bootstrpa", "rt.toml:4: no existe el tema 'bootstrpa': ¿querías decir 'bootstrap'?"), ("azul", "usa light, dark, corporate, bootstrap")] {
        fs::write(dir.join("rt.toml"), format!("[build]\nentry = \"app.rt\"\n[css]\ntheme = \"{name}\"\n")).unwrap();
        let (ok, text) = run(&["check", "app.rt"]);
        assert!(!ok && text.contains(want), "{text}");
    }

    let (ok, text) = run(&["theme"]);
    assert!(ok && rtplus::themes::THEMES.iter().all(|(name, _, _)| text.contains(name)), "{text}");
    let (ok, text) = run(&["theme", "corporate"]);
    assert!(ok);
    assert_eq!(text, rtplus::themes::css("corporate").unwrap());
    let (ok, text) = run(&["theme", "azul"]);
    assert!(!ok && text.contains("no existe el tema 'azul'"), "{text}");

    // Aviso claro cuando rt.toml configura un tema pero el programa no llama a kit_start().
    let sin_kit = dir.join("sin_kit.rt");
    fs::write(&sin_kit, "module sin_kit\nexport fn f() -> int { 1 }\n").unwrap();
    fs::write(dir.join("rt.toml"), "[build]\nentry = \"sin_kit.rt\"\n[css]\ntheme = \"dark\"\n").unwrap();
    let out_sin_kit = rtplus::compile_file_with_options(&sin_kit, &CompileOptions::default()).unwrap();
    assert!(out_sin_kit.warnings.contains("no llama a kit_start()"), "{}", out_sin_kit.warnings);

    // Un proyecto nuevo con `rtplus new` ya trae kit_start() y kit_button: activar un tema funciona de inmediato.
    let nuevo = rtplus::project::create_new_project(&dir, "mi_app_tema", "app").unwrap();
    let toml = fs::read_to_string(nuevo.join("rt.toml")).unwrap().replace("# theme = \"light\"", "theme = \"bootstrap\"");
    fs::write(nuevo.join("rt.toml"), toml).unwrap();
    let out_nuevo = rtplus::compile_file_with_options(&nuevo.join("src/main.rt"), &CompileOptions::default()).unwrap();
    let wasm_text = String::from_utf8_lossy(&out_nuevo.wasm_bytes);
    assert!(wasm_text.contains("@layer rt.theme {") && wasm_text.contains("#0d6efd"));
    assert!(out_nuevo.warnings.is_empty(), "{}", out_nuevo.warnings);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wasm_alloc_guards_oom_and_wrap_around() {
    let dir = temp_dir("alloc_oom");
    let app = dir.join("oom.rt");
    fs::write(
        &app,
        "module oom\n\
         import \"std/list\"\n\
         export fn blow_list() -> int {\n\
           let mut xs: [int] = []\n\
           for i in 0..100000 {\n\
             xs = list_add(xs, i)\n\
           }\n\
           len(xs)\n\
         }\n\
         export fn blow_str() -> int {\n\
           let mut s = \"aaaaaaaaaa\"\n\
           for i in 0..30 {\n\
             s = s + s\n\
           }\n\
           str_len(s)\n\
         }\n",
    )
    .unwrap();
    let opts = rtplus::CompileOptions {
        max_memory: 1,
        target: Target::Wasm,
        ..rtplus::CompileOptions::default()
    };
    let out = rtplus::compile_file_with_options(&app, &opts).unwrap();
    let wasm_path = dir.join("oom.wasm");
    fs::write(&wasm_path, &out.wasm_bytes).unwrap();
    let check_js = format!(
        "const fs = require('fs');\n\
         const bytes = fs.readFileSync({:?});\n\
         (async () => {{\n\
           if (!WebAssembly.validate(bytes)) {{ await WebAssembly.compile(bytes); throw new Error('WASM inválido'); }}\n\
           let trapped = 0;\n\
           const rt = {{\n\
             __rt_trap: (m) => {{ if (m === -2) trapped++; }},\n\
           }};\n\
           const mod = await WebAssembly.compile(bytes);\n\
           for (const fnName of ['blow_list', 'blow_str']) {{\n\
             const inst = await WebAssembly.instantiate(mod, {{ rt }});\n\
             let failed = false;\n\
             try {{ inst.exports[fnName](); }} catch (_) {{ failed = true; }}\n\
             if (!failed) throw new Error(fnName + ' debía detenerse por OOM');\n\
           }}\n\
           if (trapped < 2) throw new Error('faltó aviso OOM (-2): ' + trapped);\n\
         }})().catch(e => {{ console.error(e); process.exit(1); }});",
        wasm_path.to_string_lossy()
    );
    let out_node = Command::new("node").arg("-e").arg(&check_js).output().unwrap();
    assert!(
        out_node.status.success(),
        "node stderr: {}\nstdout: {}",
        String::from_utf8_lossy(&out_node.stderr),
        String::from_utf8_lossy(&out_node.stdout)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_project_warnings_for_startup_html_and_kit() {
    let dir = temp_dir("proj_avisos");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    let entry = proj.join("src/main.rt");

    // 1. Falta init()/main()
    fs::write(&entry, "module app\nfn ayuda() -> int { 1 }\n").unwrap();
    let out = rtplus::compile_file_with_options(&entry, &CompileOptions::default()).unwrap();
    assert!(out.warnings.contains("'export fn init()' ni 'main()'"), "{}", out.warnings);

    // 2. Selector #id no existe en index.html + std/router con ./dist/ + std/kit sin kit_start()
    fs::write(
        &entry,
        "module app\nimport \"std/app\"\nimport \"std/kit\"\nimport \"std/router\"\n\
         enum Msg { Ir }\nfn update(m: int, _g: Msg) -> int { m }\n\
         fn view(_m: int, _s: fn(Msg)) -> VNode { kit_button(Kind::Primary, \"Ir\", || {}) }\n\
         export fn init() { app_run(\"#raiz\", 0, update, view) }\n",
    )
    .unwrap();
    let out = rtplus::compile_file_with_options(&entry, &CompileOptions::default()).unwrap();
    assert!(out.warnings.contains("no existe id=\"raiz\" en index.html"), "{}", out.warnings);
    assert!(out.warnings.contains("usa './dist/' relativo junto con 'std/router'"), "{}", out.warnings);
    assert!(out.warnings.contains("no llama a 'kit_start()'"), "{}", out.warnings);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_lint_unused_mut_migrate_and_fixed_ui_keyed() {
    let dir = temp_dir("lint_nuevos");
    let file = dir.join("app.rt");
    fs::write(
        &file,
        "module app\nimport \"std/ui\"\n\
         export fn f() -> [VNode] {\n\
           let mut x = 1\n\
           let mut xs: [VNode] = []\n\
           for i in 0..3 {\n\
             push(xs, ui_keyed(\"fija\", ui_leaf(\"li\", \"\", \"${x + i}\")))\n\
           }\n\
           xs\n\
         }\n",
    )
    .unwrap();
    let out = rtplus::compile_file_with_options(&file, &CompileOptions::default()).unwrap();
    assert!(out.warnings.contains("'x' se declaró con 'mut', pero nunca cambia"), "{}", out.warnings);
    assert!(!out.warnings.contains("'xs' se declaró con 'mut'"), "{}", out.warnings);
    assert!(out.warnings.contains("'ui_keyed' usa una clave fija dentro de un bucle"), "{}", out.warnings);

    // rtplus migrate --write quita `mut ` de `x` sin tocar `xs` (que sí muta con `push`).
    let report = rtplus::migrate::run(&file, true).unwrap();
    assert!(report.contains("quitado 'mut'"), "{report}");
    let updated = fs::read_to_string(&file).unwrap();
    assert!(updated.contains("let x = 1"), "{updated}");
    assert!(updated.contains("let mut xs: [VNode] = []"), "{updated}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_extreme_optimizations_validate_and_reduce_code() {
    use rtplus::opt::OptLevel;
    let src = r#"module opt_ext
fn ayuda_larga(n: int) -> int {
    let a = n + 0
    let b = a * 1
    let c = b * 8
    let d = 2
    let e = c + d
    let f = if not (not (e > 0)) { e } else { 0 }
    f + 1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9
}

fn aplicar(f: fn(int) -> int, x: int) -> int {
    f(x)
}

export fn calc(n: int) -> int {
    let inc = |x: int| x + 1
    aplicar(|k: int| ayuda_larga(k), n) + inc(n)
}
"#;
    let std_out = rtplus::compile_source_with_options(
        "opt_ext.rt",
        src,
        &CompileOptions { release: true, optimize: OptLevel::Standard, ..CompileOptions::default() },
    )
    .unwrap();
    for level in [OptLevel::Size, OptLevel::Speed, OptLevel::Extreme] {
        let out = rtplus::compile_source_with_options(
            "opt_ext.rt",
            src,
            &CompileOptions { release: true, optimize: level, ..CompileOptions::default() },
        )
        .unwrap();
        assert!(out.wasm_bytes.len() <= std_out.wasm_bytes.len(), "{level:?}: {} > {}", out.wasm_bytes.len(), std_out.wasm_bytes.len());
        let dir = temp_dir("opt_ext");
        let wasm_path = dir.join("m.wasm");
        fs::write(&wasm_path, &out.wasm_bytes).unwrap();
        let js = format!(
            "import assert from 'node:assert/strict';\n\
             import fs from 'node:fs';\n\
             const bytes = fs.readFileSync({:?});\n\
             assert.ok(WebAssembly.validate(bytes));\n\
             const {{ instance }} = await WebAssembly.instantiate(bytes, {{ rt: {{ __rt_trap() {{}} }} }});\n\
             assert.equal(instance.exports.calc(3), (3 * 8 + 2 + 45) + 4);\n\
             console.log('OK');",
            wasm_path.to_string_lossy()
        );
        assert_eq!(run_node(&js), "OK");
        let _ = fs::remove_dir_all(&dir);
    }

    let cfg = rtplus::project::ProjectConfig::parse("[build]\noptimize = \"extreme\"\n").unwrap();
    assert_eq!(cfg.optimize, OptLevel::Extreme);
    assert!(rtplus::project::ProjectConfig::parse("[build]\noptimize = \"turbo\"\n").is_err());
}

#[test]
fn e2e_external_css_libs_csp_and_warnings() {
    let dir = temp_dir("css_libs");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    let cdn = "https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css";
    fs::write(
        proj.join("rt.toml"),
        format!("[build]\nentry = \"src/main.rt\"\n[css]\nlibs = [\"{cdn}\"]\n[security]\ncsp = \"strict\"\n"),
    )
    .unwrap();
    let (cfg, _) = rtplus::project::ProjectConfig::load(&proj).unwrap().unwrap();
    assert_eq!(cfg.css_libs, vec![cdn.to_string()]);
    let policy = cfg.security.policy();
    assert!(policy.contains("style-src 'self' https://cdn.jsdelivr.net"), "{policy}");
    assert!(policy.contains("font-src 'self' https://cdn.jsdelivr.net"), "{policy}");

    // Si falta el <link> en index.html, avisa; si está presente, no avisa ni por clases remotas.
    let out_missing = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default()).unwrap();
    assert!(out_missing.warnings.contains("no está enlazada en index.html"), "{}", out_missing.warnings);

    let html = fs::read_to_string(proj.join("index.html")).unwrap();
    fs::write(
        proj.join("index.html"),
        html.replace("</head>", &format!("  <link rel=\"stylesheet\" href=\"{cdn}\" />\n</head>")),
    )
    .unwrap();
    fs::write(proj.join("custom.css"), ".propia { color: red; }\n").unwrap();
    let out_ok = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default()).unwrap();
    assert!(out_ok.warnings.is_empty(), "{}", out_ok.warnings);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_public_dir_css_lib_linked_at_root_no_warning_or_duplicate() {
    let dir = temp_dir("css_libs_public");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    fs::create_dir_all(proj.join("public")).unwrap();
    fs::write(proj.join("public/styles.css"), "body { color: #111; }\n").unwrap();
    fs::write(
        proj.join("rt.toml"),
        "[build]\nentry = \"src/main.rt\"\nout_dir = \"dist\"\njs = true\npublic_dir = \"public\"\n[css]\nlibs = [\"./public/styles.css\"]\n[security]\ncsp = \"strict\"\n",
    )
    .unwrap();

    // Si falta en index.html, sugiere la ruta pública real (`/styles.css`), no `./public/styles.css`.
    let out_missing = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default()).unwrap();
    assert!(out_missing.warnings.contains("no está enlazada en index.html"), "{}", out_missing.warnings);
    assert!(out_missing.warnings.contains("href=\"/styles.css\""), "{}", out_missing.warnings);

    // Si index.html enlaza `/styles.css`, no hay falso aviso y `build` no duplica `dist/public/styles.css`.
    let html = fs::read_to_string(proj.join("index.html")).unwrap();
    fs::write(
        proj.join("index.html"),
        html.replace("</head>", "  <link rel=\"stylesheet\" href=\"/styles.css\" />\n</head>"),
    )
    .unwrap();
    let out_ok = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default()).unwrap();
    assert!(out_ok.warnings.is_empty(), "{}", out_ok.warnings);

    let build_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(build_out.status.success(), "{}", String::from_utf8_lossy(&build_out.stderr));
    let stderr = String::from_utf8_lossy(&build_out.stderr);
    assert!(!stderr.contains("no está enlazada en index.html"), "{stderr}");
    assert!(proj.join("dist/styles.css").is_file());
    assert!(!proj.join("dist/public/styles.css").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_task_all_runs_in_parallel_and_keeps_order() {
    let src = r#"module lote
import "std/task"
import "std/list"
import "std/ref"
import "std/test"

fn doblar(s: str) -> str {
    "${s}:${s}"
}

test "task_all procesa en orden y soporta lista vacía" {
    let vacio_ok = ref_new(false)
    task_all("v", doblar, [], |rs: [Result<str, TaskError>]| {
        ref_set(vacio_ok, len(rs) == 0)
    })
    assert(ref_get(vacio_ok), "lista vacía responde al instante")

    let vacio_xs: [str] = []
    let salida = ref_new(vacio_xs)
    task_all("lote", doblar, ["a", "b", "c", "d", "e", "f"], |rs: [Result<str, TaskError>]| {
        let mut xs: [str] = []
        for r in rs {
            match r {
                Ok(t) => push(xs, t),
                Err(_) => push(xs, "ERR"),
            }
        }
        ref_set(salida, xs)
    })
    test_wait(1)
    assert(ref_get(salida) == ["a:a", "b:b", "c:c", "d:d", "e:e", "f:f"], "mantiene el orden")
}
"#;
    let dir = temp_dir("task_all");
    let file = dir.join("lote.rt");
    fs::write(&file, src).unwrap();
    let ran = rtplus::project::run_tests(Some(&file), &TestOptions::default()).unwrap();
    assert_eq!(ran, TestSummary { passed: 1, failed: 0, broken: 0 });
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_std_gpu_compute_and_pay_as_you_go() {
    // Pay-as-you-go: un módulo que no usa std/gpu no recibe código WebGPU.
    let sin_gpu = rtplus::compile_source("m.rt", "module m\nexport fn f() -> int { 1 }\n").unwrap();
    assert!(!sin_gpu.js_bridge.contains("getGpu"));

    let src = r#"module gpu_app
import "std/gpu"
import "std/list"

mut estado: str = ""
export fn probar() {
    gpu_available(|ok: bool| {
        if not ok {
            estado = "no-gpu"
            return
        }
        let wgsl = "@group(0) @binding(0) var<storage, read> inp: array<f32>; @group(0) @binding(1) var<storage, read_write> out: array<f32>; @compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3<u32>) { out[id.x] = inp[id.x] * 2.0; }"
        gpu_compute(wgsl, [1.5, 4.0, 10.0], 3, 3, |r: Result<[float], str>| {
            match r {
                Ok(xs) => { estado = "${xs[0]},${xs[1]},${xs[2]}" },
                Err(e) => { estado = "err:" + e },
            }
        })
    })
}
export fn probar_malo(out_len: int) {
    let wgsl = "@group(0) @binding(0) var<storage, read> inp: array<f32>; @group(0) @binding(1) var<storage, read_write> out: array<f32>; @compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3<u32>) { out[id.x] = inp[id.x]; }"
    gpu_compute(wgsl, [1.0], out_len, 1, |r: Result<[float], str>| {
        match r {
            Ok(_) => { estado = "ok" },
            Err(e) => { estado = "err:" + e },
        }
    })
}
export fn ver() -> str { estado }
"#;
    let dir = temp_dir("gpu_test");
    let out = rtplus::compile_source("gpu_app.rt", src).unwrap();
    assert!(out.js_bridge.contains("getGpu"));
    fs::write(dir.join("gpu_app.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("gpu_app.mjs"), &out.js_bridge).unwrap();

    let js = format!(
        r#"import assert from "node:assert/strict";
import fs from "node:fs";
import {{ loadRtModule }} from {:?};
let gpuCalls = 0, devicesCreated = 0, pipelinesCreated = 0, destroyed = 0, failNext = false;
let resolveLost = null;
const mockNav = {{
  gpu: {{
    async requestAdapter() {{
      return {{
        async requestDevice() {{
          devicesCreated++;
          let stored = new Float32Array(0);
          const lost = new Promise((r) => {{ resolveLost = r; }});
          return {{
            lost,
            limits: {{ maxStorageBufferBindingSize: 64, maxComputeWorkgroupsPerDimension: 64 }},
            pushErrorScope() {{}},
            async popErrorScope() {{ return failNext ? {{ message: "shader inválido" }} : null; }},
            createShaderModule() {{ return {{ async getCompilationInfo() {{ return {{ messages: [] }}; }} }}; }},
            createBuffer({{ size }}) {{ return {{ size, data: new ArrayBuffer(size), async mapAsync() {{}}, getMappedRange() {{ return this.data; }}, unmap() {{}}, destroy() {{ destroyed++; }} }}; }},
            queue: {{
              writeBuffer(buf, _off, arr) {{ stored = new Float32Array(arr); }},
              submit() {{}},
            }},
            createComputePipeline() {{ pipelinesCreated++; return {{ getBindGroupLayout() {{ return {{}}; }} }}; }},
            createBindGroup({{ entries }}) {{
              const outBuf = entries[1].resource.buffer;
              const f = new Float32Array(outBuf.data);
              for (let i = 0; i < stored.length; i++) f[i] = stored[i] * 2;
              return {{}};
            }},
            createCommandEncoder() {{
              return {{
                beginComputePass() {{ return {{ setPipeline() {{}}, setBindGroup() {{}}, dispatchWorkgroups() {{ gpuCalls++; }}, end() {{}} }}; }},
                copyBufferToBuffer(src, sOff, dst, dOff, size) {{ new Uint8Array(dst.data, dOff, size).set(new Uint8Array(src.data, sOff, size)); }},
                finish() {{ return {{}}; }},
              }};
            }},
          }};
        }}
      }};
    }}
  }}
}};
const {{ instance, readStr }} = await loadRtModule(fs.readFileSync({:?}), {{ navigator: mockNav }});
instance.exports.probar();
await new Promise((r) => setTimeout(r, 30));
assert.equal(gpuCalls, 1);
assert.equal(devicesCreated, 1);
assert.equal(destroyed, 3);
assert.equal(readStr(instance.exports.ver()), "3,8,20");

// Error de validación WebGPU: reutiliza pipeline cacheado, devuelve Err y destruye los 3 buffers.
failNext = true;
instance.exports.probar();
await new Promise((r) => setTimeout(r, 30));
assert.equal(pipelinesCreated, 1);
assert.equal(destroyed, 6);
assert.equal(readStr(instance.exports.ver()), "err:shader inválido");

// Parámetros inválidos y límites del adaptador se rechazan antes de asignar VRAM.
instance.exports.probar_malo(0);
await new Promise((r) => setTimeout(r, 20));
assert.match(readStr(instance.exports.ver()), /^err:out_len y workgroups_x/);
instance.exports.probar_malo(100);
await new Promise((r) => setTimeout(r, 20));
assert.match(readStr(instance.exports.ver()), /^err:el buffer supera maxStorageBufferBindingSize/);
assert.equal(destroyed, 6);

// Si se pierde el dispositivo (device.lost), limpia caché, crea uno nuevo y recompila el pipeline.
failNext = false;
resolveLost({{ reason: "destroyed" }});
await new Promise((r) => setTimeout(r, 10));
instance.exports.probar();
await new Promise((r) => setTimeout(r, 30));
assert.equal(devicesCreated, 2);
assert.equal(pipelinesCreated, 2);
assert.equal(readStr(instance.exports.ver()), "3,8,20");
console.log("OK");
"#,
        rtplus::paths::to_url(&dir.join("gpu_app.mjs")),
        dir.join("gpu_app.wasm").to_string_lossy()
    );
    assert_eq!(run_node(&js), "OK");
    let _ = fs::remove_dir_all(&dir);

    // En `rtplus test`, el fallback de std/gpu funciona sin WebGPU.
    let tdir = temp_dir("gpu_rt_test");
    let tfile = tdir.join("gpu_fallback.rt");
    fs::write(
        &tfile,
        "module gpu_fallback\nimport \"std/gpu\"\nimport \"std/ref\"\nimport \"std/test\"\n\
         test \"gpu_available es false en rtplus test\" {\n\
           let ok = ref_new(true)\n\
           gpu_available(|v: bool| ref_set(ok, v))\n\
           assert(not ref_get(ok), \"sin WebGPU en rtplus test\")\n\
         }\n",
    )
    .unwrap();
    let ran = rtplus::project::run_tests(Some(&tfile), &TestOptions::default()).unwrap();
    assert_eq!(ran, TestSummary { passed: 1, failed: 0, broken: 0 });
    let _ = fs::remove_dir_all(&tdir);
}

#[test]
fn e2e_std_hardening_guards() {
    let dir = temp_dir("std_hardening");
    let src = r#"module std_hardening

import "std/ws"
import "std/http"
import "std/canvas"
import "std/format"
import "std/router"

mut estado: str = ""

export fn probar_ws_invalido() -> int {
    ws_connect("http://invalido", || {}, |_s: str| {}, |_c: int| {})
}

export fn probar_ws_ok() -> int {
    ws_connect("wss://ejemplo.test", || {}, |_s: str| {}, |c: int| { estado = "ws_close:${c}" })
}

export fn probar_ws_enviar(h: int) -> bool {
    ws_send(h, "hola")
}

export fn probar_http_malo() {
    http_send("POST", "/api", "{malo", "", |r: HttpResponse| { estado = "http:${r.status}" })
}

export fn probar_canvas(sel: str) -> int {
    canvas_get(sel)
}

export fn probar_format_extremo() -> str {
    let d = format_date(1.0e20, "short", "es", "")
    let m = format_money(100i64, "INVALID", "es")
    "${d}|${m}"
}

export fn probar_router_doble() {
    router_on_change(|h: str| { estado = "uno:${h}" })
    router_on_change(|h: str| { estado = "dos:${h}" })
}

export fn ver() -> str {
    estado
}
"#;
    let out = rtplus::compile_source("std_hardening.rt", src).unwrap();
    fs::write(dir.join("std_hardening.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("std_hardening.mjs"), &out.js_bridge).unwrap();

    let wasm_lit = format!("{:?}", dir.join("std_hardening.wasm").to_string_lossy());
    let js = format!(
        r##"import fs from "node:fs";
import assert from "node:assert/strict";
import {{ loadRtModule }} from "{}";

let hashListeners = 0;
let hashHandler = null;
const loc = {{ hash: "#inicio", pathname: "/", search: "" }};
const win = {{
  addEventListener(ev, fn) {{
    if (ev === "hashchange") {{ hashListeners++; hashHandler = fn; }}
  }},
  removeEventListener(ev, fn) {{
    if (ev === "hashchange" && hashHandler === fn) {{ hashListeners--; hashHandler = null; }}
  }},
}};
const fakeCtx = {{ clearRect() {{}} }};
const doc = {{
  querySelector(sel) {{
    if (sel === "#div") return {{ tagName: "DIV" }};
    if (sel === "#lienzo") return {{ getContext: () => fakeCtx }};
    return null;
  }},
}};

class FakeWS {{
  constructor(url) {{
    if (!url.startsWith("ws")) throw new SyntaxError("URL inválida");
    this.readyState = 1;
    FakeWS.last = this;
  }}
  send() {{ throw new Error("socket cerrado al enviar"); }}
}}

const bytes = fs.readFileSync({});
const {{ instance }} = await loadRtModule(bytes, {{
  window: win,
  location: loc,
  document: doc,
  WebSocket: FakeWS,
  fetch: async () => ({{ status: 200, headers: new Map(), text: async () => "ok" }}),
}});
const readStr = (ptr) => {{
  if (!ptr) return "";
  const m = instance.exports.memory;
  const len = new DataView(m.buffer).getUint32(ptr, true);
  return new TextDecoder().decode(new Uint8Array(m.buffer, ptr + 4, len));
}};
const writeStr = (s) => {{
  const b = new TextEncoder().encode(s);
  const p = instance.exports.__rt_alloc_str(b.length);
  new Uint8Array(instance.exports.memory.buffer, p + 4, b.length).set(b);
  return p;
}};

// 1. std/ws: URL inválida devuelve 0, ws_send que falla devuelve false, onclose no rompe.
assert.equal(instance.exports.probar_ws_invalido(), 0);
const hWs = instance.exports.probar_ws_ok();
assert.ok(hWs > 0);
assert.equal(instance.exports.probar_ws_enviar(hWs), 0);
FakeWS.last.onclose({{ code: 1000 }});
assert.equal(readStr(instance.exports.ver()), "ws_close:1000");

// 2. std/http: JSON de cabeceras malformado entrega status 0 sin lanzar excepción síncrona.
instance.exports.probar_http_malo();
await new Promise((r) => setTimeout(r, 15));
assert.equal(readStr(instance.exports.ver()), "http:0");

// 3. std/canvas: elemento no-canvas devuelve 0; llamadas repetidas devuelven el mismo handle.
assert.equal(instance.exports.probar_canvas(writeStr("#div")), 0);
const c1 = instance.exports.probar_canvas(writeStr("#lienzo"));
const c2 = instance.exports.probar_canvas(writeStr("#lienzo"));
assert.ok(c1 > 0);
assert.equal(c1, c2);

// 4. std/format: timestamp fuera de rango y moneda inválida devuelven texto vacío sin RangeError.
assert.equal(readStr(instance.exports.probar_format_extremo()), "|");

// 5. std/router: registrar dos veces solo deja 1 listener y ejecuta el último callback.
instance.exports.probar_router_doble();
assert.equal(hashListeners, 1);
loc.hash = "#nueva";
hashHandler();
assert.equal(readStr(instance.exports.ver()), "dos:#nueva");

console.log("OK");
"##,
        rtplus::paths::to_url(&dir.join("std_hardening.mjs")),
        wasm_lit
    );
    assert_eq!(run_node(&js), "OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_numeric_precision_edge_cases() {
    let dir = temp_dir("num_precision");
    let src = r#"module num_precision

import "std/format"
import "std/gpu"
import "std/json"

mut gpu_visto: str = ""

export fn probar_money_min() -> str {
    let min: i64 = -9223372036854775807 - 1
    money_input(min, 2)
}

export fn probar_money_small_neg() -> str {
    format_money(-50i64, "USD", "en-US")
}

export fn probar_json_preciso() -> str {
    json_stringify(Json::Float(0.00001))
}

export fn probar_gpu_small() {
    gpu_compute("@compute", [0.00001, 0.123456], 2, 1, |r: Result<[float], str>| {
        match r {
            Ok(xs) => { gpu_visto = "${xs[0]}|${xs[1]}" },
            Err(e) => { gpu_visto = "err:" + e },
        }
    })
}

export fn ver_gpu() -> str {
    gpu_visto
}
"#;
    let out = rtplus::compile_source("num_precision.rt", src).unwrap();
    fs::write(dir.join("num_precision.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("num_precision.mjs"), &out.js_bridge).unwrap();

    let wasm_lit = format!("{:?}", dir.join("num_precision.wasm").to_string_lossy());
    let js = format!(
        r##"import fs from "node:fs";
import assert from "node:assert/strict";
import {{ loadRtModule }} from "{}";

let gpuInputSeen = "";
const mockNav = {{
  gpu: {{
    async requestAdapter() {{
      return {{
        async requestDevice() {{
          let stored = new Float32Array(0);
          return {{
            limits: {{ maxStorageBufferBindingSize: 1024, maxComputeWorkgroupsPerDimension: 64 }},
            pushErrorScope() {{}},
            async popErrorScope() {{ return null; }},
            createShaderModule() {{ return {{ async getCompilationInfo() {{ return {{ messages: [] }}; }} }}; }},
            createBuffer({{ size }}) {{ return {{ size, data: new ArrayBuffer(size), async mapAsync() {{}}, getMappedRange() {{ return this.data; }}, unmap() {{}}, destroy() {{}} }}; }},
            queue: {{
              writeBuffer(_b, _o, arr) {{
                stored = new Float32Array(arr);
                gpuInputSeen = Array.from(arr).join(",");
              }},
              submit() {{}},
            }},
            createBindGroup() {{ return {{}}; }},
            createComputePipeline() {{ return {{ getBindGroupLayout() {{ return {{}}; }} }}; }},
            createCommandEncoder() {{
              return {{
                beginComputePass() {{ return {{ setPipeline() {{}}, setBindGroup() {{}}, dispatchWorkgroups() {{}}, end() {{}} }}; }},
                copyBufferToBuffer(_s, _so, dst) {{ new Float32Array(dst.data).set(stored); }},
                finish() {{ return {{}}; }},
              }};
            }},
          }};
        }},
      }};
    }},
  }},
}};

const bytes = fs.readFileSync({});
const {{ instance }} = await loadRtModule(bytes, {{ navigator: mockNav }});
const readStr = (ptr) => {{
  if (!ptr) return "";
  const m = instance.exports.memory;
  const len = new DataView(m.buffer).getUint32(ptr, true);
  return new TextDecoder().decode(new Uint8Array(m.buffer, ptr + 4, len));
}};

// 1. money_input con i64::MIN no desborda ni duplica el signo "-".
assert.equal(readStr(instance.exports.probar_money_min()), "-92233720368547758.08");

// 2. format_money con negativos menores que la unidad conserva el signo "-".
assert.match(readStr(instance.exports.probar_money_small_neg()), /^-/);

// 3. Json::Float conserva precisión completa (>4 decimales).
assert.equal(readStr(instance.exports.probar_json_preciso()), "0.00001");

// 4. gpu_compute serializa 0.00001 sin truncar a 0 antes de entrar en Float32Array.
instance.exports.probar_gpu_small();
await new Promise((r) => setTimeout(r, 30));
assert.ok(gpuInputSeen.startsWith("0.000009999999747378752") || gpuInputSeen.startsWith("0.00001"), gpuInputSeen);
assert.notEqual(gpuInputSeen.split(",")[0], "0");

console.log("OK");
"##,
        rtplus::paths::to_url(&dir.join("num_precision.mjs")),
        wasm_lit
    );
    assert_eq!(run_node(&js), "OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wasm_gc_parity_and_task_release() {
    let dir = temp_dir("wasm_gc_parity");
    let src = r#"module gc_parity

import "std/task"

mut visto: str = ""

export fn sumar(a: int, b: int) -> int { a + b }
export fn dividir(a: int, b: int) -> int { a / b }

fn doble(s: str) -> str { s + ":" + s }

export fn lanzar() {
    task_run("k1", doble, "ok", |r: Result<str, TaskError>| {
        match r {
            Ok(v) => { visto = v },
            Err(e) => { visto = "err:" + task_error_text(e) },
        }
    })
}

export fn ver() -> str { visto }
"#;
    let opts = CompileOptions {
        target: Target::WasmGc,
        release: true,
        ..CompileOptions::default()
    };
    let out = rtplus::compile_source_with_options("gc_parity.rt", src, &opts).unwrap();
    assert!(!out.wasm_bytes.is_empty() && out.js_bridge.contains("__rt_task_pack"));
    assert!(out.wat_text.contains("call_ref ") || out.wat_text.contains("return_call_ref "), "{}", out.wat_text);
    fs::write(dir.join("gc_parity.wasm"), &out.wasm_bytes).unwrap();
    fs::write(dir.join("gc_parity.mjs"), &out.js_bridge).unwrap();

    let helper = decoded_exports(&dir, &out);
    let wasm_lit = format!("{:?}", dir.join("gc_parity.wasm").to_string_lossy());
    let js = format!(
        r##"import fs from "node:fs";
import assert from "node:assert/strict";
import * as bridge from "{}";
{helper}
class FakeWorker {{
  constructor() {{}}
  terminate() {{}}
  postMessage(job) {{
    setTimeout(() => {{
      const out = bridge.runRtTask(job, (p) => this.onmessage({{ data: {{ p }} }}));
      this.onmessage({{ data: out }});
    }}, 0);
  }}
}}

const bytes = fs.readFileSync({});
const {{ instance }} = await bridge.loadRtModule(bytes, {{ Worker: FakeWorker }});
const e = decoded(instance.exports);

// 1. En --release, wasm-gc también detiene desbordamientos y división entre cero con código.
assert.throws(() => e.sumar(2147483647, 1), /gc_parity\.rt:7:42.*no cabe/);
assert.throws(() => e.dividir(1, 0), /gc_parity\.rt:8:44.*cero/);

// 2. std/task funciona en wasm-gc con Worker (__rt_task_pack / __rt_task_run).
e.lanzar();
await new Promise((r) => setTimeout(r, 30));
assert.equal(bridge.readStr(instance.exports.memory, e.ver()), "ok:ok");

console.log("OK");
"##,
        rtplus::paths::to_url(&dir.join("gc_parity.mjs")),
        wasm_lit,
    );
    assert_eq!(run_node(&js), "OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_build_gzip_and_minified_start_script() {
    let dir = temp_dir("build_gzip");
    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"gz\"\nversion = \"0.1.0\"\ntemplate = \"app\"\n\n[build]\nentry = \"app.rt\"\nout_dir = \"dist\"\njs = true\ngzip = true\n",
    )
    .unwrap();
    fs::write(
        dir.join("app.rt"),
        "module gz\nimport \"std/app\"\nexport fn init() { let _s = app_run(\"#app\", 0, |m: int, _g: int| m, |m: int, _s: fn(int)| ui_leaf(\"p\", \"\", \"${m}\")) }\n",
    )
    .unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let dist = dir.join("dist");
    let wasm = fs::read(dist.join("app.wasm")).unwrap();
    let mjs = fs::read(dist.join("app.mjs")).unwrap();
    let start = fs::read_to_string(dist.join("app.start.js")).unwrap();
    assert!(!start.contains("// El fallo"), "start.js debe ir minificado en release: {start}");
    assert!(!start.trim_end().contains('\n'), "start.js minificado en una línea: {start}");

    let wasm_gz = fs::read(dist.join("app.wasm.gz")).unwrap();
    let mjs_gz = fs::read(dist.join("app.mjs.gz")).unwrap();
    let start_gz = fs::read(dist.join("app.start.js.gz")).unwrap();
    assert!(wasm_gz.len() < wasm.len(), "wasm.gz={} wasm={}", wasm_gz.len(), wasm.len());
    assert!(mjs_gz.len() < mjs.len(), "mjs.gz={} mjs={}", mjs_gz.len(), mjs.len());
    assert!(start_gz.len() <= start.len());

    let verify_js = format!(
        r#"import fs from "node:fs";
import zlib from "node:zlib";
import assert from "node:assert/strict";
for (const name of ["app.wasm", "app.mjs", "app.start.js"]) {{
  const raw = fs.readFileSync({dist:?} + "/" + name);
  const gz = fs.readFileSync({dist:?} + "/" + name + ".gz");
  assert.deepEqual(zlib.gunzipSync(gz), raw, name);
}}
console.log("OK");
"#,
        dist = dist.to_string_lossy()
    );
    assert_eq!(run_node(&verify_js), "OK");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_seo_geo_new_project_and_prerender() {
    let base = temp_dir("seo_geo");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["new", "mi_web", "--template", "app"])
        .current_dir(&base)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let proj = base.join("mi_web");
    let html_tpl = fs::read_to_string(proj.join("index.html")).unwrap();
    assert!(html_tpl.contains("name=\"viewport\""), "{}", html_tpl);
    assert!(html_tpl.contains("name=\"description\""), "{}", html_tpl);
    assert!(proj.join("public/favicon.ico").is_file());
    assert!(proj.join("public/robots.txt").is_file());
    assert!(proj.join("public/llms.txt").is_file());

    // Sobrescribir main.rt para probar page_title, page_meta, page_canonical y page_json_ld con prerender --template.
    fs::write(
        proj.join("src/main.rt"),
        r##"module mi_web
import "std/app"
import "std/dom"

export fn init() {
    page_title("Catálogo SEO")
    page_meta("description", "Productos optimizados para SEO y GEO")
    page_meta("og:title", "Catálogo SEO")
    page_canonical("https://ejemplo.com/catalogo")
    page_json_ld("{\"@context\":\"https://schema.org\",\"@type\":\"WebPage\",\"name\":\"Catálogo\"}")
    let _s = app_run("#app", 0, |m: int, _g: int| m, |_m: int, _s: fn(int)| ui_el("main", "", [ui_leaf("h1", "", "Hola SEO")]))
}
"##,
    )
    .unwrap();

    let ssr_out = proj.join("ssr.html");
    let pre = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["prerender", "src/main.rt", "--template", "index.html", "-o"])
        .arg(&ssr_out)
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(pre.status.success(), "{}", String::from_utf8_lossy(&pre.stderr));

    let final_html = fs::read_to_string(&ssr_out).unwrap();
    assert!(final_html.contains("<title>Catálogo SEO</title>"), "{}", final_html);
    assert!(final_html.contains("content=\"Productos optimizados para SEO y GEO\""), "{}", final_html);
    assert!(!final_html.contains("Aplicación web hecha con RT+"), "{}", final_html);
    assert!(final_html.contains("property=\"og:title\""), "{}", final_html);
    assert!(final_html.contains("<link rel=\"canonical\" href=\"https://ejemplo.com/catalogo\" />"), "{}", final_html);
    assert!(final_html.contains("<script id=\"rt-json-ld\" type=\"application/ld+json\">{\"@context\":\"https://schema.org\",\"@type\":\"WebPage\",\"name\":\"Catálogo\"}</script>"), "{}", final_html);
    assert!(final_html.contains("<h1>Hola SEO</h1>"), "{}", final_html);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn e2e_kit_html5_components_and_runtime_parity() {
    let dir = temp_dir("kit_html5");
    let file = dir.join("app.rt");
    let src = r##"
module app
import "std/app"
import "std/kit"

export fn init() {
    let _s = app_run("#app", 0, |m: int, _g: int| m, |_m: int, _s: fn(int)| {
        kit_main([
            kit_header("top", [kit_title("HTML5")]),
            kit_nav("Principal", [kit_html_leaf("a", "rt-btn", [kit_attr("href", "#fin")], "Ir")]),
            kit_article([
                kit_details("Ver más", true, [kit_code("let x = 1"), kit_kbd("Enter")]),
                kit_figure("/img.png", "Logo", "Pie de foto"),
                kit_meter("Carga", 0.75, 0.0, 1.0),
                kit_video("/v.mp4", true, "/p.jpg"),
                kit_audio("/a.mp3", true),
                kit_pre("linea 1\nlinea 2"),
                kit_blockquote("Cita", "https://ejemplo.com"),
                kit_html("math", "", [kit_data("id", "m1")], [
                    kit_html_leaf("mi", "", [], "x"),
                ]),
            ]),
            kit_aside("Lateral", [kit_html_leaf("time", "", [kit_attr("datetime", "2026-12-26"), kit_aria("label", "Fecha")], "Hoy")]),
            kit_footer([kit_badge(Tone::Good, "OK")]),
        ])
    })
}
"##;
    fs::write(&file, src).unwrap();

    let compiled = rtplus::compile_file_with_options(&file, &rtplus::CompileOptions::default()).unwrap();
    assert!(compiled.js_bridge.contains("http://www.w3.org/1998/Math/MathML"));
    assert!(compiled.js_bridge.contains("ev.type === \"toggle\""));
    assert!(compiled.js_bridge.contains("k === \"selected\" || k === \"muted\" || k === \"open\""));

    let html = rtplus::prerender::prerender_file(&file, &rtplus::prerender::PrerenderOptions::default()).unwrap();
    for expected in [
        "<main class=\"rt-main\" id=\"principal\">",
        "<header class=\"top\">",
        "<nav class=\"rt-nav\" aria-label=\"Principal\">",
        "<article class=\"rt-article\">",
        "<details class=\"rt-details\" open=\"\"><summary>Ver más</summary>",
        "<code class=\"rt-code\">let x = 1</code>",
        "<kbd class=\"rt-kbd\">Enter</kbd>",
        "<figure class=\"rt-figure\"><img src=\"/img.png\" alt=\"Logo\" /><figcaption>Pie de foto</figcaption></figure>",
        "<meter class=\"rt-meter\" min=\"0\" max=\"1\" value=\"0.75\" aria-label=\"Carga\"></meter>",
        "<video class=\"rt-media\" src=\"/v.mp4\" poster=\"/p.jpg\" controls=\"\"></video>",
        "<audio class=\"rt-media\" src=\"/a.mp3\" controls=\"\"></audio>",
        "<pre class=\"rt-pre\">linea 1\nlinea 2</pre>",
        "<blockquote class=\"rt-quote\" cite=\"https://ejemplo.com\">Cita</blockquote>",
        "<math data-id=\"m1\"><mi>x</mi></math>",
        "<aside class=\"rt-aside\" aria-label=\"Lateral\"><time datetime=\"2026-12-26\" aria-label=\"Fecha\">Hoy</time></aside>",
        "<footer class=\"rt-footer\">",
    ] {
        assert!(html.contains(expected), "falta `{expected}` en:\n{html}");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_compiler_hardening_opt_and_malformed_inputs() {
    // Entradas malformadas no deben provocar panics en el compilador.
    for bad in [
        "",
        "module m\nexport fn f() -> int { ((((( }",
        "module m\nexport fn f() -> int { \"sin cerrar",
        "module m\nexport fn f(x: Option<int>) -> int { match x { Some(v) => v, ",
    ] {
        let _ = rtplus::compile_source("bad.rt", bad);
    }

    // OptLevel::Extreme con match y propagación de constantes debe mantener semántica exacta.
    let src = r#"
module m
export fn eval(opt: Option<int>, flag: bool) -> int {
    let base = 10
    let res = match opt {
        Some(v) => v + base,
        None => base,
    }
    if flag { res + 1 } else { res }
}
"#;
    let out = rtplus::compile_source_with_options(
        "opt_match.rt",
        src,
        &rtplus::CompileOptions { optimize: rtplus::opt::OptLevel::Extreme, ..Default::default() },
    )
    .unwrap();
    let dir = temp_dir("opt_hardening");
    let wasm = dir.join("m.wasm");
    fs::write(&wasm, &out.wasm_bytes).unwrap();
    let script = format!(
        "const fs = require('fs');\n\
         const buf = fs.readFileSync({:?});\n\
         WebAssembly.validate(buf) || process.exit(1);\n",
        wasm
    );
    let st = std::process::Command::new("node")
        .args(["-e", &script])
        .status()
        .unwrap();
    assert!(st.success());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wit_and_component_model_canonical_abi_in_v8() {
    let dir = temp_dir("wit_component");
    let src_path = dir.join("saludo.rt");
    let out_dir = dir.join("dist");
    fs::write(
        &src_path,
        r#"
module saludo
export fn doble(n: int) -> int { n * 2 }
export fn saludar(nombre: str) -> str { "Hola, " + nombre }
"#,
    )
    .unwrap();

    let st = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args([
            "build",
            src_path.to_str().unwrap(),
            "--target",
            "wasm",
            "--wit",
            "--component",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(st.success());

    let wit = fs::read_to_string(out_dir.join("saludo.wit")).unwrap();
    assert!(wit.contains("package rtplus:saludo;"), "{wit}");
    assert!(wit.contains("doble: func(n: s32) -> s32;"), "{wit}");
    assert!(wit.contains("saludar: func(nombre: string) -> string;"), "{wit}");

    let comp = fs::read(out_dir.join("saludo.component.wasm")).unwrap();
    assert_eq!(&comp[0..8], b"\0asm\x0d\x00\x01\x00");

    let core_wasm = out_dir.join("saludo.wasm");
    let js = format!(
        r#"
import assert from 'node:assert/strict';
import fs from 'node:fs';
const buf = fs.readFileSync({:?});
assert(WebAssembly.validate(buf));
const {{ instance }} = await WebAssembly.instantiate(buf, {{}});
const exp = instance.exports;
assert.equal(exp.doble(21), 42);
const enc = new TextEncoder().encode("Mundo");
const ptr = exp.cabi_realloc(0, 0, 1, enc.length);
new Uint8Array(exp.memory.buffer, ptr, enc.length).set(enc);
const retptr = exp.__wit_saludar(ptr, enc.length);
const dv = new DataView(exp.memory.buffer);
const outPtr = dv.getInt32(retptr, true);
const outLen = dv.getInt32(retptr + 4, true);
const outStr = new TextDecoder().decode(new Uint8Array(exp.memory.buffer, outPtr, outLen));
assert.equal(outStr, "Hola, Mundo");
"#,
        core_wasm
    );
    let node_out = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &js])
        .output()
        .unwrap();
    assert!(
        node_out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&node_out.stdout),
        String::from_utf8_lossy(&node_out.stderr)
    );
    let cfg = rtplus::project::ProjectConfig::parse(
        "[build]\nwasm_gc = false\nwit = true\ncomponent = true\n",
    )
    .unwrap();
    assert!(cfg.wit && cfg.component && !cfg.wasm_gc);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_modular_shell_and_chunks_lazy_mount_unmount_in_v8() {
    assert!(rtplus::project::ProjectConfig::parse("[[modules]]\nname = \"a\"\nentry = \"a.rt\"\n").is_err());
    assert!(
        rtplus::project::ProjectConfig::parse(
            "[shell]\nentry = \"s.rt\"\n[[modules]]\nname = \"a\"\nentry = \"a.rt\"\n[[modules]]\nname = \"a\"\nentry = \"b.rt\"\n"
        )
        .is_err()
    );

    let dir = temp_dir("modular_shell");
    let src_dir = dir.join("src");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(
        dir.join("rt.toml"),
        r#"
[package]
name = "erp"
version = "0.1.0"

[build]
out_dir = "dist"

[shell]
entry = "src/shell.rt"
events = ["toast"]

[[modules]]
name = "facturas"
entry = "src/facturas.rt"
route = "/facturas"

[[modules]]
name = "inventario"
entry = "src/inventario.rt"
route = "/inventario"
component = true
"#,
    )
    .unwrap();

    fs::write(
        src_dir.join("shell.rt"),
        r#"
module shell
import "std/kit"
export fn init() {
    let _v = kit_title("ERP")
}
"#,
    )
    .unwrap();

    fs::write(
        src_dir.join("facturas.rt"),
        r#"
module facturas
import "std/app"
import "std/kit"
import "std/shell"

export fn mount(container: str) {
    let initial = shell_get_session()
    let send = app_run(container, initial, |_m: str, next: str| next, |m: str, _s: fn(str)| {
        kit_card("Facturas", [kit_badge(Tone::Good, m)])
    })
    shell_on_context(|ctx: str| send(ctx))
    shell_emit_event("toast", "facturas-listas")
}

export fn unmount() {}
"#,
    )
    .unwrap();

    fs::write(
        src_dir.join("inventario.rt"),
        r#"
module inventario
export fn stock(n: int) -> int { n + 1 }
"#,
    )
    .unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let dist = dir.join("dist");
    let chunks = dist.join("chunks");
    assert!(dist.join("shell.wasm").is_file());
    assert!(chunks.join("facturas.wasm").is_file());
    assert!(chunks.join("facturas.mjs").is_file());
    assert!(chunks.join("inventario.wasm").is_file());
    assert!(chunks.join("inventario.wit").is_file());
    assert!(chunks.join("inventario.component.wasm").is_file());
    assert!(chunks.join("shell.wit").is_file());
    assert!(chunks.join("manifest.json").is_file());
    assert!(chunks.join("rt-shell.mjs").is_file());

    let rt_shell_url = rtplus::paths::to_url(&chunks.join("rt-shell.mjs"));
    let js = format!(
        r##"
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {{ pathToFileURL }} from 'node:url';
import {{ createShell }} from {rt_shell_url:?};

function makeEl(tag) {{
  return {{
    tagName: tag.toUpperCase(),
    localName: tag,
    children: [],
    attrs: {{}},
    style: {{ setProperty() {{}}, removeProperty() {{}} }},
    classList: {{ add() {{}}, remove() {{}} }},
    setAttribute(k, v) {{ this.attrs[k] = v; }},
    removeAttribute(k) {{ delete this.attrs[k]; }},
    appendChild(c) {{ this.children.push(c); }},
    get textContent() {{ return this._text ?? this.children.map((c) => c.textContent).join(""); }},
    set textContent(v) {{ this._text = String(v); this.children = []; }},
    get isConnected() {{ return true; }},
  }};
}}

const slot = makeEl("div");
const doc = {{
  querySelector: (s) => (s === "#slot" ? slot : null),
  createElement: (t) => makeEl(t),
  createElementNS: (_ns, t) => makeEl(t),
}};

const chunksDir = {chunks_dir:?};
const events = [];
const shell = createShell({{
  session: "user:ana",
  doc,
  importBridge: (u) => import(u),
  readWasm: async (rel) => fs.readFileSync(path.join(chunksDir, rel)),
}});
shell.onEvent("toast", (p) => events.push(p));

assert.equal(shell.resolveRoute("/facturas/1")?.name, "facturas");
await shell.mount("facturas", "#slot");
assert.equal(shell.mountedCount(), 1);
assert(slot.textContent.includes("user:ana"), slot.textContent);
assert.deepEqual(events, ["facturas-listas"]);

shell.setSession("user:luis");
assert(slot.textContent.includes("user:luis"), slot.textContent);

    assert.equal(shell.unmount("facturas"), true);
    assert.equal(shell.mountedCount(), 0);
    assert.equal(slot.textContent, "");
"##,
        rt_shell_url = rt_shell_url,
        chunks_dir = chunks
    );
    let node = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &js])
        .output()
        .unwrap();
    assert!(
        node.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&node.stdout),
        String::from_utf8_lossy(&node.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}


#[test]
fn e2e_std_router_http_api_and_shell_router_in_v8() {
    let dir = temp_dir("router_http");
    let src_path = dir.join("app.rt");
    let out_dir = dir.join("dist");
    fs::write(
        &src_path,
        r#"
module router_http
import "std/router"

export fn check() -> bool {
    let u = router_parse_url("/pedidos/42?filtro=a+b&orden=1#top")
    if u.path != "/pedidos/42" or u.query != "filtro=a+b&orden=1" or u.hash != "top" {
        return false
    }
    let qs = router_query_all("/pedidos/42?filtro=a+b&orden=1")
    if len(qs) != 2 or route_param(qs, "filtro") != "a b" or route_param(qs, "orden") != "1" {
        return false
    }
    let built = router_build_url("/buscar", [RouteParam { name: "q", val: "hola mundo" }])
    if built != "/buscar?q=hola%20mundo" {
        return false
    }
    let routes = [
        Route { name: "pedido", pattern: "/pedidos/:id" },
        Route { name: "not_found", pattern: "*" },
    ]
    match router_resolve(routes, "/pedidos/42?x=1") {
        Some(hit) => {
            if hit.name != "pedido" or hit.path != "/pedidos/42" or route_param(hit.params, "id") != "42" {
                return false
            }
        },
        None => return false,
    }
    match router_resolve(routes, "/otra/cosa") {
        Some(hit) => hit.name == "not_found",
        None => false,
    }
}

export fn nav_demo() -> str {
    let seen = [""]
    router_navigate("/inicio", |p: str| { set_at(seen, 0, p) })
    router_back_history()
    seen[0]
}
"#,
    )
    .unwrap();

    let st = std::process::Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args([
            "build",
            src_path.to_str().unwrap(),
            "--js",
            "--out-dir",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(st.success());

    let bridge_url = rtplus::paths::to_url(&out_dir.join("app.mjs"));
    let wasm_path = out_dir.join("app.wasm");
    let js = format!(
        r#"
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {{ loadRtModule }} from {bridge_url:?};

let backCalls = 0;
let pushed = [];
const loc = {{ pathname: "/", search: "" }};
const hist = {{
  pushState(_s, _t, u) {{ pushed.push(u); loc.pathname = u; }},
  back() {{ backCalls++; }},
}};
const rt = await loadRtModule(fs.readFileSync({wasm_path:?}), {{
  location: loc,
  history: hist,
}});
assert.equal(rt.exports.check(), 1);
assert.equal(rt.readStr(rt.exports.nav_demo()), "/inicio");
assert.deepEqual(pushed, ["/inicio"]);
assert.equal(backCalls, 1);
"#,
        bridge_url = bridge_url,
        wasm_path = wasm_path
    );
    let node = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &js])
        .output()
        .unwrap();
    assert!(
        node.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&node.stdout),
        String::from_utf8_lossy(&node.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_wasm_producers_section_in_both_targets_and_opt_out() {
    let dir = temp_dir("producers_sec");
    let src = "module p\nexport fn f() -> int { 7 }\n";
    let src_path = dir.join("p.rt");
    fs::write(&src_path, src).unwrap();

    for target in [rtplus::Target::WasmGc, rtplus::Target::Wasm] {
        let with_prod = rtplus::compile_source_with_options(
            "p.rt",
            src,
            &rtplus::CompileOptions { target, release: true, ..Default::default() },
        )
        .unwrap();
        let no_prod = rtplus::compile_source_with_options(
            "p.rt",
            src,
            &rtplus::CompileOptions { target, release: true, producer: false, ..Default::default() },
        )
        .unwrap();
        let w1 = dir.join("with.wasm");
        let w2 = dir.join("without.wasm");
        fs::write(&w1, &with_prod.wasm_bytes).unwrap();
        fs::write(&w2, &no_prod.wasm_bytes).unwrap();

        let js = format!(
            r#"
import assert from 'node:assert/strict';
import fs from 'node:fs';
const m1 = new WebAssembly.Module(fs.readFileSync({w1:?}));
const secs1 = WebAssembly.Module.customSections(m1, "producers");
assert.equal(secs1.length, 1);
const txt = new TextDecoder().decode(new Uint8Array(secs1[0]));
assert(txt.includes("processed-by") && txt.includes("rtplus"), txt);

const m2 = new WebAssembly.Module(fs.readFileSync({w2:?}));
assert.equal(WebAssembly.Module.customSections(m2, "producers").length, 0);
"#,
            w1 = w1,
            w2 = w2
        );
        let node = std::process::Command::new("node")
            .args(["--input-type=module", "-e", &js])
            .output()
            .unwrap();
        assert!(
            node.status.success(),
            "{:?} stderr: {}",
            target,
            String::from_utf8_lossy(&node.stderr)
        );
    }

    let cfg = rtplus::project::ProjectConfig::parse("[build]\nproducer = false\n").unwrap();
    assert!(!cfg.producer);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_public_static_dir_favicon_dev_and_build() {
    let base = temp_dir("public_static");
    let new_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["new", "sitio"])
        .current_dir(&base)
        .output()
        .unwrap();
    assert!(new_out.status.success(), "{}", String::from_utf8_lossy(&new_out.stderr));

    let proj = base.join("sitio");
    let html = fs::read_to_string(proj.join("index.html")).unwrap();
    assert!(html.contains("href=\"/favicon.ico\""), "{}", html);
    assert!(proj.join("public/favicon.ico").is_file());
    assert!(proj.join("public/robots.txt").is_file());
    assert!(proj.join("public/llms.txt").is_file());

    // Añadir un asset extra dentro de public/assets/
    fs::create_dir_all(proj.join("public/assets")).unwrap();
    fs::write(proj.join("public/assets/info.txt"), "hola-estatico").unwrap();

    // `rtplus build` debe copiar `public/` dentro de `dist/`.
    let build_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(build_out.status.success(), "{}", String::from_utf8_lossy(&build_out.stderr));
    assert!(proj.join("dist/favicon.ico").is_file());
    let dist_html = fs::read_to_string(proj.join("dist/index.html")).unwrap();
    assert!(dist_html.contains("src=\"./main.start.js\""), "{}", dist_html);
    assert!(!dist_html.contains("./dist/main.start.js"), "{}", dist_html);
    assert_eq!(fs::read_to_string(proj.join("dist/assets/info.txt")).unwrap(), "hola-estatico");

    // `rtplus dev` debe servir `/favicon.ico` desde `public/favicon.ico`.
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let mut child = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["dev", "--port", &port.to_string()])
        .current_dir(&proj)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    let mut resp = String::new();
    for _ in 0..40 {
        if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            use std::io::{Read, Write};
            s.write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .unwrap();
            let mut buf = Vec::new();
            let _ = s.read_to_end(&mut buf);
            resp = String::from_utf8_lossy(&buf).into_owned();
            if resp.contains("200 OK") {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();

    assert!(resp.contains("200 OK"), "{}", resp);
    assert!(resp.contains("image/x-icon"), "{}", resp);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn e2e_owasp_headers_file_and_dangerous_url_blocking() {
    let base = temp_dir("owasp_hard");
    let new_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["new", "segura"])
        .current_dir(&base)
        .output()
        .unwrap();
    assert!(new_out.status.success());

    let proj = base.join("segura");
    let build_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(build_out.status.success(), "{}", String::from_utf8_lossy(&build_out.stderr));

    // `rtplus new` activa `csp = "strict"`, así que `build` debe emitir `dist/_headers`.
    let headers = fs::read_to_string(proj.join("dist/_headers")).unwrap();
    assert!(headers.starts_with("/*\n"), "{}", headers);
    assert!(headers.contains("X-Frame-Options: DENY"), "{}", headers);
    assert!(headers.contains("Permissions-Policy: camera=(), microphone=(), geolocation=()"), "{}", headers);
    assert!(headers.contains("Cross-Origin-Resource-Policy: same-origin"), "{}", headers);
    assert!(headers.contains("Content-Security-Policy: "), "{}", headers);

    // También debe inyectar el respaldo `<meta>` CSP en `dist/index.html` (sin `frame-ancestors`).
    let dist_html = fs::read_to_string(proj.join("dist/index.html")).unwrap();
    assert!(dist_html.contains("http-equiv=\"Content-Security-Policy\""), "{}", dist_html);
    assert!(!dist_html.contains("frame-ancestors"), "{}", dist_html);

    // El puente JS debe bloquear también `vbscript:` y `data:text/html`.
    let compiled = rtplus::compile_source(
        "attr.rt",
        "module a\nimport \"std/ui\"\nexport fn f() -> MountedNode { ui_mount(0, ui_el_attrs(\"a\", \"\", [ui_attr(\"href\", \"vbscript:msgbox(1)\")], [])) }\n",
    )
    .unwrap();
    assert!(compiled.js_bridge.contains("vbscript:|data:text\\/html"));

    // Sin `csp = "strict"`, una aplicación emite aviso de seguridad.
    let no_csp_toml = "[package]\nname = \"mi_app\"\ntemplate = \"app\"\n[build]\nentry = \"src/main.rt\"\nout_dir = \"dist\"\njs = true\n";
    fs::write(proj.join("rt.toml"), no_csp_toml).unwrap();
    let warn_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(warn_out.status.success());
    let warn_stderr = String::from_utf8_lossy(&warn_out.stderr);
    assert!(warn_stderr.contains("csp = \"strict\""), "{warn_stderr}");

    // `--deploy all` con `csp = "strict"` genera plantillas para servidores propios y nube.
    fs::write(proj.join("rt.toml"), format!("{no_csp_toml}[security]\ncsp = \"strict\"\n")).unwrap();
    let deploy_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["build", "--deploy", "all"])
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(deploy_out.status.success(), "{}", String::from_utf8_lossy(&deploy_out.stderr));
    let nginx = fs::read_to_string(proj.join("deploy/nginx.conf")).unwrap();
    assert!(nginx.contains("application/wasm wasm;") && nginx.contains("X-Frame-Options"));
    let caddy = fs::read_to_string(proj.join("deploy/Caddyfile")).unwrap();
    assert!(caddy.contains("precompressed gzip") && caddy.contains("X-Frame-Options"));
    let htaccess = fs::read_to_string(proj.join("dist/.htaccess")).unwrap();
    assert!(htaccess.contains("AddType application/wasm .wasm") && htaccess.contains("Header always set"));
    assert!(fs::read_to_string(proj.join("dist/_redirects")).unwrap().contains("/index.html 200"));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn e2e_build_bundles_js_and_root_css_into_dist() {
    let dir = temp_dir("dist_self_contained");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("js")).unwrap();
    fs::create_dir_all(dir.join("vendor")).unwrap();

    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"sc\"\n[build]\nentry = \"src/main.rt\"\nout_dir = \"dist\"\njs = true\n[css]\nlibs = [\"./vendor/extra.css\"]\n[js]\nextra = \"js/extra.js\"\n",
    )
    .unwrap();
    fs::write(dir.join("index.html"), "<!doctype html><html><body><div id=\"app\"></div><script type=\"module\" src=\"./dist/main.start.js\"></script></body></html>").unwrap();
    fs::write(dir.join("styles.css"), "body { margin: 0; }").unwrap();
    fs::write(dir.join("vendor/extra.css"), ".ok { color: green; }").unwrap();
    fs::write(dir.join("js/extra.js"), "export function ping() { return 42; }\n").unwrap();
    fs::write(
        dir.join("src/main.rt"),
        "module sc\nimport extra.ping() -> int\nexport fn init() { let _x = ping() }\n",
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let dist = dir.join("dist");
    assert!(dist.join("index.html").is_file());
    assert!(dist.join("styles.css").is_file());
    assert!(dist.join("vendor/extra.css").is_file());
    assert!(dist.join("js/extra.js").is_file());
    let start = fs::read_to_string(dist.join("main.start.js")).unwrap();
    assert!(start.contains("./js/extra.js"), "{}", start);
    assert!(!start.contains("../js/extra.js"), "{}", start);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_compiler_i18n_en_cli_guide_new_and_stops() {
    let help = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["--help", "--lang", "en"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help_txt = String::from_utf8_lossy(&help.stdout);
    assert!(help_txt.contains("BUILD OPTIONS:"), "{}", help_txt);
    assert!(help_txt.contains("--lang es|en"), "{}", help_txt);

    let guide = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["guide", "--lang=en"])
        .output()
        .unwrap();
    assert!(guide.status.success());
    let guide_txt = String::from_utf8_lossy(&guide.stdout);
    assert!(guide_txt.contains("# RT+ Quick Guide"), "{}", guide_txt);

    let base = temp_dir("i18n_en");
    let new_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .args(["new", "english_app", "--lang", "en"])
        .current_dir(&base)
        .output()
        .unwrap();
    assert!(new_out.status.success(), "{}", String::from_utf8_lossy(&new_out.stderr));

    let proj = base.join("english_app");
    let toml = fs::read_to_string(proj.join("rt.toml")).unwrap();
    assert!(toml.contains("lang = \"en\""), "{}", toml);
    assert!(toml.contains("# RT+ project configuration."), "{}", toml);
    assert!(toml.contains("# headers = false"), "{}", toml);
    let html = fs::read_to_string(proj.join("index.html")).unwrap();
    assert!(html.contains("<html lang=\"en\">"), "{}", html);
    let llms = fs::read_to_string(proj.join("public/llms.txt")).unwrap();
    assert!(llms.contains("Web application built with RT+."), "{}", llms);
    let main_rt = fs::read_to_string(proj.join("src/main.rt")).unwrap();
    assert!(main_rt.contains("test \"add and reset\""), "{}", main_rt);

    let test_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("test")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(test_out.status.success(), "{}", String::from_utf8_lossy(&test_out.stderr));

    let build_out = Command::new(env!("CARGO_BIN_EXE_rtplus"))
        .arg("build")
        .current_dir(&proj)
        .output()
        .unwrap();
    assert!(build_out.status.success(), "{}", String::from_utf8_lossy(&build_out.stderr));

    let logs: Vec<String> = fs::read_dir(proj.join("logs"))
        .unwrap()
        .filter_map(|e| e.ok().map(|f| f.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    assert_eq!(logs.len(), 1);
    assert!(logs[0].contains("Diagnostic map for"), "{}", logs[0]);
    assert!(logs[0].contains("list index out of bounds"), "{}", logs[0]);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn e2e_build_minifies_html_js_and_obfuscate_bridge_in_v8() {
    let base = temp_dir("rtplus_obfuscate_html_js");
    let _ = fs::create_dir_all(base.join("js"));
    let _ = fs::write(
        base.join("rt.toml"),
        "[package]\nname = \"app\"\n\n[build]\nentry = \"main.rt\"\nout_dir = \"dist\"\njs = true\n\n[js]\nhelper = \"js/helper.js\"\n",
    );
    let _ = fs::write(
        base.join("js/helper.js"),
        "// Comentario de usuario\nexport function ping() {\n  if (true) /https?:\\/\\//.test('https://a.com');\n  return 42;\n}\n",
    );
    let _ = fs::write(
        base.join("index.html"),
        "<!doctype html>\n<html lang=\"es\">\n<head>\n  <!-- comentario secreto -->\n  <meta charset=\"utf-8\">\n  <script type=\"application/ld+json\">\n  {\n    \"@context\": \"https://schema.org\",\n    \"name\": \"App Demo\"\n  }\n  </script>\n</head>\n<body>\n  <div id=\"app\"></div>\n  <script type=\"module\" src=\"./main.start.js\"></script>\n</body>\n</html>\n",
    );
    let _ = fs::write(
        base.join("main.rt"),
        "import helper.ping() -> int\n\nexport fn saludo() -> str {\n  \"Hola Mundo\"\n}\n\nexport fn main() {\n  let _p = ping()\n}\n",
    );

    let bin = env!("CARGO_BIN_EXE_rtplus");
    let out = Command::new(bin)
        .current_dir(&base)
        .args(["build", "--obfuscate"])
        .output()
        .expect("rtplus build --obfuscate");
    assert!(
        out.status.success(),
        "stderr={}\nstdout={}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );

    let dist_html = fs::read_to_string(base.join("dist/index.html")).expect("read dist/index.html");
    assert!(!dist_html.contains("comentario secreto"), "html={dist_html}");
    assert!(dist_html.contains("src=\"./main.start.js\""), "html={dist_html}");
    assert!(dist_html.contains("\"@context\": \"https://schema.org\""), "html={dist_html}");

    let dist_js = fs::read_to_string(base.join("dist/js/helper.js")).expect("read dist/js/helper.js");
    assert!(dist_js.contains("/https?:\\/\\//.test"), "user [js] regex must stay intact: {dist_js}");

    let dist_mjs = fs::read_to_string(base.join("dist/main.mjs")).expect("read dist/main.mjs");
    assert!(dist_mjs.contains("export function readStr"), "mjs must preserve public export readStr");
    assert!(dist_mjs.contains("loadRtModule"), "mjs must preserve public loadRtModule");

    let wasm_lit = format!("{:?}", base.join("dist/main.wasm").to_string_lossy());
    let runner = format!(
        "import {{ readFileSync }} from 'node:fs';\n\
         import {{ loadRtModule, readStr, createRtImports }} from '{}';\n\
         import * as helper from '{}';\n\
         const wasm = readFileSync({});\n\
         const rt = await loadRtModule(wasm, {{ extraImports: {{ helper }} }});\n\
         const ptr = rt.exports.saludo();\n\
         const text = readStr(rt.memory, ptr);\n\
         if (text !== 'Hola Mundo') throw new Error('unexpected: ' + text);\n\
         if (typeof createRtImports !== 'function') throw new Error('missing createRtImports');\n\
         if (helper.ping() !== 42) throw new Error('unexpected ping');\n",
        rtplus::paths::to_url(&base.join("dist/main.mjs")),
        rtplus::paths::to_url(&base.join("dist/js/helper.js")),
        wasm_lit,
    );
    let runner_path = base.join("verify.mjs");
    fs::write(&runner_path, runner).expect("write verify.mjs");
    let node_out = Command::new("node")
        .arg(&runner_path)
        .output()
        .expect("run node verify.mjs");
    assert!(
        node_out.status.success(),
        "node stderr={}\nnode stdout={}",
        String::from_utf8_lossy(&node_out.stderr),
        String::from_utf8_lossy(&node_out.stdout)
    );

    let _ = fs::remove_dir_all(&base);
}

fn build_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).arg("build").args(args).current_dir(dir).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{text}");
    text
}

/// Un segundo `build` publica lo que ha cambiado, y `public/` gana a la raíz del proyecto.
#[test]
fn e2e_build_refreshes_the_page_and_its_styles() {
    let dir = temp_dir("dist_al_dia");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("vendor")).unwrap();
    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"d\"\n[build]\nentry = \"src/main.rt\"\njs = true\n[css]\nlibs = [\"./vendor/kit.css\"]\n",
    )
    .unwrap();
    fs::write(dir.join("src/main.rt"), "module d\nexport fn init() { }\n").unwrap();
    let page = |title: &str| {
        format!("<!doctype html><title>{title}</title><a href=\"https://x.com/dist/a\">a</a><script type=\"module\" src=\"/dist/main.start.js\"></script><script src='dist/otro.js'></script>")
    };
    for version in ["uno", "dos"] {
        fs::write(dir.join("index.html"), page(version)).unwrap();
        fs::write(dir.join("styles.css"), format!("/* {version} */")).unwrap();
        fs::write(dir.join("vendor/kit.css"), format!("/* kit {version} */")).unwrap();
        build_in(&dir, &[]);
        let html = fs::read_to_string(dir.join("dist/index.html")).unwrap();
        assert!(html.contains(&format!("<title>{version}</title>")), "{html}");
        // `/dist/` sigue siendo absoluta: la página arranca al recargar en `/envios/7`.
        assert!(html.contains("src=\"/main.start.js\""), "{html}");
        assert!(html.contains("src='./otro.js'"), "{html}");
        assert!(html.contains("https://x.com/dist/a"), "{html}");
        assert_eq!(fs::read_to_string(dir.join("dist/styles.css")).unwrap(), format!("/* {version} */"));
        assert_eq!(fs::read_to_string(dir.join("dist/vendor/kit.css")).unwrap(), format!("/* kit {version} */"));
    }
    fs::create_dir_all(dir.join("public")).unwrap();
    fs::write(dir.join("public/index.html"), "publica").unwrap();
    fs::write(dir.join("public/styles.css"), "publica").unwrap();
    build_in(&dir, &[]);
    assert_eq!(fs::read_to_string(dir.join("dist/index.html")).unwrap(), "publica");
    assert_eq!(fs::read_to_string(dir.join("dist/styles.css")).unwrap(), "publica");
    let _ = fs::remove_dir_all(&dir);
}

/// `dist/` lleva también los archivos que importa un `[js]`, sin que se pisen los del mismo nombre.
#[test]
fn e2e_build_copies_what_js_modules_import() {
    let dir = temp_dir("dist_js_importados");
    for folder in ["src", "js/uno", "js/dos", "js/vendor", "public/js/vendor"] {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"d\"\n[build]\nentry = \"src/main.rt\"\njs = true\n[js]\nuno = \"js/uno/x.js\"\ndos = \"js/dos/x.js\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.rt"),
        "module d\nimport uno.a() -> int\nimport dos.b() -> int\nexport fn init() { let _x = a() + b() }\nexport fn suma() -> int { a() + b() }\n",
    )
    .unwrap();
    fs::write(
        dir.join("js/uno/x.js"),
        "// import \"./comentado.js\"\nimport { base } from \"../vendor/base.js?v=1\";\nexport { otro } from './otro.mjs';\nexport const a = () => base;\n",
    )
    .unwrap();
    fs::write(dir.join("js/uno/otro.mjs"), "import\"./x.js\";export const otro = () => import(\"./tarde.js\");\n").unwrap();
    fs::write(dir.join("js/uno/tarde.js"), "export const t = new URL(\"./dato.json\", import.meta.url);\n").unwrap();
    fs::write(dir.join("js/uno/dato.json"), "{}").unwrap();
    fs::write(dir.join("js/vendor/base.js"), "export const base = 40;\n").unwrap();
    fs::write(dir.join("js/dos/x.js"), "export const b = () => 2;\nexport const c = () => import('./no-esta.js');\nimport \"../vendor/publica.js\";\n").unwrap();
    fs::write(dir.join("public/js/vendor/publica.js"), "").unwrap();
    let text = build_in(&dir, &[]);
    assert!(text.contains("'js/dos/x.js' importa './no-esta.js'"), "{text}");
    assert!(!text.contains("comentado") && !text.contains("publica.js"), "{text}");
    let js = dir.join("dist/js");
    for file in ["uno/x.js", "uno/otro.mjs", "uno/tarde.js", "uno/dato.json", "vendor/base.js", "dos/x.js"] {
        assert!(js.join(file).is_file(), "falta {file}");
    }
    let start = fs::read_to_string(dir.join("dist/main.start.js")).unwrap();
    assert!(start.contains("./js/uno/x.js") && start.contains("./js/dos/x.js"), "{start}");
    // Los de `dist/` se cargan entre sí.
    let node = Command::new("node")
        .args(["--input-type=module", "-e"])
        .arg(format!(
            "const u = await import({:?}); const d = await import({:?}); console.log(u.a() + d.b())",
            rtplus::paths::to_url(&js.join("uno/x.js")),
            rtplus::paths::to_url(&js.join("dos/x.js"))
        ))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&node.stdout).trim(), "42", "{}", String::from_utf8_lossy(&node.stderr));
    let _ = fs::remove_dir_all(&dir);
}

/// Con `--lang en` los errores, los avisos y sus notas salen en inglés; sin él, como siempre.
#[test]
fn e2e_diagnostics_in_english() {
    let dir = temp_dir("diagnostics_en");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rtplus")).args(args).current_dir(&dir).env_remove("RTPLUS_LANG").output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
    };
    let cases = [
        ("fn f() -> int { x }", "undefined identifier 'x'", "identificador no definido 'x'"),
        ("fn f() -> int { \"a\" }", "the body of function 'f' returns 'str', but 'int' was expected\n", "el cuerpo de la función 'f' devuelve 'str'"),
        ("fn f() -> int { null }", "note: there is no `null`: a value that may be missing is `Option<T>`", "nota: no hay `null`"),
        ("fn f( -> int { 1 }", "expected the parameter name (identifier)", "se esperaba el nombre del parámetro (identificador)"),
        ("fn f() -> str { \"a }", "string literal not closed", "literal de cadena sin cerrar"),
        ("import \"std/nada\"", "the standard library has no module 'std/nada'", "la biblioteca estándar no tiene el módulo"),
        ("enum E { A, B, C }\nfn f(e: E) -> int { match e { E::A => 1, } }", "missing 'E::B' and 'E::C'; add those cases or an arm '_ => ...'", "faltan 'E::B' y 'E::C'; añade esos casos"),
        ("export fn f(l: [int]) { push(l, 1) }", "'push' changes a list that was not created in this function\n", "'push' cambia una lista que no se creó en esta función"),
        ("export fn f() -> int { let l = [1]\n push(l, 2)\n len(l) }", "'push' changes list 'l', which is not declared with 'mut'", "que no está declarada con 'mut'"),
        ("export fn f() -> str { int_to_str(3) }", "'int_to_str' is not needed: a number is turned into text", "'int_to_str' sobra"),
    ];
    for (i, (code, en, es)) in cases.iter().enumerate() {
        let file = format!("m{i}.rt");
        fs::write(dir.join(&file), format!("module m\n{code}\n")).unwrap();
        let text = run(&["check", &file, "--lang", "en"]);
        assert!(text.contains(en), "{code}\n{text}");
        // La primera línea del programa puede llevar lo que sea; los mensajes, solo inglés.
        assert!(!text.contains(['á', 'é', 'í', 'ó', 'ú', 'ñ', '¿']) && !text.contains("nota:") && !text.contains("aviso:"), "{text}");
        let text = run(&["check", &file]);
        assert!(text.contains(es), "{code}\n{text}");
    }
    let text = run(&["build", "m9.rt", "--target", "nada", "--lang", "en"]);
    assert!(text.contains("unknown target 'nada': use 'wasm' or 'wasm-gc'"), "{text}");
    fs::write(dir.join("t.rt"), "module t\ntest \"a\" { let l = [1]\n let i = 3\n assert(l[i] == 1, \"no\") }\n").unwrap();
    let text = run(&["test", "t.rt", "--lang", "en"]);
    assert!(text.contains("FAIL a: list index out of bounds (t.rt:4:9)"), "{text}");
    assert!(text.contains("Summary: 0 passed, 1 failed"), "{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_at_root_import_resolves_from_entry_dir_and_stays_inside_project() {
    let base = temp_dir("at_root_import");
    let proj = base.join("app");
    fs::create_dir_all(proj.join("src/features/nested")).unwrap();
    fs::write(base.join("fuera.rt"), "module fuera\npub fn x() -> int { 99 }\n").unwrap();
    fs::write(
        proj.join("rt.toml"),
        "[package]\nname = \"at_root\"\n[build]\nentry = \"src/main.rt\"\nout_dir = \"dist\"\n[security]\ncsp = \"strict\"\n",
    )
    .unwrap();
    fs::write(proj.join("src/types.rt"), "module types\npub struct Item { id: int }\n").unwrap();
    fs::write(
        proj.join("src/features/nested/vista.rt"),
        "module vista\nimport \"@/types.rt\"\npub fn make() -> int { let i = Item { id: 42 } i.id }\n",
    )
    .unwrap();
    fs::write(
        proj.join("src/main.rt"),
        "module main\nimport \"@/features/nested/vista\"\nexport fn init() { let _x = make() }\n",
    )
    .unwrap();

    let out = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default()).unwrap();
    assert!(out.warnings.is_empty(), "{}", out.warnings);

    // `@/../..` no puede escapar de la carpeta de `rt.toml`.
    fs::write(
        proj.join("src/features/nested/vista.rt"),
        "module vista\nimport \"@/../../fuera.rt\"\npub fn make() -> int { x() }\n",
    )
    .unwrap();
    let err = rtplus::compile_file_with_options(&proj.join("src/main.rt"), &CompileOptions::default())
        .err()
        .expect("debe rechazar @/../../fuera.rt");
    assert!(err.contains("sale de la carpeta del proyecto"), "{err}");

    // Archivo suelto sin `rt.toml` debe rechazar `@/`.
    let standalone = base.join("suelto.rt");
    fs::write(&standalone, "module s\nimport \"@/types.rt\"\nexport fn f() -> int { 1 }\n").unwrap();
    let err_standalone = rtplus::compile_file_with_options(&standalone, &CompileOptions::default())
        .err()
        .expect("debe rechazar @/ sin rt.toml");
    assert!(err_standalone.contains("rt.toml"), "{err_standalone}");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn e2e_preview_serves_production_dist_without_reload() {
    let dir = temp_dir("preview_prod");
    let proj = rtplus::project::create_new_project(&dir, "mi_app", "app").unwrap();
    let server = DevServer::start_cmd(&proj, "preview", &["--build"]);
    let (status, page) = server.request("GET", "/");
    assert_eq!(status, 200);
    assert!(page.contains("\r\nContent-Security-Policy: default-src 'none'"), "{page}");
    assert!(page.contains("http-equiv=\"Content-Security-Policy\""), "{page}");
    assert!(!page.contains("__rt_reload.js"), "{page}");
    let (wasm_status, wasm_head) = server.request("GET", "/main.wasm");
    assert_eq!(wasm_status, 200);
    assert!(wasm_head.contains("Content-Type: application/wasm\r\n"), "{wasm_head}");
    let (spa_status, spa_page) = server.request("GET", "/productos/7");
    assert_eq!(spa_status, 200);
    assert!(spa_page.contains("<div id=\"app\"></div>"), "{spa_page}");
    let (reload_status, _) = server.request("GET", "/__rt_reload.js");
    assert_eq!(reload_status, 404);
    drop(server);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_html_fixture_runs_in_both_targets() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (ok, text) in rtplus_test_both(&root.join("tests/fixtures/html.rt")) {
        assert!(ok, "{}", text);
    }
}

#[test]
fn e2e_html_objective_prerenders_in_both_targets() {
    let dir = temp_dir("html_obj");
    let file = dir.join("main.rt");
    fs::write(
        &file,
        r##"module m
import "std/app"
import "std/html" as html
import "std/tag" as tag

fn view(_m: int, _s: fn(int)) -> VNode {
    tag.a()
        |> html.href(_, "https://example.com")
        |> html.children(_, [
            html.text("Example"),
            tag.span() |> html.text(_, "Span"),
            html.text("End"),
        ])
}
export fn init() { app_run("#app", 0, |m: int, _g: int| m, view) }
"##,
    )
    .unwrap();
    let expected = r#"<a href="https://example.com">Example<span>Span</span>End</a>"#;
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = rtplus::prerender::PrerenderOptions {
            wasm: WasmFlags { target: Some(target), ..WasmFlags::default() },
            ..Default::default()
        };
        let html = rtplus::prerender::prerender_file(&file, &opts).unwrap();
        assert_eq!(html, expected, "{target:?}: {html}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_html_all_generated_functions_compile() {
    let tag = rtplus::html::funciones::tag_source(None);
    let html = rtplus::html::funciones::html_source(None);
    for (name, src) in [("tag", tag), ("html", html)] {
        let src = format!("{src}\nexport fn f() -> int {{ 1 }}\n");
        for target in [Target::Wasm, Target::WasmGc] {
            rtplus::compile_source_with_options(
                &format!("std/{name}"),
                &src,
                &CompileOptions { target, ..CompileOptions::default() },
            )
            .unwrap_or_else(|e| panic!("{name} {target:?}: {e}"));
        }
    }
}

#[test]
fn e2e_html_import_without_alias_is_an_error() {
    expect_compile_error(
        "module m\nimport \"std/tag\"\nexport fn f() -> int { 1 }\n",
        "`std/tag` necesita un alias",
    );
    expect_compile_error(
        "module m\nimport \"std/html\"\nexport fn f() -> int { 1 }\n",
        "escribe `import \"std/html\" as html`",
    );
}

#[test]
fn e2e_html_suggests_close_names_from_the_table() {
    expect_compile_error(
        "module m\nimport \"std/html\" as html\nimport \"std/tag\" as tag\nfn view() -> VNode { tag.a() |> html.hrfe(_, \"x\") }\nexport fn f() -> int { 1 }\n",
        "¿querías decir `href`?",
    );
    expect_compile_error(
        "module m\nimport \"std/html\" as html\nimport \"std/tag\" as tag\nfn view() -> VNode { tag.dvi() }\nexport fn f() -> int { 1 }\n",
        "¿querías decir `div`?",
    );
}

#[test]
fn e2e_html_fused_and_plain_are_equal() {
    let dir = temp_dir("html_fused");
    let file = dir.join("main.rt");
    fs::write(
        &file,
        r##"module m
import "std/app"
import "std/html" as html
import "std/tag" as tag

fn view(abierto: bool, send: fn(int)) -> VNode {
    tag.main() |> html.children(_, [
        html.text("solo"),
        tag.p() |> html.text(_, "hoja"),
        tag.div() |> html.children(_, [tag.span() |> html.text(_, "caja")]),
        tag.img() |> html.src(_, "/a.png") |> html.alt(_, "foto"),
        tag.p() |> html.id(_, "t") |> html.title(_, "x") |> html.text(_, "attrs"),
        tag.input() |> html.type(_, "email") |> html.value(_, "a@b.c"),
        tag.ol() |> html.children(_, [tag.li() |> html.value(_, "3") |> html.text(_, "li")]),
        tag.p() |> html.hidden(_, abierto) |> html.text(_, "si"),
        tag.p() |> html.hidden(_, not abierto) |> html.text(_, "no"),
        tag.p() |> html.title(_, "uno") |> html.lang(_, "es") |> html.title(_, "dos") |> html.text(_, "rep"),
        tag.button() |> html.on_click(_, || send(1)) |> html.on_focus(_, || send(2)) |> html.on_blur(_, || send(3)) |> html.text(_, "ev"),
        tag.a() |> html.href(_, "/") |> html.text(_, "enlace"),
        tag.ul() |> html.children(_, [tag.li() |> html.key(_, "k") |> html.text(_, "clave")]),
        tag.custom("mi-caja") |> html.attr(_, "modo", "x") |> html.children(_, [html.text("c")]),
        tag.input() |> html.id(_, "c") |> html.required(_, true) |> html.value(_, "v") |> html.on_input(_, |_x| send(4)),
    ])
}
export fn init() { app_run("#app", true, |m: bool, _g: int| m, view) }
"##,
    )
    .unwrap();
    let expected = concat!(
        "<main>solo<p>hoja</p><div><span>caja</span></div>",
        "<img src=\"/a.png\" alt=\"foto\" />",
        "<p id=\"t\" title=\"x\">attrs</p>",
        "<input type=\"email\" value=\"a@b.c\" />",
        "<ol><li value=\"3\">li</li></ol>",
        "<p hidden=\"\">si</p><p>no</p>",
        "<p title=\"dos\" lang=\"es\">rep</p>",
        "<button>ev</button>",
        "<a href=\"/\">enlace</a>",
        "<ul><li>clave</li></ul>",
        "<mi-caja modo=\"x\">c</mi-caja>",
        "<input id=\"c\" required=\"\" value=\"v\" />",
        "</main>"
    );
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = rtplus::prerender::PrerenderOptions {
            wasm: WasmFlags { target: Some(target), ..WasmFlags::default() },
            ..Default::default()
        };
        let html = rtplus::prerender::prerender_file(&file, &opts).unwrap();
        assert_eq!(html, expected, "{target:?}: {html}");
    }
    // Los valores se calculan en el orden escrito, también los que se sustituyen. `raw` impide fundir.
    let chains = [
        ("tag.p()", "html.title(_, g) |> html.class(_, pon(\"b\"))", "class=\"b\" title=\"a\"></p>b"),
        ("tag.p()", "html.title(_, pon(\"c\")) |> html.title(_, \"x\") |> html.text(_, g)", "title=\"x\">c</p>c"),
        ("tag.p()", "html.text(_, pon(\"d\")) |> html.children(_, [html.text(g)])", "<p>d</p>d"),
        ("tag.p()", "html.hidden(_, pon(\"e\") == \"e\") |> html.hidden(_, false) |> html.text(_, g)", "<p>e</p>e"),
    ];
    for (start, rest, want) in chains {
        for start in [start.to_string(), format!("raw({start})")] {
            // `text` y `children` juntos son un error de HTML: aquí solo importa el orden.
            if rest.contains("html.text(_, pon") && !start.starts_with("raw") {
                continue;
            }
            let src = format!(
                "module m\nimport \"std/app\"\nimport \"std/html\" as html\nimport \"std/tag\" as tag\nmut g: str = \"a\"\nfn raw(n: VNode) -> VNode {{ n }}\nfn pon(x: str) -> str {{\n    g = x\n    x\n}}\nfn view(_m: int, _s: fn(int)) -> VNode {{\n    let p = {start} |> {rest}\n    tag.div() |> html.children(_, [p, html.text(g)])\n}}\nexport fn init() {{ app_run(\"#app\", 0, |m: int, _g: int| m, view) }}\n"
            );
            fs::write(&file, src).unwrap();
            for target in [Target::Wasm, Target::WasmGc] {
                let opts = rtplus::prerender::PrerenderOptions {
                    wasm: WasmFlags { target: Some(target), ..WasmFlags::default() },
                    ..Default::default()
                };
                let html = rtplus::prerender::prerender_file(&file, &opts).unwrap();
                assert!(html.contains(want), "{target:?} {start} {rest}: {html}");
            }
        }
    }
    let bien = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bien.rt");
    // Lo que pesaban, para publicar, sin fundir las cadenas.
    let gc = rtplus::compile_file_with_options(&bien, &CompileOptions { target: Target::WasmGc, release: true, ..CompileOptions::default() }).unwrap();
    let wasm = rtplus::compile_file_with_options(&bien, &CompileOptions { target: Target::Wasm, release: true, ..CompileOptions::default() }).unwrap();
    assert!(gc.wasm_bytes.len() <= 22305, "wasm-gc {}", gc.wasm_bytes.len());
    assert!(wasm.wasm_bytes.len() <= 18529, "wasm {}", wasm.wasm_bytes.len());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn e2e_html_unused_import_keeps_the_same_wasm() {
    let src = "module m\nimport \"std/ui\"\nexport fn f() -> int { 1 }\n";
    let with = "module m\nimport \"std/html\" as html\nimport \"std/tag\" as tag\nexport fn f() -> int { 1 }\n";
    for target in [Target::Wasm, Target::WasmGc] {
        let opts = CompileOptions { target, release: true, ..CompileOptions::default() };
        let a = rtplus::compile_source_with_options("m.rt", src, &opts).unwrap();
        let b = rtplus::compile_source_with_options("m.rt", with, &opts).unwrap();
        assert_eq!(a.wasm_bytes, b.wasm_bytes, "{target:?}");
    }
    let math = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/math/math.rt");
    for target in [Target::Wasm, Target::WasmGc] {
        rtplus::compile_file_with_options(&math, &CompileOptions { target, ..CompileOptions::default() })
            .unwrap_or_else(|e| panic!("math {target:?}: {e}"));
    }
}

#[test]
fn e2e_html_rendered_page_is_checked() {
    let dir = temp_dir("html_rendered");
    let mal = dir.join("mal.rt");
    let bien = dir.join("bien.rt");
    fs::write(
        &mal,
        r##"module m
import "std/app"
import "std/ui"

fn view(_m: int, _s: fn(int)) -> VNode {
    ui_el("main", "", [
        ui_el("p", "", [ui_el("div", "", [])]),
    ])
}
export fn init() { app_run("#app", 0, |m: int, _g: int| m, view) }
test "dibuja" { init() }
"##,
    )
    .unwrap();
    fs::write(
        &bien,
        r##"module m
import "std/app"
import "std/ui"

fn view(_m: int, _s: fn(int)) -> VNode {
    ui_el("main", "", [
        ui_el("p", "", [ui_el("span", "", [])]),
    ])
}
export fn init() { app_run("#app", 0, |m: int, _g: int| m, view) }
test "dibuja" { init() }
"##,
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_rtplus");
    let pre = Command::new(bin).args(["prerender"]).arg(&mal).output().unwrap();
    let pre_err = String::from_utf8_lossy(&pre.stderr);
    assert!(pre.status.success(), "{pre_err}");
    assert!(pre_err.contains("no puede ir dentro de `p`"), "{pre_err}");
    assert!(pre_err.contains("main > p > div"), "{pre_err}");
    let tes = Command::new(bin).args(["test"]).arg(&mal).output().unwrap();
    let tes_err = String::from_utf8_lossy(&tes.stderr);
    let tes_out = String::from_utf8_lossy(&tes.stdout);
    assert!(tes.status.success(), "{tes_out}\n{tes_err}");
    assert!(tes_err.contains("main > p > div"), "{tes_err}");
    let strict = Command::new(bin).args(["prerender", "--strict"]).arg(&mal).output().unwrap();
    assert!(!strict.status.success(), "{}", String::from_utf8_lossy(&strict.stderr));
    let strict_t = Command::new(bin).args(["test", "--strict"]).arg(&mal).output().unwrap();
    assert!(!strict_t.status.success(), "{}", String::from_utf8_lossy(&strict_t.stdout));
    let ok = Command::new(bin).args(["prerender"]).arg(&bien).output().unwrap();
    let ok_err = String::from_utf8_lossy(&ok.stderr);
    assert!(ok.status.success(), "{ok_err}");
    assert!(!ok_err.contains("aviso:") && !ok_err.contains("warning:"), "{ok_err}");
    let ok_t = Command::new(bin).args(["test"]).arg(&bien).output().unwrap();
    let ok_t_err = String::from_utf8_lossy(&ok_t.stderr);
    assert!(ok_t.status.success(), "{}\n{ok_t_err}", String::from_utf8_lossy(&ok_t.stdout));
    assert!(!ok_t_err.contains("aviso:") && !ok_t_err.contains("warning:"), "{ok_t_err}");
    let _ = fs::remove_dir_all(&dir);
}
