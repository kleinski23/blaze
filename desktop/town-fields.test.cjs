const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const models = new Set(JSON.parse(fs.readFileSync('web/workspace/town-assets.json', 'utf8')).map(a => a.id));
const town = () => JSON.parse(fs.readFileSync('assets/farm/town.json', 'utf8'));

test('planting zones move, resize, duplicate, save and undo', async () => {
  const { createTownEditor } = await import('../web/workspace/town-edit.js');
  const { validateTown } = await import('../web/workspace/town-schema.js');
  const ed = createTownEditor(town());
  assert.equal(ed.town.fields.length, 2);
  const ref = ed.addField(-35, 12);
  ed.move(ref, -40, 15);
  ed.set(ref, { width: 30, depth: 20 });
  const copy = ed.duplicate(ref);
  assert.equal(ed.get(copy).width, 30);
  ed.remove(ref);
  ed.undo();
  assert.equal(ed.get(ref).depth, 20);
  assert.deepEqual(validateTown(ed.toTown(), models), []);
  const restored = createTownEditor(JSON.parse(JSON.stringify(ed.toTown())));
  assert.deepEqual(restored.town.fields, ed.town.fields);
  restored.set(ref, { width: NaN });
  assert.match(validateTown(restored.toTown(), models).join(' '), /fields/);
});

test('explicit empty zones stay empty; retired models remove in one undo step', async () => {
  const { createTownEditor } = await import('../web/workspace/town-edit.js');
  const data = town();
  data.fields = [];
  data.objects = [{ model: 'yard/hedge-1x3', at: [-50, 10] }, { model: 'oak-tree', at: [-51, 10] }, { model: 'apple-tree', at: [-52, 10] }];
  const ed = createTownEditor(data);
  assert.deepEqual(ed.town.fields, []);
  ed.removeRetired();
  assert.deepEqual(ed.town.objects.map(o => o.model), ['apple-tree']);
  ed.undo();
  assert.equal(ed.town.objects.length, 3);
});

test('planting zones survive replacing the town side of the valley', async () => {
  const { layOut } = await import('../web/workspace/town-parts.js');
  const templates = JSON.parse(fs.readFileSync('web/workspace/town-templates.json', 'utf8'));
  const data = town();
  data.fields = [{ at: [-15, 18], width: 10, depth: 8 }];
  assert.deepEqual(layOut(data, 'town', templates.towns[0].part, templates).fields, data.fields);
});
