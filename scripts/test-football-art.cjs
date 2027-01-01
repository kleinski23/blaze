// Exercise the real football markup and assets; only the Wasm simulation is stubbed.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target/hud-review');
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.webp': 'image/webp' };

(async () => {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://localhost');
    if (url.pathname === '/pkg/bevy_horde.js') {
      res.writeHead(200, { 'Content-Type': 'text/javascript' });
      res.end('export default async function() {}');
      return;
    }
    const file = path.resolve(root, '.' + (url.pathname === '/' ? '/web/index.html' : decodeURIComponent(url.pathname)));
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
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(`http://127.0.0.1:${server.address().port}/?dev`);
    const assets = await page.evaluate(async () => {
      const base = 'assets/farm/football/';
      const manifest = await (await fetch(base + 'art.json')).json();
      const names = [...manifest.clubs.map(c => `crest-${c}.png`), 'sponsor-boards.png',
        ...manifest.actions.map(c => `art/${c}.png`), ...manifest.management.map(c => `art/${c}.png`),
        ...manifest.hud.map(c => `art/${c}.png`), ...manifest.badgeSheets.map(s => s.image)];
      for (const name of names) {
        const image = new Image(); image.src = base + name; await image.decode();
        if (name.startsWith('crest-') && (image.width !== 256 || image.height !== 256)) throw new Error(name);
        if (name === 'sponsor-boards.png' && image.width / image.height !== 12) throw new Error('Sponsor ratio');
      }
      document.querySelector('#opening').hidden = true;
      document.querySelector('#farm-ui').hidden = true;
      document.querySelector('#football-ui').hidden = false;
      document.querySelector('#football-ui').dataset.doing = 'paused';
      document.querySelector('#fb-card').hidden = false;
      document.querySelector('#fb-clubs').hidden = false;
      document.querySelector('#fb-club-town').setAttribute('aria-checked', 'true');
      document.querySelector('#fb-club-summit').setAttribute('aria-disabled', 'true');
      return { count: names.length, cells: manifest.badgeSheets.reduce((n, s) => n + s.rows * s.columns, 0) };
    });
    assert.equal(assets.cells, 180);
    fs.mkdirSync(output, { recursive: true });
    for (const width of [390, 768, 1440]) {
      await page.setViewportSize({ width, height: width === 1440 ? 900 : 1024 });
      for (const club of ['town', 'harbour', 'foundry', 'summit']) {
        const badge = page.locator(`#fb-club-${club} .fb-crest`);
        const box = await badge.boundingBox();
        assert.ok(box && Math.abs(box.width - box.height) < 1, `${club} crest distorted at ${width}`);
        const button = await page.locator(`#fb-club-${club}`).boundingBox();
        assert.ok(button.height >= 44 && button.width >= 44, 'Club touch target');
      }
      const card = await page.locator('.fb-front').boundingBox();
      assert.ok(card.x >= -1 && card.x + card.width <= width + 1, 'Card overflows');
      await page.screenshot({ path: path.join(output, `football-art-card-${width}.png`) });
      await page.evaluate(() => {
        document.querySelector('#fb-card').hidden = true;
        const ui = document.querySelector('#football-ui');
        ui.dataset.doing = 'ball'; ui.setAttribute('data-touch', '');
        const lead = document.querySelector('#fb-lead');
        lead.hidden = false; lead.textContent = 'Kaia'; lead.style.left = '45%'; lead.style.top = '45%';
      });
      const score = await page.locator('.fb-bug').boundingBox();
      assert.ok(score.width <= width && score.height <= 36, 'Scoreboard no longer compact');
      await page.screenshot({ path: path.join(output, `football-art-hud-${width}.png`) });
      await page.evaluate(() => {
        document.querySelector('#fb-card').hidden = false;
        document.querySelector('#football-ui').dataset.doing = 'paused';
      });
    }
    assert.deepEqual(errors, []);
    console.log(`Football art: ${assets.count} images decoded, 180 badge parts, three viewport layouts passed.`);
  } finally {
    if (browser) await browser.close();
    await new Promise(resolve => server.close(resolve));
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
