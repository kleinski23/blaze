const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

// The original valley, so publishing a new town leaves these figures alone.
const town = () => JSON.parse(fs.readFileSync(path.join(__dirname, '../scripts/original-town.json'), 'utf8'));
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

test('the published town is valid', async () => {
  const published = JSON.parse(fs.readFileSync(path.join(__dirname, '../assets/farm/town.json'), 'utf8'));
  assert.deepEqual(await problems(data => { for (const key of Object.keys(data)) delete data[key]; Object.assign(data, published); }), []);
});

test('the original town is valid and has all 18 buildings', async () => {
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
  const objects = ed.toTown().objects.length;
  const shop = ed.addObject('upgrades/shop-bloom', 5, 36, 90);
  const house = ed.addBuilding('town/inn'.replace('town/', ''), 4, 31);
  assert.equal(ed.get(house).sign, 'town/inn/4/31');
  assert.equal(ed.addBuilding('inn', 4, 31) && ed.get({ list: 'buildings', index: 19 }).sign, 'town/inn/4/31/2', 'sign keys stay unique');
  ed.remove(shop);
  assert.equal(ed.toTown().objects.length, objects);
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
  fs.copyFileSync(path.join(__dirname, '../scripts/original-town.json'), path.join(dir, 'assets/farm/town.json'));
  const edited = town();
  edited.buildings[0].at = [-21, 31];
  await publishTown(edited, dir);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.json'), 'utf8')).buildings[0].at, [-21, 31]);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.previous.json'), 'utf8')).buildings[0].at, [-20, 31]);
  edited.buildings[0].model = 'ufo';
  await assert.rejects(publishTown(edited, dir), /unknown model/);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(dir, 'assets/farm/town.json'), 'utf8')).buildings[0].model, 'cabin');
});

test('the native game keeps its town in a file of its own, and a bad one is refused', async () => {
  const os = require('node:os');
  const { keepTown } = require('./town-file.cjs');
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'town-')), 'town.json');
  const edited = town();
  edited.fountain.at = [-9, 35];
  await keepTown(edited, file);
  assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), edited);
  await assert.rejects(keepTown({ ...edited, buildings: [{ ...edited.buildings[0], model: 'ufo' }] }, file), /unknown model/);
  assert.deepEqual(JSON.parse(fs.readFileSync(file, 'utf8')), edited);
});

test('the native Town editor is served its own files and nothing else', () => {
  const { servedFile } = require('./town-served.cjs');
  for (const page of ['/workspace/', '/workspace/town-editor.js', '/workspace/town-assets.json', '/assets/farm/town.json']) {
    assert.ok(fs.existsSync(servedFile(page)), page);
  }
  assert.match(servedFile('/workspace/vendor/three/three.module.js'), /three.build.three\.module\.js$/);
  for (const page of ['/', '/desktop/main.cjs', '/assets/../Cargo.toml', '/assets/%2e%2e%2fCargo.toml', '/assets/..%5CCargo.toml', '/%zz']) {
    assert.equal(servedFile(page), undefined, page);
  }
});

test('trees, paths and lanterns are part of the town, validated and editable', async () => {
  const { createTownEditor } = await edit();
  assert.deepEqual([town().trees.length, town().paths.length, town().lanterns.length], [36, 27, 28]);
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

test('a drawn road keeps its bends, joins roads close by and undoes in one step', async () => {
  const { createTownEditor, simplify, nearRoad } = await edit();
  const bend = Array.from({ length: 41 }, (_, i) => (i <= 20 ? [i / 2, Math.sin(i) * 0.05] : [10, (i - 20) / 2]));
  assert.deepEqual(simplify(bend, 0.3), [[0, 0], [10, bend[20][1]], [10, 10]]);
  const ed = createTownEditor({ ...town(), paths: [[[0, 0], [0, 10]]] });
  const road = ed.addRoad([[0.6, 5], [4, 5], [8, 5]]);
  assert.deepEqual(ed.get(road), [[0, 5], [8, 5]], 'it starts on the road it was drawn from');
  assert.equal(nearRoad(ed.town.paths, [3, 7]), undefined);
  assert.equal(ed.addRoad([[20, 20], [20.2, 20]]), undefined, 'a slip of the hand is no road');
  const wiggle = Array.from({ length: 400 }, (_, i) => [i / 4 - 50, Math.sin(i / 3) * 3 + 60]);
  assert.ok(ed.get(ed.addRoad(wiggle)).length <= 64);
  ed.undo();
  ed.move(road, 2, 6);
  assert.deepEqual(ed.get(road), [[2, 6], [10, 6]], 'a whole road moves together');
  ed.undo(); ed.undo();
  assert.equal(ed.canUndo, false);
});

test('roads have types, stay joined, bend, split and grow', async () => {
  const { createTownEditor, rub } = await edit();
  const { ROAD_KINDS } = await schema();
  const { SURFACES } = await import('../assets/farm/ui/town-map.js');
  assert.deepEqual(Object.keys(ROAD_KINDS).sort(), Object.keys(SURFACES).sort(), 'the valley map colours every type');
  const tiles = fs.readFileSync(path.join(__dirname, '../src/farm/paint.rs'), 'utf8');
  for (const [kind, [, picture]] of Object.entries(ROAD_KINDS)) {
    assert.match(tiles, new RegExp(`Self::${kind} => "ground-${picture}"`), kind);
    assert.ok(fs.existsSync(path.join(__dirname, `../assets/farm/ui/build/ground-${picture}.webp`)), picture);
  }
  assert.deepEqual(await problems(t => { t.paths.push({ kind: 'Cobble', points: [[0, 0], [3, 0]] }); }), []);
  assert.match((await problems(t => { t.paths[0] = { kind: 'Lava', points: [[0, 0], [3, 0]] }; }))[0], /paths\[0\].*Lava/);
  assert.match((await problems(t => { t.paths[0] = { kind: 'Brick' }; }))[0], /paths\[0\].*points/);
  const ed = createTownEditor({ ...town(), paths: [[[0, 0], [0, 10]], [[0, 10], [5, 10]]] });
  const first = { list: 'paths', index: 0 };
  ed.setKind(first, 'Brick');
  assert.equal(ed.kind(first), 'Brick');
  ed.move({ ...first, point: 1 }, 1, 12);
  assert.deepEqual(ed.get({ list: 'paths', index: 1 })[0], [1, 12], 'roads that meet move together');
  assert.deepEqual(ed.insertPoint(first, 0, 2, 5), { ...first, point: 1 });
  assert.deepEqual(ed.get(first), [[0, 0], [2, 5], [1, 12]]);
  ed.straighten(first);
  assert.deepEqual(ed.get(first), [[0, 0], [1, 12]]);
  ed.setKind(first, '');
  assert.ok(Array.isArray(ed.town.paths[0]), 'a country path is kept as bare points');
  const more = ed.addRoad([[5, 10], [9, 10], [9, 15]]);
  assert.deepEqual([more.index, ed.get(more).length], [1, 4], 'drawn on from its end, a road grows');
  assert.equal(ed.addRoad([[9, 15], [9, 20]], 'Slate').index, 2, 'another type is another road');
  assert.deepEqual(rub([[0, 0], [10, 0]], [5, 0], 1), [[[0, 0], [4, 0]], [[6, 0], [10, 0]]]);
  assert.equal(rub([[0, 0], [10, 0]], [5, 3], 1), undefined);
  const before = JSON.stringify(ed.toTown());
  ed.begin('erasing');
  ed.erase(9, 17, 0.8);
  ed.erase(9, 18, 0.8);
  ed.end();
  assert.equal(ed.undoLabel, 'erasing');
  assert.equal(ed.town.paths[2].kind, 'Slate', 'what is left keeps its type');
  ed.undo();
  assert.equal(JSON.stringify(ed.toTown()), before);
});

test('the land can be shaped, moved and removed, and undone', async () => {
  const { createTownEditor } = await edit();
  const { lift, across, featureAt } = await import('../web/workspace/town-land.js');
  const { land } = town();
  // The same spots as the test in src/world/relief.rs.
  assert.ok(lift(land, -24.6, -24.6) > 1.4);
  assert.ok(lift(land, -26.2, -8.6) < -0.6);
  assert.ok(lift(land, -28, -15.6) < -1.5);
  assert.equal(lift(land, -15, 10), 0, 'the beds stay level');
  assert.deepEqual(featureAt(land, -28, -15.6), { list: 'ravines', index: 0 });
  assert.deepEqual(featureAt(land, -24.6, -24.6), { list: 'plateaus', index: 0 });
  assert.equal(featureAt(land, 5, 5), undefined);
  assert.equal(across(land, [5, 5]), undefined);
  assert.match((await problems(t => { t.land.hills[0][3] = 40; }))[0], /land\.hills\[0\].*height/);
  assert.match((await problems(t => { t.land.ravines[0] = [[0, 0]]; }))[0], /land\.ravines\[0\]/);
  assert.deepEqual(await problems(t => { delete t.land; }), []);

  const ed = createTownEditor({ ...town(), land: undefined }, land);
  assert.deepEqual(ed.toTown().land, land, 'a town from before has the built-in land');
  const hill = ed.addHill(-40, 10);
  ed.set(hill, { radius: 6, height: 2 });
  assert.ok(Math.abs(lift(ed.town.land, -40, 10) - 2) < 0.01);
  ed.move(hill, -45, 10);
  assert.equal(lift(ed.town.land, -40, 10) < 1, true);
  const [x, z] = ed.at({ list: 'bridges', index: 0 });
  ed.move({ list: 'ravines', index: 0 }, -74, 2);
  assert.ok(Math.abs(ed.at({ list: 'bridges', index: 0 })[1] - z) > 1, 'a bridge goes with its ravine');
  ed.undo();
  assert.deepEqual(ed.at({ list: 'bridges', index: 0 }), [x, z]);
  ed.remove({ list: 'ravines', index: 0 });
  assert.deepEqual([ed.town.land.ravines, ed.town.land.bridges], [[], []], 'and is taken away with it');
  assert.ok(Math.abs(lift(ed.town.land, -28, -15.6)) < 0.05);
  while (ed.canUndo) ed.undo();
  assert.deepEqual(ed.toTown().land, land);
});

test('steps survive leaving the editor, but only for the same town', async () => {
  const { createTownEditor } = await edit();
  const ed = createTownEditor(town());
  ed.addLantern(1, 2);
  ed.replace({ ...town(), lanterns: [] }, 'opening a file');
  const steps = JSON.parse(JSON.stringify(ed.steps()));
  const again = createTownEditor(ed.toTown());
  assert.equal(again.resume(steps), true);
  assert.equal(again.undoLabel, 'opening a file');
  again.undo();
  assert.equal(again.town.lanterns.length, 29);
  assert.equal(createTownEditor(town()).resume(steps), false);
});

test('every template makes a finished valley with room about everything', async () => {
  const { templates, valleys, crowded, templatesFile } = await import('../scripts/town-templates.mjs');
  const { townAssets } = await tools();
  const { validateTown } = await schema();
  const models = new Set(townAssets().map(a => a.id));
  const all = JSON.parse(fs.readFileSync(templatesFile, 'utf8'));
  assert.deepEqual(all, JSON.parse(JSON.stringify(templates())), 'run: node scripts/town-templates.mjs');
  assert.ok(all.farms.length === 11);
  for (const { name, town } of valleys(all)) {
    assert.deepEqual(validateTown(town, models), [], name);
    assert.deepEqual(crowded(town), [], name);
    const has = model => town.buildings.some(b => b.model === model);
    for (const needed of ['general-store', 'goods', 'tool-house', 'hospital', 'bakery', 'pub', 'hall', 'church']) assert.ok(has(needed), `${name} has no ${needed}`);
    assert.ok(town.buildings.filter(b => ['cottage', 'cabin', 'townhouse', 'mayor'].includes(b.model)).length >= 5, `${name}: homes`);
    // Houses stand well apart: four metres and more of open ground between any two.
    town.buildings.forEach((b, i) => town.buildings.slice(i + 1).forEach(o => assert.ok(Math.hypot(b.at[0] - o.at[0], b.at[1] - o.at[1]) > 7.9, `${name}: ${b.model} ${b.at} and ${o.model} ${o.at}`)));
  }
  assert.match((await problems(t => { t.people = { Nia: [1, 2] }; }))[0], /people\.Nia/);
});

test('a template lays out its own part and leaves the rest', async () => {
  const { layOut, split, PARTS } = await import('../web/workspace/town-parts.js');
  const { templatesFile, valleys } = await import('../scripts/town-templates.mjs');
  const all = JSON.parse(fs.readFileSync(templatesFile, 'utf8'));
  const valley = valleys(all)[1].town;
  valley.objects.push({ model: 'yard/gazebo', at: [-30, 50] });
  const lists = { town: all.towns, countryside: all.countryside, farm: all.farms };
  for (const name of PARTS) for (const { id, part } of lists[name]) {
    const laid = layOut(valley, name, part, all);
    assert.deepEqual(split(laid, name), { ...split(valley, name), ...part }, id);
    for (const other of PARTS.filter(p => p !== name)) assert.deepEqual(split(laid, other), split(valley, other), `${id} changes the ${other}`);
  }
});

test('a new farmyard goes in beside the original town, and a new town takes its place', async () => {
  const { layOut } = await import('../web/workspace/town-parts.js');
  const { templatesFile } = await import('../scripts/town-templates.mjs');
  const { validateTown } = await schema();
  const { townAssets } = await tools();
  const models = new Set(townAssets().map(a => a.id));
  const all = JSON.parse(fs.readFileSync(templatesFile, 'utf8'));
  const court = all.farms.find(f => f.id === 'courtyard').part;
  const yard = layOut(town(), 'farm', court, all);
  assert.deepEqual(yard.buildings, town().buildings);
  assert.deepEqual(yard.fountain, town().fountain);
  assert.deepEqual(yard.structures, court.structures);
  const moved = layOut(yard, 'town', all.towns[1].part, all);
  assert.deepEqual(moved.buildings, all.towns[1].part.buildings);
  assert.deepEqual(moved.structures, court.structures);
  for (const result of [yard, moved]) assert.deepEqual(validateTown(result, models), []);
});

test('buildings turn by quarters', async () => {
  const { createTownEditor } = await edit();
  assert.deepEqual(await problems(t => { t.buildings[0].rot = 270; }), []);
  assert.match((await problems(t => { t.buildings[0].rot = 45; }))[0], /buildings\[0\].*rot/);
  const ed = createTownEditor(town());
  ed.set({ list: 'buildings', index: 0 }, { rot: 90 });
  assert.equal(ed.get(ed.duplicate({ list: 'buildings', index: 0 }, 6, 0)).rot, 90);
});

test('the valley map shows what stands in the town, back to front', async () => {
  const { standing, place } = await import('../assets/farm/ui/town-map.js');
  assert.deepEqual(place([0, 0]), [200, 160]);
  const all = standing(town());
  assert.ok(all.filter(t => t.width === 46).length === 18);
  assert.ok(all.every((t, i) => !i || t.y >= all[i - 1].y));
  for (const { href } of all) assert.ok(fs.existsSync(path.join(__dirname, '..', href)), href);
});

test('Stone Terrace is named beneath its shed wherever it stands', async () => {
  const { nameFarm, place, standing } = await import('../assets/farm/ui/town-map.js');
  const html = fs.readFileSync(path.join(__dirname, '../web/index.html'), 'utf8');
  const label = key => {
    const [, x, y] = html.match(new RegExp(`<text x="([-\\d]+)" y="([-\\d]+)" data-name-of="${key}">`));
    const at = { x, y };
    return { getAttribute: axis => at[axis], setAttribute: (axis, value) => { at[axis] = value; } };
  };
  const names = Object.fromEntries(['lighthouse', 'farmhouse', 'terrace'].map(key => [key, label(key)]));
  const moved = town();
  moved.structures.terrace = [-30, -16.5];
  nameFarm({ querySelector: query => names[query.match(/"(.+)"/)[1]] }, moved);
  const [x, y] = place(moved.structures.terrace);
  assert.ok(Math.abs(names.terrace.getAttribute('x') - x) < 1);
  assert.ok(names.terrace.getAttribute('y') > y && names.terrace.getAttribute('y') < y + 30);
  assert.ok(standing(moved).some(t => t.href.endsWith('/potting-shed.webp') && t.x === x));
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
  assert.deepEqual(town().structures, { farmhouse: [-4.8, -11.2], stand: [2.4, -5.4], tower: [-24.6, 13.5], coop: [-10.95, -15.2], lighthouse: [-10, -25], campfire: [-4.8, -5.7], dock: [14.9, -25], greenhouse: [-11.4, -2.4], nursery: [-17.4, -7.4], shed: [-10.4, -9.8], terrace: [-21.2, 1.4], tower_turn: -0.25 });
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
