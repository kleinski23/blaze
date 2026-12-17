// Editing state for the town (town.json): moves, additions and removals with undo.
// No DOM and no three.js, so Node tests drive it directly.
import { LIMITS } from './town-schema.js';

export const snap = (value, step = 0.25) => Math.round(value / step) * step + 0;
const clamp = value => Math.max(-LIMITS.extent, Math.min(LIMITS.extent, value));
const copy = value => JSON.parse(JSON.stringify(value));
const round = value => Math.round(value * 1000) / 1000;
const DEFAULTS = { farmhouse: [-4.8, -11.2], stand: [2.4, -5.4], tower: [-24.6, 13.5], coop: [-10.95, -15.2], lighthouse: [-10, -25], campfire: [-4.8, -5.7], dock: [6.9, -25], greenhouse: [-11.4, -2.4], nursery: [-17.4, -7.4], shed: [-10.4, -9.8], terrace: [-21.2, 1.4], tower_turn: -0.25 };

// A reference to one thing: { list: 'fountain' }, { list, index } for buildings, objects, trees, lanterns
// and whole paths, and { list: 'paths', index, point } for one point of a path.
export function createTownEditor(initial) {
  let town;
  const undoStack = [];
  const redoStack = [];
  const listeners = new Set();
  let open;
  const fill = next => { town = copy(next); for (const list of ['objects', 'trees', 'paths', 'lanterns']) town[list] ??= []; town.structures = { ...DEFAULTS, ...town.structures }; };
  fill(initial);
  const changed = () => listeners.forEach(listener => listener());
  const text = () => JSON.stringify(town);
  const item = ref => (ref.list === 'fountain' ? town.fountain : ref.list === 'structures' ? town.structures[ref.key] : town[ref.list]?.[ref.index]);
  const exists = ref => Boolean(item(ref)) && (ref.point === undefined || Boolean(item(ref)[ref.point]));

  function begin() { open ??= text(); }
  function end() {
    const before = open;
    open = undefined;
    if (before === undefined || before === text()) return false;
    undoStack.push(before);
    redoStack.length = 0;
    changed();
    return true;
  }
  const run = work => { const nested = open !== undefined; begin(); const result = work(); if (nested) changed(); else end(); return result; };
  const place = (x, z) => [round(clamp(x)), round(clamp(z))];

  const api = {
    onChange(listener) { listeners.add(listener); return () => listeners.delete(listener); },
    get town() { return town; },
    get canUndo() { return undoStack.length > 0; },
    get canRedo() { return redoStack.length > 0; },
    toTown() { return copy(town); },
    load(next) { fill(next); undoStack.length = 0; redoStack.length = 0; open = undefined; changed(); },
    exists,
    // The raw record for buildings, objects and the fountain; trees, lanterns and path points are arrays.
    get: ref => item(ref),
    // Where it stands, as [x, z].
    at(ref) {
      const found = item(ref);
      if (!found) return undefined;
      if (ref.list === 'structures') return found;
      if (ref.list === 'trees' || ref.list === 'lanterns') return [found[0], found[1]];
      if (ref.list === 'paths') return ref.point === undefined ? undefined : found[ref.point];
      return found.at;
    },
    begin, end,
    // Moves a thing to a spot (metres), optionally snapped to a grid. A whole path moves by its first point.
    move(ref, x, z, step = 0) {
      if (!exists(ref)) return false;
      const [px, pz] = place(step ? snap(x, step) : x, step ? snap(z, step) : z);
      run(() => {
        const found = item(ref);
        if (ref.list === 'structures') town.structures[ref.key] = [px, pz];
        else if (ref.list === 'trees' || ref.list === 'lanterns') { found[0] = px; found[1] = pz; }
        else if (ref.list === 'paths') {
          if (ref.point !== undefined) found[ref.point] = [px, pz];
          else { const [dx, dz] = [px - found[0][0], pz - found[0][1]]; found.forEach((p, i) => { found[i] = place(p[0] + dx, p[1] + dz); }); }
        } else found.at = [px, pz];
      });
      return true;
    },
    // Changes fields: rot, scale for objects; half_width, entry for buildings; size, turn, kind for trees.
    set(ref, patch) {
      const found = item(ref);
      if (!found) return false;
      if (ref.list === 'structures') { if ('turn' in patch) run(() => { town.structures.tower_turn = patch.turn; }); return true; }
      run(() => {
        if (ref.list !== 'trees') return Object.assign(found, patch);
        for (const [name, slot] of [['size', 2], ['turn', 3], ['kind', 4]]) if (name in patch) found[slot] = patch[name];
      });
      return true;
    },
    addObject(model, x, z, rot = 0, scale = 1) {
      if (town.objects.length >= LIMITS.objects) return undefined;
      return run(() => { town.objects.push({ model, at: place(x, z), rot, scale }); return { list: 'objects', index: town.objects.length - 1 }; });
    },
    // A building is a street frontage, so it brings its door and its sign key.
    addBuilding(model, x, z, halfWidth = 2) {
      if (town.buildings.length >= LIMITS.buildings) return undefined;
      return run(() => {
        const at = place(x, z);
        let sign = `town/${model}/${at[0]}/${at[1]}`;
        for (let n = 2; town.buildings.some(b => b.sign === sign); n++) sign = `town/${model}/${at[0]}/${at[1]}/${n}`;
        town.buildings.push({ model, at, half_width: halfWidth, entry: 0, sign });
        return { list: 'buildings', index: town.buildings.length - 1 };
      });
    },
    addTree(x, z, size = 1, turn = 0, kind = 0) {
      if (town.trees.length >= LIMITS.trees) return undefined;
      return run(() => { town.trees.push([...place(x, z), size, turn, kind]); return { list: 'trees', index: town.trees.length - 1 }; });
    },
    addLantern(x, z) {
      if (town.lanterns.length >= LIMITS.lanterns) return undefined;
      return run(() => { town.lanterns.push(place(x, z)); return { list: 'lanterns', index: town.lanterns.length - 1 }; });
    },
    // A path starts with two points; extend it by clicking on.
    addPath(from, to) {
      if (town.paths.length >= LIMITS.paths) return undefined;
      return run(() => { town.paths.push([place(...from), place(...to)]); return { list: 'paths', index: town.paths.length - 1, point: 1 }; });
    },
    extendPath(index, x, z) {
      const path = town.paths[index];
      if (!path || path.length >= LIMITS.pathPoints) return undefined;
      return run(() => { path.push(place(x, z)); return { list: 'paths', index, point: path.length - 1 }; });
    },
    duplicate(ref, dx = 1, dz = 1) {
      const found = item(ref);
      if (!found || ref.list === 'fountain' || ref.list === 'structures' || ref.list === 'paths') return undefined;
      return run(() => {
        const [x, z] = api.at(ref);
        if (ref.list === 'objects') {
          const made = api.addObject(found.model, x + dx, z + dz, found.rot ?? 0, found.scale ?? 1);
          for (const field of ['y', 'solid']) if (found[field] !== undefined) town.objects[made.index][field] = found[field];
          return made;
        }
        if (ref.list === 'trees') return api.addTree(x + dx, z + dz, found[2], found[3], found[4]);
        if (ref.list === 'lanterns') return api.addLantern(x + dx, z + dz);
        const made = api.addBuilding(found.model, x + dx, z + dz, found.half_width);
        town.buildings[made.index].entry = found.entry;
        return made;
      });
    },
    // The fountain stays: the town is built around it. A path keeps two points.
    remove(ref) {
      if (ref.list === 'fountain' || ref.list === 'structures' || !exists(ref)) return false;
      if (ref.list === 'paths' && ref.point !== undefined && town.paths[ref.index].length <= 2) ref = { list: 'paths', index: ref.index };
      run(() => {
        if (ref.list === 'paths' && ref.point !== undefined) town.paths[ref.index].splice(ref.point, 1);
        else town[ref.list].splice(ref.index, 1);
      });
      return true;
    },
    undo() {
      const before = undoStack.pop();
      if (before === undefined) return false;
      redoStack.push(text());
      town = JSON.parse(before);
      changed();
      return true;
    },
    redo() {
      const after = redoStack.pop();
      if (after === undefined) return false;
      undoStack.push(text());
      town = JSON.parse(after);
      changed();
      return true;
    },
  };
  return api;
}
