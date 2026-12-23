// Conecta VS Code con el servidor de lenguaje `rtplus lsp`.
const fs = require('fs');
const os = require('os');
const path = require('path');
const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');

const EXE = process.platform === 'win32' ? 'rtplus.exe' : 'rtplus';

let client;
let output;

function isFile(file) {
  try {
    return fs.statSync(file).isFile();
  } catch {
    return false;
  }
}

// VS Code abierto desde el escritorio no siempre recibe el PATH de la terminal,
// por eso se miran también las carpetas de instalación habituales.
function findServer() {
  const configured = vscode.workspace.getConfiguration('rtplus').get('path', '').trim();
  if (configured) {
    const file = configured.replace(/^~(?=$|[\\/])/, os.homedir());
    return isFile(file) ? file : undefined;
  }
  const dirs = (process.env.PATH || '').split(path.delimiter).filter(Boolean);
  dirs.push(path.join(os.homedir(), '.local', 'bin'), path.join(os.homedir(), '.cargo', 'bin'));
  return dirs.map((dir) => path.join(dir, EXE)).find(isFile);
}

// Los módulos `std/*` van dentro del compilador: no hay archivo que abrir.
function existing(result) {
  if (!result) return result;
  const found = (Array.isArray(result) ? result : [result]).filter((item) => {
    const uri = item.targetUri || item.uri;
    return uri.scheme !== 'file' || isFile(uri.fsPath);
  });
  return found.length ? found : undefined;
}

async function start() {
  const command = findServer();
  if (!command) {
    // Sin esperar la respuesta: mientras el aviso sigue abierto se puede corregir la ruta.
    vscode.window
      .showErrorMessage(
        'No se encuentra el programa rtplus. Instálalo o indica su ruta en el ajuste «rtplus.path».',
        'Abrir ajustes',
      )
      .then((choice) => {
        if (choice) vscode.commands.executeCommand('workbench.action.openSettings', 'rtplus.path');
      });
    return;
  }
  output.info(`Servidor: ${command} lsp`);
  client = new LanguageClient(
    'rtplus',
    'rt+',
    { command, args: ['lsp'], transport: TransportKind.stdio },
    {
      documentSelector: [
        { language: 'rtplus', scheme: 'file' },
        { language: 'rtplus', scheme: 'untitled' },
      ],
      outputChannel: output,
      middleware: {
        provideDefinition: async (document, position, token, next) =>
          existing(await next(document, position, token)),
      },
    },
  );
  await client.start();
}

async function stop() {
  const old = client;
  client = undefined;
  // Un cliente que no llegó a arrancar no se puede parar.
  if (old && old.isRunning()) await old.dispose();
}

// Un arranque cada vez, aunque se pida otro mientras el primero sigue en marcha.
let queue = Promise.resolve();
function restart() {
  queue = queue
    .then(stop)
    .then(start)
    .catch((error) => {
      output.error(error);
      vscode.window.showErrorMessage(`El servidor de rt+ no arranca: ${error.message || error}`);
    });
  return queue;
}

// El servidor lee los `import` del disco. Al guardar un archivo se revisan los demás
// abiertos, porque sus errores pueden depender de él.
function recheckOthers(saved) {
  if (saved.languageId !== 'rtplus' || !client || !client.isRunning()) return;
  for (const doc of vscode.workspace.textDocuments) {
    if (doc === saved || doc.languageId !== 'rtplus') continue;
    if (doc.uri.scheme !== 'file' && doc.uri.scheme !== 'untitled') continue;
    client.sendNotification('textDocument/didChange', {
      textDocument: { uri: client.code2ProtocolConverter.asUri(doc.uri), version: doc.version },
      contentChanges: [{ text: doc.getText() }],
    });
  }
}

function activate(context) {
  output = vscode.window.createOutputChannel('rt+', { log: true });
  context.subscriptions.push(
    output,
    vscode.commands.registerCommand('rtplus.restartServer', restart),
    vscode.workspace.onDidSaveTextDocument(recheckOthers),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      if (client && client.diagnostics) client.diagnostics.delete(doc.uri);
    }),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration('rtplus.path')) restart();
    }),
  );
  restart();
}

module.exports = { activate, deactivate: stop };
