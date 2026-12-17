import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';
import { createTownEditor } from './town-edit.js';
import { validateTown } from './town-schema.js';
import { createHistory } from './town-history.js';

const $ = selector => document.querySelector(selector);
const page = $('#town');
const stage = $('#town-stage');
const status = $('#town-status');
const DRAFT = 'orchard-town-draft';
const LIVE = 'orchard-town-live';
const embedded = new URLSearchParams(location.search).has('embed');
if (embedded) document.documentElement.classList.add('embed');
const GRID = 0.25;
const LAYOUT = [{ id: 'layout/tree', name: 'Tree', group: 'Town layout' }, { id: 'layout/lantern', name: 'Lantern post', group: 'Town layout' }, { id: 'layout/path', name: 'Dirt path (click points, Escape ends)', group: 'Town layout' }];

let assets = [];
let ids = new Set();
let armed;
let townChanged = () => {};
let pathStart;
let drawing;
let selected;
let editor;
let view;
let builtIn;
const say = text => { status.textContent = text; };
const modelUrl = (item, list) => `../assets/farm/${list === 'objects' ? item.model : `town/${item.model}`}.glb`;

function createView() {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  stage.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color('#101922');
  const camera = new THREE.OrthographicCamera(-20, 20, 12, -12, 0.1, 600);
  const target = new THREE.Vector3(-25, 0, 36);
  camera.position.copy(target).add(new THREE.Vector3(38, 54, 68));
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.target.copy(target);
  controls.mouseButtons = { LEFT: null, MIDDLE: THREE.MOUSE.PAN, RIGHT: THREE.MOUSE.ROTATE };
  controls.touches = { ONE: null, TWO: THREE.TOUCH.DOLLY_ROTATE };
  controls.maxPolarAngle = Math.PI * 0.46;
  controls.minZoom = 0.25;
  controls.maxZoom = 10;
  controls.zoomToCursor = true;
  controls.update();
  scene.add(new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.5));
  const sun = new THREE.DirectionalLight(0xffedd2, 2.2);
  sun.position.set(-30, 60, 40);
  scene.add(sun);
  const ground = new THREE.Mesh(new THREE.PlaneGeometry(900, 900).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: '#7f9a52', roughness: 1 }));
  ground.position.y = -0.02;
  const grid = new THREE.GridHelper(200, 200, '#5f7a3f', '#6f8c47');
  grid.position.set(-25, 0, 36);
  grid.material.transparent = true;
  grid.material.opacity = 0.5;
  const things = new THREE.Group();
  const ring = new THREE.Box3Helper(new THREE.Box3(), '#ffd27a');
  ring.visible = false;
  ring.renderOrder = 9;
  ring.material.depthTest = false;
  scene.add(ground, grid, things, ring);

  let dirty = true;
  const draw = () => { dirty = true; };
  controls.addEventListener('change', draw);
  renderer.setAnimationLoop(() => {
    if (!dirty || page.hidden) return;
    dirty = false;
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
  const marker = new THREE.Mesh(new THREE.ConeGeometry(0.4, 1.2, 6), new THREE.MeshStandardMaterial({ color: '#c9774a' }));
  marker.position.y = 0.6;
  const holder = new THREE.Group();
  holder.add(marker);
  const template = url => {
    if (!templates.has(url)) {
      templates.set(url, loader.loadAsync(url).then(({ scene: model }) => { const group = new THREE.Group(); group.add(model); return group; }).catch(() => holder));
    }
    return templates.get(url);
  };

  let revision = 0;
  const entries = [];
  const place = (root, item, list) => {
    root.position.set(item.at[0], list === 'objects' ? item.y ?? 0 : 0, item.at[1]);
    root.rotation.y = list === 'objects' ? THREE.MathUtils.degToRad(item.rot ?? 0) : 0;
    root.scale.setScalar(list === 'objects' ? item.scale ?? 1 : 1);
  };
  // The game picks a tree's model from where it stands and how big it is (src/farm/yard.rs).
  const treeModel = ([, z, size, , kind]) => (z > 24 ? (size > 1 ? 'oak-tree' : kind === 0 ? 'pine-tree' : 'pear-tree') : ['apple-tree', 'pear-tree'][kind]);
  const lampGeometry = new THREE.CylinderGeometry(0.06, 0.08, 2.4, 6).translate(0, 1.2, 0);
  const lampMaterial = new THREE.MeshStandardMaterial({ color: '#2b3a3a' });
  const handleGeometry = new THREE.SphereGeometry(0.28, 10, 8);
  const handleMaterial = new THREE.MeshBasicMaterial({ color: '#ffd27a', depthTest: false });
  const trail = new THREE.LineBasicMaterial({ color: '#c79a5e', depthTest: false });
  async function rebuild(town) {
    const mine = ++revision;
    const wanted = [{ list: 'fountain', item: town.fountain }, ...town.buildings.map((item, index) => ({ list: 'buildings', index, item })), ...town.objects.map((item, index) => ({ list: 'objects', index, item }))];
    const built = await Promise.all(wanted.map(async entry => ({ entry, source: await template(modelUrl(entry.item, entry.list === 'objects' ? 'objects' : 'town')) })));
    const planted = await Promise.all(town.trees.map(async (tree, index) => ({ tree, index, source: await template(`../assets/farm/${treeModel(tree)}.glb`) })));
    const [houseT, towerT, coopT, beaconT] = await Promise.all(['farmhouse', 'world/water-tower', 'coop-wood', 'cape-beacon'].map(name => template(`../assets/farm/${name}.glb`)));
    if (mine !== revision) return;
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
      root.position.set(tree[0], 0, tree[1]);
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
    const stall = new THREE.Group();
    const wood = new THREE.MeshStandardMaterial({ color: '#b08a5a', roughness: 1 });
    const shopWood = new THREE.MeshStandardMaterial({ color: '#8a5a3a', roughness: 1 });
    stall.add(new THREE.Mesh(new THREE.BoxGeometry(2.2, 1.2, 1.0).translate(0, 0.6, -0.4), wood));
    stall.add(new THREE.Mesh(new THREE.BoxGeometry(2.7, 2.2, 2.2).translate(0, 1.1, -2.3), shopWood));
    stall.position.set(stand[0], 0, stand[1]);
    add(stall, { list: 'structures', key: 'stand' });
    beacon.position.set(structures.lighthouse[0], 0, structures.lighthouse[1]);
    add(beacon, { list: 'structures', key: 'lighthouse' });
    const fire = new THREE.Mesh(new THREE.CylinderGeometry(0.7, 0.9, 0.3, 10).translate(0, 0.15, 0), new THREE.MeshStandardMaterial({ color: '#c9774a' }));
    fire.position.set(structures.campfire[0], 0, structures.campfire[1]);
    add(fire, { list: 'structures', key: 'campfire' });
    // Buildings with no model of their own are drawn as their footprint.
    for (const [key, w, d, shift, color] of [['greenhouse', 4.9, 3.64, 0, '#8fb3a0'], ['nursery', 4.9, 3.5, 0, '#7da187'], ['shed', 3.3, 2.2, 0, '#a07a52'], ['terrace', 6.2, 5.4, -1, '#b89b6a']]) {
      const box = new THREE.Mesh(new THREE.BoxGeometry(w, key === 'terrace' ? 0.2 : 2.2, d).translate(0, key === 'terrace' ? 0.1 : 1.1, shift), new THREE.MeshStandardMaterial({ color, roughness: 1 }));
      box.position.set(structures[key][0], 0, structures[key][1]);
      add(box, { list: 'structures', key });
    }
    const [dx, dz] = structures.dock;
    const pier = new THREE.Mesh(new THREE.BoxGeometry(2.4, 0.3, 11).translate(0, 0.15, 0), new THREE.MeshStandardMaterial({ color: '#8a6a45' }));
    pier.position.set(dx, 0, dz);
    add(pier, { list: 'structures', key: 'dock' });
    town.lanterns.forEach(([x, z], index) => { const root = new THREE.Mesh(lampGeometry, lampMaterial); root.position.set(x, 0, z); add(root, { list: 'lanterns', index }); });
    town.paths.forEach((path, index) => {
      const line = new THREE.Line(new THREE.BufferGeometry().setFromPoints(path.map(([x, z]) => new THREE.Vector3(x, 0.08, z))), trail);
      line.renderOrder = 8;
      line.userData.ref = { list: 'paths', index };
      line.userData.ignore = true;
      things.add(line);
      path.forEach(([x, z], point) => { const handle = new THREE.Mesh(handleGeometry, handleMaterial); handle.position.set(x, 0.1, z); handle.renderOrder = 9; add(handle, { list: 'paths', index, point }); });
    });
    outline();
    draw();
  }
  const rootOf = ref => entries.find(root => root.userData.ref?.list === ref.list && root.userData.ref.index === ref.index && root.userData.ref.point === ref.point && root.userData.ref.key === ref.key);
  function outline() {
    const root = selected && rootOf(selected);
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
    pick(event) {
      ray(event);
      const hit = raycaster.intersectObjects(things.children, true).find(h => !h.object.userData.ignore && h.object.type !== 'Line');
      let node = hit?.object;
      while (node && !node.userData.ref && !node.userData.fixed) node = node.parent;
      if (node?.userData.fixed) return undefined;
      return node?.userData.ref;
    },
    ground(event) {
      ray(event);
      return raycaster.ray.intersectPlane(flat, new THREE.Vector3());
    },
    moveTo(ref, x, z) {
      const root = rootOf(ref);
      if (root) { root.position.x = x; root.position.z = z; outline(); }
    },
    focus(x, z) {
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
    const kind = ref.list === 'buildings' ? 'building' : ref.list === 'objects' ? 'object' : ref.list === 'trees' ? 'tree' : ref.key === 'tower' ? 'tower' : 'plain';
    const names = { trees: 'Tree', lanterns: 'Lantern', paths: `Path point ${ref.point + 1}`, structures: { farmhouse: 'Farmhouse', stand: 'Farm stand and shop', tower: 'Water tower', coop: 'Chicken coop', lighthouse: 'Lighthouse', campfire: 'Campfire', dock: 'Harbour dock', greenhouse: 'Greenhouse', nursery: 'Nursery', shed: 'Shed', terrace: 'Terrace' }[ref.key] };
    const name = names[ref.list] ?? assets.find(a => a.id === (ref.list === 'objects' ? item.model : `town/${item.model}`))?.name ?? item.model;
    $('#town-selected').textContent = name;
    $('#town-x').value = at[0];
    $('#town-z').value = at[1];
    $('#town-rot').value = kind === 'tower' ? Math.round(editor.town.structures.tower_turn * 180 / Math.PI) : item.rot ?? 0;
    $('#town-scale').value = kind === 'tree' ? item[2] : item.scale ?? 1;
    $('#town-y').value = item.y ?? 0;
    $('#town-solid').value = item.solid ?? 0;
    $('#town-width').value = item.half_width ?? '';
    $('#town-entry').value = item.entry ?? '';
    form.querySelectorAll('[data-for]').forEach(label => {
      const want = label.dataset.for;
      label.hidden = want === 'building' ? kind !== 'building' : want === 'object' ? kind !== 'object' && !(kind === 'tower' && label.textContent.startsWith('Turn')) : kind !== 'object' && kind !== 'tree';
    });
    $('#town-delete').disabled = ref.list === 'fountain' || ref.list === 'structures';
    $('#town-copy').disabled = ref.list === 'fountain' || ref.list === 'paths' || ref.list === 'structures';
  }
  view.outline();
}

function buildPanel() {
  const groups = [...new Set(assets.map(a => a.group))];
  groups.unshift('Town layout');
  const group = $('#town-group');
  group.append(new Option('All models', ''), ...groups.map(name => new Option(name, name)));
  const list = $('#town-assets');
  const filter = $('#town-filter');
  const show = () => {
    const text = filter.value.trim().toLowerCase();
    const found = [...(!group.value || group.value === 'Town layout' ? LAYOUT : []), ...assets].filter(a => (!group.value || a.group === group.value) && (!text || `${a.name} ${a.id}`.toLowerCase().includes(text)));
    list.replaceChildren(...found.slice(0, 300).map(a => {
      const li = document.createElement('li');
      const button = document.createElement('button');
      button.type = 'button';
      button.draggable = a.id !== 'layout/path';
      button.addEventListener('dragstart', event => { event.dataTransfer.setData('text/plain', a.id); event.dataTransfer.effectAllowed = 'copy'; });
      button.setAttribute('aria-pressed', String(armed === a.id));
      const small = document.createElement('small');
      small.textContent = a.id;
      button.append(a.name, small);
      button.addEventListener('click', () => {
        armed = armed === a.id ? undefined : a.id;
        pathStart = undefined;
        drawing = undefined;
        say(armed ? `Click the ground to place ${a.name}.` : '');
        show();
      });
      li.append(button);
      return li;
    }));
  };
  group.addEventListener('change', show);
  filter.addEventListener('input', show);
  show();
}

function put(asset, x, z) {
  if (asset.id === 'layout/tree') return editor.addTree(x, z, 1, 0, 0);
  if (asset.id === 'layout/lantern') return editor.addLantern(x, z);
  return asset.group === 'Town buildings' ? editor.addBuilding(asset.id.slice(5), x, z) : editor.addObject(asset.id, x, z);
}

function wire() {
  const dom = stage;
  let drag;
  dom.addEventListener('dragover', event => { event.preventDefault(); event.dataTransfer.dropEffect = 'copy'; });
  dom.addEventListener('drop', event => {
    event.preventDefault();
    const id = event.dataTransfer.getData('text/plain');
    const asset = [...LAYOUT, ...assets].find(a => a.id === id);
    const point = view.ground(event);
    if (!asset || !point) return;
    const ref = put(asset, snap(point.x), snap(point.z));
    if (ref) { select(ref); say(`Placed ${asset.name}.`); }
  });
  dom.addEventListener('pointerdown', event => {
    if (event.button !== 0) return;
    const ref = view.pick(event);
    if (ref) {
      select(ref);
      const at = editor.at(ref);
      if (!at) return;
      const point = view.ground(event);
      drag = { ref, dx: at[0] - point.x, dz: at[1] - point.z, moved: false };
      dom.setPointerCapture(event.pointerId);
      armed = undefined;
      return;
    }
    const point = view.ground(event);
    if (armed && point) {
      const x = snap(point.x), z = snap(point.z);
      if (armed.startsWith('layout/')) {
        let ref;
        if (armed === 'layout/tree') ref = editor.addTree(x, z, 1, 0, 0);
        else if (armed === 'layout/lantern') ref = editor.addLantern(x, z);
        else if (!pathStart) { pathStart = [x, z]; return say('Click where the path goes next.'); }
        else if (drawing === undefined) { ref = editor.addPath(pathStart, [x, z]); drawing = ref?.index; pathStart = undefined; }
        else ref = editor.extendPath(drawing, x, z);
        if (ref) select(ref);
        return;
      }
      const asset = assets.find(a => a.id === armed);
      const ref = put(asset, x, z);
      if (ref) { select(ref); say(`Placed ${asset.name}. Click the ground for another, or press Escape.`); }
      return;
    }
    select(undefined);
  });
  dom.addEventListener('pointermove', event => {
    if (!drag) return;
    const point = view.ground(event);
    if (!point) return;
    drag.moved = true;
    drag.x = snap(point.x + drag.dx);
    drag.z = snap(point.z + drag.dz);
    view.moveTo(drag.ref, drag.x, drag.z);
    $('#town-x').value = drag.x;
    $('#town-z').value = drag.z;
  });
  const release = () => {
    if (drag?.moved) editor.move(drag.ref, drag.x, drag.z);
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
  field('#town-x', value => editor.move(selected, value, at()[1]));
  field('#town-z', value => editor.move(selected, at()[0], value));
  field('#town-rot', value => editor.set(selected, selected.list === 'structures' ? { turn: value * Math.PI / 180 } : { rot: value }));
  field('#town-scale', value => editor.set(selected, selected.list === 'trees' ? { size: Math.min(3, Math.max(0.3, value)) } : { scale: Math.min(5, Math.max(0.1, value)) }));
  field('#town-y', value => editor.set(selected, { y: Math.min(20, Math.max(-5, value)) }));
  field('#town-solid', value => editor.set(selected, { solid: Math.min(6, Math.max(0, value)) }));
  field('#town-width', value => editor.set(selected, { half_width: Math.min(8, Math.max(0.5, value)) }));
  field('#town-entry', value => {
    const half = editor.get(selected).half_width;
    editor.set(selected, { entry: Math.max(-half + 0.05, Math.min(half - 0.05, value)) });
  });
  $('#town-inspector').addEventListener('submit', event => event.preventDefault());
  $('#town-copy').addEventListener('click', () => { const made = selected && editor.duplicate(selected); if (made) select(made); });
  const remove = () => {
    if (!selected || selected.list === 'fountain' || selected.list === 'structures') return;
    editor.remove(selected);
    select(undefined);
    say('Deleted. Undo brings it back.');
  };
  $('#town-delete').addEventListener('click', remove);
  window.addEventListener('keydown', event => {
    if (location.hash !== '#town' || /^(INPUT|SELECT|TEXTAREA)$/.test(event.target.tagName)) return;
    const mod = event.ctrlKey || event.metaKey;
    if (mod && event.key.toLowerCase() === 'z') { event.preventDefault(); (event.shiftKey ? editor.redo() : editor.undo()); }
    else if (mod && event.key.toLowerCase() === 'y') { event.preventDefault(); editor.redo(); }
    else if (event.key === 'Delete' || event.key === 'Backspace') remove();
    else if (event.key === 'Escape') { armed = undefined; pathStart = undefined; drawing = undefined; buildPanelRefresh(); select(undefined); }
    else if (event.key.toLowerCase() === 'r' && selected?.list === 'objects') { editor.set(selected, { rot: ((editor.get(selected).rot ?? 0) + 45) % 360 }); select(selected); }
    else if (event.key.startsWith('Arrow') && selected) {
      event.preventDefault();
      const [x, z] = editor.at(selected) ?? [0, 0];
      const step = event.shiftKey ? 1 : GRID;
      editor.move(selected, x + (event.key === 'ArrowRight') * step - (event.key === 'ArrowLeft') * step, z + (event.key === 'ArrowDown') * step - (event.key === 'ArrowUp') * step);
      select(selected);
    }
  });
  function buildPanelRefresh() { $('#town-filter').dispatchEvent(new Event('input')); say(''); }

  $('#town-history-toggle').addEventListener('click', () => { const panel = $('#town-history'); panel.hidden = !panel.hidden; });
  $('#town-view-farm').addEventListener('click', () => view.focus(-5, -12));
  $('#town-view-town').addEventListener('click', () => view.focus(-25, 36));
  const undo = $('#town-undo');
  const redo = $('#town-redo');
  undo.addEventListener('click', () => editor.undo());
  redo.addEventListener('click', () => editor.redo());
  const sync = () => { undo.disabled = !editor.canUndo; redo.disabled = !editor.canRedo; };
  editor.onChange(sync);
  sync();

  $('#town-reset').addEventListener('click', () => {
    if (!editor.canUndo && JSON.stringify(editor.toTown()) === JSON.stringify(builtIn)) return say('Already the built-in town.');
    history.snapshot(editor.toTown(), 'Before built-in');
    showHistory();
    editor.begin();
    editor.load(builtIn);
    try { localStorage.removeItem(LIVE); } catch { /* storage blocked */ }
    say('Built-in town restored.');
  });
  $('#town-save').addEventListener('click', () => {
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot save: ${problems[0]}`);
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([`${JSON.stringify(editor.toTown(), null, 1)}\n`], { type: 'application/json' }));
    link.download = 'town.json';
    link.click();
    URL.revokeObjectURL(link.href);
    say('Exported town.json.');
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
      editor.begin();
      editor.load(next);
      select(undefined);
      showHistory();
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
  back.addEventListener('click', () => {
    const problems = validateTown(editor.toTown(), ids);
    if (problems.length) return say(`Cannot go back: ${problems[0]}`);
    try { localStorage.setItem(DRAFT, JSON.stringify(editor.toTown())); localStorage.setItem(LIVE, '1'); } catch { return say('Cannot go back: the browser would not save the town.'); }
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
    game.src = '../?town=draft';
    play.textContent = 'Stop';
    view.resize();
    say('Loading the game beside the editor. It reloads after each edit. Walk south of the fields to the town.');
  });
}

let timer;
let quiet;
let history;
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
      say('Saved. The game uses this town next time it loads.');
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
    small.textContent = `${buildings} buildings, ${objects} objects, ${trees} trees, ${paths} paths`;
    text.append(small);
    const restore = document.createElement('button');
    restore.type = 'button';
    restore.className = 'button';
    restore.textContent = 'Restore';
    restore.addEventListener('click', () => {
      const town = history.get(entry.id);
      if (!town) return;
      history.snapshot(editor.toTown(), 'Before restore');
      editor.begin();
      editor.load(town);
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
  let town = builtIn;
  try {
    const saved = JSON.parse(localStorage.getItem(DRAFT));
    if (saved && !validateTown(saved, ids).length) town = saved;
  } catch { /* no draft */ }
  editor = createTownEditor(town);
  history = createHistory(localStorage);
  history.snapshot(builtIn, 'Built-in town');
  history.snapshot(town, 'Opened');
  view = createView();
  buildPanel();
  wire();
  editor.onChange(() => {
    view.rebuild(editor.town);
    if (selected && !editor.exists(selected)) select(undefined); else if (selected) select(selected);
    saveDraft();
    townChanged();
  });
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
