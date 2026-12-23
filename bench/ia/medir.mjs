// Mide cuánto le cuesta a una IA escribir RT+. Sin dependencias; necesita Node.js 22.
//
//   node bench/ia/medir.mjs                      comprueba las soluciones, los errores y el tamaño de la guía
//   node bench/ia/medir.mjs --url http://localhost:8080/v1 --modelo nombre --guia guia.md
//
// Con --url pide cada encargo a un servidor compatible con la API de OpenAI, como llama.cpp.
import { execFile } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../..");
const { values: opt } = parseArgs({
  options: {
    url: { type: "string" },
    modelo: { type: "string", default: "local" },
    // Se puede repetir: los archivos se unen en ese orden.
    guia: { type: "string", multiple: true, default: [] },
    rondas: { type: "string", default: "4" },
    solo: { type: "string" },
    salida: { type: "string" },
    rtplus: { type: "string", default: path.join(root, "target/debug/rtplus") },
  },
});
// La clave, si hace falta, va en una variable de entorno para que no quede en el historial.
const key = process.env.RTPLUS_BENCH_KEY;
const rounds = Number(opt.rondas);
const tasksDir = path.join(here, "encargos");
const tasks = fs.readdirSync(tasksDir).sort().filter((n) => !opt.solo || n.includes(opt.solo));

if (!fs.existsSync(opt.rtplus)) {
  console.error(`No existe ${opt.rtplus}. Compila antes con 'cargo build' o usa --rtplus.`);
  process.exit(2);
}

const run = (args) =>
  new Promise((done) => {
    execFile(opt.rtplus, args, { timeout: 60_000 }, (error, out, err) => done({ ok: !error, text: (err + out).trim() }));
  });

/** Compila y prueba `code`. Devuelve en qué paso falla y lo que vería quien lo escribe. */
async function tryCode(task, code) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "rtplus-ia-"));
  try {
    fs.writeFileSync(path.join(dir, "app.rt"), code);
    fs.copyFileSync(path.join(tasksDir, task, "prueba.rt"), path.join(dir, "prueba.rt"));
    const clean = (r) => ({ ...r, text: r.text.replaceAll(fs.realpathSync(dir) + path.sep, "").replaceAll(dir + path.sep, "") });
    const check = clean(await run(["check", path.join(dir, "app.rt")]));
    if (!check.ok) return { step: "compilar", text: check.text };
    const test = clean(await run(["test", path.join(dir, "prueba.rt")]));
    return { step: test.ok ? "bien" : "probar", text: test.text };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

async function checkSolutions() {
  const results = await Promise.all(
    tasks.map(async (t) => [t, await tryCode(t, fs.readFileSync(path.join(tasksDir, t, "solucion.rt"), "utf8"))]),
  );
  const bad = results.filter(([, r]) => r.step !== "bien" || r.text.includes(" aviso: "));
  for (const [t, r] of bad) console.log(`${t}: ${r.step}\n${r.text}\n`);
  console.log(`Soluciones que funcionan: ${results.length - bad.length} de ${results.length}`);
  return bad.length === 0;
}

/** Cuántos fallos típicos dicen cómo arreglarse: con una nota, o en el propio mensaje. */
async function checkErrors() {
  const cases = JSON.parse(fs.readFileSync(path.join(here, "fallos.json"), "utf8"));
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "rtplus-ia-"));
  const results = await Promise.all(
    cases.map(async (c, i) => {
      const file = path.join(dir, `f${i}.rt`);
      fs.writeFileSync(file, `module fallo\n\n${c.codigo}\n`);
      const { ok, text } = await run(["check", file]);
      return { ...c, compiles: ok, helps: /^nota: |; añade /m.test(text) };
    }),
  );
  fs.rmSync(dir, { recursive: true, force: true });
  const silent = results.filter((r) => !r.helps);
  console.log(`Errores que dicen cómo arreglarlos: ${results.length - silent.length} de ${results.length}`);
  if (silent.length > 0) console.log(`  Sin ayuda: ${silent.map((r) => r.nombre).join(", ")}`);
  return results.every((r) => !r.compiles);
}

function showSizes() {
  const chars = (f) => fs.readFileSync(f, "utf8").length;
  const manual = path.join(root, "docs/manual");
  const all = fs.readdirSync(manual).reduce((n, f) => n + chars(path.join(manual, f)), 0);
  console.log(`Manual completo: ${all} caracteres`);
  for (const g of opt.guia) console.log(`Guía ${g}: ${chars(g)} caracteres`);
}

async function ask(messages) {
  const response = await fetch(`${opt.url.replace(/\/$/, "")}/chat/completions`, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(key ? { Authorization: `Bearer ${key}` } : {}) },
    body: JSON.stringify({ model: opt.modelo, messages, temperature: 0 }),
    signal: AbortSignal.timeout(600_000),
  });
  if (!response.ok) throw new Error(`el servidor respondió ${response.status}: ${(await response.text()).slice(0, 300)}`);
  const data = await response.json();
  return { text: data.choices[0].message.content ?? "", read: data.usage?.prompt_tokens ?? 0, written: data.usage?.completion_tokens ?? 0 };
}

/** El último bloque de código de la respuesta, o toda si no hay ninguno. */
function codeIn(text) {
  const blocks = [...text.replace(/<think>[\s\S]*?<\/think>/g, "").matchAll(/```[^\n]*\n([\s\S]*?)```/g)];
  return blocks.length > 0 ? blocks.at(-1)[1] : text;
}

const RULES = `Escribe el archivo app.rt completo, que empieza por \`module app\`.
Si hay interfaz, se dibuja dentro de #app y arranca con \`export fn init()\`.
Responde solo con el archivo, en un bloque de código.`;

async function measureModel() {
  if (opt.guia.length === 0) {
    console.error("Falta --guia: el texto sobre RT+ que leerá la IA.");
    process.exit(2);
  }
  const guide = opt.guia.map((f) => fs.readFileSync(f, "utf8")).join("\n\n");
  const results = [];
  // De uno en uno: un servidor local suele atender una sola petición.
  for (const task of tasks) {
    const order = fs.readFileSync(path.join(tasksDir, task, "encargo.md"), "utf8");
    const messages = [
      { role: "system", content: guide },
      { role: "user", content: `${order}\n${RULES}` },
    ];
    const result = { task, first: "", solvedIn: 0, read: 0, written: 0 };
    for (let round = 1; round <= rounds; round++) {
      const answer = await ask(messages);
      result.read += answer.read;
      result.written += answer.written;
      const { step, text } = await tryCode(task, codeIn(answer.text));
      result.first ||= step;
      if (step === "bien") {
        result.solvedIn = round;
        break;
      }
      messages.push({ role: "assistant", content: answer.text }, { role: "user", content: `Al ${step}:\n\n${text}\n\nCorrígelo y da el archivo completo.` });
    }
    console.log(`${task}: ${result.solvedIn ? `resuelto en la ronda ${result.solvedIn}` : "sin resolver"}`);
    results.push(result);
  }
  const count = (f) => results.filter(f).length;
  const sum = (k) => results.reduce((n, r) => n + r[k], 0);
  console.log(`
Modelo: ${opt.modelo}. Guía: ${guide.length} caracteres
Compilan a la primera: ${count((r) => r.first !== "compilar")} de ${results.length}
Pasan a la primera: ${count((r) => r.solvedIn === 1)} de ${results.length}
Resueltos en ${rounds} rondas: ${count((r) => r.solvedIn > 0)} de ${results.length}
Tokens leídos y escritos: ${sum("read")} y ${sum("written")}`);
  if (opt.salida) {
    fs.writeFileSync(opt.salida, JSON.stringify({ modelo: opt.modelo, guia: guide.length, rondas: rounds, encargos: results }, null, 2) + "\n");
  }
}

if (opt.url) {
  await measureModel();
} else {
  const fine = [await checkSolutions(), await checkErrors()].every(Boolean);
  showSizes();
  process.exit(fine ? 0 : 1);
}
