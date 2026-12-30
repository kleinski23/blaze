const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const vm = require('node:vm');

test('quick menu icons and builder textures ship with the HUD', () => {
  const farm = join(__dirname, '../assets/farm');
  const css = readFileSync(join(farm, 'hud.css'), 'utf8');
  const rules = css.split('}').filter(rule =>
    /\.bag > summary|#farm-camera|#open-chat|#farm-dial-switch|\.hud-icon-settings|#farm-builder|\.quick > button/.test(rule)
  );
  const images = new Set([...rules.join('').matchAll(/url\("([^"]+)"\)/g)].map(match => match[1]));
  assert.ok(images.size >= 5);
  for (const image of images) assert.ok(readFileSync(join(farm, image)).length, image);
});

test('the HUD keeps its wood artwork and leaves the board skin to the workspace', () => {
  const farm = join(__dirname, '../assets/farm');
  const hud = readFileSync(join(farm, 'hud.css'), 'utf8');
  const game = readFileSync(join(__dirname, '../web/index.html'), 'utf8');
  assert.doesNotMatch(hud, /sol-luna\/(bag|chat|map)\.webp/);
  assert.match(hud, /\.emblem\s*\{[^}]*sol-luna\/frame-time\.webp/);
  assert.match(hud, /\.purse\s*\{[^}]*sol-luna\/frame-resources\.webp/);
  assert.doesNotMatch(game, /structures\/board\.css|structure-board/);
  assert.match(hud, /--walnut-normal: [^;]*walnut\/normal-left\.webp/);
});

test('the skill bar uses Sol Luna artwork for the selected slot', () => {
  const farm = join(__dirname, '../assets/farm');
  const hud = readFileSync(join(farm, 'hud.css'), 'utf8');
  const selected = hud.match(/#farm-ui #seeds button\[aria-pressed="true"\]\s*\{([^}]+)\}/);
  assert.ok(selected, 'The selected skill bar slot has a style');
  assert.match(selected[1], /url\("ui\/sol-luna\/selected\.webp"\)/);
  assert.doesNotMatch(selected[1], /walnut\//);
  assert.match(selected[1], /transform: scale\(1\.1\)/);
  assert.match(hud, /#seeds\s*\{[^}]*gap: 6px/);
  assert.match(hud, /#farm-ui #seeds button\s*\{[^}]*calc\(var\(--slot\) \* \.91\)/);
  assert.ok(readFileSync(join(farm, 'ui/sol-luna/selected.webp')).length);
});

test('the held item tooltip expires and only a new selection restarts it', () => {
  const html = readFileSync(join(__dirname, '../web/index.html'), 'utf8');
  const source = html.slice(html.indexOf('    const tooltip ='), html.indexOf('    // The radar turns'));
  const tooltip = { hidden: true, offsetWidth: 90, style: {}, parentElement: { getBoundingClientRect: () => ({ left: 0, width: 600 }) } };
  const slot = label => ({ offsetWidth: 52, getAttribute: () => label, getBoundingClientRect: () => ({ left: 100, width: 52 }) });
  let selected = slot('Hoe');
  let timeout;
  let delay;
  let starts = 0;
  const context = vm.createContext({
    controls: { querySelector: () => tooltip },
    seeds: { querySelector: () => selected, addEventListener() {} },
    ResizeObserver: class { observe() {} },
    clearTimeout: () => { timeout = undefined; },
    setTimeout: (callback, ms) => { timeout = callback; delay = ms; return ++starts; },
  });
  vm.runInContext(source, context);
  assert.equal(tooltip.hidden, false);
  assert.equal(tooltip.textContent, 'Hoe');
  assert.equal(delay, 2500);
  timeout();
  vm.runInContext('name(); showHeldName();', context);
  assert.equal(tooltip.hidden, true);
  assert.equal(starts, 1);
  selected = slot('Watering can');
  vm.runInContext('showHeldName()', context);
  assert.equal(tooltip.hidden, false);
  assert.equal(tooltip.textContent, 'Watering can');
  const staleTimer = timeout;
  selected = slot('Basket');
  vm.runInContext('showHeldName()', context);
  assert.notEqual(timeout, staleTimer);
  selected = null;
  vm.runInContext('showHeldName()', context);
  assert.equal(tooltip.hidden, true);
  assert.equal(timeout, undefined);
});

test('the design document opens with an undecided story and no board editor', () => {
  const html = readFileSync(join(__dirname, '../web/workspace/index.html'), 'utf8');
  const bible = html.slice(html.indexOf('<section id="bible"'), html.indexOf('<div class="desk-links bible-drafts"'));
  assert.match(bible, /Game Design Document/);
  assert.match(bible, /<h2>Main story<\/h2>/);
  assert.match(bible, /Undecided/);
  assert.match(bible, /earlier proposal, not an approved direction/);
  assert.doesNotMatch(bible, /board-preview|board-controls|Structure boards/);
  assert.match(html, /<title>Blaze Workspace<\/title>/);
});
