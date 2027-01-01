// The Town Editor's templates to start from: towns, farmyards, and the countryside between them with its long
// road (web/workspace/town-parts.js). Any of each goes with any of the others.
//   node scripts/town-templates.mjs   (rewrites web/workspace/town-templates.json)
// Metres, x east and z south, as in web/workspace/town-schema.js. The camera looks north-west, so houses
// face south (0) or east (90), where their fronts are seen.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { FARM_WEST, FIELDS_NORTH, GATE, join as joined, partOf } from '../web/workspace/town-parts.js';
import { lift, nearLine } from '../web/workspace/town-land.js';
import { pointsOf, retiredTownModel } from '../web/workspace/town-schema.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
export const templatesFile = join(root, 'web/workspace/town-templates.json');
const read = file => JSON.parse(readFileSync(join(root, file), 'utf8'));
const base = read('scripts/original-town.json');
const cast = read('assets/farm/people/cast.json').villagers;

// The frontage and door of each building, from the town they were first set out in.
const FRONTS = Object.fromEntries(base.buildings.map(b => [b.model, [b.half_width, b.entry]]));
// The farm's own ways: the yard, the pier, the pond and the lighthouse.
const FARM_WAYS = 16;
const STRUCTURES = { ...base.structures, lounge: [7.8, -7], oak: [-15.5, 0.5] };
const SHOP = { scale: 0.675, solid: 1.5 };
// Room each decoration takes, as a radius, and how much of it stops a walker; the rest take a little and stop nobody.
const ROOM = {
  'oak-tree': [1.5, 0.25], 'pine-tree': [1, 0.25], 'apple-tree': [1, 0.25], 'pear-tree': [0.9, 0.25],
  'yard/gazebo': [1.4, 0], 'yard/garden-well': [1, 0.7], 'yard/stone-fountain': [1.1, 0.9], 'yard/koi-pond': [1.1, 0.9],
  'yard/parasol-table': [1.1, 0.7], 'yard/picnic-table': [1, 0.7], 'yard/park-bench': [0.7, 0.4], 'yard/log-bench': [0.7, 0.4],
  'yard/swing-bench': [0.9, 0.5], 'yard/flower-bed': [0.7, 0.35], 'yard/lavender-row': [0.7, 0], 'yard/pumpkin-patch': [0.95, 0.5],
  'yard/hay-bales': [0.8, 0.6], 'yard/farm-cart': [0.9, 0.6], 'yard/corn-stook': [0.5, 0.4], 'yard/scarecrow': [0.7, 0.3],
  'yard/beehive': [0.5, 0.4], 'yard/windmill': [0.9, 0.7], 'yard/cocoa-stand': [0.9, 0.6], 'yard/cider-barrels': [0.8, 0.5],
  'yard/firewood-stack': [0.9, 0.5], 'yard/potting-bench': [0.9, 0.5], 'yard/zen-rocks': [0.9, 0.6], 'yard/clock-post': [0.5, 0.35],
  'yard/vine-pergola': [1, 0], 'yard/hedge-1x2': [0.9, 0.45], 'yard/hedge-1x3': [1.3, 0.45], 'yard/beach-lounger': [0.8, 0.4],
  'yard/surf-rack': [0.8, 0.4], 'yard/town-gate': [1.9, 0], 'yard/garden-arch': [0.9, 0], 'yard/hedge-arch': [0.9, 0], 'yard/water-trough': [0.9, 0.5],
  'yard/wheelbarrow': [0.8, 0.4], 'yard/fire-pit': [0.6, 0.5], 'yard/hammock': [0.9, 0.3], 'yard/cold-frame': [0.5, 0.4], 'yard/planter-box': [0.45, 0.35],
  'upgrades/mill-1': [1.4, 1], 'upgrades/house-3': [2, 1.5],
};
// The ground each of the farm's buildings stands on: from its spot to the middle, and half the size; and where its door is.
const FARM_PLOTS = {
  farmhouse: [0, 0.3, 2.1, 1.65, [-0.54, 2.1]], stand: [0, -2.3, 1.35, 1.1, [0, 0]], tower: [0, 0, 1.05, 1.05, [0.3, 1.5]], coop: [0, 0, 1.6, 1.1, [0, 1.65]],
  lighthouse: [0, 0, 2.2, 2.2, [0, 3]], campfire: [0, 1, 3.5, 3.9, [0, 0]], greenhouse: [0, 0, 2.45, 1.95, [0, 2.85]], nursery: [0, 0, 2.4, 1.65, [0, 2.4]],
  shed: [0, 0, 1.65, 1.1, [0, 1.85]], terrace: [0, -1, 3.1, 2.7, [0, 2.2]], lounge: [0, 0, 2, 2.8, [0, 0]], oak: [0, 0, 0.8, 0.8, [0, 1.5]],
};
// Where wild plants come up, which have to stay open.
const GROWS = [...readFileSync(join(root, 'src/farm/wild.rs'), 'utf8').match(/SPOTS: [^=]*= \[([^]*?)\];/)[1].matchAll(/\((-?[\d.]+), (-?[\d.]+)\)/g)].map(([, x, z]) => [Number(x), Number(z)]);
const plots = structures => Object.entries(FARM_PLOTS).map(([key, [dx, dz, hx, hz, door]]) => {
  const [x, z] = structures[key];
  return { key, at: [x + dx, z + dz], half: [hx, hz], door: [x + door[0], z + door[1]] };
});
const beside = ({ at, half }, p) => Math.hypot(...[0, 1].map(k => Math.max(0, Math.abs(p[k] - at[k]) - half[k])));
// Who lives about the farm, whichever farm it is; the rest live in the town.
const FARMHANDS = new Set(cast.filter(v => v.name === 'Rafi' || v.at[1] < 8 || v.at[0] > 3.9).map(v => v.name));
const WEST = -138;

// How far apart the lanes of a wide street run.
const LANE = 0.9;
const round = v => Math.round(v * 100) / 100;
const far = ([a, b], [c, d]) => Math.hypot(a - c, b - d);
// The way a model's own turn carries it: a quarter turn takes south to east.
const turned = ([x, z], deg) => { const t = deg * Math.PI / 180; return [x * Math.cos(t) + z * Math.sin(t), z * Math.cos(t) - x * Math.sin(t)]; };
// As in src/farm/shore.rs, src/farm.rs, src/farm/pond.rs and src/football/court.rs.
export const coast = z => [[-8, 14, 0.8], [16, 10, 0.5], [37, 12, 0.8]].reduce((sum, [mid, half, out]) => sum + out * (0.5 + 0.5 * Math.cos(Math.min(1, Math.abs(z - mid) / half) * Math.PI)), 13.12) - 0.35;
export const inField = ([x, z]) => x > -21.3 && x < 3.1 && ((z > 3.9 && z < 25.4) || (z > 45.35 && z < 57.3));
const inPond = p => far(p, [-46, -28]) < 14.2;
const inCourt = ([x, z], by = 0) => Math.abs(x - 8.7) < 3.5 + by && Math.abs(z - 33.7) < 5.4 + by;
const FRUIT = [[-23, 7], [-25, 9]];
const VIEW = (([x, z]) => [x / Math.hypot(x, z), z / Math.hypot(x, z)])([3.8, 7.08]);
export const doorstep = b => { const [x, z] = turned([b.entry, 2.1], b.rot ?? 0); return [b.at[0] + x, b.at[1] + z]; };
export const outside = (b, p, half = b.half_width) => {
  const [x, z] = turned([p[0] - b.at[0], p[1] - b.at[1]], -(b.rot ?? 0));
  return Math.hypot(Math.max(0, Math.abs(x) - half), Math.max(0, Math.abs(z) - 1.9));
};

// One half of the valley under way, the farm or the town. `put` turns down whatever would stand in a road, a wall, water or something else.
function site(seed, side) {
  const farm = side === 'farm';
  let state = seed;
  const roll = () => { state = state * 16807 % 2147483647; return state / 2147483647; };
  const pick = list => list[Math.floor(roll() * list.length)];
  const town = {
    buildings: [], structures: structuredClone(STRUCTURES), objects: [], trees: [], paths: [], lanterns: [], people: {},
    land: { plateaus: [], hills: [], ravines: [], bridges: [], boulders: [] },
  };
  if (farm) {
    // The fields and lavender north of the yard stay.
    town.objects = base.objects.filter(o => o.at[1] < -30 && o.at[0] > GATE[0]).map(o => structuredClone(o));
  }
  const taken = town.objects.map(o => ({ at: o.at, room: 0.5 }));
  const shops = [];
  const courtsForActivity = [];
  const walls = () => [...town.buildings, ...shops];
  const toRoad = p => nearLine(town.paths.map(pointsOf), p)?.gap ?? Infinity;
  const dry = (p, room) => p[0] < coast(p[1]) - 0.7 - room && !inField([p[0], p[1]]) && !inPond(p) && !inCourt(p, room + 0.3)
    && partOf([p[0] - room, p[1]]) === side && partOf([p[0] + room, p[1]]) === side && p[0] - room > WEST && partOf([p[0], p[1] + (farm ? room : -room)]) === side && p[1] > -44 && p[1] < 56 && lift(town.land, ...p) > -0.4;
  const free = (p, room, { road = 0.72 } = {}) => dry(p, room)
    && toRoad(p) > road + room * 0.8
    && walls().every(b => outside(b, p) > room * 0.75)
    && walls().every(b => far(doorstep(b), p) > 0.5 + room)
    && taken.every(t => far(t.at, p) > (t.room + room) * 0.85)
    && [...FRUIT, ...(side === 'farm' ? GROWS : [])].every(at => far(at, p) > 1.2 + room)
    && (side === 'town' || plots(town.structures).every(plot => beside(plot, p) > 0.3 + room * 0.7 && far(plot.door, p) > 1.1 + room * 0.6));
  // Whether something tall here would stand between the camera and a front.
  const fronts = () => (farm ? plots(town.structures).filter(({ key }) => !['campfire', 'lounge', 'oak', 'tower', 'lighthouse'].includes(key)).map(({ at, half }) => ({ at, half_width: half[0], entry: 0 })) : walls());
  const hides = p => fronts().some(b => {
    const d = [p[0] - b.at[0], p[1] - b.at[1]];
    const depth = d[0] * VIEW[0] + d[1] * VIEW[1];
    return outside(b, p) < 2.55 || (depth > 0 && depth < 9 && Math.abs(d[0] * VIEW[1] - d[1] * VIEW[0]) < b.half_width + 1.6);
  });
  const api = {
    town, roll, free, toRoad, courtsForActivity,
    road(points, kind) { town.paths.push(kind ? { kind, points } : points); },
    // Several roads side by side, for a square or a wide street.
    paved(x0, z0, x1, z1, kind) {
      const count = Math.max(1, Math.round((z1 - z0) / 0.9));
      for (let i = 0; i <= count; i++) { const z = round(z0 + (z1 - z0) * i / count); town.paths.push({ kind, points: [[x0, z], [x1, z]] }); }
    },
    // A street several lanes wide, side by side about the line through `points`.
    way(points, lanes, kind) {
      const closed = far(points[0], points.at(-1)) < 0.01;
      const heading = i => { const [a, b] = [points[i], points[i + 1]]; const d = far(a, b); return [(b[0] - a[0]) / d, (b[1] - a[1]) / d]; };
      for (let lane = 0; lane < lanes; lane++) {
        const aside = (lane - (lanes - 1) / 2) * LANE;
        town.paths.push({ kind, points: points.map(([x, z], i) => {
          const before = heading(i > 0 ? i - 1 : closed ? points.length - 2 : 0);
          const after = heading(i < points.length - 1 ? i : closed ? 0 : i - 1);
          const [nx, nz] = [-(before[1] + after[1]) / 2, (before[0] + after[0]) / 2];
          const stretch = aside / Math.max(0.35, nx * nx + nz * nz);
          return [round(x + nx * stretch), round(z + nz * stretch)];
        }) });
      }
    },
    fountain(x, z) { town.fountain = { model: 'fountain', at: [x, z] }; taken.push({ at: [x, z], room: 2 }); },
    build(model, x, z, rot = 0) {
      const [half_width, entry] = FRONTS[model];
      town.buildings.push({ model, at: [x, z], half_width, entry, ...(rot ? { rot } : {}) });
    },
    shop(model, x, z, rot = 0) {
      town.objects.push({ model: `upgrades/shop-${model}`, at: [x, z], rot, ...SHOP });
      shops.push({ at: [x, z], half_width: 2.6, entry: 0, rot });
    },
    // A path from each door to the road it is near.
    doors(kind) {
      const ways = town.paths.map(pointsOf);
      for (const b of walls()) {
        const step = doorstep(b);
        const near = nearLine(ways, step);
        if (near.gap > 0.9 && near.gap < 9) town.paths.push(kind ? { kind, points: [step.map(round), near.at.map(round)] } : [step.map(round), near.at.map(round)]);
      }
    },
    put(model, x, z, { rot = 0, scale = 1, room, solid, tall, road } = {}) {
      const [r, stops] = ROOM[model] ?? [0.4, 0];
      const p = [round(x), round(z)];
      if (!free(p, (room ?? r) * scale, { road }) || ((tall ?? /-tree$/.test(model)) && hides(p))) return false;
      const blocks = round((solid ?? stops) * scale);
      town.objects.push({ model, at: p, rot: Math.round(rot), ...(scale !== 1 ? { scale: round(scale) } : {}), ...(blocks ? { solid: blocks } : {}) });
      taken.push({ at: p, room: (room ?? r) * scale });
      return true;
    },
    // Rows of one thing, or of several by turns.
    rows(models, x0, z0, x1, z1, dx, dz, options = {}) {
      const list = [models].flat();
      let n = 0;
      for (let z = z0; z <= z1 + 0.01; z += dz) for (let x = x0; x <= x1 + 0.01; x += dx) api.put(list[n++ % list.length], x, z, options);
    },
    // A low fence of `kind` spans round a plot, open where a road or a door is.
    fence(x0, z0, x1, z1, kind = 'picket', sides = 'nesw') {
      const run = (from, to, rot) => {
        const length = far(from, to);
        const count = Math.round(length / 0.82);
        for (let i = 0; i < count; i++) {
          const p = [0, 1].map(k => from[k] + (to[k] - from[k]) * i / count);
          const middle = [0, 1].map(k => from[k] + (to[k] - from[k]) * (i + 0.5) / count);
          if (toRoad(middle) < 0.95 || !dry(middle, 0) || walls().some(b => outside(b, middle) < 0.25)) continue;
          town.objects.push({ model: `yard/${kind}-span`, at: p.map(round), rot, solid: 0.4 });
        }
      };
      if (sides.includes('n')) run([x0, z0], [x1, z0], 0);
      if (sides.includes('s')) run([x0, z1], [x1, z1], 0);
      if (sides.includes('w')) run([x0, z1], [x0, z0], 90);
      if (sides.includes('e')) run([x1, z1], [x1, z0], 90);
    },
    // A small garden about five metres by four, its middle at (x, z).
    garden(kind, x, z) {
      const put = (model, dx, dz, options) => api.put(model, x + dx, z + dz, options);
      if (kind === 'vegetable') {
        api.rows(['yard/pumpkin-patch', 'flora/strawberry-patch'], x - 1.6, z - 0.7, x, z - 0.7, 1.6, 1);
        api.rows('yard/cold-frame', x - 1.8, z + 0.9, x + 0.2, z + 0.9, 1, 1);
        put('yard/scarecrow', 1.5, -0.5, { rot: 15 }); put('yard/wheelbarrow', 1.7, 1, { rot: 60 });
      } else if (kind === 'flower') {
        put('yard/birdbath', 0, 0);
        for (const [dx, dz, rot] of [[-1.5, -0.9, 0], [1.5, -0.9, 0], [-1.5, 0.9, 180], [1.5, 0.9, 180]]) put('yard/flower-bed', dx, dz, { rot });
        put('yard/rose-obelisk', 0, -1.3); put('yard/tulip-tub', 0, 1.2);
      } else if (kind === 'herb') {
        api.rows('yard/lavender-row', x - 1.4, z - 1, x + 0.6, z + 1, 2, 1, { room: 0.45 });
        put('yard/beehive', 2, -0.8); put('yard/potting-bench', 2.1, 0.8, { rot: 90 });
      } else if (kind === 'tea') {
        put('yard/parasol-table', 0, 0); put('yard/flower-bed', -1.9, 0, { rot: 90 }); put('yard/flower-bed', 1.9, 0, { rot: 90 });
        put('yard/topiary', -1.2, -1.3); put('yard/topiary', 1.2, -1.3);
      } else if (kind === 'water') {
        put('yard/koi-pond', 0, 0); put('yard/stone-lantern', -1.5, -0.8); put('yard/log-bench', 0, 1.7, { rot: 180 });
        put('flora/fern', 1.4, -0.8); put('flora/fern', -1.3, 0.9); put('yard/hedge-ball', 1.6, 0.8);
      } else if (kind === 'sunflower') {
        api.rows('flora/sunflower', x - 1.8, z - 0.9, x + 1, z + 0.9, 0.7, 0.9, { room: 0.25, scale: 1.6 });
        put('yard/beehive', 2, 0);
      }
    },
    // What a household keeps before its door, each `mix` different.
    dooryard(mix = ['yard/flower-bed', 'yard/flower-pots', 'yard/planter-box', 'yard/tulip-tub', 'yard/rain-barrel', 'yard/hedge-ball', 'yard/mailbox', 'flora/bloom-bush', 'yard/floor-planter']) {
      for (const b of walls()) {
        const local = (lx, lz) => { const [x, z] = turned([lx, lz], b.rot ?? 0); return [b.at[0] + x, b.at[1] + z]; };
        for (const [lx, lz] of [[b.entry - 1.35, 2.35], [b.entry + 1.35, 2.35], [-(b.half_width + 0.55), 1.3], [b.half_width + 0.55, 1.3]]) {
          const model = pick(mix);
          const [x, z] = local(lx, lz);
          api.put(model, x, z, { rot: b.rot ?? 0, room: Math.min(0.45, ROOM[model]?.[0] ?? 0.4), road: 0.55 });
        }
      }
    },
    lamps(points) { for (const [x, z] of points) if (free([x, z], 0.1, { road: 0.5 }) && walls().every(b => outside(b, [x, z]) > 0.7)) { town.lanterns.push([x, z]); taken.push({ at: [x, z], room: 0.4 }); } },
    // Lamps along a street, first on one side of it and then on the other.
    lampsAlong([x0, z0], [x1, z1], lanes = 1, every = 9) {
      const edge = (lanes - 1) / 2 * LANE + 0.85;
      const length = far([x0, z0], [x1, z1]);
      const [ax, az] = [(x1 - x0) / length, (z1 - z0) / length];
      const spots = [];
      for (let along = every / 2; along < length; along += every) for (const side of [edge, -edge]) spots.push([round(x0 + ax * along - az * side), round(z0 + az * along + ax * side)]);
      spots.forEach((spot, i) => { if (i % 2 === (i >> 1) % 2) api.lamps([spot]); });
    },
    // Trees wherever there is room for them, no two close.
    woods(x0, z0, x1, z1, count, models = ['oak-tree', 'pine-tree', 'pear-tree']) {
      for (let tries = 0, planted = 0; tries < count * 14 && planted < count; tries++) {
        if (api.put(pick(models), x0 + (x1 - x0) * roll(), z0 + (z1 - z0) * roll(), { rot: roll() * 360, scale: 0.9 + roll() * 0.4, road: 1 })) planted++;
      }
    },
    // The town's own trees, which the player can fell.
    trees(spots) { for (const [x, z, size = 0.9, kind = 0] of spots) if (free([x, z], 0.9) && !hides([x, z])) { town.trees.push([x, z, size, round(roll() * 6 - 3), kind]); taken.push({ at: [x, z], room: 1.1 }); } },
  };
  // Everyone of the town gets a doorstep.
  api.finish = () => {
    if (side !== 'town') return Object.fromEntries(Object.entries(town).filter(([key]) => key !== 'structures' || farm));
    const clear = p => free(p, 0.35, { road: 0.1 }) && Object.values(town.people).every(at => far(at, p) > 0.9);
    const homes = [...town.buildings, ...shops].sort((a, b) => a.at[1] % 7 - b.at[1] % 7);
    let next = 0;
    for (const v of cast.filter(v => !FARMHANDS.has(v.name))) {
      for (let tries = 0; tries < homes.length * 6; tries++, next++) {
        const b = homes[next % homes.length];
        const [lx, lz] = [[1.05, 2.5], [-1.05, 2.5], [0.8, 3.2], [-0.8, 3.2], [1.5, 2.9], [-1.5, 2.9]][Math.floor(tries / homes.length)];
        const [x, z] = turned([b.entry + lx, lz], b.rot ?? 0);
        const p = [round(b.at[0] + x), round(b.at[1] + z)];
        if (!clear(p)) continue;
        town.people[v.name] = [...p, b.rot ?? 0];
        next++;
        break;
      }
    }
    // Stagger daily errands so neighbours circulate instead of gathering at one point.
    const ways = town.paths.map(pointsOf);
    const destinations = courtsForActivity.map(at => nearLine(ways, at).at.map(round));
    town.activity = { routes: {} };
    for (const [i, person] of cast.filter(v => !v.captain && town.people[v.name]).entries()) {
      const home = town.people[person.name].slice(0, 2);
      const visit = destinations[i % destinations.length];
      if (!visit) continue;
      town.activity.routes[person.id] = [
        { minute: 420, at: home },
        { minute: 540 + i * 5, at: visit },
        { minute: 780 + i * 5, at: destinations[(i + 2) % destinations.length] },
        { minute: 1080 + i * 5, at: home },
      ];
    }
    delete town.structures;
    return town;
  };
  return api;
}

const MAIN = 'Cobble';
const turnBy = (n, run) => { for (let i = 0; i < n; i++) run(i); };
const circle = (cx, cz, r, from = 0, to = 360, step = 12) => {
  const count = Math.round((to - from) / step);
  return Array.from({ length: count + 1 }, (_, i) => { const a = (from + (to - from) * i / count) * Math.PI / 180; return [round(cx + r * Math.cos(a)), round(cz + r * Math.sin(a))]; });
};
const octagon = (cx, cz, hx, hz, cut) => [[-hx, -hz + cut], [-hx + cut, -hz], [hx - cut, -hz], [hx, -hz + cut], [hx, hz - cut], [hx - cut, hz], [-hx + cut, hz], [-hx, hz - cut], [-hx, -hz + cut]].map(([x, z]) => [cx + x, cz + z]);

// The town square, before the hall: paving, a clock, a market along its sides and tables in its corners.
function square(t, cx, z0, z1, wide, kind) {
  t.paved(cx - wide, z0, cx + wide, z1, kind);
  t.put('yard/clock-post', cx, (z0 + z1) / 2, { road: -5 });
  for (const side of [-1, 1]) {
    const on = (model, dx, z, rot = 0) => t.put(model, cx + side * dx, z, { rot, road: -5 });
    on('yard/cocoa-stand', wide - 0.9, z0 + 1.2, side * -30); on('yard/parasol-table', wide - 1.2, z1 - 1.2);
    on(side < 0 ? 'yard/cider-barrels' : 'yard/farm-cart', wide - 1, (z0 + z1) / 2, side * -70);
    on('yard/park-bench', 3, z0 + 0.9); on('yard/floor-planter', 1.5, (z0 + z1) / 2); on('yard/topiary', wide - 3, z0 + 0.7); on('yard/topiary', wide - 3.4, z1 - 0.6);
  }
}

// The park before the square: the great fountain where its walks cross, and a garden in each quarter.
function park(t, x0, z0, x1, z1, fz = (z0 + z1) / 2, reach = 2.6) {
  const walk = 'Gravel';
  const cx = (x0 + x1) / 2;
  t.fountain(cx, fz);
  t.way(circle(cx, fz, 2.6, 0, 360, 24), 1, walk);
  t.way([[cx, z0 - 1.4], [cx, fz - 2.6]], 2, walk); t.way([[cx, fz + 2.6], [cx, z1 + 1.4]], 2, walk);
  t.way([[x0 - reach, fz], [cx - 2.6, fz]], 1, walk); t.way([[cx + 2.6, fz], [x1 + reach, fz]], 1, walk);
  turnBy(4, i => { const a = (45 + i * 90) * Math.PI / 180; t.put('yard/park-bench', cx + 3.8 * Math.cos(a), fz + 3.8 * Math.sin(a), { rot: 90 - (45 + i * 90) + 180 }); });
  turnBy(4, i => { const a = (22 + i * 90) * Math.PI / 180; t.put('yard/flower-bed', cx + 4.3 * Math.cos(a), fz + 4.3 * Math.sin(a), { rot: 90 - (22 + i * 90) }); });
  const [qx, north, south] = [(x1 - x0) / 4 + 1, (z0 + fz) / 2 - 0.8, (z1 + fz) / 2 + 0.6];
  t.put('yard/gazebo', cx - qx, north); t.garden('water', cx + qx, north); t.garden('flower', cx - qx, south); t.garden('tea', cx + qx, south);
  // Beds down both sides of every walk, and hedges about the lawns.
  for (let off = 5.6; off < (x1 - x0) / 2 - 1; off += 2.7) for (const side of [-1, 1]) for (const z of [-1.45, 1.45]) t.put(Math.round(off * 10) % 2 ? 'yard/lavender-row' : 'yard/flower-bed', cx + side * off, fz + z, { room: 0.5 });
  for (const [from, to] of [[z0 + 1, fz - 5], [fz + 5.4, z1 - 1]]) for (let z = from, n = 0; z < to; z += 2.6, n++) for (const side of [-1, 1]) t.put(n % 2 ? 'yard/flower-bed' : 'flora/bloom-bush', cx + side * 2.05, z, { rot: 90, room: 0.5 });
  for (let x = x0 + 1; x < x1; x += 1.7) t.put('yard/hedge-1x2', x, z1 + 0.2, { room: 0.75 });
  for (let z = z0 + 1; z < z1; z += 1.7) t.put('yard/hedge-1x2', x0 - 0.2, z, { rot: 90, room: 0.75 });
  t.lampsAlong([cx, z0], [cx, fz - 3], 2, 5); t.lampsAlong([cx, fz + 3], [cx, z1], 2, 5);
  for (const [x, z] of [[x0 + 1.6, z0 + 1.6], [x1 - 1.6, z0 + 1.6], [x0 + 1.6, fz - 2], [x1 - 1.6, fz + 2], [cx - qx - 2.8, north - 1.4], [cx + qx + 2.8, north - 1.4]]) t.put('oak-tree', x, z, { scale: 1.15, rot: x * 40 });
  for (const [x, z] of [[x0 + 3, (fz + z1) / 2 + 2.6], [x1 - 2.4, (fz + z1) / 2 - 1], [x0 + 2.6, (z0 + fz) / 2 + 2], [cx - 4.4, z1 - 3.6], [cx + 5, z1 - 2.6]]) t.put(x > cx ? 'apple-tree' : 'pear-tree', x, z, { rot: x * 70 });
  for (const [x, z] of [[x0 + 1.8, z1 - 1.8], [x1 - 1.8, z1 - 1.8], [cx - 2.6, z1 - 1.4], [cx + 2.6, z1 - 1.4]]) t.put('pear-tree', x, z, { rot: z * 40 });
  t.rows(['flora/daisy', 'flora/poppy', 'flora/bluebell', 'flora/buttercup', 'flora/tuft'], x0 + 1, z0 + 1, x1 - 1, z1 - 1, 3.1, 2.7, { room: 0.2 });
}

// Trees, beds and lamps down both sides of a straight street, `z` steady or `x` steady.
function avenue(t, [x0, z0], [x1, z1], lanes, trees = ['oak-tree', 'pear-tree']) {
  const length = far([x0, z0], [x1, z1]);
  const [ax, az] = [(x1 - x0) / length, (z1 - z0) / length];
  const aside = (lanes - 1) / 2 * LANE;
  t.lampsAlong([x0, z0], [x1, z1], lanes, 8);
  let n = 0;
  for (let along = 2; along < length - 1; along += 2.6, n++) for (const side of [-1, 1]) {
    const at = off => [x0 + ax * along - az * side * (aside + off), z0 + az * along + ax * side * (aside + off)];
    const rot = Math.abs(ax) > 0.5 ? 0 : 90;
    if (n % 2) t.put(trees[(n >> 1) % trees.length], ...at(2.3), { rot: along * 50, scale: 0.95 });
    else t.put(['yard/flower-bed', 'yard/hedge-1x2', 'yard/lavender-row'][(n >> 1) % 3], ...at(1.5), { rot, room: 0.55 });
  }
}

// What every town ends with: doors joined to the street, a garden by each home, lamps and the woods about it.
function settle(t, { streets, gardens, wild, kind, mix }) {
  t.doors(kind);
  for (const [from, to, lanes] of streets) t.lampsAlong(from, to, lanes);
  for (const [kind, x, z] of gardens) t.garden(kind, x, z);
  t.dooryard(mix);
  // Shared courtyards occupy the gaps between neighbours, with open approaches from the street.
  const neighbours = t.town.buildings;
  const courts = [];
  for (let i = 0; i < neighbours.length; i++) for (const other of neighbours.slice(i + 1)) {
    const home = neighbours[i];
    const distance = far(home.at, other.at);
    if (distance < 9 || distance > 21) continue;
    const at = home.at.map((value, axis) => round((value + other.at[axis]) / 2));
    if (t.toRoad(at) > 9 || courts.some(point => far(point, at) < 7) || !t.free(at, 2.5)) continue;
    const theme = ['tea', 'vegetable', 'herb', 'flower'][courts.length % 4];
    t.garden(theme, ...at);
    t.put('yard/park-bench', at[0], at[1] + 2.6, { rot: 180 });
    t.put('yard/flower-pots', at[0] + 2.4, at[1] + 2.2);
    t.lamps([[at[0] - 2.4, at[1] + 2.4]]);
    courts.push(at);
    t.courtsForActivity.push(at);
  }
  // A clearing in the northern woods, for whoever wanders that far.
  t.put('yard/fire-pit', -101, -35);
  for (const [dx, dz, rot] of [[-1.9, 0, 90], [1.9, 0, -90], [0, -1.7, 0]]) t.put('yard/log-bench', -101 + dx, -35 + dz, { rot });
  t.put('yard/zen-rocks', -104.6, -36.6); t.put('yard/stone-lantern', -98, -36.6); t.put('yard/stone-lantern', -98, -33);
  for (const [x0, z0, x1, z1, count, models] of wild) t.woods(x0, z0, x1, z1, count, models);
  return t.finish();
}
const gateway = t => {
  t.put('yard/town-gate', GATE[0] - 3.4, GATE[1], { rot: 90, road: -5, scale: 1.6, solid: 0 });
  for (const side of [-1, 1]) { t.put('yard/stone-column', GATE[0] - 1.4, GATE[1] + side * 3.2, { solid: 0.35 }); t.put('yard/topiary', GATE[0] - 1.4, GATE[1] + side * 2.3); }
};
const EDGES = [[-137, -43, -62, -27, 26], [-137, -26, -133, 54, 14], [-131, 53, -62, 55.4, 14], [-68, -26, -61, 8, 6], [-68, 28, -61, 54, 7]];

// A ring road about the square and a round park, houses set well back round it.
function roundGreen(market = false) {
  const t = site(37, 'town');
  const [cx, cz, r, side] = [-98, 18, 17, 'Brick'];
  t.way(circle(cx, cz, r, 0, 360, 10), 2, side);
  t.way([[-58, cz], [cx + r, cz]], 3, MAIN); t.way([[cx - r, cz], [-126, cz]], 2, side); t.way([[cx, cz + r], [cx, 50]], 2, side);
  t.way(octagon(cx, cz, 28, 32, 8), 2, side);
  square(t, cx, 3.4, 9.4, 7.4, 'Victorian');
  t.way([[cx, 0], [cx, 3.4]], 3, 'Victorian');
  park(t, cx - 13, 11.4, cx + 13, 33, 20.4);
  gateway(t);
  for (const [model, x, z, rot] of [
    ['hall', cx, -3.4], ['inn', -110.6, -1], ['general-store', -85.4, -1], ['church', -119, -18.4], ['mayor', -107.6, -18.6], ['cottage', -87.4, -18.6], ['cabin', -76.2, -18.4],
    ['pub', -118.8, 11, 90], ['goods', -118.8, 26, 90], ['cottage', -130.4, -3, 90], ['cabin', -130.4, 9, 90], ['townhouse', -130.4, 28, 90], ['cottage', -130.4, 40, 90],
    ['bakery', -76, 13], ['florist', -64.6, 13], ['cottage', -74.4, 31, 90], ['police', -74.4, -3.4, 90],
    ['museum', -110.4, 45.6], ['tool-house', -119.4, 42.2], ['hospital', -86.6, 45.6], ['townhouse', -74.8, 42.6, 90],
  ]) t.build(model, x, z, rot);
  t.shop('apothecary', -77.4, 24, 90); t.shop('honeybell', -98, -18.8); t.shop('bloom', -64.4, 42.6);
  t.way([[-74, 46.1], [-61, 46.1]], 1, side);
  avenue(t, [-61, cz], [-82, cz], 3); 
  if (market) {
    for (const [i, model] of ['yard/farm-cart', 'yard/cocoa-stand', 'yard/cider-barrels', 'yard/parasol-table', 'yard/park-bench', 'yard/clock-post'].entries()) {
      for (let z = 3; z <= 46; z += 3) {
        if (t.put(model, -114 + i * 5.2, z, { room: 0.7 })) break;
      }
    }
  }
  return settle(t, {
    kind: side,
    streets: [[[-118, -14], [-78, -14], 2], [[-118, 50], [-78, 50], 2], [[-126, -6], [-126, 42], 2], [[-70, -6], [-70, 42], 2], [[cx, 36], [cx, 49], 2]],
    gardens: [['vegetable', -124.6, 34], ['flower', -114, -9], ['herb', -82, -9], ['sunflower', -121, 3], ['vegetable', -92.4, 41], ['tea', -104, 41], ['herb', -114.8, 38], ['flower', -80, 37.4], ['water', -76.6, 5.4], ['sunflower', -104, -10], ['vegetable', -92, -10]],
    wild: [...EDGES, [-124, 36, -72, 48, 8], [-124, -12, -72, 2, 6]],
  });
}

// Eight sides of street within town walls, avenues crossing at the square, a way in at each side.
function octagonTown() {
  const t = site(43, 'town');
  const [cx, side] = [-98, 'Stone'];
  t.way(octagon(cx, 17, 20, 25, 9), 2, side);
  t.way([[-58, 18], [cx, 18]], 3, MAIN); t.way([[cx, 18], [-131, 18]], 3, MAIN);
  t.way([[cx, -20], [cx, -8]], 2, side); t.way([[cx, 42], [cx, 50]], 2, side);
  // An outer round of streets, and a lane to each of its corners.
  for (const z of [-20, 50]) t.way([[-131, z], [-65, z]], 2, side);
  for (const x of [-131, -65]) t.way([[x, -20], [x, 50]], 2, side);
  for (const [a, b] of [[[-114, -4], [-131, -20]], [[-82, -4], [-65, -20]], [[-114, 38], [-131, 50]], [[-82, 38], [-65, 50]]]) t.way([a, b], 1, side);
  square(t, cx, 3.6, 15.6, 8, 'Herringbone');
  park(t, cx - 15, 20.6, cx + 15, 39.8, 28.4, 4);
  t.build('hall', cx, 0.2);
  gateway(t);
  for (const [model, x, z, rot] of [
    ['inn', -111, 13.4], ['general-store', -85, 13.4], ['pub', -124.4, 13.4], ['museum', -71.8, 13.4],
    ['church', -106.4, -12.4], ['mayor', -89.6, -12.4], ['bakery', -122.4, 1.6, 90], ['florist', -122.4, 27, 90],
    ['police', -118, -24.2], ['cottage', -106.4, -24.4], ['cabin', -78, -24.4], ['cottage', -90, -24.4], ['goods', -69.4, 2, 90],
    ['hospital', -69.4, 27, 90], ['townhouse', -69.4, 37, 90], ['tool-house', -109, 45.8], ['cottage', -87, 45.8], ['cabin', -121, 46], ['cottage', -76, 46],
  ]) t.build(model, x, z, rot);
  t.shop('brassworks', -135.2, 4, 90); t.shop('wisteria', -84.6, 1.6); t.shop('maison', -111.4, 1.6); t.build('townhouse', -135.2, 30, 90);
  t.fence(-137.6, -27.4, -60, 55, 'stone-wall', 'n');
  t.fence(-59.6, 8, -59.6, 28, 'stone-wall', 'e');
  avenue(t, [-66, 18], [-77, 18], 3, ['pear-tree', 'apple-tree']); avenue(t, [-119, 18], [-130, 18], 3, ['pear-tree', 'apple-tree']);
  return settle(t, {
    kind: side,
    streets: [[[-109, -8], [-87, -8], 2], [[-109, 42], [-87, 42], 2], [[-118, 2], [-118, 32], 2], [[-78, 2], [-78, 32], 2]],
    gardens: [['flower', -126, 6.6], ['vegetable', -126, 33], ['tea', -83, 9], ['water', -112, 7.4], ['herb', -113, -14.6], ['sunflower', -83, -14.6], ['vegetable', -73.4, 7.6], ['flower', -93, 45.8], ['herb', -103, 45.8], ['herb', -73.6, 32], ['flower', -73.4, 22.4], ['sunflower', -126.4, 23]],
    wild: [[-137, -43, -62, -30, 24], [-137, -18, -134, 1, 4], [-137, 34, -134, 54, 4], [-131, 52.4, -62, 55.4, 14], [-62.6, -18, -59.6, 6, 5], [-62.6, 30, -59.6, 48, 4], [-128, -18, -68, 48, 12]],
  });
}

// One long park between two avenues, the square and the hall at its head.
function longPark() {
  const t = site(47, 'town');
  const [cx, side] = [-98, 'CrazyPaving'];
  const [west, east] = [cx - 13, cx + 13];
  t.way([[-58, 18], [east, 18]], 3, MAIN); t.way([[west, 18], [-126, 18]], 2, side);
  for (const x of [west, east]) t.way([[x, -8], [x, 48]], 2, side);
  t.way([[-132, -8], [-66, -8]], 2, side); t.way([[-132, 48], [-66, 48]], 2, side);
  for (const x of [-126, -70]) t.way([[x, -8], [x, 48]], 2, side);
  square(t, cx, -5.8, 2.6, 11, 'Brick');
  park(t, cx - 11.4, 4.4, cx + 11.4, 46, 13, 0.6);
  // The far end of the park: a pond, a pergola walk and an orchard lawn.
  t.garden('water', cx - 6, 34); t.garden('tea', cx + 6, 34);
  for (const z of [27, 30, 33]) t.put('yard/vine-pergola', cx, z, { road: -5 });
  t.rows(['apple-tree', 'pear-tree'], cx - 9, 40, cx - 3.6, 44, 2.7, 3.4); t.rows(['apple-tree', 'pear-tree'], cx + 3.6, 40, cx + 9, 44, 2.7, 3.4);
  t.build('hall', cx, -12.2);
  gateway(t);
  for (const [model, x, z, rot] of [
    ['general-store', -110.4, -12.2], ['inn', -85.4, -12.2], ['church', -122, -12.2], ['mayor', -73.6, -12.4],
    ['bakery', -115.4, 3, 90], ['pub', -115.4, 28, 90], ['museum', -115.6, 36.8, 90], ['florist', -115.4, 11.4, 90],
    ['cottage', -130.4, 1, 90], ['cabin', -130.4, 12, 90], ['townhouse', -130.4, 27, 90], ['cottage', -130.4, 39, 90],
    ['police', -77.6, 13], ['goods', -64.6, 13], ['hospital', -74.4, 2, 90], ['cottage', -74.4, 29, 90], ['tool-house', -74.4, 40, 90],
    ['townhouse', -121, 44], ['cabin', -64.4, 44],
  ]) t.build(model, x, z, rot);
  t.shop('deco', -62.8, -12.4); t.shop('loft', -80, 43.8); t.shop('bloom', -133.6, -12.4); t.way([[-66, -8], [-61, -8]], 2, side); t.way([[-132, -8], [-135, -8]], 1, side);
  avenue(t, [-61, 18], [-84, 18], 3);
  return settle(t, {
    kind: side,
    streets: [[[west, -4], [west, 46], 2], [[east, -4], [east, 46], 2], [[-130, -8], [-68, -8], 2], [[-130, 48], [-68, 48], 2], [[-126, -4], [-126, 46], 2], [[-70, -4], [-70, 46], 2]],
    gardens: [['vegetable', -121, 34], ['flower', -120.6, 7], ['herb', -120.6, 22.6], ['sunflower', -120.6, -3.4], ['vegetable', -79.6, 34.6], ['tea', -79.6, 23], ['herb', -79.8, 5], ['flower', -64.6, 24], ['sunflower', -64.4, 34], ['water', -64, 1.6], ['vegetable', -116, -17.6], ['flower', -91.6, -14]],
    wild: [[-137, -43, -62, -19, 34], [-137, 50, -62, 55.4, 14], [-137, -4, -133, 48, 9], [-68, -5, -61, 10, 4], [-68, 26, -61, 41, 4]],
  });
}

// Two crescents of street curving about the square and the park.
function crescent() {
  const t = site(53, 'town');
  const [cx, cz, side] = [-98, 18, 'Herringbone'];
  t.way([[-58, cz], [-135, cz]], 3, MAIN);
  for (const r of [21, 36]) t.way(circle(cx, cz, r, 0, 180, r > 30 ? 7.5 : 10), 2, side);
  for (const a of [45, 135]) { const [c, s] = [Math.cos(a * Math.PI / 180), Math.sin(a * Math.PI / 180)]; t.way([[round(cx + 21 * c), round(cz + 21 * s)], [round(cx + 36 * c), round(cz + 36 * s)]], 2, side); }
  t.way([[cx, cz + 21], [cx, cz + 36]], 2, side);
  t.way([[-130, -8], [-66, -8]], 2, side); t.way([[-120, -24], [-76, -24]], 2, side);
  for (const x of [-120, -76]) t.way([[x, -24], [x, cz]], 2, side);
  square(t, cx, 5.4, 15.6, 9, 'Stone');
  park(t, cx - 15, 20.6, cx + 15, 38, 28, 2.4);
  t.build('hall', cx, 2);
  gateway(t);
  for (const [model, x, z, rot] of [
    ['bakery', -128, 13.4], ['inn', -112.6, 13.4], ['general-store', -83.4, 13.4], ['pub', -68.6, 13.4],
    ['church', -126.4, -12.2], ['museum', -109, -12.4], ['mayor', -87, -12.4], ['cabin', -69.8, -12.2],
    ['cottage', -114, -28.2], ['cottage', -102, -28.2], ['townhouse', -82, -28.2], ['police', -124.4, 1, 90], ['goods', -80.4, 1, 90],
    ['florist', -109.6, 44.4], ['tool-house', -86.4, 44.4], ['townhouse', -124.4, 25.4], ['hospital', -70.4, 25], ['cottage', -120.6, 34], ['cabin', -75.4, 34],
  ]) t.build(model, x, z, rot);
  t.shop('observatory', -102.8, 48, 90); t.shop('diner', -92, -28.4);
  avenue(t, [-60, cz], [-76, cz], 3); avenue(t, [-120, cz], [-134, cz], 3);
  return settle(t, {
    kind: side,
    streets: [[[-128, -8], [-68, -8], 2], [[-118, -24], [-78, -24], 2], [[cx, 40], [cx, 53], 2], [[-120, -22], [-120, 14], 2], [[-76, -22], [-76, 14], 2]],
    gardens: [['flower', -106, -3.4], ['tea', -90, -3.4], ['vegetable', -114.6, 3], ['herb', -86.4, 5], ['water', -98, -13], ['sunflower', -114, -17.4], ['vegetable', -82, -17.4], ['flower', -91.6, 47], ['herb', -114.4, 40], ['vegetable', -81.6, 40.2], ['sunflower', -66.6, 0], ['tea', -130.4, 0]],
    wild: [[-137, -43, -62, -31, 26], [-137, -24, -124, -15, 6], [-73, -24, -60, -15, 6], [-137, 30, -126, 55, 16], [-70, 32, -60, 55, 14], [-134, 21, -130, 30, 3]],
  });
}

// A square of streets on a grid with an open middle, hedged and planted: the plainest to find one's way in.
function gardenSquares() {
  const t = site(61, 'town');
  const [cx, side] = [-98, 'Gravel'];
  t.way([[-58, 18], [-134, 18]], 3, MAIN);
  for (const z of [-10, 48]) t.way([[-132, z], [-64, z]], 2, side);
  for (const x of [-132, -115, -81, -64]) t.way([[x, -10], [x, 48]], 2, side);
  square(t, cx, 4.6, 15.8, 9, 'Brick');
  park(t, cx - 15, 20.6, cx + 15, 46, 30.4, 1.2);
  t.build('hall', cx, 1.2);
  gateway(t);
  for (const [model, x, z, rot] of [
    ['inn', -109.6, -14.4], ['general-store', -86.4, -14.4], ['church', -98, -14.6], ['mayor', -72.4, -14.6], ['cottage', -123, -14.4],
    ['pub', -123.6, 13.2], ['florist', -72.6, 13.2], ['bakery', -119.4, 0, 90], ['police', -85.4, -2, 90], ['museum', -68.6, 2, 90],
    ['goods', -119.4, 29, 90], ['cottage', -119.4, 39, 90], ['hospital', -68.6, 28, 90], ['tool-house', -68.6, 39, 90],
    ['cottage', -127.6, 43.6], ['townhouse', -77, 43.4], ['cabin', -135.6, 3, 90],
  ]) t.build(model, x, z, rot);
  t.build('townhouse', -135.6, 29, 90); t.build('cabin', -135.6, 41, 90);
  t.shop('wisteria', -109.4, 1.4, 90); t.shop('honeybell', -135.2, -5.6, 90);
  avenue(t, [-65, 18], [-80, 18], 3); avenue(t, [-116, 18], [-131, 18], 3);
  for (const x of [-126, -75]) t.fence(x - 3.4, 22, x + 3.4, 26.6, 'picket');
  return settle(t, {
    kind: side,
    streets: [[[-130, -10], [-66, -10], 2], [[-130, 48], [-66, 48], 2], [[-115, -8], [-115, 46], 2], [[-81, -8], [-81, 46], 2], [[-132, -8], [-132, 46], 2], [[-64, -8], [-64, 46], 2]],
    gardens: [['vegetable', -126, 24.4], ['herb', -75, 24.4], ['flower', -126, 5], ['tea', -75.6, 5.4], ['sunflower', -126.4, 34], ['vegetable', -75.6, 34], ['water', -126.4, -3.6], ['herb', -76, -4], ['flower', -91, -4.6], ['sunflower', -105, -5]],
    wild: [[-137, -43, -62, -19, 34], [-131, 50.4, -62, 55.4, 14], [-62.6, -8, -59.4, 8, 3], [-62.6, 28, -59.4, 46, 3]],
  });
}

// The long road to the town, planted down both sides, with a halfway rest.
function byTheRoad(seed, { trees, verge, arch }) {
  const t = site(seed, 'countryside');
  t.way([[-22.2, GATE[1]], GATE], 3, MAIN);
  t.put(arch, -24.6, 18, { rot: 90, road: -5, scale: 1.6, solid: 0 });
  // Halfway: a table under a tree, a well and a seat.
  t.put('yard/garden-well', -41, 22.2); t.put('yard/picnic-table', -38.4, 21.8, { rot: 10 }); t.put('yard/park-bench', -43.4, 21.4, { rot: 180 }); t.put('oak-tree', -39.6, 24.6, { scale: 1.35 });
  t.lampsAlong([-26, 18], [-57, 18], 3, 6);
  for (let x = -27.4, n = 0; x > -57; x -= 2.45, n++) {
    if (n % 2) t.put(trees[(n >> 1) % trees.length], x, 14.4, { rot: x * 50, scale: 1.05 }); else t.put(verge[(n >> 1) % verge.length], x, 15.3, { room: 0.5 });
    if (n % 2) t.put(verge[(n >> 1) % verge.length], x, 20.7, { room: 0.5 }); else if (n % 4 === 0) t.put(trees[(n >> 2) % trees.length], x, 22, { rot: x * 30, scale: 0.8 });
  }
  t.field = (crop, x0, z0, x1, z1, dx, dz, options, fence) => { if (fence) t.fence(x0 - 1.1, z0 - 1, x1 + 1.1, z1 + 1, fence); t.rows(crop, x0, z0, x1, z1, dx, dz, options); };
  t.each = list => { for (const [model, x, z, rot = 0] of list) t.put(model, x, z, { rot }); };
  return t;
}
const LAVENDER = { room: 0.45, scale: 1.22 };
const SUNFLOWER = { room: 0.25, scale: 1.8 };

// A little of everything: an orchard, a paddock, pumpkins and a corner of flowers.
function meadows() {
  const t = byTheRoad(83, { trees: ['oak-tree', 'pear-tree'], verge: ['yard/flower-bed', 'yard/hedge-1x2', 'yard/lavender-row'], arch: 'yard/garden-arch' });
  t.field(['apple-tree', 'pear-tree'], -53, -1.4, -40, 9.4, 3.3, 3.5);
  t.field('yard/lavender-row', -36, 1.6, -31.6, 10, 2.15, 1.4, LAVENDER);
  t.fence(-55, 27, -39, 41, 'ranch-fence', 'nesw');
  t.each([['yard/hay-bales', -52.6, 29, 20], ['yard/hay-bales', -50.4, 28.6, 80], ['yard/water-trough', -42, 29.4], ['yard/farm-cart', -44, 38, 200], ['oak-tree', -48.6, 35], ['yard/hay-bales', -52.8, 38.8, 60]]);
  t.field(['yard/pumpkin-patch', 'flora/strawberry-patch'], -35.4, 28, -26.4, 34, 2.2, 1.9, {}, 'picket');
  t.garden('herb', -32, 39.6); t.garden('sunflower', -27, 39.6); 
  t.each([['yard/scarecrow', -30.6, 30.9], ['yard/beehive', -38, 5], ['yard/beehive', -38, 7], ['yard/windmill', -34, -3], ['yard/firewood-stack', -29.6, 4]]);
  t.woods(-56, 44, -25, 55, 14);
  return t.finish();
}

// Straight rows of fruit trees either side of the road.
function orchards() {
  const t = byTheRoad(89, { trees: ['apple-tree', 'pear-tree'], verge: ['yard/hedge-1x2', 'flora/bloom-bush', 'yard/flower-bed'], arch: 'yard/hedge-arch' });
  t.field('apple-tree', -54, -2.4, -42, 10.4, 3.2, 3.2); t.field('pear-tree', -38, -2.4, -29, 10.4, 3.2, 3.2);
  t.field('pear-tree', -54.6, 27.4, -45, 40.6, 3.2, 3.3); t.field('apple-tree', -41, 28, -28, 40.6, 3.2, 3.2);
  t.each([['yard/beehive', -40, 1], ['yard/beehive', -40, 4], ['yard/beehive', -40, 7], ['yard/farm-cart', -26.4, 24.4, 30], ['yard/cider-barrels', -27, 21.4, 90], ['yard/wheelbarrow', -43, 31, 40], ['yard/hay-bales', -43, 39, 10], ['yard/beehive', -43, 35]]);
  t.woods(-56, 44, -25, 55, 14);
  return t.finish();
}

// Bands of lavender, sunflowers and tulips, a windmill over them.
function flowerFields() {
  const t = byTheRoad(97, { trees: ['pear-tree', 'oak-tree'], verge: ['yard/lavender-row', 'yard/flower-bed', 'yard/rose-obelisk'], arch: 'yard/garden-arch' });
  t.field('yard/lavender-row', -54.4, -1.6, -43, 9.6, 2.2, 1.4, LAVENDER);
  t.field('flora/sunflower', -39.6, 0, -30, 9.6, 1.05, 1.6, SUNFLOWER);
  t.field('flora/sunflower', -54.6, 27, -46, 40, 1.05, 1.7, SUNFLOWER);
  t.field('yard/tulip-tub', -43, 28, -36.4, 40, 1.6, 2, { room: 0.4 });
  t.field('yard/lavender-row', -33, 28, -26, 40.6, 2.2, 1.5, LAVENDER);
  t.put('upgrades/mill-1', -40.6, 45.8, { scale: 1.1 });
  t.each([['yard/beehive', -41.4, 2], ['yard/beehive', -41.4, 6], ['yard/potting-bench', -28.4, 4, 90], ['yard/wheelbarrow', -44.6, 34, 30], ['yard/farm-cart', -34.6, 43.4, 20]]);
  t.woods(-56, 45, -25, 55, 12, ['pear-tree', 'oak-tree']);
  return t.finish();
}

// Fenced paddocks and hay, troughs and carts, pumpkins by the lane.
function paddocks() {
  const t = byTheRoad(101, { trees: ['oak-tree', 'pine-tree'], verge: ['yard/hedge-1x2', 'yard/hay-bales', 'flora/berry-bush'], arch: 'yard/town-gate' });
  t.fence(-55.6, -3, -42, 11, 'ranch-fence'); t.fence(-39, -3, -29, 11, 'ranch-fence');
  t.fence(-55.6, 27, -41, 42, 'ranch-fence');
  t.each([
    ['yard/water-trough', -44, 0], ['yard/hay-bales', -53, 0, 20], ['yard/hay-bales', -51, 0.6, 70], ['oak-tree', -48, 6], ['yard/water-trough', -31, 1], ['yard/hay-bales', -37, 8.6, 40],
    ['yard/hay-bales', -53, 29.6, 10], ['yard/hay-bales', -50.6, 29.4, 80], ['yard/water-trough', -43.4, 38], ['oak-tree', -49, 36], ['yard/farm-cart', -44.6, 30, 210],
    ['yard/windmill', -37.8, 29.6], ['yard/firewood-stack', -35, 29], ['yard/milk-churns', -33.4, 29.2], ['yard/farm-cart', -29.6, 29.6, 25], ['yard/log-bench', -26, 30],
  ]);
  t.field(['yard/corn-stook', 'yard/corn-stook', 'yard/hay-bales'], -37, 34, -27, 41, 2.6, 2.4);
  t.woods(-56, 45, -25, 55, 16, ['oak-tree', 'pine-tree']);
  return t.finish();
}

// The farm's own ground: the lanes about the beds, the garden south of them and, in a new farmyard, open
// meadow all the way to the pond in place of the ravine.
function farmyard(seed, structures) {
  const t = site(seed, 'farm');
  const { town } = t;
  Object.assign(town.structures, structures);
  t.each = list => { for (const [model, x, z, rot = 0] of list) t.put(model, x, z, { rot }); };
  t.orchard = (x0, z0, x1, z1, dx = 3.2, dz = 3.2) => { for (let z = z0, n = 0; z <= z1; z += dz) for (let x = x0; x <= x1; x += dx) t.trees([[x, z, 0.9, n++ % 2]]); };
  t.lanes = (kind, lanes) => { for (const [points, wide = 1] of lanes) if (wide > 1) t.way(points, wide, kind); else t.road(points, kind); };
  town.paths.push([[3.5, 1.6], [3.5, 43]], [[3.5, 43], [3.5, 45.7]], [[-22.2, 8.5], [-22.2, 26.4]], [[-22.2, 26.4], [3.5, 26.4]], [[-22.2, 43], [3.5, 43]], [[-9.5, 43], [-9.5, 45.7]], [[-22.2, 26.4], [-22.2, 43]], [[-22.2, 43], [-22.2, 45.7], [-21.35, 45.7]], [[-21.35, 45.7], [3.5, 45.7]], [[3.5, 2.5], [12.2, 2.5]], [[3.5, 12], [14.2, 12]]);
  t.south = kind => {
    for (const z of [10, 20]) t.lamps([[4.18, z]]);
    for (const x of [-16, -6]) t.lamps([[x, 27.3]]);
    ({
      mixed() { t.garden('vegetable', -16.6, 30.4); t.garden('flower', -9.6, 31); t.garden('tea', -2.4, 30.8); t.garden('herb', -16.4, 37.6); t.garden('water', -9.4, 37.8); t.garden('sunflower', -2.4, 37.6); },
      fruit() {
        t.rows(['flora/blueberry-bush', 'flora/raspberry-bush'], -19, 29.4, -12, 40.6, 1.7, 1.9, { room: 0.35 });
        t.fence(-7.7, 28.4, 2.1, 35, 'picket'); t.rows('flora/strawberry-patch', -6.6, 29.4, 1, 34, 1.5, 1.5, { room: 0.4 });
        t.garden('tea', -3, 38.6); t.put('yard/garden-well', -9, 38);
      },
      roses() {
        for (const x of [-16.4, -2.4]) for (const z of [31, 38.4]) t.garden('flower', x, z);
        t.put('yard/gazebo', -9.4, 34.6);
        for (const x of [-12.6, -6.2]) for (const z of [32, 37.4]) t.put('yard/rose-obelisk', x, z);
      },
      pumpkins() {
        t.fence(-20.1, 29, -8.9, 39.8, 'ranch-fence'); t.rows('yard/pumpkin-patch', -19, 30, -10, 40, 2.3, 2);
        t.rows('flora/sunflower', -5.4, 30, 1.2, 40, 1.05, 2, SUNFLOWER); t.put('yard/scarecrow', -7.6, 35);
      },
    })[kind]();
  };
  return t;
}

// A farmyard laid out anew: its `lanes` of `kind`, then what is planted, then the doors, lamps and woods.
function newYard(seed, structures, { kind, lanes, lamps, south, plant }) {
  const t = farmyard(seed, structures);
  const { town } = t;
  town.land.hills.push([-27, -41, 8, 3], [-34, -44, 6, 1.8], [-19.6, -38, 5, 1.4]);
  town.land.boulders = structuredClone(base.land.boulders.filter(([x, z]) => z < -30 && x < -15));
  t.lanes(kind, lanes);
  const ways = town.paths.map(pointsOf);
  for (const { key, door } of plots(town.structures)) {
    const near = nearLine(ways, door);
    if (!['oak', 'campfire', 'lounge'].includes(key) && near.gap > 0.5 && near.gap < 7) t.road([door.map(round), near.at.map(round)], kind);
  }
  for (const [from, to, wide = 1, every = 7] of lamps) t.lampsAlong(from, to, wide, every);
  plant(t);
  t.south(south);
  // Flowers and pots about the walls, and trees behind it all.
  for (const { key, at: [x, z], half: [hx, hz] } of plots(town.structures)) if (['farmhouse', 'greenhouse', 'nursery', 'shed', 'coop', 'stand'].includes(key)) {
    for (const side of [-1, 1]) {
      t.put(['yard/flower-bed', 'yard/planter-box', 'yard/flower-pots'][Math.floor(t.roll() * 3)], x + side * (hx - 0.4), z + hz + 0.65, { room: 0.4, road: 0.5 });
      t.put(['yard/rain-barrel', 'yard/tulip-tub', 'flora/bloom-bush', 'yard/hedge-ball'][Math.floor(t.roll() * 4)], x + side * (hx + 0.75), z + 0.3, { room: 0.4, road: 0.5 });
    }
  }
  t.woods(-56, -43, -30, -37, 8); t.woods(-23, -36, 10, -28, 9); t.woods(-31, -34, -20, -12, 7); t.woods(-56, -12, -24, -5, 7);
  hands(t);
  return t.finish();
}

// Everyone who works on the farm by a door of it; those at the pond, the piers and the court stay there.
function hands(t) {
  const { people, structures } = t.town;
  const doors = Object.fromEntries(plots(structures).map(({ key, door }) => [key, door]));
  const posts = { Marisol: 'farmhouse', Bram: 'dock', Sol: 'shed', Juniper: 'nursery', Kenji: 'terrace', Dusty: 'coop', Luna: 'lighthouse', Clover: 'greenhouse', Silas: 'dock', Barnaby: 'lighthouse', Hazel: 'coop' };
  for (const [name, key] of Object.entries(posts)) {
    const [x, z] = doors[key] ?? [structures.dock[0] - 4.4, structures.dock[1]];
    const spots = [[1.6, 0.9], [-1.6, 0.9], [1.3, 1.5], [-1.3, 1.5], [2.2, 0.8], [-2.2, 0.8], [0, 1.6], [0.4, 2.2], [2.6, 1.6], [-2.6, 1.6], [0, 3], [3, 2.4], [-3, 2.4]].map(([dx, dz]) => [round(x + dx), round(z + dz)]);
    const at = spots.find(p => plots(structures).every(plot => beside(plot, p) > 0.95) && t.town.objects.every(o => far(o.at, p) > (o.solid ?? 0) + 1.1) && t.town.trees.every(tree => far(tree, p) > 1.6) && Object.values(people).every(other => far(other, p) > 1) && t.town.lanterns.every(l => far(l, p) > 1.1) && !inField(p));
    if (at) people[name] = [...at, 0];
  }
}

// The farm as it has always been.
function firstFarm() {
  const t = farmyard(83, {});
  const { town } = t;
  town.objects = base.objects.filter(o => o.at[1] < -5 && o.at[0] > GATE[0]).map(o => structuredClone(o));
  town.trees = base.trees.filter(([x, z]) => z < 6 && x > -21);
  town.paths.splice(-2, 2);
  town.paths.unshift(...base.paths.slice(0, FARM_WAYS).map(p => structuredClone(p)), [[0.2, 1.6], [3.5, 1.6]]);
  town.lanterns = base.lanterns.filter(([x, z]) => z < 9 && x > -21);
  town.land = structuredClone(base.land);
  // The ravine ends short of the town, and the ground is level where the long road runs.
  town.land.ravines[0].splice(0, 2, [-57, -9], [-47, -9.4], [-38, -11]);
  town.land.hills = town.land.hills.filter(([x, z, radius]) => x > GATE[0] && !(x < -22 && z + radius > 6));
  town.land.boulders = town.land.boulders.filter(([x, z]) => !(x < -22 && z > 6));
  t.south('mixed');
  return t.finish();
}

const BY_THE_BEDS = [[[-22.2, 8.5], [-22.2, 2.5], [3.5, 2.5]]];

// A paved court with a well before the farmhouse, everything else about it.
const courtyard = () => newYard(113, {
  farmhouse: [-4, -11.6], greenhouse: [-12, -11], nursery: [-19.4, -8.6], shed: [-12.6, -1.6], terrace: [-19.4, 0], coop: [-11.8, -15.4], tower: [-18.6, -14.4],
  stand: [5.9, -4.4], lounge: [9.8, -6.6], campfire: [8, -15.3], lighthouse: [-10, -25], oak: [-22.4, -13],
}, {
  kind: 'Gravel', south: 'mixed',
  lanes: [BY_THE_BEDS, [[[3, 2.5], [3, -25], [12.6, -25]], 2], [[[-9, -4.2], [-19, -4.2]]], [[[1, -5], [3, -5]], 2], [[[-4, -1.4], [-4, 2.5]], 2], [[[-15.8, -4.2], [-15.8, -17], [-24, -17.6], [-33, -24]]], [[[3, -21], [-10, -21]]]],
  lamps: [[[3, -9], [3, -24], 2, 6], [[-15.8, -5], [-15.8, -17], 1, 6], [[2, -21], [-9, -21], 1, 6]],
  plant(t) {
    t.paved(-9, -8.6, 1, -1.6, 'Stone');
    const on = (model, x, z, rot = 0) => t.put(model, x, z, { rot, road: -5 });
    on('yard/garden-well', -4, -5);
    for (const [x, z] of [[-8.4, -8], [0.4, -8], [-8.4, -2.2], [0.4, -2.2]]) on('yard/topiary', x, z);
    on('yard/park-bench', -7, -8); on('yard/parasol-table', -7.2, -3.2); on('yard/planter-box', -5.8, -5, 90); on('yard/planter-box', -2.2, -5, 90); on('yard/farm-cart', -0.4, -6.4, -60);
    t.orchard(-5, -28.6, 9, -27.6, 3.4); t.garden('herb', -20, -21.6); t.garden('vegetable', -4.6, -23.6); t.garden('flower', -1.4, -16.6);
    t.garden('tea', 8, -20.8); t.orchard(-11, -18, -9, -17.6);
    for (let z = -23; z < 1; z += 3.3) t.put('yard/lavender-row', 4.9, z, { rot: 90, room: 0.5 });
  },
});

// A straight avenue of flowers and clipped trees from the beds up to the farmhouse door, with the buildings in pairs beside it.
const avenueFarm = () => newYard(127, {
  farmhouse: [-4.5, -20.2], greenhouse: [-11, -4.6], nursery: [-11, -11.8], shed: [1.2, -5], stand: [1.4, -8.6], lounge: [6.4, -11.6], campfire: [8, -4.7],
  coop: [1.6, -19.2], tower: [-13, -18.4], terrace: [-19.2, 0], lighthouse: [-11, -25.6], oak: [-18.6, -10.6],
}, {
  kind: 'Cobble', south: 'fruit',
  lanes: [BY_THE_BEDS, [[[-5, 2.5], [-5, -17.9]], 3], [[[-15, -15.2], [10.6, -15.2], [10.6, -25], [12.6, -25]], 2], [[[-15, -15.2], [-24, -17], [-33, -24]]], [[[-15, -15.2], [-15, -22], [-11, -22.6]]]],
  lamps: [[[-5, 1], [-5, -15], 3, 5], [[-1, -15.2], [10, -15.2], 2, 6]],
  plant(t) {
    for (let z = 0.9, n = 0; z > -14; z -= 1.45, n++) for (const x of [-7.1, -2.9]) t.put(n % 2 ? 'yard/topiary' : 'yard/flower-bed', x, z, { rot: 90, room: 0.45 });
    t.garden('flower', -9.4, -20); t.garden('vegetable', 6.6, -20.4); t.garden('herb', -18.4, -6.6); t.garden('sunflower', -19, -20.6); t.garden('tea', 6.6, -25);
    t.orchard(-6, -28.4, 9, -27.6, 3.3);
  },
});

// A round lane with the camp on the green in its middle, like the Round Green in town.
const roundYard = () => newYard(131, {
  farmhouse: [-4.5, -20.8], greenhouse: [-15.8, -12], nursery: [-17.6, -21.2], shed: [-13.8, -3], terrace: [-19.6, 0], stand: [4.6, -7.4], lounge: [9.2, -9], campfire: [-5, -11.1],
  coop: [4, -16.6], tower: [8.8, -16.4], lighthouse: [-10.6, -26], oak: [-20.6, -7],
}, {
  kind: 'Brick', south: 'roses',
  lanes: [[circle(-5, -10, 7.4)], BY_THE_BEDS, [[[-5, -2.6], [-5, 2.5]], 2], [[[2, -7.6], [6.6, -3], [6.6, 2.5]]], [[[0.2, -15.2], [2.4, -21], [9, -25], [12.6, -25]]], [[[-10.2, -15.3], [-20, -15.4], [-33, -24]]], [[[2.4, -21], [-1, -23.4], [-10.6, -23]]]],
  lamps: [[[3, -21.4], [8.6, -24.8], 1, 4], [[-12, -15.4], [-21, -15.8], 1, 6]],
  plant(t) {
    for (const a of [20, 65, 115, 160, 217, 340]) t.lamps([[round(-5 + 8.3 * Math.cos(a * Math.PI / 180)), round(-10 + 8.3 * Math.sin(a * Math.PI / 180))]]);
    for (let a = 8; a < 360; a += 17) t.put('yard/flower-bed', -5 + 8.5 * Math.cos(a * Math.PI / 180), -10 + 8.5 * Math.sin(a * Math.PI / 180), { rot: 90 - a, room: 0.45 });
    t.garden('vegetable', 9.6, -20.6); t.garden('herb', -20.4, -24); t.garden('tea', 9, -3.6);
    t.orchard(-5, -29.2, 9, -28.6, 3.4); t.orchard(-11.4, 0.4, -7, 0.6); t.orchard(1, -26, 6, -25.6);
  },
});

// Along the water: the farmhouse, the shop and the lighthouse on a boarded walk, the glasshouses inland of a green.
const seaside = () => newYard(139, {
  farmhouse: [4.6, -11.6], stand: [4.4, -2.4], lounge: [8.5, -5.2], campfire: [-4.2, -10.7], greenhouse: [-14, -3.4], nursery: [-14, -10.6], shed: [-14, -16.8], terrace: [-19.9, 0.1],
  coop: [-3, -18.8], tower: [0.4, -18.6], lighthouse: [4.4, -21.4], oak: [-19.8, -8.4],
}, {
  kind: 'Sand', south: 'pumpkins',
  lanes: [BY_THE_BEDS, [[[-9.8, 2.5], [-9.8, -19]], 2], [[[-9.8, -15.8], [11, -15.8]]], [[[-9.8, -19], [-22, -19.5], [-33, -24]]], [[[4.06, -9.3], [1.2, -9.3], [1.2, 2.5]]]],
  lamps: [[[-9.8, 0], [-9.8, -18], 2, 6], [[-8, -15.8], [10, -15.8], 1, 7], [[11.2, 1], [11.2, -24], 1, 6]],
  plant(t) {
    t.road([[11.2, 2.5], [11.2, -25], [12.6, -25]], 'Planks');
    t.each([['yard/beach-lounger', 9.6, -12.4, 90], ['yard/beach-lounger', 9.6, -14, 90], ['yard/surf-rack', 9.4, -10, 90], ['yard/park-bench', 9.9, -18, 90], ['yard/cocoa-stand', 9, 0.6]]);
    t.garden('flower', -2.4, -3.4); t.garden('herb', -18.8, -14.4); t.garden('vegetable', -4, -23.8); t.garden('tea', 0.2, -13.6); t.garden('water', -6.8, -3);
    t.orchard(-19.6, -29, 4, -26.6, 3.4); t.orchard(-14.4, -23, -9, -22.6);
  },
});

// One straight street with the buildings along it.
const mainStreet = () => newYard(149, {
  farmhouse: [-4.5, -13.6], greenhouse: [-12.6, -14], nursery: [-19.6, -14.2], shed: [1.6, -13], coop: [6, -13], campfire: [-7, -4.7], stand: [3.2, -2.6], lounge: [7.6, -5],
  terrace: [-19.6, 0], tower: [-14.2, -5], lighthouse: [-10, -25.6], oak: [-22, -6.2],
}, {
  kind: 'Gravel', south: 'mixed',
  lanes: [BY_THE_BEDS, [[[-22, -10], [10, -10]], 2], [[[-1.4, -10], [-1.4, 2.5]], 2], [[[-8.4, -10], [-8.4, -22]]], [[[10, -10], [10, -25], [12.6, -25]]], [[[-22, -10], [-33, -24]]]],
  lamps: [[[-20, -10], [9, -10], 2, 6.5], [[10, -12], [10, -24], 1, 6]],
  plant(t) {
    t.garden('flower', -3.4, -20.6); t.garden('vegetable', 3.6, -20.6); t.garden('herb', -15, -23); t.garden('tea', 7, -24.4);
    t.orchard(-3, -28.4, 9, -27.6, 3.3); t.orchard(-22, -20.6, -18, -20);
    for (let x = -21; x < 9; x += 2.4) t.put('yard/lavender-row', x, -8.5, { room: 0.5 });
  },
});

// A formal kitchen garden in four quarters, with a well where its paths cross.
const kitchenGarden = () => newYard(151, {
  farmhouse: [-7, -17.6], greenhouse: [-18, -8.2], nursery: [-1, -18], shed: [-19, -14.6], coop: [5, -18.4], stand: [4.2, -4.2], lounge: [8.4, -4.4], campfire: [8, -12.7],
  terrace: [-19.6, 0], tower: [-12.4, -17.6], lighthouse: [-9, -25.6], oak: [-20.8, -19.8],
}, {
  kind: 'Herringbone', south: 'fruit',
  lanes: [BY_THE_BEDS, [[[-14, -14], [0, -14], [0, -1.6], [-14, -1.6], [-14, -14]]], [[[-7, -14], [-7, -9.6]]], [[[-7, -6], [-7, 2.5]]], [[[-14, -7.8], [-8.8, -7.8]]], [[[-5.2, -7.8], [0, -7.8]]], [circle(-7, -7.8, 1.8)], [[[0, -1.6], [0, 2.5]]],
    [[[0, -14], [2.4, -14], [2.4, -21.6], [10, -21.6], [10, -25], [12.6, -25]]], [[[2.4, -21.6], [-9, -21.6], [-22, -22], [-33, -24]]]],
  lamps: [[[-14, -13], [-14, -2], 1, 5], [[2.4, -21.6], [-20, -22], 1, 7]],
  plant(t) {
    t.put('yard/garden-well', -7, -7.8);
    t.garden('vegetable', -10.6, -11); t.garden('herb', -3.4, -11); t.garden('flower', -10.6, -4.6); t.garden('tea', -3.4, -4.6);
    for (const x of [-13.2, -0.9]) for (const z of [-13.1, -8.8, -6.8, -2.5]) t.put('yard/topiary', x, z, { room: 0.35, road: 0.5 });
    t.orchard(-3, -28.4, 9, -27.6, 3.3); t.garden('sunflower', -16.4, -25.4);
  },
});

// The house among rows of fruit trees.
const orchardHouse = () => newYard(157, {
  farmhouse: [-12, -11.8], greenhouse: [-4.6, -11.8], nursery: [-19, -15.6], shed: [-9.6, -3.4], coop: [-0.6, -5], stand: [5.6, -3], lounge: [9.4, -4.4], campfire: [8, -14.3],
  terrace: [-19.6, 0], tower: [-14.4, -3.6], lighthouse: [-10, -25.6], oak: [-22.8, -13],
}, {
  kind: 'Dirt', south: 'fruit',
  lanes: [BY_THE_BEDS, [[[-22, -8], [3, -8]], 2], [[[3, 2.5], [3, -25], [12.6, -25]], 2], [[[-5.6, -8], [-5.6, 2.5]]], [[[3, -21.6], [-10, -21.6], [-22, -22], [-33, -24]]]],
  lamps: [[[-20, -8], [2, -8], 2, 7], [[3, -10], [3, -24], 2, 7]],
  plant(t) {
    t.orchard(-14, -19.4, 1, -15.2, 3); t.orchard(-3.6, -28.8, 10, -27.4, 3.2); t.orchard(-22, -28, -14.6, -25, 3.2);
    t.garden('flower', 6.4, -20.6); t.garden('herb', -9.8, 0.2);
    t.each([['yard/farm-cart', -1.6, -10.2, -60], ['yard/hay-bales', 0.6, -12]]);
  },
});

// Two wide roads meeting at a well, and a corner of the farm in each quarter.
const crossroads = () => newYard(163, {
  farmhouse: [-9.8, -13.6], nursery: [-15.8, -13.2], shed: [-20.6, -14.6], greenhouse: [1.4, -13.6], coop: [7, -13], stand: [2.6, -2.6], lounge: [6.6, -4.4], campfire: [-10.2, -3.5],
  terrace: [-19.6, 0], tower: [-9.6, -18.8], lighthouse: [-4, -25.6], oak: [3, -20.4],
}, {
  kind: 'Stone', south: 'roses',
  lanes: [BY_THE_BEDS, [[[-4, 2.5], [-4, -6.6]], 2], [[[-4, -11.4], [-4, -22]], 2], [[[-22, -9], [-6.4, -9]], 2], [[[-1.6, -9], [10.4, -9]], 2], [circle(-4, -9, 2.4)], [[[10.4, -9], [10.4, -25], [12.6, -25]]], [[[-22, -9], [-33, -24]]]],
  lamps: [[[-8, -9], [-21, -9], 2, 6], [[0, -9], [10, -9], 2, 6], [[-4, -12.6], [-4, -21], 2, 6]],
  plant(t) {
    t.put('yard/garden-well', -4, -9);
    t.garden('flower', 7.2, -18.6); t.garden('vegetable', -16.4, -23.6); t.garden('herb', -0.4, -20.4); t.garden('tea', 5.6, -24.6); t.garden('sunflower', -10.6, -23.6);
    t.orchard(0, -28.8, 9, -28, 3.2); t.orchard(8, -0.6, 10, 0);
  },
});

// A fenced paddock with the farm all round it.
const paddockYard = () => newYard(167, {
  farmhouse: [-4.6, -20.6], greenhouse: [-12, -21.2], coop: [0, -20.2], lighthouse: [5.2, -21.8], nursery: [-18.2, -8.4], shed: [-18.8, -15.2], campfire: [8, -12.7], stand: [5.2, -1.4], lounge: [9, -3.4],
  terrace: [-19.6, 0], tower: [-17.4, -21.8], oak: [-22.2, -14.4],
}, {
  kind: 'Cobble', south: 'pumpkins',
  lanes: [BY_THE_BEDS, [[[-14, -17], [2.6, -17], [2.6, -3], [-14, -3], [-14, -17]]], [[[-6, -3], [-6, 2.5]]], [[[2.6, -17], [8.6, -17], [8.6, -25], [12.6, -25]]], [[[-14, -17], [-22, -20.6], [-33, -24]]]],
  lamps: [[[-14, -16], [-14, -4], 1, 6], [[2, -17], [-13, -17], 1, 7]],
  plant(t) {
    t.fence(-11.2, -14.8, 0.2, -5, 'ranch-fence');
    t.each([['yard/hay-bales', -9.4, -12.8], ['yard/hay-bales', -1.6, -7, 90], ['yard/farm-cart', -5.6, -10, -60], ['yard/scarecrow', -2.4, -12.6]]);
    t.rows('yard/pumpkin-patch', -9.6, -8.6, -5.4, -6.4, 2.1, 2.1);
    t.garden('flower', 5.4, -26.6); t.orchard(-19, -28.6, 1, -26.4, 3.2);
  },
});

// A horseshoe lane, open to the beds, with the house in the bend.
const horseshoe = () => newYard(173, {
  farmhouse: [-5, -12.4], greenhouse: [-17.8, -8.6], nursery: [-17.6, -14.4], shed: [-10.4, -4.4], coop: [0.2, -6.4], campfire: [8, -12.7], stand: [6.2, -2.6], lounge: [9.8, -4],
  terrace: [-19.6, 0], tower: [4.8, -18.4], lighthouse: [-10, -25.8], oak: [-22.2, -13],
}, {
  kind: 'EdgedBrick', south: 'mixed',
  lanes: [BY_THE_BEDS, [[[-14, 2.5], [-14, -9], ...[165, 150, 135, 120, 105, 90, 75, 60, 45, 30, 15].map(a => [round(-5 + 9 * Math.cos(a * Math.PI / 180)), round(-9 - 9 * Math.sin(a * Math.PI / 180))]), [4, -9], [4, 2.5]]], [[[-5.54, -9.9], [-5.54, 2.5]], 2],
    [[[-5, -18], [-5, -22], [9, -22], [9, -25], [12.6, -25]]], [[[-5, -22], [-22, -22], [-33, -24]]]],
  lamps: [[[-5.54, -8], [-5.54, 1], 2, 5], [[-3, -22], [8, -22], 1, 6]],
  plant(t) {
    for (let z = -8.6; z < 1.6; z += 2.1) for (const x of [-7.4, -3.7]) t.put('yard/flower-bed', x, z, { rot: 90, room: 0.45 });
    t.garden('water', -10.4, 0); t.garden('vegetable', -10, -9.4); t.garden('flower', -0.4, -11.2); t.garden('tea', 0.6, -25.6);
    t.orchard(-2, -28.8, 9, -28.4, 3.3); t.orchard(-21, -26.4, -15, -25.6, 3.2);
  },
});

export const TOWNS = [
  ['market-town', 'Market town', () => roundGreen(true)], ['round-green', 'Round Green', roundGreen], ['octagon', 'Octagon Town', octagonTown], ['long-park', 'Long Park', longPark],
  ['crescent', 'Crescent', crescent], ['garden-squares', 'Garden Squares', gardenSquares],
];
export const COUNTRYSIDE = [
  ['meadows', 'Meadows', meadows], ['orchards', 'Orchards', orchards], ['flower-fields', 'Flower Fields', flowerFields], ['paddocks', 'Paddocks', paddocks],
];
// The first is the farm to go back to, and what a new town brings with it.
export const FARMS = [
  ['original', 'Original farm', firstFarm], ['courtyard', 'Courtyard', courtyard], ['avenue', 'Avenue', avenueFarm], ['round-yard', 'Round Yard', roundYard], ['seaside', 'Seaside', seaside],
  ['main-street', 'Main Street', mainStreet], ['kitchen-garden', 'Kitchen Garden', kitchenGarden], ['orchard-house', 'Orchard House', orchardHouse], ['crossroads', 'Crossroads', crossroads], ['paddock', 'Paddock', paddockYard], ['horseshoe', 'Horseshoe', horseshoe],
];
const drawn = plans => plans.map(([id, name, plan]) => { const part = plan(); part.objects = part.objects.filter(o => !retiredTownModel(o.model)); return { id, name, part }; });
export const templates = () => ({ towns: drawn(TOWNS), countryside: drawn(COUNTRYSIDE), farms: drawn(FARMS) });
// Whole valleys with every template in at least one of them.
export const valleys = ({ towns, countryside, farms }) => Array.from({ length: Math.max(towns.length, countryside.length, farms.length) }, (_, i) => {
  const parts = [farms, countryside, towns].map(list => list[i % list.length]);
  return { name: parts.map(({ name }) => name).join(', '), town: joined(...parts.map(({ part }) => part)) };
});

// What would go wrong in a town: things in the water, on the beds, in a wall or in the road.
export function crowded(town) {
  const found = [];
  const shops = town.objects.filter(o => o.model.startsWith('upgrades/shop-')).map(o => ({ ...o, half_width: 2.5, entry: 0 }));
  const built = [...town.buildings, ...shops];
  const lines = town.paths.map(pointsOf);
  built.forEach((b, i) => {
    const name = `${b.model} ${b.at}`;
    const quarter = (b.rot ?? 0) % 180 !== 0;
    const [hx, hz] = quarter ? [1.9, b.half_width] : [b.half_width, 1.9];
    const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1], [0, 0]].map(([x, z]) => [b.at[0] + x * hx, b.at[1] + z * hz]);
    if (corners.some(inField)) found.push(`${name}: on the beds`);
    if (corners.some(([x, z]) => x > coast(z) - 0.4)) found.push(`${name}: in the sea`);
    if (corners.some(p => inPond(p) || inCourt(p, 0.6))) found.push(`${name}: on the pond or the court`);
    if (corners.some(p => Math.abs(lift(town.land, ...p)) > 0.25)) found.push(`${name}: on a slope`);
    if (FRUIT.some(p => outside(b, p) < 0.8)) found.push(`${name}: on a fruit tree`);
    for (const plot of plots(town.structures)) if (corners.some(p => beside(plot, p) < 0.3)) found.push(`${name}: against the ${plot.key}`);
    for (const line of lines) for (let k = 1; k < line.length; k++) for (let s = 0; s <= 20; s++) {
      const p = [0, 1].map(n => line[k - 1][n] + (line[k][n] - line[k - 1][n]) * s / 20);
      if (outside(b, p) < 0.02) { found.push(`${name}: in the road at ${p.map(round)}`); s = 99; k = 999; }
    }
    built.slice(i + 1).forEach(other => {
      const q = (other.rot ?? 0) % 180 !== 0;
      const [ox, oz] = q ? [1.9, other.half_width] : [other.half_width, 1.9];
      if (Math.abs(b.at[0] - other.at[0]) < hx + ox + 0.5 && Math.abs(b.at[1] - other.at[1]) < hz + oz + 0.2) found.push(`${name}: against ${other.model} ${other.at}`);
    });
    if (far(b.at, town.fountain.at) < 4) found.push(`${name}: on the fountain`);
  });
  const farm = plots(town.structures);
  const first = new Set([...base.paths, ...base.objects].map(item => JSON.stringify(item)));
  const added = town.paths.filter(path => !first.has(JSON.stringify(path))).map(pointsOf);
  farm.forEach(({ key, at, half, door }, i) => {
    const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1], [0, 0]].map(([x, z]) => [at[0] + x * half[0], at[1] + z * half[1]]);
    if (corners.some(p => inField(p) || inPond(p) || inCourt(p) || p[0] > coast(p[1]) - 0.3)) found.push(`${key}: on the beds or in the water`);
    if (key !== 'lighthouse' && key !== 'tower' && corners.some(p => Math.abs(lift(town.land, ...p)) > 0.3)) found.push(`${key}: on a slope`);
    for (const other of farm.slice(i + 1)) if ([0, 1].every(k => Math.abs(at[k] - other.at[k]) < half[k] + other.half[k] + 0.1)) found.push(`${key}: against the ${other.key}`);
    if (!['campfire', 'lounge'].includes(key)) for (const line of added) for (let k = 1; k < line.length; k++) for (let s = 0; s <= 40; s++) {
      const p = [0, 1].map(n => line[k - 1][n] + (line[k][n] - line[k - 1][n]) * s / 40);
      if (beside({ at, half }, p) < 0.02) { found.push(`${key}: in the road at ${p.map(round)}`); s = 99; k = 999; }
    }
    if (!['campfire', 'lounge'].includes(key) && farm.some(o => o.key !== key && beside(o, door) < 0.3)) found.push(`${key}: something before its door`);
    for (const o of town.objects) if (!first.has(JSON.stringify(o)) && beside({ at, half }, o.at) < (o.solid ?? 0) * 0.6) found.push(`${key}: ${o.model} ${o.at} in it`);
    if (key !== 'terrace' && GROWS.some(p => beside({ at, half }, p) < 0.5)) found.push(`${key}: on a wild plant's spot`);
    if ((town.land.boulders ?? []).some(([x, z, size]) => beside({ at, half }, [x, z]) < size * 0.3)) found.push(`${key}: on a boulder`);
  });
  for (const o of town.objects) if (inField(o.at) || o.at[0] > coast(o.at[1]) - 0.4) found.push(`${o.model} ${o.at}: on the beds or in the sea`);
  for (const v of cast) {
    const at = town.people?.[v.name] ?? v.at;
    if (built.some(b => outside(b, at) < 0.15) || farm.some(plot => !['campfire', 'lounge', 'terrace', 'oak'].includes(plot.key) && beside(plot, at) < 0.15) || town.objects.some(o => o.solid && !o.model.includes('shop-') && far(o.at, at) < o.solid + 0.2)) found.push(`${v.name} ${at}: stands in something`);
  }
  // Walks the valley from the yard on a grid: every door must be reached.
  const reached = new Set();
  const STEP = 0.3;
  const shut = new Set();
  for (const { at: [x, z], solid } of [...town.objects.filter(o => o.solid && !o.model.includes('shop-')), { at: town.fountain.at, solid: 1.25 }]) {
    const reach = solid + 0.15;
    for (let i = Math.ceil((x - reach) / STEP); i * STEP < x + reach; i++) for (let k = Math.ceil((z - reach) / STEP); k * STEP < z + reach; k++) if (far([i * STEP, k * STEP], [x, z]) < reach) shut.add(`${i},${k}`);
  }
  const open = p => p[0] < coast(p[1]) - 0.3 && p[0] > WEST && p[1] < 57 && p[1] > -26 && !inPond(p) && lift(town.land, ...p) > -0.5
    && built.every(b => outside(b, p) > 0.12) && farm.every(plot => ['campfire', 'lounge', 'terrace'].includes(plot.key) || beside(plot, p) > 0.12);
  const queue = [[0, 6]];
  while (queue.length) {
    const cell = queue.pop();
    const key = cell.join();
    if (reached.has(key) || shut.has(key) || !open([cell[0] * STEP, cell[1] * STEP])) continue;
    reached.add(key);
    for (const [dx, dz] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) queue.push([cell[0] + dx, cell[1] + dz]);
  }
  for (const b of built) {
    const [x, z] = doorstep(b);
    const near = [-1, 0, 1, 2].some(i => [-1, 0, 1, 2].some(k => reached.has([Math.round(x / STEP) + i, Math.round(z / STEP) + k].join())));
    if (!near) found.push(`${b.model} ${b.at}: its door cannot be reached`);
  }
  for (const { key, door } of farm) {
    if (![-2, -1, 0, 1, 2].some(i => [-2, -1, 0, 1, 2].some(k => reached.has([Math.round(door[0] / STEP) + i, Math.round(door[1] / STEP) + k].join())))) found.push(`${key}: its door cannot be reached`);
  }
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const all = templates();
  const count = ({ buildings, objects, trees, paths, lanterns }) => `${buildings.length} buildings, ${objects.length} objects, ${trees.length} trees, ${paths.length} roads, ${lanterns.length} lamps`;
  for (const { name, part } of [...all.towns, ...all.countryside, ...all.farms]) console.log(`${name}: ${count(part)}`);
  for (const { name, town } of valleys(all)) for (const problem of crowded(town)) console.log(`${name}: ${problem}`);
  writeFileSync(templatesFile, `${JSON.stringify(all)}\n`);
}
