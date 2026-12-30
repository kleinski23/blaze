const files = require('node:fs/promises');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const root = path.join(__dirname, '..');

async function check(town, folder) {
  const { validateTown } = await import(pathToFileURL(path.join(folder, 'web/workspace/town-schema.js')).href);
  const assets = JSON.parse(await files.readFile(path.join(folder, 'web/workspace/town-assets.json'), 'utf8'));
  const problems = validateTown(town, new Set(assets.map(asset => asset.id)));
  if (problems.length) throw new Error(problems[0]);
}

async function write(town, target) {
  await files.writeFile(`${target}.tmp`, `${JSON.stringify(town, null, 1)}\n`);
  await files.rename(`${target}.tmp`, target);
  return target;
}

// Writes the edited town over assets/farm/town.json, keeping the one it replaces beside it.
async function publishTown(town, folder = root) {
  await check(town, folder);
  const target = path.join(folder, 'assets/farm/town.json');
  await files.copyFile(target, path.join(folder, 'assets/farm/town.previous.json')).catch(() => {});
  return write(town, target);
}

// Writes the edited town to the native game's own file, which it reads when it starts.
async function keepTown(town, target) {
  await check(town, root);
  return write(town, target);
}

module.exports = { keepTown, publishTown };
