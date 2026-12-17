// town.json, version 1: the town the game builds (src/world/town.rs) and the Town Editor edits.
// Positions are metres on the ground plane: x east, z south. Buildings face south.
//   buildings: the street frontages, `model` a name inside assets/farm/town. They shape the paving, block walking and clear trees.
//   objects:   any model anywhere: shop fronts, decoration, boats, trees, props. `solid` (metres, default 0) makes
//              a circle the farmer cannot walk through. `y` (metres, default 0) lifts it: a shelf, a deck, a boat on water.
//   structures: where the farm's own buildings stand: farmhouse, stand (the shop beside it moves too), tower and
//              coop, each [x, z], and tower_turn in radians. Left out, they stay where they were.
//   trees:     [x, z, size, turn, kind]: the town's first trees (the game plants them on the hex grid).
//   paths:     dirt paths, each a list of [x, z] points, two at least.
//   lanterns:  [x, z] lamp posts.
export const VERSION = 1;
export const STRUCTURES = ['farmhouse', 'stand', 'tower', 'coop', 'lighthouse', 'campfire', 'dock', 'greenhouse', 'nursery', 'shed', 'terrace'];
export const LIMITS = { extent: 400, buildings: 200, objects: 2000, trees: 500, paths: 200, pathPoints: 64, lanterns: 500, scale: [0.1, 5], halfWidth: [0.5, 8] };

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
  spots('trees', LIMITS.trees, 5);
  spots('lanterns', LIMITS.lanterns, 2);
  const paths = town.paths ?? [];
  if (!Array.isArray(paths)) bad('paths', 'must be a list');
  else if (paths.length > LIMITS.paths) bad('paths', `holds at most ${LIMITS.paths}`);
  else paths.forEach((path, i) => {
    if (!Array.isArray(path) || path.length < 2 || path.length > LIMITS.pathPoints) bad(`paths[${i}]`, `needs 2 to ${LIMITS.pathPoints} points`);
    else path.forEach((point, p) => { if (!spot(point)) bad(`paths[${i}][${p}]`, 'must be [x, z]'); });
  });
  const keys = (town.buildings ?? []).map(b => b?.sign).filter(Boolean);
  const dup = keys.find((k, i) => keys.indexOf(k) !== i);
  if (dup) bad('buildings', `two buildings share the sign key "${dup}"`);
  return errors;
}
