// Lee con la gramática todos los .rt del repositorio y los módulos `std/*` que están escritos
// dentro de src/loader.rs. Falla si alguno da un error de sintaxis.
// También comprueba que las consultas de Zed usan nodos que existen.
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const grammar = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const root = path.resolve(grammar, '../..');
const tmp = mkdtempSync(path.join(tmpdir(), 'rtplus-'));

const treeSitter = (...args) =>
  spawnSync('tree-sitter', args, { cwd: grammar, encoding: 'utf8', maxBuffer: 1 << 28 });

let failed = false;
try {
  const files = execFileSync('git', ['ls-files', '-z', '*.rt'], { cwd: root, encoding: 'utf8' })
    .split('\0')
    .filter(Boolean)
    .map((file) => path.join(root, file));
  const loader = readFileSync(path.join(root, 'src/loader.rs'), 'utf8');
  for (const [, name, , code] of loader.matchAll(/const (STD_\w+)_SRC: &str = r(#+)"(.*?)"\2;/gs)) {
    const file = path.join(tmp, `${name.toLowerCase()}.rt`);
    writeFileSync(file, code);
    files.push(file);
  }

  const list = path.join(tmp, 'archivos.txt');
  writeFileSync(list, files.join('\n'));
  const parsed = treeSitter('parse', '--quiet', '--stat', '--paths', list);
  if (parsed.status !== 0) {
    failed = true;
    console.error(parsed.stdout, parsed.stderr);
  } else {
    console.log(`${files.length} archivos sin errores de sintaxis`);
  }

  const queries = path.resolve(grammar, '../zed/languages/rtplus');
  for (const name of readdirSync(queries).filter((file) => file.endsWith('.scm'))) {
    const result = treeSitter('query', '--quiet', path.join(queries, name), files[0]);
    if (result.status !== 0) {
      failed = true;
      console.error(`${name}: ${result.stderr}`);
    }
  }

  // Zed descarga la gramática del commit `rev`, no de esta carpeta.
  const rev = readFileSync(path.resolve(grammar, '../zed/extension.toml'), 'utf8').match(/^rev = "(\w+)"/m)[1];
  const same = spawnSync('git', ['diff', '--quiet', rev, '--', 'src'], { cwd: grammar });
  if (same.status !== 0) {
    console.warn(`Aviso: la gramática ha cambiado desde ${rev}. Actualiza \`rev\` en editors/zed/extension.toml.`);
  }
} finally {
  rmSync(tmp, { recursive: true });
}
process.exitCode = failed ? 1 : 0;
