// Editing state for a world: the hex grid maths and every change as an undoable step.
// No DOM and no three.js, so Node tests drive it directly.
import { distance, emptyWorld, GROUNDS, LIMITS, PATH_KINDS, validateWorld } from './world-schema.js';

export const WIDTH = 0.92;
export const ROW = WIDTH * 0.8660254;
export const STEP = 0.18;
export const WATER_TOP = -0.08;

const mod2 = row => ((row % 2) + 2) % 2;
export const key = (column, row) => `${column},${row}`;

// Same maths as src/farm/hex.rs: the middle of a cell, and the cell holding a point.
export function center(column, row) {
  return [(column + 0.5 * mod2(row)) * WIDTH, row * ROW];
}
export function cellAt(x, z) {
  const guess = Math.round(z / ROW);
  let best;
  for (const row of [guess - 1, guess, guess + 1]) {
    const column = Math.round(x / WIDTH - 0.5 * mod2(row));
    const [cx, cz] = center(column, row);
    const distance = (cx - x) ** 2 + (cz - z) ** 2;
    if (!best || distance < best.distance) best = { column, row, distance };
  }
  return [best.column, best.row];
}
// Cells whose middle lies within `radius` cells of the middle of (column, row); radius 1 is one cell.
export function brush(column, row, radius) {
  const [x, z] = center(column, row);
  const reach = (radius - 0.5) * WIDTH + 1e-6;
  const found = [];
  for (let r = row - radius; r <= row + radius; r++) {
    for (let c = column - radius - 1; c <= column + radius + 1; c++) {
      const [cx, cz] = center(c, r);
      if (Math.hypot(cx - x, cz - z) <= reach) found.push([c, r]);
    }
  }
  return found;
}
// The cells of a straight hex line from one cell to the other, every step touching the last.
export function cellLine(from, to) {
  const cube = ([column, row]) => { const x = column - (row - (row & 1)) / 2; return [x, -x - row, row]; };
  const [a, b] = [cube(from), cube(to)];
  const steps = distance(from, to);
  const round = ([x, y, z]) => {
    let [rx, ry, rz] = [Math.round(x), Math.round(y), Math.round(z)];
    const [dx, dy, dz] = [Math.abs(rx - x), Math.abs(ry - y), Math.abs(rz - z)];
    if (dx > dy && dx > dz) rx = -ry - rz; else if (dy > dz) ry = -rx - rz; else rz = -rx - ry;
    return [rx + (rz - (rz & 1)) / 2 + 0, rz + 0];
  };
  const cells = [];
  for (let i = 0; i <= steps; i++) {
    const t = steps ? i / steps : 0;
    cells.push(round(a.map((value, axis) => value + (b[axis] - value) * t + 1e-6 * (axis + 1))));
  }
  return cells;
}
const SIDES = [[1, 0], [0.5, 0.8660254], [-0.5, 0.8660254], [-1, 0], [-0.5, -0.8660254], [0.5, -0.8660254]];
// The cell across one of the six sides of a cell, sides counted as in src/farm/hex.rs.
export function beside([column, row], side) {
  const [x, z] = center(column, row);
  return cellAt(x + SIDES[side][0] * WIDTH, z + SIDES[side][1] * WIDTH);
}
export const sideToward = (from, to) => [0, 1, 2, 3, 4, 5].find(side => beside(from, side).join() === to.join()) ?? -1;

// Where a line's pieces stand: a fence has an arm on each side its cell joins, an end running
// straight on; a hedge has one piece a cell, lying along the line.
export function pieces(kind, points) {
  const out = [];
  points.forEach((cell, i) => {
    const toward = [points[i - 1], points[i + 1]].filter(Boolean).map(other => sideToward(cell, other)).filter(side => side >= 0);
    if (kind === 'fence') {
      const sides = new Set(toward);
      if (sides.size === 1) sides.add((toward[0] + 3) % 6);
      sides.forEach(side => out.push({ cell, side }));
    } else if (kind === 'hedge') out.push({ cell, side: toward[toward.length - 1] ?? 0 });
  });
  return out;
}
export const topOf = (ground, height) => (ground === 'water' ? WATER_TOP : height * STEP);

export function createEditor(world = emptyWorld()) {
  const cells = new Map();
  const props = new Map();
  const paths = new Map();
  let pathSeq = 0;
  const table = kind => (kind === 'cell' ? cells : kind === 'prop' ? props : paths);
  let meta = {};
  const undoStack = [];
  const redoStack = [];
  let open;
  const listeners = new Set();
  const changed = () => listeners.forEach(listener => listener());

  function load(next) {
    const { cells: c, props: p, paths: lines = [], ...rest } = next;
    meta = rest;
    cells.clear();
    props.clear();
    paths.clear();
    for (const [column, row, ground, height] of c) cells.set(key(column, row), { column, row, ground, height });
    for (const prop of p) props.set(key(prop.column, prop.row), { ...prop });
    for (const line of lines) paths.set(`p${pathSeq++}`, { kind: line.kind, points: line.points.map(point => [...point]) });
    undoStack.length = 0;
    redoStack.length = 0;
    open = undefined;
    changed();
  }
  load(world);

  // A step records, for each cell and prop it touches, what was there before and after.
  const snapshot = (kind, k) => {
    const found = table(kind).get(k);
    return found ? { ...found } : undefined;
  };
  function touch(step, kind, k) {
    const id = `${kind}:${k}`;
    if (!step.before.has(id)) step.before.set(id, snapshot(kind, k));
  }
  function put(step, kind, k, value) {
    touch(step, kind, k);
    const target = table(kind);
    if (value) target.set(k, value);
    else target.delete(k);
  }
  function settle(step) {
    step.after = new Map();
    for (const id of step.before.keys()) {
      const [kind, k] = [id.slice(0, id.indexOf(':')), id.slice(id.indexOf(':') + 1)];
      step.after.set(id, snapshot(kind, k));
    }
    const same = [...step.before].every(([id, before]) => JSON.stringify(before) === JSON.stringify(step.after.get(id)));
    return !same;
  }
  const restore = (from) => {
    for (const [id, value] of from) {
      const kind = id.slice(0, id.indexOf(':'));
      const k = id.slice(id.indexOf(':') + 1);
      const target = table(kind);
      if (value) target.set(k, { ...value });
      else target.delete(k);
    }
  };

  // Everything one stroke (a drag) does is one undo step. begin() ... end(), or run a single op alone.
  function begin(label) {
    open = { label, before: new Map() };
  }
  function end() {
    const step = open;
    open = undefined;
    if (!step || !settle(step)) return false;
    undoStack.push(step);
    redoStack.length = 0;
    changed();
    return true;
  }
  function run(label, work) {
    const nested = Boolean(open);
    if (!nested) begin(label);
    work(open);
    if (!nested) end();
    else changed();
  }

  const groundAt = (column, row) => cells.get(key(column, row));
  const inReach = (column, row) => Math.abs(column) <= LIMITS.extent && Math.abs(row) <= LIMITS.extent;

  return {
    get name() { return meta.name; },
    set name(value) { meta.name = value; changed(); },
    cells, props, paths,
    onChange(listener) { listeners.add(listener); return () => listeners.delete(listener); },
    load,
    toWorld() {
      const sorted = [...cells.values()].sort((a, b) => a.row - b.row || a.column - b.column);
      return {
        ...meta,
        cells: sorted.map(c => [c.column, c.row, c.ground, c.height]),
        props: [...props.values()].sort((a, b) => a.row - b.row || a.column - b.column).map(({ id, column, row, rot, scale }) => (scale === undefined ? { id, column, row, rot } : { id, column, row, rot, scale })),
        paths: [...paths.values()].map(({ kind, points }) => ({ kind, points })),
      };
    },
    begin, end,
    // Paints ground over the listed cells, creating cells where none exist. A prop on a cell
    // that becomes water is removed with it.
    paint(list, ground) {
      if (!GROUNDS.includes(ground)) return;
      run('Paint', step => {
        for (const [column, row] of list) {
          if (!inReach(column, row)) continue;
          const k = key(column, row);
          const before = cells.get(k);
          if (!before && cells.size >= LIMITS.cells) continue;
          put(step, 'cell', k, { column, row, ground, height: before?.height ?? 0 });
          if (ground === 'water' && props.has(k)) put(step, 'prop', k, undefined);
        }
      });
    },
    // Moves existing cells up or down by `delta` steps.
    raise(list, delta) {
      run(delta > 0 ? 'Raise' : 'Lower', step => {
        for (const [column, row] of list) {
          const k = key(column, row);
          const before = cells.get(k);
          if (!before || before.ground === 'water') continue;
          const height = Math.max(LIMITS.height[0], Math.min(LIMITS.height[1], before.height + delta));
          put(step, 'cell', k, { ...before, height });
        }
      });
    },
    // Puts a prop on dry ground, replacing whatever stood there. Returns whether it was placed.
    place(id, column, row, rot = 0, scale) {
      const ground = groundAt(column, row);
      if (!ground || ground.ground === 'water' || props.size >= LIMITS.props && !props.has(key(column, row))) return false;
      run('Place', step => {
        const prop = { id, column, row, rot: ((rot % 6) + 6) % 6 };
        if (scale !== undefined) prop.scale = scale;
        put(step, 'prop', key(column, row), prop);
      });
      return true;
    },
    turn(column, row, by = 1) {
      const prop = props.get(key(column, row));
      if (!prop) return false;
      run('Rotate', step => put(step, 'prop', key(column, row), { ...prop, rot: (((prop.rot + by) % 6) + 6) % 6 }));
      return true;
    },
    // Draws a line of fence, path or hedge along touching cells that all have ground.
    line(kind, points) {
      if (!PATH_KINDS.includes(kind) || points.length < 2 || points.length > LIMITS.points || paths.size >= LIMITS.paths) return false;
      if (!points.every(([column, row]) => cells.has(key(column, row)))) return false;
      run('Line', step => put(step, 'path', `p${pathSeq++}`, { kind, points: points.map(point => [...point]) }));
      return true;
    },
    // Removes a prop; with none there, the lines through the cell; with none, the ground itself.
    erase(list) {
      const through = k => [...paths].filter(([, line]) => line.points.some(([column, row]) => key(column, row) === k)).map(([id]) => id);
      run('Erase', step => {
        for (const [column, row] of list) {
          const k = key(column, row);
          if (props.has(k)) put(step, 'prop', k, undefined);
          else if (through(k).length) through(k).forEach(id => put(step, 'path', id, undefined));
          else if (cells.has(k)) put(step, 'cell', k, undefined);
        }
      });
    },
    get canUndo() { return undoStack.length > 0; },
    get canRedo() { return redoStack.length > 0; },
    undo() {
      const step = undoStack.pop();
      if (!step) return false;
      restore(step.before);
      redoStack.push(step);
      changed();
      return true;
    },
    redo() {
      const step = redoStack.pop();
      if (!step) return false;
      restore(step.after);
      undoStack.push(step);
      changed();
      return true;
    },
    check(assets) { return validateWorld(this.toWorld(), assets); },
  };
}

// A new world: a small lawn to build on.
export function lawn(name = 'New world', columns = 13, rows = 9) {
  const world = emptyWorld(name);
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) world.cells.push([column - (columns >> 1), row - (rows >> 1), 'grass', 0]);
  }
  return world;
}
