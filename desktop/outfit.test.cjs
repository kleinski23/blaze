const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { saveOutfit } = require('./outfit.cjs');

test('writes the picked parts for the game and rejects anything else', async t => {
  const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'outfit-'));
  t.after(() => fs.rm(folder, { recursive: true, force: true }));
  await saveOutfit({ Shorts: true, Cargos: false }, folder);
  await assert.rejects(saveOutfit({ '../x': true }, folder));
  await assert.rejects(saveOutfit({ Shorts: 'yes' }, folder));
  const saved = JSON.parse(await fs.readFile(path.join(folder, 'outfit.json'), 'utf8'));
  assert.deepStrictEqual(saved, { Shorts: true, Cargos: false });
});
