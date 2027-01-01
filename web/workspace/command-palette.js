import { matchCommands } from './command-search.js';

const dialog = document.querySelector('#command-palette');
const opener = document.querySelector('#commands-open');
const search = document.querySelector('#commands-search');
const results = document.querySelector('#commands-results');
const empty = document.querySelector('#commands-empty');

function focus(selector) {
  const target = document.querySelector(selector);
  if (target.tabIndex < 0) target.tabIndex = -1;
  target.focus();
  target.scrollIntoView({ block: 'nearest' });
}

function go(route, action) {
  const destination = '#' + route;
  const finish = () => action ? action() : focus(destination + ' h1');
  if (location.hash === destination) finish();
  else {
    window.addEventListener('hashchange', finish, { once: true });
    location.hash = destination;
  }
}

const commands = [
  ['Home', 'dashboard farm workspace', () => go('home')],
  ['Assets', 'concept art images character board canvas upgrades structures machines irrigation shop decor flowers pots posters neon', () => go('assets')],
  ['3D Library', 'model assets glb', () => go('library', () => focus('#asset-search'))],
  ['Tripo Studio', '3d generate export', () => go('tripo')],
  ['Tripo prompt composer', 'modular house interior outdoor cabin style sheet template', () => go('tripo', () => document.querySelector('#tripo-prompt-open')?.click())],
  ['Tripo export inbox', 'download glb imported models', () => go('library', () => focus('#inbox-title'))],
  ['Compare chicken coop', 'side by side candidate wireframe gameplay glb', () => go('library', () => {
    const compare = document.querySelector('#compare-open');
    if (compare.getAttribute('aria-expanded') !== 'true') compare.click();
    focus('#compare-file');
  })],
  ['World Editor', 'build paint terrain props hex world', () => go('world', () => focus('#world-name'))],
  ['Town Editor', 'town buildings shops decor boats move place', () => go('town', () => focus('#town-filter'))],
  ['Module Lab', 'layouts terrain map seed', () => go('lab', () => focus('#lab-layout'))],
  ['Game Design Document', 'bible story quest npc', () => go('bible')],
  ['Upgrades', 'history before after changes log sea beach', () => go('upgrades-log')],
  ['Agents', 'codex claude cli terminal', () => {
    const agents = document.querySelector('#agents-toggle');
    if (agents.getAttribute('aria-expanded') !== 'true') agents.click();
    focus('#agent-title');
  }],
  ['Play farm', 'game live preview', () => document.querySelector('.app-actions a').click()],
];
let matches = [];
let selected = 0;

function select(index, scroll = true) {
  if (!matches.length) {
    search.removeAttribute('aria-activedescendant');
    return;
  }
  results.children[selected]?.setAttribute('aria-selected', 'false');
  selected = (index + matches.length) % matches.length;
  const option = results.children[selected];
  option.setAttribute('aria-selected', 'true');
  search.setAttribute('aria-activedescendant', option.id);
  if (scroll) option.scrollIntoView({ block: 'nearest' });
}

function filter() {
  matches = matchCommands(commands, search.value);
  results.replaceChildren(...matches.map(([name], index) => {
    const option = document.createElement('li');
    option.id = 'command-option-' + index;
    option.setAttribute('role', 'option');
    option.setAttribute('aria-selected', 'false');
    option.textContent = name;
    option.addEventListener('pointermove', () => select(index, false));
    option.addEventListener('click', () => run(index));
    return option;
  }));
  results.scrollTop = 0;
  empty.hidden = matches.length > 0;
  selected = 0;
  select(0, false);
}

function show() {
  if (dialog.open) return;
  search.value = '';
  filter();
  dialog.showModal();
  search.focus();
}

function run(index) {
  if (!matches[index]) return;
  dialog.close();
  matches[index][2]();
}

opener.addEventListener('click', show);
document.querySelector('#commands-close').addEventListener('click', () => dialog.close());
search.addEventListener('input', filter);
search.addEventListener('keydown', event => {
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    select(selected + (event.key === 'ArrowDown' ? 1 : -1));
  } else if (event.key === 'Enter' && !event.isComposing) {
    event.preventDefault();
    run(selected);
  }
});
document.addEventListener('keydown', event => {
  if (event.repeat || !(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey ||
      event.key.toLowerCase() !== 'k' || event.target.closest('#agent-terminal')) return;
  event.preventDefault();
  show();
});
window.orchardDesktop?.onCommandsShortcut?.(show);
