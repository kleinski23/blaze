// Puts a small copy beside each model and beside the game itself, for players to download.
//
//     node scripts/pack-web.mjs target/web
//
// GitHub Pages sends .glb and .wasm files as large as they are. This writes NAME.gz next to each
// and marks index.html `data-packed`, which tells retry.js to fetch those and unpack them. The
// originals stay for the editor, and for browsers that cannot unpack. The copies of models are also
// rounded to what can be seen, because gzip does badly on the last digits.
//
// It also takes the master sheets under assets/farm/ui that nothing shows out of the site.
import { readFile, readdir, rm, writeFile } from 'node:fs/promises';
import { availableParallelism } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import zlib from 'node:zlib';

const FLOAT = 5126;
const WIDTH = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4 };
const STEPS = { NORMAL: 2 ** -9, TANGENT: 2 ** -9, COLOR_0: 2 ** -10, TEXCOORD_0: 2 ** -14 };

/** The same GLB with its vertex numbers rounded. Its layout and length do not change. */
export function lighten(data) {
  if (data.toString('latin1', 0, 4) !== 'glTF') throw new Error('not a GLB');
  const length = data.readUInt32LE(12);
  const gltf = JSON.parse(data.toString('utf8', 20, 20 + length));
  const start = 28 + length;
  const out = Buffer.from(data);
  const done = new Set();
  for (const { attributes } of (gltf.meshes ?? []).flatMap(mesh => mesh.primitives)) {
    for (const [name, index] of Object.entries(attributes)) {
      const accessor = gltf.accessors[index];
      if (done.has(index) || accessor.componentType !== FLOAT || accessor.bufferView === undefined || accessor.sparse) continue;
      done.add(index);
      const step = name === 'POSITION' ? placeStep(accessor) : STEPS[name];
      if (!step) continue;
      const view = gltf.bufferViews[accessor.bufferView];
      const wide = WIDTH[accessor.type];
      const stride = view.byteStride ?? wide * 4;
      const first = start + (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
      for (let i = 0; i < accessor.count; i++) {
        for (let at = first + i * stride, end = at + wide * 4; at < end; at += 4) {
          // Adding 0 turns -0 into 0.
          out.writeFloatLE(Math.round(out.readFloatLE(at) / step) * step + 0, at);
        }
      }
    }
  }
  return out;
}

/** A 32,768th of the piece or finer, and at most 0.06 mm in a model made in metres. */
function placeStep({ min, max }) {
  const size = Math.max(...(max ?? []).map((high, axis) => high - min[axis]));
  return size > 0 ? Math.min(2 ** -14, 2 ** Math.floor(Math.log2(size / 2 ** 15))) : 0;
}

/** index.html, telling retry.js that the small copies are there. */
export function marked(page) {
  if (page.includes('data-packed')) return page;
  if (!page.includes('<html lang="en">')) throw new Error('index.html has no <html lang="en"> to mark');
  return page.replace('<html lang="en">', '<html lang="en" data-packed>');
}

/** The pictures under ui/ that no code names. Names there are written out in full, never put together. */
export function unused(names, code) {
  return names.filter(name => /^assets[\\/]farm[\\/]ui[\\/].*\.png$/.test(name) && !code.some(text => text.includes(path.basename(name.replaceAll('\\', '/')))));
}

async function pack(site) {
  const all = await readdir(site, { recursive: true });
  const names = all.filter(name => /^(assets\b.*\.glb|pkg(-gpu)?[\\/].*\.wasm)$/.test(name));
  if (!names.some(name => name.endsWith('.wasm'))) throw new Error(`${site} has no built game in it`);
  const gzip = promisify(zlib.gzip);
  let before = 0, after = 0;
  const queue = [...names];
  await Promise.all(Array.from({ length: availableParallelism() }, async () => {
    for (let name; (name = queue.pop());) {
      const file = path.join(site, name);
      const data = await readFile(file);
      const small = await gzip(name.endsWith('.glb') ? lighten(data) : data, { level: 9 });
      await writeFile(`${file}.gz`, small);
      before += data.length;
      after += small.length;
    }
  }));
  const code = await Promise.all(all.filter(name => /\.(html|css|js|wasm)$/.test(name)).map(name => readFile(path.join(site, name), 'latin1')));
  const extra = unused(all, code);
  for (const name of extra) await rm(path.join(site, name));
  const page = path.join(site, 'index.html');
  await writeFile(page, marked(await readFile(page, 'utf8')));
  console.log(`Packed ${names.length} files: ${(before / 1e6).toFixed(0)} MB to ${(after / 1e6).toFixed(0)} MB. Left out ${extra.length} unused pictures.`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (!process.argv[2]) throw new Error('usage: node scripts/pack-web.mjs SITE');
  await pack(process.argv[2]);
}
