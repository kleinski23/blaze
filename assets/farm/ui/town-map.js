// Draws the land, roads and buildings of a town over the painted land of the valley map, so the map
// shows the town being played. A map unit is 1/6.5 m and the farm's middle is at 200, 160.
const SVG = "http://www.w3.org/2000/svg";
const BUILD = "assets/farm/ui/build/";
const STRUCTURES = {
  farmhouse: ["assets/farm/ui/map/farmhouse.webp", 50],
  tower: ["assets/farm/ui/map/tower.webp", 34],
  campfire: [`${BUILD}fire-pit.webp`, 24],
  greenhouse: [`${BUILD}greenhouse-4x4.webp`, 44],
  nursery: [`${BUILD}florist.webp`, 40],
  shed: [`${BUILD}tool-house.webp`, 38],
  terrace: [`${BUILD}potting-shed.webp`, 38],
  coop: [`${BUILD}cabin.webp`, 34],
  stand: [`${BUILD}general-store.webp`, 38],
};
// What each road surface looks like from afar; a bare list of points is a worn path.
export const SURFACES = {
  Dirt: "#c9a26c", Gravel: "#b3a78e", Sand: "#e2c98f", Cobble: "#958f86", Stone: "#b9ad97", CrazyPaving: "#b08d6c",
  Slate: "#5f6a78", Brick: "#b06045", Herringbone: "#a8553b", EdgedBrick: "#b3694d", Terracotta: "#c0683f",
  Victorian: "#8c6a5c", Marble: "#ddd8cc", Planks: "#96683f", Decking: "#7d5232", Sleepers: "#8f7658",
  LogRounds: "#a9824f", SteppingStones: "#a9a596",
};
// The build menu's pictures leave this much room round what they show.
const MARGIN = 1.3;
const TREES = ["oak-tree", "apple-tree", "young-oak"].map((name) => `${BUILD}${name}.webp`);

export const place = ([x, z]) => [x * 6.5 + 200, z * 6.5 + 160];

// What stands on the map, back to front: { href, x, y, width }.
export function standing(town) {
  const all = [];
  const add = (href, at, width) => { const [x, y] = place(at); all.push({ href, x, y, width }); };
  add(`${BUILD}stone-fountain.webp`, town.fountain.at, 26);
  for (const { model, at } of town.buildings) add(`${BUILD}${model}.webp`, at, 46);
  for (const [i, [x, z, size]] of (town.trees ?? []).entries()) add(TREES[i % 3], [x, z], 18 + 8 * size);
  for (const [i, { model, at, scale = 1 }] of (town.objects ?? []).entries()) {
    if (model.endsWith("-tree")) add(TREES[i % 3], at, 22 * scale);
    else if (model.startsWith("upgrades/shop-")) add(`${BUILD}general-store.webp`, at, 38 * scale);
  }
  for (const [key, [href, width]] of Object.entries(STRUCTURES)) {
    if (town.structures?.[key]) add(href, town.structures[key], width);
  }
  return all.sort((a, b) => a.y - b.y);
}

// How far west anything is built or any road goes. Trees grow all over the empty meadow.
export function westernmost(town) {
  const built = [...town.buildings.map(({ at }) => at), town.fountain.at, ...Object.values(town.structures ?? {})];
  const roads = (town.paths ?? []).flatMap((path) => path.points ?? path);
  return Math.min(...[...built, ...roads].map((point) => place(point)[0]));
}

// Where the town's name goes: over the middle of its buildings, above the northernmost.
export function townName({ buildings }) {
  const [xs, zs] = [0, 1].map((k) => buildings.map(({ at }) => at[k]));
  if (!xs.length) return place([-32, 22]);
  return place([(Math.min(...xs) + Math.max(...xs)) / 2, Math.min(...zs) - 6]);
}

// The names of the farm's own places keep as far from them as they were written on the first map.
const FIRST = { lighthouse: [-10, -25], farmhouse: [-4.8, -11.2], terrace: [-21.2, 1.4] };
export function nameFarm(map, { structures }) {
  for (const [key, first] of Object.entries(FIRST)) {
    const name = map.querySelector(`[data-name-of="${key}"]`);
    const at = structures?.[key] ?? first;
    ["x", "y"].forEach((axis, k) => name.setAttribute(axis, Number(name.getAttribute(axis)) + (at[k] - first[k]) * 6.5));
  }
}

export function drawTown(layer, town) {
  const make = (name, attributes) => {
    const node = document.createElementNS(SVG, name);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    return node;
  };
  const line = (points, stroke, width) => make("polyline", { points: points.map((point) => place(point).join(" ")).join(" "), fill: "none", stroke, "stroke-width": width, "stroke-linecap": "butt", "stroke-linejoin": "round" });
  const roads = (town.paths ?? []).map((path) => [path.points ?? path, SURFACES[path.kind] ?? "#e2c48d"]);
  const { plateaus = [], hills = [], ravines = [], bridges = [] } = town.land ?? {};
  // Light from the north-west, a dark side that fades into the meadow, and short strokes of ink down it.
  const shade = (id, x, stops) => {
    const fill = make("radialGradient", { id, cx: x, cy: x, r: 0.62 });
    fill.append(...stops.map(([offset, color, opacity]) => make("stop", { offset, "stop-color": color, "stop-opacity": opacity })));
    return fill;
  };
  const shades = [
    shade("town-hill", 0.36, [[0, "#e0dca0", 0.75], [0.45, "#b9bd7c", 0.3], [0.8, "#57633a", 0.5], [1, "#57633a", 0]]),
    shade("town-hollow", 0.62, [[0, "#6d6a45", 0.45], [0.6, "#6d6a45", 0.3], [1, "#d9d49a", 0]]),
  ];
  const relief = [...hills, ...plateaus.map(([x, z, radius, height]) => [x, z, radius + 1, height])].flatMap(([x, z, radius, height]) => {
    const [cx, cy] = place([x, z]);
    const r = radius * 6.5 * 0.9;
    const count = Math.round(r * 0.6);
    const strokes = Array.from({ length: count }, (_, i) => {
      const angle = -0.35 + i / count * 2.3;
      const [c, d] = [Math.cos(angle), Math.sin(angle)];
      return `M${cx + c * r * 0.58} ${cy + d * r * 0.58}L${cx + c * r * (0.74 + i % 3 * 0.05)} ${cy + d * r * (0.74 + i % 3 * 0.05)}`;
    }).join("");
    return [
      make("circle", { cx, cy, r, fill: `url(#town-${height > 0 ? "hill" : "hollow"})` }),
      ...(height > 0 ? [make("path", { d: strokes, stroke: "#4b4a2a", "stroke-width": 0.8, opacity: Math.min(0.6, 0.15 + height * 0.15) })] : []),
    ];
  });
  const clefts = [["#8b8a55", 15], ["#6f6a42", 10], ["#59532f", 4]].flatMap(([stroke, width]) => ravines.map((points) => line(points, stroke, width)));
  const spans = bridges.map(([x, z, way]) => {
    const [cx, cy] = place([x, z]);
    return make("path", { d: "M-12-5h24v10h-24zM-8-5v10M-4-5v10M0-5v10M4-5v10M8-5v10", transform: `translate(${cx} ${cy}) rotate(${way})`, fill: "#a87443", stroke: "#4a2f1a" });
  });
  // A square picture box, its bottom edge just below the spot the thing stands on.
  const pictures = standing(town).map(({ href, x, y, width }) => {
    const box = href.startsWith(BUILD) ? width * MARGIN : width;
    return make("image", { href, x: x - box / 2, y: y - box * 0.86, width: box, height: box, preserveAspectRatio: "xMidYMax meet" });
  });
  const [lx, ly] = place(town.structures?.lighthouse ?? [-10, -25]);
  const beacon = make("path", { d: `M${lx - 5} ${ly}l2-26h6l2 26z`, fill: "#efe2c8", stroke: "#3a261c" });
  const stripes = make("path", { d: `M${lx - 5} ${ly}l.7-9h8.6l.7 9zM${lx - 3.7} ${ly - 17}l.7-9h6l.7 9zM${lx - 4} ${ly - 32}h8l-4-6z`, fill: "#b23a2c", stroke: "#3a261c" });
  const lamp = make("rect", { x: lx - 2.5, y: ly - 32, width: 5, height: 6, fill: "#ffd670", stroke: "#3a261c" });
  layer.replaceChildren(...shades, ...relief, ...clefts, ...roads.map(([points]) => line(points, "#7a5a34", 10)), ...roads.map(([points, color]) => line(points, color, 8)), ...spans, beacon, lamp, stripes, ...pictures);
}

// The town being played: the one the Town editor left live, or the one built in.
export async function townPlayed(storage = localStorage) {
  const builtIn = async () => (await fetch("assets/farm/town.json")).json();
  try {
    const asked = new URLSearchParams(location.search).get("town") === "draft";
    if (asked || storage.getItem("orchard-town-live") === "1") {
      const draft = JSON.parse(storage.getItem("orchard-town-draft"));
      // A town from before the land could be shaped lies on the built-in land.
      if (draft?.buildings && draft.fountain) return draft.land ? draft : { ...draft, land: (await builtIn()).land };
    }
  } catch { /* storage blocked, or a broken draft */ }
  return builtIn();
}
