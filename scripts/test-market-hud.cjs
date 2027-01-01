// Real HUD layout and command checks; only the Wasm renderer is stubbed.
// Uses the same Playwright and Chrome overrides as test-camp-power.cjs.
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const assert = require('node:assert/strict');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target', 'hud-review');
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.webp': 'image/webp', '.png': 'image/png', '.ttf': 'font/ttf' };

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
    browser = await chromium.launch({ headless: true, ...(process.env.BROWSER_EXECUTABLE_PATH ? { executablePath: process.env.BROWSER_EXECUTABLE_PATH } : {}) });
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(`http://127.0.0.1:${server.address().port}/?dev`);
    await page.evaluate(() => {
      document.querySelector('#opening').hidden = true;
      const ui = document.querySelector('#farm-ui'); ui.hidden = false; ui.dataset.hud = 'paper';
      document.querySelector('#farm-stock').textContent = '1,240';
      document.querySelector('#next-strain').textContent = 'Blue Dream · 6 loose →';
      document.querySelector('#sell-products').textContent = 'Sell products · 42 coins';
      for (const price of document.querySelectorAll('[id^=seed-price-]')) price.textContent = '8 coins';
      document.querySelector('#nursery-capacity').textContent = '4/4 trays planted';
      for (const tray of document.querySelectorAll('#nursery-trays article')) {
        tray.hidden = false;
        tray.querySelector('img').src = 'assets/farm/items/kush-rarity/r01-c01.png';
        tray.querySelector('strong').textContent = 'Strawberry Cough';
        tray.querySelector('span').textContent = 'Ready · 3 seeds';
      }
      document.querySelector('#nursery-tend').textContent = 'Collect seeds';
    });
    fs.mkdirSync(output, { recursive: true });
    for (const width of [390, 768, 1600]) {
      await page.setViewportSize({ width, height: width === 1600 ? 900 : 1024 });
      for (const scheme of ['light', 'dark']) {
        await page.emulateMedia({ colorScheme: scheme, reducedMotion: 'reduce' });
        for (const mode of ['shop', 'greenhouse', 'nursery']) {
          await page.evaluate(mode => {
            const shop = document.querySelector('#farm-shop'); shop.hidden = mode === 'nursery';
            shop.dataset.supplies = String(mode === 'greenhouse');
            document.querySelector('#shop-heading').textContent = mode === 'greenhouse' ? 'Seed catalogue' : 'Farm shop';
            document.querySelector('#shop-edit').hidden = mode === 'greenhouse';
            document.querySelector('#next-strain').hidden = mode === 'greenhouse';
            document.querySelector('#farm-nursery').hidden = mode !== 'nursery';
          }, mode);
          const selector = mode === 'nursery' ? '#farm-nursery' : '#farm-shop';
          const panel = page.locator(selector);
          const bounds = await panel.boundingBox();
          if (mode === 'greenhouse') {
            assert.equal(await page.locator('#shop-supplies').evaluate(el => getComputedStyle(el).gridTemplateColumns.split(' ').length), 2);
            assert(!(await page.locator('#next-strain').isVisible()));
          }
          assert(bounds && bounds.x >= -1 && bounds.x + bounds.width <= width + 1, `${mode} overflows at ${width}`);
          assert(await panel.evaluate(el => el.scrollWidth <= el.clientWidth + 1), `${mode} content overflows at ${width}`);
          const buttons = panel.locator('button:visible');
          for (let i = 0; i < await buttons.count(); i++) {
            const box = await buttons.nth(i).boundingBox();
            assert(box.width >= 44 && box.height >= 44, `${mode} target too small: ${await buttons.nth(i).getAttribute('id')}`);
          }
          if (scheme === 'light') await page.screenshot({ path: path.join(output, `${mode}-${width}.png`) });
        }
      }
    }
    await page.locator('#nursery-tend').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'forage');
    await page.locator('#nursery-tend').focus();
    await page.locator('#farm-ui').evaluate(el => el.dataset.command = '');
    await page.keyboard.press('Enter');
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'forage');
    assert(await page.locator('#nursery-tend').evaluate(el => el === document.activeElement));
    await page.locator('.nursery-customise summary').click();
    await page.locator('#nursery-roof').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'nursery-roof');
    await page.evaluate(() => {
      document.querySelector('#nursery-tend').disabled = true;
      document.querySelector('#nursery-tend').textContent = 'Sprouting overnight';
      document.querySelector('#farm-ui').dataset.command = '';
    });
    assert(await page.locator('#nursery-tend').isDisabled());
    await page.evaluate(() => {
      document.querySelector('#farm-nursery').hidden = true;
      document.querySelector('#farm-shop').hidden = false;
      document.querySelector('#farm-shop').dataset.supplies = 'true';
    });
    await page.locator('#buy-seed-0').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'buy-radish');
    await page.locator('#farm-shop').evaluate(el => el.dataset.supplies = 'false');
    await page.locator('#sell-products').click();
    assert.equal(await page.locator('#farm-ui').getAttribute('data-command'), 'sell-products');
    await page.evaluate(() => document.querySelector('#farm-shop').hidden = true);
    await page.locator('#open-store').click();
    const market = page.locator('#farm-store');
    await market.waitFor({ state: 'visible' });
    assert.equal(await market.getAttribute('data-view'), 'shop');
    assert.equal(await market.locator('.store-card .store-item-art').count(),
      await market.locator('.store-card').count());
    const atlasCells = await page.evaluate(async () => {
      const art = await fetch('assets/farm/store/items-atlas.json').then(response => response.json());
      const texture = new Image(); texture.src = `assets/farm/store/${art.image}`; await texture.decode();
      const canvas = document.createElement('canvas'); canvas.width = texture.width; canvas.height = texture.height;
      const context = canvas.getContext('2d'); context.drawImage(texture, 0, 0);
      return Array.from({ length: 64 }, (_, cell) => {
        const x = Math.round((cell % 8) * texture.width / 8), y = Math.round(Math.floor(cell / 8) * texture.height / 8);
        const width = Math.round((cell % 8 + 1) * texture.width / 8) - x;
        const height = Math.round((Math.floor(cell / 8) + 1) * texture.height / 8) - y;
        const pixels = context.getImageData(x, y, width, height).data;
        let painted = 0; for (let i = 3; i < pixels.length; i += 4) if (pixels[i] > 32) painted++;
        return painted;
      });
    });
    assert(atlasCells.slice(0, 55).every(painted => painted > 100), 'Every item must have artwork');
    assert(atlasCells.slice(55).every(painted => painted === 0), 'Nine spare cells must be empty');
    assert.equal(await market.locator('.store-card[aria-pressed=true] b').textContent(),
      await market.locator('.store-detail h3').textContent());
    assert(await market.locator('[data-key=buy]').isDisabled());
    for (const width of [390, 768, 1600]) {
      await page.setViewportSize({ width, height: width === 1600 ? 900 : 1024 });
      for (const scheme of ['light', 'dark']) {
        await page.emulateMedia({ colorScheme: scheme, reducedMotion: 'reduce' });
        for (const tab of ['shop', 'wardrobe', 'topup']) {
          await market.locator(`[data-key=tab-${tab}]`).click();
          const box = await market.boundingBox();
          assert(box.x >= 0 && box.x + box.width <= width + 1, `Marketplace overflows at ${width}`);
          assert(await market.evaluate(el => el.scrollWidth <= el.clientWidth + 1), `Marketplace content overflows at ${width}`);
          const targets = await market.locator('.store-tabs button, .store-purse button, .hud-close, .store-filters button').all();
          for (const target of targets) {
            const bounds = await target.boundingBox();
            assert(bounds && bounds.width >= 44 && bounds.height >= 44, `Marketplace target too small at ${width}`);
          }
          if (scheme === 'light') await page.screenshot({ path: path.join(output, `marketplace-${tab}-${width}.png`) });
        }
      }
    }
    await market.locator('[data-key=tab-wardrobe]').click();
    assert.equal(await market.locator('.store-detail h3').textContent(), 'Your wardrobe is empty');
    assert.equal(await market.locator('.store-filters').count(), 0);
    await market.locator('[data-key=browse]').click();
    assert.equal(await market.getAttribute('data-view'), 'shop');
    const second = market.locator('.store-card').nth(1);
    const secondName = await second.locator('b').textContent();
    await second.click();
    assert.equal(await market.locator('.store-detail h3').textContent(), secondName);
    await market.locator('[data-key=tab-shop]').focus();
    await page.keyboard.press('ArrowRight');
    assert.equal(await market.getAttribute('data-view'), 'wardrobe');
    await market.locator('[data-key=tab-topup]').click();
    await market.locator('.store-topup button.gold').last().click();
    await market.locator('[data-key=tab-shop]').click();
    await market.locator('[data-key=buy]').click();
    await market.locator('[data-key=tab-wardrobe]').click();
    assert.equal(await market.locator('.store-card').count(), 1);
    assert(await market.locator('[data-key=wear]').isEnabled());
    await market.locator('[data-key=wear]').click();
    assert.equal(await market.locator('.store-card .on').textContent(), 'Wearing');
    await market.locator('[data-key=tab-shop]').click();
    await market.locator('[data-key=slot-football]').click();
    assert.equal(await market.locator('.store-card').count(), 6);
    for (const nation of ['france', 'brazil', 'argentina']) {
      await market.locator(`[data-key=item-${nation}-kit]`).click();
      assert(await market.locator(`.store-detail img[src$="${nation}-kit.webp"]`).isVisible());
    }
    await page.screenshot({ path: path.join(output, 'marketplace-football-1600.png') });
    await market.locator('[data-key=tab-capsules]').click();
    assert.equal(await market.locator('.store-pitch h3').textContent(), 'Capsules');
    await page.screenshot({ path: path.join(output, 'marketplace-capsules-1600.png') });
    await page.keyboard.press('Escape');
    assert(!(await market.isVisible()));
    const fallback = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    await fallback.route('**/items-atlas-v1.webp', route => route.abort());
    await fallback.goto(`http://127.0.0.1:${server.address().port}/?dev`);
    await fallback.evaluate(() => {
      document.querySelector('#opening').hidden = true;
      const ui = document.querySelector('#farm-ui'); ui.hidden = false; ui.dataset.hud = 'paper';
    });
    await fallback.locator('#open-store').click();
    assert.equal(await fallback.locator('.store-card .store-item-art').count(), 0);
    assert(await fallback.locator('.store-card img').count() > 0, 'A missing atlas must fall back to clothing renders');
    await fallback.close();
    for (const name of ['shop', 'greenhouse', 'nursery', 'marketplace', 'player-badge']) {
      assert.equal(await page.evaluate(async name => {
        const img = new Image(); img.src = `assets/farm/ui/generated/market/${name}.webp`;
        await img.decode();
        const canvas = document.createElement('canvas'); canvas.width = img.width; canvas.height = img.height;
        const ctx = canvas.getContext('2d'); ctx.drawImage(img, 0, 0);
        return ctx.getImageData(0, 0, 1, 1).data[3];
      }, name), 0, `${name} backdrop must be transparent`);
    }
    assert.deepEqual(errors, []);
    console.log('Market HUD passed: 3 widths, both themes, commands, marketplace purchase/wardrobe flow, keyboard, empty/disabled states and asset transparency. Renderer stubbed.');
  } finally {
    if (browser) await browser.close();
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
