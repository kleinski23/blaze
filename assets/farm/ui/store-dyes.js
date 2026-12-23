// Pictures of dyed clothes. scripts/render-store.py --dyes makes a strip of squares for each item:
// the farmer with the item's areas black, then each area alone in white. Light adds up, so the
// first square plus every area times its colour is the picture in those colours.

const linear = Float32Array.from({ length: 256 }, (_, i) => {
  const c = i / 255;
  return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4;
});
const shown = c => 255 * (c <= .0031308 ? c * 12.92 : 1.055 * Math.min(c, 1) ** (1 / 2.4) - .055);
const parse = code => [1, 3, 5].map(at => linear[Number.parseInt(code.slice(at, at + 2), 16)]);

async function pixels(src) {
  const image = new Image();
  image.src = src;
  await image.decode();
  const canvas = Object.assign(document.createElement('canvas'), { width: image.naturalWidth, height: image.naturalHeight });
  const brush = canvas.getContext('2d', { willReadFrequently: true });
  brush.drawImage(image, 0, 0);
  return brush.getImageData(0, 0, canvas.width, canvas.height);
}

/** Dyed pictures from the files under `art`. `ready` runs when one that was asked for can be drawn. */
export function dyedPictures(art, ready) {
  const layers = new Map();
  const made = new Map();

  function load(id) {
    if (layers.has(id)) return;
    layers.set(id, null);
    Promise.all([pixels(`${art}${id}.webp`), pixels(`${art}${id}-dye.webp`)]).then(([plain, strip]) => {
      layers.set(id, { plain, strip });
      ready(id);
    }).catch(error => console.warn(`${id} is shown in its first colours.`, error));
  }

  function draw({ plain, strip }, paints) {
    const { width, height } = plain;
    const picture = new ImageData(width, height);
    const colors = paints.map(parse);
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const to = (y * width + x) * 4;
        const alpha = plain.data[to + 3];
        if (!alpha) continue;
        for (let c = 0; c < 3; c++) {
          let light = linear[strip.data[(y * strip.width + x) * 4 + c]];
          for (let k = 0; k < colors.length; k++) light += linear[strip.data[(y * strip.width + x + (k + 1) * width) * 4 + c]] * colors[k][c];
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

  /** The picture of an item in these colours, or null while its layers load. */
  return (item, colors) => {
    const paints = Object.keys(item.areas).map(area => colors[area]);
    const key = `${item.id} ${paints}`;
    if (made.has(key)) return made.get(key);
    const found = layers.get(item.id);
    if (!found) {
      load(item.id);
      return null;
    }
    if (made.size >= 60) made.delete(made.keys().next().value);
    made.set(key, draw(found, paints));
    return made.get(key);
  };
}
