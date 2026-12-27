// The farmer the player made, kept in this browser, and what the game is told of how they look.
// The store adds its clothes on top (store.js). The game reads it in src/character/look.rs.
import { compose, headOf, readFarmer } from './farmer-rules.js';

const page = document.documentElement;
// Developer mode has its own, as it has its own farm.
const key = new URLSearchParams(location.search).has('dev') ? 'orchard-farmer-dev' : 'orchard-farmer';

export const creator = await fetch('assets/farm/people/creator.json', { cache: 'no-cache' })
  .then(answer => answer.ok ? answer.json() : Promise.reject(new Error(`creator.json: ${answer.status}`)))
  .catch(error => { console.error('The farmer cannot be changed.', error); return null; });

function read() {
  try { return readFarmer(JSON.parse(localStorage.getItem(key)), creator); } catch { return { ...creator.default }; }
}

let farmer = creator && read();
let clothes = null;
let plain = false;

const tell = (name, value) => { page.dataset[name] = value ? JSON.stringify(value) : ''; };

export function showLook() {
  const made = creator && compose(farmer, creator);
  const worn = !plain && clothes?.(made);
  tell('look', worn || (made && { body: made.body, cast: made.cast, bones: made.bones, hide: [], wear: {} }));
  tell('head', creator && headOf(farmer, creator));
}

/** Takes what makes the whole look, clothes and all, out of the farmer the player made. */
export function dressWith(rule) { clothes = rule; showLook(); }

/** Without anything from the store, to see the farmer who is being made. */
export function undress(on) { plain = on; showLook(); }

export const current = () => farmer;
export const isMade = () => Boolean(creator && compose(farmer, creator));

/** Changes the farmer. Says whether the browser could keep it. */
export function change(next) {
  farmer = next;
  showLook();
  try { localStorage.setItem(key, JSON.stringify({ version: 1, ...next })); return true; } catch { return false; }
}

showLook();
