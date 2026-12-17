const files = require('node:fs/promises');
const path = require('node:path');

// The native game reads this file; keep the folder in step with src/farm/save.rs.
function outfitFolder(env = process.env) {
  const data = env.LOCALAPPDATA || env.XDG_DATA_HOME ||
    (env.HOME && path.join(env.HOME, '.local/share'));
  if (!data) throw new Error('The local application data folder is unavailable.');
  return path.join(data, 'BevyHorde');
}

async function saveOutfit(parts, folder = outfitFolder()) {
  const entries = Object.entries(parts ?? {});
  if (!entries.length || entries.length > 64 ||
      !entries.every(([name, worn]) => /^\w{1,32}$/.test(name) && typeof worn === 'boolean')) {
    throw new Error('The outfit is not a list of character parts.');
  }
  await files.mkdir(folder, { recursive: true });
  const target = path.join(folder, 'outfit.json');
  await files.writeFile(target + '.tmp', JSON.stringify(Object.fromEntries(entries)));
  await files.rename(target + '.tmp', target);
}

module.exports = { saveOutfit };
