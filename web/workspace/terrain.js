import { collapseVolume } from './wfc.js';
import { seededRandom } from './layout.js';

const maxLevel = 4;
const flat = new Set(['water', 'pond', 'path', 'house', 'coop', 'garden', 'dock']);
// Rock cannot meet air sideways. A hillside steps down at most one level per cell.
const tiles = {
  rock: { weight: 2, near: ['rock', 'turf'], above: ['rock', 'turf'] },
  turf: { weight: 5, near: ['turf', 'air'], above: ['air'] },
  air: { weight: 6, near: ['air'], above: ['air'] },
};

export function terrainLevels(layout, brush) {
  const { width, height, seed, levels } = layout;
  let target;
  if (brush) {
    const { x, y, tool } = brush;
    if (flat.has(layout.tiles[y][x])) return levels;
    target = tool === 'Erase' ? 0 : levels[y][x] + (tool === 'Lower' ? -1 : 1);
    target = Math.max(0, Math.min(maxLevel, target));
    layout.tiles.forEach((row, j) => row.forEach((tile, i) => {
      if (flat.has(tile)) target = Math.min(target, Math.abs(i - x) + Math.abs(j - y));
    }));
    if (target === levels[y][x]) return levels;
  }
  const volume = collapseVolume({
    width, height, depth: maxLevel + 2, tiles, next: seededRandom(seed + '/relief'),
    fixed(x, y, z) {
      if (z > maxLevel) return 'air';
      let level;
      if (flat.has(layout.tiles[y][x])) level = 0;
      else if (brush) {
        const distance = Math.abs(x - brush.x) + Math.abs(y - brush.y);
        if (!distance) level = target;
        else if (brush.tool === 'Draw' && distance === 1) {
          // Grow a shoulder around a stroke without cutting down existing hills.
          if (z < levels[y][x]) return 'rock';
          if (z === levels[y][x]) return ['rock', 'turf'];
        } else if (Math.abs(levels[y][x] - target) <= distance) level = levels[y][x];
      }
      if (level === undefined) return z === 0 ? ['rock', 'turf'] : undefined;
      return z < level ? 'rock' : z === level ? 'turf' : 'air';
    },
  });
  return layout.tiles.map((row, y) => row.map((_, x) => volume.findIndex(layer => layer[y][x] === 'turf')));
}
