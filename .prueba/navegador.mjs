// node navegador.mjs <firefox|safari|edge|chrome> <rtplus>
import { spawn } from "node:child_process";
import { mkdtempSync, writeFileSync, mkdirSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const [name, bin, only] = process.argv.slice(2);
const env = process.env, kids = [];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const run = (cmd, args, opts = {}) => {
  const p = spawn(cmd, args, { stdio: ["ignore", "pipe", "pipe"], ...opts });
  p.log = ""; for (const s of [p.stdout, p.stderr]) s.on("data", (d) => (p.log += d));
  p.on("error", (e) => (p.log += e)); kids.push(p); return p;
};
const until = async (what, f, ms = 8000) => {
  const end = Date.now() + ms; let last;
  while (Date.now() < end) { try { if (await f()) return; } catch (e) { last = e; } await sleep(80); }
  throw Error(`no ocurre: ${what}${last ? ` (${last.message})` : ""}`);
};
const D = Number(env.PUERTO ?? 4460), base = `http://127.0.0.1:${D}`;
const exe = (dir, n) => (dir ? join(dir, process.platform === "win32" ? n + ".exe" : n) : n);
const drivers = {
  firefox: [exe(env.GECKOWEBDRIVER, "geckodriver"), ["--port", `${D}`], { browserName: "firefox", "moz:firefoxOptions": { args: ["-headless"] } }],
  safari: ["safaridriver", ["-p", `${D}`], { browserName: "safari" }],
  edge: [exe(env.EDGEWEBDRIVER, "msedgedriver"), [`--port=${D}`], { browserName: "MicrosoftEdge", "ms:edgeOptions": { args: ["--headless=new"] } }],
  chrome: [exe(env.CHROMEWEBDRIVER, "chromedriver"), [`--port=${D}`], { browserName: "chrome", "goog:chromeOptions": { args: ["--headless=new"], prefs: { "profile.password_manager_leak_detection": false } } }],
};
const [cmd, args, caps] = drivers[name];
const driver = run(cmd, args);
let S = "";
const wd = async (method, path, body) => {
  const r = await fetch(base + S + path, { method, headers: { "Content-Type": "application/json; charset=utf-8" }, body: method === "POST" ? JSON.stringify(body ?? {}) : undefined, signal: AbortSignal.timeout(60000) });
  const v = (await r.json()).value;
  if (v?.error) throw Error(`${v.error}: ${v.message}`);
  return v;
};
const js = (script, ...a) => wd("POST", "/execute/sync", { script, args: a });
const id = (e) => Object.values(e)[0];
const el = async (sel) => id(await wd("POST", "/element", sel.startsWith("//") ? { using: "xpath", value: sel } : { using: "css selector", value: sel }));
const click = async (t) => { const s = /^[#.\/]/.test(t) ? t : `//*[self::button or self::a][normalize-space()="${t}"]`; await until("poder pulsar " + t, () => el(s)); await wd("POST", `/element/${await el(s)}/click`); };
const type = async (s, text) => { await until("campo " + s, () => el(s)); await wd("POST", `/element/${await el(s)}/value`, { text }); };
const text = (s) => js("return document.querySelector(arguments[0])?.innerText ?? ''", s);
const count = (s) => js("return document.querySelectorAll(arguments[0]).length", s);
const has = (s, t) => until(`«${t}» en ${s}`, async () => (await text(s)).replace(/\u00a0/g, " ").includes(t));
const n = (s, k) => until(`${k} × ${s}`, async () => (await count(s)) === k);
const path = (p) => until("dirección " + p, async () => (await js("return location.pathname + location.hash")) === p);
const reload = () => wd("POST", "/refresh");

const tmp = realpathSync(mkdtempSync(join(tmpdir(), "rt navegador ")));
writeFileSync(join(tmp, "pieza.rt"), `module pieza
import "std/app"
import "std/ui"
import "std/task"
struct M { cola: int, tarea: str }
enum Msg { Tarea, Lista(str), Cola }
fn baja(n: int, acc: int) -> int { if n == 0 { acc } else { baja(n - 1, acc + 1) } }
fn trabajo(s: str) -> str { "\${s} \${baja(2000000, 0)}" }
fn update(m: M, msg: Msg) -> M {
    match msg {
        Msg::Tarea => m,
        Msg::Lista(s) => M { ..m, tarea: s },
        Msg::Cola => M { ..m, cola: baja(3000000, 0) },
    }
}
fn effect(_m: M, msg: Msg, send: fn(Msg)) {
    match msg { Msg::Tarea => TASKCALL, _ => {} }
}
fn view(m: M, send: fn(Msg)) -> VNode {
    ui_el("main", "", [ui_btn("", "Cola", || send(Msg::Cola)), ui_btn("", "Tarea", || send(Msg::Tarea)),
        ui_leaf("p", "cola", "\${m.cola}"), ui_leaf("p", "tarea", m.tarea)])
}
export fn init() { app_run_fx("#app", M { cola: 0, tarea: "" }, update, view, effect) }
`.replace("TASKCALL", env.TASKCALL ?? `task_run("t", trabajo, "hecho", |r| match r { Ok(s) => send(Msg::Lista(s)), Err(_) => send(Msg::Lista("error")) })`));
writeFileSync(join(tmp, "index.html"), `<!doctype html><meta charset="utf-8"><title>p</title><div id="app"></div><script type="module" src="/dist/pieza.start.js"></script>`);
writeFileSync(join(tmp, "rt.toml"), `[package]\nname = "pieza"\nversion = "0.1.0"\n\n[build]\nentry = "pieza.rt"\nout_dir = "dist"\n\n[security]\ncsp = "strict"\n`);

const apps = [
  ["counter", async () => { for (let i = 0; i < 3; i++) await click("Incrementar"); await has("#app", "3"); await click("Reiniciar"); await until("cero", async () => (await text(".value")) === "0"); }],
  ["tasks", async () => { await has(".status", "Todas: 2"); await click("Agregar tarea"); await n("li", 3); await click("Completadas"); await has(".status", "Completadas: 1"); }],
  ["notes", async () => { await type("input.draft", "leche ñ 🥛"); await click("Añadir"); await has("ul.list", "leche ñ 🥛"); await until("vacía el campo", async () => (await js("return document.querySelector('input.draft').value")) === ""); await reload(); await has("ul.list", "leche ñ 🥛"); }],
  ["shop", async () => { await type("input", "Monitor"); await n(".card", 1); await click("Añadir"); await type("input", "\uE00C"); await n(".card", 3); await click("Carrito (1)"); await has(".promo", "Promo activa: rt"); await path("/carrito"); await wd("POST", "/back"); await n(".card", 3); }],
  ["studio", async () => { await type("input", "Mi nota"); await click("Agregar nota"); await has(".note-list", "Mi nota"); await click("Gráfica"); await has(".heading", "#/chart"); await sleep(500); writeFileSync(`studio-${name}.png`, Buffer.from(await wd("GET", "/screenshot"), "base64")); await until("dibuja", () => js("const c=document.querySelector('canvas');return c.getContext('2d').getImageData(0,0,c.width,c.height).data.some(x=>x>0)")); }],
  ["grafico", async () => { await until("dibuja", () => js("return document.querySelector('#grafico-lienzo').childElementCount > 0")); await click("Ocultar"); await n("#grafico-lienzo", 0); await click("Mostrar"); await n("#grafico-lienzo", 1); await until("redibuja", () => js("return document.querySelector('#grafico-lienzo').childElementCount > 0")); }],
  ["gastos", async () => {
    await click("Nuevo gasto"); await path("/nuevo"); await click("Guardar"); await has("#gasto-concepto-error", "Escribe el concepto");
    await until("foco", async () => (await js("return document.activeElement.id")) === "gasto-concepto");
    await type("#gasto-concepto", "Pan"); await js("window.ev=[];const s=document.querySelector('select');for(const t of ['focus','blur','mousedown','mouseup','click','input','change'])document.addEventListener(t,e=>ev.push(t+':'+(e.target.id||e.target.tagName)+'='+s.value+(s.isConnected?'':' (quitado)')),true)");
    await click("//option[@value='comida']"); console.log("     eventos:", (await js("return window.ev")).join(" ")); await type("#gasto-importe", "1,250.50"); await click("Guardar");
    await has(".gastos-total", "1,250.50"); await reload(); await has(".gastos-total", "1,250.50");
    await click("Borrar"); await until("diálogo modal", () => js("return document.querySelector('dialog')?.matches(':modal')")); await click("Sí, borrar"); await has(".gastos-total", "$0.00"); await n("dialog[open]", 0);
  }],
  ["envios", async () => {
    await type("#acceso-correo, input[type=email]", "eva@ejemplo.com"); await type("input[type=password]", "demo"); await click("//form//button[@type='submit']");
    await n("tbody tr", 10); await type("input[type=search], main input[type=text], main input:not([type])", "Puebla"); await until("filtra", () => js("return [...document.querySelectorAll('tbody tr')].every(r => r.innerText.includes('Puebla')) && document.querySelectorAll('tbody tr').length > 0"));
    await click("//nav//a[contains(@href,'/facturas')]"); await until("facturas", async () => (await text("tbody")).includes("F-20")); await reload(); await until("sesión tras recargar", async () => (await text("tbody")).includes("F-20"));
    await wd("POST", "/back"); await until("vuelve", async () => (await text("tbody")).includes("ENV-"));
  }],
  ["lienzo", async () => {
    // Referencia sin RT+: ¿deja este navegador leer un lienzo desde la automatización?
    await js("document.body.innerHTML='<canvas id=q width=20 height=20></canvas>';const c=document.querySelector('#q').getContext('2d');c.fillStyle='red';c.fillRect(0,0,20,20)"); await sleep(500); writeFileSync(`studio-referencia-${name}.png`, Buffer.from(await wd("GET", "/screenshot"), "base64"));
    await until("leer", () => js("return document.querySelector('#q').getContext('2d').getImageData(0,0,20,20).data[0]===255"), 2000);
  }],
  ["pieza", async () => { await click("Cola"); await has(".cola", "3000000"); await click("Tarea"); await has(".tarea", "hecho 2000000"); }],
];
let bad = 0;
try {
  await until("arrancar el navegador", async () => (await fetch(base + "/status")).ok, 30000);
  const s = await wd("POST", "/session", { capabilities: { alwaysMatch: caps } });
  S = "/session/" + s.sessionId; console.log(`${s.capabilities.browserName} ${s.capabilities.browserVersion} en ${process.platform}`);
  run("node", ["examples/envios/server.mjs"]);
  let port = 8110;
  for (const [app, steps] of apps) {
    port++;
    if (only && app !== only) continue;
    const file = app === "pieza" ? join(tmp, "pieza.rt") : `examples/${app === "lienzo" ? "studio" : app}/${app === "lienzo" ? "studio" : app}.rt`;
    const dev = run(bin, ["dev", file, "--port", `${port}`]);
    try {
      await until("arrancar rtplus dev", async () => (await fetch(`http://127.0.0.1:${port}/`)).ok, 30000);
      await wd("POST", "/url", { url: `http://127.0.0.1:${port}/` });
      await steps(); console.log(`bien  ${app}`);
    } catch (e) {
      bad++; console.log(`FALLA ${app}: ${e.message}\n--- página: ${(await text("body").catch(() => "")).slice(0, 500)}\n--- dev: ${dev.log.slice(-800)}`);
    }
    dev.kill();
  }
  await wd("DELETE", "");
} catch (e) { bad++; console.log("FALLA", e.message, driver.log.slice(-1500)); }
for (const k of kids) k.kill(process.platform === "win32" ? undefined : "SIGTERM");
process.exit(bad ? 1 : 0);
