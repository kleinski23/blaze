// The store's rules: balances, what is owned and worn, and what comes out of the capsules.
// Nothing here touches the page, so desktop/store.test.cjs can check all of it.
//
// Every change takes a state and gives back a new one, or throws a Refusal with a line for
// the player. The caller saves the new state before showing anything, so closing the page in
// the middle of an animation never loses or repeats a capsule.

export const RARITIES = ['common', 'rare', 'epic', 'legendary'];

export class Refusal extends Error {}

export function newState() {
  return { version: 1, embers: 0, threads: 0, owned: [], worn: {}, dyes: {}, prints: {}, designs: {}, sinceRare: 0, sinceLegendary: 0, opened: 0 };
}

const isColor = code => typeof code === 'string' && /^#[0-9a-f]{6}$/.test(code);
const plain = value => value && typeof value === 'object' && !Array.isArray(value);
const count = value => Number.isSafeInteger(value) && value >= 0;

/** A saved state, checked against the catalogue, or null if it is not one. */
export function readState(saved, catalog) {
  if (!saved || typeof saved !== 'object' || saved.version !== 1) return null;
  if (!['embers', 'threads', 'sinceRare', 'sinceLegendary', 'opened'].every(key => count(saved[key]))) return null;
  if (!Array.isArray(saved.owned) || !saved.worn || typeof saved.worn !== 'object') return null;
  if (!saved.owned.every(id => typeof id === 'string')) return null;
  // Saves from before clothes could be dyed have no dyes.
  const dyes = saved.dyes ?? {};
  if (typeof dyes !== 'object' || Array.isArray(dyes)) return null;
  if (!Object.values(dyes).every(paints => paints && typeof paints === 'object' && Object.values(paints).every(isColor))) return null;
  // Nor do saves from before prints and upgrades have those.
  const { prints = {}, designs = {} } = saved;
  if (!plain(prints) || !Object.values(prints).every(areas => plain(areas)
    && Object.values(areas).every(put => plain(put) && typeof put.print === 'string' && isColor(put.color)))) return null;
  if (!plain(designs) || !Object.values(designs).every(got => plain(got) && count(got.owned) && count(got.on) && got.on <= got.owned)) return null;
  const items = byId(catalog);
  // An item taken out of the catalogue stays owned, in case it comes back.
  const owned = [...new Set(saved.owned)];
  // An item may have moved to another slot since it was put on.
  const worn = Object.fromEntries(Object.values(saved.worn)
    .filter(id => owned.includes(id) && items.has(id)).map(id => [items.get(id).slot, id]));
  return { ...newState(), ...saved, owned, worn, dyes, prints, designs };
}

export function byId(catalog) {
  return new Map(catalog.items.map(item => [item.id, item]));
}

function find(catalog, id) {
  const item = byId(catalog).get(id);
  if (!item) throw new Refusal('That item is not in the store.');
  return item;
}

function pay(state, purse, price, name) {
  if (state[purse] < price) throw new Refusal(`You need ${price - state[purse]} more ${name}.`);
  return { ...state, [purse]: state[purse] - price };
}

/** An even number from 0 up to but not including 1. */
export function fairRandom() {
  return crypto.getRandomValues(new Uint32Array(1))[0] / 2 ** 32;
}

function pickRarity(rarities, catalog, random) {
  const total = rarities.reduce((sum, key) => sum + catalog.rarities[key].odds, 0);
  let at = random() * total;
  for (const key of rarities) {
    at -= catalog.rarities[key].odds;
    if (at < 0) return key;
  }
  return rarities.at(-1);
}

function openOne(state, catalog, random) {
  let rarity;
  if (state.sinceLegendary + 1 >= catalog.pity.legendary) rarity = 'legendary';
  // The promised capsule keeps the usual odds between the rarities it can still be.
  else if (state.sinceRare + 1 >= catalog.pity.rare) rarity = pickRarity(RARITIES.slice(1), catalog, random);
  else rarity = pickRarity(RARITIES, catalog, random);
  const choices = catalog.items.filter(item => item.rarity === rarity);
  const item = choices[Math.floor(random() * choices.length)];
  const again = state.owned.includes(item.id);
  const refund = again ? catalog.rarities[rarity].refund : 0;
  return {
    drop: { id: item.id, rarity, again, refund },
    state: {
      ...state,
      owned: again ? state.owned : [...state.owned, item.id],
      threads: state.threads + refund,
      sinceRare: rarity === 'common' ? state.sinceRare + 1 : 0,
      sinceLegendary: rarity === 'legendary' ? 0 : state.sinceLegendary + 1,
      opened: state.opened + 1,
    },
  };
}

export function pullPrice(catalog, times) {
  return times === 10 ? catalog.pull.ten : catalog.pull.price * times;
}

/** Opens one capsule or ten. */
export function pull(state, catalog, times, random = fairRandom) {
  if (times !== 1 && times !== 10) throw new Refusal('Open one capsule or ten.');
  let next = pay(state, 'embers', pullPrice(catalog, times), catalog.coin.many);
  const drops = [];
  for (let i = 0; i < times; i++) {
    const opened = openOne(next, catalog, random);
    next = opened.state;
    drops.push(opened.drop);
  }
  return { state: next, drops };
}

/** Buys one item outright, with `embers` or with `threads` from repeats. */
export function buy(state, catalog, id, purse = 'embers') {
  const item = find(catalog, id);
  if (state.owned.includes(id)) throw new Refusal('You already own this.');
  const { price, threads } = catalog.rarities[item.rarity];
  const paid = purse === 'threads'
    ? pay(state, 'threads', threads, catalog.thread.many)
    : pay(state, 'embers', price, catalog.coin.many);
  return { ...paid, owned: [...paid.owned, id] };
}

/** Puts an owned item on, or takes it off if it is already worn. */
export function wear(state, catalog, id) {
  const item = find(catalog, id);
  if (!state.owned.includes(id)) throw new Refusal('You do not own this yet.');
  const worn = { ...state.worn };
  if (worn[item.slot] === id) delete worn[item.slot];
  else worn[item.slot] = id;
  return { ...state, worn };
}

/** An item's colours, with whatever the player dyed. */
export function colorsOf(state, item) {
  const dyed = Object.entries(state.dyes[item.id] ?? {}).filter(([paint]) => item.areas[paint]);
  return { ...item.colors, ...Object.fromEntries(dyed) };
}

/** Dyes an owned item: a colour for each area named. Areas left out go back to how they came. */
export function dye(state, catalog, id, paints) {
  const item = find(catalog, id);
  if (!state.owned.includes(id)) throw new Refusal('You do not own this yet.');
  const pots = Object.values(catalog.dyes);
  const any = catalog.rarities[item.rarity].anyColor;
  const kept = {};
  for (const [paint, code] of Object.entries(paints)) {
    if (!item.areas[paint]) throw new Refusal('That part cannot be dyed.');
    if (code === item.colors[paint]) continue;
    if (!(any ? isColor(code) : pots.includes(code))) throw new Refusal('That dye is not in the store.');
    kept[paint] = code;
  }
  const { [id]: _, ...dyes } = state.dyes;
  return { ...state, dyes: Object.keys(kept).length ? { ...dyes, [id]: kept } : dyes };
}

/** The prints on an item, by area: each a print and its colour. */
export function printsOf(state, item, catalog) {
  return Object.fromEntries(Object.entries(state.prints[item.id] ?? {})
    .filter(([area, put]) => item.prints?.includes(area) && catalog.prints[put.print]));
}

/** Puts prints on an owned item, one for each area named. Areas left out go back to plain. */
export function print(state, catalog, id, prints) {
  const item = find(catalog, id);
  if (!state.owned.includes(id)) throw new Refusal('You do not own this yet.');
  const pots = Object.values(catalog.dyes);
  const any = catalog.rarities[item.rarity].anyColor;
  const kept = {};
  for (const [area, put] of Object.entries(prints)) {
    if (!put) continue;
    if (!item.prints?.includes(area)) throw new Refusal('That part takes no print.');
    if (!Object.hasOwn(catalog.prints, put.print)) throw new Refusal('That print is not in the store.');
    if (!(any ? isColor(put.color) : pots.includes(put.color))) throw new Refusal('That dye is not in the store.');
    kept[area] = { print: put.print, color: put.color };
  }
  const { [id]: _, ...rest } = state.prints;
  return { ...state, prints: Object.keys(kept).length ? { ...rest, [id]: kept } : rest };
}

/** How far an item is upgraded: the last design owned, and the one in use. 0 is the first. */
export function designOf(state, item) {
  const { owned = 0, on = 0 } = state.designs[item.id] ?? {};
  const last = item.upgrades?.length ?? 0;
  return { owned: Math.min(owned, last), on: Math.min(on, last) };
}

/** Buys the next design of an owned item with threads, and puts it to use. */
export function upgrade(state, catalog, id) {
  const item = find(catalog, id);
  if (!state.owned.includes(id)) throw new Refusal('You do not own this yet.');
  const next = designOf(state, item).owned + 1;
  if (next > (item.upgrades?.length ?? 0)) throw new Refusal('There is no further design.');
  const paid = pay(state, 'threads', catalog.designs[next].threads, catalog.thread.many);
  return { ...paid, designs: { ...paid.designs, [id]: { owned: next, on: next } } };
}

/** Goes back to an earlier design, or forward again to one already bought. */
export function design(state, catalog, id, on) {
  const { owned } = designOf(state, find(catalog, id));
  if (!count(on) || on > owned) throw new Refusal('You do not own that design yet.');
  return { ...state, designs: { ...state.designs, [id]: { owned, on } } };
}

/** Adds a pack's coins. Only for test money until a server takes payments: see doc/store.md. */
export function topUp(state, catalog, packId) {
  const pack = catalog.packs.find(pack => pack.id === packId);
  if (!pack) throw new Refusal('That pack is not for sale.');
  return { ...state, embers: state.embers + pack.coins };
}

/**
 * What the game has to do to the farmer: parts to hide, and parts to add with their paints.
 * `made` is the farmer the player made (`compose` in farmer-rules.js), or null for the first one.
 */
export function look(state, catalog, made = null) {
  const items = byId(catalog);
  const hide = new Set();
  const wears = {};
  const prints = {};
  const glow = {};
  const put = (part, colors) => { wears[part] = colors; };
  const cast = { ...made?.cast };
  for (const [slot, id] of Object.entries(state.worn)) {
    const item = items.get(id);
    for (const part of catalog.slots[slot].replaces) {
      if (!made) hide.add(part);
      const kind = part.split('.')[0];
      for (const own of Object.keys(cast)) if (own.startsWith(`${kind}.`)) delete cast[own];
    }
    if (slot === 'face') for (const own of made?.glasses ?? []) delete cast[own];
    const more = item.upgrades?.[designOf(state, item).on - 1];
    const printed = printsOf(state, item, catalog);
    for (const part of [...item.parts, ...more?.parts ?? []]) {
      put(part, colorsOf(state, item));
      if (Object.keys(printed).length) prints[part] = printed;
      if (more?.glow) glow[part] = more.glow;
    }
    if (item.covers && made) {
      for (const own of Object.keys(cast)) if (own.startsWith('hair.')) delete cast[own];
      cast[made.underHat] = {};
    } else if (item.covers) {
      hide.add(catalog.underHat.hides);
      put(catalog.underHat.wears, catalog.underHat.colors);
    }
  }
  const all = { hide: [...hide].sort(), wear: wears };
  if (made) Object.assign(all, { body: made.body, cast, bones: made.bones });
  if (Object.keys(prints).length) all.prints = prints;
  if (Object.keys(glow).length) all.glow = glow;
  return all;
}

/** The chance of one item from one ordinary capsule, in percent. */
export function chance(catalog, item) {
  return catalog.rarities[item.rarity].odds / catalog.items.filter(other => other.rarity === item.rarity).length;
}
