const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const test = require('node:test');

test('each upgrade has a preview and a model the Library can open', async () => {
  const { upgrades } = await import('../web/workspace/asset-board.js');
  const { readGlbInventory } = await import('../web/workspace/glb-file.js');
  assert.equal(new Set(upgrades.map(([, id]) => id)).size, 122);
  const boats = upgrades.filter(([, id]) => id.startsWith('upgrades/boat-'));
  assert.deepEqual(boats.map(([, id]) => id), Array.from({ length: 9 }, (_, i) => 'upgrades/boat-a' + (i+1)));
  for (const series of ['a', 'b']) {
    const sheet = await fs.readFile(path.join(__dirname, '../web/workspace/concepts/boats-' + series + '.png'));
    assert.equal(sheet.readUInt32BE(), 0x89504e47);
  }
  const decor = upgrades.filter(([, id]) => id.startsWith('upgrades/decor-'));
  assert.equal(new Set(decor.map(([name]) => name)).size, 50);
  for (const group of ['flowers', 'pots', 'poster', 'neon', 'accents']) {
    assert.equal(decor.filter(([, id]) => id.startsWith('upgrades/decor-' + group + '-')).length, 10);
  }
  const shops = upgrades.filter(([, id]) => id.startsWith('upgrades/shop-'));
  assert.equal(shops.length, 30);
  assert.equal(new Set(shops.map(([name]) => name)).size, 30);
  assert.equal(upgrades.filter(([, , group]) => group.startsWith('Gothic')).length, 9);
  assert.equal(upgrades.filter(([, , group]) => group.startsWith('Steampunk')).length, 12);
  for (const [, id] of upgrades) {
    const model = await fs.readFile(path.join(__dirname, '../assets/farm', id + '.glb'));
    const preview = await fs.readFile(path.join(__dirname, '../web/workspace/concepts', id + '.png'));
    assert.equal(preview.readUInt32BE(), 0x89504e47);
    const inventory = await readGlbInventory(new Blob([model]));
    assert.ok(inventory.meshes.length > 0);
    if (id.startsWith('upgrades/boat-')) {
      const parts = new Set(inventory.materials.map(material => material.name));
      assert.ok(parts.has('Hull') && parts.has('Boat trim'), id);
      assert.ok(parts.has('Boat sail'), id);
    }
    // The boats and decorations are painted like the game's own models, without normal maps.
    if (!/^upgrades\/(boat|decor)-/.test(id)) assert.ok(inventory.materials.some(mat => mat.normalTexture), id);
    assert.ok((inventory.images ?? []).every(image => Number.isInteger(image.bufferView)), id);
    if (id.startsWith('upgrades/decor-neon-')) {
      assert.ok(inventory.materials.some(mat => mat.emissiveFactor?.some(value => value > 0)), id);
    }
    if (/\/(cloister|chapel)-/.test(id)) {
      const panes = inventory.materials.filter(mat => mat.name.startsWith('Stained glass'));
      assert.equal(panes.length, 5, id);
      assert.ok(panes.every(mat => mat.alphaMode === 'BLEND' && mat.doubleSided), id);
    }
    if (id.startsWith('upgrades/house-')) {
      assert.ok(inventory.materials.some(mat => mat.alphaMode === 'BLEND'), id);
    }
  }
});

test('the Library accepts game GLBs and rejects broken candidates', async () => {
  const { readGlbInventory } = await import('../web/workspace/glb-file.js');
  const file = await fs.readFile(path.join(__dirname, '../assets/farm/coop-wood.glb'));
  assert.equal((await readGlbInventory(new Blob([file]))).asset.version, '2.0');
  await assert.rejects(readGlbInventory(new Blob(['not a GLB'])));
  await assert.rejects(readGlbInventory(new Blob([file.subarray(0, 100)])));
});

test('supplier starters share clothing and head attachment pivots', async () => {
  const { readGlbInventory } = await import('../web/workspace/glb-file.js');
  async function parts(name) {
    const file = await fs.readFile(path.join(__dirname, '../assets/farm/supplier-' + name + '.glb'));
    const model = await readGlbInventory(new Blob([file]));
    const nodes = new Map(model.nodes.map(node => [node.name, node.translation]));
    assert.equal(nodes.size, model.nodes.length);
    return nodes;
  }
  const [male, female, beard] = await Promise.all(['male', 'female', 'goatee'].map(parts));
  const head = male.get('Face');
  assert.ok(head);
  for (const slot of ['Eyes', 'Brows', 'Smile', 'Nose', 'Hair_Tousled']) {
    assert.deepEqual(male.get(slot), head);
  }
  assert.deepEqual(female.get('Hair_Ponytail'), head);
  assert.deepEqual(beard.get('FacialHair_Goatee'), head);
  male.delete('Hair_Tousled');
  female.delete('Hair_Ponytail');
  assert.deepEqual(male, female);
  for (const slot of ['Jacket', 'Tee', 'Satchel', 'Trousers_Waist', 'Sneaker_L', 'Sneaker_R']) {
    assert.ok(male.has(slot), slot);
  }
});

test('one player body supports head, wardrobe and equipment choices', async () => {
  const { playerParts } = await import('../web/workspace/player-parts.js');
  const { readGlbInventory } = await import('../web/workspace/glb-file.js');
  const file = await fs.readFile(path.join(__dirname, '../assets/farm/supplier-field.glb'));
  const { nodes } = await readGlbInventory(new Blob([file]));
  const parts = new Map(nodes.map(node => [node.name, node]));
  assert.equal(nodes.filter(node => node.name.startsWith('Body')).length, 1);
  for (const slot of ['Headgear', 'Wings', 'Hand_L', 'Hand_R']) {
    assert.equal(parts.get('Slot_' + slot).translation.length, 3);
  }
  const defaults = { head: 'Male', hair: 'Swept',
    jacket: 'Canvas', bag: 'Satchel', shoes: 'Sneakers', bottoms: 'Cargos' };
  const game = await fs.readFile(path.join(__dirname, '../assets/farm/supplier-rig.glb'));
  const shipped = new Map((await readGlbInventory(new Blob([game]))).nodes.map(node => [node.name, node]));
  for (const [name, visible] of Object.entries(playerParts(defaults))) {
    assert.equal(shipped.get(name)?.extras.worn, visible, name);
  }
  for (const head of ['Male', 'Female']) {
    for (const hair of ['Swept', 'Tousled', 'Ponytail']) {
      const p = playerParts({ ...defaults, head, hair });
      const heads = Object.keys(p).filter(name => name.startsWith('Head_') && p[name]);
      assert.deepEqual(heads, [`Head_${head}_${hair}`]);
      assert.ok(shipped.has(heads[0]), heads[0]);
      assert.equal(p.Neck, head === 'Male' && hair === 'Swept');
    }
  }
  for (const jacket of ['Canvas', 'None']) {
    for (const bag of ['Satchel', 'None']) {
      for (const bottoms of ['Cargos', 'Shorts']) {
        for (const shoes of ['Sneakers', 'None']) {
          const p = playerParts({ ...defaults, jacket, bag, bottoms, shoes });
          assert.equal(Number(p.Satchel) + Number(p.Satchel_Tee), Number(bag === 'Satchel'));
          assert.equal(p.ShoulderStrap && p.RearStrap, p.Satchel_Tee);
          assert.equal(p.Placket, jacket === 'Canvas' && bag === 'None');
          assert.notEqual(p.Tee, p.Base_Tee);
          assert.notEqual(p.Cargos, p.Shorts);
          for (const side of ['L', 'R']) {
            assert.notEqual(p['Arm_' + side], p['Forearm_' + side]);
            assert.equal(p['Leg_' + side], bottoms === 'Shorts');
            assert.notEqual(p['Foot_' + side], p['Sneaker_' + side]);
          }
        }
      }
    }
  }
});
