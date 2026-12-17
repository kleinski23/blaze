const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const cli = path.join(__dirname, '../scripts/world.mjs');
const run = (...args) => spawnSync(process.execPath, [cli, ...args], { encoding: 'utf8' });
const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'world-'));
const ops = (dir, list) => { const file = path.join(dir, 'ops.json'); fs.writeFileSync(file, JSON.stringify(list)); return file; };

test('new, apply and show build a world from ops', () => {
  const dir = folder();
  const world = path.join(dir, 'w.json');
  assert.equal(run('new', world, 'Probe', '9', '7').status, 0);
  assert.notEqual(run('new', world).status, 0, 'new never overwrites');
  const done = run('apply', world, ops(dir, [
    { op: 'rename', name: 'Pond' },
    { op: 'paint', ground: 'water', rect: [[-1, 0], [1, 0]] },
    { op: 'place', id: 'apple-tree', at: [3, 2], rot: 2 },
    { op: 'line', kind: 'fence', from: [-3, 2], to: [2, 2] },
    { op: 'raise', at: [-3, -2], radius: 2, by: 2 },
  ]));
  assert.equal(done.status, 0, done.stderr);
  const saved = JSON.parse(fs.readFileSync(world, 'utf8'));
  assert.equal(saved.name, 'Pond');
  assert.equal(saved.props[0].rot, 2);
  assert.equal(saved.paths[0].points.length, 6);
  assert.equal(run('validate', world).status, 0);
  const view = run('show', world).stdout;
  assert.match(view, /Pond: 63 cells, 1 props, 1 lines/);
  assert.match(view, /A apple-tree/);
  assert.match(view, /~/);
  assert.match(view, /\|/);
});

test('one bad op writes nothing and names its number', () => {
  const dir = folder();
  const world = path.join(dir, 'w.json');
  run('new', world, 'Probe', '5', '5');
  const before = fs.readFileSync(world, 'utf8');
  const failed = run('apply', world, ops(dir, [
    { op: 'paint', ground: 'sand', at: [0, 0] },
    { op: 'place', id: 'ufo', at: [0, 0] },
    { op: 'paint', ground: 'lava', at: [0, 0] },
    { op: 'paint', ground: 'sand', at: [0, 0], cells: [[1, 1]] },
    { op: 'dance' },
    { op: 'place', id: 'daisy', at: [40, 40] },
    { op: 'line', kind: 'fence', from: [0, 0], to: [0, 0] },
    { op: 'paint', ground: 'sand', at: [0, 0], speed: 3 },
  ]));
  assert.notEqual(failed.status, 0);
  for (const n of [1, 2, 3, 4, 5, 6, 7]) assert.match(failed.stderr, new RegExp(`ops\\[${n}\\]`));
  assert.doesNotMatch(failed.stderr, /ops\[0\]/);
  assert.match(failed.stderr, /Nothing was written/);
  assert.equal(fs.readFileSync(world, 'utf8'), before);
});

test('--out leaves the original alone', () => {
  const dir = folder();
  const world = path.join(dir, 'w.json');
  const copy = path.join(dir, 'copy.json');
  run('new', world, 'Probe', '5', '5');
  const before = fs.readFileSync(world, 'utf8');
  assert.equal(run('apply', world, ops(dir, [{ op: 'rename', name: 'Copy' }]), '--out', copy).status, 0);
  assert.equal(fs.readFileSync(world, 'utf8'), before);
  assert.equal(JSON.parse(fs.readFileSync(copy, 'utf8')).name, 'Copy');
});

test('render writes a PNG sized to the world', () => {
  const dir = folder();
  const world = path.join(dir, 'w.json');
  const image = path.join(dir, 'w.png');
  run('new', world, 'Probe', '5', '5');
  assert.equal(run('render', world, image).status, 0);
  const bytes = fs.readFileSync(image);
  assert.equal(bytes.subarray(1, 4).toString(), 'PNG');
  assert.ok(bytes.readUInt32BE(16) > 100 && bytes.readUInt32BE(20) > 100);
  assert.equal(bytes.subarray(-8, -4).toString(), 'IEND');
});
