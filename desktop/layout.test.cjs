const test = require('node:test');
const assert = require('node:assert/strict');

test('plantings resolve to local models with compatible edges and clear roads', async () => {
  const { generateLayout } = await import('../web/workspace/layout.js');
  const ids = new Set();
  for (const preset of ['orchard', 'harbor', 'terrace']) {
    for (let seed = 0; seed < 10; seed++) {
      const { tiles, models } = generateLayout(preset, String(seed));
      models.forEach((row, y) => row.forEach((id, x) => {
        const tile = tiles[y][x];
        if (id) ids.add(id);
        if (['garden', 'cannabis'].includes(tile)) assert.match(id, /^strains\//);
        else if (tile === 'orchard') assert.match(id, /-tree$/);
        else if (!['house','coop'].includes(tile)) assert.equal(id, null);
        if (!['garden','orchard','cannabis'].includes(tile)) return;
        for (const neighbor of [row[x-1], row[x+1], models[y-1]?.[x], models[y+1]?.[x]]) {
          if (neighbor) assert.equal(neighbor, id);
        }
      }));
    }
  }
  assert.equal(ids.size, 10);
  for (const id of ids) assert.ok(require('node:fs').existsSync(require('node:path').join(__dirname, '../assets/farm', id + '.glb')));
});

test('farm layouts are repeatable and the landmarks have a land route to the dock', async () => {
  const { generateLayout, hasDockRoute } = await import('../web/workspace/layout.js');
  for (const preset of ['orchard', 'harbor', 'terrace']) {
    for (const seed of ['lantern-shoal', 'banyan', 'west-wind', '珊瑚', '🪸']) {
      const map = generateLayout(preset, seed);
      assert.deepEqual(map, generateLayout(preset, seed));
      assert.notDeepEqual(map.tiles, generateLayout(preset, seed + 'x').tiles);
      for (const point of Object.values(map.landmarks)) assert.equal(hasDockRoute(map, point), true);
      const [x, y] = map.landmarks.dock;
      assert.equal(map.tiles[y][x + 1], 'water');
      map.tiles[y][x - 1] = 'water';
      assert.equal(hasDockRoute(map, map.landmarks.house), false);
    }
  }
});

test('every biome fills the map with neighbours its tiles allow', async () => {
  const { generateLayout, hasDockRoute } = await import('../web/workspace/layout.js');
  const { biomes } = await import('../web/workspace/biomes.js');
  const model = id => require('node:path').join(__dirname, '../assets/farm', id + '.glb');
  for (const [biome, { tiles: set }] of Object.entries(biomes)) {
    if (!set) continue;
    for (const [id] of Object.values(set).flatMap(tile => tile.models)) {
      if (id) assert.ok(require('node:fs').existsSync(model(id)), id);
    }
    const near = (a, b) => set[a].near.includes(b) || set[b].near.includes(a);
    const seen = new Set();
    for (const preset of ['orchard', 'harbor', 'terrace']) {
      for (let seed = 0; seed < 20; seed++) {
        const map = generateLayout(preset, String(seed), biome);
        assert.deepEqual(map, generateLayout(preset, String(seed), biome));
        for (const point of Object.values(map.landmarks)) assert.ok(hasDockRoute(map, point));
        map.tiles.forEach((row, y) => row.forEach((tile, x) => {
          if (!set[tile]) return;
          seen.add(tile);
          for (const other of [row[x + 1], map.tiles[y + 1]?.[x]]) {
            if (set[other]) assert.ok(near(tile, other), `${biome}: ${tile} beside ${other}`);
          }
        }));
      }
    }
    for (const tile of Object.keys(set)) assert.ok(seen.has(tile), `${biome} never grows ${tile}`);
  }
});

test('a tile set that cannot fit is reported instead of looping', async () => {
  const { collapse } = await import('../web/workspace/wfc.js');
  assert.throws(() => collapse({ width: 2, height: 1, next: () => 0, fixed: () => undefined,
    tiles: { alone: { weight: 1, near: [] } } }), /cannot fill/);
});

test('vertical sockets propagate in both directions and reject unsupported stacks', async () => {
  const { collapseVolume } = await import('../web/workspace/wfc.js');
  const tiles = {
    base: { weight: 1, near: [], above: ['roof'] },
    roof: { weight: 1, near: [], above: [] },
  };
  const solve = fixed => collapseVolume({ width: 1, height: 1, depth: 2, tiles, fixed, next: () => 0 });
  assert.deepEqual(solve(() => undefined), [[['base']], [['roof']]]);
  assert.throws(() => solve(() => 'roof'), /cannot fill/);
});

test('sculpted terrain is seeded, supported and keeps routes level across biomes', async () => {
  const { generateLayout } = await import('../web/workspace/layout.js');
  const { biomes } = await import('../web/workspace/biomes.js');
  const { terrainLevels } = await import('../web/workspace/terrain.js');
  for (const biome of Object.keys(biomes)) {
    const map = generateLayout('terrace', 'ravine', biome, 24, 15);
    map.levels = terrainLevels(map);
    assert.deepEqual(map.levels, terrainLevels(map));
    assert.ok(map.levels.flat().some(n => n > 0));
    assert.equal(terrainLevels(map, { x: 2, y: 2, tool: 'Raise' }), map.levels);
    for (const tool of ['Erase', 'Draw', 'Raise', 'Lower', 'Erase']) {
      map.levels = terrainLevels(map, { x: 0, y: 0, tool });
      if (tool === 'Erase') assert.equal(map.levels[0][0], 0);
      if (tool === 'Draw' && !['pond', 'water'].includes(map.tiles[0][0])) assert.equal(map.levels[0][0], 1);
      map.levels.forEach((row, y) => row.forEach((n, x) => {
        assert.ok(n >= 0 && n <= 4);
        if (x) assert.ok(Math.abs(row[x - 1] - n) <= 1);
        if (y) assert.ok(Math.abs(map.levels[y - 1][x] - n) <= 1);
        if (['water', 'pond', 'house', 'coop', 'garden', 'path', 'dock'].includes(map.tiles[y][x])) assert.equal(n, 0);
      }));
    }
  }
});
