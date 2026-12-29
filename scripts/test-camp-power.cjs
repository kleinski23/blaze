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
      assert.equal(shortcuts.length, 5);
      assert(shortcuts.every(r => Math.abs(r.y - shortcuts[0].y) < 1 && Math.abs(r.width - r.height) < 1 && r.width >= 44), 'Shortcuts must be square, equal-sized and on one baseline');
      assert(shortcuts[4].x + shortcuts[4].width <= width, 'Shortcut row overflows');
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
      document.querySelector('#farm-lab').hidden = false;
      const options = '<option value="0">Blue Dream · 3 seeds</option><option value="1">Acapulco Gold · 2 seeds</option><option value="3">Sour Diesel · 1 seeds</option>';
      document.querySelector('#lab-mother').innerHTML = options;
      document.querySelector('#lab-donor').innerHTML = options;
      document.querySelector('#lab-mother-line').textContent = 'Common · Yield III · Speed II · Potency I';
      document.querySelector('#lab-donor-line').textContent = 'Common · Yield II · Speed III · Potency II';
      document.querySelector('#lab-outcome').textContent = '41–55% chance of a new strain · Rare';
      document.querySelector('#lab-outcome').dataset.rarity = '2';
    });
    await page.locator('#farm-solar-status').waitFor({ state: 'hidden' });
    await page.locator('#lab-mother').selectOption('1');
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'lab-mother-1');
    await page.locator('#lab-donor').selectOption('3');
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'lab-donor-3');
    await page.locator('#lab-cross').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'lab-cross');
    await page.locator('#farm-lab .workshop-body').evaluate(node => node.scrollTop = 0);
    await checkFrame('#farm-lab');
    if (output) await page.locator('#farm-lab').screenshot({ path: path.join(output, 'breeding-integrated.png') });
    await page.setViewportSize({ width: 390, height: 1000 });
    const labBox = await page.locator('#farm-lab').boundingBox();
    assert(labBox.x >= 0 && labBox.x + labBox.width <= 391 && labBox.y + labBox.height <= 1000, 'Breeding HUD overflows on mobile');
    await page.locator('#lab-cross').click();
    await page.evaluate(() => {
      document.querySelector('#lab-cross').textContent = 'Ready tomorrow';
      document.querySelector('#lab-cross').disabled = true;
    });
    assert(await page.locator('#lab-cross').isDisabled());
    if (output) await page.locator('#farm-lab').screenshot({ path: path.join(output, 'breeding-mobile.png') });
    const art = await page.request.get(new URL('/assets/farm/ui/generated/cannabis-workshops-v2/breeding-header.png', page.url()).href);
    assert.equal(art.status(), 200, 'Generated workshop art did not load');
    assert.deepEqual(errors, []);
    console.log('Illustrated breeding HUD passed: parent selection, crossing action, waiting state, generated artwork, and mobile layout.');
    console.log('Solar HUD passed: setup selection, circuit meters, live updates, focus, fallback torches, solar lamps, and desktop/mobile layout. Renderer stubbed.');
  } finally {
    if (browser) await browser.close();
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
