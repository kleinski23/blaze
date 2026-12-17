// world.json, version 1: the file the World Editor writes and the game reads.
// Cells are hex offsets [column, row] as in src/farm/hex.rs (pointy-top, odd rows shifted east).
// Props name catalogue ids, never file paths. Unknown fields are ignored so later versions load.

export const VERSION = 1;
export const GROUNDS = ['grass', 'dirt', 'sand', 'cobble', 'water'];
export const PATH_KINDS = ['fence', 'path', 'hedge'];
export const LIMITS = { extent: 200, height: [-4, 8], scale: [0.5, 2], name: 64, cells: 40000, props: 4000, paths: 400, points: 400 };

// Hex steps between two [column, row] cells (odd rows sit half a cell east).
export function distance([c1, r1], [c2, r2]) {
  const cube = (column, row) => { const x = column - (row - (row & 1)) / 2; return [x, row, -x - row]; };
  const [a, b] = [cube(c1, r1), cube(c2, r2)];
  return Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
}

const isInt = value => Number.isInteger(value);
const inRange = (value, [low, high]) => typeof value === 'number' && value >= low && value <= high;
const key = (column, row) => `${column},${row}`;

export function emptyWorld(name = 'New world') {
  return { version: VERSION, name, cells: [], props: [], paths: [] };
}

// Checks a world against the schema. `assets` is a Set of catalogue ids.
// Returns the problems found, each naming where, so an editor or an agent can fix them.
export function validateWorld(world, assets) {
  const errors = [];
  const bad = (where, message) => errors.push(`${where}: ${message}`);
  if (!world || typeof world !== 'object' || Array.isArray(world)) return ['world: must be an object'];
  if (world.version !== VERSION) bad('version', `must be ${VERSION}`);
  if (typeof world.name !== 'string' || !world.name.trim() || world.name.length > LIMITS.name) bad('name', `needs 1 to ${LIMITS.name} characters`);
  if (world.seed !== undefined && !isInt(world.seed)) bad('seed', 'must be an integer');
  if (world.biome !== undefined && typeof world.biome !== 'string') bad('biome', 'must be a string');

  const cell = (where, column, row) => {
    if (!isInt(column) || !isInt(row) || Math.abs(column) > LIMITS.extent || Math.abs(row) > LIMITS.extent) {
      bad(where, `cell must be whole numbers within ${LIMITS.extent} of the origin`);
      return false;
    }
    return true;
  };
  const list = (field, max) => {
    if (!Array.isArray(world[field])) { bad(field, 'must be a list'); return []; }
    if (world[field].length > max) { bad(field, `holds at most ${max}`); return []; }
    return world[field];
  };

  const ground = new Map();
  list('cells', LIMITS.cells).forEach((entry, i) => {
    const where = `cells[${i}]`;
    if (!Array.isArray(entry) || entry.length !== 4) return bad(where, 'must be [column, row, ground, height]');
    const [column, row, type, height] = entry;
    if (!cell(where, column, row)) return;
    if (!GROUNDS.includes(type)) bad(where, `ground must be one of ${GROUNDS.join(', ')}`);
    if (!isInt(height) || !inRange(height, LIMITS.height)) bad(where, `height must be a whole number from ${LIMITS.height[0]} to ${LIMITS.height[1]}`);
    if (ground.has(key(column, row))) bad(where, `cell ${key(column, row)} is listed twice`);
    ground.set(key(column, row), type);
  });

  const taken = new Set();
  list('props', LIMITS.props).forEach((prop, i) => {
    const where = `props[${i}]`;
    if (!prop || typeof prop !== 'object') return bad(where, 'must be an object');
    if (!assets.has(prop.id)) bad(where, `unknown asset "${prop.id}"`);
    if (!cell(where, prop.column, prop.row)) return;
    if (!isInt(prop.rot) || prop.rot < 0 || prop.rot > 5) bad(where, 'rot must be a whole number from 0 to 5');
    if (prop.scale !== undefined && !inRange(prop.scale, LIMITS.scale)) bad(where, `scale must be ${LIMITS.scale[0]} to ${LIMITS.scale[1]}`);
    const at = key(prop.column, prop.row);
    if (!ground.has(at)) bad(where, `cell ${at} has no ground`);
    else if (ground.get(at) === 'water') bad(where, `cell ${at} is water`);
    if (taken.has(at)) bad(where, `cell ${at} already holds a prop`);
    taken.add(at);
  });

  list('paths', LIMITS.paths).forEach((path, i) => {
    const where = `paths[${i}]`;
    if (!path || typeof path !== 'object') return bad(where, 'must be an object');
    if (!PATH_KINDS.includes(path.kind)) bad(where, `kind must be one of ${PATH_KINDS.join(', ')}`);
    if (!Array.isArray(path.points) || path.points.length < 2 || path.points.length > LIMITS.points) return bad(where, `needs 2 to ${LIMITS.points} points`);
    path.points.forEach((point, j) => {
      if (!Array.isArray(point) || point.length !== 2) return bad(`${where}.points[${j}]`, 'must be [column, row]');
      if (cell(`${where}.points[${j}]`, point[0], point[1]) && !ground.has(key(point[0], point[1]))) bad(`${where}.points[${j}]`, `cell ${key(point[0], point[1])} has no ground`);
      else if (j > 0 && Array.isArray(path.points[j - 1]) && distance(path.points[j - 1], point) !== 1) bad(`${where}.points[${j}]`, 'must touch the point before it');
    });
  });
  return errors;
}
