// Browser integration checks for the real HUD, with only the Wasm renderer stubbed.
// Requires Playwright + Chromium. BROWSER_EXECUTABLE_PATH can select a local Chrome.
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const assert = require('node:assert/strict');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const root = path.resolve(__dirname, '..');
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.webp': 'image/webp', '.png': 'image/png', '.svg': 'image/svg+xml' };
const circuit = (id, percent, state, runtime = null) => ({
  id, percent, state, panels: 1, banks: 1, stored_wh: percent * 6,
  capacity_wh: 600, solar_w: state === 'Charging' ? 180 : 0, load_w: 6,
  hint: state === 'Charging' ? 'Solar powers your equipment and stores the surplus.' : state === 'No power' ? 'Wait for daylight to charge.' : 'Stored energy covers the shortfall.',
  runtime_minutes: runtime,
});
(async () => {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://localhost');
    if (url.pathname === '/pkg/bevy_horde.js') {
      res.writeHead(200, { 'Content-Type': 'text/javascript' });
      res.end('export default async function() {}'); return;
    }
    const file = path.join(root, url.pathname === '/' ? 'web/index.html' : decodeURIComponent(url.pathname));
    if (!file.startsWith(root + path.sep) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
      res.writeHead(404); res.end(); return;
    }
    res.writeHead(200, { 'Content-Type': mime[path.extname(file)] || 'application/octet-stream' });
    fs.createReadStream(file).pipe(res);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  let browser;
  try {
    const executablePath = process.env.BROWSER_EXECUTABLE_PATH;
    browser = await chromium.launch({ headless: true, ...(executablePath ? { executablePath } : {}) });
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(`http://127.0.0.1:${server.address().port}`);
    await page.evaluate(() => {
      document.querySelector('#farm-ui').hidden = false;
      document.querySelector('#status').hidden = true;
      const builder = document.querySelector('#farm-builder'); builder.hidden = false;
      builder.dataset.catalogue = JSON.stringify([
        ['build-test0', 'Garden bench', 'garden-bench', 0, 'false'],
        ['build-test1', 'Solar charge controller', 'solar-controller', 15, 'solar'],
        ['build-test2', 'Solar array I', 'array-1', 40, 'solar'],
        ['build-test3', 'Battery bank I', 'bank-1', 25, 'solar'],
        ['build-test4', 'Torch street light', 'torch-post', 5, 'lights'],
        ['build-test5', 'Solar path light', 'solar-path-light', 12, 'lights'],
      ]);
      builder.dataset.chosen = 'build-test0';
      builder.dataset.solarStatus = '1/3: Buy and place a solar array.';
      builder.dataset.solarEnergy = 'Battery 0% · Solar 0 W · Load 0 W · 0/0 circuits powered';
      builder.dataset.solarReport = JSON.stringify({ stage: 1, circuits: [], unconnected_banks: 0, unconnected_panels: 0 });
    });
    await page.locator('#open-settings').click();
    await page.locator('#hud-styles summary').click();
    const styles = page.locator('#hud-styles input');
    assert.equal(await styles.count(), 11);
    const rail = () => page.locator('#seeds').evaluate(el => getComputedStyle(el).background);
    const original = await rail();
    const designs = new Set();
    for (let i = 1; i <= 10; i++) {
      await styles.nth(i).check();
      const mark = await page.locator('.status').evaluate(async status => {
        const badge = getComputedStyle(status, '::before');
        const image = new Image();
        if (!badge.backgroundSize.includes('contain')) throw new Error('Patch must keep its proportions');
        image.src = badge.backgroundImage.match(/url\("([^"]+)"/)[1];
        await image.decode();
        return image.src;
      });
      designs.add(mark);
      assert.notEqual(await rail(), original);
    }
    assert.equal(designs.size, 10);
    await page.locator('#close-settings').click();
    await page.locator('#farm-inventory').evaluate(list => {
      list.dataset.items = Array(44).fill('seeds|0|0|999|Kush|').join('\n');
    });
    await page.locator('.bag > summary').click();
    for (const [width, height] of [[320, 568], [812, 375], [1280, 800]]) {
      await page.setViewportSize({ width, height });
      const slot = await page.locator('#farm-inventory li').first().boundingBox();
      assert(slot.width >= 44 && Math.abs(slot.width - slot.height) < 1, 'Inventory slots must stay square');
      const panel = await page.locator('.bag-panel').boundingBox();
      assert(panel.x >= 0 && panel.y >= 0 && panel.x + panel.width <= width && panel.y + panel.height <= height);
      await page.locator('#farm-inventory button').last().click();
      assert.match(await page.locator('#item-name').innerText(), /Kush/);
    }
    await page.locator('#close-bag').click();
    await page.locator('#open-settings').click();
    await styles.first().check();
    assert.equal(await rail(), original);
    await page.locator('#close-settings').click();
    const update = async (report, status = 'Solar connected: new banks start empty.') => {
      await page.evaluate(({ report, status }) => {
        const builder = document.querySelector('#farm-builder');
        builder.dataset.solarStatus = status;
        builder.dataset.solarReport = JSON.stringify(report);
        const capacity = report.circuits.reduce((sum, c) => sum + c.capacity_wh, 0) + (report.unconnected_banks || 0) * 600;
        const stored = report.circuits.reduce((sum, c) => sum + c.stored_wh, 0);
        builder.dataset.solarEnergy = `Battery ${capacity ? Math.floor(stored * 100 / capacity) : 0}% · Solar ${report.circuits.reduce((sum, c) => sum + c.solar_w, 0)} W · Load ${report.circuits.reduce((sum, c) => sum + c.load_w, 0)} W`;
      }, { report, status });
      await page.waitForFunction(stage => document.querySelector('#farm-solar-status [aria-current="step"]')?.dataset.solarStep === String(stage)
        || (stage === 4 && !document.querySelector('#farm-solar-status [aria-current="step"]')), report.stage);
    };
    // Build art is lazy-loaded when its category first becomes visible.
    await page.locator('#farm-builder [data-kind=lights]').click();
    await page.locator('#farm-builder .pieces button:not([hidden]) img').evaluateAll(imgs =>
      Promise.all(imgs.map(img => img.decode())));
    await page.locator('#farm-builder [data-kind=solar]').click();
    await page.locator('#farm-solar-status').waitFor({ state: 'visible' });
    for (const [stage, key, command] of [[1, 'array-1', 'build-test2'], [2, 'solar-controller', 'build-test1'], [3, 'bank-1', 'build-test3']]) {
      await update({ stage, circuits: [], unconnected_banks: 0, unconnected_panels: stage > 1 ? 1 : 0 }, `${stage}/3: Set up your solar kit.`);
      await page.locator(`[data-solar-piece="${key}"]`).click();
      assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), command);
    }
    await update({ stage: 4, circuits: [circuit('bank-1', 27, 'Charging')], unconnected_banks: 0, unconnected_panels: 0 });
    await page.locator('#farm-solar-status summary').click();
    await page.waitForFunction(() => document.querySelector('#farm-solar-status meter')?.value === 27);
    assert.equal(await page.locator('[data-solar-step][data-complete]').count(), 3);
    await page.locator('#farm-solar-status summary').focus();
    await page.locator('#farm-solar-status article').evaluate(node => node.dataset.kept = 'yes');
    await update({ stage: 4, circuits: [circuit('bank-1', 26, 'On battery', 120), circuit('bank-2', 0, 'No power')], unconnected_banks: 1, unconnected_panels: 1 });
    await page.waitForFunction(() => document.querySelectorAll('#farm-solar-status article').length === 2);
    assert.equal(await page.locator('#farm-solar-status article').first().getAttribute('data-kept'), 'yes');
    assert.equal(await page.locator('#farm-solar-status details').getAttribute('open'), '');
    assert.equal(await page.evaluate(() => document.activeElement?.className), 'solar-count');
    assert.match(await page.locator('.solar-warning').innerText(), /1 battery bank needs/);
    assert.match(await page.locator('.solar-warning').innerText(), /1 panel is/);
    assert.match(await page.locator('#farm-solar-status article').first().innerText(), /2.0 farm hours/);
    const output = process.env.SOLAR_SCREENSHOT_DIR;
    for (const [width, height] of [[1280, 800], [390, 800], [320, 568]]) {
      await page.setViewportSize({ width, height });
      const shortcuts = await page.locator('.corner .quick').evaluate(row => [...row.children].map(node => {
        const rect = (node.matches('details') ? node.querySelector('summary') : node).getBoundingClientRect();
        return { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
      }));
      assert.equal(shortcuts.length, 6);
      assert(shortcuts.every(r => Math.abs(r.y - shortcuts[0].y) < 1 && Math.abs(r.width - r.height) < 1 && r.width >= 44), 'Shortcuts must be square, equal-sized and on one baseline');
      assert(shortcuts.at(-1).x + shortcuts.at(-1).width <= width, 'Shortcut row overflows');
      const corner = await page.locator('.corner').boundingBox();
      assert(Math.abs(corner.x - shortcuts[0].x) < 1, 'Shortcut row must share the badge left edge');
      const box = await page.locator('#farm-solar-status').boundingBox();
      assert(box.x >= 0 && box.x + box.width <= width + 1, `Panel overflows at ${width}`);
      assert(box.y >= 0 && box.y + box.height <= height, `Panel is outside the viewport at ${width}`);
      assert(await page.locator('#farm-builder .pieces img').evaluateAll(imgs => imgs.every(i => i.complete && i.naturalWidth > 0)), 'Build icons did not load');
      if (output) {
        fs.mkdirSync(output, { recursive: true });
        await page.screenshot({ path: path.join(output, `solar-${width}.png`) });
        await page.locator('.corner').screenshot({ path: path.join(output, `shortcuts-${width}.png`) });
      }
    }
    await page.locator('[data-solar-piece="torch-post"]').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'build-test4');
    await page.evaluate(() => document.querySelector('#farm-builder').dataset.chosen = 'build-test4');
    await page.locator('#farm-solar-status').waitFor({ state: 'hidden' });
    await page.evaluate(() => document.querySelector('#farm-builder').dataset.chosen = 'build-test5');
    await page.locator('#farm-solar-status').waitFor({ state: 'visible' });
    await update({ stage: 4, circuits: [circuit('bank-1', 20, 'On battery', 60)], unconnected_banks: 0, unconnected_panels: 0 });
    await page.waitForFunction(() => document.querySelectorAll('#farm-solar-status article').length === 1);
    await page.evaluate(() => document.querySelector('#farm-builder').dataset.solarEnergy = 'Battery 20% · Solar 0 W · Load 6 W');
    await page.waitForFunction(() => document.querySelector('.solar-summary').textContent.includes('Battery 20%'));
    const checkFrame = async (selector) => {
      const frame = await page.locator(selector).evaluate(panel => {
        const outer = panel.getBoundingClientRect();
        const inner = panel.querySelector('.workshop-body').getBoundingClientRect();
        const footer = getComputedStyle(panel, '::after');
        return { left: inner.left - outer.left, right: outer.right - inner.right,
          footer: footer.content, height: Number.parseFloat(footer.flexBasis), art: getComputedStyle(panel, "::before").borderImageSource };
      });
      assert(frame.left >= 20 && frame.right >= 20, 'Green content must stay inset from both frame edges');
      assert(frame.footer !== 'none' && frame.height >= 40 && frame.art.includes('panel-frame'), 'Illustrated footer must remain visible');
    };
    // Existing close actions keep working with the new socket and crisp X glyph.
    await page.locator('.bag > summary').click();
    for (const selector of ['#close-bag', '#close-chat', '#close-settings']) {
      const skin = await page.locator(selector).evaluate(button => ({ image: getComputedStyle(button).backgroundImage, font: getComputedStyle(button).fontSize }));
      assert(skin.image.includes('utility-socket') && skin.font === '0px', 'Close controls must use the new socket and a single crisp X');
    }
    await page.locator('#close-bag').click();
    assert.equal(await page.locator('.bag').getAttribute('open'), null);
    await page.locator('#open-settings').click();
    await page.locator('#close-settings').click();
    assert(await page.locator('#farm-settings').isHidden());
    await page.locator('#open-chat').click();
    await page.locator('#close-chat').click();
    assert.equal(await page.locator('.farm-chat').getAttribute('open'), null);
    // Inspect the integrated illustrated panels with live labels, not baked-in text.
    await page.setViewportSize({ width: 1440, height: 1200 });
    if (output) await page.locator('.corner').screenshot({ path: path.join(output, 'shortcuts-desktop.png') });
    await update({ stage: 4, circuits: [circuit('bank-1', 72, 'Charging')], unconnected_banks: 0, unconnected_panels: 0 });
    await page.evaluate(() => document.querySelector('#farm-solar-status .workshop-body').scrollTop = 0);
    await checkFrame('#farm-solar-status');
    if (output) await page.locator('#farm-solar-status').screenshot({ path: path.join(output, 'solar-integrated.png') });
    await page.evaluate(() => {
      document.querySelector('#farm-builder').hidden = true;
    });
    await page.locator('#farm-solar-status').waitFor({ state: 'hidden' });
    // The breeding table, with the state the game would send.
    const table = change => page.evaluate(change => {
      const names = ['blue_dream', 'acapulco_gold', 'pale_laurel'];
      const state = {
        phase: 'open', strains: names.map((name, i) => [name, name.replace('_', ' '), i === 2 ? 2 : 0, [i, 0], i === 2 ? 0 : 4, false]),
        extras: [['Kelp', 'Speed', 2], ['Fan shell', 'Yield', 0], ['Egg', 'Potency', 1], ['Wildflowers', 'More seeds', 1], ['Sea glass', 'Rare strain', 1]],
        pots: [null, null], dishes: [null, null], chance: null, hint: 0, light: 0, shown: null, said: '', ...change,
      };
      const bench = document.querySelector('#farm-bench');
      bench.dataset.state = JSON.stringify(state);
      bench.hidden = false;
    }, change);
    const command = () => page.locator('#farm-ui').getAttribute('data-command');
    const act = page.locator('#farm-bench .act');
    await table({});
    await page.getByRole('button', { name: 'blue dream seeds, 4 left' }).click();
    assert.equal(await command(), 'lab-seed-0');
    await page.getByRole('button', { name: 'Kelp, Speed, 2 left' }).click();
    assert.equal(await command(), 'lab-mix-0');
    assert(await act.isDisabled(), 'Breeding needs two strains');
    await page.getByRole('button', { name: 'acapulco gold seeds, 4 left' }).dragTo(page.getByRole('button', { name: 'Pot 2, empty' }));
    assert.equal(await command(), 'lab-put-1-1');
    await table({ pots: [0, 1], chance: 28 });
    assert.match(await act.textContent(), /28%/);
    await act.click();
    assert.equal(await command(), 'lab-breed');
    await table({ pots: [0, 1], phase: 'waiting' });
    assert(await act.isDisabled());
    if (output) await page.screenshot({ path: path.join(output, 'breeding-desktop.png') });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForFunction(() => document.querySelector('#farm-bench').dataset.kind === 'tall');
    for (const spot of await page.locator('#farm-bench .spot:visible').all()) {
      const box = await spot.boundingBox();
      assert(box.width >= 44 && box.height >= 44 && box.x >= 0 && box.x + box.width <= 390, 'Breeding table does not fit a phone');
    }
    if (output) await page.screenshot({ path: path.join(output, 'breeding-mobile.png') });
    assert.deepEqual(errors, []);
    console.log('Breeding table passed: choosing, dragging, mixing, breeding, the waiting state and mobile layout.');
    console.log('Solar HUD passed: setup selection, circuit meters, live updates, focus, fallback torches, solar lamps, and desktop/mobile layout. Renderer stubbed.');
  } finally {
    if (browser) await browser.close();
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
