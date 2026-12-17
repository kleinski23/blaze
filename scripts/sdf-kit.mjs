// SDF prop kit: seeded recipes become low-poly, flat-shaded, vertex-coloured GLBs.
//   node scripts/sdf-kit.mjs            writes assets/farm/sdf/*.glb and kit.json
//   node scripts/sdf-kit.mjs hedge      only the named recipes
// Each prop stands on y = 0, centred on its cell, and uses one material, so the game's painted
// grain shader and the workspace viewer treat it like any other model.
import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const outDir = join(root, 'assets/farm/sdf');
export const MAX_TRIANGLES = 1400;

// ---- random and noise ------------------------------------------------------------------
export function random(seed) {
  let a = (seed * 2654435761 + 0x9e3779b9) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function hash(x, y, z, seed) {
  let h = (Math.imul(x, 374761393) + Math.imul(y, 668265263) + Math.imul(z, 2147483647) + Math.imul(seed, 1274126177)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function noise(x, y, z, seed) {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const [fx, fy, fz] = [x - ix, y - iy, z - iz].map(t => t * t * (3 - 2 * t));
  const corner = (dx, dy, dz) => hash(ix + dx, iy + dy, iz + dz, seed);
  const lerp = (a, b, t) => a + (b - a) * t;
  return lerp(
    lerp(lerp(corner(0, 0, 0), corner(1, 0, 0), fx), lerp(corner(0, 1, 0), corner(1, 1, 0), fx), fy),
    lerp(lerp(corner(0, 0, 1), corner(1, 0, 1), fx), lerp(corner(0, 1, 1), corner(1, 1, 1), fx), fy), fz);
}

// ---- signed distance shapes: negative inside, in metres -----------------------------------
export const sphere = (c, r) => p => Math.hypot(p[0] - c[0], p[1] - c[1], p[2] - c[2]) - r;
export const ellipsoid = (c, r) => p => {
  const q = [(p[0] - c[0]) / r[0], (p[1] - c[1]) / r[1], (p[2] - c[2]) / r[2]];
  return (Math.hypot(...q) - 1) * Math.min(...r);
};
export const roundBox = (c, h, round) => p => {
  const q = [Math.abs(p[0] - c[0]) - h[0] + round, Math.abs(p[1] - c[1]) - h[1] + round, Math.abs(p[2] - c[2]) - h[2] + round];
  return Math.hypot(Math.max(q[0], 0), Math.max(q[1], 0), Math.max(q[2], 0)) + Math.min(Math.max(...q), 0) - round;
};
export const capsule = (a, b, r) => p => {
  const ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
  const ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
  const t = Math.max(0, Math.min(1, (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (ab[0] ** 2 + ab[1] ** 2 + ab[2] ** 2)));
  return Math.hypot(ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t) - r;
};
// Smooth union: shapes melt together over a distance k.
export const blend = (k, ...shapes) => p => shapes.map(shape => shape(p)).reduce((a, b) => {
  const h = Math.max(k - Math.abs(a - b), 0) / k;
  return Math.min(a, b) - h * h * k * 0.25;
});
export const bumpy = (shape, seed, size, amount) => p => shape(p) + (noise(p[0] / size, p[1] / size, p[2] / size, seed) - 0.5) * amount;
// Cuts everything below the ground so a prop sits flat on it.
export const grounded = shape => p => Math.max(shape(p), -p[1]);

// ---- surface nets: a mesh from a distance function ---------------------------------------
// Returns flat triangles as an array of three [x, y, z] points, wound outward.
export function mesh(field, low, high, cell) {
  const n = [0, 1, 2].map(axis => Math.ceil((high[axis] - low[axis]) / cell) + 1);
  const at = (i, j, k) => [low[0] + i * cell, low[1] + j * cell, low[2] + k * cell];
  const values = new Float64Array(n[0] * n[1] * n[2]);
  const slot = (i, j, k) => (k * n[1] + j) * n[0] + i;
  for (let k = 0; k < n[2]; k++) for (let j = 0; j < n[1]; j++) for (let i = 0; i < n[0]; i++) values[slot(i, j, k)] = field(at(i, j, k));
  const corners = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1], [1, 1, 1]];
  const edges = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
  const vertex = new Map();
  const points = [];
  for (let k = 0; k < n[2] - 1; k++) for (let j = 0; j < n[1] - 1; j++) for (let i = 0; i < n[0] - 1; i++) {
    const d = corners.map(([a, b, c]) => values[slot(i + a, j + b, k + c)]);
    const inside = d.filter(v => v < 0).length;
    if (inside === 0 || inside === 8) continue;
    const sum = [0, 0, 0];
    let count = 0;
    for (const [a, b] of edges) {
      if ((d[a] < 0) === (d[b] < 0)) continue;
      const t = d[a] / (d[a] - d[b]);
      for (let axis = 0; axis < 3; axis++) sum[axis] += corners[a][axis] + (corners[b][axis] - corners[a][axis]) * t;
      count++;
    }
    vertex.set(slot(i, j, k), points.length);
    points.push(at(i + sum[0] / count, j + sum[1] / count, k + sum[2] / count));
  }
  const triangles = [];
  const quad = (a, b, c, d, flip) => {
    if (a === undefined || b === undefined || c === undefined || d === undefined) return;
    const [p, q, r, s] = [points[a], points[b], points[c], points[d]];
    triangles.push(flip ? [p, r, q] : [p, q, r], flip ? [p, s, r] : [p, r, s]);
  };
  for (let k = 1; k < n[2] - 1; k++) for (let j = 1; j < n[1] - 1; j++) for (let i = 1; i < n[0] - 1; i++) {
    const here = values[slot(i, j, k)] < 0;
    const v = (a, b, c) => vertex.get(slot(i + a, j + b, k + c));
    if (here !== (values[slot(i + 1, j, k)] < 0)) quad(v(0, -1, -1), v(0, 0, -1), v(0, 0, 0), v(0, -1, 0), here);
    if (here !== (values[slot(i, j + 1, k)] < 0)) quad(v(-1, 0, -1), v(-1, 0, 0), v(0, 0, 0), v(0, 0, -1), here);
    if (here !== (values[slot(i, j, k + 1)] < 0)) quad(v(-1, -1, 0), v(0, -1, 0), v(0, 0, 0), v(-1, 0, 0), here);
  }
  // Wind each face to look away from the inside, whatever the quad order above produced.
  const eps = cell * 0.5;
  return triangles.filter(([a, b, c]) => cross(sub(b, a), sub(c, a)).some(Boolean)).map(([a, b, c]) => {
    const m = [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, (a[2] + b[2] + c[2]) / 3];
    const grad = [0, 1, 2].map(axis => { const up = [...m], down = [...m]; up[axis] += eps; down[axis] -= eps; return field(up) - field(down); });
    const normal = cross(sub(b, a), sub(c, a));
    return normal[0] * grad[0] + normal[1] * grad[1] + normal[2] * grad[2] < 0 ? [a, c, b] : [a, b, c];
  });
}
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = v => { const l = Math.hypot(...v) || 1; return [v[0] / l, v[1] / l, v[2] / l]; };

// ---- recipes ---------------------------------------------------------------------------
// glTF vertex colours are linear, so the sRGB hex values of the farm palette are converted.
const hex = value => [parseInt(value.slice(1, 3), 16), parseInt(value.slice(3, 5), 16), parseInt(value.slice(5, 7), 16)].map(v => v / 255).map(v => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const shade = (color, t) => color.map(v => Math.max(0, Math.min(1, v + t)));

// A recipe gives the shape, the box to mesh it in, a grid step and a colour for each face.
export const recipes = {
  boulder: {
    name: 'Boulder', cell: 0.075,
    build(rand, seed) {
      const parts = [ellipsoid([0, 0.26, 0], [0.34 + rand() * 0.08, 0.28 + rand() * 0.06, 0.3 + rand() * 0.08])];
      for (let i = 0; i < 2; i++) {
        const angle = rand() * Math.PI * 2;
        parts.push(ellipsoid([Math.cos(angle) * 0.24, 0.12 + rand() * 0.08, Math.sin(angle) * 0.24], [0.18 + rand() * 0.06, 0.15, 0.17 + rand() * 0.05]));
      }
      return { field: grounded(bumpy(blend(0.14, ...parts), seed, 0.16, 0.07)), low: [-0.62, 0, -0.62], high: [0.62, 0.7, 0.62] };
    },
    color(p, n, rand) {
      const rock = mix(hex('#8b877a'), hex('#9a968a'), rand());
      return n[1] > 0.55 ? mix(rock, hex('#6f8a4a'), Math.min(1, (n[1] - 0.55) * 2.2)) : shade(rock, -0.05 * (1 - n[1]) + (rand() - 0.5) * 0.05);
    },
  },
  slab: {
    name: 'Flat rock', cell: 0.06,
    build(rand, seed) {
      const tilt = (rand() - 0.5) * 0.25;
      const top = roundBox([0, 0.07, 0], [0.34 + rand() * 0.1, 0.07, 0.26 + rand() * 0.08], 0.04);
      const under = roundBox([0.06, 0.03, 0.04], [0.24, 0.04, 0.2], 0.03);
      const sloped = p => blend(0.08, top, under)([p[0], p[1] - p[0] * tilt, p[2]]);
      return { field: grounded(bumpy(sloped, seed, 0.14, 0.05)), low: [-0.62, 0, -0.52], high: [0.62, 0.3, 0.52] };
    },
    color(p, n, rand) {
      const rock = mix(hex('#8d8b83'), hex('#a39f94'), rand());
      return n[1] > 0.7 ? mix(rock, hex('#6f8a4a'), 0.35) : shade(rock, -0.06 * (1 - n[1]));
    },
  },
  haystack: {
    name: 'Haystack', cell: 0.07,
    build(rand, seed) {
      const tall = 0.34 + rand() * 0.06;
      return { field: grounded(bumpy(blend(0.12, capsule([0, 0.18, 0], [0, tall, 0], 0.3), ellipsoid([0, tall + 0.08, 0], [0.24, 0.2, 0.24])), seed, 0.1, 0.05)), low: [-0.5, 0, -0.5], high: [0.5, 0.95, 0.5] };
    },
    color(p, n, rand) {
      const straw = mix(hex('#c9a24f'), hex('#dcb862'), p[1]);
      return shade(straw, (rand() - 0.5) * 0.09 - (Math.sin(p[1] * 30) > 0.5 ? 0.04 : 0));
    },
  },
  hedge: {
    name: 'Hedge', cell: 0.065,
    build(rand, seed) {
      const body = roundBox([0, 0.27, 0], [0.7, 0.26 + rand() * 0.03, 0.27], 0.15);
      const lumpy = bumpy(body, seed, 0.13, 0.09);
      // Cut square at the ends, so a row of them runs on unbroken from cell to cell.
      return { field: grounded(p => Math.max(lumpy(p), Math.abs(p[0]) - 0.46)), low: [-0.52, 0, -0.4], high: [0.52, 0.7, 0.4] };
    },
    color(p, n, rand) {
      const leaf = mix(hex('#3f5c36'), hex('#5f8442'), Math.min(1, p[1] * 1.4));
      return shade(leaf, (rand() - 0.5) * 0.1);
    },
  },
  bush: {
    name: 'Round bush', cell: 0.07,
    build(rand, seed) {
      const parts = [sphere([0, 0.3, 0], 0.26 + rand() * 0.05)];
      for (let i = 0; i < 4; i++) {
        const angle = rand() * Math.PI * 2;
        parts.push(sphere([Math.cos(angle) * 0.2, 0.2 + rand() * 0.14, Math.sin(angle) * 0.2], 0.17 + rand() * 0.06));
      }
      return { field: grounded(bumpy(blend(0.1, ...parts), seed, 0.12, 0.07)), low: [-0.55, 0, -0.55], high: [0.55, 0.8, 0.55] };
    },
    color(p, n, rand) {
      return shade(mix(hex('#4b6b45'), hex('#6f8f4c'), Math.min(1, p[1] * 1.3)), (rand() - 0.5) * 0.12);
    },
  },
  mushrooms: {
    name: 'Toadstools', cell: 0.04,
    build(rand, seed) {
      const parts = [];
      const tops = [];
      for (let i = 0; i < 3; i++) {
        const angle = (i / 3) * Math.PI * 2 + rand();
        const [x, z] = [Math.cos(angle) * 0.17 * (i ? 1 : 0.2), Math.sin(angle) * 0.17 * (i ? 1 : 0.2)];
        const height = 0.14 + rand() * 0.12 - i * 0.02;
        const cap = 0.1 + rand() * 0.05 - i * 0.01;
        parts.push(capsule([x, 0, z], [x, height, z], 0.032), ellipsoid([x, height + 0.01, z], [cap, cap * 0.55, cap]));
        tops.push(height);
      }
      const stemTop = Math.min(...tops) * 0.85;
      return { field: grounded(bumpy(blend(0.03, ...parts), seed, 0.05, 0.015)), low: [-0.4, 0, -0.4], high: [0.4, 0.4, 0.4], stemTop };
    },
    color(p, n, rand, built) {
      return p[1] > built.stemTop || n[1] > 0.5 ? shade(hex('#b5472f'), (rand() - 0.5) * 0.08) : shade(hex('#e6d8b8'), (rand() - 0.5) * 0.04);
    },
  },
};

export const VARIANTS = { boulder: 4, slab: 3, haystack: 2, hedge: 3, bush: 3, mushrooms: 3 };

export function build(recipe, variant) {
  const spec = recipes[recipe];
  const seed = variant * 7919 + recipe.length * 131;
  const rand = random(seed);
  const built = spec.build(rand, seed);
  // The layer of vertices touching the cut at y = 0 is pulled onto it, so the base is flat.
  const triangles = mesh(built.field, built.low, built.high, spec.cell)
    .map(face => face.map(([x, y, z]) => [x, y < spec.cell * 0.8 ? 0 : y, z]))
    .filter(([a, b, c]) => cross(sub(b, a), sub(c, a)).some(v => Math.abs(v) > 1e-9));
  const paint = random(seed + 1);
  return triangles.map(([a, b, c]) => {
    const normal = unit(cross(sub(b, a), sub(c, a)));
    const middle = [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, (a[2] + b[2] + c[2]) / 3];
    // Lighter toward the sky, as the other farm models are, plus a little brush variation per face.
    const lit = shade(spec.color(middle, normal, paint, built), (normal[1] - 0.3) * 0.06);
    return { vertices: [a, b, c], normal, color: lit };
  });
}

// ---- GLB ---------------------------------------------------------------------------------
export function glb(faces, name) {
  const count = faces.length * 3;
  const position = new Float32Array(count * 3), normal = new Float32Array(count * 3), color = new Float32Array(count * 3);
  faces.forEach((face, f) => face.vertices.forEach((v, i) => {
    const o = (f * 3 + i) * 3;
    position.set(v, o); normal.set(face.normal, o); color.set(face.color, o);
  }));
  const low = [0, 1, 2].map(axis => Math.min(...faces.flatMap(f => f.vertices.map(v => v[axis]))));
  const high = [0, 1, 2].map(axis => Math.max(...faces.flatMap(f => f.vertices.map(v => v[axis]))));
  const body = Buffer.concat([position, normal, color].map(array => Buffer.from(array.buffer)));
  const size = count * 12;
  const json = {
    asset: { version: '2.0', generator: 'scripts/sdf-kit.mjs' },
    scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0, name }],
    meshes: [{ name, primitives: [{ attributes: { POSITION: 0, NORMAL: 1, COLOR_0: 2 }, material: 0, mode: 4 }] }],
    materials: [{ name, pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, 1], metallicFactor: 0, roughnessFactor: 1 } }],
    accessors: [
      { bufferView: 0, componentType: 5126, count, type: 'VEC3', min: low, max: high },
      { bufferView: 1, componentType: 5126, count, type: 'VEC3' },
      { bufferView: 2, componentType: 5126, count, type: 'VEC3' },
    ],
    bufferViews: [0, 1, 2].map(i => ({ buffer: 0, byteOffset: i * size, byteLength: size, target: 34962 })),
    buffers: [{ byteLength: size * 3 }],
  };
  let text = Buffer.from(JSON.stringify(json));
  text = Buffer.concat([text, Buffer.alloc((4 - (text.length % 4)) % 4, 0x20)]);
  const header = Buffer.alloc(12);
  header.write('glTF', 0, 'ascii'); header.writeUInt32LE(2, 4); header.writeUInt32LE(12 + 8 + text.length + 8 + body.length, 8);
  const chunk = (type, data) => { const h = Buffer.alloc(8); h.writeUInt32LE(data.length, 0); h.write(type, 4, 'latin1'); return Buffer.concat([h, data]); };
  return { file: Buffer.concat([header, chunk('JSON', text), chunk('BIN\0', body)]), size: [high[0] - low[0], high[1] - low[1], high[2] - low[2]], bounds: { low, high } };
}

// Every prop of the kit: id, display name, and its mesh.
export function* kit(only = Object.keys(recipes)) {
  for (const recipe of only) {
    for (let variant = 1; variant <= VARIANTS[recipe]; variant++) {
      yield { id: `sdf-${recipe}-${variant}`, name: `${recipes[recipe].name} ${variant}`, recipe, variant, faces: build(recipe, variant) };
    }
  }
}

// The list the workspace and the game read: every prop's id, name and model, without building meshes.
export function catalogue() {
  return Object.keys(recipes).flatMap(recipe => Array.from({ length: VARIANTS[recipe] }, (_, i) => ({
    id: `sdf-${recipe}-${i + 1}`, model: `sdf/sdf-${recipe}-${i + 1}`, name: `${recipes[recipe].name} ${i + 1}`, scale: 1, w: 1, d: 1,
  })));
}

export function write(only) {
  mkdirSync(outDir, { recursive: true });
  const entries = [];
  for (const prop of kit(only)) {
    const { file } = glb(prop.faces, prop.id);
    writeFileSync(join(outDir, `${prop.id}.glb`), file);
    entries.push({ id: prop.id, model: `sdf/${prop.id}`, name: prop.name, scale: 1, w: 1, d: 1, triangles: prop.faces.length });
  }
  return entries;
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const only = process.argv.slice(2);
  const bad = only.filter(name => !recipes[name]);
  if (bad.length) { console.error(`unknown recipe ${bad.join(', ')}; use ${Object.keys(recipes).join(', ')}`); process.exit(2); }
  mkdirSync(outDir, { recursive: true });
  if (!only.length) for (const file of readdirSync(outDir, { withFileTypes: true }).filter(e => e.isFile()).map(e => e.name)) rmSync(join(outDir, file));
  const written = write(only.length ? only : undefined);
  // kit.json always lists every prop on disk, so a partial run keeps the others.
  const all = catalogue();
  writeFileSync(join(outDir, 'kit.json'), JSON.stringify(all, null, 1) + '\n');
  for (const entry of written) console.log(`${entry.id}\t${entry.triangles} triangles`);
}
