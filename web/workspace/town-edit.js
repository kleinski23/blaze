// Editing state for the town (town.json): moves, additions and removals with undo.
// No DOM and no three.js, so Node tests drive it directly.
import { LIMITS, pointsOf, isModularHedge, retiredTownModel } from './town-schema.js';
import { across, nearLine, off } from './town-land.js';

export const snap = (value, step = 0.25) => Math.round(value / step) * step + 0;
const clamp = value => Math.max(-LIMITS.extent, Math.min(LIMITS.extent, value));
const copy = value => JSON.parse(JSON.stringify(value));
const round = value => Math.round(value * 1000) / 1000;
const DEFAULTS = { farmhouse: [-4.8, -11.2], stand: [2.4, -5.4], tower: [-24.6, 13.5], coop: [-10.95, -15.2], lighthouse: [-10, -25], campfire: [-4.8, -5.7], dock: [14.9, -25], greenhouse: [-11.4, -2.4], nursery: [-17.4, -7.4], shed: [-10.4, -9.8], terrace: [-21.2, 1.4], lounge: [7.8, -7], oak: [-15.5, 0.5], tower_turn: -0.25 };

// A drawn line with only the points its bends need: none strays more than `slack` metres from it.
export function simplify(points, slack) {
  if (points.length < 3) return points;
  const [first, last] = [points[0], points[points.length - 1]];
  let far = 0;
  let split = 0;
  points.forEach((p, i) => { const { gap } = off(p, first, last); if (gap > far) { far = gap; split = i; } });
  if (far <= slack) return [first, last];
  return [...simplify(points.slice(0, split + 1), slack), ...simplify(points.slice(split), slack).slice(1)];
}

// The nearest spot on any road within `reach` metres, so a new road joins the ones there.
export function nearRoad(paths, point, reach = 1) {
  const near = nearLine(paths.map(pointsOf), point);
  return near?.gap <= reach ? near.at : undefined;
}

const lengthOf = line => line.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - line[i][0], p[1] - line[i][1]), 0);

// What is left of a line outside a circle, as the pieces worth keeping. Nothing when it was not touched.
export function rub(line, [x, z], reach) {
  if (nearLine([line], [x, z]).gap >= reach) return undefined;
  const pieces = [[]];
  const outside = p => Math.hypot(p[0] - x, p[1] - z) >= reach - 1e-9;
  for (let i = 1; i < line.length; i++) {
    const [a, b] = [line[i - 1], line[i]];
    const [dx, dz, fx, fz] = [b[0] - a[0], b[1] - a[1], a[0] - x, a[1] - z];
    const [p, q] = [dx * dx + dz * dz || 1e-9, fx * dx + fz * dz];
    const root = Math.sqrt(Math.max(0, q * q - p * (fx * fx + fz * fz - reach * reach)));
    // Where the leg goes in and comes out of the circle, as shares of it.
    const cuts = [(-q - root) / p, (-q + root) / p].filter(t => root > 0 && t > 0 && t < 1);
    const stops = [0, ...cuts, 1].map(t => [a[0] + dx * t, a[1] + dz * t]);
    for (let s = 1; s < stops.length; s++) {
      const middle = [(stops[s - 1][0] + stops[s][0]) / 2, (stops[s - 1][1] + stops[s][1]) / 2];
      if (!outside(middle)) { if (pieces[pieces.length - 1].length) pieces.push([]); continue; }
      const piece = pieces[pieces.length - 1];
      if (!piece.length) piece.push(stops[s - 1]);
      piece.push(stops[s]);
    }
  }
  return pieces.filter(piece => piece.length > 1 && lengthOf(piece) >= 0.5);
}

// Rounds the corners of a line and keeps its ends.
export function smooth(line) {
  let round = line;
  for (let pass = 0; pass < 3 && round.length > 2; pass++) {
    round = [round[0], ...round.slice(1).flatMap((b, i) => {
      const a = round[i];
      const at = t => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
      return [...(i ? [at(0.25)] : []), ...(i < round.length - 2 ? [at(0.75)] : [])];
    }), round[round.length - 1]];
  }
  let slack = 0.04;
  let kept = simplify(round, slack);
  while (kept.length > LIMITS.pathPoints) kept = simplify(round, slack *= 1.5);
  return kept;
}

export const LAND_LISTS = ['plateaus', 'hills', 'ravines', 'bridges', 'boulders'];
// Where each changeable value of a record kept as numbers lies in it.
const SLOTS = { trees: { size: 2, turn: 3, kind: 4 }, plateaus: { radius: 2, height: 3, turn: 4 }, hills: { radius: 2, height: 3 }, bridges: { turn: 2 }, boulders: { size: 2 } };
const isLine = ref => ref.list === 'paths' || ref.list === 'ravines';
const same = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]) < 0.05;
const KEEP = 200;

// A reference to one thing: { list: 'fountain' }, { list, index } for buildings, objects, trees, lanterns,
// land features and whole roads and ravines, and { list, index, point } for one point of a road or ravine.
export function createTownEditor(initial, builtInLand = {}) {
  let town;
  const undoStack = [];
  const redoStack = [];
  const listeners = new Set();
  let open;
  const fill = next => {
    town = copy(next);
    for (const list of ['objects', 'trees', 'paths', 'lanterns']) town[list] ??= [];
    town.fields ??= [{ at: [-8, 11.25], width: 15, depth: 6.5 }, { at: [-8, 20], width: 15, depth: 7 }];
    town.structures = { ...DEFAULTS, ...town.structures };
    town.land ??= copy(builtInLand);
    for (const list of LAND_LISTS) town.land[list] ??= [];
  };
  fill(initial);
  const changed = () => listeners.forEach(listener => listener());
  const text = () => JSON.stringify(town);
  const listOf = name => (LAND_LISTS.includes(name) ? town.land[name] : town[name]);
  const item = ref => (ref.list === 'fountain' ? town.fountain : ref.list === 'structures' ? town.structures[ref.key] : ref.list === 'paths' ? pointsOf(town.paths[ref.index]) : listOf(ref.list)?.[ref.index]);
  const exists = ref => Boolean(item(ref)) && (ref.point === undefined || Boolean(item(ref)[ref.point]));

  // Everything between begin and end is one step to undo, told by its label.
  function begin(label = 'edit') { open ??= { town: text(), label }; }
  function end() {
    const before = open;
    open = undefined;
    if (before === undefined || before.town === text()) return false;
    undoStack.push(before);
    if (undoStack.length > KEEP) undoStack.shift();
    redoStack.length = 0;
    changed();
    return true;
  }
  const run = (label, work) => { const nested = open !== undefined; begin(label); const result = work(); if (nested) changed(); else end(); return result; };
  const place = (x, z) => [round(clamp(x)), round(clamp(z))];
  const add = (label, list, record) => {
    const into = listOf(list);
    if (into.length >= (LIMITS[list] ?? LIMITS.land)) return undefined;
    return run(label, () => { into.push(record); return { list, index: into.length - 1 }; });
  };
  // Changes a ravine, and carries the bridges on it along.
  const withBridges = work => {
    const on = town.land.bridges.map(bridge => nearLine(town.land.ravines, bridge)?.gap < 0.9);
    work();
    town.land.bridges.forEach((bridge, i) => { const seat = on[i] && across(town.land, bridge, 8); if (seat) town.land.bridges[i] = [...place(seat[0], seat[1]), seat[2]]; });
  };
  const reshape = (label, ref, work) => run(label, () => (ref.list === 'ravines' ? withBridges(work) : work()));
  const setLine = (ref, points) => { const line = item(ref); line.splice(0, line.length, ...points.map(([x, z]) => place(x, z))); };
  // A drawn line with no more points than it needs.
  const drawnLine = drawn => {
    let slack = 0.3;
    let line = simplify(drawn, slack);
    while (line.length > LIMITS.pathPoints) line = simplify(drawn, slack *= 1.5);
    return lengthOf(line) < 1 ? undefined : line.map(([x, z]) => place(x, z));
  };

  const api = {
    onChange(listener) { listeners.add(listener); return () => listeners.delete(listener); },
    get town() { return town; },
    get canUndo() { return undoStack.length > 0; },
    get canRedo() { return redoStack.length > 0; },
    get undoLabel() { return undoStack[undoStack.length - 1]?.label; },
    get redoLabel() { return redoStack[redoStack.length - 1]?.label; },
    toTown() { return copy(town); },
    setActivity(activity) { run('change town activity', () => { town.activity = copy(activity); }); },
    load(next) { fill(next); undoStack.length = 0; redoStack.length = 0; open = undefined; changed(); },
    // Another town in place of this one, which undo brings back.
    replace(next, label) { open = undefined; run(label, () => { fill(next); town.objects = town.objects.filter(o => !retiredTownModel(o.model)); }); },
    // The steps taken, to pick up after the page was left; only good for the town they led to.
    steps(most = 40) { return { town: text(), undo: undoStack.slice(-most), redo: redoStack.slice(-most) }; },
    resume(steps) {
      if (!Array.isArray(steps?.undo) || !Array.isArray(steps.redo) || steps.town !== text()) return false;
      undoStack.splice(0, undoStack.length, ...steps.undo);
      redoStack.splice(0, redoStack.length, ...steps.redo);
      return true;
    },
    exists,
    // The raw record for buildings, objects and the fountain; the points of a road or ravine; the rest are arrays.
    get: ref => item(ref),
    // Where it stands, as [x, z].
    at(ref) {
      const found = item(ref);
      if (!found) return undefined;
      if (isLine(ref)) return found[ref.point ?? 0];
      return Array.isArray(found) ? [found[0], found[1]] : found.at;
    },
    begin, end,
    // Moves a thing to a spot (metres), optionally snapped to a grid. A whole road moves by its first point.
    move(ref, x, z, step = 0) {
      if (!exists(ref)) return false;
      const [px, pz] = place(step ? snap(x, step) : x, step ? snap(z, step) : z);
      reshape('move', ref, () => {
        const found = item(ref);
        if (ref.list === 'structures') town.structures[ref.key] = [px, pz];
        else if (isLine(ref)) {
          if (ref.point === undefined) { const [dx, dz] = [px - found[0][0], pz - found[0][1]]; return setLine(ref, found.map(p => [p[0] + dx, p[1] + dz])); }
          const was = found[ref.point];
          // Roads that meet at this point stay joined there.
          if (ref.list === 'paths') town.paths.map(pointsOf).forEach(line => line.forEach((p, i) => { if (line !== found && same(p, was)) line[i] = [px, pz]; }));
          found[ref.point] = [px, pz];
        } else if (Array.isArray(found)) {
          const seat = ref.list === 'bridges' && across(town.land, [px, pz]);
          found.splice(0, 2, px, pz);
          if (seat) found.splice(0, 3, ...place(seat[0], seat[1]), seat[2]);
        } else found.at = [px, pz];
      });
      return true;
    },
    // Changes fields: rot, scale for objects; half_width, entry for buildings; size, turn, kind for trees;
    // radius, height, turn, size for the land.
    set(ref, patch, label = 'change') {
      const found = item(ref);
      if (!found) return false;
      if (ref.list === 'structures') { if ('turn' in patch) run('turn', () => { town.structures.tower_turn = patch.turn; }); return true; }
      run(label, () => {
        if (!SLOTS[ref.list]) return Object.assign(found, patch);
        for (const [name, slot] of Object.entries(SLOTS[ref.list])) if (name in patch) found[slot] = patch[name];
      });
      return true;
    },
    removeRetired() {
      run('remove town trees and hedges', () => { town.objects = town.objects.filter(o => !retiredTownModel(o.model)); });
    },
    addField: (x, z) => add('field', 'fields', { at: place(x, z), width: 15, depth: 7 }),
    addObject: (model, x, z, rot = 0, scale = 1) => add('placing', 'objects', { model, at: place(x, z), rot, scale }),
    // A building is a street frontage, so it brings its door and its sign key.
    addBuilding(model, x, z, halfWidth = 2) {
      const at = place(x, z);
      let sign = `town/${model}/${at[0]}/${at[1]}`;
      for (let n = 2; town.buildings.some(b => b.sign === sign); n++) sign = `town/${model}/${at[0]}/${at[1]}/${n}`;
      return add('placing', 'buildings', { model, at, half_width: halfWidth, entry: 0, sign });
    },
    addTree: (x, z, size = 1, turn = 0, kind = 0) => add('placing', 'trees', [...place(x, z), size, turn, kind]),
    addLantern: (x, z) => add('placing', 'lanterns', place(x, z)),
    addHill: (x, z, radius = 4, height = 1.5) => add(height < 0 ? 'hollow' : 'hill', 'hills', [...place(x, z), radius, height]),
    addPlateau: (x, z, radius = 3.4, height = 1.5, ramp = 0) => add('plateau', 'plateaus', [...place(x, z), radius, height, ramp]),
    addBoulder: (x, z, size = 1.6) => add('placing', 'boulders', [...place(x, z), size]),
    // A bridge near a ravine lands square across it.
    addBridge(x, z, way = 0) {
      const seat = across(town.land, [x, z]) ?? [x, z, way];
      return add('bridge', 'bridges', [...place(seat[0], seat[1]), seat[2]]);
    },
    addRavine(drawn) {
      const line = drawn.length > 1 && drawnLine(drawn);
      return line ? add('ravine', 'ravines', line) : undefined;
    },
    // The surface of a road; '' is the worn country path.
    kind: ref => town.paths[ref.index]?.kind ?? '',
    setKind(ref, kind) {
      const points = ref.list === 'paths' && item({ list: 'paths', index: ref.index });
      if (!points) return false;
      run('road type', () => { town.paths[ref.index] = kind ? { kind, points } : points; });
      return true;
    },
    // A path starts with two points; extend it by clicking on.
    addPath(from, to, kind = '') {
      const points = [place(...from), place(...to)];
      const made = add('road', 'paths', kind ? { kind, points } : points);
      return made && { ...made, point: 1 };
    },
    // A road from the points of a drawn line. Its ends join any road close by, and one drawn on
    // from the end of a road of its own kind makes that road longer.
    addRoad(drawn, kind = '') {
      if (drawn.length < 2) return undefined;
      const points = drawn.slice();
      for (const end of [0, points.length - 1]) points[end] = nearRoad(town.paths, points[end]) ?? points[end];
      const road = drawnLine(points);
      if (!road) return undefined;
      for (const [index, path] of town.paths.entries()) {
        const old = pointsOf(path);
        if ((path.kind ?? '') !== kind || old.length + road.length - 1 > LIMITS.pathPoints) continue;
        const [first, last] = [old[0], old[old.length - 1]];
        const longer = same(last, road[0]) ? [...old, ...road.slice(1)]
          : same(first, road[0]) ? [...road.slice(1).reverse(), ...old]
            : same(last, road[road.length - 1]) ? [...old, ...road.slice(0, -1).reverse()]
              : same(first, road[road.length - 1]) ? [...road.slice(0, -1), ...old] : undefined;
        if (longer) return run('road', () => { setLine({ list: 'paths', index }, longer); return { list: 'paths', index }; });
      }
      return add('road', 'paths', kind ? { kind, points: road } : road);
    },
    extendPath(index, x, z) {
      const path = item({ list: 'paths', index });
      if (!path || path.length >= LIMITS.pathPoints) return undefined;
      return run('road', () => { path.push(place(x, z)); return { list: 'paths', index, point: path.length - 1 }; });
    },
    // Draws a road or ravine on to another point.
    insertEnd(ref, x, z) {
      const line = item(ref);
      if (!line || line.length >= LIMITS.pathPoints) return false;
      reshape(ref.list === 'paths' ? 'road' : 'ravine', ref, () => { line.push(place(x, z)); });
      return true;
    },
    // A new bend in a road or ravine, between point `before` and the next.
    insertPoint(ref, before, x, z) {
      const line = item(ref);
      if (!line || line.length >= LIMITS.pathPoints || !line[before + 1]) return undefined;
      reshape('bend', ref, () => { line.splice(before + 1, 0, place(x, z)); });
      return { list: ref.list, index: ref.index, point: before + 1 };
    },
    smooth(ref) { const line = isLine(ref) && item(ref); if (line) reshape('rounding', ref, () => setLine(ref, smooth(line))); },
    straighten(ref) { const line = isLine(ref) && item(ref); if (line) reshape('straightening', ref, () => setLine(ref, [line[0], line[line.length - 1]])); },
    // Rubs out the roads, trees, lamps and decorations under a round eraser. Says whether anything went.
    erase(x, z, reach) {
      const before = text();
      const paths = town.paths.flatMap(path => {
        const pieces = rub(pointsOf(path), [x, z], reach);
        return pieces ? pieces.map(piece => { const points = piece.map(p => place(...p)); return path.kind ? { kind: path.kind, points } : points; }) : [path];
      }).slice(0, LIMITS.paths);
      const clear = at => Math.hypot(at[0] - x, at[1] - z) >= reach;
      const next = { paths, objects: town.objects.filter(o => clear(o.at)), trees: town.trees.filter(clear), lanterns: town.lanterns.filter(clear) };
      if (JSON.stringify({ ...town, ...next }) === before) return false;
      run('erasing', () => Object.assign(town, next));
      return true;
    },
    stack(ref, height) {
      const found = ref?.list === 'objects' && item(ref);
      if (!found || !isModularHedge(found.model) || !Number.isFinite(height) || height <= 0) return undefined;
      const above = round((found.y ?? 0) + height * (found.scale ?? 1));
      if (above > 20) return undefined;
      return run('stack hedge', () => {
        const made = api.duplicate(ref, 0, 0);
        if (made) api.set(made, { y: above });
        return made;
      });
    },
    duplicate(ref, dx = 1, dz = 1) {
      const found = item(ref);
      if (!found || ref.list === 'fountain' || ref.list === 'structures') return undefined;
      return run('copy', () => {
        if (isLine(ref)) {
          const points = found.map(p => place(p[0] + dx, p[1] + dz));
          return add('copy', ref.list, ref.list === 'paths' && api.kind(ref) ? { kind: api.kind(ref), points } : points);
        }
        const [x, z] = api.at(ref);
        if (ref.list === 'buildings') {
          const made = api.addBuilding(found.model, x + dx, z + dz, found.half_width);
          if (!made) return undefined;
          town.buildings[made.index].entry = found.entry;
          if (found.rot) town.buildings[made.index].rot = found.rot;
          return made;
        }
        const record = copy(found);
        if (Array.isArray(record)) record.splice(0, 2, ...place(x + dx, z + dz)); else record.at = place(x + dx, z + dz);
        return add('copy', ref.list, record);
      });
    },
    // The fountain stays: the town is built around it. A road keeps two points.
    remove(ref) {
      if (ref.list === 'fountain' || ref.list === 'structures' || !exists(ref)) return false;
      if (isLine(ref) && ref.point !== undefined && item(ref).length <= 2) ref = { list: ref.list, index: ref.index };
      run('delete', () => {
        if (ref.point !== undefined) return reshape('delete', ref, () => { item(ref).splice(ref.point, 1); });
        // A ravine takes the bridges over it along.
        if (ref.list === 'ravines') town.land.bridges = town.land.bridges.filter(bridge => !(nearLine([item(ref)], bridge).gap < 0.9));
        listOf(ref.list).splice(ref.index, 1);
      });
      return true;
    },
    undo() {
      const before = undoStack.pop();
      if (before === undefined) return false;
      redoStack.push({ town: text(), label: before.label });
      town = JSON.parse(before.town);
      changed();
      return true;
    },
    redo() {
      const after = redoStack.pop();
      if (after === undefined) return false;
      undoStack.push({ town: text(), label: after.label });
      town = JSON.parse(after.town);
      changed();
      return true;
    },
  };
  return api;
}
