// World file tools. From the project root:
//   node scripts/world.mjs validate <world.json>
//   node scripts/world.mjs list-assets
//   node scripts/world.mjs new <world.json> [name] [columns rows]
//   node scripts/world.mjs apply <world.json> <ops.json|-> [--out other.json]   (ops: see web/workspace/world-ops.js)
//   node scripts/world.mjs show <world.json>              (text map)
//   node scripts/world.mjs render <world.json> <out.png>  (top-down picture)
//   node scripts/world.mjs validate-town <assets/farm/town.json>
//   node scripts/world.mjs export-town-assets   (rewrites web/workspace/town-assets.json for the Town Editor)
//   node scripts/world.mjs export-assets   (rewrites web/workspace/world-assets.json for the editor)
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { validateWorld } from '../web/workspace/world-schema.js';
import { validateTown } from '../web/workspace/town-schema.js';
import { createEditor, lawn } from '../web/workspace/world-edit.js';
import { applyOps } from '../web/workspace/world-ops.js';
import { render, show } from './world-view.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

// The catalogue the game places outdoors: every e(...) or lit(...) row in src/farm/yard.rs,
// plus each flora model the rows do not already cover, plus the SDF kit.
export function listAssets() {
  const source = readFileSync(join(root, 'src/farm/yard.rs'), 'utf8');
  const assets = new Map();
  const row = /^\s+(?:e|lit)\("([a-z0-9-]+)",\s*"([^"]+)",\s*"([^"]+)",\s*([\d.]+),\s*(\d+),\s*(\d+)/gm;
  for (const [, id, model, name, scale, w, d] of source.matchAll(row)) {
    assets.set(id, { id, model, name, scale: Number(scale), w: Number(w), d: Number(d) });
  }
  const covered = new Set([...assets.values()].map(asset => asset.model));
  for (const file of readdirSync(join(root, 'assets/farm/flora'))) {
    const stem = basename(file, '.glb');
    if (file.endsWith('.glb') && !covered.has(`flora/${stem}`) && !assets.has(stem)) {
      assets.set(stem, { id: stem, model: `flora/${stem}`, name: stem.replaceAll('-', ' '), scale: 1, w: 1, d: 1 });
    }
  }
  // The SDF kit (scripts/sdf-kit.mjs) lists its own props.
  for (const asset of JSON.parse(readFileSync(join(root, 'assets/farm/sdf/kit.json'), 'utf8'))) assets.set(asset.id, asset);
  return assets;
}

const prettify = stem => stem.replaceAll('-', ' ').replace(/^./, c => c.toUpperCase());
const EXCLUDED = /^(reef|home|crops|plants|strains|catch)\/|^(farmer-|supplier|swordsman|joints)/;

// Every model the town can show, by its path under assets/farm without the extension: id, name, group.
export function townAssets() {
  const catalogue = JSON.parse(readFileSync(join(root, 'web/workspace/shop-catalog.json'), 'utf8'));
  const names = new Map();
  const hedgeFile = join(root, 'web/workspace/hedge-kit.json');
  const hedges = new Map((existsSync(hedgeFile) ? JSON.parse(readFileSync(hedgeFile, 'utf8')).assets : []).map(item => [item.model, item]));
  for (const [, id, name] of catalogue.shops) names.set(`upgrades/shop-${id}`, name);
  for (const [key, group, ...items] of catalogue.decor) items.forEach((item, i) => names.set(`upgrades/decor-${key}-${String(i + 1).padStart(2, '0')}`, `${group}: ${item}`));
  const found = [];
  const walk = folder => {
    for (const entry of readdirSync(join(root, 'assets/farm', folder), { withFileTypes: true })) {
      const path = folder ? `${folder}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith('.glb') && !EXCLUDED.test(path)) found.push(path.slice(0, -4));
    }
  };
  walk('');
  const group = id => id.startsWith('town/') ? 'Town buildings' : id.startsWith('upgrades/shop-') ? 'Shops' : id.startsWith('upgrades/decor-') ? 'Decor'
    : /^upgrades\/(boat|bow)-|^(sailboat|lantern-outrigger)$/.test(id) ? 'Boats' : id.startsWith('upgrades/') ? 'Structures'
    : id.startsWith('yard/') ? 'Yard' : id.startsWith('flora/') ? 'Flora' : id.startsWith('sdf/') ? 'SDF props' : id.startsWith('world/') ? 'World' : 'Farm';
  return found.sort().map(id => ({ id, name: hedges.get(id)?.name ?? names.get(id) ?? prettify(id.split('/').pop()), group: group(id), ...(hedges.has(id) ? { footprint: hedges.get(id).footprint, height: hedges.get(id).height, foliage_overhang: hedges.get(id).foliage_overhang, stack_height: hedges.get(id).stack_height, picture: `../assets/farm/ui/build/${hedges.get(id).key}.webp` } : {}) }));
}
export const townAssetsFile = join(root, 'web/workspace/town-assets.json');

export const assetsFile = join(root, 'web/workspace/world-assets.json');

const text = world => JSON.stringify(world).replace('"cells"', '\n"cells"').replace('"props"', '\n"props"').replace('"paths"', '\n"paths"') + '\n';

// Applies edit ops to a world file. Nothing is written unless every op and the result are valid.
// Returns the problems, or the new world.
export function applyFile(path, ops, out = path) {
  const world = JSON.parse(readFileSync(path, 'utf8'));
  const assets = listAssets();
  const before = validateWorld(world, new Set(assets.keys()));
  if (before.length) return { errors: [`${path} is not a valid world: ${before[0]}`] };
  const editor = createEditor(world);
  const errors = applyOps(editor, ops, assets);
  if (errors.length) return { errors };
  const result = editor.toWorld();
  const after = validateWorld(result, new Set(assets.keys()));
  if (after.length) return { errors: after };
  writeFileSync(out, text(result));
  return { world: result };
}

export function checkFile(path) {
  let world;
  try { world = JSON.parse(readFileSync(path, 'utf8')); } catch (error) { return [`file: ${error.message}`]; }
  return validateWorld(world, new Set(listAssets().keys()));
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [command, file] = process.argv.slice(2);
  if (command === 'validate' && file) {
    const errors = checkFile(file);
    if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
    console.log(`${file}: valid`);
  } else if (command === 'list-assets') {
    for (const a of listAssets().values()) console.log(`${a.id}\t${a.name}\t${a.w}x${a.d}\t${a.model}`);
  } else if (command === 'new' && file) {
    const [name = 'New world', columns = '13', rows = '9'] = process.argv.slice(4);
    if (existsSync(file)) { console.error(`${file} exists; edit it with apply`); process.exit(1); }
    writeFileSync(file, text(lawn(name, Number(columns), Number(rows))));
    console.log(`${file}: new ${columns}x${rows} lawn`);
  } else if (command === 'apply' && file && process.argv[4]) {
    const flag = process.argv.indexOf('--out');
    const out = flag > 0 ? process.argv[flag + 1] : file;
    let ops;
    try { ops = JSON.parse(readFileSync(process.argv[4] === '-' ? 0 : process.argv[4], 'utf8')); } catch (error) { console.error(`ops: ${error.message}`); process.exit(1); }
    const { errors, world } = applyFile(file, ops, out);
    if (errors) { console.error(errors.join('\n') + '\nNothing was written.'); process.exit(1); }
    console.log(`${out}: ${world.cells.length} cells, ${world.props.length} props, ${world.paths.length} lines`);
  } else if (command === 'show' && file) {
    console.log(show(JSON.parse(readFileSync(file, 'utf8'))));
  } else if (command === 'render' && file && process.argv[4]) {
    writeFileSync(process.argv[4], render(JSON.parse(readFileSync(file, 'utf8'))));
    console.log(`wrote ${process.argv[4]}`);
  } else if (command === 'export-town-assets') {
    writeFileSync(townAssetsFile, JSON.stringify(townAssets(), null, 1) + '\n');
    console.log(`wrote ${townAssetsFile}`);
  } else if (command === 'validate-town' && file) {
    let town;
    try { town = JSON.parse(readFileSync(file, 'utf8')); } catch (error) { console.error(`file: ${error.message}`); process.exit(1); }
    const errors = validateTown(town, new Set(townAssets().map(asset => asset.id)));
    if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
    console.log(`${file}: valid`);
  } else if (command === 'export-assets') {
    writeFileSync(assetsFile, JSON.stringify([...listAssets().values()], null, 1) + '\n');
    console.log(`wrote ${assetsFile}`);
  } else {
    console.error('usage: node scripts/world.mjs validate|show <world.json> | new <world.json> [name] [columns rows] | apply <world.json> <ops.json|-> [--out f] | render <world.json> <out.png> | list-assets | export-assets | export-town-assets | validate-town <town.json>');
    process.exit(2);
  }
}
