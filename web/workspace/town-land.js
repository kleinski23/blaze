// The lie of the land, as src/world/relief.rs works it out from town.json's `land`:
// how high the ground stands anywhere, and where a bridge sits on a ravine.
// Angles are degrees on the ground, from east towards south.
const CLIFF = 0.6;
const RAMP = 3.6;
const DEPTH = 1.7;
export const RAVINE_HALF = 1.3;
const WALL = 0.75;
export const BRIDGE = { long: 1.85, wide: 0.8 };
const BEDS = [-15.5, 8, -0.5, 23.5];
const YARD = -8;
const EASE = 3;

const ease = value => { const t = Math.max(0, Math.min(1, value)); return t * t * (3 - 2 * t); };
const clamp = (value, low, high) => Math.max(low, Math.min(high, value));

// The nearest spot to `p` on the leg from `a` to `b`, and how far off it is.
export function off(p, a, b) {
  const [dx, dz] = [b[0] - a[0], b[1] - a[1]];
  const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz || 1), 0, 1);
  const at = [a[0] + dx * t, a[1] + dz * t];
  return { at, gap: Math.hypot(p[0] - at[0], p[1] - at[1]) };
}

// The nearest spot on any of the lines, with which line and which leg it is on.
export function nearLine(lines, p) {
  let best;
  lines.forEach((line, index) => {
    for (let leg = 1; leg < line.length; leg++) {
      const found = off(p, line[leg - 1], line[leg]);
      if (!(best?.gap <= found.gap)) best = { ...found, index, leg };
    }
  });
  return best;
}

// Metres to the nearest ravine, worked out for every corner of the ground at each drag, so without waste.
function toRavine(ravines, x, z) {
  let best = Infinity;
  for (const line of ravines) for (let i = 1; i < line.length; i++) {
    const ax = line[i - 1][0], az = line[i - 1][1];
    const dx = line[i][0] - ax, dz = line[i][1] - az;
    const t = clamp(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz || 1), 0, 1);
    const ox = x - ax - dx * t, oz = z - az - dz * t;
    const gap = ox * ox + oz * oz;
    if (gap < best) best = gap;
  }
  return Math.sqrt(best);
}

export function lift(land, x, z) {
  if (x > YARD) return 0;
  const bx = x - clamp(x, BEDS[0], BEDS[2]), bz = z - clamp(z, BEDS[1], BEDS[3]);
  const beds = Math.sqrt(bx * bx + bz * bz);
  const free = ease(Math.min(YARD - x, beds) / EASE);
  if (free <= 0) return 0;
  let raised = 0;
  for (const [px, pz, top, height, ramp] of land.plateaus) {
    const [dx, dz] = [x - px, z - pz];
    const distance = Math.sqrt(dx * dx + dz * dz);
    if (distance > top + RAMP) continue;
    const way = ramp * Math.PI / 180;
    const facing = distance ? (dx * Math.cos(way) + dz * Math.sin(way)) / distance : 0;
    const slope = CLIFF + (RAMP - CLIFF) * ease((facing - 0.72) / 0.2);
    raised += height * ease((top + slope - distance) / slope);
  }
  for (const [hx, hz, radius, height] of land.hills) {
    const dx = x - hx, dz = z - hz;
    const gap = dx * dx + dz * dz;
    if (gap < radius * radius) raised += height * ease(1 - Math.sqrt(gap) / radius);
  }
  const cut = ease((RAVINE_HALF - toRavine(land.ravines, x, z)) / WALL);
  return free * (raised * (1 - cut) - DEPTH * cut);
}

// A bridge near a ravine sits square across it: [x, z, way], or nothing where there is none.
export function across(land, p, reach = 3) {
  const near = nearLine(land.ravines, p);
  if (!near || near.gap > reach) return undefined;
  const [a, b] = [land.ravines[near.index][near.leg - 1], land.ravines[near.index][near.leg]];
  const way = Math.atan2(b[1] - a[1], b[0] - a[0]) * 180 / Math.PI + 90;
  return [near.at[0], near.at[1], Math.round((way % 180 + 180) % 180)];
}

// The land feature under a spot of open ground: a ravine first, then the hill or plateau whose middle is nearest.
export function featureAt(land, x, z) {
  const ravine = nearLine(land.ravines, [x, z]);
  if (ravine?.gap < RAVINE_HALF + 0.4) return { list: 'ravines', index: ravine.index };
  let best;
  for (const list of ['plateaus', 'hills']) land[list].forEach(([hx, hz, radius], index) => {
    const share = Math.hypot(x - hx, z - hz) / radius;
    if (share < (list === 'hills' ? 0.85 : 1.15) && !(best?.share <= share)) best = { ref: { list, index }, share };
  });
  return best?.ref;
}
