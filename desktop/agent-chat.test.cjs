const test = require('node:test');
const assert = require('node:assert/strict');
const { PassThrough } = require('node:stream');
const { EventEmitter } = require('node:events');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { createAgentChat } = require('./agent-chat.cjs');

test('stopped chats retain their session and can be resumed', async t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'orchard-chat-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const children = [];
  const calls = [];
  const chat = createAgentChat({ directory, root: directory, commands: () => ({ codex: ['codex', []] }), notify: () => {},
    launch: (_file, args) => {
      calls.push(args);
      const child = new EventEmitter();
      child.stdin = new PassThrough();
      child.stdout = new PassThrough(); child.stderr = new PassThrough();
      child.stdin.on('data', data => {
        for (const line of String(data).trim().split('\n')) {
          const request = JSON.parse(line);
          if (!request.id || !request.method) continue;
          const result = request.method.startsWith('thread/') ? { thread: { id: '12345678-1234-1234-1234-123456789abc' } } : {};
          queueMicrotask(() => child.stdout.write(JSON.stringify({ id: request.id, result }) + '\n'));
        }
      });
      child.kill = () => { child.stdout.end(); child.emit('close', 1); };
      children.push(child);
      return child;
    },
  });
  const first = chat.create('codex');
  chat.send(first.id, 'Make a coop');
  await new Promise(resolve => setImmediate(resolve));
  chat.stop();
  assert.equal(chat.read(first.id).messages.at(-1).text, 'Response stopped.');
  chat.send(first.id, 'Continue', false, path.join(directory, 'coop.png'));
  await new Promise(resolve => setImmediate(resolve));
  children[1].stdout.write(JSON.stringify({ id: 77, method: 'item/commandExecution/requestApproval', params: { command: 'example command', reason: 'Needs permission' } }) + '\n');
  assert.equal(chat.read(first.id).approval.detail, 'example command\nNeeds permission');
  chat.decide(77, false);
  assert.equal(chat.read(first.id).approval, undefined);
  assert.throws(() => chat.decide(77, true), /no longer available/);
  children[1].stdout.write(JSON.stringify({ method: 'item/completed', params: { item: { type: 'agentMessage', text: 'Done' } } }) + '\n');
  children[1].stdout.write(JSON.stringify({ method: 'turn/completed', params: { turn: { status: 'completed' } } }) + '\n');
  assert.equal(chat.read(first.id).messages.at(-1).text, 'Done');
  assert.equal(chat.read(first.id).messages.at(-2).attachment, 'coop.png');
});

test('a signed-out Claude says how to sign in', async t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'orchard-chat-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const child = new EventEmitter();
  child.stdin = new PassThrough();
  child.stdout = new PassThrough(); child.stderr = new PassThrough();
  const chat = createAgentChat({ directory, root: directory, commands: () => ({ claude: ['claude', []] }), notify: () => {}, launch: () => child });
  const { id } = chat.create('claude');
  chat.send(id, 'Hello');
  child.stdout.write(JSON.stringify({ type: 'assistant', message: { content: [{ type: 'text', text: 'Not logged in · Please run /login' }] } }) + '\n');
  child.stdout.write(JSON.stringify({ type: 'result', is_error: true }) + '\n');
  await new Promise(resolve => setImmediate(resolve));
  child.emit('close', 1);
  const messages = chat.read(id).messages;
  assert.equal(messages.length, 2);
  assert.match(messages[1].text, /claude auth login/);
});
