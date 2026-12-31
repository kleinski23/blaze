const test = require('node:test');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const { resolve } = require('node:path');
const load = () => import(pathToFileURL(resolve(__dirname, '../web/workspace/town-layout.js')).href);

test('hedge footprints join at nominal edges across mixed lengths, turns and scales', async () => {
  const { footprint, snapEdges } = await load();
  const a = footprint([0, 0], [2, 1]);
  assert.deepEqual(snapEdges(footprint([2.75, 0.25], [3, 1]), [a]), [-0.25, -0.25]);
  const rotated = footprint([0, 0], [4, 1], 90, 2);
  assert.ok(Math.abs(rotated.max[0] - 1) < 1e-9);
  assert.equal(rotated.max[1], 4);
});

test('distant and empty layouts do not attract pieces and the nearest edge wins', async () => {
  const { footprint, snapEdges } = await load();
  const moving = footprint([0, 0], [1, 1]);
  assert.deepEqual(snapEdges(moving, []), [0, 0]);
  assert.deepEqual(snapEdges(moving, [footprint([0.1, 8], [1, 1])]), [0, 0]);
  const shift = snapEdges(moving, [footprint([1.3, 0], [1, 1]), footprint([1.1, 0], [1, 1])]);
  assert.ok(Math.abs(shift[0] - 0.1) < 1e-9);
});
