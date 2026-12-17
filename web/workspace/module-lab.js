import { biomes } from './biomes.js';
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
  status.textContent = 'Loading farm models…';
  try {
    viewer ??= import('./farm-preview.js').then(module => module.createFarm(stage, canvas, select))
      .catch(error => { viewer = undefined; stage.replaceChildren(); throw error; });
    const farm = await viewer;
    const draw = await farm.prepare(layout);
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

function generate() {
  layout = generateLayout(document.querySelector('#lab-layout').value, document.querySelector('#lab-seed').value, biome.value);
  listModules();
  picker.value = 'dock';
  render();
}

form.addEventListener('submit', event => { event.preventDefault(); generate(); });
picker.addEventListener('change', render);
view.addEventListener('change', render);
biome.addEventListener('change', generate);
new MutationObserver(render).observe(lab, { attributes: true, attributeFilter: ['hidden'] });
canvas.addEventListener('click', event => {
  const box = canvas.getBoundingClientRect();
  const x = Math.floor((event.clientX - box.left) / box.width * layout.width);
  const y = Math.floor((event.clientY - box.top) / box.height * layout.height);
  select(x, y);
});
document.querySelector('#lab-export').addEventListener('click', () => {
  const url = URL.createObjectURL(new Blob([JSON.stringify(layout, null, 2)], { type: 'application/json' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = 'orchard-layout.json';
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
});
generate();
