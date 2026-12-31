import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';
import { createTownEditor, nearRoad } from './town-edit.js';
import { validateTown, pointsOf, ROAD_KINDS, isModularHedge, retiredTownModel } from './town-schema.js';
import { layOut } from './town-parts.js';
import { BRIDGE, across, featureAt, lift } from './town-land.js';
import { createHistory } from './town-history.js';
import { wireMapLibrary } from './town-library-ui.js';
import { mapFilename } from './town-library.js';
import { footprint, snapEdges } from './town-layout.js';
import { wireActivity } from './town-activity.js';

const $ = selector => document.querySelector(selector);
const page = $('#town');
const stage = $('#town-stage');
const status = $('#town-status');
const DRAFT = 'orchard-town-draft';
const LIVE = 'orchard-town-live';
const embedded = new URLSearchParams(location.search).has('embed');
if (embedded) document.documentElement.classList.add('embed');
// The native game opens the editor in a window of its own, and keeps its town in a file.
const native = window.orchardTown;
const GRID = 0.25;
const STEPS = 'orchard-town-steps';
const ERASER = 'eraser';
const RUB = 0.8;
const BUILD = '../assets/farm/ui/build/';
const drawn = body => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 72 72" fill="none" stroke-linecap="butt">${body}</svg>`)}`;
const LAYOUT = [
  { id: 'road/', name: 'Country path', group: 'Roads', picture: drawn('<path d="M12 62C12 34 60 40 60 10" stroke="#9a7a4c" stroke-width="19"/><path d="M12 62C12 34 60 40 60 10" stroke="#d9ba85" stroke-width="15"/>') },
  ...Object.entries(ROAD_KINDS).map(([kind, [name, picture]]) => ({ id: `road/${kind}`, name, group: 'Roads', picture: `${BUILD}ground-${picture}.webp` })),
  { id: 'layout/lantern', name: 'Street lamp', group: 'Roads', model: 'yard/lamp-post', every: 4 },
  { id: 'land/hill', name: 'Hill', group: 'Land', picture: `${BUILD}land-raise.webp`, radius: 4 },
  { id: 'land/hollow', name: 'Hollow', group: 'Land', picture: `${BUILD}land-lower.webp`, radius: 3.5 },
  { id: 'land/plateau', name: 'Plateau', group: 'Land', picture: `${BUILD}land-level.webp`, radius: 3.4 },
  { id: 'land/ravine', name: 'Ravine', group: 'Land', picture: drawn('<path d="M10 60C16 34 52 42 62 12" stroke="#7f9150" stroke-width="26"/><path d="M10 60C16 34 52 42 62 12" stroke="#8a7355" stroke-width="17"/><path d="M10 60C16 34 52 42 62 12" stroke="#54452f" stroke-width="9"/>') },
  { id: 'land/bridge', name: 'Bridge', group: 'Land', url: 'bridge' },
  { id: 'land/boulder', name: 'Boulder', group: 'Land', model: 'flora/boulder' },
  { id: 'layout/field', name: 'Planting area', group: 'Land', picture: `${BUILD}ground-dirt.webp` },
];
const isRoad = id => Boolean(id?.startsWith('road/'));
const isDrawn = id => isRoad(id) || id === 'land/ravine';
const SHELVES = {
  Roads: a => a.group === 'Roads',
  Land: a => a.group === 'Land',
  Buildings: a => ['Town buildings', 'Shops', 'Structures'].includes(a.group) && a.id !== 'town/fountain',
  Nature: a => ['Flora', 'SDF props'].includes(a.group) || /-tree$|^wild\/|hedge|topiary/.test(a.id),
  Decorations: a => ['Yard', 'Decor'].includes(a.group) || a.id === 'town/fountain' || /^(camp|fixtures)\//.test(a.id),
  Boats: a => a.group === 'Boats' || a.id === 'pier',
  Everything: a => !a.id.startsWith('house/'),
};
const ROAD_WIDTH = 1.4;
// The zoom that shows a whole town.
const WHOLE = 0.34;
const MIDDLE = [-66, 10];
// The shop's own size on the farm (src/farm/shop.rs), which suits the shop fronts beside the town's houses too.
const SHOP_SCALE = 0.675;
// As in src/farm/lounge.rs: model, x, z and turn.
const LOUNGE = [['parasol-table', -0.1, -1, 0], ['park-bench', -0.1, -2.3, 0], ['picnic-table', 0, 1.5, 0], ['park-bench', 1.4, 0.2, -Math.PI / 2], ['leaf-lantern', -1.6, -2.2, 0], ['leaf-lantern', -1.6, 2.4, 0], ['planter-box', 1.1, -1.5, Math.PI / 2], ['kush-planter', 0.9, 2.2, 0], ['park-bench', 0, 2.9, Math.PI]];

let assets = [];
let ids = new Set();
let armed;
let townChanged = () => {};
let pathStart;
let drawing;
let erasing = false;
let turn = 0;
let selected;
let editor;
let view;
let builtIn;
let templates = { towns: [], countryside: [], farms: [] };
const say = text => { status.textContent = text.replace(/\bfields\[(\d+)\]/g, (_, index) => `Planting area ${Number(index) + 1}`).replace(/\bfields:/g, 'Planting areas:'); };
const modelUrl = (item, list) => `../assets/farm/${list === 'objects' ? item.model : `town/${item.model}`}.glb`;

function createView() {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  stage.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color('#101922');
  renderer.shadowMap.enabled = true;
  const camera = new THREE.OrthographicCamera(-20, 20, 12, -12, 0.1, 600);
  const target = new THREE.Vector3(-25, 0, 36);
  camera.position.copy(target).add(new THREE.Vector3(38, 54, 68));
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.target.copy(target);
  controls.screenSpacePanning = false;
  controls.mouseButtons = { LEFT: null, MIDDLE: THREE.MOUSE.PAN, RIGHT: THREE.MOUSE.ROTATE };
  controls.touches = { ONE: null, TWO: THREE.TOUCH.DOLLY_ROTATE };
  controls.maxPolarAngle = Math.PI * 0.46;
  controls.minZoom = 0.2;
  controls.maxZoom = 10;
  controls.zoomToCursor = true;
  controls.update();
  scene.add(new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.5));
  const sun = new THREE.DirectionalLight(0xffedd2, 2.2);
  sun.position.set(MIDDLE[0] - 40, 90, MIDDLE[1] + 53);
  sun.target.position.set(MIDDLE[0], 0, MIDDLE[1]);
  scene.add(sun.target);
  sun.castShadow = true;
  sun.shadow.mapSize.set(4096, 4096);
  Object.assign(sun.shadow.camera, { left: -105, right: 105, top: 85, bottom: -85, near: 1, far: 320 });
  sun.shadow.normalBias = 0.05;
  scene.add(sun);
  // The painted land of scripts/draw-map.py: 1400 by 780 map units, 6.5 to a metre, the farm's middle at 940, 400.
  const land = new THREE.TextureLoader().load('assets/land.webp', () => draw());
  land.colorSpace = THREE.SRGBColorSpace;
  land.anisotropy = 8;
  const [WIDE, DEEP] = [1400 / 6.5, 780 / 6.5];
  const [COLS, ROWS] = [801, 447];
  const [EAST, SOUTH] = [-240 / 6.5, -10 / 6.5];
  const sheet = new THREE.PlaneGeometry(WIDE, DEEP, COLS - 1, ROWS - 1).rotateX(-Math.PI / 2).translate(EAST, 0, SOUTH);
  sheet.setAttribute('color', new THREE.Float32BufferAttribute(new Float32Array(sheet.attributes.position.count * 3).fill(1), 3));
  const ground = new THREE.Mesh(sheet, new THREE.MeshStandardMaterial({ map: land, roughness: 1, vertexColors: true }));
  ground.receiveShadow = true;
  let lie = { plateaus: [], hills: [], ravines: [], bridges: [], boulders: [] };
  let shaping;
  const up = (x, z) => lift(lie, x, z);
  // Stands the ground on `next`, bare rock on its steep sides. Drawn at the next frame, however often it is asked.
  const shape = next => { lie = next; shaping = true; draw(); };
  // The corners of the sheet, by column and row from the north-west.
  const [west, north] = [EAST - WIDE / 2, SOUTH - DEEP / 2];
  const [wide, deep] = [WIDE / (COLS - 1), DEEP / (ROWS - 1)];
  let shaped = { plateaus: [], hills: [], ravines: [] };
  // The ground that two lies of the land may differ on, as columns and rows.
  function patch(before, after) {
    const box = new THREE.Box2();
    const take = (x, z, reach) => box.expandByPoint(new THREE.Vector2(x - reach, z - reach)).expandByPoint(new THREE.Vector2(x + reach, z + reach));
    for (const list of ['plateaus', 'hills', 'ravines']) for (let i = 0; i < Math.max(before[list].length, after[list].length); i++) {
      const [a, b] = [before[list][i], after[list][i]];
      if (JSON.stringify(a) === JSON.stringify(b)) continue;
      for (const item of [a, b]) if (item) { if (list === 'ravines') item.forEach(([x, z]) => take(x, z, 2)); else take(item[0], item[1], item[2] + (list === 'plateaus' ? 4 : 0)); }
    }
    if (box.isEmpty()) return undefined;
    const within = (value, most) => Math.max(0, Math.min(most, value));
    return [within(Math.floor((box.min.x - west) / wide) - 1, COLS - 1), within(Math.floor((box.min.y - north) / deep) - 1, ROWS - 1), within(Math.ceil((box.max.x - west) / wide) + 1, COLS - 1), within(Math.ceil((box.max.y - north) / deep) + 1, ROWS - 1)];
  }
  function reshapeGround() {
    shaping = false;
    const area = patch(shaped, lie);
    shaped = lie;
    if (!area) return;
    const { position, color, normal } = sheet.attributes;
    const [left, top, right, bottom] = area;
    for (let row = top; row <= bottom; row++) for (let col = left; col <= right; col++) {
      const i = row * COLS + col;
      position.setY(i, up(position.getX(i), position.getZ(i)) - 0.04);
    }
    const slope = new THREE.Vector3();
    for (let row = top; row <= bottom; row++) for (let col = left; col <= right; col++) {
      const i = row * COLS + col;
      const [w, e, n, s] = [col ? i - 1 : i, col < COLS - 1 ? i + 1 : i, row ? i - COLS : i, row < ROWS - 1 ? i + COLS : i];
      slope.set((position.getY(w) - position.getY(e)) / (2 * wide), 1, (position.getY(n) - position.getY(s)) / (2 * deep)).normalize();
      normal.setXYZ(i, slope.x, slope.y, slope.z);
      const rock = Math.min(1, Math.max(0, (0.86 - slope.y) * 4));
      // Snow lies on the peaks, as in the game.
      const snow = Math.min(1, Math.max(0, (position.getY(i) - 2.1) * 2)) * 0.85;
      color.setXYZ(i, 1 - rock * 0.3 + snow, 1 - rock * 0.42 + snow * 1.2, 1 - rock * 0.4 + snow * 5);
    }
    position.needsUpdate = color.needsUpdate = normal.needsUpdate = true;
    sheet.computeBoundingSphere();
  }
  const things = new THREE.Group();
  const ring = new THREE.Box3Helper(new THREE.Box3(), '#ffd27a');
  ring.visible = false;
  ring.renderOrder = 9;
  ring.material.depthTest = false;
  const knobs = new THREE.Group();
  const ghost = new THREE.Group();
  const routeLines = new THREE.Group(); scene.add(routeLines);
  const routeMaterial = new THREE.LineBasicMaterial({ color: '#e4c783', depthTest: false });
  const stopMaterial = new THREE.PointsMaterial({ color: '#e4c783', size: 0.45, depthTest: false });
  const footprints = new THREE.Group(); footprints.visible = false; scene.add(footprints);
  let layout = [];
  const footprintMaterial = new THREE.LineBasicMaterial({ color: '#e4c783', depthTest: false });
  scene.add(ground, things, knobs, ghost, ring);

  let dirty = true;
  const draw = () => { dirty = true; };
  controls.addEventListener('change', draw);
  renderer.setAnimationLoop(() => {
    if (!dirty || page.hidden) return;
    dirty = false;
    if (shaping) reshapeGround();
    renderer.render(scene, camera);
  });
  function resize() {
    const { clientWidth: w, clientHeight: h } = stage;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    const half = 22;
    camera.left = -half * w / h; camera.right = half * w / h; camera.top = half; camera.bottom = -half;
    camera.updateProjectionMatrix();
    draw();
  }
  new ResizeObserver(resize).observe(stage);

  const loader = new GLTFLoader();
  const templates = new Map();
  const shaded = model => { model.traverse(node => { if (node.isMesh) { node.castShadow = true; node.receiveShadow = true; } }); return model; };
  const marker = new THREE.Mesh(new THREE.ConeGeometry(0.4, 1.2, 6), new THREE.MeshStandardMaterial({ color: '#c9774a' }));
  marker.position.y = 0.6;
  const holder = new THREE.Group();
  holder.add(marker);
  const template = url => {
    if (!templates.has(url)) {
      templates.set(url, loader.loadAsync(url).then(({ scene: model }) => { const group = new THREE.Group(); group.add(shaded(model)); return group; }).catch(() => holder));
    }
    return templates.get(url);
  };

  const timber = (color, w, h, d, x, y, z) => { const box = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), new THREE.MeshStandardMaterial({ color, roughness: 1 })); box.position.set(x, y, z); return box; };
  const bridge = new THREE.Group();
  for (let i = 0; i < 12; i++) bridge.add(timber(['#785031', '#91633b', '#664229'][i * 7 % 3], 0.28, 0.12, BRIDGE.wide * 2, -BRIDGE.long + 0.15 + i * 0.3, 0, 0));
  for (const side of [-BRIDGE.wide, BRIDGE.wide]) {
    bridge.add(timber('#91633b', BRIDGE.long * 2 + 0.24, 0.15, 0.17, 0, 0.62, side), timber('#785031', BRIDGE.long * 2, 0.1, 0.09, 0, 0.34, side), timber('#4d301f', BRIDGE.long * 2 + 0.3, 0.28, 0.2, 0, -0.2, side * 0.86));
    for (const x of [-1, -1 / 3, 1 / 3, 1]) bridge.add(timber('#4d301f', 0.22, 0.86, 0.22, x * BRIDGE.long, 0.28, side));
  }
  const bridgeModel = new THREE.Group();
  bridgeModel.add(shaded(bridge));
  templates.set('bridge', Promise.resolve(bridgeModel));

  let revision = 0;
  const entries = [];
  // Stands a model on the ground, `above` it. The farm's own buildings do not follow the land.
  const settle = (root, x, z, above = 0, follows = true) => {
    root.userData.above = above;
    root.userData.follows = follows;
    root.position.set(x, above + (follows ? up(x, z) : 0), z);
  };
  const place = (root, item, list) => {
    settle(root, item.at[0], item.at[1], list === 'objects' ? item.y ?? 0 : 0, list !== 'fountain');
    root.rotation.y = THREE.MathUtils.degToRad(item.rot ?? 0);
    root.scale.setScalar(list === 'objects' ? item.scale ?? 1 : 1);
  };
  // The game picks a tree's model from where it stands and how big it is (src/farm/yard.rs).
  const treeModel = ([, z, size, , kind]) => (z > 24 ? (size > 1 ? 'oak-tree' : kind === 0 ? 'pine-tree' : 'pear-tree') : ['apple-tree', 'pear-tree'][kind]);
  const handleGeometry = new THREE.SphereGeometry(0.35, 12, 8);
  const handleMaterial = new THREE.MeshBasicMaterial({ color: '#ffd27a', depthTest: false });
  // A picture of each surface, a metre square, its rows across the way.
  const surfaces = new Map();
  function surface(kind) {
    if (surfaces.has(kind)) return surfaces.get(kind);
    const color = kind ? ROAD_KINDS[kind][2] : '#d9ba85';
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 128;
    const pen = canvas.getContext('2d');
    let seed = 7;
    const roll = () => { seed = seed * 16807 % 2147483647; return seed / 2147483647; };
    const tone = by => { const c = new THREE.Color(color); return `#${c.multiplyScalar(by).getHexString()}`; };
    const loose = ['LogRounds', 'SteppingStones'].includes(kind);
    const plain = ['', 'Dirt', 'Gravel', 'Sand'].includes(kind);
    if (!loose) { pen.fillStyle = plain ? color : tone(0.45); pen.fillRect(0, 0, 128, 128); }
    const tile = (x, y, w, h, gap = 1.5) => { pen.fillStyle = tone(0.82 + roll() * 0.34); pen.fillRect(x + gap, y + gap, w - gap * 2, h - gap * 2); };
    const stone = (x, y, r) => { pen.fillStyle = tone(0.82 + roll() * 0.34); pen.beginPath(); pen.ellipse(x, y, r, r * 0.86, roll() * 3, 0, 7); pen.fill(); };
    if (plain) for (let i = 0; i < (kind === 'Gravel' ? 420 : 90); i++) { pen.fillStyle = tone(kind === 'Gravel' ? 0.6 + roll() * 0.8 : 0.86 + roll() * 0.2); pen.fillRect(roll() * 128, roll() * 128, 3, 3); }
    else if (kind === 'Cobble') for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) stone(x * 16 + 8, y * 16 + 8, 7.6);
    else if (kind === 'CrazyPaving') for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) stone(x * 32 + 16 + roll() * 5, y * 32 + 16 + roll() * 5, 16);
    else if (kind === 'LogRounds') for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) stone(x * 32 + 16, y * 32 + 16, 13);
    else if (kind === 'SteppingStones') { stone(42, 32, 25); stone(86, 96, 25); }
    else if (['Planks', 'Decking', 'Sleepers'].includes(kind)) { const step = kind === 'Sleepers' ? 42.67 : 16; for (let y = 0; y < 127; y += step) tile(0, y, 128, kind === 'Sleepers' ? 28 : step); }
    else if (kind === 'Herringbone') for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) { if ((x + y) % 2) tile(x * 16, y * 16, 16, 8, 1), tile(x * 16, y * 16 + 8, 16, 8, 1); else tile(x * 16, y * 16, 8, 16, 1), tile(x * 16 + 8, y * 16, 8, 16, 1); }
    else if (['Brick', 'EdgedBrick'].includes(kind)) for (let y = 0; y < 8; y++) for (let x = -1; x < 4; x++) tile(x * 32 + (y % 2) * 16, y * 16, 32, 16);
    else for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) tile(x * 32, y * 32, 32, 32);
    if (['Decking', 'EdgedBrick', 'Slate', 'Terracotta', 'Victorian', 'Marble'].includes(kind)) { pen.fillStyle = tone(kind === 'EdgedBrick' || kind === 'Slate' ? 1.5 : 0.35); pen.fillRect(0, 0, 12, 128); pen.fillRect(116, 0, 12, 128); }
    const map = new THREE.CanvasTexture(canvas);
    map.wrapS = map.wrapT = THREE.RepeatWrapping;
    map.colorSpace = THREE.SRGBColorSpace;
    map.anisotropy = 8;
    const material = new THREE.MeshStandardMaterial({ map, roughness: 1, transparent: loose, alphaTest: loose ? 0.5 : 0, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 });
    surfaces.set(kind, material);
    return material;
  }
  const verge = new THREE.MeshStandardMaterial({ color: '#9a7a4c', roughness: 1, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 });
  // The road through `points`, measured from the first, lying on the land: its worn edge, then the way.
  function road(points, kind = '', order = 0) {
    const root = new THREE.Group();
    const [ox, oz] = points[0];
    const width = kind && kind !== 'Dirt' ? 1 : ROAD_WIDTH;
    for (const [material, half, above] of [[verge, width / 2 + 0.15, 0.012], [surface(kind), width / 2, 0.02 + (order % 50) * 0.0004]]) {
      const corners = [];
      const spots = [];
      let run = 0;
      points.slice(1).forEach((to, i) => {
        const from = points[i];
        const length = Math.hypot(to[0] - from[0], to[1] - from[1]);
        if (!length) return;
        const [ax, az] = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
        // A corner of the ribbon, so far along this leg and so far to its side.
        const corner = (along, side) => {
          const [x, z] = [from[0] + ax * along - az * side, from[1] + az * along + ax * side];
          corners.push(x - ox, up(x, z) + above, z - oz);
          spots.push(x, z);
        };
        const steps = Math.ceil(length / 0.4);
        for (let s = 0; s < steps; s++) {
          const [a, b] = [s, s + 1].map(n => n / steps * length);
          for (const [along, side] of [[a, -half], [a, half], [b, half], [a, -half], [b, half], [b, -half]]) corner(along, side);
        }
        // Fill interior bends; the road endpoints stay flat.
        for (const [end, way] of [[0, -1], [length, 1]].filter((_, end) => end === 0 ? i > 0 : i < points.length - 2)) for (let s = 0; s < 8; s++) {
          const [a, b] = [s, s + 1].map(n => n * Math.PI / 8);
          corner(end, 0);
          for (const t of way > 0 ? [a, b] : [b, a]) corner(end + way * half * Math.sin(t), half * Math.cos(t));
        }
        run += length;
      });
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute('position', new THREE.Float32BufferAttribute(corners, 3));
      geometry.setAttribute('uv', new THREE.Float32BufferAttribute(spots, 2));
      geometry.setAttribute('normal', new THREE.Float32BufferAttribute(corners.map((_, i) => i % 3 === 1 ? 1 : 0), 3));
      const mesh = new THREE.Mesh(geometry, material);
      mesh.receiveShadow = true;
      if (material !== verge) root.add(mesh);
    }
    root.position.set(ox, 0, oz);
    return root;
  }
  const fieldSoil = surface('Dirt').clone();
  fieldSoil.polygonOffset = false;
  const furrow = new THREE.MeshStandardMaterial({ color: '#755536', roughness: 1, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 });
  function fieldArea({ at: [x, z], width, depth }) {
    const root = new THREE.Group();
    const soil = new THREE.Mesh(new THREE.PlaneGeometry(width, depth), fieldSoil);
    soil.rotation.x = -Math.PI / 2;
    root.add(soil);
    for (let row = -depth / 2 + 0.5; row < depth / 2; row += 0.85) {
      const strip = new THREE.Mesh(new THREE.PlaneGeometry(Math.max(0.2, width - 0.6), 0.18), furrow);
      strip.rotation.x = -Math.PI / 2;
      strip.position.set(0, 0.006, row);
      root.add(strip);
    }
    root.position.set(x, up(x, z) + 0.04, z);
    return root;
  }
  async function rebuild(town) {
    const mine = ++revision;
    const wanted = [{ list: 'fountain', item: town.fountain }, ...town.buildings.map((item, index) => ({ list: 'buildings', index, item })), ...town.objects.map((item, index) => ({ list: 'objects', index, item }))];
    const built = await Promise.all(wanted.map(async entry => ({ entry, source: await template(modelUrl(entry.item, entry.list === 'objects' ? 'objects' : 'town')) })));
    const planted = await Promise.all(town.trees.map(async (tree, index) => ({ tree, index, source: await template(`../assets/farm/${treeModel(tree)}.glb`) })));
    const [houseT, towerT, coopT, beaconT] = await Promise.all(['farmhouse', 'world/water-tower', 'coop-wood', 'cape-beacon'].map(name => template(`../assets/farm/${name}.glb`)));
    const [rockT, bridgeT] = await Promise.all([template('../assets/farm/flora/boulder.glb'), template('bridge')]);
    const [lampT, glassT, nurseryT, shedT, terraceT, shopT, fireT, ...seats] = await Promise.all(['yard/lamp-post', 'world/greenhouse', 'world/nursery-1', 'world/drying-station', 'world/terrace-1', 'upgrades/shop-apothecary', 'yard/fire-pit', ...LOUNGE.map(([model]) => `yard/${model}`)].map(name => template(`../assets/farm/${name}.glb`)));
    if (mine !== revision) return;
    if (JSON.stringify(lie) !== JSON.stringify(town.land)) shape(JSON.parse(JSON.stringify(town.land)));
    things.clear();
    entries.length = 0;
    const add = (root, ref) => { root.userData.ref = ref; things.add(root); entries.push(root); };
    for (const { entry, source } of built) {
      const root = source.clone();
      place(root, entry.item, entry.list);
      add(root, entry.index === undefined ? { list: entry.list } : { list: entry.list, index: entry.index });
    }
    for (const { tree, index, source } of planted) {
      const root = source.clone();
      settle(root, tree[0], tree[1]);
      root.scale.setScalar(1.3);
      add(root, { list: 'trees', index });
    }
    const [house, tower, coop, beacon] = [houseT, towerT, coopT, beaconT].map(source => source.clone());
    const { farmhouse, stand, tower: towerAt, coop: coopAt, tower_turn: turn } = town.structures;
    const { structures } = town;
    for (const [key, root, at, scale, spin] of [['farmhouse', house, farmhouse, 1.15, 0], ['tower', tower, towerAt, 1.15, turn], ['coop', coop, coopAt, 1.15, 0]]) {
      root.position.set(at[0], 0, at[1]);
      root.scale.setScalar(scale);
      root.rotation.y = spin;
      add(root, { list: 'structures', key });
    }
    const stall = shopT.clone();
    stall.children[0].position.z = -2.3 / SHOP_SCALE;
    stall.scale.setScalar(SHOP_SCALE);
    stall.position.set(stand[0], 0, stand[1]);
    add(stall, { list: 'structures', key: 'stand' });
    beacon.position.set(structures.lighthouse[0], 0, structures.lighthouse[1]);
    add(beacon, { list: 'structures', key: 'lighthouse' });
    const fire = fireT.clone();
    fire.position.set(structures.campfire[0], 0, structures.campfire[1]);
    add(fire, { list: 'structures', key: 'campfire' });
    for (const [key, source, scale] of [['greenhouse', glassT, 1.3], ['nursery', nurseryT, 1.78], ['shed', shedT, 1.15], ['terrace', terraceT, 1]]) {
      const root = source.clone();
      root.position.set(structures[key][0], 0, structures[key][1]);
      root.scale.setScalar(scale);
      add(root, { list: 'structures', key });
    }
    const lounge = new THREE.Group();
    lounge.position.set(structures.lounge[0], 0, structures.lounge[1]);
    const paving = new THREE.Mesh(new THREE.BoxGeometry(3.5, 0.04, 5.9), new THREE.MeshStandardMaterial({ color: '#a08d72', roughness: 1 }));
    paving.position.set(-0.1, 0, 0.14);
    paving.receiveShadow = true;
    lounge.add(paving, ...seats.map((source, i) => { const [, x, z, spin] = LOUNGE[i]; const seat = source.clone(); seat.position.set(x, 0.03, z); seat.rotation.y = spin; return seat; }));
    add(lounge, { list: 'structures', key: 'lounge' });
    const [dx, dz] = structures.dock;
    const pier = new THREE.Mesh(new THREE.BoxGeometry(2.4, 0.3, 11).translate(0, 0.15, 0), new THREE.MeshStandardMaterial({ color: '#8a6a45' }));
    pier.position.set(dx, 0, dz);
    add(pier, { list: 'structures', key: 'dock' });
    town.lanterns.forEach(([x, z], index) => { const root = lampT.clone(); settle(root, x, z); add(root, { list: 'lanterns', index }); });
    town.land.boulders.forEach(([x, z, size], index) => { const root = rockT.clone(); settle(root, x, z, -0.06 * size); root.rotation.y = index * 2.4; root.scale.setScalar(size); add(root, { list: 'boulders', index }); });
    town.land.bridges.forEach(([x, z, way], index) => { const root = bridgeT.clone(); settle(root, x, z, 0, false); root.rotation.y = -THREE.MathUtils.degToRad(way); add(root, { list: 'bridges', index }); });
    town.fields.forEach((field, index) => add(fieldArea(field), { list: 'fields', index }));
    town.paths.forEach((path, index) => add(road(pointsOf(path), path.kind, index), { list: 'paths', index }));
    outline();
    draw();
  }
  const same = (a, b) => a?.list === b.list && a.index === b.index && a.point === b.point && a.key === b.key;
  const rootOf = ref => entries.find(root => same(root.userData.ref, ref));
  const smallMaterial = new THREE.MeshBasicMaterial({ color: '#fff3d6', depthTest: false, transparent: true, opacity: 0.75 });
  const rimMaterial = new THREE.LineBasicMaterial({ color: '#ffd27a', depthTest: false });
  const knob = (x, z, ref, size = 1, material = handleMaterial) => {
    const ball = new THREE.Mesh(handleGeometry, material);
    ball.position.set(x, up(x, z) + 0.1, z);
    ball.renderOrder = 9;
    ball.scale.setScalar(size);
    ball.userData.ref = ref;
    knobs.add(ball);
  };
  const circle = (x, z, radius) => {
    const points = Array.from({ length: 65 }, (_, i) => { const [a, b] = [x + Math.cos(i * Math.PI / 32) * radius, z + Math.sin(i * Math.PI / 32) * radius]; return new THREE.Vector3(a, up(a, b) + 0.06, b); });
    const line = new THREE.Line(new THREE.BufferGeometry().setFromPoints(points), rimMaterial);
    line.renderOrder = 9;
    return line;
  };
  // The big points of a road or ravine move it; the small ones between them bend it.
  function handles(ref, points) {
    const { list, index } = ref;
    points.slice(1).forEach(([x, z], i) => {
      const [px, pz] = points[i];
      if (Math.hypot(x - px, z - pz) > 1.2) knob((x + px) / 2, (z + pz) / 2, { list, index, mid: i }, 0.6, smallMaterial);
    });
    points.forEach(([x, z], point) => knob(x, z, { list, index, point }, point === ref.point ? 1.4 : 1));
  }
  function rim({ list, index }, [x, z, radius]) {
    knobs.add(circle(x, z, radius));
    knob(x, z, { list, index });
    knob(x + radius, z, { list, index, rim: true }, 0.8);
  }
  // The chosen thing wears a box; a chosen road or ravine shows its points, and a hill its rim, to be dragged.
  function bounds(root) {
    const ref = root.userData.ref;
    const record = ref && editor.get(ref);
    const asset = record?.model && assets.find(asset => asset.id === record.model);
    if (asset?.footprint) return footprint(record.at, asset.footprint, record.rot ?? 0, record.scale ?? 1);
    const box = new THREE.Box3().setFromObject(root);
    return box.isEmpty() ? undefined : { min: [box.min.x, box.min.z], max: [box.max.x, box.max.z] };
  }
  function refreshLayout() {
    layout = entries.filter(root => ['objects', 'buildings', 'fields'].includes(root.userData.ref?.list))
      .map(root => ({ root, ref: root.userData.ref, box: bounds(root) })).filter(entry => entry.box);
    for (const child of footprints.children) child.geometry.dispose();
    footprints.clear();
    for (const { box } of layout) {
      const [x, z] = box.min, [right, bottom] = box.max;
      const points = [[x,z], [right,z], [right,bottom], [x,bottom]].map(([x,z]) => new THREE.Vector3(x, up(x,z) + 0.1, z));
      const line = new THREE.LineLoop(new THREE.BufferGeometry().setFromPoints(points), footprintMaterial);
      line.renderOrder = 20; footprints.add(line);
    }
  }
  function outline() {
    refreshLayout();
    knobs.clear();
    const record = selected && editor.get({ list: selected.list, index: selected.index, key: selected.key });
    const line = ['paths', 'ravines'].includes(selected?.list);
    const hill = ['hills', 'plateaus'].includes(selected?.list);
    if (record && line) handles(selected, record);
    if (record && hill) rim(selected, record);
    frame(selected && !line && !hill && rootOf(selected));
  }
  function frame(root) {
    ring.visible = Boolean(root);
    if (root) ring.box.setFromObject(root).expandByScalar(0.08);
    draw();
  }

  const raycaster = new THREE.Raycaster();
  const flat = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
  function ray(event) {
    const bounds = renderer.domElement.getBoundingClientRect();
    raycaster.setFromCamera(new THREE.Vector2(((event.clientX - bounds.left) / bounds.width) * 2 - 1, -((event.clientY - bounds.top) / bounds.height) * 2 + 1), camera);
  }
  return {
    rebuild, resize, draw, outline, rootOf,
    footprints(visible) { footprints.visible = visible; draw(); },
    showRoute(stops) {
      for (const line of routeLines.children) line.geometry.dispose();
      routeLines.clear();
      if (stops.length) {
        const points = stops.map(stop => new THREE.Vector3(stop.at[0], up(...stop.at) + 0.15, stop.at[1]));
        const geometry = new THREE.BufferGeometry().setFromPoints(points);
        const line = new THREE.Line(geometry, routeMaterial); line.renderOrder = 25;
        const marks = new THREE.Points(geometry.clone(), stopMaterial); marks.renderOrder = 26;
        routeLines.add(line, marks);
      }
      draw();
    },
    align(asset, x, z, rotation, scale = 1, ref) {
      if (!$('#town-snap-edges').checked) return [x, z];
      let box;
      if (asset?.footprint) box = footprint([x,z], asset.footprint, rotation, scale);
      else {
        const root = ref ? rootOf(ref) : ghost.userData.url === urlOf(asset) ? ghost : undefined;
        if (!root) return [x,z];
        box = ref ? layout.find(entry => same(entry.ref, ref))?.box : bounds(root);
        if (!box) return [x,z];
        const at = ref ? editor.at(ref) : [root.position.x, root.position.z];
        const dx = x - at[0], dz = z - at[1];
        box = { min: [box.min[0] + dx, box.min[1] + dz], max: [box.max[0] + dx, box.max[1] + dz] };
      }
      const shift = snapEdges(box, layout.filter(entry => !ref || !same(entry.ref, ref)).map(entry => entry.box));
      return [x + shift[0], z + shift[1]];
    },
    thumbnail() {
      const shown = [ghost.visible, ring.visible]; ghost.visible = ring.visible = false;
      try {
        renderer.render(scene, camera);
        const small = document.createElement('canvas'); small.width = 200; small.height = 120;
        const pen = small.getContext('2d'), canvas = renderer.domElement;
        const ratio = Math.min(200 / canvas.width, 120 / canvas.height);
        const width = canvas.width * ratio, height = canvas.height * ratio;
        pen.fillStyle = '#101922'; pen.fillRect(0, 0, 200, 120);
        pen.drawImage(canvas, (200 - width) / 2, (120 - height) / 2, width, height);
        return small.toDataURL('image/webp', 0.75);
      } finally { [ghost.visible, ring.visible] = shown; draw(); }
    },
    pick(event) {
      ray(event);
      const [hit] = [knobs, things].flatMap(group => raycaster.intersectObjects(group.children.filter(child => !child.isLine), true));
      let node = hit?.object;
      while (node && !node.userData.ref) node = node.parent;
      return node?.userData.ref;
    },
    ground(event) {
      ray(event);
      const at = raycaster.ray.intersectPlane(flat, new THREE.Vector3());
      const { direction } = raycaster.ray;
      if (!at) return at;
      // Down along the ray from above the highest land to where it goes into the ground.
      const [ax, az] = [direction.x / direction.y, direction.z / direction.y];
      for (let y = 7; y > -2; y -= 0.1) if (up(at.x + ax * y, at.z + az * y) >= y) return at.set(at.x + ax * y, y, at.z + az * y);
      return at;
    },
    moveTo(ref, x, z) {
      const root = rootOf(ref);
      if (!root) return;
      settle(root, x, z, root.userData.above, root.userData.follows);
      frame(root);
    },
    // Shows a road or ravine through other points, before they are kept.
    bend(ref, points) {
      if (ref.list === 'ravines') { const next = { ...lie, ravines: lie.ravines.map((line, i) => (i === ref.index ? points : line)) }; shape(next); } else {
        const whole = rootOf({ list: 'paths', index: ref.index });
        if (!whole) return;
        const bent = road(points, editor.kind(ref), ref.index);
        whole.clear();
        whole.add(...bent.children);
        whole.position.copy(bent.position);
      }
      knobs.clear();
      handles(ref, points);
      draw();
    },
    // Shows a hill or plateau of another shape, before it is kept.
    swell(ref, record) {
      shape({ ...lie, [ref.list]: lie[ref.list].map((item, i) => (i === ref.index ? record : item)) });
      knobs.clear();
      rim(ref, record);
    },
    // What is about to be placed, under the pointer: a model, or the road drawn so far.
    async preview(url, x, z, degrees, scale) {
      const source = await template(url);
      if (!armed) return;
      if (ghost.userData.url !== url) { ghost.clear(); ghost.add(source.clone()); ghost.userData.url = url; }
      ghost.position.set(x, url === 'bridge' ? 0 : up(x, z), z);
      ghost.scale.setScalar(scale);
      ghost.rotation.y = THREE.MathUtils.degToRad(degrees);
      frame(ghost);
    },
    previewField(x, z) { ghost.clear(); ghost.position.set(0, 0, 0); ghost.rotation.y = 0; ghost.scale.setScalar(1); ghost.add(fieldArea({ at: [x, z], width: 15, depth: 7 })); draw(); },
    previewRing(x, z, radius) { ghost.clear(); ghost.userData.url = undefined; ghost.position.set(0, 0, 0); ghost.rotation.y = 0; ghost.scale.setScalar(1); ghost.add(circle(x, z, radius)); draw(); },
    previewRoad(points, kind) {
      ghost.clear();
      ghost.userData.url = undefined;
      ghost.rotation.y = 0;
      ghost.scale.setScalar(1);
      ghost.position.set(0, 0, 0);
      ghost.add(road(points, kind));
      draw();
    },
    turnPreview(degrees) { ghost.rotation.y = THREE.MathUtils.degToRad(degrees); if (ghost.children.length) frame(ghost); },
    clearPreview() { ghost.clear(); ghost.userData.url = undefined; outline(); },
    // Looks straight down, as on the map, or back from the side.
    above(on) {
      const offset = on ? new THREE.Vector3(0, 95, 0.01) : new THREE.Vector3(38, 54, 68);
      camera.position.copy(controls.target).add(offset);
      controls.enableRotate = !on;
      controls.update();
      draw();
    },
    // A small picture of a model for its tile, made once each.
    picture: (() => {
      const made = new Map();
      let studio;
      let queue = Promise.resolve();
      const shoot = async url => {
        const source = await template(url);
        if (source === holder) return undefined;
        if (!studio) {
          const paper = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
          paper.setSize(144, 144, false);
          const room = new THREE.Scene();
          room.add(new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.8));
          const light = new THREE.DirectionalLight(0xffedd2, 2.2);
          light.position.set(-3, 6, 5);
          room.add(light);
          studio = { paper, room, eye: new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 400) };
        }
        const { paper, room, eye } = studio;
        const model = source.clone();
        room.add(model);
        const ball = new THREE.Box3().setFromObject(model).getBoundingSphere(new THREE.Sphere());
        const reach = (ball.radius || 1) * 0.92;
        Object.assign(eye, { left: -reach, right: reach, top: reach, bottom: -reach });
        eye.position.copy(ball.center).add(new THREE.Vector3(0.45, 0.5, 1).normalize().multiplyScalar(100));
        eye.lookAt(ball.center);
        eye.updateProjectionMatrix();
        paper.render(room, eye);
        room.remove(model);
        return paper.domElement.toDataURL();
      };
      return url => {
        if (!made.has(url)) made.set(url, queue = queue.catch(() => {}).then(() => shoot(url)));
        return made.get(url);
      };
    })(),
    // Where a spot of ground is on the page, for tests to point at.
    screen(x, z) {
      const bounds = renderer.domElement.getBoundingClientRect();
      const at = new THREE.Vector3(x, up(x, z), z).project(camera);
      return [bounds.left + (at.x + 1) / 2 * bounds.width, bounds.top + (1 - at.y) / 2 * bounds.height];
    },
    focus(x, z, zoom = camera.zoom) {
      camera.zoom = zoom;
      camera.updateProjectionMatrix();
      const offset = camera.position.clone().sub(controls.target);
      controls.target.set(x, 0, z);
      camera.position.copy(controls.target).add(offset);
      controls.update();
      draw();
    },
    controls,
  };
}

// ---- panel -------------------------------------------------------------------------------
const snap = value => Math.round(value / GRID) * GRID + 0;

function select(ref) {
  selected = ref;
  const item = ref && editor.get(ref);
  const form = $('#town-inspector');
  const at = ref && editor.at(ref);
  form.hidden = !item || !at;
  if (item && at) {
    const line = ref.list === 'paths' || ref.list === 'ravines';
    const kind = { fields: 'field', paths: 'road', ravines: 'ravine', buildings: 'building', objects: 'object', trees: 'tree', hills: 'hill', plateaus: 'plateau', bridges: 'bridge', boulders: 'boulder' }[ref.list] ?? (ref.key === 'tower' ? 'tower' : 'plain');
    const names = { fields: 'Planting area', trees: 'Tree', lanterns: 'Street lamp', paths: 'Road', ravines: 'Ravine', hills: item[3] < 0 ? 'Hollow' : 'Hill', plateaus: 'Plateau', bridges: 'Bridge', boulders: 'Boulder', structures: { farmhouse: 'Farmhouse', stand: 'Farm stand and shop', tower: 'Water tower', coop: 'Chicken coop', lighthouse: 'Lighthouse', campfire: 'Campfire', dock: 'Harbour dock', greenhouse: 'Greenhouse', nursery: 'Nursery', shed: 'Shed', terrace: 'Stone Terrace', lounge: 'Shop terrace', oak: 'Great oak' }[ref.key] };
    const name = names[ref.list] ?? assets.find(a => a.id === (ref.list === 'objects' ? item.model : `town/${item.model}`))?.name ?? item.model;
    $('#town-selected').textContent = name;
    $('#town-x').value = at[0];
    $('#town-z').value = at[1];
    $('#town-rot').value = kind === 'tower' ? Math.round(editor.town.structures.tower_turn * 180 / Math.PI) : kind === 'plateau' ? item[4] : kind === 'bridge' ? item[2] : item.rot ?? 0;
    $('#town-scale').value = kind === 'tree' || kind === 'boulder' ? item[2] : item.scale ?? 1;
    $('#town-y').value = item.y ?? 0;
    $('#town-solid').value = item.solid ?? 0;
    $('#town-width').value = item.half_width ?? '';
    $('#town-entry').value = item.entry ?? '';
    $('#town-field-width').value = item.width ?? 15;
    $('#town-field-depth').value = item.depth ?? 7;
    $('#town-radius').value = item[2];
    $('#town-raise').min = kind === 'plateau' ? 0.3 : -1.5;
    $('#town-raise').value = item[3];
    if (kind === 'road') $('#town-kind').value = editor.kind(ref);
    form.querySelectorAll('[data-for]').forEach(label => { label.hidden = !label.dataset.for.split(' ').includes(kind); });
    $('#town-rot').step = kind === 'building' || isModularHedge(item.model) ? 90 : 15;
    $('#town-delete').textContent = line ? `Delete ${name.toLowerCase()}` : 'Delete';
    $('#town-delete').disabled = ref.list === 'fountain' || ref.list === 'structures';
    $('#town-delete-point').hidden = !line || ref.point === undefined || item.length === 2;
    $('#town-stack').hidden = !(ref.list === 'objects' && isModularHedge(item.model));
    $('#town-copy').disabled = ref.list === 'fountain' || ref.list === 'structures';
  }
  view.outline();
}

const urlOf = asset => asset.url ?? `../assets/farm/${asset.model ?? asset.id}.glb`;
const find = id => [...LAYOUT, ...assets].find(a => a.id === id);
// A town building has a door, a sign and paving, and faces one of four ways. All else is an object.
const isBuilding = asset => asset.group === 'Town buildings' && asset.id !== 'town/fountain';
const sizeOf = asset => (asset.group === 'Shops' ? SHOP_SCALE : 1);
const quarter = degrees => ((Math.round(degrees / 90) % 4) + 4) % 4 * 90;
let shelf = 'Roads';

// Takes a model or a tool in hand, or puts it down.
function arm(id) {
  activityEditor?.cancel();
  armed = id;
  turn = 0;
  pathStart = undefined;
  drawing = undefined;
  if (armed) select(undefined);
  view.clearPreview();
  $('#town-stage').classList.toggle('placing', Boolean(armed));
  $('#town-erase').setAttribute('aria-pressed', String(armed === ERASER));
  $('#town-assets').querySelectorAll('button').forEach(button => button.setAttribute('aria-pressed', String(button.dataset.id === armed)));
  say(!armed ? ''
    : armed === ERASER ? 'Drag over roads, trees and decorations to rub them out. Escape puts the eraser down.'
      : isDrawn(armed) ? 'Drag to draw. Hold Shift for a straight line, or click point by point. Escape ends it.'
        : spreads(find(armed)) ? `Click to place ${find(armed).name}, or drag to lay many.`
          : `Click the ground to place ${find(armed).name}. ${find(armed).radius || armed === 'land/boulder' ? '' : 'R turns it, '}Escape puts it down.`);
}
// What a drag lays down one after another, and how far apart in metres.
const isWild = asset => asset.group === 'Flora' || /-tree$|^wild\//.test(asset.id);
const spreads = asset => asset.every ?? (isWild(asset) ? (/tree$/.test(asset.id) ? 2.4 : 1.1) : 0);

function buildPanel() {
  const shelves = $('#town-shelves');
  const list = $('#town-assets');
  const filter = $('#town-filter');
  // Tiles are pictured as they come into view.
  const seen = new IntersectionObserver(entries => entries.forEach(async ({ isIntersecting, target }) => {
    if (!isIntersecting) return;
    seen.unobserve(target);
    const picture = await view.picture(target.dataset.url).catch(() => undefined);
    if (picture) target.src = picture;
  }), { root: list, rootMargin: '200px' });
  const show = () => {
    const text = filter.value.trim().toLowerCase();
    const found = [...LAYOUT, ...assets].filter(a => !retiredTownModel(a.id)).filter(a => (text ? `${a.name} ${a.id}`.toLowerCase().includes(text) : SHELVES[shelf](a)));
    shelves.querySelectorAll('button').forEach(button => button.setAttribute('aria-pressed', String(!text && button.textContent === shelf)));
    seen.disconnect();
    list.scrollTop = 0;
    list.replaceChildren(...(found.length ? found.slice(0, 400) : [undefined]).map(a => {
      const li = document.createElement('li');
      if (!a) { li.className = 'none'; li.textContent = 'Nothing by that name.'; return li; }
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.id = a.id;
      button.title = a.name;
      button.setAttribute('aria-pressed', String(armed === a.id));
      const picture = document.createElement('img');
      picture.alt = '';
      picture.draggable = false;
      picture.width = picture.height = 72;
      if (a.picture) picture.src = a.picture;
      else { picture.src = 'data:image/gif;base64,R0lGODlhAQABAAAAACwAAAAAAQABAAA='; picture.dataset.url = urlOf(a); seen.observe(picture); }
      const name = document.createElement('span');
      name.textContent = a.name;
      button.append(picture, name);
      if (!isDrawn(a.id)) {
        button.draggable = true;
        button.addEventListener('dragstart', event => { arm(a.id); event.dataTransfer.setData('text/plain', a.id); event.dataTransfer.effectAllowed = 'copy'; event.dataTransfer.setDragImage(picture, 36, 36); });
        button.addEventListener('dragend', () => arm(undefined));
      }
      button.addEventListener('click', () => arm(armed === a.id ? undefined : a.id));
      li.append(button);
      return li;
    }));
  };
  shelves.replaceChildren(...Object.keys(SHELVES).map(name => {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'button';
    button.textContent = name;
    button.addEventListener('click', () => { shelf = name; filter.value = ''; show(); });
    return button;
  }));
  filter.addEventListener('input', show);
  show();
}

function put(asset, x, z, size = 1) {
  if (asset.id === 'layout/field') return editor.addField(x, z);
  if (asset.id === 'land/hill') return editor.addHill(x, z);
  if (asset.id === 'land/hollow') return editor.addHill(x, z, 3.5, -0.7);
  if (asset.id === 'land/plateau') return editor.addPlateau(x, z);
  if (asset.id === 'land/bridge') return editor.addBridge(x, z, turn);
  if (asset.id === 'land/boulder') return editor.addBoulder(x, z);
  if (asset.id === 'layout/lantern') return editor.addLantern(x, z);
  if (!isBuilding(asset)) {
    const ref = editor.addObject(asset.id, x, z, turn, Math.round(sizeOf(asset) * size * 100) / 100);
    // A shop front or a trunk is not walked through.
    const solid = asset.group === 'Shops' ? 1.4 : asset.id.endsWith('-tree') ? 0.25 : 0;
    if (ref && solid) editor.set(ref, { solid });
    return ref;
  }
  const ref = editor.addBuilding(asset.id.slice(5), x, z);
  if (ref && quarter(turn)) editor.set(ref, { rot: quarter(turn) });
  return ref;
}
// Placing is one step to undo, however much it sets.
function placeAt(asset, x, z, size) {
  [x,z] = view.align(asset, x, z, turn, size ?? sizeOf(asset));
  editor.begin(`placing ${asset.name}`);
  const ref = put(asset, x, z, size);
  editor.end();
  if (!ref) say('The town holds no more of these.');
  return ref;
}

const LAND_SELECT = ['paths', 'ravines', 'hills', 'plateaus'];
function wire() {
  const dom = stage;
  // What the pointer is doing: pressing open ground, dragging a thing, drawing a line, rubbing out or laying many.
  let press;
  let drag;
  let stroke;
  let rubbing;
  let laying;
  const lineAt = event => {
    const at = view.ground(event);
    const from = stroke?.[0];
    return !at || !from || !event.shiftKey ? at : Math.abs(at.x - from[0]) > Math.abs(at.z - from[1]) ? { x: at.x, z: from[1] } : { x: from[0], z: at.z };
  };
  const kindInHand = () => (isRoad(armed) ? armed.slice(5) : '');
  const hover = event => {
    if (!armed || isDrawn(armed)) return;
    const point = view.ground(event);
    if (!point) return;
    if (armed === ERASER) return view.previewRing(point.x, point.z, RUB);
    const asset = find(armed);
    if (asset.id === 'layout/field') return view.previewField(point.x, point.z);
    if (asset.radius) return view.previewRing(point.x, point.z, asset.radius);
    const [x, z] = view.align(asset, snap(point.x), snap(point.z), turn, sizeOf(asset));
    const seat = asset.id === 'land/bridge' && across(editor.town.land, [x, z]);
    view.preview(urlOf(asset), seat ? seat[0] : x, seat ? seat[1] : z, asset.id === 'land/bridge' ? -(seat?.[2] ?? turn) : isBuilding(asset) ? quarter(turn) : turn, asset.id === 'land/boulder' ? 1.6 : sizeOf(asset));
  };
  dom.addEventListener('dragover', event => { event.preventDefault(); event.dataTransfer.dropEffect = 'copy'; hover(event); });
  dom.addEventListener('dragleave', () => view.clearPreview());
  dom.addEventListener('pointerleave', () => { if (armed && !stroke) view.clearPreview(); });
  // Open ground drags the view, and so do roads and land until they are chosen, so that nothing large is moved by
  // mistake. This runs before the camera's own handler sees the press.
  dom.addEventListener('pointerdown', event => {
    if (event.button === 0 && activityEditor?.pick(view.ground(event))) { event.preventDefault(); event.stopImmediatePropagation(); return; }
    let ref = !armed && event.button === 0 ? view.pick(event) : undefined;
    if (!armed && !ref) { const at = view.ground(event); ref = at && featureAt(editor.town.land, at.x, at.z); }
    const chosen = ref && selected?.list === ref.list && selected.index === ref.index;
    const free = event.button === 0 && !armed && (!ref || LAND_SELECT.includes(ref.list) && !chosen);
    press = { ref, free, from: [event.clientX, event.clientY] };
    view.controls.mouseButtons.LEFT = free ? THREE.MOUSE.PAN : null;
    view.controls.touches.ONE = free ? THREE.TOUCH.PAN : null;
  }, true);
  dom.addEventListener('drop', event => {
    event.preventDefault();
    const id = event.dataTransfer.getData('text/plain');
    const asset = find(id);
    const point = view.ground(event);
    if (!asset || !point) return;
    const ref = placeAt(asset, snap(point.x), snap(point.z));
    arm(undefined);
    if (ref) { select(ref); say(`Placed ${asset.name}. Drag it to move it.`); }
  });
  const rubOut = point => { if (editor.erase(point.x, point.z, RUB)) say('Rubbed out. Undo brings it back.'); };
  // Nature laid by a drag varies in turn and size, so no two stand alike.
  const lay = (asset, point) => {
    laying.last = [point.x, point.z];
    const wild = isWild(asset);
    if (wild) turn = Math.round(Math.random() * 360);
    placeAt(asset, snap(point.x), snap(point.z), wild ? 0.85 + Math.random() * 0.35 : 1);
  };
  dom.addEventListener('pointerdown', event => {
    if (event.button !== 0) return;
    const point = view.ground(event);
    if (!point) return;
    if (armed) {
      dom.setPointerCapture(event.pointerId);
      if (isDrawn(armed)) { stroke = [[point.x, point.z]]; return; }
      if (armed === ERASER) { rubbing = true; editor.begin('erasing'); return rubOut(point); }
      const asset = find(armed);
      if (spreads(asset)) { laying = {}; editor.begin(`placing ${asset.name}`); return lay(asset, point); }
      const ref = placeAt(asset, snap(point.x), snap(point.z));
      if (!ref) return;
      // Land is shaped after it is placed, so it is chosen at once.
      if (asset.group === 'Land' && asset.radius) { arm(undefined); select(ref); return say('Drag the rim to size it, the middle to move it.'); }
      say(asset.id === 'land/bridge' && !across(editor.town.land, editor.at(ref), 0.5) ? 'Placed Bridge. Near a ravine it lands across it.' : `Placed ${asset.name}. Click for another, Escape puts it down.`);
      return;
    }
    if (press.free) return;
    const { ref } = press;
    const line = editor.get({ list: ref.list, index: ref.index, key: ref.key });
    // A press on the road itself moves all of it; one on a point only that.
    if (ref.mid === undefined && !ref.rim) select(ref);
    const at = ref.mid !== undefined ? [point.x, point.z] : ref.rim ? [line[0] + line[2], line[1]] : editor.at(ref);
    drag = { ref, line: LAND_SELECT.includes(ref.list) ? JSON.parse(JSON.stringify(line)) : undefined, dx: at[0] - point.x, dz: at[1] - point.z, moved: false };
    dom.setPointerCapture(event.pointerId);
  });
  // How the road, ravine or hill being dragged would lie.
  const reshaped = () => {
    const { ref, line, x, z } = drag;
    if (ref.list === 'hills' || ref.list === 'plateaus') return ref.rim ? [line[0], line[1], Math.min(20, Math.max(1, snap(Math.hypot(x - line[0], z - line[1])))), ...line.slice(3)] : [x, z, ...line.slice(2)];
    if (ref.mid !== undefined) return [...line.slice(0, ref.mid + 1), [x, z], ...line.slice(ref.mid + 1)];
    if (ref.point !== undefined) return line.map((p, i) => (i === ref.point ? [x, z] : p));
    return line.map(p => [p[0] + x - line[0][0], p[1] + z - line[0][1]]);
  };
  dom.addEventListener('pointermove', event => {
    if (press?.free) return;
    const point = lineAt(event);
    if (!point) return;
    if (stroke) {
      const [x, z] = stroke[stroke.length - 1];
      if (event.shiftKey) stroke = [stroke[0], [point.x, point.z]];
      else if (Math.hypot(point.x - x, point.z - z) > 0.35) stroke.push([point.x, point.z]);
      if (stroke.length > 1) view.previewRoad(stroke, kindInHand());
      return;
    }
    if (rubbing) { view.previewRing(point.x, point.z, RUB); return rubOut(point); }
    if (laying) { const asset = find(armed); if (Math.hypot(point.x - laying.last[0], point.z - laying.last[1]) >= spreads(asset)) lay(asset, point); return; }
    if (!drag) return hover(event);
    // A click that trembles is still a click.
    if (!drag.moved && Math.hypot(event.clientX - press.from[0], event.clientY - press.from[1]) < 4) return;
    drag.moved = true;
    drag.x = snap(point.x + drag.dx);
    drag.z = snap(point.z + drag.dz);
    if (!event.altKey && ['objects', 'buildings', 'fields'].includes(drag.ref.list)) {
      const record = editor.get(drag.ref);
      const asset = record?.model && assets.find(asset => asset.id === record.model);
      [drag.x, drag.z] = view.align(asset, drag.x, drag.z, record.rot ?? 0, record.scale ?? 1, drag.ref);
    }
    const { ref } = drag;
    // The end of a road takes hold of another road.
    if (ref.list === 'paths' && (ref.point === 0 || ref.point === drag.line.length - 1)) {
      const hold = nearRoad(editor.town.paths.filter((_, i) => i !== ref.index), [drag.x, drag.z], 0.8);
      if (hold) [drag.x, drag.z] = hold;
    }
    if (drag.line) { const next = reshaped(); if (ref.list === 'hills' || ref.list === 'plateaus') view.swell(ref, next); else view.bend(ref, next); } else view.moveTo(ref, drag.x, drag.z);
    $('#town-x').value = drag.x;
    $('#town-z').value = drag.z;
  });
  const release = event => {
    const tap = press && Math.hypot(event.clientX - press.from[0], event.clientY - press.from[1]) < 4;
    if (press?.free) { if (tap && event.type === 'pointerup') select(press.ref); press = undefined; return; }
    press = undefined;
    if (rubbing || laying) { rubbing = laying = undefined; editor.end(); return; }
    if (stroke) {
      const line = stroke;
      stroke = undefined;
      view.clearPreview();
      const kind = kindInHand();
      const made = !tap && (isRoad(armed) ? editor.addRoad(line, kind) : editor.addRavine(line));
      if (made) { pathStart = undefined; drawing = undefined; return say(isRoad(armed) ? 'Road laid. Drag again for another, Escape ends.' : 'Ravine cut. It needs a bridge to cross it.'); }
      const at = line[0].map(v => snap(v));
      const [x, z] = isRoad(armed) ? nearRoad(editor.town.paths, at, 0.8) ?? at : at;
      if (drawing) { const [px, pz] = editor.get(drawing).at(-1); if (Math.hypot(px - x, pz - z) > 0.1) editor.insertEnd(drawing, x, z); }
      else if (pathStart) { const made = isRoad(armed) ? editor.addPath(pathStart, [x, z], kind) : editor.addRavine([pathStart, [x, z]]); drawing = made && { list: made.list, index: made.index }; pathStart = undefined; }
      else { pathStart = [x, z]; view.previewRoad([pathStart, [x + 0.01, z]], kind); }
      return say('Click where it goes next. Escape ends it.');
    }
    if (drag?.moved) {
      const { ref, x, z } = drag;
      if (ref.mid !== undefined) { const made = editor.insertPoint({ list: ref.list, index: ref.index }, ref.mid, x, z); select(made ?? { list: ref.list, index: ref.index }); if (!made) say('This road holds no more bends.'); }
      else if (ref.rim) editor.set({ list: ref.list, index: ref.index }, { radius: reshaped()[2] }, 'size');
      else editor.move(ref, x, z);
    }
    drag = undefined;
  };
  dom.addEventListener('pointerup', release);
  dom.addEventListener('pointercancel', release);
  dom.addEventListener('contextmenu', event => event.preventDefault());

  const field = (id, apply) => $(id).addEventListener('change', event => {
    if (!selected) return;
    const value = Number(event.target.value);
    if (Number.isFinite(value)) apply(value);
    select(selected);
  });
  const at = () => editor.at(selected);
  field('#town-field-width', value => editor.set(selected, { width: Math.min(100, Math.max(1, value)) }));
  field('#town-field-depth', value => editor.set(selected, { depth: Math.min(100, Math.max(1, value)) }));
  field('#town-x', value => editor.move(selected, value, at()[1]));
  field('#town-z', value => editor.move(selected, at()[0], value));
  field('#town-rot', value => editor.set(selected, selected.list === 'structures' ? { turn: value * Math.PI / 180 } : ['bridges', 'plateaus'].includes(selected.list) ? { turn: (value % 360 + 360) % 360 } : { rot: selected.list === 'buildings' ? quarter(value) : value }));
  field('#town-scale', value => editor.set(selected, ['trees', 'boulders'].includes(selected.list) ? { size: Math.min(5, Math.max(0.3, value)) } : { scale: Math.min(5, Math.max(0.1, value)) }));
  field('#town-y', value => editor.set(selected, { y: Math.min(20, Math.max(-5, value)) }));
  field('#town-solid', value => editor.set(selected, { solid: Math.min(6, Math.max(0, value)) }));
  field('#town-width', value => editor.set(selected, { half_width: Math.min(8, Math.max(0.5, value)) }));
  field('#town-entry', value => {
    const half = editor.get(selected).half_width;
    editor.set(selected, { entry: Math.max(-half + 0.05, Math.min(half - 0.05, value)) });
  });
  // The sliders of a hill show it as they move, and keep it when let go.
  for (const [id, name, slot] of [['#town-radius', 'radius', 2], ['#town-raise', 'height', 3]]) {
    $(id).addEventListener('input', event => { const record = editor.get(selected).slice(); record[slot] = Number(event.target.value); view.swell(selected, record); });
    field(id, value => editor.set(selected, { [name]: value }, name === 'radius' ? 'size' : name));
  }
  const kinds = $('#town-kind');
  kinds.replaceChildren(...LAYOUT.filter(a => isRoad(a.id)).map(a => new Option(a.name, a.id.slice(5))));
  kinds.addEventListener('change', () => { if (selected) editor.setKind(selected, kinds.value); });
  $('#town-smooth').addEventListener('click', () => { select({ list: selected.list, index: selected.index }); editor.smooth(selected); });
  $('#town-straighten').addEventListener('click', () => { select({ list: selected.list, index: selected.index }); editor.straighten(selected); });
  $('#town-inspector').addEventListener('submit', event => event.preventDefault());
  $('#town-stack').addEventListener('click', () => {
    const asset = selected && assets.find(a => a.id === editor.get(selected)?.model);
    const made = asset && editor.stack(selected, asset.stack_height);
    if (made) { select(made); say('Stacked.'); }
    else say('Cannot stack higher. The editor supports up to 20 m.');
  });
  $('#town-copy').addEventListener('click', () => { const made = selected && editor.duplicate(selected); if (made) select(made); });
  const remove = ref => {
    if (!ref || !editor.remove(ref)) return;
    select(ref.point === undefined ? undefined : { list: ref.list, index: ref.index });
    const { ravines, bridges } = editor.town.land;
    say(ref.list === 'bridges' && ravines.length && !bridges.length ? 'No bridge crosses the ravine now, so nobody can walk to the pond.' : 'Deleted. Undo brings it back.');
  };
  $('#town-delete').addEventListener('click', () => remove(selected && { ...selected, point: undefined }));
  $('#town-delete-point').addEventListener('click', () => remove(selected));
  const step = way => {
    const label = editor[`${way}Label`];
    if (editor[way]()) say(`${way === 'undo' ? 'Undid' : 'Redid'}: ${label}.`);
  };
  $('#town-erase').addEventListener('click', () => arm(armed === ERASER ? undefined : ERASER));
  window.addEventListener('keydown', event => {
    if ($('#town-library').open) return;
    if (location.hash !== '#town' || /^(INPUT|SELECT|TEXTAREA)$/.test(event.target.tagName)) return;
    const mod = event.ctrlKey || event.metaKey;
    if (mod && event.key.toLowerCase() === 'z') { event.preventDefault(); step(event.shiftKey ? 'redo' : 'undo'); }
    else if (mod && event.key.toLowerCase() === 'y') { event.preventDefault(); step('redo'); }
    else if (event.key === 'Delete' || event.key === 'Backspace') remove(selected);
    else if (event.key.toLowerCase() === 'e' && !mod) arm(armed === ERASER ? undefined : ERASER);
    else if (event.key === 'Escape') { activityEditor?.cancel(); const held = armed; arm(undefined); if (!held) select(undefined); }
    else if (event.key.toLowerCase() === 'r' && armed && armed !== ERASER && !isDrawn(armed)) { turn = (turn + (isBuilding(find(armed)) || isModularHedge(armed) ? 90 : 45)) % 360; view.turnPreview(turn); }
    else if (event.key.toLowerCase() === 'r' && selected?.list === 'buildings') { editor.set(selected, { rot: quarter((editor.get(selected).rot ?? 0) + 90) }); }
    else if (event.key.toLowerCase() === 'r' && selected?.list === 'objects') { editor.set(selected, { rot: ((editor.get(selected).rot ?? 0) + (isModularHedge(editor.get(selected).model) ? 90 : 45)) % 360 }); select(selected); }
    else if (event.key.startsWith('Arrow') && selected) {
      event.preventDefault();
      const [x, z] = editor.at(selected) ?? [0, 0];
      const step = event.shiftKey ? 1 : GRID;
      editor.move(selected, x + (event.key === 'ArrowRight') * step - (event.key === 'ArrowLeft') * step, z + (event.key === 'ArrowDown') * step - (event.key === 'ArrowUp') * step);
      select(selected);
    }
  });

  $('#town-footprints').addEventListener('change', event => view.footprints(event.target.checked));
  $('#town-history-toggle').addEventListener('click', () => { const panel = $('#town-history'); panel.hidden = !panel.hidden; });
  $('#town-view-farm').addEventListener('click', () => view.focus(-5, -12, 1));
  $('#town-view-town').addEventListener('click', () => { const [x, z] = editor.town.fountain.at; view.focus(x, z, 0.8); });
  $('#town-view-pond').addEventListener('click', () => view.focus(-32, -20, 1));
  const above = $('#town-above');
  above.addEventListener('click', () => { const on = above.getAttribute('aria-pressed') !== 'true'; above.setAttribute('aria-pressed', String(on)); view.above(on); });
  const undo = $('#town-undo');
  const redo = $('#town-redo');
  undo.addEventListener('click', () => step('undo'));
  redo.addEventListener('click', () => step('redo'));
  const sync = () => {
    undo.disabled = !editor.canUndo;
    redo.disabled = !editor.canRedo;
    undo.title = `Undo ${editor.undoLabel ?? ''} (Ctrl+Z)`.replace('  ', ' ');
    redo.title = `Redo ${editor.redoLabel ?? ''} (Ctrl+Y)`.replace('  ', ' ');
  };
  editor.onChange(sync);
  sync();

  const start = (menu, list, laid, middle, zoom) => {
    menu.append(...list.map(({ id, name }) => new Option(name, id)));
    menu.addEventListener('change', () => {
      const chosen = list.find(({ id }) => id === menu.value);
      menu.value = '';
      if (!chosen) return;
      history.snapshot(editor.toTown(), `Before ${chosen.name}`);
      showHistory();
      arm(undefined);
      select(undefined);
      editor.replace(laid(chosen), chosen.name);
      view.focus(...middle, zoom);
      say(`${chosen.name} is laid out. Undo brings yours back.`);
    });
  };
  const laid = name => ({ part }) => (part ? layOut(editor.toTown(), name, part, templates) : builtIn);
  start($('#town-template'), [...templates.towns, { id: 'built-in', name: 'Original town' }], laid('town'), MIDDLE, WHOLE);
  start($('#farm-template'), templates.farms, laid('farm'), [-6, -6], 0.72);
  start($('#countryside-template'), templates.countryside, laid('countryside'), [-34, 14], 0.6);

  $('#town-reset').addEventListener('click', () => {
    if (JSON.stringify(editor.toTown()) === JSON.stringify(builtIn)) return say('Already the built-in town.');
    history.snapshot(editor.toTown(), 'Before built-in');
    showHistory();
    editor.replace(builtIn, 'built-in town');
    select(undefined);
    try { localStorage.removeItem(LIVE); } catch { /* storage blocked */ }
    say('Built-in town restored.');
  });
  $('#town-download').addEventListener('click', () => {
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot save: ${problems[0]}`);
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([`${JSON.stringify(editor.toTown(), null, 1)}\n`], { type: 'application/json' }));
    link.download = mapFilename($('#town-map-name').value.trim());
    link.click();
    URL.revokeObjectURL(link.href);
    say(`Downloaded ${link.download}.`);
  });
  $('#town-open').addEventListener('change', async event => {
    const [file] = event.target.files;
    event.target.value = '';
    if (!file) return;
    try {
      const next = JSON.parse(await file.text());
      const problems = validateTown(next, ids);
      if (problems.length) return say(`Cannot open: ${problems[0]}`);
      history.snapshot(editor.toTown(), 'Before open');
      editor.replace(next, 'opening a file');
      select(undefined);
      showHistory();
      activityEditor.cancel();
      mapLibrary.imported(file.name);
      say(`Opened ${file.name}.`);
    } catch (error) { say(`Cannot open: ${error.message}`); }
  });
  const publish = $('#town-publish');
  publish.hidden = !window.orchardDesktop?.publishTown;
  publish.addEventListener('click', async () => {
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot publish: ${problems[0]}`);
    try {
      await window.orchardDesktop.publishTown(editor.toTown());
      say('Written to assets/farm/town.json (the old one is town.previous.json). Rebuild the game to see it.');
    } catch (error) { say(`Cannot publish: ${error.message}`); }
  });
  const back = $('#town-back');
  back.hidden = !embedded;
  $('#town-play').hidden = embedded;
  back.addEventListener('click', async () => {
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot go back: ${problems[0]}`);
    try { localStorage.setItem(DRAFT, JSON.stringify(editor.toTown())); localStorage.setItem(LIVE, '1'); keepSteps(); } catch { return say('Cannot go back: the browser would not save the town.'); }
    if (native) {
      try { await native.save(editor.toTown()); } catch (error) { return say(`Cannot go back: ${error.message}`); }
      return native.done();
    }
    parent.postMessage('town-done', location.origin);
  });
  const play = $('#town-play');
  const frame = $('#town-view');
  const game = document.createElement('iframe');
  game.id = 'town-game';
  game.title = 'Town';
  game.hidden = true;
  stage.after(game);
  let reload;
  // While the game is beside the editor, each edit reloads it after a pause, so the town you see is the town you made.
  townChanged = () => {
    if (game.hidden) return;
    clearTimeout(reload);
    reload = setTimeout(() => {
      const problems = validateTown(editor.toTown(), ids);
      if (problems.length) return say(`Not reloading: ${problems[0]}`);
      try { localStorage.setItem(DRAFT, JSON.stringify(editor.toTown())); } catch { return; }
      game.contentWindow?.location.reload();
      say('Game reloaded with your edit.');
    }, 1500);
  };
  play.addEventListener('click', () => {
    if (!game.hidden) {
      clearTimeout(reload);
      game.hidden = true;
      game.removeAttribute('src');
      frame.classList.remove('playing');
      play.textContent = 'Play';
      view.resize();
      return say('Game closed.');
    }
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot play: ${problems[0]}`);
    try { localStorage.setItem(DRAFT, JSON.stringify(editor.toTown())); } catch { return say('Cannot play: the browser would not save the draft.'); }
    game.hidden = false;
    frame.classList.add('playing');
    game.src = '../?dev&town=draft';
    play.textContent = 'Stop';
    view.resize();
    say('Loading the game beside the editor. It reloads after each edit. Walk south of the fields to the town.');
  });
}

let timer;
let quiet;
let history;
let mapLibrary;
let activityEditor;
// The steps taken outlast a trip back to the game, so what was seen there can still be undone.
function keepSteps() {
  try { sessionStorage.setItem(STEPS, JSON.stringify(editor.steps(30))); } catch { try { sessionStorage.removeItem(STEPS); } catch { /* storage blocked */ } }
}
// Every edit is saved at once and becomes the town the game loads next. A recovery point is kept once edits pause.
function saveDraft() {
  clearTimeout(timer);
  timer = setTimeout(() => {
    const town = editor.toTown();
    const problems = validateTown(town, ids);
    if (problems.length) return say(`Not saved: ${problems[0]}`);
    try {
      localStorage.setItem(DRAFT, JSON.stringify(town));
      localStorage.setItem(LIVE, '1');
      native?.save(town).catch(error => say(`Not saved: ${error.message}`));
      if (!status.textContent || status.textContent.startsWith('Not saved:')) say('Saved. The game uses this town next time it loads.');
      keepSteps();
    } catch { say('Not saved: the browser would not store the town.'); }
  }, 300);
  clearTimeout(quiet);
  quiet = setTimeout(() => { if (!validateTown(editor.toTown(), ids).length) { history.snapshot(editor.toTown(), 'Edit'); showHistory(); } }, 20000);
}

const when = at => new Date(at).toLocaleString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
function showHistory() {
  const list = $('#town-history-list');
  const items = history.list();
  list.replaceChildren(...(items.length ? items : [{ empty: true }]).map(entry => {
    const li = document.createElement('li');
    if (entry.empty) { li.textContent = 'No earlier versions yet. One is kept after every pause in editing.'; return li; }
    const { buildings, objects, trees, paths } = entry.summary;
    const text = document.createElement('span');
    text.textContent = `${when(entry.at)} · ${entry.label}`;
    const small = document.createElement('small');
    small.textContent = `${buildings} buildings, ${objects} objects, ${trees} trees, ${paths} roads`;
    text.append(small);
    const restore = document.createElement('button');
    restore.type = 'button';
    restore.className = 'button';
    restore.textContent = 'Restore';
    restore.addEventListener('click', () => {
      const town = history.get(entry.id);
      if (!town) return;
      history.snapshot(editor.toTown(), 'Before restore');
      editor.replace(town, 'restoring a version');
      select(undefined);
      showHistory();
      say(`Restored the version from ${when(entry.at)}. Your last version is in History.`);
    });
    li.append(text, restore);
    return li;
  }));
}

// The game opens the editor on the thing pressed in build mode: `pick=x,z`.
function pickAt(pick) {
  if (!pick) return;
  const [x, z] = pick.split(',').map(Number);
  const town = editor.town;
  const refs = [
    { list: 'fountain' },
    ...town.buildings.map((_, index) => ({ list: 'buildings', index })),
    ...town.objects.map((_, index) => ({ list: 'objects', index })),
    ...Object.keys(town.structures).filter(key => key !== 'tower_turn').map(key => ({ list: 'structures', key })),
  ];
  const far = ref => { const at = editor.at(ref); return at ? Math.hypot(at[0] - x, at[1] - z) : Infinity; };
  const nearest = refs.reduce((best, ref) => far(ref) < far(best) ? ref : best);
  if (far(nearest) > 0.5) return;
  select(nearest);
  view.focus(x, z);
}

async function start() {
  assets = await (await fetch('town-assets.json')).json();
  ids = new Set(assets.map(a => a.id));
  builtIn = await (await fetch('../assets/farm/town.json', { cache: 'no-cache' })).json();
  templates = await (await fetch('town-templates.json', { cache: 'no-cache' })).json();
  let town = builtIn;
  try {
    const saved = JSON.parse(native ? await native.read() : localStorage.getItem(DRAFT));
    if (saved && !validateTown(saved, ids).length) town = saved;
  } catch { /* no draft */ }
  editor = createTownEditor(town, builtIn.land);
  try { editor.resume(JSON.parse(sessionStorage.getItem(STEPS))); } catch { /* none kept */ }
  history = createHistory(localStorage);
  history.snapshot(builtIn, 'Built-in town');
  history.snapshot(town, 'Opened');
  view = createView();
  buildPanel();
  wire();
  mapLibrary = wireMapLibrary({ storage: localStorage, validate: town => validateTown(town, ids),
    town: () => editor.toTown(), thumbnail: () => view.thumbnail(), say,
    open(town) { activityEditor?.cancel(); history.snapshot(editor.toTown(), 'Before opening map'); editor.replace(town, 'opening a map version'); select(undefined); showHistory(); },
  });
  const cast = await (await fetch('../assets/farm/people/cast.json')).json();
  activityEditor = wireActivity({ editor, people: cast.villagers, say, prepare() { arm(undefined); select(undefined); }, showRoute: stops => view.showRoute(stops) });
  let sceneKey = JSON.stringify({ ...editor.town, activity: undefined });
  editor.onChange(() => {
    const key = JSON.stringify({ ...editor.town, activity: undefined });
    if (key !== sceneKey) { sceneKey = key; view.rebuild(editor.town); }
    if (selected && !editor.exists(selected)) select(undefined); else if (selected) select(selected);
    saveDraft();
    mapLibrary.changed();
    activityEditor.render();
    townChanged();
  });
  editor.removeRetired();
  view.rebuild(editor.town);
  view.resize();
  showHistory();
  pickAt(new URLSearchParams(location.search).get('pick'));
  window.townEditor = { editor, view };
}

let started;
function enter() {
  if (location.hash !== '#town' || started) return;
  started = start().catch(error => { started = undefined; say(`Could not start: ${error.message}`); });
}
window.addEventListener('hashchange', enter);
enter();
