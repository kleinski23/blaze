// The files behind the Town editor's page, straight from the source folders.
const path = require('node:path');

const root = path.join(__dirname, '..');
const three = path.join(__dirname, 'node_modules/three');
const folders = [
  ['/workspace/vendor/three/addons/', path.join(three, 'examples/jsm')],
  ['/workspace/vendor/three/', path.join(three, 'build')],
  ['/workspace/', path.join(root, 'web/workspace')],
  ['/assets/', path.join(root, 'assets')],
];

/** The file for a page address, or undefined when nothing outside those folders may be read. */
function servedFile(address) {
  let clean;
  try { clean = decodeURIComponent(address); } catch { return undefined; }
  if (clean === '/workspace/') clean = '/workspace/index.html';
  const match = folders.find(([prefix]) => clean.startsWith(prefix));
  if (!match) return undefined;
  const [prefix, folder] = match;
  const file = path.resolve(folder, clean.slice(prefix.length));
  return file.startsWith(folder + path.sep) ? file : undefined;
}

module.exports = { servedFile };
