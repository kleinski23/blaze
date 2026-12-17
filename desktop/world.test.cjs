const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const path = require('node:path');

const sample = path.join(__dirname, '../web/workspace/worlds/mill-creek.json');
const load = () => JSON.parse(readFileSync(sample, 'utf8'));
const tools = () => import('../scripts/world.mjs');
const schema = () => import('../web/workspace/world-schema.js');

async function problems(change) {
  const { listAssets } = await tools();
  const { validateWorld } = await schema();
  const world = load();
  change(world);
  return validateWorld(world, new Set(listAssets().keys()));
}

test('the sample world validates', async () => {
  const { checkFile } = await tools();
  assert.deepEqual(checkFile(sample), []);
});

test('the catalogue lists the yard pieces and the flora', async () => {
  const { listAssets } = await tools();
  const assets = listAssets();
  assert.ok(assets.size >= 47);
  assert.deepEqual(assets.get('garden-bench'), { id: 'garden-bench', model: 'upgrades/decor-accents-05', name: 'Garden bench', scale: 1, w: 2, d: 1 });
  assert.ok(assets.has('lavender'));
});

test('an empty world is valid', async () => {
  const { emptyWorld, validateWorld } = await schema();
  assert.deepEqual(validateWorld(emptyWorld(), new Set()), []);
});

test('bad worlds are named, not accepted', async () => {
  assert.match((await problems(w => { w.version = 2; }))[0], /^version:/);
  assert.match((await problems(w => { w.name = ' '; }))[0], /^name:/);
  assert.match((await problems(w => { w.cells[0][2] = 'lava'; }))[0], /ground must be/);
  assert.match((await problems(w => { w.cells[0][3] = 99; }))[0], /height/);
  assert.match((await problems(w => { w.cells.push([...w.cells[0]]); }))[0], /twice/);
  assert.match((await problems(w => { w.props[0].id = 'ufo'; }))[0], /unknown asset "ufo"/);
  assert.match((await problems(w => { w.props[0].rot = 6; }))[0], /rot/);
  assert.match((await problems(w => { w.props[0].scale = 5; }))[0], /scale/);
  assert.match((await problems(w => { w.props[0].column = 0; w.props[0].row = 0; }))[0], /is water/);
  assert.match((await problems(w => { w.props[0].column = 99; }))[0], /no ground/);
  assert.match((await problems(w => { w.props[1] = { ...w.props[0] }; }))[0], /already holds/);
  assert.match((await problems(w => { w.paths[0].kind = 'moat'; }))[0], /kind/);
  assert.match((await problems(w => { w.paths[0].points = [[0, 0]]; }))[0], /2 to/);
  assert.match((await problems(w => { w.paths[0].points = [[0, 3], [3, 3]]; }))[0], /must touch/);
  assert.match((await problems(w => { w.cells = 'none'; }))[0], /must be a list/);
});

test('unknown fields are ignored so newer files still load', async () => {
  assert.deepEqual(await problems(w => { w.lighting = 'dusk'; w.props[0].tint = '#fff'; }), []);
});
