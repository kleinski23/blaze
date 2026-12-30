const { app, BrowserWindow, ipcMain, session, shell } = require('electron');
const path = require('node:path');
const { registerAgents } = require('./agents.cjs');
const { createInbox } = require('./tripo-inbox.cjs');
const { saveOutfit } = require('./outfit.cjs');
const { publishTown } = require('./town-file.cjs');
const { openAssetTool } = require('./asset-tools.cjs');

const origin = 'http://127.0.0.1:8037';
const workspace = origin + '/workspace/';
const tripo = 'https://studio.tripo3d.ai/';
const partition = 'persist:orchard-tripo';
const secure = { sandbox: true, contextIsolation: true, nodeIntegration: false, webSecurity: true };

function isHttps(url) {
  return URL.canParse(url) && new URL(url).protocol === 'https:';
}

function openLink(url) {
  if (isHttps(url) || url === origin + '/') {
    shell.openExternal(url).catch(error => console.error('Could not open link:', error.message));
  }
}

function protectStudio(contents) {
  for (const name of ['will-navigate', 'will-redirect']) {
    contents.on(name, event => {
      if (!isHttps(event.url)) event.preventDefault();
    });
  }
  contents.setWindowOpenHandler(({ url }) => {
    if (!isHttps(url) && url !== 'about:blank') return { action: 'deny' };
    return {
      action: 'allow',
      overrideBrowserWindowOptions: { webPreferences: { ...secure, partition } },
    };
  });
  contents.on('did-create-window', popup => protectStudio(popup.webContents));
}

// Keep existing chats, preferences and the Studio session across the display rename.
app.setPath('userData', path.join(app.getPath('appData'), 'Orchard Farm Workspace'));
app.setName('Blaze Workspace');
let window;
if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (window?.isMinimized()) window.restore();
    window?.show();
    window?.focus();
  });
  app.whenReady().then(() => {
    const studioSession = session.fromPartition(partition);
    studioSession.setPermissionRequestHandler((_contents, _permission, callback) => callback(false));
    studioSession.setPermissionCheckHandler(() => false);
    window = new BrowserWindow({
      width: 1440,
      height: 960,
      minWidth: 700,
      minHeight: 550,
      show: false,
      autoHideMenuBar: true,
      webPreferences: {
        ...secure,
        webviewTag: true,
        preload: path.join(__dirname, 'preload.cjs'),
      },
    });
    window.once('ready-to-show', () => window.show());
    registerAgents(window.webContents, workspace);
    const inbox = createInbox(path.join(app.getPath('userData'), 'Tripo Inbox'));
    function authorizeInbox(event) {
      if (event.sender !== window.webContents || event.senderFrame !== window.webContents.mainFrame ||
          event.senderFrame.url.split('#')[0] !== workspace) {
        throw new Error('This action is available only in Blaze Workspace.');
      }
    }
    ipcMain.handle('asset-tool:open', (event, tool) => {
      authorizeInbox(event);
      return openAssetTool(tool, url => shell.openExternal(url));
    });
    ipcMain.handle('town:publish', (event, town) => {
      authorizeInbox(event);
      return publishTown(town);
    });
    ipcMain.handle('outfit:save', (event, parts) => {
      authorizeInbox(event);
      return saveOutfit(parts);
    });
    ipcMain.handle('tripo-inbox:list', event => {
      authorizeInbox(event);
      return inbox.list();
    });
    ipcMain.handle('tripo-inbox:read', (event, id) => {
      authorizeInbox(event);
      return inbox.read(id);
    });
    ipcMain.handle('tripo-inbox:location', (event, id) => {
      authorizeInbox(event);
      return inbox.location(id);
    });
    studioSession.on('will-download', (_event, item, contents) => {
      inbox.capture(item, contents?.getURL() ?? '', message => {
        if (!window.isDestroyed()) window.webContents.send('tripo-inbox:changed', message);
      });
    });
    window.webContents.setWindowOpenHandler(({ url }) => {
      openLink(url);
      return { action: 'deny' };
    });
    window.webContents.on('will-navigate', event => {
      if (event.url.split('#')[0] !== workspace) {
        event.preventDefault();
        openLink(event.url);
      }
    });
    window.webContents.on('will-attach-webview', (event, preferences, params) => {
      if (window.webContents.getURL().split('#')[0] !== workspace ||
          params.src !== tripo || params.partition !== partition) {
        event.preventDefault();
        return;
      }
      delete preferences.preload;
      Object.assign(preferences, secure, { nodeIntegrationInSubFrames: false, webviewTag: false });
    });
    window.webContents.on('did-attach-webview', (_event, contents) => {
      protectStudio(contents);
      contents.on('before-input-event', (event, input) => {
        if (input.type === 'keyDown' && !input.isAutoRepeat && (input.control || input.meta) &&
            !input.alt && !input.shift && input.key.toLowerCase() === 'k') {
          event.preventDefault();
          if (!window.isDestroyed()) window.webContents.send('workspace:commands');
        }
      });
    });
    return window.loadURL(workspace);
  }).catch(error => {
    console.error('Could not open Blaze Workspace:', error.message);
    app.quit();
  });
  app.on('window-all-closed', () => app.quit());
}
