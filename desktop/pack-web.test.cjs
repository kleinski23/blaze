const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const zlib = require('node:zlib');

const root = path.join(__dirname, '..');
const load = () => import('../scripts/pack-web.mjs');
const model = name => fs.readFileSync(path.join(root, `assets/farm/${name}.glb`));

function floats(data, wanted) {
  const length = data.readUInt32LE(12);
  const gltf = JSON.parse(data.toString('utf8', 20, 20 + length));
  const all = [];
  for (const { attributes } of gltf.meshes.flatMap(mesh => mesh.primitives)) {
    const accessor = gltf.accessors[attributes[wanted]];
    if (accessor?.componentType !== 5126) continue;
    const view = gltf.bufferViews[accessor.bufferView];
    const first = 28 + length + (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
    for (let i = 0; i < accessor.count * 3; i++) all.push(data.readFloatLE(first + i * 4));
  }
  return all;
}

test('a packed model moves by less than anyone can see, and changes nothing else', async () => {
  const { lighten } = await load();
  for (const name of ['people/player', 'pier', 'catch/koi']) {
    const before = model(name), after = lighten(before);
    assert.equal(after.length, before.length);
    const head = 28 + before.readUInt32LE(12);
    assert.ok(before.subarray(0, head).equals(after.subarray(0, head)), name);
    for (const [kind, limit] of [['POSITION', 2 ** -15], ['NORMAL', 2 ** -10]]) {
      const old = floats(before, kind), now = floats(after, kind);
      assert.ok(old.length > 0);
      assert.ok(old.every((value, i) => Math.abs(value - now[i]) <= limit * 1.001), `${name} ${kind}`);
    }
    assert.ok(zlib.gzipSync(after).length < zlib.gzipSync(before).length, name);
  }
});

test('only master sheets that nothing names are left out', async () => {
  const { unused } = await load();
  const names = ['assets/farm/ui/sheet.png', 'assets\\farm\\ui\\coast\\old.png', 'assets/farm/ui/used.png', 'assets/farm/ui/sheet.webp', 'assets/farm/items/r01-c01.png'];
  assert.deepEqual(unused(names, ['url(used.png)', 'sheet.webp']), names.slice(0, 2));
});

test('the page can be marked, once', async () => {
  const { marked } = await load();
  const page = marked(fs.readFileSync(path.join(root, 'web/index.html'), 'utf8'));
  assert.ok(page.includes('<html lang="en" data-packed>'));
  assert.equal(marked(page), page);
});

/** retry.js on a page, with a host that has `files`. */
function browser(dataset, files, extra = {}) {
  const asked = [];
  const window = {
    DecompressionStream,
    fetch: async request => {
      const { pathname } = new URL(request.url);
      asked.push(pathname);
      return pathname in files ? new Response(files[pathname], extra) : new Response('', { status: 404 });
    },
  };
  const document = { documentElement: { dataset }, addEventListener() {}, baseURI: 'http://farm.test/' };
  vm.runInNewContext(fs.readFileSync(path.join(root, 'assets/farm/ui/retry.js'), 'utf8'), {
    window, document, location: { origin: 'http://farm.test' }, PerformanceObserver: class { observe() {} },
    URL, Request, Response, DecompressionStream, setTimeout, console, Map, Set,
  });
  return { asked, get: async url => window.fetch(`http://farm.test${url}`) };
}

test('a packed page takes the small copy, and the full file where there is none', async () => {
  const files = { '/a.glb.gz': zlib.gzipSync('small'), '/b.glb': 'whole', '/game.wasm.gz': zlib.gzipSync('game'), '/c.webp': 'picture' };
  const { asked, get } = browser({ packed: '' }, files);
  assert.equal(await (await get('/a.glb')).text(), 'small');
  assert.equal(await (await get('/b.glb')).text(), 'whole');
  assert.equal((await get('/game.wasm')).headers.get('Content-Type'), 'application/wasm');
  assert.equal(await (await get('/c.webp')).text(), 'picture');
  assert.equal((await get('/none.glb')).status, 404);
  assert.deepEqual(asked, ['/a.glb.gz', '/b.glb.gz', '/b.glb', '/game.wasm.gz', '/c.webp', '/none.glb.gz', '/none.glb']);
});

test('a host that already unpacks is not unpacked twice', async () => {
  const { get } = browser({ packed: '' }, { '/a.glb.gz': 'plain' }, { headers: { 'Content-Encoding': 'gzip' } });
  assert.equal(await (await get('/a.glb')).text(), 'plain');
});

test('an everyday build asks for the files themselves', async () => {
  const { asked, get } = browser({}, { '/a.glb': 'whole' });
  assert.equal(await (await get('/a.glb')).text(), 'whole');
  assert.deepEqual(asked, ['/a.glb']);
});
