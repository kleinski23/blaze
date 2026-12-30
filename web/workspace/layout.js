import { biomes, terrain } from './biomes.js';
import { collapse } from './wfc.js';

export const modules = {
  meadow: ['Meadow', '#536d4b', 'Open, walkable land between farm modules.'],
  water: ['Water', '#426e79', 'Water cells meet the land along the coast.'],
  path: ['Farm path', '#c0a373', 'Connect adjoining paths and the dock approach.'],
  house: ['Farmhouse', '#cc8e62', 'Faces the farm path. Leave room along the front for the entrance.'],
  garden: ['Garden', '#997058', 'A square group of beds with path access.'],
  coop: ['Coop', '#bd996f', 'Keep an open path to the ramp and nest box.'],
  orchard: ['Orchard', '#819257', 'Leave space between canopies and keep branches off the paths.'],
  cannabis: ['Cannabis', '#477753', 'Beds share a strain along adjoining edges.'],
  dock: ['Dock', '#b5a48a', 'Joins the last land tile to a boat-accessible water tile.'],
  ...terrain,
};

const presets = {
  orchard: { garden: [5, 2], coop: [4, 8], bend: 1 },
  harbor: { garden: [3, 7], coop: [8, 2], bend: 3 },
  terrace: { garden: [7, 3], coop: [3, 9], bend: 2 },
};

export const strains = [
  ['Blue Dream', 'Blueberry and herbs', 'coastal-mist'],
  ['Acapulco Gold', 'Toffee and spice', 'orchard-amber'],
  ['Purple Haze', 'Plum and black pepper', 'dusk-bloom'],
  ['Sour Diesel', 'Citrus and diesel', 'tide-citrus'],
  ['Strawberry Cough', 'Strawberry and mint', 'berry-hollow'],
  ['OG Kush', 'Pine and cedar', 'pine-ridge'],
].map(([name, flavor, id]) => ({ name, flavor, model: 'strains/' + id }));
const trees = ['apple-tree', 'pear-tree'];
const crops = strains.map(strain => strain.model);

// Simple tiled WFC. Open ground is compatible with every planting, so
// propagation can always resolve a conflict without moving a road.
function plant(tiles, next) {
  const domains = tiles.map((row, y) => row.map((tile, x) => {
    if (tile === 'garden') return crops;
    if (tile !== 'meadow') return [''];
    const neighbors = [row[x-1], row[x+1], tiles[y-1]?.[x], tiles[y+1]?.[x]];
    if (neighbors.some(id => ['water', 'house', 'coop'].includes(id))) return [''];
    return neighbors.includes('path') ? ['', ...crops] : ['', ...trees, ...crops];
  }));
  const weight = id => !id ? 24 : trees.includes(id) ? 5 : 1;
  while (true) {
    let lowest = Infinity;
    const candidates = [];
    domains.forEach((row, y) => row.forEach((options, x) => {
      if (options.length < 2) return;
      const total = options.reduce((sum, id) => sum + weight(id), 0);
      // Resolve the mandatory bed before optional plantings.
      const entropy = options === crops ? 0 : Math.log(total) - options.reduce((sum, id) =>
        sum + weight(id) * Math.log(weight(id)), 0) / total;
      if (entropy < lowest) {
        lowest = entropy;
        candidates.length = 0;
      }
      if (entropy === lowest) candidates.push([x, y, total]);
    }));
    if (!candidates.length) break;
    const [x, y, total] = candidates[next(candidates.length)];
    let roll = next(total);
    const chosen = domains[y][x].find(id => (roll -= weight(id)) < 0);
    domains[y][x] = [chosen];
    if (!chosen) continue;
    // Only empty ground can become a singleton here, ending propagation.
    for (const [i, j] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]) {
      const adjacent = domains[j]?.[i];
      if (adjacent?.length > 1) domains[j][i] = adjacent.filter(id => !id || id === chosen);
    }
  }
  return domains.map((row, y) => row.map(([id], x) => {
    if (id && tiles[y][x] === 'meadow') tiles[y][x] = trees.includes(id) ? 'orchard' : 'cannabis';
    return id || ({ house: 'farmhouse', coop: 'coop-wood' })[tiles[y][x]] || null;
  }));
}

// Fills the open ground around the fixed routes with a biome's terrain, then stocks it.
function settle(tiles, biome, next) {
  const { tiles: set } = biomes[biome];
  const fixed = (x, y) => {
    const tile = tiles[y][x];
    if (tile === 'water' && set.water) return 'water';
    return tile === 'meadow' ? undefined : null;
  };
  const grown = collapse({ width: tiles[0].length, height: tiles.length, tiles: set, fixed, next });
  const strain = crops[next(crops.length)];
  return tiles.map((row, y) => row.map((tile, x) => {
    if (tile === 'house') return 'farmhouse';
    if (tile === 'coop') return 'coop-wood';
    if (tile === 'garden') return strain;
    if (tile !== 'meadow') return null;
    const id = row[x] = grown[y][x];
    let roll = next(set[id].models.reduce((sum, [, weight]) => sum + weight, 0));
    return set[id].models.find(([, weight]) => (roll -= weight) < 0)[0] || null;
  }));
}

export function seededRandom(seed) {
  let random = 2166136261;
  for (const letter of seed) random = Math.imul(random ^ letter.codePointAt(0), 16777619) >>> 0;
  return limit => {
    random = (Math.imul(random, 1664525) + 1013904223) >>> 0;
    return Math.floor(random / 4294967296 * limit);
  };
}

export function generateLayout(preset, seed, biome = 'farm', width = 18, height = 11) {
  const plan = presets[preset];
  const next = seededRandom(seed);
  const coast = Array.from({ length: height }, (_, y) =>
    width - 5 + Math.round(Math.sin((y + plan.bend) * .45) * plan.bend / 2) + next(2));
  const tiles = coast.map(shore => Array.from({ length: width }, (_, x) => x < shore ? 'meadow' : 'water'));
  const dockY = 5 + next(3);
  const dockX = coast[dockY];
  const landmarks = { house: [2, 2], garden: plan.garden, coop: plan.coop, dock: [dockX, dockY] };

  for (const [x, y] of Object.values(landmarks)) {
    for (let row = Math.min(y, dockY); row <= Math.max(y, dockY); row++) {
      if (tiles[row][x] === 'meadow') tiles[row][x] = 'path';
    }
  }
  for (let x = 2; x < dockX; x++) tiles[dockY][x] = 'path';
  for (const [name, [x,y]] of Object.entries(landmarks)) tiles[y][x] = name;
  const models = biome === 'farm' ? plant(tiles, next) : settle(tiles, biome, next);
  return { version: 1, preset, biome, seed, width, height, landmarks, tiles, models };
}

export function hasDockRoute(layout, start) {
  const { tiles, width, height, landmarks } = layout;
  const [dockX,dockY] = landmarks.dock;
  const queue = [start], visited = new Set([start.join(',')]);
  for (const [x,y] of queue) {
    if (x === dockX && y === dockY) return true;
    for (const [nx,ny] of [[x+1,y],[x-1,y],[x,y+1],[x,y-1]]) {
      if (nx < 0 || ny < 0 || nx >= width || ny >= height || visited.has([nx,ny].join(','))) continue;
      if (!['path', 'house', 'garden', 'coop', 'dock'].includes(tiles[ny][nx])) continue;
      visited.add([nx,ny].join(','));
      queue.push([nx,ny]);
    }
  }
  return false;
}
