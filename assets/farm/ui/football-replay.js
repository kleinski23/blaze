// The way into the goal once more, one of two. A camcorder on a bench with its screen folded out: the
// view turns to face it and comes in until it is the whole window. Or an old television on the
// referee's table: the view goes back from the match on it, and comes in again and stays.
// `scripts/render-football-camcorder.py` and `render-football-tv.py` make the pictures and say where
// the screen is in each.

// As long as the tape runs back for: REWIND in src/football/replay.rs.
const TURN = 2400;
// How many pictures are kept ready ahead of the one that shows.
const AHEAD = 8;
// What the pictures of each are called, and where the player's choice is kept.
const WAYS = { camcorder: "turn", tv: "tv" };
const CHOICE = "football-replay";

const smooth = (share) => { const at = Math.min(Math.max(share, 0), 1); return at * at * (3 - 2 * at); };
const mix = (from, to, share) => from.map((value, index) => value + (to[index] - value) * share);

/** The pictures of one kind of window, as they are packed: a header with its length, then each. */
async function unpack(url) {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  const bytes = await answer.arrayBuffer();
  const long = new DataView(bytes).getUint32(0, true);
  const { lengths, ...rest } = JSON.parse(new TextDecoder().decode(new Uint8Array(bytes, 4, long)));
  let from = 4 + long;
  const blobs = lengths.map((length) => new Blob([bytes.slice(from, from += length)], { type: "image/webp" }));
  return { ...rest, blobs };
}

/** What takes the corners of a unit square, from its top left and round, to four points. */
function onto([x0, y0, x1, y1, x2, y2, x3, y3]) {
  const [dx1, dx2, dx3] = [x1 - x2, x3 - x2, x0 - x1 + x2 - x3];
  const [dy1, dy2, dy3] = [y1 - y2, y3 - y2, y0 - y1 + y2 - y3];
  const under = dx1 * dy2 - dx2 * dy1;
  const g = (dx3 * dy2 - dx2 * dy3) / under;
  const h = (dx1 * dy3 - dx3 * dy1) / under;
  return [x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h, 1];
}

/** Lays something as large as the window on a part of the screen: `left, top, width, height`. `round`
 * is how far in the corners of the screen begin to turn, across and down. */
function lay(element, [a, b, c, d, e, f, g, h, i], [left, top, wide, high], width, height, round = [0, 0]) {
  const [x, y] = [wide / width, high / height];
  const row = (p, q, r) => [p * x, q * y, p * left + q * top + r];
  const [first, second, third] = [row(a, b, c), row(d, e, f), row(g, h, i)];
  const column = (index) => [first[index], second[index], 0, third[index]];
  element.style.transform = `matrix3d(${[...column(0), ...column(1), 0, 0, 1, 0, ...column(2)].join(",")})`;
  // None of it past the edges of the screen.
  const past = (over, by, full) => `${Math.max(0, (over / by) * full).toFixed(1)}px`;
  element.style.clipPath = `inset(${past(-top, high, height)} ${past(left + wide - 1, wide, width)} ${past(top + high - 1, high, height)} ${past(-left, wide, width)} round ${past(round[0], wide, width)} / ${past(round[1], high, height)})`;
}

/** A picture of snow, for `--snow`. A filter in the style sheet stops everything the first time. */
function snow(cam) {
  const made = document.createElement("canvas");
  [made.width, made.height] = [320, 240];
  const pen = made.getContext("2d");
  const picture = pen.createImageData(made.width, made.height);
  for (let at = 0; at < picture.data.length; at += 4) {
    // In short dashes, as a tape has it.
    const grey = at % 8 ? picture.data[at - 4] : 40 + Math.random() ** 1.3 * 215;
    picture.data.set([grey, grey, grey, 255], at);
  }
  pen.putImageData(picture, 0, 0);
  cam.style.setProperty("--snow", `url(${made.toDataURL()})`);
}

export function setupFootballReplay(football, field, choice) {
  const cam = football.querySelector("#fb-cam");
  const tube = cam.querySelector(".fb-tube");
  const bench = document.createElement("canvas");
  bench.className = "fb-bench";
  bench.hidden = true;
  snow(cam);
  field.before(bench);
  const pen = bench.getContext("2d", { alpha: false });
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const upright = matchMedia("(max-aspect-ratio: 1/1)");
  const packs = {};
  let stop = null;

  choice.value = localStorage.getItem(CHOICE) ?? "turns";
  if (!choice.value) choice.value = "turns";
  const ways = () => (choice.value === "turns" ? Object.keys(WAYS) : [choice.value]);
  // Which of them comes next, where they take turns.
  let next = 0;
  const kind = (way) => `${WAYS[way]}-${upright.matches ? "tall" : "wide"}`;
  const load = () => {
    if (football.hidden || still.matches) return;
    for (const name of ways().map(kind)) {
      packs[name] ??= {};
      if (packs[name].asked) continue;
      packs[name].asked = true;
      unpack(new URL(`../football/${name}.bin`, import.meta.url))
        .then((pack) => { packs[name].pack = pack; })
        // The replay still plays, without the way in. It is asked for again the next time.
        .catch((error) => { console.warn("football replay:", error); packs[name].asked = false; });
    }
  };

  const start = () => {
    stop?.();
    load();
    const pack = packs[kind(ways()[next % ways().length])]?.pack;
    next += 1;
    if (!pack || still.matches) return;
    const { size: [across, down], corners, blobs, stays, round } = pack;
    const last = blobs.length - 1;
    const ready = new Map();
    const fetchAhead = (from) => {
      for (let index = from; index <= Math.min(from + AHEAD, last); index += 1) {
        if (ready.has(index)) continue;
        ready.set(index, null);
        createImageBitmap(blobs[index]).then((picture) => {
          if (stop === end && ready.has(index)) ready.set(index, picture);
          else picture.close();
        }, () => {});
      }
    };
    let began = null;
    let shown = -1;
    let frame = 0;
    let drawn = "";

    const draw = (index) => {
      const [width, height] = [innerWidth, innerHeight];
      const scale = Math.max(width / across, height / down);
      const place = (spots) => spots.map((value, axis) => (axis % 2
        ? (value - 0.5) * down * scale + height / 2
        : (value - 0.5) * across * scale + width / 2));
      // Where the screen is the whole window, the match is just what that shows of it. Elsewhere it
      // covers the screen.
      const [x0, y0, , , x1, y1] = place(corners[stays ? 0 : last]);
      const whole = [-x0 / (x1 - x0), -y0 / (y1 - y0), width / (x1 - x0), height / (y1 - y0)];
      const wider = (width / height) / ((x1 - x0) / (y1 - y0));
      const [wide, high] = [Math.max(wider, 1), Math.max(1 / wider, 1)];
      const cover = [(1 - wide) / 2, (1 - high) / 2, wide, high];
      const share = stays ? 1 - smooth(index / last / 0.35) : smooth((index / last - 0.4) / 0.6);
      const way = onto(place(corners[index]));
      pen.drawImage(ready.get(index), 0, 0);
      bench.style.width = `${across * scale}px`;
      bench.style.height = `${down * scale}px`;
      lay(field, way, mix(cover, whole, share), width, height, round);
      lay(tube, way, mix([0, 0, 1, 1], whole, share), width, height, round);
      drawn = `${width} ${height}`;
    };
    const step = (now) => {
      let wanted = began === null ? 0 : Math.floor(((now - began) / TURN) * blobs.length);
      if (wanted > last) {
        if (!stays) return end();
        wanted = last;
        // It stays as it is, whatever size the window becomes.
        if (shown === last && drawn !== `${innerWidth} ${innerHeight}`) draw(last);
      }
      // The latest picture that is ready, so that the match never slides off the screen in it.
      let index = wanted;
      while (index > shown && !ready.get(index)) index -= 1;
      if (index > shown) {
        if (began === null) {
          [bench.width, bench.height] = [across, down];
          bench.hidden = false;
          began = now;
        }
        draw(index);
        shown = index;
        for (const [old, picture] of ready) if (old < index) { picture?.close(); ready.delete(old); }
      }
      fetchAhead(Math.max(wanted, shown + 1));
      frame = requestAnimationFrame(step);
    };
    const end = () => {
      cancelAnimationFrame(frame);
      for (const picture of ready.values()) picture?.close();
      ready.clear();
      bench.hidden = true;
      for (const element of [field, tube]) element.style.transform = element.style.clipPath = "";
      stop = null;
    };
    stop = end;
    fetchAhead(0);
    frame = requestAnimationFrame(step);
  };

  new MutationObserver(() => { if (cam.hidden) stop?.(); else start(); }).observe(cam, { attributeFilter: ["hidden"] });
  new MutationObserver(load).observe(football, { attributeFilter: ["hidden"] });
  choice.addEventListener("change", () => { localStorage.setItem(CHOICE, choice.value); load(); });
  // The pictures of the other kind of window, when it is turned.
  upright.addEventListener("change", () => { stop?.(); load(); });
  load();
}
