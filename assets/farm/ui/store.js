// The store panel: capsules, shop, wardrobe and top-ups. The rules are in store-rules.js and
// everything for sale is in assets/farm/store/catalog.json.
import { capsuleMachine } from './capsule-machine.js?v=2';
import { restFarm, wakeFarm } from './farm-rest.js';
import { dressWith, showLook } from './farmer.js';
import { dyedPictures } from './store-dyes.js?v=2';
import { RARITIES, Refusal, buy, byId, chance, colorsOf, design, designOf, dye, look, newState, print, printsOf, pull, pullPrice, readState, topUp, upgrade, wear } from './store-rules.js?v=5';

const ART = 'assets/farm/store/';
const TABS = [['shop', 'Shop'], ['wardrobe', 'Wardrobe'], ['capsules', 'Capsules'], ['topup', 'Top up']];

function el(tag, options = {}, ...children) {
  const { data, ...rest } = options;
  const made = Object.assign(document.createElement(tag), rest);
  Object.assign(made.dataset, data);
  made.append(...children.filter(child => child !== null));
  return made;
}

/** How light a colour looks, from 0 to 1. */
const brightness = code => [.299, .587, .114].reduce((sum, part, i) => sum + part * Number.parseInt(code.slice(1 + i * 2, 3 + i * 2), 16) / 255, 0);

const SOUNDS = { coin: 'pickup_coin', crank: 'fish_reel', drop: 'ui_click', lift: 'fish_cast', prize: 'success' };

/** Coins that cost nothing, for trying the store: on this computer or in developer mode only. */
export function testMoney(hostname, dev) {
  return dev || ['localhost', '127.0.0.1', '[::1]'].includes(hostname);
}

export async function setupStore(controls, canvas) {
  const dev = controls.hasAttribute('data-dev');
  const storageKey = dev ? 'orchard-store-dev' : 'orchard-store';
  const testing = testMoney(location.hostname, dev);
  const opener = controls.querySelector('#open-store');
  let catalog;
  try {
    const answer = await fetch(`${ART}catalog.json`, { cache: 'no-cache' });
    if (!answer.ok) throw new Error(`catalog.json: ${answer.status}`);
    catalog = await answer.json();
  } catch (error) {
    console.error('The store could not load.', error);
    return;
  }
  const items = byId(catalog);
  const { coin, thread, rarities, pity, slots, sets, dyes, designs } = catalog;
  let atlas = null;
  try {
    const answer = await fetch(`${ART}items-atlas.json`, { cache: 'no-cache' });
    const art = answer.ok ? await answer.json() : null;
    const cells = Object.values(art?.items ?? {});
    if (art?.image === 'items-atlas-v1.webp' && art.columns === 8 && art.rows === 8
      && cells.length && new Set(cells).size === cells.length
      && cells.every(cell => Number.isInteger(cell) && cell >= 0 && cell < 64)) {
      const texture = new Image();
      texture.src = `${ART}${art.image}`;
      await texture.decode();
      if (texture.naturalWidth !== art.width || texture.naturalHeight !== art.height
        || art.width !== art.height) throw new Error('Marketplace atlas dimensions do not match.');
      atlas = art;
    }
    else console.warn('Marketplace artwork is unavailable; using the clothing renders.');
  } catch {
    console.warn('Marketplace artwork could not load; using the clothing renders.');
  }

  function read() {
    const text = localStorage.getItem(storageKey);
    if (!text) return newState();
    let saved = null;
    try { saved = readState(JSON.parse(text), catalog); } catch { /* Not JSON: handled below. */ }
    if (saved) return saved;
    // Keep what cannot be read, so that it can still be rescued by hand.
    localStorage.setItem(`${storageKey}-damaged`, text);
    localStorage.removeItem(storageKey);
    say('The saved store could not be read. A copy was kept and a new one started.');
    return newState();
  }

  const panel = el('dialog', { id: 'farm-store' });
  panel.setAttribute('aria-labelledby', 'store-heading');
  const purse = el('p', { className: 'store-purse' });
  const close = el('button', { type: 'button', className: 'hud-close', ariaLabel: 'Close store', title: 'Close store' }, '×');
  const tabs = el('div', { className: 'store-tabs', role: 'tablist', ariaLabel: 'Store' });
  const page = el('section', { id: 'store-page', role: 'tabpanel', tabIndex: -1 });
  const notice = el('p', { className: 'store-notice', role: 'status' });
  // What came out of the capsules, for those who listen to the page.
  const heard = el('p', { className: 'unseen', role: 'status' });
  panel.append(
    el('header', {}, el('h2', { id: 'store-heading' }, el('span', {}, `${coin.one} Market`)), tabs, purse, close),
    page, notice, heard);
  controls.append(panel);

  let state = newState();
  let tab = 'shop';
  let slot = 'all';
  let chosen = null;
  // While an item is being changed: its colours and prints so far, the area being worked on, and
  // whether the shelf shows cloth colours ('dye'), prints ('print') or the print's colours ('ink').
  let vat = null;
  // A design being looked at before it is bought.
  let trial = null;
  let drops = null;
  // What the machine is doing: null at rest, or 'pull', 'ready' (a capsule waits) or 'open'.
  let act = null;
  let round = 0;
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;

  function say(text) { notice.textContent = text; }

  /** Makes one change: reads the latest save, applies the rule and saves before showing it. */
  function commit(rule) {
    try {
      const result = rule(read());
      const next = result.state ?? result;
      localStorage.setItem(storageKey, JSON.stringify(next));
      state = next;
      say('');
      showLook();
      return result;
    } catch (error) {
      if (error instanceof Refusal) say(error.message);
      else {
        console.error(error);
        say('This browser could not save the change, so nothing was spent.');
      }
      return null;
    }
  }

  function dressed(made) {
    const worn = look(state, catalog, made);
    return Object.keys(worn.wear).length ? worn : null;
  }

  const badge = rarity => el('span', { className: 'rarity', data: { rarity } }, rarities[rarity].name);
  const picture = (item, size = 160) => el('img', { src: `${ART}${item.id}.webp`, alt: '', width: size, height: size, loading: 'lazy' });
  function itemPicture(item, size = 160) {
    const cell = atlas?.items[item.id];
    if (cell === undefined) return picture(item, size);
    const icon = el('span', { className: 'store-item-art', ariaHidden: 'true', data: { item: item.id } });
    icon.style.width = `${size}px`;
    icon.style.backgroundPosition = `${(cell % 8) * 100 / 7}% ${Math.floor(cell / 8) * 100 / 7}%`;
    return icon;
  }
  const dyed = dyedPictures(ART, designs.map(({ id }) => id), id => {
    if (panel.open && tab === 'wardrobe' && state.owned.includes(id)) paint();
  });
  /** An owned item as the player dyed it, or in the colours given. */
  function ownPicture(item, size, colors = colorsOf(state, item), prints = printsOf(state, item, catalog), step = designOf(state, item).on) {
    const image = picture(item, size);
    image.src = ownSource(item, colors, prints, step);
    return image;
  }
  function ownSource(item, colors, prints, step) {
    const file = [item.id, designs[step].id].filter(Boolean).join('-');
    const changed = Object.keys(prints).length || Object.keys(item.areas).some(area => colors[area] !== item.colors[area]);
    return (changed && dyed(item, colors, prints, file)) || `${ART}${file}.webp`;
  }
  const money = (amount, kind = 'ember') => el('span', { className: `money ${kind}` },
    el('i', { ariaHidden: 'true' }), amount.toLocaleString('en'),
    el('span', { className: 'unseen' }, ` ${kind === 'ember' ? coin.many : thread.many}`));

  function press(key, action, options, ...children) {
    const button = el('button', { type: 'button', ...options, data: { key, ...options?.data } }, ...children);
    button.addEventListener('click', action);
    return button;
  }

  // ---- The machine ----
  const seat = el('div', { className: 'store-seat' });
  const canvas3d = el('canvas', { className: 'store-machine', ariaHidden: 'true' });
  let machine = null;
  let loading = false;

  function sound(name, volume = 1) {
    const master = Number(controls.querySelector('#master-volume')?.value ?? 80) / 100;
    if (!master) return;
    const effect = new Audio(`assets/audio/sfx/${SOUNDS[name]}.ogg`);
    effect.volume = Math.min(1, master * volume);
    effect.play().catch(() => { /* The browser may keep a page silent. */ });
  }

  async function wakeMachine() {
    if (tab !== 'capsules') return;
    if (machine || loading) return machine?.run();
    loading = true;
    try {
      machine = await capsuleMachine(canvas3d, `${ART}machine.glb`, { sound, still, seat: () => seat.isConnected ? seat.getBoundingClientRect() : null });
      seat.classList.add('live');
      if (panel.open) machine.run();
    } catch (error) {
      // The store works without it: a picture stands in, and capsules open at once.
      console.warn('The capsule machine is shown as a picture.', error);
    }
    loading = false;
  }

  async function open(times) {
    if (act || drops) return;
    const result = commit(saved => pull(saved, catalog, times));
    if (!result) return paint();
    drops = result.drops;
    if (!machine || still) return reveal();
    const mine = ++round;
    act = 'pull';
    paint();
    const tones = drops.map(drop => drop.rarity);
    const best = RARITIES.findLast(key => tones.includes(key));
    tones.splice(tones.indexOf(best), 1);
    await machine.pull(best, tones);
    if (mine !== round) return;
    act = 'ready';
    paint();
    page.querySelector('[data-key="unwrap"]')?.focus({ preventScroll: true });
  }

  async function unwrap() {
    if (act !== 'ready') return;
    const mine = round;
    act = 'open';
    paint();
    await machine.open();
    if (mine === round) reveal();
  }

  function reveal() {
    if (!drops) return;
    round++;
    act = null;
    paint();
    page.querySelector('[data-key="again"]')?.focus({ preventScroll: true });
    heard.textContent = drops.map(drop => `${rarities[drop.rarity].name}: ${items.get(drop.id).name}${drop.again ? ', repeat' : ''}`).join('. ');
  }

  function putAway() {
    round++;
    act = null;
    drops = null;
    machine?.reset();
  }

  // The machine can be worked by hand: turn its handle, then tap the capsule. The buttons do the same.
  canvas3d.addEventListener('pointermove', event => {
    if (!machine) return;
    const box = canvas3d.getBoundingClientRect();
    const over = machine.on(event.clientX, event.clientY);
    machine.point((event.clientX - box.left) / box.width * 2 - 1, (event.clientY - box.top) / box.height * 2 - 1, over);
    canvas3d.style.cursor = over ? 'pointer' : '';
    canvas3d.title = over && machine.mode === 'idle' ? `Turn the handle: ${pullPrice(catalog, 1)} ${coin.many}` : '';
  });
  canvas3d.addEventListener('pointerleave', () => machine?.point(0, 0, false));
  canvas3d.addEventListener('click', event => {
    if (act === 'ready') unwrap();
    else if (machine?.on(event.clientX, event.clientY)) open(1);
  });

  function paintDrops() {
    const one = drops.length === 1 ? items.get(drops[0].id) : null;
    const leave = then => () => { putAway(); then(); };
    return el('div', { className: 'store-drops' },
      el('p', { className: 'eyebrow' }, one ? 'From your capsule' : 'From your ten capsules'),
      el('ul', { data: { many: drops.length > 1 } }, ...drops.map((drop, i) => {
        const item = items.get(drop.id);
        const card = el('li', { data: { rarity: drop.rarity } }, el('span', { className: 'halo' }, itemPicture(item, one ? 260 : 160)), badge(drop.rarity),
          el('b', {}, item.name), one ? el('p', {}, item.note) : null,
          drop.again ? el('small', {}, 'Repeat: +', money(drop.refund, 'thread')) : el('small', { className: 'new' }, 'New'));
        card.style.setProperty('--i', i);
        return card;
      })),
      el('div', { className: 'store-actions' },
        press('again', leave(paint), { className: 'gold' }, 'Done'),
        one && state.worn[one.slot] !== one.id
          ? press('wear-now', leave(() => { commit(saved => wear(saved, catalog, one.id)); show('wardrobe'); }), {}, 'Wear it now') : null,
        press('to-wardrobe', leave(() => show('wardrobe')), {}, 'Go to wardrobe')));
  }

  function guarantee(name, limit, since) {
    const left = limit - since;
    const bar = el('i', { ariaHidden: 'true' });
    bar.style.setProperty('--full', since / limit);
    return el('div', { className: 'store-promise', data: { rarity: name } },
      el('span', {}, name === 'rare' ? 'Rare or better' : 'Legendary'),
      el('b', {}, left === 1 ? 'next capsule' : `within ${left} capsules`), bar);
  }

  function paintCapsules() {
    const parts = [canvas3d, seat];
    if (act) {
      const many = drops.length > 1;
      parts.push(el('div', { className: 'store-actions store-cue' },
        act === 'ready' ? press('unwrap', unwrap, { className: 'gold' }, many ? 'Open all ten' : 'Open the capsule') : null,
        press('skip', reveal, {}, 'Skip')));
    } else if (drops) parts.push(paintDrops());
    else {
      const best = catalog.items.filter(item => item.rarity === 'legendary');
      const single = pullPrice(catalog, 1), ten = pullPrice(catalog, 10);
      parts.push(el('div', { className: 'store-pitch' },
        el('p', { className: 'eyebrow' }, 'Valley Capsules'),
        el('h3', {}, 'Capsules'),
        el('p', {}, 'Cosmetic outfits. No gameplay bonuses.'),
        el('ul', { className: 'store-prizes', ariaLabel: 'Legendary outfits inside' }, ...best.map(item =>
          el('li', { data: { rarity: item.rarity } }, el('span', { className: 'halo' }, itemPicture(item)), el('b', {}, item.name)))),
        el('div', { className: 'store-promises' }, guarantee('rare', pity.rare, state.sinceRare), guarantee('legendary', pity.legendary, state.sinceLegendary)),
        el('div', { className: 'store-actions store-open' },
          press('open-1', () => open(1), { className: 'gold' }, el('span', {}, 'Open 1'), money(single)),
          press('open-10', () => open(10), { className: 'gold' }, el('span', {}, 'Open 10'), money(ten),
            single * 10 > ten ? el('em', {}, `Save ${single * 10 - ten}`) : null)),
        el('details', { className: 'store-odds' }, el('summary', {}, el('span', {}, 'Odds'),
          ...RARITIES.map(key => el('span', { className: 'odd', data: { rarity: key } }, `${rarities[key].name} ${rarities[key].odds}%`))),
        ...RARITIES.toReversed().map(key => el('section', {},
          el('h4', {}, badge(key), ` ${rarities[key].odds}%`),
          el('ul', {}, ...catalog.items.filter(item => item.rarity === key).map(item =>
            el('li', { className: state.owned.includes(item.id) ? 'owned' : '' }, item.name,
              el('span', {}, `${chance(catalog, item).toFixed(2)}%`)))))),
        el('p', {}, `These are the odds for each capsule. The guarantees come on top: at least one Rare or better in every ${pity.rare} capsules in a row, and a Legendary at least once in every ${pity.legendary}. Repeats become ${thread.many}. Everything here can also be bought outright in the Shop.`))));
    }
    return el('div', { className: 'store-capsules', data: { scene: act ?? (drops ? 'drops' : 'rest') } }, ...parts);
  }

  /** The colours and prints of an owned item, area by area. Nothing is kept until it is saved. */
  function paintVat(item) {
    const takes = item.prints?.includes(vat.area);
    const put = takes ? vat.prints[vat.area] : null;
    const mode = !takes || (vat.mode === 'ink' && !put) ? (takes ? 'print' : 'dye') : vat.mode;
    const now = mode === 'ink' ? put.color : vat.colors[vat.area];
    const choose = code => {
      if (mode === 'ink') vat.prints[vat.area] = { ...put, color: code };
      else vat.colors[vat.area] = code;
    };
    const pot = ([name, code]) => {
      const button = press(`dye-${code}`, () => { choose(code); paint(); },
        { className: 'store-dye', ariaLabel: name, title: name, ariaPressed: String(now === code) });
      button.style.setProperty('--dye', code);
      return button;
    };
    const swatch = ([id, name]) => {
      const button = press(`print-${id}`, () => {
        // A first print starts in a colour that shows on its cloth.
        if (id) vat.prints[vat.area] = { print: id, color: put?.color ?? (brightness(vat.colors[vat.area]) > .5 ? dyes.Pine : dyes.Snow) };
        else delete vat.prints[vat.area];
        paint();
      }, { className: 'store-dye store-print', ariaLabel: name, title: name, ariaPressed: String((put?.print ?? '') === id) });
      button.style.setProperty('--dye', vat.colors[vat.area]);
      if (id) {
        const cut = el('i', { ariaHidden: 'true' });
        cut.style.setProperty('--ink', put?.color ?? (brightness(vat.colors[vat.area]) > .5 ? dyes.Pine : dyes.Snow));
        cut.style.maskImage = `url("${new URL(`${ART}prints/${id}.png`, document.baseURI)}")`;
        button.append(cut);
      }
      return button;
    };
    let mixer = null;
    if (rarities[item.rarity].anyColor && mode !== 'print') {
      const input = el('input', { type: 'color', value: now, data: { key: 'mix' } });
      input.addEventListener('input', () => {
        choose(input.value);
        // Painting the whole panel would close the browser's colour picker.
        page.querySelector('.store-detail img').src = ownSource(item, vat.colors, vat.prints, designOf(state, item).on);
      });
      input.addEventListener('change', paint);
      mixer = el('label', { className: 'store-mixer' }, 'Any colour', input);
    }
    const first = item.colors[vat.area];
    return el('aside', { className: 'store-detail store-vat', data: { rarity: item.rarity } },
      el('span', { className: 'halo' }, ownPicture(item, 160, vat.colors, vat.prints)),
      el('h3', {}, item.name),
      el('div', { className: 'store-areas', role: 'group', ariaLabel: 'Part to change' }, ...Object.entries(item.areas).map(([area, name]) => {
        const button = press(`area-${area}`, () => { vat.area = area; paint(); }, { ariaPressed: String(vat.area === area) },
          el('i', { ariaHidden: 'true' }), name);
        button.style.setProperty('--dye', vat.colors[area]);
        return button;
      })),
      takes ? el('div', { className: 'store-modes', role: 'group', ariaLabel: `What to change on ${item.areas[vat.area]}` },
        ...[['dye', 'Colour'], ['print', 'Print'], ['ink', 'Print colour']].map(([key, name]) =>
          press(`mode-${key}`, () => { vat.mode = key; paint(); }, { ariaPressed: String(mode === key), disabled: key === 'ink' && !put }, name))) : null,
      mode === 'print'
        ? el('div', { className: 'store-dyes store-prints', role: 'group', ariaLabel: `Print on ${item.areas[vat.area]}` },
          ...Object.entries(catalog.prints).map(swatch))
        : el('div', { className: 'store-dyes', role: 'group', ariaLabel: `${mode === 'ink' ? 'Colour of the print on' : 'Colour of'} ${item.areas[vat.area]}` },
          ...Object.entries(dyes).map(pot)),
      el('div', { className: 'store-mix' }, mixer, mode === 'print'
        ? press('unprint', () => { delete vat.prints[vat.area]; paint(); }, { disabled: !put }, 'No print')
        : mode === 'ink' ? null
          : press('undye', () => { vat.colors[vat.area] = first; paint(); }, { disabled: vat.colors[vat.area] === first }, 'First colour')),
      el('div', { className: 'store-actions' },
        press('dye-save', () => {
          const paints = Object.fromEntries(Object.keys(item.areas).map(area => [area, vat.colors[area]]));
          if (commit(saved => print(dye(saved, catalog, item.id, paints), catalog, item.id, vat.prints))) {
            vat = null;
            say(`${item.name} saved in its new look.`);
          }
          paint();
          page.querySelector('[data-key="dye"]')?.focus({ preventScroll: true });
        }, { className: 'gold' }, 'Save'),
        press('dye-cancel', () => {
          vat = null;
          paint();
          page.querySelector('[data-key="dye"]')?.focus({ preventScroll: true });
        }, {}, 'Cancel')));
  }

  /** The designs of an item that can be upgraded. One not bought yet can be looked at first. */
  function paintDesigns(item, step) {
    const { owned } = designOf(state, item);
    return el('div', { className: 'store-designs', role: 'group', ariaLabel: 'Design' }, ...designs.slice(0, item.upgrades.length + 1).map(({ name, threads }, i) =>
      press(`design-${i}`, () => {
        trial = i > owned ? { id: item.id, step: i } : null;
        if (!trial) commit(saved => design(saved, catalog, item.id, i));
        paint();
      }, { ariaPressed: String(step === i) }, el('span', {}, name), i > owned ? money(threads, 'thread') : null)));
  }

  function paintDetail(item) {
    if (item && vat?.id === item.id) return paintVat(item);
    if (!item) {
      const empty = tab === 'wardrobe' && !state.owned.length;
      return el('aside', { className: 'store-detail store-detail-empty' },
        el('h3', {}, empty ? 'Your wardrobe is empty' : 'No matching clothes'),
        press('browse', () => { if (empty) show('shop'); else { slot = 'all'; paint(); } },
          { className: 'gold' }, empty ? 'Browse clothes' : 'Show all'));
    }
    const owned = state.owned.includes(item.id);
    const worn = state.worn[item.slot] === item.id;
    const { price, threads } = rarities[item.rarity];
    const upgrades = owned && tab === 'wardrobe' && item.upgrades;
    const got = designOf(state, item);
    const step = upgrades && trial?.id === item.id && trial.step > got.owned ? trial.step : got.on;
    const wanted = step > got.owned;
    const change = rule => () => { commit(rule); paint(); };
    const get = purse => change(saved => buy(saved, catalog, item.id, purse));
    return el('aside', { className: 'store-detail', data: { rarity: item.rarity } },
      el('p', { className: 'eyebrow' }, slots[item.slot].name), el('span', { className: 'halo' }, tab === 'wardrobe' ? ownPicture(item, 240, undefined, undefined, step) : picture(item, 240)), badge(item.rarity),
      el('h3', {}, item.name), el('p', {}, item.note), upgrades ? paintDesigns(item, step) : null,
      el('div', { className: 'store-actions' }, ...(owned
        ? [wanted ? press('upgrade', () => {
          if (commit(saved => upgrade(saved, catalog, item.id))) {
            trial = null;
            say(`${item.name} is now ${designs[got.owned + 1].name}.`);
          }
          paint();
        }, { className: 'gold', disabled: step > got.owned + 1 || state.threads < designs[step].threads },
        step > got.owned + 1 ? `Needs ${designs[step - 1].name} first` : 'Upgrade') : null,
          press('wear', change(saved => wear(saved, catalog, item.id)), { className: worn || wanted ? '' : 'gold' }, worn ? 'Take off' : 'Wear'),
          wanted ? null : press('dye', () => {
            show('wardrobe');
            chosen = item.id;
            vat = { id: item.id, area: Object.keys(item.areas)[0], mode: 'dye', colors: { ...colorsOf(state, item) }, prints: { ...printsOf(state, item, catalog) } };
            paint();
            page.querySelector('.store-detail').scrollIntoView({ block: 'nearest' });
          }, {}, 'Customize')]
        : [press('buy', get('embers'), { className: 'gold', disabled: state.embers < price }, 'Buy', money(price)),
          press('swap', get('threads'), { disabled: state.threads < threads }, 'Trade', money(threads, 'thread'))])));
  }

  function paintShelf() {
    const wardrobe = tab === 'wardrobe';
    const pool = catalog.items.filter(item => !wardrobe || state.owned.includes(item.id));
    const shown = pool.filter(item => slot === 'all' || item.slot === slot || item.set === slot);
    if (!shown.includes(items.get(chosen))) {
      chosen = shown[0]?.id ?? null;
      vat = trial = null;
    }
    const filters = el('div', { className: 'store-filters', role: 'group', ariaLabel: 'Show' },
      ...[['all', 'All'], ...Object.entries(sets), ...Object.entries(slots).map(([key, { name }]) => [key, name])].map(([key, name]) =>
        press(`slot-${key}`, () => { slot = key; paint(); }, { ariaPressed: String(slot === key) }, name)),
      el('p', { className: 'store-count' }, el('b', {}, String(catalog.items.filter(item => state.owned.includes(item.id)).length)), ` of ${catalog.items.length} collected`));
    const cards = shown.map(item => {
      const owned = state.owned.includes(item.id);
      const worn = state.worn[item.slot] === item.id;
      return press(`item-${item.id}`, () => {
        chosen = item.id;
        vat = trial = null;
        paint();
        page.querySelector('.store-detail').scrollIntoView({ block: 'nearest' });
      }, { className: 'store-card', ariaPressed: String(chosen === item.id), data: { rarity: item.rarity } },
      el('span', { className: 'halo' }, wardrobe ? ownPicture(item, 160) : itemPicture(item)), el('b', {}, item.name), badge(item.rarity),
      worn ? el('small', { className: 'on' }, 'Wearing') : owned ? el('small', {}, 'Owned') : money(rarities[item.rarity].price));
    });
    return el('div', { className: `store-shelf${cards.length ? '' : ' store-shelf-empty'}` },
      wardrobe && !pool.length ? null : filters,
      cards.length ? el('div', { className: 'store-cards' }, ...cards) : null,
      paintDetail(items.get(chosen)));
  }

  function paintTopUp() {
    return el('div', { className: 'store-topup' },
      el('p', { className: 'eyebrow' }, `Get ${coin.many}`),
      el('h3', {}, coin.many),
      el('p', { className: 'store-terms' }, testing
        ? `Test mode: these add ${coin.many} for free, and no money is taken.`
        : `${coin.many} are not on sale yet. Prices below may change.`),
      el('div', { className: 'store-cards' }, ...catalog.packs.map((pack, i) => el('article', { className: 'store-card' },
        el('span', { className: 'halo' }, el('img', { src: `${ART}pack-${Math.min(i, 3)}.webp`, alt: '', width: 180, height: 180 })), el('b', {}, pack.name), money(pack.coins),
        press(`pack-${pack.id}`, () => {
          if (commit(saved => topUp(saved, catalog, pack.id))) say(`Added ${pack.coins} test ${coin.many}.`);
          paint();
        }, { className: 'gold', disabled: !testing }, testing ? 'Add for free' : pack.price)))));
  }

  function paint() {
    panel.dataset.view = tab;
    const focused = panel.contains(document.activeElement) ? document.activeElement.dataset.key : null;
    const oddsOpen = page.querySelector('.store-odds')?.open;
    purse.replaceChildren(el('span', {}, money(state.embers),
      press('add', () => show('topup'), { ariaLabel: `Get more ${coin.many}`, title: `Get more ${coin.many}`, disabled: !!act }, '+')),
    el('span', {}, money(state.threads, 'thread')));
    tabs.replaceChildren(...TABS.map(([key, name]) => {
      const button = press(`tab-${key}`, () => show(key), { role: 'tab', ariaSelected: String(tab === key), tabIndex: tab === key ? 0 : -1, disabled: !!act }, name);
      button.setAttribute('aria-controls', 'store-page');
      return button;
    }));
    const scroll = page.querySelector('.store-cards')?.scrollTop;
    page.replaceChildren({ capsules: paintCapsules, shop: paintShelf, wardrobe: paintShelf, topup: paintTopUp }[tab]());
    if (oddsOpen && page.querySelector('.store-odds')) page.querySelector('.store-odds').open = true;
    if (scroll && page.querySelector('.store-cards')) page.querySelector('.store-cards').scrollTop = scroll;
    if (focused) (panel.querySelector(`[data-key="${focused}"]:enabled`) ?? page).focus({ preventScroll: true });
  }

  function show(name) {
    if (drops) putAway();
    tab = name;
    chosen = vat = trial = null;
    say('');
    paint();
    page.scrollTop = 0;
    if (tab === 'capsules') wakeMachine();
  }

  tabs.addEventListener('keydown', event => {
    const at = TABS.findIndex(([key]) => key === tab);
    const next = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: TABS.length - 1 }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    show(TABS[(next + TABS.length) % TABS.length][0]);
    tabs.querySelector('[aria-selected="true"]').focus();
  });
  // The farm's own keys must not act while the store is open.
  panel.addEventListener('keydown', event => event.stopPropagation());
  close.addEventListener('click', () => panel.close());
  panel.addEventListener('close', () => {
    // The capsules are already saved; only their unveiling is skipped.
    if (panel.open) return; // Opened again before the browser got round to this.
    putAway();
    machine?.rest();
    wakeFarm();
    canvas.focus({ preventScroll: true });
  });
  opener.addEventListener('click', () => {
    controls.querySelector('.bag').open = false;
    controls.querySelector('#farm-settings').hidden = true;
    say('');
    putAway();
    refresh();
    paint();
    panel.showModal();
    restFarm();
    wakeMachine();
  });
  function refresh() {
    try { state = read(); } catch { say('Browser storage is blocked, so the store cannot keep anything.'); }
    dressWith(dressed);
  }
  // Another tab bought or wore something.
  addEventListener('storage', event => {
    if (event.key !== storageKey) return;
    refresh();
    if (panel.open && !act && !drops) paint();
  });
  refresh();
  opener.hidden = false;
}
