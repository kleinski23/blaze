import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';
import { GROUNDS, validateWorld } from './world-schema.js';
import { brush, cellAt, cellLine, center, createEditor, key, lawn, pieces, topOf, WIDTH } from './world-edit.js';

const page = document.querySelector('#world');
const stage = document.querySelector('#world-stage');
const status = document.querySelector('#world-status');
const nameInput = document.querySelector('#world-name');
const DRAFT = 'orchard-world-draft';
const TRAIL = '#b8996a';
const LINE_MODELS = { fence: 'picket-fence', hedge: 'sdf-hedge-1' };
const COLORS = { grass: '#7f9a52', dirt: '#a98b62', sand: '#d3bd8c', cobble: '#8d8b83', water: '#4d7d78' };
const TOOLS = { paint: 'Left-drag to paint ground.', raise: 'Left-drag to raise land.', lower: 'Left-drag to lower land.', place: 'Click to place a prop. R turns it.', line: 'Drag along the ground to draw a fence, path or hedge.', erase: 'Click a prop or line to remove it, or bare ground to clear it.' };

let assets = new Map();
let tool = 'paint';
let kind = 'fence';
let drawing;
let ground = 'grass';
let radius = 2;
let assetId;
let rot = 0;
let editor;
let view;

function say(text) { status.textContent = text; }

// ---- the 3D view -------------------------------------------------------------------------
function createView() {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  stage.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color('#101922');
  const camera = new THREE.OrthographicCamera(-8, 8, 5, -5, 0.1, 200);
  // The game's own angle: about 27 degrees below horizontal, looking north-west.
  camera.position.set(3.8 * 2.2, 5.4 * 2.2, 6.8 * 2.2);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.mouseButtons = { LEFT: null, MIDDLE: THREE.MOUSE.PAN, RIGHT: THREE.MOUSE.ROTATE };
  controls.touches = { ONE: null, TWO: THREE.TOUCH.DOLLY_ROTATE };
  controls.maxPolarAngle = Math.PI * 0.46;
  controls.minZoom = 0.4;
  controls.maxZoom = 8;
  controls.zoomToCursor = true;
  scene.add(new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.5));
  const sun = new THREE.DirectionalLight(0xffedd2, 2.2);
  sun.position.set(-6, 10, 5);
  scene.add(sun);

  const hexGeometry = new THREE.CylinderGeometry(WIDTH / Math.sqrt(3) * 0.985, WIDTH / Math.sqrt(3) * 0.985, 1, 6);
  const tiles = new THREE.Group();
  const props = new THREE.Group();
  const marks = new THREE.InstancedMesh(
    new THREE.CylinderGeometry(WIDTH / Math.sqrt(3) * 0.93, WIDTH / Math.sqrt(3) * 0.93, 0.02, 6),
    new THREE.MeshBasicMaterial({ color: '#ffffff', transparent: true, opacity: 0.45, depthTest: false }), 128);
  marks.renderOrder = 5;
  marks.count = 0;
  marks.frustumCulled = false;
  scene.add(tiles, props, marks);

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
    const half = 5.5;
    camera.left = -half * w / h; camera.right = half * w / h; camera.top = half; camera.bottom = -half;
    camera.updateProjectionMatrix();
    draw();
  }
  new ResizeObserver(resize).observe(stage);

  const matrix = new THREE.Matrix4();
  const paint = new THREE.Color();
  let blocks;
  let trail = new Set();
  function rebuildGround(cells, trodden = trail) {
    trail = trodden;
    if (blocks) { tiles.remove(blocks); blocks.dispose(); }
    blocks = new THREE.InstancedMesh(hexGeometry, new THREE.MeshStandardMaterial({ roughness: 1 }), Math.max(1, cells.size));
    let i = 0;
    for (const cell of cells.values()) {
      const [x, z] = center(cell.column, cell.row);
      const top = topOf(cell.ground, cell.height);
      matrix.makeScale(1, top + 0.5, 1).setPosition(x, (top - 0.5) / 2, z);
      blocks.setMatrixAt(i, matrix);
      // Terraces read as steps: each level a little lighter.
      blocks.setColorAt(i++, paint.set(trail.has(key(cell.column, cell.row)) && cell.ground !== 'water' ? TRAIL : COLORS[cell.ground]).offsetHSL(0, 0, cell.ground === 'water' ? 0 : cell.height * 0.02));
    }
    tiles.add(blocks);
    draw();
  }

  const loader = new GLTFLoader();
  const models = new Map();
  const marker = new THREE.Mesh(new THREE.ConeGeometry(0.22, 0.6, 6), new THREE.MeshStandardMaterial({ color: '#c9774a' }));
  marker.position.y = 0.3;
  function template(id) {
    const asset = assets.get(id);
    if (!asset) return Promise.resolve(marker);
    if (!models.has(asset.model)) {
      models.set(asset.model, loader.loadAsync(`../assets/farm/${asset.model}.glb`).then(({ scene: model }) => {
        const holder = new THREE.Group();
        holder.add(model);
        return holder;
      }).catch(() => marker));
    }
    return models.get(asset.model);
  }
  let propRevision = 0;
  async function rebuildProps(map) {
    const revision = ++propRevision;
    const built = await Promise.all([...map.values()].map(async prop => ({ prop, source: await template(prop.id) })));
    if (revision !== propRevision) return;
    props.clear();
    for (const { prop, source } of built) {
      const instance = source.clone();
      const cell = editor.cells.get(key(prop.column, prop.row));
      const [x, z] = center(prop.column, prop.row);
      instance.position.set(x, cell ? topOf(cell.ground, cell.height) : 0, z);
      instance.rotation.y = -prop.rot * Math.PI / 3;
      instance.scale.setScalar((assets.get(prop.id)?.scale ?? 1) * (prop.scale ?? 1));
      props.add(instance);
    }
    draw();
  }

  const lines = new THREE.Group();
  scene.add(lines);
  let lineRevision = 0;
  async function rebuildLines(map) {
    const revision = ++lineRevision;
    const wanted = [];
    for (const line of map.values()) {
      const model = LINE_MODELS[line.kind];
      if (model) pieces(line.kind, line.points).forEach(piece => wanted.push({ model, ...piece }));
    }
    const built = await Promise.all(wanted.map(async piece => ({ piece, source: await template(piece.model) })));
    if (revision !== lineRevision) return;
    lines.clear();
    for (const { piece, source } of built) {
      const instance = source.clone();
      const cell = editor.cells.get(key(...piece.cell));
      const [x, z] = center(...piece.cell);
      instance.position.set(x, cell ? topOf(cell.ground, cell.height) : 0, z);
      instance.rotation.y = -piece.side * Math.PI / 3;
      lines.add(instance);
    }
    draw();
  }

  function mark(list) {
    list = list.slice(0, 128);
    marks.count = list.length;
    list.forEach(([column, row], i) => {
      const [x, z] = center(column, row);
      const cell = editor.cells.get(key(column, row));
      matrix.makeTranslation(x, (cell ? topOf(cell.ground, cell.height) : 0) + 0.02, z);
      marks.setMatrixAt(i, matrix);
    });
    marks.instanceMatrix.needsUpdate = true;
    draw();
  }

  const ray = new THREE.Raycaster();
  const floor = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
  const point = new THREE.Vector3();
  function cellFromEvent(event) {
    const box = renderer.domElement.getBoundingClientRect();
    ray.setFromCamera({ x: 2 * (event.clientX - box.left) / box.width - 1, y: 1 - 2 * (event.clientY - box.top) / box.height }, camera);
    return ray.ray.intersectPlane(floor, point) ? cellAt(point.x, point.z) : undefined;
  }

  return { dom: renderer.domElement, rebuildGround, rebuildProps, rebuildLines, mark, cellFromEvent, resize, draw, camera, controls };
}

// ---- tools -------------------------------------------------------------------------------
function footprint(cell) {
  if (tool === 'line') return drawing ? cellLine(drawing, cell) : [cell];
  return tool === 'place' ? [cell] : tool === 'erase' && editor.props.has(key(...cell)) ? [cell] : brush(cell[0], cell[1], tool === 'erase' ? 1 : radius);
}

function apply(cell) {
  const list = brush(cell[0], cell[1], radius);
  if (tool === 'paint') editor.paint(list, ground);
  else if (tool === 'raise') editor.raise(list, 1);
  else if (tool === 'lower') editor.raise(list, -1);
}

function wire() {
  const dom = view.dom;
  let stroke = false;
  let last;
  dom.addEventListener('contextmenu', event => event.preventDefault());
  dom.addEventListener('pointerdown', event => {
    if (event.button !== 0) return;
    const cell = view.cellFromEvent(event);
    if (!cell) return;
    dom.setPointerCapture(event.pointerId);
    stage.focus({ preventScroll: true });
    if (tool === 'place') {
      if (!assetId) return say('Pick a prop first.');
      if (!editor.place(assetId, cell[0], cell[1], rot)) say('Props need dry ground.');
      return;
    }
    if (tool === 'erase') {
      editor.erase(footprint(cell));
      return;
    }
    if (tool === 'line') {
      drawing = cell;
      return;
    }
    stroke = true;
    last = key(...cell);
    editor.begin(tool);
    apply(cell);
  });
  dom.addEventListener('pointermove', event => {
    const cell = view.cellFromEvent(event);
    if (!cell) return view.mark([]);
    view.mark(footprint(cell));
    if (stroke && key(...cell) !== last) { last = key(...cell); apply(cell); }
  });
  const finish = event => {
    if (stroke) { stroke = false; editor.end(); }
    if (drawing) {
      const from = drawing;
      drawing = undefined;
      const to = event?.type === 'pointerup' ? view.cellFromEvent(event) : undefined;
      if (to) {
        const points = cellLine(from, to);
        if (points.length < 2) say('Drag across at least two cells.');
        else if (!editor.line(kind, points)) say('Lines need ground under every cell.');
      }
      view.mark([]);
    }
  };
  dom.addEventListener('pointerup', finish);
  dom.addEventListener('pointercancel', finish);
  dom.addEventListener('pointerleave', () => view.mark([]));
}

// ---- panel -------------------------------------------------------------------------------
function setTool(next) {
  tool = next;
  document.querySelectorAll('#world-tool button').forEach(button => button.setAttribute('aria-pressed', String(button.dataset.tool === next)));
  document.querySelector('#world-line').hidden = next !== 'line';
  say(TOOLS[next]);
}

function buildPanel() {
  document.querySelectorAll('#world-tool button').forEach(button => button.addEventListener('click', () => setTool(button.dataset.tool)));
  document.querySelectorAll('#world-line button').forEach(button => button.addEventListener('click', () => {
    kind = button.dataset.kind;
    document.querySelectorAll('#world-line button').forEach(other => other.setAttribute('aria-pressed', String(other === button)));
  }));
  const grounds = document.querySelector('#world-ground');
  for (const name of GROUNDS) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'button';
    button.setAttribute('aria-pressed', String(name === ground));
    button.innerHTML = `<span class="world-swatch"><i style="background:${COLORS[name]}"></i>${name[0].toUpperCase() + name.slice(1)}</span>`;
    button.addEventListener('click', () => {
      ground = name;
      grounds.querySelectorAll('button').forEach(other => other.setAttribute('aria-pressed', String(other === button)));
      setTool('paint');
    });
    grounds.append(button);
  }
  const size = document.querySelector('#world-brush');
  size.addEventListener('input', () => { radius = Number(size.value); document.querySelector('#world-brush-size').textContent = size.value; });

  const list = document.querySelector('#world-assets');
  const filter = document.querySelector('#world-asset-filter');
  function showAssets() {
    const text = filter.value.trim().toLowerCase();
    list.replaceChildren(...[...assets.values()].filter(a => !text || `${a.name} ${a.id}`.toLowerCase().includes(text)).map(asset => {
      const item = document.createElement('li');
      const button = document.createElement('button');
      button.type = 'button';
      button.setAttribute('aria-pressed', String(asset.id === assetId));
      button.innerHTML = `<span></span><small>${asset.w}×${asset.d}</small>`;
      button.firstChild.textContent = asset.name;
      button.addEventListener('click', () => {
        assetId = asset.id;
        setTool('place');
        showAssets();
      });
      item.append(button);
      return item;
    }));
  }
  filter.addEventListener('input', showAssets);
  showAssets();

  nameInput.addEventListener('input', () => { editor.name = nameInput.value; });
  const undo = document.querySelector('#world-undo');
  const redo = document.querySelector('#world-redo');
  undo.addEventListener('click', () => editor.undo());
  redo.addEventListener('click', () => editor.redo());
  document.querySelector('#world-new').addEventListener('click', () => {
    editor.load(lawn());
    nameInput.value = editor.name;
    say('New world.');
  });
  document.querySelector('#world-save').addEventListener('click', () => {
    const problems = editor.check(new Set(assets.keys()));
    if (problems.length) return say(`Not saved: ${problems[0]}`);
    const link = document.createElement('a');
    const file = (editor.name || 'world').trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'world';
    link.href = URL.createObjectURL(new Blob([JSON.stringify(editor.toWorld())], { type: 'application/json' }));
    link.download = `${file}.json`;
    link.click();
    URL.revokeObjectURL(link.href);
    say(`Saved ${link.download}.`);
  });
  const play = document.querySelector('#world-play');
  const game = document.querySelector('#world-game');
  play.addEventListener('click', () => {
    if (!game.hidden) {
      game.hidden = true;
      game.removeAttribute('src');
      stage.hidden = false;
      play.textContent = 'Play';
      view.resize();
      return say('Back to editing.');
    }
    const problems = editor.check(new Set(assets.keys()));
    if (problems.length) return say(`Cannot play: ${problems[0]}`);
    try { localStorage.setItem(DRAFT, JSON.stringify(editor.toWorld())); } catch { return say('Cannot play: the browser would not save the draft.'); }
    stage.hidden = true;
    game.hidden = false;
    game.src = '../?world=draft';
    play.textContent = 'Edit';
    say('Loading the game. WASD to walk. Edit returns here.');
  });
  document.querySelector('#world-agent').addEventListener('click', () => {
    const prompt = document.querySelector('#agent-prompt');
    if (document.querySelector('#agent-send').disabled) return say('Open the desktop workspace to chat with an agent.');
    if (prompt.value.trim()) return say('Finish your current message in Agents first.');
    const slug = (editor.name || 'world').trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'world';
    prompt.value = `Edit the world file web/workspace/worlds/${slug}.json with node scripts/world.mjs (read doc/world-agent.md first). Create it with the new command if it does not exist. Check the result with show and render. Request: `;
    if (document.querySelector('#agent-dock').hidden) document.querySelector('#agents-toggle').click();
    document.querySelector('#agent-new').click();
    prompt.focus();
    say(`Describe the change in Agents. When it finishes, Open web/workspace/worlds/${slug}.json here.`);
  });
  const open = document.querySelector('#world-open');
  open.addEventListener('change', async () => {
    const file = open.files[0];
    open.value = '';
    if (!file) return;
    try {
      const world = JSON.parse(await file.text());
      const problems = validateWorld(world, new Set(assets.keys()));
      if (problems.length) return say(`Not opened: ${problems[0]}${problems.length > 1 ? ` (+${problems.length - 1} more)` : ''}`);
      editor.load(world);
      nameInput.value = editor.name;
      say(`Opened ${world.name}.`);
    } catch (error) { say(`Not opened: ${error.message}`); }
  });

  document.addEventListener('keydown', event => {
    if (page.hidden || event.target.closest('input, textarea, select')) return;
    const mod = event.ctrlKey || event.metaKey;
    if (mod && event.key.toLowerCase() === 'z') { event.preventDefault(); event.shiftKey ? editor.redo() : editor.undo(); }
    else if (mod && event.key.toLowerCase() === 'y') { event.preventDefault(); editor.redo(); }
    else if (event.key.toLowerCase() === 'r' && !mod) { rot = (rot + 1) % 6; say(`Facing ${rot}.`); }
    else if (event.key === '[' || event.key === ']') {
      radius = Math.max(1, Math.min(5, radius + (event.key === ']' ? 1 : -1)));
      document.querySelector('#world-brush').value = radius;
      document.querySelector('#world-brush-size').textContent = radius;
    }
  });
  const sync = () => { undo.disabled = !editor.canUndo; redo.disabled = !editor.canRedo; };
  editor.onChange(sync);
  sync();
}

// ---- start -------------------------------------------------------------------------------
let timer;
function saveDraft() {
  clearTimeout(timer);
  timer = setTimeout(() => { try { localStorage.setItem(DRAFT, JSON.stringify(editor.toWorld())); } catch { /* storage full or blocked */ } }, 400);
}

async function start() {
  assets = new Map((await (await fetch('world-assets.json')).json()).map(asset => [asset.id, asset]));
  let world;
  try {
    const saved = JSON.parse(localStorage.getItem(DRAFT));
    if (saved && !validateWorld(saved, new Set(assets.keys())).length) world = saved;
  } catch { /* no draft */ }
  editor = createEditor(world ?? lawn());
  nameInput.value = editor.name;
  view = createView();
  buildPanel();
  wire();
  const refresh = () => {
    const trail = new Set();
    for (const line of editor.paths.values()) if (line.kind === 'path') line.points.forEach(([column, row]) => trail.add(key(column, row)));
    view.rebuildGround(editor.cells, trail);
    view.rebuildProps(editor.props);
    view.rebuildLines(editor.paths);
    saveDraft();
  };
  editor.onChange(refresh);
  refresh();
  setTool('paint');
  view.resize();
  window.worldEditor = { editor, view };
}

let started;
function enter() {
  if (location.hash !== '#world' || started) return;
  started = start().catch(error => { started = undefined; say(`Could not start: ${error.message}`); });
}
window.addEventListener('hashchange', enter);
enter();
