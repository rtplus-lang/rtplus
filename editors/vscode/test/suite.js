const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vscode = require('vscode');

const dir = process.env.RT_TEST_DIR;
const lines = [];

async function until(what, check, limit = 5000) {
  const end = Date.now() + limit;
  for (;;) {
    const value = await check();
    if (value) return value;
    if (Date.now() > end) throw new Error(`no ocurrió: ${what}`);
    await new Promise((r) => setTimeout(r, 100));
  }
}

async function step(name, body) {
  try {
    await body();
    lines.push(`ok     ${name}`);
  } catch (error) {
    lines.push(`FALLA  ${name}: ${error.message}`);
  }
}

function write(name, text) {
  const file = path.join(dir, name);
  fs.writeFileSync(file, text);
  return vscode.Uri.file(file);
}

async function open(uri) {
  const doc = await vscode.workspace.openTextDocument(uri);
  await vscode.window.showTextDocument(doc);
  return doc;
}

function at(doc, text, offset = 0) {
  const i = doc.getText().indexOf(text);
  assert(i >= 0, `falta «${text}» en la prueba`);
  return doc.positionAt(i + offset);
}

function replace(doc, text) {
  const edit = new vscode.WorkspaceEdit();
  edit.replace(doc.uri, new vscode.Range(0, 0, doc.lineCount, 0), text);
  return vscode.workspace.applyEdit(edit);
}

const errors = (doc) => vscode.languages.getDiagnostics(doc.uri);
const labels = async (doc, pos, char) =>
  (await vscode.commands.executeCommand('vscode.executeCompletionItemProvider', doc.uri, pos, char)).items.map(
    (i) => (typeof i.label === 'string' ? i.label : i.label.label),
  );
const definition = (doc, pos) => vscode.commands.executeCommand('vscode.executeDefinitionProvider', doc.uri, pos);

const LIB = 'module lib\n\npub fn doble(x: int) -> int {\n    x * 2\n}\n';
const MAIN = [
  'module main',
  '',
  'import "./lib.rt" as lib',
  'import "std/text" as text',
  '',
  'struct Punto { x: int, y: int }',
  '',
  'fn suma(a: int, b: int) -> int {',
  '    a + b',
  '}',
  '',
  'export fn inicio() -> int {',
  '    let p: Punto = Punto { x: 1, y: 2 }',
  '    let año = "ñandú"',
  '    let n = str_len(año)',
  '    suma(p.x, lib.doble(n))',
  '}',
  '',
].join('\n');

const BREVE = [
  'module main',
  '',
  'import "std/list"',
  'pub import rt.page_print()',
  '',
  'export fn inicio(n: int) -> int {',
  '    page_print()',
  '    let mut total = 0',
  '    for i in 0..n {',
  '        total = total + i',
  '    }',
  '    total + len(list_map([1, 2], |x| x + n))',
  '}',
  '',
].join('\n');

exports.run = async function () {
  const lib = write('lib.rt', LIB);
  const doc = await open(write('main.rt', MAIN));

  await step('lenguaje reconocido', () => assert.strictEqual(doc.languageId, 'rtplus'));
  await step('el servidor responde al pasar el ratón', () =>
    until('hover', async () => {
      const h = await vscode.commands.executeCommand('vscode.executeHoverProvider', doc.uri, at(doc, 'suma(p', 1));
      return h.some((x) => x.contents.some((c) => c.value.includes('fn suma(a: int, b: int) -> int')));
    }));
  await step('archivo correcto, sin errores', () => assert.deepStrictEqual(errors(doc).map((d) => d.message), []));
  await step('error subrayado al escribir, sin guardar', async () => {
    await replace(doc, MAIN.replace('suma(p.x', 'sumo(p.x'));
    const [d] = await until('error', () => errors(doc).length && errors(doc));
    lines.push(`         ${d.range.start.line + 1}:${d.range.start.character + 1} ${d.message}`);
    assert.strictEqual(d.range.start.line, 15);
    await replace(doc, MAIN);
    await until('error retirado', () => errors(doc).length === 0);
  });
  await step('sintaxis breve: `for i in a..b`, `|x| ...` y `pub import`', async () => {
    await replace(doc, BREVE);
    const hover = async (text, offset, want) => {
      const h = await vscode.commands.executeCommand('vscode.executeHoverProvider', doc.uri, at(doc, text, offset));
      const shown = h.flatMap((x) => x.contents.map((c) => c.value)).join('\n');
      assert(shown.includes(want), `sale: ${shown}`);
    };
    await hover('+ i', 2, 'for i: int');
    await hover('x + n', 0, 'param x');
    // `errors` puede venir aún del texto anterior: se espera a un aviso de este.
    await replace(doc, BREVE.replace('total + i', 'total + j'));
    await until('error', () => errors(doc).length === 1);
    await replace(doc, BREVE);
    await until('sin errores', () => errors(doc).length === 0);
  });
  for (const [name, before, after, title] of [
    ['arreglo rápido: errata', MAIN.replace('suma(p.x', 'sumo(p.x'), MAIN, 'Cambiar por `suma`'],
    [
      'arreglo rápido: falta un import',
      MAIN.replace('str_len(año)', 'len(list_add([1], 2))'),
      MAIN.replace('str_len(año)', 'len(list_add([1], 2))').replace('as text\n', 'as text\nimport "std/list"\n'),
      'Añadir `import "std/list"`',
    ],
    [
      'arreglo rápido: falta mut',
      MAIN.replace('let n = str_len(año)', 'let xs = [1]\n    push(xs, 2)\n    let n = len(xs)'),
      MAIN.replace('let n = str_len(año)', 'let mut xs = [1]\n    push(xs, 2)\n    let n = len(xs)'),
      'Añadir `mut`',
    ],
    [
      'arreglo rápido: nombre anterior',
      MAIN.replace('str_len(año)', 'str_len(int_to_str(1))'),
      MAIN.replace('str_len(año)', 'str_len("${1}")'),
      'Cambiar por `"${n}"`',
    ],
  ]) {
    await step(name, async () => {
      await replace(doc, before);
      const [d] = await until('diagnóstico', () => errors(doc).length && errors(doc));
      const actions = await vscode.commands.executeCommand('vscode.executeCodeActionProvider', doc.uri, d.range);
      const action = actions.find((a) => a.title === title);
      assert(action, `salen: ${actions.map((a) => a.title).join(', ')}`);
      await vscode.workspace.applyEdit(action.edit);
      assert.strictEqual(doc.getText(), after);
      await until('sin diagnósticos', () => errors(doc).length === 0);
    });
  }
  await replace(doc, MAIN);
  await until('main.rt limpio', () => errors(doc).length === 0);
  await step('definición en el mismo archivo', async () => {
    const [d] = await definition(doc, at(doc, 'suma(p', 1));
    assert.strictEqual((d.range || d.targetRange).start.line, 7);
  });
  await step('definición en otro archivo', async () => {
    const [d] = await definition(doc, at(doc, 'doble(n', 1));
    assert.strictEqual(path.basename((d.uri || d.targetUri).fsPath), 'lib.rt');
    assert.strictEqual((d.range || d.targetRange).start.line, 2);
  });
  await step('autocompletado general', async () => {
    const l = await labels(doc, at(doc, 'suma(p', 0));
    for (const name of ['suma', 'Punto', 'struct', 'año']) assert(l.includes(name), `falta ${name}`);
  });
  for (const [name, typed, want] of [
    ['autocompletado tras «lib.» a medio escribir', 'lib.', 'doble'],
    ['autocompletado tras «p.» a medio escribir', 'p.', 'y'],
  ]) {
    await step(name, async () => {
      await replace(doc, MAIN.replace('    suma(p.x, lib.doble(n))', `    ${typed}\n    0`));
      const l = await labels(doc, at(doc, `    ${typed}\n`, 4 + typed.length), '.');
      assert(l.includes(want) && !l.includes('while'), `salen: ${l.slice(0, 8)}`);
    });
  }
  await replace(doc, MAIN);
  await step('definición de std/*: no abre un archivo inexistente', async () => {
    await replace(doc, MAIN.replace('suma(p.x', 'text.contains("a", "a")\n    suma(p.x'));
    const d = await definition(doc, at(doc, 'contains', 2));
    assert.deepStrictEqual(d, []);
    await replace(doc, MAIN);
  });
  // Recién abierto, VS Code tarda en cargar sus acciones de guardado. Se espera a que
  // funcione una suya, sin relación con rt+, para no culpar a la extensión.
  await step('VS Code listo para actuar al guardar', async () => {
    const files = vscode.workspace.getConfiguration('files');
    await files.update('trimTrailingWhitespace', true, vscode.ConfigurationTarget.Global);
    const plain = await open(write('control.txt', 'a\n'));
    let n = 0;
    await until('espacios finales quitados', async () => {
      n += 1;
      await replace(plain, `a${n}   \n`);
      await plain.save();
      return fs.readFileSync(plain.uri.fsPath, 'utf8') === `a${n}\n`;
    }, 30000);
    await vscode.window.showTextDocument(doc);
  });
  await step('formato al guardar', async () => {
    await replace(doc, MAIN.replace('    a + b', ' a   +  b'));
    await doc.save();
    assert.strictEqual(fs.readFileSync(doc.uri.fsPath, 'utf8'), MAIN);
  });
  await step('guardar un import revisa los demás abiertos', async () => {
    const other = await open(lib);
    await replace(other, LIB.replace('doble', 'triple'));
    await other.save();
    await until('error en main.rt', () => errors(doc).length > 0);
    await replace(other, LIB);
    await other.save();
    await until('main.rt limpio', () => errors(doc).length === 0);
  });
  await step('reiniciar el servidor', async () => {
    await vscode.commands.executeCommand('rtplus.restartServer');
    await vscode.window.showTextDocument(doc);
    const [d] = await definition(doc, at(doc, 'suma(p', 1));
    assert(d);
  });
  await step('ruta equivocada: avisa y se recupera', async () => {
    const config = vscode.workspace.getConfiguration('rtplus');
    await config.update('path', '/no/existe', vscode.ConfigurationTarget.Global);
    // Una petición en curso cuando el servidor se para acaba en «Canceled»: se repite.
    const found = () => definition(doc, at(doc, 'suma(p', 1)).then((d) => d.length, () => -1);
    await until('servidor parado', async () => (await found()) === 0);
    await config.update('path', undefined, vscode.ConfigurationTarget.Global);
    await until('servidor en marcha', async () => (await found()) === 1);
  });

  fs.writeFileSync(path.join(dir, 'resultado.txt'), lines.join('\n'));
};
