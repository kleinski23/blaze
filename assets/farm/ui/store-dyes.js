// Pictures of dyed clothes. scripts/render-store.py --dyes makes a strip of squares for each item:
// the farmer with the item's areas black, then each area alone in white. Light adds up, so the
// first square plus every area times its colour is the picture in those colours. A print gives an
// area two colours: <item>-print.webp says which point of the print lies at each point of the cloth.

const linear = Float32Array.from({ length: 256 }, (_, i) => {
  const c = i / 255;
  return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4;
});
const shown = c => 255 * (c <= .0031308 ? c * 12.92 : 1.055 * Math.min(c, 1) ** (1 / 2.4) - .055);
const parse = code => [1, 3, 5].map(at => linear[Number.parseInt(code.slice(at, at + 2), 16)]);

/** Fetched, not only named, so that a refused file is asked for again. */
async function picture(src) {
  const answer = await fetch(src);
  if (!answer.ok) throw new Error(`${src}: ${answer.status}`);
  const image = new Image();
  image.src = URL.createObjectURL(await answer.blob());
  await image.decode().finally(() => URL.revokeObjectURL(image.src));
  return image;
}

async function pixels(src) {
  const image = await picture(src);
  const canvas = Object.assign(document.createElement('canvas'), { width: image.naturalWidth, height: image.naturalHeight });
  const brush = canvas.getContext('2d', { willReadFrequently: true });
  brush.drawImage(image, 0, 0);
  return brush.getImageData(0, 0, canvas.width, canvas.height);
}

/** One repeat of a print, small enough that a picture this size does not sparkle. */
const REPEAT = 64;
async function repeat(src) {
  const image = await picture(src);
  const canvas = Object.assign(document.createElement('canvas'), { width: REPEAT, height: REPEAT });
  const brush = canvas.getContext('2d', { willReadFrequently: true });
  brush.imageSmoothingQuality = 'high';
  brush.drawImage(image, 0, 0, REPEAT, REPEAT);
  const { data } = brush.getImageData(0, 0, REPEAT, REPEAT);
  return Float32Array.from({ length: REPEAT * REPEAT }, (_, i) => data[i * 4] / 255);
}

/** Dyed pictures from the files under `art`. `ready` runs when one that was asked for can be drawn. */
export function dyedPictures(art, designs, ready) {
  const layers = new Map();
  const made = new Map();

  /** What `make` gives for this key, or null until it is there. */
  function load(key, id, make) {
    if (!layers.has(key)) {
      layers.set(key, null);
      make().then(got => {
        layers.set(key, got);
        ready(id);
      }).catch(error => console.warn(`${id} is shown in its first colours.`, error));
    }
    return layers.get(key);
  }

  function draw([plain, strip], paints, prints, map) {
    const { width, height } = plain;
    const picture = new ImageData(width, height);
    const colors = paints.map(parse);
    const inks = prints.map(put => put && { tile: put.tile, color: parse(put.color) });
    const share = inks.map(() => 0);
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const to = (y * width + x) * 4;
        const alpha = plain.data[to + 3];
        if (!alpha) continue;
        if (map) {
          const at = (y * map.width + x) * 4;
          // Blue marks cloth that takes a print.
          const on = map.data[at + 2] > 127;
          const tile = Math.min(map.data[at] / 256 * REPEAT | 0, REPEAT - 1) + (REPEAT - 1 - (map.data[at + 1] / 256 * REPEAT | 0)) * REPEAT;
          for (let k = 0; k < inks.length; k++) share[k] = on && inks[k] ? inks[k].tile[tile] : 0;
        }
        for (let c = 0; c < 3; c++) {
          let light = linear[strip.data[(y * strip.width + x) * 4 + c]];
          for (let k = 0; k < colors.length; k++) {
            const dye = share[k] ? colors[k][c] + (inks[k].color[c] - colors[k][c]) * share[k] : colors[k][c];
            light += linear[strip.data[(y * strip.width + x + (k + 1) * width) * 4 + c]] * dye;
          }
          // The strip lies on black, so a soft edge is already darkened there.
          picture.data[to + c] = shown(light * 255 / alpha);
        }
        picture.data[to + 3] = alpha;
      }
    }
    const canvas = Object.assign(document.createElement('canvas'), { width, height });
    canvas.getContext('2d').putImageData(picture, 0, 0);
    return canvas.toDataURL();
  }

  /** The picture of an item in these colours and prints, or null while its layers load.
   * `file` is the item's id, with the design it is upgraded to. */
  return (item, colors, prints = {}, file = item.id) => {
    const areas = Object.keys(item.areas);
    const paints = areas.map(area => colors[area]);
    const puts = areas.map(area => prints[area]);
    const key = `${file} ${paints} ${puts.map(put => put ? put.print + put.color : '')}`;
    if (made.has(key)) return made.get(key);
    let found = load(file, item.id, () => Promise.all([pixels(`${art}${file}.webp`), pixels(`${art}${file}-dye.webp`)]));
    let map = null;
    if (puts.some(Boolean)) {
      // A design that only glows lies on the print as the first one does.
      const laid = item.upgrades?.some((more, i) => more.parts && file.endsWith(designs[i + 1])) ? file : item.id;
      map = load(`${laid} print`, item.id, () => pixels(`${art}${laid}-print.webp`));
      if (!map) found = null;
      for (const put of puts.filter(Boolean)) {
        if (!load(`print ${put.print}`, item.id, () => repeat(`${art}prints/${put.print}.png`))) found = null;
      }
    }
    if (!found) return null;
    if (made.size >= 60) made.delete(made.keys().next().value);
    made.set(key, draw(found, paints, puts.map(put => put && { color: put.color, tile: layers.get(`print ${put.print}`) }), map));
    return made.get(key);
  };
}
