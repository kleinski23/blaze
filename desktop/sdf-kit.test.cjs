const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const kit = () => import('../scripts/sdf-kit.mjs');

test('props stand on the ground, fit a cell and stay light', async () => {
  const { kit: props, glb, MAX_TRIANGLES } = await kit();
  let count = 0;
  for (const prop of props()) {
    count++;
    const { size, bounds } = glb(prop.faces, prop.id);
    assert.ok(prop.faces.length > 100 && prop.faces.length <= MAX_TRIANGLES, `${prop.id}: ${prop.faces.length} triangles`);
    assert.ok(Math.abs(bounds.low[1]) < 1e-6, `${prop.id} rests on y = 0`);
    assert.ok(size[2] <= 0.95 && size[0] <= 1.3 && size[1] <= 0.9, `${prop.id} is ${size.map(v => v.toFixed(2))}`);
    for (const face of prop.faces) for (const c of face.color) assert.ok(c >= 0 && c <= 1);
  }
  assert.equal(count, 18);
});

test('a hedge is one cell long, cut square at both ends', async () => {
  const { kit: props, glb } = await kit();
  const [hedge] = [...props(['hedge'])];
  const { size, bounds } = glb(hedge.faces, hedge.id);
  assert.ok(Math.abs(size[0] - 0.92) < 0.03, `length ${size[0]}`);
  assert.ok(Math.abs(bounds.low[0] + bounds.high[0]) < 0.03);
  assert.ok(hedge.faces.length < 1400, 'the Tripo hedge it replaces had 29,400');
});

test('every face looks outward', async () => {
  const { build } = await kit();
  const faces = build('boulder', 1);
  const middle = faces.flatMap(f => f.vertices).reduce((sum, v) => sum.map((s, i) => s + v[i] / (faces.length * 3)), [0, 0, 0]);
  const outward = faces.filter(f => f.normal.reduce((dot, n, i) => dot + n * (f.vertices[0][i] - middle[i] + (i === 1 ? 0.0 : 0)), 0) > 0).length;
  assert.ok(outward / faces.length > 0.9, `${outward} of ${faces.length}`);
});

test('the same recipe and seed give the same mesh', async () => {
  const { build, glb } = await kit();
  assert.ok(glb(build('bush', 2), 'a').file.equals(glb(build('bush', 2), 'a').file));
  assert.ok(!glb(build('bush', 2), 'a').file.equals(glb(build('bush', 3), 'a').file));
});

test('GLB files are valid and match kit.json', async () => {
  const { catalogue, outDir } = await kit();
  const listed = JSON.parse(fs.readFileSync(path.join(outDir, 'kit.json'), 'utf8'));
  assert.deepEqual(listed, catalogue(), 'run: node scripts/sdf-kit.mjs');
  for (const { id } of listed) {
    const bytes = fs.readFileSync(path.join(outDir, `${id}.glb`));
    assert.equal(bytes.subarray(0, 4).toString(), 'glTF');
    assert.equal(bytes.readUInt32LE(8), bytes.length);
    const json = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString());
    assert.equal(json.accessors[0].count * 12 * 3, json.buffers[0].byteLength);
    assert.deepEqual(Object.keys(json.meshes[0].primitives[0].attributes), ['POSITION', 'NORMAL', 'COLOR_0']);
  }
});
