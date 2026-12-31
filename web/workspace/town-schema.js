// town.json, version 1: the town the game builds (src/world/town.rs) and the Town Editor edits.
// Positions are metres on the ground plane: x east, z south. Buildings face south, or turn with `rot` in quarters.
//   buildings: the street frontages, `model` a name inside assets/farm/town. They shape the paving, block walking and clear trees.
//   objects:   any model anywhere: shop fronts, decoration, boats, trees, props. `solid` (metres, default 0) makes
//              a circle the farmer cannot walk through. `y` (metres, default 0) lifts it: a shelf, a deck, a boat on water.
//   structures: where the farm's own buildings stand: farmhouse, stand (the shop beside it moves too), tower and
//              coop, each [x, z], and tower_turn in radians. Left out, they stay where they were.
//   trees:     [x, z, size, turn, kind]: the town's first trees (the game plants them on the hex grid).
//   paths:     roads, each a list of [x, z] points, two at least: a worn country path. With a surface of its own,
//              { kind, points }, `kind` one of ROAD_KINDS (Tile in src/farm/paint.rs).
//   land:      the lie of it (src/world/relief.rs), degrees from east towards south. Left out, it is the built-in land.
//              plateaus [x, z, radius, height, ramp], hills [x, z, radius, height] (a hollow is below 0),
//              ravines (lists of points), bridges [x, z, way across], boulders [x, z, size].
//   lanterns:  [x, z] lamp posts.
//   people:    where villagers live, by their name in people/cast.json: [x, z, degrees from south]. Left out, they
//              stand where the cast has them.
import { activityProblems } from './town-activity.js';
export const VERSION = 1;
export const isModularHedge = model => typeof model === 'string' && model.startsWith('yard/hedge-module-');
export const retiredTownModel = model => !isModularHedge(model) && /hedge|^oak-tree$/.test(model);
export const STRUCTURES = ['farmhouse', 'stand', 'tower', 'coop', 'lighthouse', 'campfire', 'dock', 'greenhouse', 'nursery', 'shed', 'terrace', 'lounge', 'oak'];
export const LIMITS = { extent: 400, buildings: 200, objects: 2000, trees: 500, paths: 200, pathPoints: 64, lanterns: 500, land: 200, radius: [0.5, 20], height: [-1.6, 6], scale: [0.1, 5], halfWidth: [0.5, 8] };

// The surfaces a road can have: name, the build menu's picture of it, and its colour from afar.
export const ROAD_KINDS = {
  Dirt: ['Dirt road', 'dirt', '#c9a26c'],
  Gravel: ['Gravel', 'gravel', '#b3a78e'],
  Sand: ['Sand', 'sand', '#e2c98f'],
  Cobble: ['Cobblestone', 'cobble', '#958f86'],
  Stone: ['Stone paving', 'stone', '#b9ad97'],
  CrazyPaving: ['Crazy paving', 'crazy-paving', '#b08d6c'],
  Slate: ['Slate', 'slate', '#5f6a78'],
  Brick: ['Brick', 'brick', '#b06045'],
  Herringbone: ['Herringbone brick', 'herringbone', '#a8553b'],
  EdgedBrick: ['Stone-edged brick', 'edged-brick', '#b3694d'],
  Terracotta: ['Terracotta', 'terracotta', '#c0683f'],
  Victorian: ['Victorian tile', 'victorian', '#8c6a5c'],
  Marble: ['Marble', 'marble', '#ddd8cc'],
  Planks: ['Boardwalk', 'planks', '#96683f'],
  Decking: ['Framed decking', 'decking', '#7d5232'],
  Sleepers: ['Timber sleepers', 'sleepers', '#8f7658'],
  LogRounds: ['Log rounds', 'log-rounds', '#a9824f'],
  SteppingStones: ['Stepping stones', 'stepping-stones', '#a9a596'],
};
export const pointsOf = path => (Array.isArray(path) ? path : path?.points);

const num = value => typeof value === 'number' && Number.isFinite(value);
const spot = value => Array.isArray(value) && value.length === 2 && value.every(num) && value.every(v => Math.abs(v) <= LIMITS.extent);

// Returns the problems found, each naming where. `models` is a Set of model paths under assets/farm ("upgrades/shop-bloom").
export function validateTown(town, models) {
  const errors = [];
  const bad = (where, message) => errors.push(`${where}: ${message}`);
  if (!town || typeof town !== 'object' || Array.isArray(town)) return ['town: must be an object'];
  if (town.version !== VERSION) bad('version', `must be ${VERSION}`);
  const placed = (where, item, { building }) => {
    if (!item || typeof item !== 'object') return bad(where, 'must be an object');
    // Buildings and the fountain name a model inside assets/farm/town; objects give the whole path.
    if (!models.has(building || where === 'fountain' ? `town/${item.model}` : item.model)) bad(where, `unknown model "${item.model}"`);
    if (!spot(item.at)) bad(where, `at must be [x, z] within ${LIMITS.extent} m`);
    if (item.sign !== undefined && typeof item.sign !== 'string') bad(where, 'sign must be text');
    if (building) {
      if (!num(item.half_width) || item.half_width < LIMITS.halfWidth[0] || item.half_width > LIMITS.halfWidth[1]) bad(where, `half_width must be ${LIMITS.halfWidth[0]} to ${LIMITS.halfWidth[1]}`);
      else if (item.rot !== undefined && ![0, 90, 180, 270].includes(item.rot)) bad(where, 'rot must be 0, 90, 180 or 270');
      else if (!num(item.entry) || Math.abs(item.entry) >= item.half_width) bad(where, 'entry (the door) must lie inside the frontage');
    } else {
      if (item.rot !== undefined && !num(item.rot)) bad(where, 'rot must be degrees');
      if (item.y !== undefined && !(num(item.y) && item.y >= -5 && item.y <= 20)) bad(where, 'y must be -5 to 20 metres');
      if (item.solid !== undefined && !(num(item.solid) && item.solid >= 0 && item.solid <= 6)) bad(where, 'solid must be 0 to 6 metres');
      if (item.scale !== undefined && !(num(item.scale) && item.scale >= LIMITS.scale[0] && item.scale <= LIMITS.scale[1])) bad(where, `scale must be ${LIMITS.scale[0]} to ${LIMITS.scale[1]}`);
    }
  };
  if (!town.fountain) bad('fountain', 'is required'); else placed('fountain', town.fountain, { building: false });
  for (const [field, max, building] of [['buildings', LIMITS.buildings, true], ['objects', LIMITS.objects, false]]) {
    const list = town[field] ?? (field === 'objects' ? [] : undefined);
    if (!Array.isArray(list)) { bad(field, 'must be a list'); continue; }
    if (list.length > max) { bad(field, `holds at most ${max}`); continue; }
    list.forEach((item, i) => placed(`${field}[${i}]`, item, { building }));
  }
  const spots = (field, max, length) => {
    const list = town[field] ?? [];
    if (!Array.isArray(list)) return bad(field, 'must be a list');
    if (list.length > max) return bad(field, `holds at most ${max}`);
    list.forEach((item, i) => {
      const where = `${field}[${i}]`;
      if (!Array.isArray(item) || item.length !== length || !item.every(num)) return bad(where, `must be ${length} numbers`);
      if (!spot(item.slice(0, 2))) bad(where, `x and z must be within ${LIMITS.extent} m`);
      if (field === 'trees' && (item[2] <= 0 || ![0, 1].includes(item[4]))) bad(where, 'size must be above 0 and kind 0 or 1');
    });
  };
  const structures = town.structures ?? {};
  if (typeof structures !== 'object' || Array.isArray(structures)) bad('structures', 'must be an object');
  else {
    for (const [name, value] of Object.entries(structures)) {
      if (name === 'tower_turn') { if (!num(value)) bad('structures.tower_turn', 'must be radians'); }
      else if (!STRUCTURES.includes(name)) bad(`structures.${name}`, `unknown; use ${STRUCTURES.join(', ')}`);
      else if (!spot(value)) bad(`structures.${name}`, 'must be [x, z]');
    }
  }
  const fields = town.fields ?? [];
  if (!Array.isArray(fields) || fields.length > 100) bad('fields', 'must be a list of at most 100 areas');
  else {
    let area = 0;
    fields.forEach((field, i) => {
      if (!spot(field?.at) || !num(field.width) || !num(field.depth) || field.width < 1 || field.depth < 1 || field.width > 100 || field.depth > 100) bad(`fields[${i}]`, 'needs a position and width and depth from 1 to 100 m');
      else {
        area += field.width * field.depth;
        const [x, z] = field.at;
        if (x - field.width / 2 < -140 || x + field.width / 2 > 28 || z - field.depth / 2 < -46 || z + field.depth / 2 > 58) bad(`fields[${i}]`, 'must fit inside the current world (X −140 to 28, Z −46 to 58 m)');
      }
    });
    if (area > 10000) bad('fields', 'total planting area must be at most 10000 square metres');
  }
  spots('trees', LIMITS.trees, 5);
  spots('lanterns', LIMITS.lanterns, 2);
  const paths = town.paths ?? [];
  if (!Array.isArray(paths)) bad('paths', 'must be a list');
  else if (paths.length > LIMITS.paths) bad('paths', `holds at most ${LIMITS.paths}`);
  else paths.forEach((road, i) => {
    const path = pointsOf(road);
    if (!Array.isArray(road) && !Object.hasOwn(ROAD_KINDS, road?.kind)) bad(`paths[${i}]`, `unknown kind "${road?.kind}"`);
    if (!Array.isArray(path) || path.length < 2 || path.length > LIMITS.pathPoints) bad(`paths[${i}]`, `needs 2 to ${LIMITS.pathPoints} points`);
    else path.forEach((point, p) => { if (!spot(point)) bad(`paths[${i}][${p}]`, 'must be [x, z]'); });
  });
  if (town.land !== undefined) landProblems(town.land, bad);
  const people = town.people ?? {};
  if (typeof people !== 'object' || Array.isArray(people)) bad('people', 'must be an object');
  else for (const [name, at] of Object.entries(people)) if (!Array.isArray(at) || at.length !== 3 || !spot(at.slice(0, 2)) || !num(at[2])) bad(`people.${name}`, 'must be [x, z, degrees]');
  const keys = (town.buildings ?? []).map(b => b?.sign).filter(Boolean);
  const dup = keys.find((k, i) => keys.indexOf(k) !== i);
  if (dup) bad('buildings', `two buildings share the sign key "${dup}"`);
  errors.push(...activityProblems(town.activity));
  return errors;
}

// What each land list holds: how many numbers, and which of them is a radius, a height or a size.
const LAND = { plateaus: [5, 2, 3], hills: [4, 2, 3], bridges: [3], boulders: [3, undefined, undefined, 2] };
function landProblems(land, bad) {
  if (!land || typeof land !== 'object' || Array.isArray(land)) return bad('land', 'must be an object');
  const within = (value, [low, high]) => value >= low && value <= high;
  for (const [name, [length, radius, height, size]] of Object.entries(LAND)) {
    const list = land[name] ?? [];
    if (!Array.isArray(list) || list.length > LIMITS.land) { bad(`land.${name}`, `must be a list of at most ${LIMITS.land}`); continue; }
    list.forEach((item, i) => {
      const where = `land.${name}[${i}]`;
      if (!Array.isArray(item) || item.length !== length || !item.every(num) || !spot(item.slice(0, 2))) return bad(where, `must be ${length} numbers, its place within ${LIMITS.extent} m`);
      if (radius && !within(item[radius], LIMITS.radius)) bad(where, `the radius must be ${LIMITS.radius.join(' to ')} m`);
      if (height && !within(item[height], LIMITS.height)) bad(where, `the height must be ${LIMITS.height.join(' to ')} m`);
      if (size && !within(item[size], LIMITS.scale)) bad(where, `the size must be ${LIMITS.scale.join(' to ')}`);
    });
  }
  const ravines = land.ravines ?? [];
  if (!Array.isArray(ravines) || ravines.length > LIMITS.land) return bad('land.ravines', `must be a list of at most ${LIMITS.land}`);
  ravines.forEach((line, i) => { if (!Array.isArray(line) || line.length < 2 || line.length > LIMITS.pathPoints || !line.every(spot)) bad(`land.ravines[${i}]`, `needs 2 to ${LIMITS.pathPoints} points`); });
}
