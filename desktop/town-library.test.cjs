const test = require('node:test');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const { resolve } = require('node:path');
const load = () => import(pathToFileURL(resolve(__dirname, '../web/workspace/town-library.js')).href);
const store = () => { const data = new Map(); return { getItem: key => data.get(key), setItem: (key, value) => data.set(key, value) }; };
const valid = town => town.version === 1 ? [] : ['Unsupported town'];

test('named maps keep independent versions, previews and reload without mutating saved data', async () => {
  const { createMapLibrary } = await load(); let serial = 0;
  const storage = store(), lib = createMapLibrary(storage, valid, () => 100, () => String(++serial));
  const original = { version: 1, objects: [] };
  const a = lib.save('Market', original, 'data:image/webp;base64,YQ==');
  original.objects.push('house');
  lib.save('Market square', original, '', a.id);
  lib.save('Farm', { version: 1 });
  assert.equal(lib.list().length, 2);
  const versions = lib.list().find(map => map.id === a.id).versions;
  assert.equal(versions.length, 2);
  assert.deepEqual(lib.get(a.id, versions[1].id).town.objects, []);
  assert.equal(lib.get(a.id, versions[0].id).name, 'Market square');
  const loaded = lib.get(a.id, versions[0].id); loaded.town.objects.push('tree');
  assert.deepEqual(lib.get(a.id, versions[0].id).town.objects, ['house']);
  assert.equal(createMapLibrary(storage, valid).active().name, 'Farm');
});

test('failed and invalid writes preserve the library, and corrupt libraries are never overwritten', async () => {
  const { createMapLibrary } = await load();
  const storage = store(), lib = createMapLibrary(storage, valid);
  const map = lib.save('Town', { version: 1 });
  storage.setItem = () => { throw new Error('quota'); };
  assert.throws(() => lib.save('Changed', { version: 1, changed: true }, '', map.id), /unchanged/);
  assert.equal(lib.active().name, 'Town');
  assert.throws(() => lib.save(' ', { version: 1 }), /name/);
  assert.throws(() => lib.save('Bad', { version: 2 }), /Unsupported town/);
  assert.throws(() => lib.save('Bad', { version: 1 }, 'https://example.com/track'), /preview/);
  assert.throws(() => createMapLibrary({ getItem: () => '{' }, valid).save('New', { version: 1 }), /cannot be read/);
});

test('saving identical maps avoids duplicate versions and history retention is bounded', async () => {
  const { createMapLibrary, VERSIONS } = await load();
  const lib = createMapLibrary(store(), valid), map = lib.save('Town', { version: 1 });
  lib.save('Renamed', { version: 1 }, '', map.id);
  assert.equal(lib.active().versions.length, 1);
  for (let i = 0; i < VERSIONS + 2; i++) lib.save('Town', { version: 1, i }, '', map.id);
  assert.equal(lib.active().versions.length, VERSIONS);
  assert.equal(lib.active().versions[0].town.i, VERSIONS + 1);
});

test('opening and deleting a library map preserves other prototypes and quota failures preserve deletes', async () => {
  const { createMapLibrary } = await load();
  const storage = store(), lib = createMapLibrary(storage, valid);
  const first = lib.save('First', { version: 1 }), second = lib.save('Second', { version: 1 });
  lib.activate(first.id); assert.equal(lib.active().id, first.id);
  const write = storage.setItem; storage.setItem = () => { throw new Error('quota'); };
  assert.throws(() => lib.remove(first.id), /unchanged/);
  assert.equal(lib.list().length, 2); storage.setItem = write;
  lib.remove(first.id); assert.equal(lib.active(), undefined);
  assert.deepEqual(lib.list().map(map => map.id), [second.id]);
  lib.activate(null); assert.equal(lib.active(), undefined);
});

test('portable map filenames retain names safely across desktop and browser downloads', async () => {
  const { mapFilename } = await load();
  assert.equal(mapFilename('Market prototype'), 'Market-prototype.json');
  assert.equal(mapFilename('../Town: 01'), 'Town-01.json');
  assert.equal(mapFilename('CON'), 'map-CON.json');
  assert.equal(mapFilename(''), 'town.json');
});
