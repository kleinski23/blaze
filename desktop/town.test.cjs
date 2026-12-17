const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const town = () => JSON.parse(fs.readFileSync(path.join(__dirname, '../assets/farm/town.json'), 'utf8'));
const tools = () => import('../scripts/world.mjs');
const schema = () => import('../web/workspace/town-schema.js');
const edit = () => import('../web/workspace/town-edit.js');
const problems = async change => {
  const { townAssets } = await tools();
  const { validateTown } = await schema();
  const data = town();
  change(data);
  return validateTown(data, new Set(townAssets().map(a => a.id)));
};

test('the built-in town is valid and has all 18 buildings', async () => {
  assert.deepEqual(await problems(() => {}), []);
  assert.equal(town().buildings.length, 18);
});

test('every model the town can show exists and is named and grouped', async () => {
  const { townAssets } = await tools();
  const all = townAssets();
  assert.ok(all.length > 200);
  for (const group of ['Town buildings', 'Shops', 'Decor', 'Boats', 'Structures', 'Yard', 'Flora', 'SDF props', 'World', 'Farm']) {
    assert.ok(all.some(a => a.group === group), group);
  }
  for (const a of all) assert.ok(fs.existsSync(path.join(__dirname, '../assets/farm', a.id + '.glb')), a.id);
  assert.equal(all.find(a => a.id === 'upgrades/shop-bloom').name, 'Florist with floral garlands');
  assert.ok(all.some(a => a.id === 'upgrades/boat-a1' && a.group === 'Boats'));
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(__dirname, '../web/workspace/town-assets.json'), 'utf8')), all, 'run: node scripts/world.mjs export-town-assets');
});

test('bad towns are named, not accepted', async () => {
  assert.match((await problems(t => { t.version = 2; }))[0], /^version/);
  assert.match((await problems(t => { t.buildings[0].model = 'ufo'; }))[0], /buildings\[0\].*ufo/);
  assert.match((await problems(t => { t.buildings[0].entry = 9; }))[0], /door|entry/);
  assert.match((await problems(t => { t.buildings[1].at = [0]; }))[0], /at must/);
  assert.match((await problems(t => { t.objects = [{ model: 'upgrades/shop-bloom', at: [1, 1], scale: 50 }]; }))[0], /scale/);
  assert.match((await problems(t => { t.objects = [{ model: 'nope', at: [1, 1] }]; }))[0], /unknown model/);
  assert.match((await problems(t => { t.buildings[1].sign = t.buildings[0].sign; }))[0], /share the sign key/);
  assert.match((await problems(t => { delete t.fountain; }))[0], /fountain/);
  assert.deepEqual(await problems(t => { t.mood = 'dusk'; t.objects = [{ model: 'upgrades/boat-a1', at: [3, 50], rot: 45 }]; }), []);
});

test('moves, additions and removals undo and redo; a drag is one step', async () => {
  const { createTownEditor } = await edit();
  const ed = createTownEditor(town());
  const start = JSON.stringify(ed.toTown());
  ed.begin();
  ed.move({ list: 'buildings', index: 0 }, -21.1, 31.3, 0.25);
  ed.move({ list: 'buildings', index: 0 }, -22.1, 32.4, 0.25);
  ed.end();
  assert.deepEqual(ed.get({ list: 'buildings', index: 0 }).at, [-22, 32.5]);
  const shop = ed.addObject('upgrades/shop-bloom', 5, 36, 90);
  const house = ed.addBuilding('town/inn'.replace('town/', ''), 4, 31);
  assert.equal(ed.get(house).sign, 'town/inn/4/31');
  assert.equal(ed.addBuilding('inn', 4, 31) && ed.get({ list: 'buildings', index: 19 }).sign, 'town/inn/4/31/2', 'sign keys stay unique');
  ed.remove(shop);
  assert.equal(ed.toTown().objects.length, 0);
  assert.equal(ed.remove({ list: 'fountain' }), false, 'the fountain stays');
  while (ed.canUndo) ed.undo();
  assert.equal(JSON.stringify(ed.toTown()), start);
  assert.equal(ed.canUndo, false);
  ed.redo();
  assert.deepEqual(ed.get({ list: 'buildings', index: 0 }).at, [-22, 32.5], 'the drag redid as one step');
});

test('an edited town still validates and duplicates carry their door', async () => {
  const { createTownEditor } = await edit();
  const { validateTown } = await schema();
  const { townAssets } = await tools();
  const ed = createTownEditor(town());
  ed.move({ list: 'fountain' }, -9.5, 34);
  ed.set({ list: 'buildings', index: 0 }, { half_width: 2.2, entry: -0.6 });
  const copyOf = ed.duplicate({ list: 'buildings', index: 0 }, 0, 9);
  assert.equal(ed.get(copyOf).entry, -0.6);
  ed.addObject('upgrades/boat-a2', 8, 55, 30, 1.2);
  assert.deepEqual(validateTown(ed.toTown(), new Set(townAssets().map(a => a.id))), []);
});

test('publishing writes a valid town, keeps the old one, and refuses a bad one', async () => {
  const os = require('node:os');
  const { publishTown } = require('./town-file.cjs');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'town-'));
  fs.cpSync(path.join(__dirname, '../web/workspace'), path.join(dir, 'web/workspace'), { recursive: true });
  fs.mkdirSync(path.join(dir, 'assets/farm'), { recursive: true });
  fs.copyFileSync(path.join(__dirname, '../assets/farm/town.json'), path.join(dir, 'assets/farm/town.json'));
  const edited = town();
  edited.buildings[0].at = [-21, 31];
  await publishTown(edited, dir);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.json'), 'utf8')).buildings[0].at, [-21, 31]);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.previous.json'), 'utf8')).buildings[0].at, [-20, 31]);
  edited.buildings[0].model = 'ufo';
  await assert.rejects(publishTown(edited, dir), /unknown model/);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.json'), 'utf8')).buildings[0].model, 'cabin');
});

test('trees, paths and lanterns are part of the town, validated and editable', async () => {
  const { createTownEditor } = await edit();
  assert.deepEqual([town().trees.length, town().paths.length, town().lanterns.length], [36, 25, 28]);
  assert.deepEqual(await problems(t => { t.trees[0][4] = 5; }), ['trees[0]: size must be above 0 and kind 0 or 1']);
  assert.match((await problems(t => { t.paths[0] = [[0, 0]]; }))[0], /paths\[0\].*2 to/);
  assert.match((await problems(t => { t.lanterns[1] = [1]; }))[0], /lanterns\[1\]/);
  const ed = createTownEditor(town());
  const start = JSON.stringify(ed.toTown());
  const tree = ed.addTree(3.3, 30, 1.1, 0.5, 1);
  ed.move(tree, 4, 31, 0.25);
  assert.deepEqual(ed.at(tree), [4, 31]);
  ed.set(tree, { size: 1.4 });
  assert.equal(ed.get(tree)[2], 1.4);
  const lamp = ed.addLantern(1, 2);
  const path = ed.addPath([0, 0], [1, 0]);
  ed.extendPath(path.index, 2, 0);
  ed.move({ list: 'paths', index: path.index, point: 0 }, 0.5, 0.5);
  assert.equal(ed.get({ list: 'paths', index: path.index }).length, 3);
  ed.remove({ list: 'paths', index: path.index, point: 1 });
  ed.remove({ list: 'paths', index: path.index, point: 1 });
  assert.equal(ed.get({ list: 'paths', index: path.index }), undefined, 'a path cannot go below two points');
  ed.move({ list: 'paths', index: 0 }, -5, -5);
  ed.remove(lamp);
  const { validateTown } = await schema();
  const { townAssets } = await tools();
  assert.deepEqual(validateTown(ed.toTown(), new Set(townAssets().map(a => a.id))), []);
  while (ed.canUndo) ed.undo();
  assert.equal(JSON.stringify(ed.toTown()), start);
});

test('an object can block walking, within limits', async () => {
  assert.deepEqual(await problems(t => { t.objects = [{ model: 'upgrades/shop-bloom', at: [1, 1], solid: 1.2 }]; }), []);
  assert.match((await problems(t => { t.objects = [{ model: 'upgrades/shop-bloom', at: [1, 1], solid: 9 }]; }))[0], /solid/);
});

test('objects can be lifted and a copy keeps height and blocking', async () => {
  const { createTownEditor } = await edit();
  assert.deepEqual(await problems(t => { t.objects = [{ model: 'sailboat', at: [1, 1], y: -0.5 }]; }), []);
  assert.match((await problems(t => { t.objects = [{ model: 'sailboat', at: [1, 1], y: 99 }]; }))[0], /y must/);
  const ed = createTownEditor(town());
  const boat = ed.addObject('sailboat', 1, 1);
  ed.set(boat, { y: -0.5, solid: 1.2 });
  const copy = ed.duplicate(boat);
  assert.deepEqual([ed.get(copy).y, ed.get(copy).solid], [-0.5, 1.2]);
});

test('the farm structures are part of the town and can be moved', async () => {
  const { createTownEditor } = await edit();
  assert.deepEqual(town().structures, { farmhouse: [-4.8, -11.2], stand: [2.4, -5.4], tower: [-24.6, 13.5], coop: [-10.95, -15.2], lighthouse: [-10, -25], campfire: [-4.8, -5.7], dock: [6.9, -25], greenhouse: [-11.4, -2.4], nursery: [-17.4, -7.4], shed: [-10.4, -9.8], terrace: [-21.2, 1.4], tower_turn: -0.25 });
  assert.match((await problems(t => { t.structures.barn = [0, 0]; }))[0], /structures\.barn/);
  assert.match((await problems(t => { t.structures.coop = [0]; }))[0], /structures\.coop/);
  const ed = createTownEditor({ ...town(), structures: undefined });
  assert.deepEqual(ed.toTown().structures.farmhouse, [-4.8, -11.2], 'a town without them keeps the originals');
  const house = { list: 'structures', key: 'farmhouse' };
  ed.move(house, -6.1, -9, 0.25);
  assert.deepEqual(ed.at(house), [-6, -9]);
  ed.set({ list: 'structures', key: 'tower' }, { turn: 1 });
  assert.equal(ed.toTown().structures.tower_turn, 1);
  assert.equal(ed.remove(house), false);
  assert.equal(ed.duplicate(house), undefined);
  ed.undo(); ed.undo();
  assert.deepEqual(ed.at(house), [-4.8, -11.2]);
});

test('recovery points keep the newest versions, skip repeats and survive a full store', async () => {
  const { createHistory, MAX } = await import('../web/workspace/town-history.js');
  const store = new Map();
  const storage = { getItem: k => store.get(k) ?? null, setItem: (k, v) => { if (v.length > 2000) throw new Error('full'); store.set(k, v); } };
  let clock = 1000;
  const history = createHistory(storage, () => clock++);
  const small = n => ({ buildings: [], objects: [], trees: [[n, 0, 1, 0, 0]], paths: [], lanterns: [] });
  assert.equal(history.snapshot(small(1), 'Start'), true);
  assert.equal(history.snapshot(small(1)), false, 'the same town is not stored twice');
  history.snapshot(small(2), 'Moved a tree');
  const [newest, oldest] = history.list();
  assert.equal(newest.label, 'Moved a tree');
  assert.deepEqual(history.get(oldest.id).trees[0][0], 1);
  assert.equal(newest.summary.trees, 1);
  for (let n = 3; n < 80; n++) history.snapshot(small(n));
  assert.ok(history.list().length <= MAX);
  assert.deepEqual(history.get(history.list()[0].id).trees[0][0], 79, 'a full store drops the oldest, not the newest');
  history.remove(history.list()[0].id);
  assert.deepEqual(history.get(history.list()[0].id).trees[0][0], 78);
  assert.deepEqual(createHistory({ getItem: () => 'not json', setItem() {} }).list(), []);
});
