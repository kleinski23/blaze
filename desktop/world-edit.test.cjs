const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const path = require('node:path');

const edit = () => import('../web/workspace/world-edit.js');
const tools = () => import('../scripts/world.mjs');

test('the editor catalogue file matches the game catalogue', async () => {
  const { listAssets, assetsFile } = await tools();
  assert.deepEqual(JSON.parse(readFileSync(assetsFile, 'utf8')), [...listAssets().values()], 'run: node scripts/world.mjs export-assets');
});

test('cellAt inverts center and brush sizes grow', async () => {
  const { center, cellAt, brush } = await edit();
  for (const [c, r] of [[0, 0], [3, 1], [-4, -3], [5, 2], [-1, -1]]) assert.deepEqual(cellAt(...center(c, r)), [c, r]);
  assert.equal(brush(0, 0, 1).length, 1);
  assert.equal(brush(0, 0, 2).length, 7);
  assert.equal(brush(0, 1, 2).length, 7);
  assert.equal(brush(0, 0, 3).length, 19);
});

test('paint, place and erase undo and redo as single steps', async () => {
  const { createEditor, lawn, brush } = await edit();
  const ed = createEditor(lawn('t', 5, 5));
  const start = JSON.stringify(ed.toWorld());
  ed.paint(brush(0, 0, 2), 'water');
  assert.equal(ed.cells.get('0,0').ground, 'water');
  assert.equal(ed.place('apple-tree', 0, 0), false, 'no props on water');
  assert.ok(ed.place('apple-tree', 2, 2, 7));
  assert.equal(ed.props.get('2,2').rot, 1);
  ed.paint([[2, 2]], 'water');
  assert.equal(ed.props.size, 0, 'water clears the prop');
  ed.undo();
  assert.equal(ed.props.get('2,2').id, 'apple-tree', 'undo restores the prop');
  ed.undo(); ed.undo();
  assert.equal(JSON.stringify(ed.toWorld()), start);
  assert.ok(ed.canRedo);
  ed.redo(); ed.redo(); ed.redo();
  assert.equal(ed.cells.get('2,2').ground, 'water');
  assert.equal(ed.canRedo, false);
});

test('a drag is one undo step and a no-op leaves none', async () => {
  const { createEditor, lawn } = await edit();
  const ed = createEditor(lawn('t', 5, 5));
  ed.begin('stroke');
  ed.paint([[0, 0]], 'dirt');
  ed.paint([[1, 0]], 'dirt');
  ed.end();
  ed.paint([[0, 0]], 'dirt');
  assert.equal(ed.canUndo, true);
  ed.undo();
  assert.equal(ed.cells.get('0,0').ground, 'grass');
  assert.equal(ed.cells.get('1,0').ground, 'grass');
  assert.equal(ed.canUndo, false);
});

test('paint extends the map, raise clamps, erase removes prop then ground', async () => {
  const { createEditor, lawn } = await edit();
  const ed = createEditor(lawn('t', 3, 3));
  ed.paint([[10, 10]], 'sand');
  assert.equal(ed.cells.get('10,10').ground, 'sand');
  for (let i = 0; i < 20; i++) ed.raise([[0, 0]], 1);
  assert.equal(ed.cells.get('0,0').height, 8);
  ed.place('daisy', 0, 0);
  ed.erase([[0, 0]]);
  assert.equal(ed.props.size, 0);
  assert.ok(ed.cells.has('0,0'));
  ed.erase([[0, 0]]);
  assert.equal(ed.cells.has('0,0'), false);
});

test('the saved world validates and reloads identically', async () => {
  const { createEditor, lawn, brush } = await edit();
  const { listAssets } = await tools();
  const ed = createEditor(lawn('Round trip', 7, 5));
  ed.paint(brush(1, 1, 2), 'water');
  ed.place('daisy', -2, 0, 3, 1.5);
  const world = ed.toWorld();
  assert.deepEqual(ed.check(new Set(listAssets().keys())), []);
  const again = createEditor(JSON.parse(JSON.stringify(world)));
  assert.deepEqual(again.toWorld(), world);
});

test('the sample world loads and keeps its paths', async () => {
  const { createEditor } = await edit();
  const sample = JSON.parse(readFileSync(path.join(__dirname, '../web/workspace/worlds/mill-creek.json'), 'utf8'));
  const ed = createEditor(sample);
  assert.deepEqual(ed.toWorld().paths, sample.paths);
  assert.equal(ed.toWorld().name, 'Mill Creek');
});

test('cell lines touch at every step and match the schema', async () => {
  const { cellLine } = await edit();
  const { distance } = await import('../web/workspace/world-schema.js');
  for (const [a, b] of [[[0, 0], [5, 0]], [[0, 0], [0, 4]], [[-3, 2], [4, -3]], [[1, 1], [1, 1]]]) {
    const line = cellLine(a, b);
    assert.deepEqual(line[0], a);
    assert.deepEqual(line.at(-1), b);
    line.slice(1).forEach((cell, i) => assert.equal(distance(line[i], cell), 1));
  }
});

test('lines are one undo step, need ground, and erase removes them', async () => {
  const { createEditor, lawn, cellLine } = await edit();
  const ed = createEditor(lawn('t', 7, 5));
  const run = cellLine([-2, 0], [2, 0]);
  assert.ok(ed.line('fence', run));
  assert.equal(ed.paths.size, 1);
  assert.equal(ed.line('moat', run), false);
  assert.equal(ed.line('hedge', [[0, 0]]), false);
  assert.equal(ed.line('hedge', cellLine([0, 0], [20, 0])), false, 'no ground beyond the lawn');
  ed.undo();
  assert.equal(ed.paths.size, 0);
  ed.redo();
  ed.erase([[0, 0]]);
  assert.equal(ed.paths.size, 0, 'erase takes the line');
  assert.ok(ed.cells.has('0,0'));
  ed.undo();
  assert.equal(ed.toWorld().paths.length, 1);
});

test('lines survive a save and reload, and erasing ground drops lines over it', async () => {
  const { createEditor, lawn, cellLine } = await edit();
  const { listAssets } = await tools();
  const ed = createEditor(lawn('t', 7, 5));
  ed.line('path', cellLine([-2, 1], [2, 1]));
  ed.line('fence', cellLine([-2, 0], [2, 0]));
  const world = ed.toWorld();
  assert.deepEqual(ed.check(new Set(listAssets().keys())), []);
  assert.deepEqual(createEditor(JSON.parse(JSON.stringify(world))).toWorld(), world);
  ed.erase([[0, 0]]);
  ed.erase([[0, 0]]);
  assert.equal(ed.cells.has('0,0'), false);
  assert.equal(ed.paths.size, 1, 'only the path row is left');
});

test('fence arms join along a run and ends run straight on', async () => {
  const { pieces, cellLine, beside, sideToward } = await edit();
  assert.equal(sideToward([0, 0], beside([0, 0], 4)), 4);
  const run = cellLine([0, 0], [3, 0]);
  const arms = pieces('fence', run);
  assert.deepEqual(arms.filter(a => a.cell[0] === 1).map(a => a.side).sort(), [0, 3], 'a middle cell joins both ways');
  assert.deepEqual(arms.filter(a => a.cell[0] === 0).map(a => a.side).sort(), [0, 3], 'an end runs straight on');
  assert.equal(pieces('hedge', run).length, 4);
  assert.deepEqual(pieces('path', run), []);
});
