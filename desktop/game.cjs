// The game in a window of its own, so Windows gives it its own volume slider.
const { app, BrowserWindow, Menu, session, shell } = require('electron');
const path = require('node:path');

const origin = 'http://127.0.0.1:8037';
const game = origin + '/';

app.setName('Blaze Valley');
// The farm save lives here, apart from the workspace's. The old name stays, or saves are lost.
app.setPath('userData', path.join(app.getPath('appData'), 'Orchard Farm'));
// Sound from the window's own process is listed under the game's name in the mixer.
app.commandLine.appendSwitch('disable-features', 'AudioServiceOutOfProcess');

let window;
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (window?.isMinimized()) window.restore();
    window?.focus();
  });
  app.whenReady().then(async () => {
    Menu.setApplicationMenu(null);
    // A rebuilt game must never run against a cached copy of the old one.
    await session.defaultSession.clearCache();
    window = new BrowserWindow({
      width: 1440,
      height: 960,
      show: false,
      backgroundColor: '#1f2b24',
      webPreferences: { sandbox: true, contextIsolation: true, nodeIntegration: false },
    });
    window.once('ready-to-show', () => {
      window.maximize();
      window.show();
    });
    window.webContents.setWindowOpenHandler(({ url }) => {
      if (url.startsWith('https:')) shell.openExternal(url);
      return { action: 'deny' };
    });
    window.webContents.on('will-navigate', event => {
      if (!event.url.startsWith(game)) event.preventDefault();
    });
    window.webContents.on('before-input-event', (event, input) => {
      if (input.type === 'keyDown' && input.key === 'F11') {
        event.preventDefault();
        window.setFullScreen(!window.isFullScreen());
      }
    });
    return window.loadURL(game);
  }).catch(error => {
    console.error('Could not open Blaze Valley:', error.message);
    app.quit();
  });
  app.on('window-all-closed', () => app.quit());
}
