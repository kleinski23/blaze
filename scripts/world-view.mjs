// Text and picture views of a world, for agents that cannot open the editor.
import { deflateSync } from 'node:zlib';
import { cellAt, center, ROW, WIDTH } from '../web/workspace/world-edit.js';

const GROUND_CHAR = { grass: 'g', dirt: 'd', sand: 's', cobble: 'c', water: '~' };
const GROUND_RGB = { grass: [127, 154, 82], dirt: [169, 139, 98], sand: [211, 189, 140], cobble: [141, 139, 131], water: [77, 125, 120] };
const TRAIL_RGB = [184, 153, 106];
const symbol = i => 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'[i] ?? '?';
const key = (column, row) => `${column},${row}`;

function index(world) {
  const cells = new Map(world.cells.map(([column, row, ground, height]) => [key(column, row), { column, row, ground, height }]));
  const trail = new Set();
  const lines = new Map();
  for (const line of world.paths) {
    for (const [column, row] of line.points) {
      if (line.kind === 'path') trail.add(key(column, row));
      else lines.set(key(column, row), line.kind);
    }
  }
  const props = new Map(world.props.map(prop => [key(prop.column, prop.row), prop]));
  return { cells, trail, lines, props };
}

// One two-character cell: ground, then what stands on it. Odd rows sit half a cell east.
export function show(world) {
  const { cells, trail, lines, props } = index(world);
  if (!cells.size) return `${world.name}: no ground yet`;
  const ids = [...new Set(world.props.map(prop => prop.id))].sort();
  const columns = [...cells.values()].map(c => c.column);
  const rows = [...cells.values()].map(c => c.row);
  const [c0, c1, r0, r1] = [Math.min(...columns), Math.max(...columns), Math.min(...rows), Math.max(...rows)];
  const out = [`${world.name}: ${cells.size} cells, ${world.props.length} props, ${world.paths.length} lines. Columns ${c0} to ${c1}, rows ${r0} to ${r1}.`];
  out.push('ground: g grass, d dirt, s sand, c cobble, ~ water. then: letter prop, | fence, h hedge, : path, digit height');
  const gutter = String(Math.min(r0, -r1)).length + 2;
  out.push(' '.repeat(gutter + 1) + Array.from({ length: c1 - c0 + 1 }, (_, i) => String(((c0 + i) % 10 + 10) % 10).padStart(2)).join(''));
  for (let row = r0; row <= r1; row++) {
    let text = String(row).padStart(gutter) + ' ' + (((row % 2) + 2) % 2 ? ' ' : '');
    for (let column = c0; column <= c1; column++) {
      const cell = cells.get(key(column, row));
      if (!cell) { text += '  '; continue; }
      const at = key(column, row);
      const prop = props.get(at);
      const over = prop ? symbol(ids.indexOf(prop.id)) : lines.get(at) === 'fence' ? '|' : lines.get(at) === 'hedge' ? 'h' : trail.has(at) ? ':' : cell.height > 0 ? String(Math.min(cell.height, 9)) : ' ';
      text += GROUND_CHAR[cell.ground] + over;
    }
    out.push(text.trimEnd());
  }
  out.push('rows run north to south; each odd row sits half a cell east of the even rows. props: ' + (ids.map((id, i) => `${symbol(i)} ${id}`).join(', ') || 'none'));
  return out.join('\n');
}

const crcTable = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
function crc(buffer) { let c = 0xffffffff; for (const byte of buffer) c = crcTable[(c ^ byte) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chunk(type, data) {
  const out = Buffer.alloc(12 + data.length);
  out.writeUInt32BE(data.length, 0);
  out.write(type, 4, 'ascii');
  data.copy(out, 8);
  out.writeUInt32BE(crc(out.subarray(4, 8 + data.length)), 8 + data.length);
  return out;
}
function png(width, height, rgb) {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0); header.writeUInt32BE(height, 4);
  header[8] = 8; header[9] = 2;
  const raw = Buffer.alloc((width * 3 + 1) * height);
  for (let y = 0; y < height; y++) rgb.copy(raw, y * (width * 3 + 1) + 1, y * width * 3, (y + 1) * width * 3);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', header), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]);
}

const hue = id => { let h = 0; for (const ch of id) h = (h * 31 + ch.charCodeAt(0)) >>> 0; return [90 + (h % 130), 60 + ((h >> 8) % 140), 60 + ((h >> 16) % 140)]; };

// A top-down picture, `scale` pixels to a metre. Props are coloured dots, fences brown rails,
// hedges dark green bands, paths ochre cells, higher ground lighter.
export function render(world, scale = 48) {
  const { cells, trail, lines, props } = index(world);
  const spots = [...cells.values()].map(cell => center(cell.column, cell.row));
  if (!spots.length) throw new Error('the world has no ground to draw');
  const pad = WIDTH;
  const x0 = Math.min(...spots.map(s => s[0])) - pad, x1 = Math.max(...spots.map(s => s[0])) + pad;
  const z0 = Math.min(...spots.map(s => s[1])) - pad, z1 = Math.max(...spots.map(s => s[1])) + pad;
  const width = Math.ceil((x1 - x0) * scale), height = Math.ceil((z1 - z0) * scale);
  const pixels = Buffer.alloc(width * height * 3, 16);
  const put = (px, py, [r, g, b]) => { if (px >= 0 && py >= 0 && px < width && py < height) { const i = (py * width + px) * 3; pixels[i] = r; pixels[i + 1] = g; pixels[i + 2] = b; } };
  for (let py = 0; py < height; py++) {
    for (let px = 0; px < width; px++) {
      const [x, z] = [x0 + (px + 0.5) / scale, z0 + (py + 0.5) / scale];
      const [column, row] = cellAt(x, z);
      const cell = cells.get(key(column, row));
      const [cx, cz] = center(column, row);
      if (!cell || Math.hypot(x - cx, z - cz) > WIDTH * 0.5) continue;
      let color = trail.has(key(column, row)) && cell.ground !== 'water' ? TRAIL_RGB : GROUND_RGB[cell.ground];
      if (cell.ground !== 'water') color = color.map(v => Math.min(255, v + cell.height * 6));
      put(px, py, color);
    }
  }
  const disc = (x, z, radius, color) => {
    const [px, py] = [(x - x0) * scale, (z - z0) * scale];
    for (let dy = -radius; dy <= radius; dy++) for (let dx = -radius; dx <= radius; dx++) if (dx * dx + dy * dy <= radius * radius) put(Math.round(px + dx), Math.round(py + dy), color);
  };
  for (const line of world.paths) {
    if (line.kind === 'path') continue;
    const [radius, color] = line.kind === 'fence' ? [Math.max(1, scale / 24), [92, 60, 34]] : [Math.max(2, scale / 7), [48, 84, 44]];
    line.points.slice(1).forEach((point, i) => {
      const [a, b] = [center(...line.points[i]), center(...point)];
      const steps = Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) * scale);
      for (let s = 0; s <= steps; s++) disc(a[0] + (b[0] - a[0]) * s / steps, a[1] + (b[1] - a[1]) * s / steps, Math.round(radius), color);
    });
  }
  for (const prop of props.values()) {
    const [x, z] = center(prop.column, prop.row);
    disc(x, z, Math.max(3, Math.round(scale / 6)), [20, 20, 20]);
    disc(x, z, Math.max(2, Math.round(scale / 6) - 1), hue(prop.id));
  }
  return png(width, height, pixels);
}
