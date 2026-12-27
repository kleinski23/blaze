// The page where the player makes their farmer. The game draws the farmer behind it, where
// `data-stand` says (src/character/creator.rs), and this draws the choices beside them.
import { change, creator, current, undress } from './farmer.js';
import { anyone, isWhole } from './farmer-rules.js';

const ART = 'assets/farm/people/creator/';
const opening = document.querySelector('#opening');
const canvas = document.querySelector('#yard');

function el(tag, options = {}, ...children) {
  const { data, ...rest } = options;
  const made = Object.assign(document.createElement(tag), rest);
  Object.assign(made.dataset, data);
  made.append(...children.filter(child => child !== null));
  return made;
}

const cloth = creator && Object.entries(creator.clothColors);
/** Each tab: what it holds, and whether it is about the head. A colour goes with the choice above it. */
const TABS = creator && [
  { id: 'body', name: 'Body', close: false, groups: [
    { key: 'build', name: 'Build', words: creator.builds },
    { key: 'skin', name: 'Skin', colors: creator.skins.map(({ name, skin }) => [name, skin]) }] },
  { id: 'face', name: 'Face', close: true, groups: [
    { key: 'head', name: 'Shape' }, { key: 'eyes', name: 'Eyes' }, { key: 'eyeColor', under: 'Eye colour', colors: Object.entries(creator.eyeColors) },
    { key: 'brows', name: 'Brows' }, { key: 'nose', name: 'Nose' }, { key: 'mouth', name: 'Mouth' }, { key: 'cheeks', name: 'Cheeks' }, { key: 'glasses', name: 'Glasses' }] },
  { id: 'hair', name: 'Hair', close: true, groups: [
    { key: 'hair', name: 'Hair' }, { key: 'hairColor', under: 'Hair colour', colors: Object.entries(creator.hairColors) }, { key: 'beard', name: 'Beard' }] },
  { id: 'clothes', name: 'Clothes', close: false, groups: [
    { key: 'top', name: 'Top' }, { key: 'topColor', under: 'Top colour', colors: cloth },
    { key: 'secondColor', name: 'Trim', colors: cloth, when: farmer => creator.options.top.find(({ id }) => id === farmer.top).second },
    { key: 'bottom', name: 'Bottoms', when: farmer => !isWhole(farmer, creator) },
    { key: 'bottomColor', under: 'Bottoms colour', colors: cloth, when: farmer => !isWhole(farmer, creator) },
    { key: 'shoes', name: 'Shoes' }, { key: 'shoesColor', under: 'Shoe colour', colors: cloth }, { key: 'bag', name: 'Bag' }] },
];

const stage = el('div', { className: 'creator-stage', tabIndex: 0, role: 'slider', ariaLabel: 'Turn the farmer', ariaValueMin: '-180', ariaValueMax: '180' });
const panel = el('section', { className: 'creator', ariaLabel: 'Your farmer' });
const notice = el('p', { className: 'creator-notice', role: 'status' });
const undo = el('button', { type: 'button', className: 'creator-tool', disabled: true }, 'Undo');
const random = el('button', { type: 'button', className: 'creator-tool' }, 'Random');

let tab = TABS?.[0];
let turn = 18;
const past = [];

/** Tells the game where there is room for the farmer. */
function stand() {
  if (opening.dataset.kind !== 'character') return;
  const all = canvas.getBoundingClientRect(), room = stage.getBoundingClientRect();
  if (!all.width || !all.height || !room.width) return;
  const shares = [(room.left - all.left) / all.width, (room.top - all.top) / all.height, room.width / all.width, room.height / all.height];
  opening.dataset.stand = [...shares.map(share => share.toFixed(4)), turn.toFixed(1), Number(tab?.close ?? false)].join(' ');
  stage.ariaValueNow = String(Math.round(turn));
}

function rotate(by) {
  turn = ((turn + by + 180) % 360 + 360) % 360 - 180;
  stand();
}

function put(next, keep = true) {
  if (keep) past.push(current());
  undo.disabled = !past.length;
  notice.textContent = change(next) ? '' : 'This browser cannot save your farmer, so they will be gone when you close it.';
  paint();
}

/** One group of choices: pictures, words or colours. The browser's own radio buttons do the work. */
function group({ key, name, under, words, colors }) {
  const choices = colors?.map(([label, code]) => ({ id: code, name: label })) ?? words ?? creator.options[key];
  const kind = colors ? 'colors' : words ? 'words' : 'pictures';
  return el('fieldset', { data: { key, kind } },
    el('legend', { className: under ? 'unseen' : '' }, name ?? under),
    ...choices.map(({ id, name: label, parts }) => {
      const input = el('input', { type: 'radio', name: `creator-${key}`, value: id });
      input.addEventListener('change', () => put({ ...current(), [key]: id }));
      const picture = kind === 'pictures' && parts.length;
      const face = el('span', { className: 'face' }, picture
        ? el('img', { src: `${ART}${key}-${id}.webp`, alt: label, width: 88, height: 88, draggable: false })
        : kind === 'colors' ? el('span', { className: 'unseen' }, label) : label);
      if (kind === 'colors') face.style.setProperty('--color', id);
      return el('label', { title: picture || kind === 'colors' ? label : '' }, input, face);
    }));
}

function paint() {
  const farmer = current();
  for (const { key, when } of tab.groups) {
    const field = panel.querySelector(`fieldset[data-key="${key}"]`);
    field.hidden = Boolean(when && !when(farmer));
    for (const input of field.querySelectorAll('input')) input.checked = input.value === farmer[key];
  }
}

function open(id) {
  tab = TABS.find(one => one.id === id);
  for (const button of panel.querySelectorAll('[role=tab]')) {
    button.ariaSelected = String(button.dataset.tab === id);
    button.tabIndex = button.dataset.tab === id ? 0 : -1;
  }
  const page = panel.querySelector('[role=tabpanel]');
  page.setAttribute('aria-labelledby', `creator-${id}`);
  page.replaceChildren(...tab.groups.map(group));
  page.scrollTop = 0;
  paint();
  stand();
}

function build() {
  const tabs = el('div', { className: 'creator-tabs', role: 'tablist', ariaLabel: 'Your farmer' }, ...TABS.map(({ id, name }) => {
    const button = el('button', { type: 'button', role: 'tab', id: `creator-${id}`, data: { tab: id } }, name);
    button.addEventListener('click', () => open(id));
    return button;
  }));
  tabs.addEventListener('keydown', event => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const next = TABS[(TABS.indexOf(tab) + step + TABS.length) % TABS.length].id;
    open(next);
    tabs.querySelector(`[data-tab="${next}"]`).focus();
  });
  panel.append(tabs, el('div', { className: 'creator-choices', role: 'tabpanel' }), notice);
  undo.addEventListener('click', () => { put(past.pop(), false); });
  random.addEventListener('click', () => put(anyone(creator)));
  document.querySelector('#opening-go').before(undo, random);
  open(tab.id);
}

let dragged = null;
stage.addEventListener('pointerdown', event => {
  dragged = event.clientX;
  stage.setPointerCapture(event.pointerId);
});
stage.addEventListener('pointermove', event => {
  if (dragged === null) return;
  rotate((event.clientX - dragged) * .55);
  dragged = event.clientX;
});
for (const end of ['pointerup', 'pointercancel']) stage.addEventListener(end, () => { dragged = null; });
stage.addEventListener('keydown', event => {
  const step = { ArrowRight: 15, ArrowLeft: -15 }[event.key];
  if (!step) return;
  event.preventDefault();
  rotate(step);
});

document.querySelector('.opening-page').prepend(stage);
if (creator) {
  stage.after(panel);
  build();
}
new ResizeObserver(stand).observe(stage);

// The painting stays up until the farmer is there to be seen.
let here = false;
function follow() {
  const now = opening.dataset.kind === 'character';
  if (now !== here) {
    here = now;
    undress(now);
    past.length = 0;
    undo.disabled = true;
    delete opening.dataset.lit;
    stand();
  }
  if (now && 'ready' in opening.dataset) opening.dataset.lit = '';
}
new MutationObserver(follow).observe(opening, { attributes: true, attributeFilter: ['data-kind', 'data-ready'] });
follow();
