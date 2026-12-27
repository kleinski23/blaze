const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.join(__dirname, '..');
const json = file => JSON.parse(fs.readFileSync(path.join(root, file), 'utf8'));
const creator = json('assets/farm/people/creator.json');
const catalog = json('assets/farm/store/catalog.json');
const cast = json('assets/farm/people/cast.json');
const load = () => import('../assets/farm/ui/farmer-rules.js');
const store = () => import('../assets/farm/ui/store-rules.js');

function nodes(file) {
  const data = fs.readFileSync(path.join(root, file));
  return new Set(JSON.parse(data.subarray(20, 20 + data.readUInt32LE(12)).toString()).nodes.map(node => node.name));
}

test('every choice has its parts in the game and its picture', () => {
  const held = new Set([...nodes('assets/farm/people/villagers.glb'), ...cast.player.parts]);
  const pitch = nodes('assets/farm/people/football.glb');
  for (const [kind, choices] of Object.entries(creator.options)) {
    assert.equal(new Set(choices.map(({ id }) => id)).size, choices.length, kind);
    for (const { id, parts, underHat } of choices) {
      for (const part of [...parts, ...(underHat ? [underHat] : [])]) assert.ok(held.has(part), part);
      if (parts.length) assert.ok(fs.existsSync(path.join(root, `assets/farm/people/creator/${kind}-${id}.webp`)), `${kind}-${id}`);
      if (!['top', 'bottom', 'shoes', 'bag'].includes(kind)) for (const part of parts) assert.ok(pitch.has(part), `${part} in football`);
    }
  }
});

test('the first farmer is a choice of its own, and needs nothing from the game', async () => {
  const { readFarmer, compose, headOf } = await load();
  assert.deepEqual(readFarmer(creator.default, creator), creator.default);
  assert.equal(compose(creator.default, creator), null);
  assert.equal(headOf(creator.default, creator), null);
  const worn = Object.entries(creator.options).flatMap(([kind, list]) => list.find(({ id }) => id === creator.default[kind]).parts);
  assert.deepEqual(worn.sort(), [...cast.player.parts].sort());
  const colors = { ...cast.colors, ...cast.player.colors };
  for (const [key, paint] of [['skin', 'skin'], ['hairColor', 'hair'], ['eyeColor', 'eyes'], ['topColor', 'top'], ['secondColor', 'accent'], ['bottomColor', 'bottom'], ['shoesColor', 'shoes']]) {
    assert.equal(creator.default[key], colors[paint], key);
  }
});

test('a damaged or older farmer keeps what can be kept', async () => {
  const { readFarmer } = await load();
  for (const saved of [null, 3, 'x', [], {}]) assert.deepEqual(readFarmer(saved, creator), creator.default);
  const read = readFarmer({ hair: 'locs', hairColor: 'red', skin: '#123456', build: 'giant', top: 'gone', eyes: 'cat', extra: 1 }, creator);
  assert.deepEqual(read, { ...creator.default, hair: 'locs', eyes: 'cat' });
});

test('a dress leaves no room for trousers', async () => {
  const { compose } = await load();
  const { cast } = compose({ ...creator.default, top: 'dress' }, creator);
  assert.ok(cast['top.dress'] && !Object.keys(cast).some(part => part.startsWith('bottom.')));
});

test('store clothes take the place of the made ones, and leave the farmer', async () => {
  const { compose } = await load();
  const { look, newState } = await store();
  const made = compose({ ...creator.default, hair: 'dreads', hairColor: '#2b2022', glasses: 'rounds', skin: '#6f4230' }, creator);
  const item = slot => catalog.items.find(one => one.slot === slot && (slot !== 'hat' || one.covers));
  const wearing = (...slots) => look({ ...newState(), worn: Object.fromEntries(slots.map(slot => [slot, item(slot).id])) }, catalog, made);
  const kinds = all => new Set(Object.keys(all.cast).map(part => part.split('.')[0]));
  assert.deepEqual(wearing().cast, made.cast);
  const all = wearing('hat', 'outfit', 'shoes', 'back', 'face');
  assert.deepEqual([...kinds(all)].filter(kind => ['top', 'bottom', 'shoes', 'extra', 'face'].includes(kind)), []);
  assert.ok(all.cast['hair.tucked'] && !all.cast['hair.dreads']);
  assert.equal(all.body.skin, '#6f4230');
  assert.deepEqual(all.hide, []);
  assert.ok(made.cast['hair.dreads'], 'the farmer they made is untouched');
});

test('anyone is somebody the page could have made', async () => {
  const { anyone, readFarmer, compose } = await load();
  for (let i = 0; i < 300; i++) {
    const farmer = anyone(creator);
    assert.deepEqual(readFarmer(farmer, creator), farmer);
    compose(farmer, creator);
  }
});
