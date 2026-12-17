import { readGlbInventory } from './glb-file.js';
import { playerParts } from './player-parts.js';
import { strains } from './layout.js';
import { setupBoard, upgrades } from './asset-board.js';

const assets = [
  ['Player', 'supplier-rig', 'Modular character'],
  ...strains.map(({ name, model, flavor }) => [`${name} · Flowering`, model, flavor]),
  ...[['Filipino', 'filipino', 'Philippines'], ['Hang Krarok', 'hang-krarok', 'Thailand']].flatMap(
    ([name, id, region]) => ['seedling', 'young', 'flowering'].map(stage =>
      [`${name} · ${stage}`, `crops/${id}-${stage}`, region])),
  ...strains.slice(0, 3).flatMap(({ name, model }) =>
    ['Seedling', 'Vegetative'].map(stage => [
      `${name} · ${stage}`,
      `plants/${model.slice('strains/'.length)}-${stage.toLowerCase()}`,
      'Growth stage',
    ])),
  ['Coop woodwork', 'coop-wood', 'Cedar siding, pine ramp and hatch · hens and roof are built in Bevy'],
  ['Farmer face', 'farmer-head', 'Dedicated head mesh on the Bevy head joint'],
  ['Farmer workwear', 'farmer-chest', 'Linen shirt and canvas vest · torso mesh'],
  ['Farmer hat', 'farmer-hat', 'Woven field hat'],
  ['Farmer sleeves', 'farmer-sleeve', 'Rolled work sleeves'],
  ['Farmer forearms', 'farmer-forearm', 'Glove cuffs and forearms'],
  ['Farmer waist', 'farmer-waist', 'Belt and trouser waist'],
  ['Farmer thighs', 'farmer-thigh', 'Indigo trousers'],
  ['Farmer shins', 'farmer-shin', 'Lower legs and boot uppers'],
  ['Farmhouse', 'farmhouse', 'Cedar and plaster house'],
  ['Lantern outrigger', 'lantern-outrigger', 'Sailboat · striped gaff sail, bamboo floats and pennant'],
  ['Cedar sailboat', 'sailboat', 'Original 3.4 m hull, gaff sail and rigging'],
  ['Luzon Terrace', 'luzon-terrace', 'West trail · nipa shelter and seed chest'],
  ['Lantern Cape', 'cape-beacon', 'South trail · lighthouse'],
  ['Apple tree', 'apple-tree', 'Orchard canopy and trunk'],
  ['Pear tree', 'pear-tree', 'Orchard canopy and trunk'],
  ...upgrades,
];
const briefs = {
  portrait: 'NPC dialogue portrait of an adult orchard keeper in a straw hat and faded indigo work shirt. Three matching busts, neutral, speaking and smiling, facing right. Keep the eyes and shoulders aligned across three equal square frames. Hand-painted gouache, warm afternoon light, transparent background, no text.',
  inventory: 'Inventory icon of a ripe gold pear with a single curled leaf. Warm gouache, dark umber contour, light from upper left. Center on a transparent square with 12% padding. Readable at 48 pixels, no frame or text.',
  drop: 'Ground drop sprite of a ripe gold pear with one curled leaf, seen from above at a three-quarter angle. Match the inventory icon in warm gouache with an umber outline. Transparent square, subtle contact shadow, readable at 32 pixels. No glow or text.',
  coop: 'A freestanding coastal farm chicken coop, compact enough for three hens. Raised cedar walls with clearly separated horizontal lap boards, a sage-green gabled roof, a hinged three-board hatch, a low pine ramp at the front and a side nest box. Coarse wood grain follows each plank. Warm weathered colors, readable shapes at isometric game scale. One isolated building with the entire ramp visible. No chicken, ground plane or text.',
  farmer: 'Adult coastal orchard farmer with practical proportions, a sun-weathered face, clear eyelids and cheek planes, short chestnut hair, woven field hat, rolled linen shirt, sage canvas vest, indigo trousers and work boots. Relaxed neutral A-pose, full body, even lighting and a plain background. Keep the hat and clothing seams clearly defined for separation and rigging.',
  boat: 'A compact 3.4-meter coastal gaff-rigged sailboat. A shallow green painted cedar hull, cream sheer stripe, fitted wood deck and benches, linen sail, aft tiller and boarding access. Show a coherent hull and visible deck. One isolated boat without water, foam, crew or background scenery.',
};

const links = [...document.querySelectorAll('.app-bar nav a')];
const sections = links.map(link => document.querySelector(link.hash));
const boardPreview = document.querySelector('#board-preview');
const boardKind = document.querySelector('#board-kind');
function previewBoard() {
  boardPreview.dataset.board = boardKind.value;
  boardPreview.querySelector('.board-title span').textContent = boardKind.selectedOptions[0].textContent;
  for (const guide of boardPreview.querySelectorAll('[data-guide]')) {
    guide.hidden = guide.dataset.guide !== boardKind.value;
  }
  for (const axis of ['width', 'height']) {
    boardPreview.style[axis] = document.querySelector('#board-' + axis).value + 'px';
  }
}
document.querySelector('.board-controls').addEventListener('input', previewBoard);
previewBoard();
let enterStudio = () => {};
let initialModel = false;
function showPage() {
  const active = links.findIndex(link => link.hash === location.hash);
  const index = Math.max(0, active);
  sections.forEach((section, position) => {
    section.hidden = position !== index;
    if (position === index) links[position].setAttribute('aria-current', 'page');
    else links[position].removeAttribute('aria-current');
  });
  window.scrollTo(0, 0);
  if (sections[index].id === 'tripo') enterStudio();
  if (sections[index].id === 'library' && !initialModel) {
    initialModel = true;
    const model = new URLSearchParams(location.search).get('model');
    selectModel(assets.find(([, id]) => id === model) ?? assets[0]);
  }
}
window.addEventListener('hashchange', showPage);

const list = document.querySelector('#asset-list');
const filter = document.querySelector('#asset-search');
const modelTitle = document.querySelector('#model-title');
const modelDownload = document.querySelector('#model-download');
const modelStatus = document.querySelector('#model-status');
let currentModel = 'coop-wood';
let viewer;
let selection = 0;
const player = document.querySelector('#player-options');
const choicesKey = 'orchard-workspace.player';
for (const [name, value] of Object.entries(JSON.parse(localStorage.getItem(choicesKey) ?? '{}'))) {
  const field = player.elements.namedItem(name);
  if (field && [...field.options].some(option => option.value === value)) field.value = value;
}
function chosenParts() {
  return playerParts(Object.fromEntries(new FormData(player)));
}
function applyPlayer() {
  viewer.setParts(chosenParts());
}
player.addEventListener('change', async () => {
  applyPlayer();
  const parts = chosenParts();
  localStorage.setItem(choicesKey, JSON.stringify(Object.fromEntries(new FormData(player))));
  // The browser game reads this key; the desktop game reads the file the shell writes.
  localStorage.setItem('bevyhorde.outfit', JSON.stringify(parts));
  try {
    await window.orchardDesktop?.saveOutfit(parts);
  } catch {
    modelStatus.textContent = 'The outfit was not saved for the game. Change it again to retry.';
  }
});

async function selectModel(asset, file) {
  const request = ++selection;
  const [name, filename] = asset;
  currentModel = filename;
  player.hidden = true;
  const isPlayer = filename === 'supplier-rig';
  modelDownload.textContent = isPlayer ? 'Download base GLB' : 'Download GLB';
  modelTitle.textContent = name;
  modelDownload.hidden = Boolean(file);
  const url = '../assets/farm/' + filename + '.glb';
  if (!file) {
    modelDownload.href = url;
    modelDownload.download = filename.split('/').pop() + '.glb';
  }
  showAssets();
  modelStatus.textContent = 'Loading model…';
  try {
    if (!viewer) {
      const { createViewer } = await import('./model-viewer.js');
      if (request !== selection) return;
      viewer = createViewer(document.querySelector('#model-stage'));
    }
    const source = file ?? url;
    await viewer.load(source, () => request === selection, { portrait: isPlayer });
    if (request === selection && isPlayer) {
      player.hidden = false;
      applyPlayer();
    }
    if (request === selection) modelStatus.textContent = '';
  } catch {
    if (request === selection) {
      viewer?.clear();
      modelStatus.textContent = 'This model could not be previewed. Open the GLB in Blender to inspect it.';
    }
  }
}

function showAssets() {
  const query = filter.value.trim().toLowerCase();
  const matches = assets.filter(asset => asset.join(' ').toLowerCase().includes(query));
  list.replaceChildren(...matches.map(([name, filename, description]) => {
    const row = document.createElement('li');
    const select = document.createElement('button');
    const detail = document.createElement('span');
    select.type = 'button';
    select.textContent = name;
    select.setAttribute('aria-pressed', String(filename === currentModel));
    select.addEventListener('click', () => {
      selectModel([name, filename]);
      [...list.querySelectorAll('button')].find(button => button.textContent === name)?.focus();
    });
    const source = /^(strains\/|supplier-rig$)/.test(filename) ? 'Tripo' : 'Procedural Blender';
    detail.textContent = `${description} · ${source} GLB`;
    row.append(select, detail);
    return row;
  }));
  document.querySelector('#asset-empty').hidden = matches.length > 0;
}
filter.addEventListener('input', showAssets);
showAssets();

const fileInput = document.querySelector('#candidate');
const fileResult = document.querySelector('#candidate-result');
document.querySelector('#review-export').addEventListener('click', () => {
  location.hash = 'library';
  showPage();
  fileInput.focus();
  fileInput.click();
});

for (const link of document.querySelectorAll('#home [data-tool]')) {
  if (!window.orchardDesktop?.openAssetTool) continue;
  const status = document.createElement('span');
  status.setAttribute('role', 'status');
  link.parentElement.append(status);
  link.addEventListener('click', async event => {
    event.preventDefault();
    if (link.hasAttribute('aria-busy')) return;
    link.setAttribute('aria-busy', 'true');
    status.textContent = 'Checking local server…';
    try {
      const result = await window.orchardDesktop.openAssetTool(link.dataset.tool);
      const messages = {
        opened: '',
        'missing-node': 'Install H3 Designer in custom_nodes and restart ComfyUI.',
        'missing-models': 'MiniMax H3 files are missing. Check the diffusion model, text encoder and VAE under Nodes and model files.',
        unknown: 'Open the MiniMax workflow in ComfyUI to check for missing files.',
        offline: link.dataset.tool === 'h3'
          ? 'Start ComfyUI on port 8188, then try again.'
          : 'Run TRELLIS Studio on port 7860, then try again.',
      };
      status.textContent = messages[result];
    } catch {
      status.textContent = 'Restart the desktop workspace to reconnect.';
    } finally {
      link.removeAttribute('aria-busy');
    }
  });
}
fileInput.addEventListener('change', async () => {
  const [file] = fileInput.files;
  fileResult.textContent = file ? 'Reading GLB…' : 'Choose a GLB export.';
  if (!file) return;
  try {
    const model = await readGlbInventory(file);
    if (fileInput.files[0] !== file) return;
    const count = key => Array.isArray(model[key]) ? model[key].length : 0;
    fileResult.textContent = [
      file.name + ' · ' + (file.size / 1048576).toFixed(2) + ' MiB',
      count('meshes') + ' meshes · ' + count('materials') + ' materials · ' + count('textures') + ' textures',
      count('skins') + ' skins · ' + count('animations') + ' animations',
    ].join('\n');
    selectModel([file.name, 'candidate'], file);
  } catch (error) {
    if (fileInput.files[0] === file) {
      fileResult.textContent = error instanceof RangeError
        ? 'This file exceeds the 64 MiB preview limit. Open it in Blender.'
        : 'Could not read this GLB inventory. Export a GLB 2.0 file and try again.';
    }
  }
});

const briefAsset = document.querySelector('#brief-asset');
const brief = document.querySelector('#brief');
const briefResult = document.querySelector('#brief-result');
function showBrief() {
  briefResult.textContent = '';
  try {
    brief.value = localStorage.getItem('orchard-workspace.brief.' + briefAsset.value) ?? briefs[briefAsset.value];
  } catch {
    brief.value = briefs[briefAsset.value];
  }
}
briefAsset.addEventListener('change', showBrief);
brief.addEventListener('input', () => {
  try {
    localStorage.setItem('orchard-workspace.brief.' + briefAsset.value, brief.value);
  } catch {
    briefResult.textContent = 'This browser could not save the brief. Copy your edits before leaving.';
  }
});
document.querySelector('#copy').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText(brief.value);
    briefResult.textContent = 'Brief copied.';
  } catch {
    brief.focus();
    brief.select();
    briefResult.textContent = 'Copy the selected brief with your keyboard.';
  }
});
showBrief();

if (window.orchardDesktop) {
  const link = document.querySelector('#studio-link');
  const status = document.querySelector('#studio-status');
  const reload = document.querySelector('#studio-reload');
  const back = document.querySelector('#studio-back');
  const zoomOut = document.querySelector('#studio-zoom-out');
  const zoomIn = document.querySelector('#studio-zoom-in');
  let studio;
  let zoom = 1;
  link.hidden = true;
  enterStudio = () => {
    if (!studio) {
      status.textContent = 'Opening Studio…';
      status.hidden = false;
      for (const button of [reload, back, zoomOut, zoomIn]) {
        button.hidden = false;
        button.disabled = true;
      }
      studio = document.createElement('webview');
      studio.setAttribute('partition', 'persist:orchard-tripo');
      studio.setAttribute('allowpopups', '');
      studio.setAttribute('aria-label', 'Tripo Studio browser');
      studio.addEventListener('dom-ready', () => {
        reload.disabled = false;
        zoomOut.disabled = zoomIn.disabled = false;
        back.disabled = !studio.canGoBack();
        status.hidden = true;
      });
      studio.addEventListener('did-navigate-in-page', () => { back.disabled = !studio.canGoBack(); });
      studio.addEventListener('did-finish-load', () => { status.hidden = true; });
      studio.addEventListener('did-fail-load', event => {
        if (!event.isMainFrame || event.errorCode === -3) return;
        status.textContent = 'Studio could not load. Check your connection and reload Studio.';
        status.hidden = false;
        reload.disabled = false;
      });
      studio.setAttribute('src', link.href);
      document.querySelector('#studio-page').append(studio);
    }
  };
  back.addEventListener('click', () => { if (studio.canGoBack()) studio.goBack(); });
  const scale = amount => {
    zoom = Math.max(.55, Math.min(1.3, zoom + amount));
    studio.setZoomFactor(zoom);
  };
  zoomOut.addEventListener('click', () => scale(-.1));
  zoomIn.addEventListener('click', () => scale(.1));
  reload.addEventListener('click', () => {
    status.textContent = 'Reloading Studio…';
    status.hidden = false;
    studio.reload();
  });
}
setupBoard(asset => {
  filter.value = '';
  initialModel = true;
  location.hash = 'library';
  selectModel(asset);
});
showPage();
