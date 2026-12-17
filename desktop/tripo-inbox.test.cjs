const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const { createInbox } = require('./tripo-inbox.cjs');

function download(name) {
  return {
    getFilename: () => name,
    setSavePath(file) { this.file = file; },
    once(_event, listener) { this.finish = state => listener({}, state); },
  };
}

test('records only finished Studio GLBs, keeps duplicates, and reads by inbox ID', async t => {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'orchard-test-inbox-'));
  t.after(() => fs.rm(root, { recursive: true, force: true }));
  const inbox = createInbox(root);
  const notify = () => {};
  const studio = 'https://studio.tripo3d.ai/workspace/generate';
  const offsite = download('coop.glb');
  inbox.capture(offsite, 'https://tripo3d.ai.example.test/', notify);
  assert.equal(offsite.file, undefined);
  const image = download('coop.png');
  inbox.capture(image, studio, notify);
  assert.equal(image.file, undefined);

  const first = download('../coop.glb');
  const second = download('coop.glb');
  const canceled = download('cancelled.glb');
  for (const item of [first, second, canceled]) {
    inbox.capture(item, studio, notify);
    await fs.writeFile(item.file, 'fixture');
  }
  assert.notEqual(first.file, second.file);
  assert.deepEqual(await inbox.list(), []);
  await first.finish('completed');
  await second.finish('completed');
  await canceled.finish('cancelled');
  const exports = await createInbox(root).list();
  assert.deepEqual(exports.map(file => file.name), ['coop.glb', 'coop.glb']);
  assert.equal(new TextDecoder().decode((await inbox.read(exports[0].id)).data), 'fixture');
  assert.equal(await inbox.read('../exports'), null);
});
