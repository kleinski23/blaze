const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { ipcMain, dialog, BrowserWindow } = require('electron');
const { app } = require('electron');
const { createAgentChat } = require('./agent-chat.cjs');

const root = path.resolve(__dirname, '..');

function firstFile(paths) {
  return paths.find(file => fs.existsSync(file));
}

function executable(name) {
  const paths = (process.env.Path || process.env.PATH || '').split(path.delimiter);
  return firstFile(paths.filter(dir => path.isAbsolute(dir)).map(dir => path.join(dir, name)));
}

function commands() {
  const node = executable('node.exe');
  const codexNpm = process.env.APPDATA &&
    path.join(process.env.APPDATA, 'npm', 'node_modules', '@openai', 'codex', 'bin', 'codex.js');
  const codex = executable('codex.exe');
  const claude = executable('claude.exe') || firstFile([path.join(os.homedir(), '.local', 'bin', 'claude.exe')]);
  return {
    codex: node && codexNpm && fs.existsSync(codexNpm)
      ? [node, [codexNpm]] : codex && [codex, []],
    claude: claude && [claude, []],
  };
}

function registerAgents(contents, workspace) {
  let active;
  const attachments = new Map();
  const chat = createAgentChat({
    directory: path.join(app.getPath('userData'), 'Agent chats'), root, commands,
    notify: data => { if (!contents.isDestroyed()) contents.send('agent:chat-update', data); },
  });
  function guard(event) {
    if (event.sender !== contents || event.senderFrame !== contents.mainFrame ||
        event.senderFrame.url.split('#')[0] !== workspace) {
      throw new Error('Agent access is available only in the Orchard Farm workspace.');
    }
  }
  function dimensions(size) {
    if (!Number.isInteger(size?.cols) || !Number.isInteger(size?.rows) ||
        size.cols < 2 || size.cols > 400 || size.rows < 2 || size.rows > 200) {
      throw new Error('Invalid terminal size.');
    }
    return [size.cols, size.rows];
  }
  function stop() {
    if (active) {
      const terminal = active;
      active = undefined;
      terminal.kill();
    }
  }
  ipcMain.handle('agent:list', event => {
    guard(event);
    const agents = commands();
    return { codex: Boolean(agents.codex), claude: Boolean(agents.claude) };
  });
  ipcMain.handle('agent:chats', event => { guard(event); return { chats: chat.list(), running: chat.running() }; });
  ipcMain.handle('agent:chat-create', (event, engine) => { guard(event); return chat.create(engine); });
  ipcMain.handle('agent:chat-send', (event, id, prompt, internal, attachment) => {
    guard(event);
    const image = attachment ? attachments.get(attachment) : undefined;
    if (attachment && !image) throw new Error('Select the image again.');
    const result = chat.send(id, prompt, internal === true, image);
    if (attachment) attachments.delete(attachment);
    return result;
  });
  ipcMain.handle('agent:choose-image', async event => {
    guard(event);
    const result = await dialog.showOpenDialog(BrowserWindow.fromWebContents(contents), {
      properties: ['openFile'], filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    });
    if (result.canceled || !result.filePaths[0]) return null;
    const file = result.filePaths[0];
    const stat = fs.statSync(file);
    if (!stat.isFile() || stat.size > 10 * 1024 * 1024 || !/\.(png|jpe?g|webp)$/i.test(file)) throw new Error('Select an image under 10 MB.');
    const id = require('node:crypto').randomUUID();
    attachments.clear();
    attachments.set(id, file);
    return { id, name: path.basename(file) };
  });
  ipcMain.handle('agent:chat-stop', event => { guard(event); chat.stop(); });
  ipcMain.handle('agent:chat-approval', (event, id, allowed) => { guard(event); chat.decide(id, allowed); });
  ipcMain.handle('agent:save-view', (event, image) => {
    guard(event);
    if (typeof image !== 'string' || !/^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(image) || image.length > 14_000_000) throw new Error('Invalid screenshot.');
    const directory = path.join(app.getPath('userData'), 'Agent screenshots');
    fs.mkdirSync(directory, { recursive: true });
    const file = path.join(directory, `${require('node:crypto').randomUUID()}.png`);
    fs.writeFileSync(file, Buffer.from(image.slice('data:image/png;base64,'.length), 'base64'), { flag: 'wx' });
    return file;
  });
  ipcMain.handle('agent:workspace-image', (event, relative) => {
    guard(event);
    if (typeof relative !== 'string' || path.isAbsolute(relative) || !/\.(png|jpe?g|webp)$/i.test(relative)) throw new Error('Select a workspace image.');
    const file = fs.realpathSync(path.resolve(root, relative));
    const inside = path.relative(fs.realpathSync(root), file);
    if (!inside || inside.startsWith('..' + path.sep) || inside === '..' || path.isAbsolute(inside)) throw new Error('Select an image inside the workspace.');
    const stat = fs.statSync(file);
    if (!stat.isFile() || stat.size > 10 * 1024 * 1024) throw new Error('Select an image under 10 MB.');
    const ext = path.extname(file).toLowerCase();
    const mime = ext === '.png' ? 'image/png' : ext === '.webp' ? 'image/webp' : 'image/jpeg';
    return { name: path.basename(file), data: `data:${mime};base64,${fs.readFileSync(file).toString('base64')}` };
  });
  ipcMain.handle('agent:start', (event, engine, size) => {
    guard(event);
    if (engine !== 'codex' && engine !== 'claude') throw new Error('Select Codex or Claude Code.');
    if (active) throw new Error('Stop the active terminal before starting another.');
    const command = commands()[engine];
    if (!command) throw new Error('Install the selected CLI, then reopen the workspace.');
    const [cols, rows] = dimensions(size);
    const [file, args] = command;
    const terminal = require('node-pty').spawn(file, args, {
      cwd: root, cols, rows, name: 'xterm-256color',
      env: { ...process.env, TERM: 'xterm-256color' },
    });
    active = terminal;
    terminal.onData(data => {
      if (!contents.isDestroyed() && active === terminal) contents.send('agent:data', data);
    });
    terminal.onExit(({ exitCode }) => {
      if (active === terminal) {
        active = undefined;
        if (!contents.isDestroyed()) contents.send('agent:exit', exitCode);
      }
    });
  });
  ipcMain.handle('agent:write', (event, input) => {
    guard(event);
    if (typeof input === 'string' && input.length <= 65536) active?.write(input);
  });
  ipcMain.handle('agent:resize', (event, size) => {
    guard(event);
    const [cols, rows] = dimensions(size);
    active?.resize(cols, rows);
  });
  ipcMain.handle('agent:stop', event => { guard(event); stop(); });
  contents.on('destroyed', () => { stop(); chat.stop(); });
  contents.on('render-process-gone', () => { stop(); chat.stop(); });
  contents.on('did-start-navigation', event => {
    if (event.isMainFrame && !event.isSameDocument) { stop(); chat.stop(); }
  });
}

module.exports = { registerAgents };
