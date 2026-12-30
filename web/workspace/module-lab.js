import { biomes } from './biomes.js';
import { terrainLevels } from './terrain.js';
import { generateLayout, hasDockRoute, modules } from './layout.js';

const form = document.querySelector('#lab-form');
const canvas = document.querySelector('#lab-map');
const context = canvas.getContext('2d');
const picker = document.querySelector('#lab-module');
const description = document.querySelector('#lab-description');
const status = document.querySelector('#lab-status');
let layout;
const stage = document.querySelector('#lab-stage');
const view = document.querySelector('#lab-view');
const biome = document.querySelector('#lab-biome');
const lab = document.querySelector('#lab');
let viewer, revision = 0;

function select(x, y) {
  if (!layout.tiles[y]?.[x]) return;
  picker.value = layout.tiles[y][x];
  render();
  const model = layout.models[y][x];
  if (model) description.textContent = model.split('/').pop().replaceAll('-', ' ').replace(/\b\w/g, c => c.toUpperCase());
}

async function preview() {
  const current = ++revision;
  if (lab.hidden || view.value === 'Map') {
    stage.hidden = true;
    canvas.hidden = false;
    return;
  }
  const route = status.textContent;
  if (stage.hidden) status.textContent = 'Loading farm modelsâ€¦';
  try {
    viewer ??= import('./farm-preview.js').then(module => module.createFarm(stage, bindBrush))
      .catch(error => { viewer = undefined; stage.replaceChildren(); throw error; });
    const farm = await viewer;
    const draw = await farm.prepare(layout, picker.value);
    if (current !== revision) return;
    stage.hidden = false;
    canvas.hidden = true;
    draw();
    status.textContent = route;
  } catch {
    if (current !== revision) return;
    stage.hidden = true;
    canvas.hidden = false;
    view.value = 'Map';
    status.textContent = '3D preview unavailable. Check the farm models and WebGL, then select 3D to retry.';
  }
}

for (const [id, { name }] of Object.entries(biomes)) biome.add(new Option(name, id));

// The kit lists only what the map in front of you is made of.
function listModules() {
  const used = new Set(layout.tiles.flat());
  picker.replaceChildren(...Object.entries(modules)
    .filter(([id]) => used.has(id)).map(([id, [name]]) => new Option(name, id)));
}

function render() {
  const { width, height, tiles, landmarks } = layout;
  const cellWidth = canvas.width / width;
  const cellHeight = canvas.height / height;
  for (const [y, row] of tiles.entries()) {
    for (const [x, tile] of row.entries()) {
      const [, color] = modules[tile];
      context.fillStyle = color;
      context.fillRect(x * cellWidth, y * cellHeight, cellWidth, cellHeight);
      if (layout.levels[y][x]) {
        context.fillStyle = 'rgba(255,245,192,' + layout.levels[y][x] * .12 + ')';
        context.fillRect(x * cellWidth, y * cellHeight, cellWidth, cellHeight);
        context.fillStyle = '#16221d';
        context.font = 'bold 18px sans-serif';
        context.fillText(layout.levels[y][x], x * cellWidth + 14, y * cellHeight + 26);
      }
      context.strokeStyle = picker.value === tile ? '#f5e7bd' : '#16221d40';
      context.lineWidth = picker.value === tile ? 2 : 1;
      context.strokeRect(x * cellWidth + 1, y * cellHeight + 1, cellWidth - 2, cellHeight - 2);
    }
  }
  if (Object.values(landmarks).every(point => hasDockRoute(layout, point))) {
    status.textContent = 'Farmhouse, garden and coop all connect to the dock.';
  } else {
    status.textContent = 'At least one farm module has no route to the dock.';
  }
  const [, , detail] = modules[picker.value];
  description.textContent = detail;
  preview();
}

const tool = document.querySelector('#lab-tool');
const undo = document.querySelector('#lab-undo');
const redo = document.querySelector('#lab-redo');
const maps = document.querySelector('#lab-maps');
const error = document.querySelector('#lab-error');
const fields = Object.fromEntries(['layout', 'seed', 'width', 'height'].map(key =>
  [key, document.querySelector('#lab-' + key)]));
const key = 'orchard-lab-maps-v1';
let library = { active: 0, entries: [] };
let writable = true;
const past = [], future = [];

function generate() {
  const map = generateLayout(fields.layout.value, fields.seed.value, biome.value,
    fields.width.valueAsNumber, fields.height.valueAsNumber);
  return { ...map, levels: terrainLevels(map) };
}

function save() {
  const { preset, seed, biome, width, height, levels } = layout;
  library.entries[library.active].data = { preset, seed, biome, width, height, levels };
  if (!writable) return;
  try {
    localStorage.setItem(key, JSON.stringify(library));
    error.hidden = true;
  } catch {
    error.hidden = false;
    error.textContent = 'Maps could not be saved. Download your layout before leaving.';
  }
}

function show(map) {
  layout = map;
  fields.layout.value = map.preset;
  fields.seed.value = map.seed;
  fields.width.value = map.width;
  fields.height.value = map.height;
  biome.value = map.biome;
  canvas.width = map.width * 40;
  canvas.height = map.height * 40;
  listModules();
  picker.value = 'dock';
  undo.disabled = !past.length;
  redo.disabled = !future.length;
  render();
  save();
}

function validateEntry({ name, data }) {
  const { preset, seed, biome, width, height, levels } = data;
  if (typeof name !== 'string' || !name.trim() || name.length > 48 ||
      !Array.from(fields.layout.options).some(option => option.value === preset)) {
    throw new Error('Invalid saved map');
  }
  if (!Number.isInteger(width) || width < 18 || width > 36 ||
      !Number.isInteger(height) || height < 11 || height > 24 ||
      typeof seed !== 'string' || seed.length > 80 || !Object.hasOwn(biomes, biome) ||
      !Array.isArray(levels) || levels.length !== height || !levels.every(row =>
        Array.isArray(row) && row.length === width && row.every(n => Number.isInteger(n) && n >= 0 && n <= 4))) {
    throw new Error('Invalid saved terrain');
  }
}

function openMap(index) {
  const { preset, seed, biome, width, height, levels } = library.entries[index].data;
  const map = generateLayout(preset, seed, biome, width, height);
  library.active = index;
  maps.replaceChildren(...library.entries.map(({ name }, i) => new Option(name, i)));
  maps.selectedIndex = index;
  past.length = future.length = 0;
  show({ ...map, levels });
}

function commit(map) {
  past.push(layout);
  if (past.length > 50) past.shift();
  future.length = 0;
  show(map);
}

undo.onclick = () => { future.push(layout); show(past.pop()); };
redo.onclick = () => { past.push(layout); show(future.pop()); };
maps.onchange = () => openMap(maps.selectedIndex);

const dialog = document.querySelector('#lab-dialog');
const nameInput = document.querySelector('#lab-name');
const accept = document.querySelector('#lab-accept');
document.querySelector('#lab-cancel').onclick = () => dialog.close();
nameInput.oninput = () => nameInput.setCustomValidity('');
for (const action of ['new', 'rename', 'copy']) {
  document.querySelector('#lab-' + action).onclick = () => {
    const entry = library.entries[library.active];
    nameInput.value = action === 'new' ? '' : action === 'copy' ? entry.name.slice(0, 43) + ' copy' : entry.name;
    nameInput.setCustomValidity('');
    accept.textContent = { new: 'Create', rename: 'Rename', copy: 'Duplicate' }[action];
    document.querySelector('#lab-name-form').onsubmit = event => {
      event.preventDefault();
      const name = nameInput.value.trim();
      if (!name || library.entries.some((item, i) => item.name.toLowerCase() === name.toLowerCase()
        && (action !== 'rename' || i !== library.active))) {
        nameInput.setCustomValidity('Choose a unique map name.');
        return nameInput.reportValidity();
      }
      if (action === 'rename') {
        entry.name = maps.selectedOptions[0].textContent = name;
        save();
      } else {
        let data = entry.data;
        if (action === 'new') {
          fields.seed.value = name;
          data = generate();
        }
        library.entries.push({ name, data });
        openMap(library.entries.length - 1);
      }
      dialog.close();
    };
    if (action === 'new' && !form.reportValidity()) return;
    dialog.showModal();
    nameInput.select();
  };
}
document.querySelector('#lab-delete').onclick = () => {
  const { entries, active } = library;
  if (!confirm('Delete "' + entries[active].name + '"?')) return;
  entries.splice(active, 1);
  if (!entries.length) {
    form.reset();
    entries.push({ name: 'Orchard lane', data: generate() });
  }
  openMap(Math.min(active, entries.length - 1));
};

function bindBrush(surface, pick, orbit = () => {}) {
  const mode = () => {
    lab.toggleAttribute('data-edit', tool.value !== 'Inspect');
    orbit(tool.value === 'Inspect');
  };
  tool.addEventListener('change', mode);
  mode();
  let stroke;
  function paint(event) {
    const point = pick(event);
    if (!point) return;
    const [x, y] = point;
    if (!layout.tiles[y]?.[x] || stroke.seen.has(y * layout.width + x)) return;
    stroke.seen.add(y * layout.width + x);
    const levels = terrainLevels(layout, { x, y, tool: tool.value });
    if (levels === layout.levels) return;
    layout = { ...layout, levels };
    render();
  }
  surface.addEventListener('pointerdown', event => {
    if (!event.isPrimary || event.button !== 0) return;
    stroke = { before: layout, seen: new Set(), x: event.clientX, y: event.clientY };
    if (tool.value === 'Inspect') return;
    surface.setPointerCapture(event.pointerId);
    paint(event);
  });
  surface.addEventListener('pointermove', event => {
    if (stroke && event.isPrimary && event.buttons === 1 && tool.value !== 'Inspect') paint(event);
  });
  function finish(event) {
    if (!stroke || !event.isPrimary) return;
    const { before, x, y } = stroke;
    stroke = null;
    if (before !== layout) {
      const result = layout;
      layout = before;
      commit(result);
    } else if (tool.value === 'Inspect' && Math.hypot(event.clientX - x, event.clientY - y) < 5) {
      const point = pick(event);
      if (point) select(...point);
    }
  }
  surface.addEventListener('pointerup', finish);
  surface.addEventListener('pointercancel', finish);
}

form.addEventListener('submit', event => { event.preventDefault(); commit(generate()); });
picker.addEventListener('change', render);
view.addEventListener('change', render);
biome.addEventListener('change', () => form.requestSubmit());
new MutationObserver(render).observe(lab, { attributes: true, attributeFilter: ['hidden'] });
bindBrush(canvas, event => {
  const box = canvas.getBoundingClientRect();
  const x = Math.floor((event.clientX - box.left) / box.width * layout.width);
  const y = Math.floor((event.clientY - box.top) / box.height * layout.height);
  return [x, y];
});
document.querySelector('#lab-export').addEventListener('click', () => {
  const url = URL.createObjectURL(new Blob([JSON.stringify(layout, null, 2)], { type: 'application/json' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = library.entries[library.active].name + '.json';
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
});
try {
  const saved = JSON.parse(localStorage.getItem(key));
  if (saved) {
    saved.entries.forEach(validateEntry);
    if (!Number.isInteger(saved.active) || !saved.entries[saved.active]) throw new Error('Missing active map');
    library = saved;
  } else library.entries.push({ name: 'Orchard lane', data: generate() });
  openMap(library.active);
} catch {
  writable = false;
  error.hidden = false;
  error.textContent = 'Saved maps unavailable. Download edits before leaving.';
  form.reset();
  library = { active: 0, entries: [{ name: 'Orchard lane', data: generate() }] };
  openMap(0);
}
