const { spawn, execFile } = require('node:child_process');
const readline = require('node:readline');

function createCodexRpc(file, baseArgs, { cwd, onNotification, onApproval, onClose = () => {}, launch = spawn }) {
  const process = launch(file, [...baseArgs, 'app-server'], { cwd, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
  const pending = new Map();
  const approvals = new Map();
  let nextId = 0;
  let closed = false;
  function write(message) {
    if (closed) throw new Error('Codex connection closed.');
    process.stdin.write(JSON.stringify(message) + '\n');
  }
  function request(method, params) {
    const id = ++nextId;
    return new Promise((resolve, reject) => {
      pending.set(id, { resolve, reject });
      try { write({ id, method, params }); } catch (error) { pending.delete(id); reject(error); }
    });
  }
  readline.createInterface({ input: process.stdout }).on('line', line => {
    let message;
    try { message = JSON.parse(line); } catch { return; }
    if (message.method && message.id !== undefined) {
      if (['item/commandExecution/requestApproval', 'item/fileChange/requestApproval'].includes(message.method)) {
        approvals.set(message.id, message.method);
        onApproval({ id: message.id, method: message.method, params: message.params });
      } else {
        write({ id: message.id, error: { code: -32601, message: 'This request is not supported.' } });
      }
    } else if (message.method) onNotification(message.method, message.params);
    else if (pending.has(message.id)) {
      const promise = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) promise.reject(new Error(message.error.message || 'Codex request failed.'));
      else promise.resolve(message.result);
    }
  });
  process.stderr.resume();
  process.stdin.on('error', () => {});
  function close() {
    if (closed) return;
    closed = true;
    for (const promise of pending.values()) promise.reject(new Error('Codex connection closed.'));
    pending.clear();
    approvals.clear();
    onClose();
  }
  process.on('error', close);
  process.on('close', close);
  return {
    request,
    notify(method, params) { write({ method, params }); },
    decide(id, allowed) {
      if (!approvals.has(id) || typeof allowed !== 'boolean') throw new Error('Approval is no longer available.');
      write({ id, result: { decision: allowed ? 'accept' : 'decline' } });
      approvals.delete(id);
    },
    stop() {
      if (global.process.platform === 'win32' && process.pid) execFile('taskkill', ['/pid', String(process.pid), '/t', '/f'], error => { if (error) process.kill(); });
      else process.kill();
      close();
    },
  };
}

module.exports = { createCodexRpc };
