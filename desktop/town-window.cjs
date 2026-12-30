// The Town editor over the native game: `electron town-window.cjs --town=<file> [--pick=x,z]`.
// It edits that file, and the game that opened it loads the town once this window closes.
const { app, BrowserWindow, Menu, ipcMain, net, protocol } = require('electron');
const files = require('node:fs/promises');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { keepTown } = require('./town-file.cjs');
const { servedFile } = require('./town-served.cjs');

const option = name => process.argv.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const file = option('town');
const pick = option('pick');
const origin = 'valley://game';

protocol.registerSchemesAsPrivileged([
  { scheme: 'valley', privileges: { standard: true, secure: true, supportFetchAPI: true } },
]);
app.setName('Blaze Valley Town editor');
if (!file) {
  console.error('Name the town file with --town=<file>.');
  app.exit(1);
} else {
  // Its recovery points stay beside the town they belong to.
  app.setPath('userData', path.join(path.dirname(file), `${path.parse(file).name}-editor`));
  app.whenReady().then(async () => {
    Menu.setApplicationMenu(null);
    protocol.handle('valley', request => {
      const found = servedFile(new URL(request.url).pathname);
      return found ? net.fetch(pathToFileURL(found).href) : new Response('Not found', { status: 404 });
    });
    const window = new BrowserWindow({
      width: 1440,
      height: 960,
      show: false,
      backgroundColor: '#101922',
      webPreferences: {
        sandbox: true,
        contextIsolation: true,
        nodeIntegration: false,
        preload: path.join(__dirname, 'town-preload.cjs'),
      },
    });
    ipcMain.handle('town:read', () => files.readFile(file, 'utf8').catch(error => {
      if (error.code === 'ENOENT') return 'null';
      throw error;
    }));
    // One at a time, so the last edit is the one kept.
    let writing = Promise.resolve();
    ipcMain.handle('town:save', (_event, town) => {
      writing = writing.catch(() => {}).then(() => keepTown(town, file));
      return writing;
    });
    ipcMain.handle('town:done', () => window.close());
    window.once('ready-to-show', () => {
      window.maximize();
      window.show();
      window.focus();
    });
    window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
    window.webContents.on('will-navigate', event => {
      if (!event.url.startsWith(`${origin}/workspace/`)) event.preventDefault();
    });
    const query = pick ? `?embed&pick=${encodeURIComponent(pick)}` : '?embed';
    await window.loadURL(`${origin}/workspace/${query}#town`);
  }).catch(error => {
    console.error('Could not open the Town editor:', error.message);
    app.exit(1);
  });
  app.on('window-all-closed', () => app.quit());
}
