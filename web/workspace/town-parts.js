// A valley is three parts: the farm by the sea, the town inland past its gate, and the countryside
// between them, with the long road. A template lays out one part and leaves the others as they are.
import { pointsOf } from './town-schema.js';

export const GATE = [-58, 18];
export const PARTS = ['farm', 'countryside', 'town'];
// The farm reaches this far west, and to the pond north of the countryside's fields.
export const FARM_WEST = -23.7;
export const FIELDS_NORTH = -4;
// South of this the farm has its beds and garden; the original town stood there too.
const YARD_SOUTH = 3.2;
const LISTS = ['buildings', 'objects', 'trees', 'paths', 'lanterns'];
const LAND = ['plateaus', 'hills', 'ravines', 'bridges', 'boulders'];

const mean = (points, axis) => points.reduce((sum, point) => sum + point[axis], 0) / points.length;
const middle = points => [mean(points, 0), mean(points, 1)];
const spotOf = item => (Array.isArray(item) ? (Array.isArray(item[0]) ? middle(item) : item) : item.at ?? middle(pointsOf(item)));
export const partOf = item => {
  const [x, z] = spotOf(item);
  return x < GATE[0] ? 'town' : x > FARM_WEST || z < FIELDS_NORTH ? 'farm' : 'countryside';
};

const pick = (town, mine) => ({
  ...Object.fromEntries(LISTS.map(name => [name, (town[name] ?? []).filter(mine)])),
  land: Object.fromEntries(LAND.map(name => [name, (town.land?.[name] ?? []).filter(mine)])),
  people: Object.fromEntries(Object.entries(town.people ?? {}).filter(([, at]) => mine(at))),
});

// One part of `town`.
export function split(town, name) {
  const part = pick(town, item => partOf(item) === name);
  if (name === 'town' && partOf(town.fountain) === 'town') part.fountain = town.fountain;
  if (town.activity) part.activity = {
    routes: Object.fromEntries(Object.entries(town.activity.routes ?? {}).filter(([, stops]) => partOf(stops[0].at) === name)),
    ...(name === 'farm' ? { shops: town.activity.shops ?? {} } : {}),
  };
  if (name === 'farm') { part.structures = town.structures; part.fields = town.fields; }
  return part;
}

export function join(...parts) {
  const last = key => parts.reduce((found, part) => part[key] ?? found, undefined);
  return structuredClone({
    ...(parts.some(part => part.activity) ? { activity: {
      routes: Object.assign({}, ...parts.map(part => part.activity?.routes)),
      shops: Object.assign({}, ...parts.map(part => part.activity?.shops)),
    } } : {}),
    version: 1, fountain: last('fountain'), structures: last('structures'), ...(last('fields') !== undefined ? { fields: last('fields') } : {}),
    ...Object.fromEntries(LISTS.map(name => [name, parts.flatMap(part => part[name])])),
    people: Object.assign({}, ...parts.map(part => part.people)),
    land: Object.fromEntries(LAND.map(name => [name, parts.flatMap(part => part.land[name])])),
  });
}

// `now` with the part called `name` laid out anew. The original town stands on the farm's and the countryside's
// ground, so a new farmyard goes in north of it, and a new town or countryside clears it away for the first of each.
export function layOut(now, name, part, { towns, countryside, farms }) {
  const north = item => spotOf(item)[1] < YARD_SOUTH && partOf(item) === 'farm';
  if (now.fountain && partOf(now.fountain) !== 'town') {
    const south = item => !north(item);
    if (name === 'farm') return { ...join(pick(now, south), { ...pick(part, north), structures: part.structures, fields: now.fields }), fountain: now.fountain };
    const yard = { ...pick(now, north), structures: now.structures, fields: now.fields };
    const parts = { town: towns[0].part, countryside: countryside[0].part, [name]: part };
    return join(yard, pick(farms[0].part, south), parts.countryside, parts.town);
  }
  return join(...PARTS.map(each => (each === name ? part : split(now, each))));
}
