const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const root = path.join(__dirname, '..');
const town = () => JSON.parse(fs.readFileSync(path.join(root, 'assets/farm/town.json'), 'utf8'));

function glb(model) {
  const bytes = fs.readFileSync(path.join(root, 'assets/farm', model + '.glb'));
  assert.equal(bytes.toString('ascii', 0, 4), 'glTF');
  assert.equal(bytes.readUInt32LE(4), 2);
  const jsonLength = bytes.readUInt32LE(12);
  const doc = JSON.parse(bytes.toString('utf8', 20, 20 + jsonLength));
  const bin = bytes.subarray(28 + jsonLength);
  const values = index => {
    const a = doc.accessors[index], view = doc.bufferViews[a.bufferView];
    const width = a.type === 'VEC3' ? 3 : 1;
    const size = a.componentType === 5123 ? 2 : a.componentType === 5121 ? 1 : 4;
    const read = a.componentType === 5126 ? 'readFloatLE' : size === 2 ? 'readUInt16LE' : size === 1 ? 'readUInt8' : 'readUInt32LE';
    return Array.from({ length: a.count }, (_, i) => Array.from({ length: width }, (_, c) =>
      bin[read]((view.byteOffset ?? 0) + (a.byteOffset ?? 0) + i * (view.byteStride ?? size * width) + c * size)));
  };
  const primitives = doc.meshes.flatMap(m => m.primitives).map(p => ({
    positions: values(p.attributes.POSITION), indices: values(p.indices).flat(),
  }));
  const points = primitives.flatMap(p => p.positions);
  const low = [0, 1, 2].map(axis => Math.min(...points.map(p => p[axis])));
  const high = [0, 1, 2].map(axis => Math.max(...points.map(p => p[axis])));
  return { doc, primitives, low, high };
}

function occludesFront(asset, x, y) {
  for (const { positions, indices } of asset.primitives) {
    for (let n = 0; n < indices.length; n += 3) {
      const [a, b, c] = indices.slice(n, n + 3).map(i => positions[i]);
      const denominator = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
      if (Math.abs(denominator) < 1e-9) continue;
      const u = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / denominator;
      const v = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / denominator;
      if (u >= -1e-6 && v >= -1e-6 && u + v <= 1 + 1e-6) return true;
    }
  }
  return false;
}

test('the new modular hedges survive cleanup while the retired family stays removed', async () => {
  const { retiredTownModel, isModularHedge } = await import('../web/workspace/town-schema.js');
  const { createTownEditor } = await import('../web/workspace/town-edit.js');
  assert.ok(isModularHedge('yard/hedge-module-1x2'));
  assert.equal(retiredTownModel('yard/hedge-module-1x2'), false);
  assert.ok(retiredTownModel('yard/hedge-1x2'));
  assert.ok(retiredTownModel('oak-tree'));
  const ed = createTownEditor(town());
  ed.addObject('yard/hedge-module-1x2', -30, 12);
  ed.addObject('yard/hedge-1x2', -32, 12);
  ed.removeRetired();
  assert.ok(ed.town.objects.some(o => o.model === 'yard/hedge-module-1x2'));
  assert.ok(!ed.town.objects.some(o => o.model === 'yard/hedge-1x2'));
  ed.replace(ed.toTown(), 'reopen');
  assert.ok(ed.town.objects.some(o => o.model === 'yard/hedge-module-1x2'));
});

test('stacking preserves the footprint and rotation, follows scale, saves and undoes once', async () => {
  const { createTownEditor } = await import('../web/workspace/town-edit.js');
  const ed = createTownEditor(town());
  const lower = ed.addObject('yard/hedge-module-1x2', -30, 12, 90, 1.5);
  ed.set(lower, { y: 2 });
  const before = ed.toTown();
  const step = JSON.parse(fs.readFileSync(path.join(root, 'web/workspace/hedge-kit.json'), 'utf8')).assets.find(a => a.key === 'hedge-module-1x2').stack_height;
  const upper = ed.stack(lower, step);
  assert.deepEqual(ed.get(upper), { ...ed.get(lower), y: Math.round((2 + step * 1.5) * 1000) / 1000 });
  assert.equal(ed.undoLabel, 'stack hedge');
  assert.equal(ed.get(lower).y, 2);
  ed.undo();
  assert.deepEqual(ed.toTown(), before);
  ed.redo();
  assert.deepEqual(createTownEditor(JSON.parse(JSON.stringify(ed.toTown()))).get(upper), ed.get(upper));
  ed.set(upper, { y: 20 });
  const full = ed.toTown();
  assert.equal(ed.stack(upper, 1), undefined);
  assert.deepEqual(ed.toTown(), full);
  assert.equal(ed.stack({ list: 'fountain' }, 1), undefined);
});

test('exported hedges fit their growth allowance, retain grid metadata and stay within the draw budget', async () => {
  const kit = JSON.parse(fs.readFileSync(path.join(root, 'web/workspace/hedge-kit.json'), 'utf8'));
  const { townAssets } = await import('../scripts/world.mjs');
  const assets = townAssets();
  assert.equal(kit.assets.length, 7);
  for (const item of kit.assets) {
    const asset = glb(item.model);
    const expected = [item.footprint[0], item.height, item.footprint[1]], growth = item.foliage_overhang;
    const low = [-expected[0] / 2 - growth, 0, -0.5 - growth];
    const high = [expected[0] / 2 + growth, expected[1] + growth, 0.5 + growth];
    asset.low.forEach((v, axis) => assert.ok(v >= low[axis] - 1e-5, item.key));
    asset.high.forEach((v, axis) => assert.ok(v <= high[axis] + 1e-5, item.key));
    assert.ok(asset.high[1] - asset.low[1] >= item.height * 0.95, item.key);
    assert.ok(asset.doc.images.length >= 1, 'leaf texture is embedded');
    assert.ok(asset.doc.materials.every(m => m.alphaMode !== 'BLEND'), 'opaque foliage avoids transparent overdraw');
    assert.ok(asset.primitives.reduce((n, p) => n + p.indices.length / 3, 0) <= 16000, item.key);
    assert.ok(asset.doc.materials.length <= 2, item.key);
    const node = asset.doc.nodes.find(n => n.mesh !== undefined);
    assert.deepEqual(node.extras.hedge_footprint, item.footprint);
    assert.equal(node.extras.hedge_stack_height, item.stack_height);
    assert.ok(fs.existsSync(path.join(root, 'assets/farm/ui/build', item.key + '.webp')));
    assert.equal(assets.find(a => a.id === item.model).stack_height, item.stack_height);
  }
  const small = glb('yard/hedge-module-1x2'), large = glb('yard/hedge-module-1x3');
  const overlap = small.high[0] - (2.5 + large.low[0]);
  assert.ok(overlap > 0 && overlap <= 0.4, 'different lengths blend across the nominal grid join');
  assert.ok(small.high[1] > 0.8 + small.low[1], 'stacked foliage overlaps instead of leaving a slit');
});

test('the arch has an actual passage and a solid crown and piers', () => {
  const arch = glb('yard/hedge-module-arch');
  for (const [x, y] of [[0, 0.2], [0, 1.1], [0, 2.2], [-0.75, 1.0], [0.75, 1.0]]) {
    assert.equal(occludesFront(arch, x, y), false, `opening at ${x}, ${y}`);
  }
  assert.ok(occludesFront(arch, 1.5, 1.0));
  assert.ok(occludesFront(arch, -1.5, 1.0));
  assert.ok(occludesFront(arch, 0, 2.8));
});
