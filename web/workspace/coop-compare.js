import { readGlbInventory } from './glb-file.js';

const panel = document.querySelector('#coop-compare');
const open = document.querySelector('#compare-open');
const status = document.querySelector('#compare-status');
const currentStage = document.querySelector('#compare-current');
const candidateStage = document.querySelector('#compare-candidate');
const currentSize = document.querySelector('#compare-current-size');
const candidateSize = document.querySelector('#compare-candidate-size');
const input = document.querySelector('#compare-file');
const fit = document.querySelector('#compare-fit');
const gameplay = document.querySelector('#compare-game');
const wire = document.querySelector('#compare-wire');
const coop = ['../assets/farm/coop-wood.glb', '../assets/farm/coop-trim.glb'];
let viewers;
let initializing;
let baseline;
let candidate;
let projection = 'perspective';
let view;
let candidateRequest = 0;

function dimensions(size) {
  return size.map(value => value.toFixed(2)).join(' × ') + ' m (W × H × D)';
}

function resetView() {
  const sizes = [baseline, candidate].filter(Boolean);
  const height = Math.max(1.4, ...sizes.map(size => size[1]));
  const radius = Math.max(1, ...sizes.map(size => Math.hypot(...size) / 2));
  const aspect = currentStage.clientWidth / Math.max(1, currentStage.clientHeight);
  const distance = projection === 'gameplay' ? 1 : radius * 3.8 / Math.min(1, aspect || 1) / 9.1;
  // Farm camera offset relative to its target, shared by both panes.
  view = {
    projection,
    position: [3.8 * distance, (projection === 'gameplay' ? .7 : height / 2) + 4.17 * distance, 7.08 * distance],
    target: [0, projection === 'gameplay' ? .7 : height / 2, 0],
    zoom: 1,
  };
  viewers?.forEach(viewer => viewer.setView(view));
}

async function initialize() {
  const { createViewer } = await import('./model-viewer.js');
  viewers = [currentStage, candidateStage].map((stage, index) => createViewer(stage, {
    compare: true,
    onView(next) {
      view = next;
      viewers[1 - index].setView(view);
    },
  }));
  resetView();
  const enabled = wire.getAttribute('aria-pressed') === 'true';
  viewers.forEach(viewer => viewer.applyWireframe(enabled));
  baseline = await viewers[0].load(coop, () => true, { rotate: Math.PI });
  currentSize.textContent = dimensions(baseline);
  resetView();
}

function setOpen(visible) {
  panel.hidden = !visible;
  open.setAttribute('aria-expanded', String(visible));
  if (visible) {
    initializing ??= initialize().catch(error => {
      console.error('Could not load the farm coop for comparison:', error);
      currentSize.textContent = 'The current coop could not be previewed. Reload the Library to retry.';
      input.disabled = true;
    });
  }
}

open.addEventListener('click', () => setOpen(panel.hidden));

for (const [button, mode] of [[fit, 'perspective'], [gameplay, 'gameplay']]) {
  button.addEventListener('click', () => {
    projection = mode;
    fit.setAttribute('aria-pressed', String(mode === 'perspective'));
    gameplay.setAttribute('aria-pressed', String(mode === 'gameplay'));
    resetView();
  });
}

wire.addEventListener('click', () => {
  const enabled = wire.getAttribute('aria-pressed') !== 'true';
  wire.setAttribute('aria-pressed', String(enabled));
  viewers?.forEach(viewer => viewer.applyWireframe(enabled));
});

export async function openCandidate(getFile) {
  setOpen(true);
  const request = ++candidateRequest;
  const isCurrent = () => candidateRequest === request;
  status.textContent = 'Loading candidate…';
  try {
    const file = await getFile();
    if (!file) {
      if (isCurrent()) status.textContent = 'This export is unavailable or exceeds the 64 MiB preview limit.';
      return;
    }
    await readGlbInventory(file);
    await initializing;
    if (!isCurrent()) return;
    candidate = await viewers[1].load(file, isCurrent) ?? candidate;
    if (!isCurrent()) return;
    candidateSize.textContent = file.name + ' · ' + dimensions(candidate);
    status.textContent = 'Orbit or zoom either view to move both cameras.';
    if (projection === 'perspective') resetView();
    else viewers[1].setView(view);
  } catch (error) {
    if (isCurrent()) status.textContent = error instanceof RangeError
      ? 'This file exceeds the 64 MiB preview limit.'
      : 'Could not preview this file. Choose a self-contained GLB 2.0 export.';
  }
}

input.addEventListener('change', () => {
  const [file] = input.files;
  if (file) openCandidate(() => file);
});
