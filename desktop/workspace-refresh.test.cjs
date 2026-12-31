const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const read = file => fs.readFileSync(path.join(__dirname, '..', file), 'utf8');

test('workspace inventory tracks every asset file and new paper artwork', async () => {
  const { assetInventory } = await import('../scripts/asset-inventory.mjs');
  const files = JSON.parse(read('web/workspace/asset-inventory.json'));
  assert.deepEqual(files, assetInventory());
  assert.equal(new Set(files).size, files.length);
  assert.ok(files.includes('assets/farm/ui/paper/book.webp'));
  assert.ok(files.includes('assets/farm/yard/hedge-module-1x2.glb'));
  const html = read('web/workspace/index.html');
  assert.ok(!html.includes('src="world-editor.js"'));
  assert.ok(!html.includes('href="#world"'));
});

test('every town template has daily visits and keeps them when switching other regions', async () => {
  const { templates, valleys } = await import('../scripts/town-templates.mjs');
  const { layOut, split, join } = await import('../web/workspace/town-parts.js');
  const all = templates();
  for (const { name, part } of all.towns) {
    assert.ok(Object.keys(part.activity.routes).length > 5, name);
    for (const stops of Object.values(part.activity.routes)) {
      assert.equal(stops.length, 4);
      assert.notDeepEqual(stops[0].at, stops[1].at);
    }
  }
  const town = valleys(all)[0].town;
  const next = layOut(town, 'farm', all.farms[1].part, all);
  assert.deepEqual(next.activity.routes, town.activity.routes);
  town.activity.routes.test = [{ minute: 1, at: [-80, 0] }, { minute: 2, at: [0, 0] }];
  assert.deepEqual(join(...['farm', 'countryside', 'town'].map(name => split(town, name))).activity, town.activity);
});
