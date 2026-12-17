const dock = document.querySelector('#agent-dock');
const toggle = document.querySelector('#agents-toggle');
const engine = document.querySelector('#agent-engine');
const start = document.querySelector('#agent-start');
const stop = document.querySelector('#agent-stop');
const status = document.querySelector('#agent-status');
const screen = document.querySelector('#agent-terminal');
const api = window.orchardDesktop?.agents;
let active = false;
let initializing;
let terminal;
let fit;
let installed = {};

function setControls() {
  engine.disabled = active;
  start.hidden = active;
  start.disabled = active || !installed[engine.value] || !terminal;
  stop.hidden = !active;
}

function dimensions() {
  return { cols: terminal.cols, rows: terminal.rows };
}

function resize() {
  if (dock.hidden || !fit) return;
  fit.fit();
  if (active) api.resize(dimensions()).catch(() => { status.textContent = 'Could not resize the terminal.'; });
}

async function initialize() {
  if (!api) {
    status.textContent = 'Open the desktop workspace to use your local agent CLIs.';
    return;
  }
  status.textContent = 'Finding local CLIs…';
  try {
    const [{ Terminal }, { FitAddon }, available] = await Promise.all([
      import('./vendor/xterm.mjs'), import('./vendor/addon-fit.mjs'), api.list(),
    ]);
    const style = document.createElement('link');
    style.rel = 'stylesheet';
    style.href = './vendor/xterm.css';
    await new Promise((resolve, reject) => {
      style.addEventListener('load', resolve, { once: true });
      style.addEventListener('error', reject, { once: true });
      document.head.append(style);
    });
    installed = available;
    const styleTokens = getComputedStyle(screen);
    const token = name => styleTokens.getPropertyValue(name).trim();
    terminal = new Terminal({
      fontFamily: token('--mono'), fontSize: 12, screenReaderMode: true,
      cursorBlink: false, scrollback: 3000,
      theme: { background: token('--terminal-bg'), foreground: token('--text'), cursor: token('--accent') },
    });
    fit = new FitAddon();
    terminal.loadAddon(fit);
    terminal.open(screen);
    terminal.onData(input => {
      if (active) api.write(input).catch(() => { status.textContent = 'Could not send terminal input.'; });
    });
    api.onData(text => terminal.write(text));
    api.onExit(code => {
      active = false;
      status.textContent = code === 0 ? 'Session ended.' : 'Agent exited. Check the terminal and start again.';
      setControls();
    });
    new ResizeObserver(resize).observe(screen);
    showAvailability();
    resize();
  } catch {
    status.textContent = 'The agent terminal could not start. Reopen the desktop workspace.';
  }
}

function showAvailability() {
  status.textContent = installed[engine.value]
    ? 'Working directory: Orchard Farm'
    : 'This CLI was not found. Install it and reopen the workspace.';
  setControls();
}

function setOpen(open) {
  dock.hidden = !open;
  toggle.setAttribute('aria-expanded', String(open));
  if (open) {
    initializing ??= initialize();
    resize();
  } else {
    toggle.focus();
  }
}

toggle.addEventListener('click', () => setOpen(dock.hidden));
screen.addEventListener('contextmenu', async event => {
  event.preventDefault();
  if (!active || !terminal) return;
  try {
    const text = await navigator.clipboard.readText();
    if (text) terminal.paste(text);
  } catch {
    status.textContent = 'Clipboard unavailable. Use Ctrl+Shift+V to paste.';
  }
});
document.querySelector('#agent-close').addEventListener('click', () => setOpen(false));
document.querySelector('#agent-cli').addEventListener('toggle', resize);
engine.addEventListener('change', () => { if (terminal) showAvailability(); });
start.addEventListener('click', async () => {
  start.disabled = true;
  terminal.reset();
  resize();
  active = true;
  setControls();
  try {
    await api.start(engine.value, dimensions());
    if (active) {
      status.textContent = (engine.value === 'codex' ? 'Codex' : 'Claude Code') + ' · Orchard Farm';
      terminal.focus();
    }
  } catch (error) {
    active = false;
    console.error('Could not start the local CLI:', error);
    status.textContent = 'Could not start this CLI. Check that it runs in a local terminal.';
    setControls();
  }
});
stop.addEventListener('click', async () => {
  try {
    await api.stop();
    active = false;
    status.textContent = 'Session stopped.';
    setControls();
    start.focus();
  } catch {
    status.textContent = 'Could not stop this terminal.';
  }
});
