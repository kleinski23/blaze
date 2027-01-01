const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.join(__dirname, '..');
const catalog = JSON.parse(fs.readFileSync(path.join(root, 'assets/farm/store/catalog.json'), 'utf8'));
const load = () => import('../assets/farm/ui/store-rules.js');

test('the marketplace atlas maps every catalogue item to a distinct cell', () => {
  const atlas = JSON.parse(fs.readFileSync(path.join(root, 'assets/farm/store/items-atlas.json'), 'utf8'));
  assert.equal(atlas.columns, 8);
  assert.equal(atlas.rows, 8);
  assert.equal(atlas.width, atlas.height);
  assert.deepEqual(Object.keys(atlas.items).sort(), catalog.items.map(item => item.id).sort());
  const cells = Object.values(atlas.items);
  assert.equal(new Set(cells).size, catalog.items.length);
  assert(cells.every(cell => Number.isInteger(cell) && cell >= 0 && cell < 64));
  assert.equal(64 - cells.length, 9);
  assert(fs.existsSync(path.join(root, 'assets/farm/store', atlas.image)));
});

test('national football kits pair with boots, take dyes and survive save loading', async () => {
  const { newState, buy, wear, dye, look, readState } = await load();
  assert.equal(catalog.sets.football, 'Football');
  for (const nation of ['france', 'brazil', 'argentina']) {
    const kit = catalog.items.find(item => item.id === `${nation}-kit`);
    const boots = catalog.items.find(item => item.id === `${nation}-cleats`);
    assert.equal(kit.set, 'football');
    assert.equal(boots.set, 'football');
    let state = { ...newState(), embers: 1000 };
    state = buy(buy(state, catalog, kit.id), catalog, boots.id);
    state = wear(wear(state, catalog, kit.id), catalog, boots.id);
    state = dye(state, catalog, kit.id, { top: catalog.dyes.Plum });
    const dressed = look(state, catalog);
    assert.equal(state.worn.outfit, kit.id);
    assert.equal(state.worn.shoes, boots.id);
    for (const part of kit.parts) assert.equal(dressed.wear[part].top, catalog.dyes.Plum);
    assert.deepEqual(dressed.wear['shoes.cleats'], boots.colors);
    for (const old of ['top.shirt', 'top.vest', 'bottom.trousers', 'shoes.boots']) assert(dressed.hide.includes(old));
    const loaded = readState(JSON.parse(JSON.stringify(state)), catalog);
    assert.deepEqual(look(loaded, catalog), dressed);
  }
});

test('every football clothing part is exported with a skin in the wearable wardrobe', async () => {
  const { readGlbInventory } = await import('../web/workspace/glb-file.js');
  const file = fs.readFileSync(path.join(root, 'assets/farm/store/wardrobe.glb'));
  const model = await readGlbInventory(new Blob([file]));
  for (const item of catalog.items.filter(item => item.set === 'football')) {
    for (const part of item.parts) {
      const node = model.nodes.find(node => node.name === part);
      assert(node && Number.isInteger(node.mesh) && Number.isInteger(node.skin), `${item.id}: ${part} must be wearable`);
    }
  }
});

/** The same numbers every run. */
function seeded(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

test('the catalogue is whole: odds, slots, prices, ids', async () => {
  const { RARITIES } = await load();
  assert.deepEqual(Object.keys(catalog.rarities), RARITIES);
  assert.equal(RARITIES.reduce((sum, key) => sum + catalog.rarities[key].odds, 0), 100);
  assert.equal(new Set(catalog.items.map(item => item.id)).size, catalog.items.length);
  for (const key of RARITIES) assert.ok(catalog.items.some(item => item.rarity === key), key);
  for (const item of catalog.items) {
    assert.ok(catalog.slots[item.slot], item.id);
    assert.ok(catalog.rarities[item.rarity], item.id);
    assert.ok(!item.set || catalog.sets[item.set], item.id);
    assert.ok(Object.values(item.colors).every(code => /^#[0-9a-f]{6}$/.test(code)), item.id);
    assert.ok(Object.keys(item.areas).length && Object.keys(item.areas).every(area => item.colors[area]), item.id);
    const has = name => assert.ok(fs.existsSync(path.join(root, `assets/farm/store/${name}.webp`)), name);
    has(`${item.id}-dye`);
    assert.ok(!item.prints || item.prints.every(area => item.areas[area]), item.id);
    if (item.prints) has(`${item.id}-print`);
    assert.equal(item.upgrades?.length ?? 0, item.rarity === 'legendary' ? catalog.designs.length - 1 : 0, item.id);
    for (const [i, more] of (item.upgrades ?? []).entries()) {
      const name = `${item.id}-${catalog.designs[i + 1].id}`;
      has(name);
      has(`${name}-dye`);
      if (item.prints && more.parts) has(`${name}-print`);
    }
  }
  for (const id of Object.keys(catalog.prints)) assert.ok(fs.existsSync(path.join(root, `assets/farm/store/prints/${id}.png`)), id);
  assert.ok(Object.values(catalog.dyes).every(code => /^#[0-9a-f]{6}$/.test(code)));
});

test('a capsule is paid for, and none opens without the coins', async () => {
  const { newState, pull, Refusal } = await load();
  const one = pull({ ...newState(), embers: 150 }, catalog, 1, seeded(1));
  assert.equal(one.state.embers, 50);
  assert.equal(one.drops.length, 1);
  assert.deepEqual(one.state.owned, [one.drops[0].id]);
  const ten = pull({ ...newState(), embers: 900 }, catalog, 10, seeded(1));
  assert.equal(ten.state.embers, 0);
  assert.equal(ten.drops.length, 10);
  assert.throws(() => pull(one.state, catalog, 1), Refusal);
  assert.throws(() => pull({ ...newState(), embers: 9999 }, catalog, 3), Refusal);
});

test('the guarantees hold on the unluckiest rolls', async () => {
  const { newState, pull } = await load();
  let state = { ...newState(), embers: 1e6 };
  const rarities = [];
  for (let i = 0; i < 120; i++) {
    const opened = pull(state, catalog, 1, () => 0);
    state = opened.state;
    rarities.push(opened.drops[0].rarity);
  }
  assert.equal(rarities.indexOf('legendary'), 59);
  assert.equal(rarities.lastIndexOf('legendary'), 119);
  for (let i = 0; i + 10 <= rarities.length; i++) {
    assert.ok(rarities.slice(i, i + 10).some(rarity => rarity !== 'common'), `capsules ${i + 1} to ${i + 10}`);
  }
});

test('ordinary capsules follow the published odds', async () => {
  const { newState, pull, RARITIES } = await load();
  const random = seeded(7);
  const seen = Object.fromEntries(RARITIES.map(key => [key, 0]));
  const runs = 40000;
  for (let i = 0; i < runs; i++) seen[pull({ ...newState(), embers: 100 }, catalog, 1, random).drops[0].rarity]++;
  for (const key of RARITIES) {
    const p = catalog.rarities[key].odds / 100;
    assert.ok(Math.abs(seen[key] / runs - p) < 4 * Math.sqrt(p * (1 - p) / runs), `${key}: ${seen[key] / runs}`);
  }
});

test('a repeat turns into threads, and threads buy what is missing', async () => {
  const { newState, pull, buy, Refusal } = await load();
  const owned = catalog.items.map(item => item.id);
  const { state, drops } = pull({ ...newState(), embers: 100, owned }, catalog, 1, seeded(3));
  assert.ok(drops[0].again);
  assert.equal(state.threads, catalog.rarities[drops[0].rarity].refund);
  assert.equal(state.owned.length, owned.length);
  const bought = buy({ ...newState(), threads: 60 }, catalog, 'harbor-beanie', 'threads');
  assert.equal(bought.threads, 0);
  assert.throws(() => buy({ ...bought, threads: 60 }, catalog, 'harbor-beanie', 'threads'), Refusal);
  assert.throws(() => buy(newState(), catalog, 'harbor-beanie'), Refusal);
  assert.throws(() => buy({ ...newState(), embers: 9999 }, catalog, 'nothing'), Refusal);
});

test('one item a slot; a covering hat changes the hair', async () => {
  const { newState, wear, look, Refusal } = await load();
  let state = { ...newState(), owned: ['harbor-beanie', 'daisy-chain', 'moonlit-gown'] };
  assert.deepEqual(look(state, catalog), { hide: [], wear: {} });
  state = wear(wear(state, catalog, 'harbor-beanie'), catalog, 'moonlit-gown');
  let made = look(state, catalog);
  assert.deepEqual(made.hide, ['bottom.trousers', 'hair.swept', 'top.shirt', 'top.vest']);
  assert.deepEqual(Object.keys(made.wear).sort(), ['hair.cropped', 'hat.beanie', 'top.moondress']);
  state = wear(state, catalog, 'daisy-chain');
  made = look(state, catalog);
  assert.ok(!made.hide.includes('hair.swept'));
  assert.ok(!made.wear['hat.beanie']);
  assert.deepEqual(wear(state, catalog, 'daisy-chain').worn, { outfit: 'moonlit-gown' });
  assert.throws(() => wear(state, catalog, 'mesa-hat'), Refusal);
});

test('a back item goes with an extra, puts the satchel away, and stays on after moving slot', async () => {
  const { newState, readState, wear, look } = await load();
  let state = { ...newState(), owned: ['campfire-guitar', 'cinder-scarf', 'emberwing'], worn: { extra: 'campfire-guitar' } };
  // The guitar was an extra until there was a slot for backs.
  state = readState(state, catalog);
  assert.deepEqual(state.worn, { back: 'campfire-guitar' });
  state = wear(wear(state, catalog, 'cinder-scarf'), catalog, 'emberwing');
  assert.deepEqual(state.worn, { back: 'emberwing', extra: 'cinder-scarf' });
  const made = look(state, catalog);
  assert.deepEqual(made.hide, ['extra.satchel']);
  assert.deepEqual(Object.keys(made.wear).sort(), ['back.ember', 'extra.scarf']);
});

test('damaged saves are refused and good ones survive', async () => {
  const { newState, readState } = await load();
  for (const bad of [null, [], {}, { version: 2 }, { ...newState(), embers: -1 }, { ...newState(), embers: 1.5 },
    { ...newState(), threads: '9' }, { ...newState(), owned: [1] }, { ...newState(), worn: null }]) {
    assert.equal(readState(bad, catalog), null, JSON.stringify(bad));
  }
  const good = { ...newState(), embers: 5, owned: ['mesa-hat', 'retired-item'], worn: { hat: 'mesa-hat', face: 'mesa-hat', shoes: 'puddle-wellies' } };
  const read = readState(JSON.parse(JSON.stringify(good)), catalog);
  assert.deepEqual(read.worn, { hat: 'mesa-hat' });
  assert.deepEqual(read.owned, good.owned);
  assert.equal(read.embers, 5);
});

test('owned clothes can be dyed, part by part, and go back to their first colours', async () => {
  const { newState, readState, wear, look, dye, Refusal } = await load();
  const { Ember: ember, Pine: pine } = catalog.dyes;
  const first = { ...newState(), owned: ['harbor-beanie', 'aurora-coat'] };
  const beanie = catalog.items.find(item => item.id === 'harbor-beanie');
  let state = dye(wear(first, catalog, 'harbor-beanie'), catalog, 'harbor-beanie', { hat: ember, band: beanie.colors.band });
  assert.deepEqual(state.dyes, { 'harbor-beanie': { hat: ember } });
  assert.deepEqual(look(state, catalog).wear['hat.beanie'], { ...beanie.colors, hat: ember });
  assert.deepEqual(readState(JSON.parse(JSON.stringify(state)), catalog), state);
  assert.equal(state.embers + state.threads, 0);
  state = dye(state, catalog, 'harbor-beanie', { band: pine });
  assert.deepEqual(state.dyes, { 'harbor-beanie': { band: pine } });
  assert.deepEqual(dye(state, catalog, 'harbor-beanie', beanie.colors).dyes, {});
  // Only a legendary takes any colour at all.
  assert.throws(() => dye(state, catalog, 'harbor-beanie', { hat: '#123456' }), Refusal);
  assert.equal(dye(state, catalog, 'aurora-coat', { accent: '#123456' }).dyes['aurora-coat'].accent, '#123456');
  assert.throws(() => dye(state, catalog, 'aurora-coat', { accent: 'red' }), Refusal);
  assert.throws(() => dye(state, catalog, 'harbor-beanie', { ink: ember }), Refusal);
  assert.throws(() => dye(state, catalog, 'mesa-hat', { hat: ember }), Refusal);
});

test('prints go on the cloth that takes them, in any dye, and come off again', async () => {
  const { newState, readState, wear, look, print, Refusal } = await load();
  const { Snow: snow } = catalog.dyes;
  const first = wear({ ...newState(), owned: ['snowdrift-puffer', 'aurora-coat', 'ledger-specs'] }, catalog, 'snowdrift-puffer');
  let state = print(first, catalog, 'snowdrift-puffer', { accent: { print: 'stars', color: snow }, bottom: null });
  assert.deepEqual(state.prints, { 'snowdrift-puffer': { accent: { print: 'stars', color: snow } } });
  const made = look(state, catalog);
  assert.deepEqual(made.prints['top.puffer'], { accent: { print: 'stars', color: snow } });
  assert.deepEqual(readState(JSON.parse(JSON.stringify(state)), catalog), state);
  assert.deepEqual(print(state, catalog, 'snowdrift-puffer', {}), first);
  assert.ok(!('prints' in look(first, catalog)));
  assert.throws(() => print(state, catalog, 'snowdrift-puffer', { trim: { print: 'stars', color: snow } }), Refusal);
  assert.throws(() => print(state, catalog, 'snowdrift-puffer', { accent: { print: 'toString', color: snow } }), Refusal);
  assert.throws(() => print(state, catalog, 'snowdrift-puffer', { accent: { print: 'stars', color: '#123456' } }), Refusal);
  assert.throws(() => print(state, catalog, 'ledger-specs', { liner: { print: 'stars', color: snow } }), Refusal);
  assert.throws(() => print(state, catalog, 'moonlit-gown', { top: { print: 'stars', color: snow } }), Refusal);
  state = print(state, catalog, 'aurora-coat', { accent: { print: 'moons', color: '#123456' } });
  assert.equal(state.prints['aurora-coat'].accent.color, '#123456');
});

test('a legendary is upgraded one design at a time, and can go back', async () => {
  const { newState, readState, wear, look, upgrade, design, designOf, Refusal } = await load();
  const [, kindled, radiant] = catalog.designs.map(({ threads }) => threads);
  const coat = catalog.items.find(item => item.id === 'aurora-coat');
  let state = wear({ ...newState(), threads: kindled + radiant - 1, owned: ['aurora-coat', 'mesa-hat'] }, catalog, 'aurora-coat');
  assert.ok(!('glow' in look(state, catalog)));
  assert.throws(() => design(state, catalog, 'aurora-coat', 1), Refusal);
  state = upgrade(state, catalog, 'aurora-coat');
  assert.equal(state.threads, radiant - 1);
  assert.deepEqual(look(state, catalog).glow['top.auroracoat'], coat.upgrades[0].glow);
  assert.throws(() => upgrade(state, catalog, 'aurora-coat'), Refusal);
  state = upgrade({ ...state, threads: radiant }, catalog, 'aurora-coat');
  assert.equal(state.threads, 0);
  assert.ok(look(state, catalog).wear['plus.aurora']);
  assert.deepEqual(readState(JSON.parse(JSON.stringify(state)), catalog), state);
  assert.throws(() => upgrade({ ...state, threads: 9999 }, catalog, 'aurora-coat'), Refusal);
  assert.throws(() => upgrade({ ...state, threads: 9999 }, catalog, 'mesa-hat'), Refusal);
  assert.throws(() => upgrade({ ...state, threads: 9999 }, catalog, 'moonlit-gown'), Refusal);
  state = design(state, catalog, 'aurora-coat', 0);
  assert.deepEqual(designOf(state, coat), { owned: 2, on: 0 });
  assert.ok(!look(state, catalog).wear['plus.aurora']);
});

test('saves from before prints and upgrades still open, and damaged ones are refused', async () => {
  const { newState, readState } = await load();
  const { prints, designs, ...old } = { ...newState(), embers: 7, owned: ['mesa-hat'] };
  assert.deepEqual(readState(old, catalog), { ...newState(), embers: 7, owned: ['mesa-hat'] });
  for (const bad of [[], 'stars', { 'mesa-hat': null }, { 'mesa-hat': { hat: 'stars' } }, { 'mesa-hat': { hat: { print: 'stars', color: 'red' } } }]) {
    assert.equal(readState({ ...old, prints: bad }, catalog), null, JSON.stringify(bad));
  }
  for (const bad of [[], { 'aurora-coat': 2 }, { 'aurora-coat': { owned: 1, on: 2 } }, { 'aurora-coat': { owned: -1, on: -1 } }]) {
    assert.equal(readState({ ...old, designs: bad }, catalog), null, JSON.stringify(bad));
  }
});

test('a save from before dyes still opens, and a damaged one is refused', async () => {
  const { newState, readState } = await load();
  const { dyes, ...old } = { ...newState(), embers: 7, owned: ['mesa-hat'] };
  assert.deepEqual(readState(old, catalog).dyes, {});
  assert.equal(readState(old, catalog).embers, 7);
  for (const bad of [[], 'red', { 'mesa-hat': null }, { 'mesa-hat': { hat: 'red' } }]) {
    assert.equal(readState({ ...old, dyes: bad }, catalog), null, JSON.stringify(bad));
  }
  // A part that can no longer be dyed is left alone.
  const { colorsOf } = await load();
  const hat = catalog.items.find(item => item.id === 'mesa-hat');
  assert.deepEqual(colorsOf({ dyes: { 'mesa-hat': { gone: '#ffffff' } } }, hat), hat.colors);
});
