import { readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
export function assetInventory() {
  const files = [];
  const walk = folder => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      // The Town editor's undo copy stays on the machine that published.
      if (entry.name === 'town.previous.json') continue;
      if (entry.isDirectory()) walk(path);
      else files.push(relative(root, path).replaceAll('\\', '/'));
    }
  };
  walk(join(root, 'assets'));
  return files.sort();
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const files = assetInventory();
  writeFileSync(join(root, 'web/workspace/asset-inventory.json'), JSON.stringify(files) + '\n');
  console.log(`Indexed ${files.length} asset files`);
}
