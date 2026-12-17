const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { randomUUID } = require('node:crypto');
const { createAgentStore } = require('./agent-store.cjs');

test('chats survive reopening and cannot escape the store', t => {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'orchard-agent-'));
  t.after(() => fs.rmSync(directory, { recursive: true, force: true }));
  const store = createAgentStore(directory);
  const chat = { id: randomUUID(), engine: 'codex', updated: 1, messages: [{ role: 'user', text: 'Keep this' }] };
  store.save(chat);
  assert.deepEqual(createAgentStore(directory).read(chat.id), chat);
  chat.updated = 2;
  chat.messages.push({ role: 'assistant', text: 'Stopped' });
  store.save(chat);
  assert.deepEqual(store.list(), [chat]);
  assert.throws(() => store.read('../outside'), /Invalid chat ID/);
  assert.throws(() => store.save({ id: '../outside' }), /Invalid chat ID/);
});
