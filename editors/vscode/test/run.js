// Abre un VS Code aparte, con perfil y carpetas temporales, y ejecuta suite.js dentro.
// Sin pantalla: xvfb-run -a npm test
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const root = path.resolve(__dirname, '..');
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'rtvs-'));
const work = path.join(temp, 'proyecto');
fs.mkdirSync(work);

const env = { ...process.env, RT_TEST_DIR: work };
for (const key of Object.keys(env)) {
  if (key.startsWith('VSCODE_') || key === 'ELECTRON_RUN_AS_NODE') delete env[key];
}
// RTPLUS_VSIX prueba el paquete ya instalado en ese perfil, en vez de la carpeta.
const extensions = path.join(temp, 'extensiones');
const base = ['--user-data-dir', path.join(temp, 'perfil'), '--extensions-dir', extensions];
let dev = root;
if (process.env.RTPLUS_VSIX) {
  const r = spawnSync('code', [...base, '--install-extension', path.resolve(process.env.RTPLUS_VSIX)], { stdio: 'inherit', env });
  if (r.status !== 0) process.exit(1);
  dev = path.join(extensions, fs.readdirSync(extensions).find((n) => n.startsWith('jorgehc1.rtplus-')));
}
const result = spawnSync(
  'code',
  [
    ...base,
    '--verbose', // sin esto, `code` vuelve antes de que termine la prueba
    '--disable-workspace-trust',
    '--skip-welcome',
    '--skip-release-notes',
    '--disable-gpu',
    `--extensionDevelopmentPath=${dev}`,
    `--extensionTestsPath=${path.join(__dirname, 'suite.js')}`,
    work,
  ],
  { stdio: 'ignore', env, timeout: 60000 },
);
const report = path.join(work, 'resultado.txt');
const text = fs.existsSync(report) ? fs.readFileSync(report, 'utf8') : 'La prueba no llegó a ejecutarse.';
fs.rmSync(temp, { recursive: true, force: true });
console.log(text);
process.exit(result.status === 0 && !text.includes('FALLA') && text.includes('ok') ? 0 : 1);
