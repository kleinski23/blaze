// Simple tiled Wave Function Collapse (https://github.com/mxgmn/WaveFunctionCollapse):
// every cell starts able to be any tile, the most constrained cell is settled first,
// and each choice narrows its neighbours until the grid is whole.
//
// tiles: { id: { weight, near: [ids] } }. Adjacency is symmetric, so listing a pair once
// is enough. A tile of weight 0 is never chosen, only placed by `fixed`.
// fixed(x, y): a tile id pins the cell, null leaves it out altogether, undefined frees it.
// next(limit): a seeded integer below `limit`.
export function collapse({ width, height, tiles, fixed, next, attempts = 20 }) {
  const ids = Object.keys(tiles);
  if (ids.length > 31) throw new Error('A tile set holds at most 31 tiles.');
  const allowed = ids.map(a => ids.reduce((mask, b, i) =>
    tiles[a].near.includes(b) || tiles[b].near.includes(a) ? mask | 1 << i : mask, 0));
  const free = ids.reduce((mask, id, i) => tiles[id].weight > 0 ? mask | 1 << i : mask, 0);
  const options = mask => ids.map((_, i) => i).filter(i => mask & 1 << i);
  const around = cell => {
    const x = cell % width;
    return [x > 0 && cell - 1, x < width - 1 && cell + 1,
      cell >= width && cell - width, cell < width * (height - 1) && cell + width]
      .filter(at => at !== false);
  };
  const start = Array.from({ length: width * height }, (_, cell) => {
    const id = fixed(cell % width, Math.floor(cell / width));
    return id === null ? 0 : id === undefined ? free : 1 << ids.indexOf(id);
  });

  function propagate(domains, stack) {
    while (stack.length) {
      const cell = stack.pop();
      if (!domains[cell]) continue;
      const support = options(domains[cell]).reduce((mask, i) => mask | allowed[i], 0);
      for (const beside of around(cell)) {
        const narrowed = domains[beside] & support;
        if (narrowed === domains[beside]) continue;
        if (!narrowed) return false;
        domains[beside] = narrowed;
        stack.push(beside);
      }
    }
    return true;
  }

  function entropy(mask) {
    const weights = options(mask).map(i => tiles[ids[i]].weight);
    const total = weights.reduce((sum, w) => sum + w, 0);
    return Math.log(total) - weights.reduce((sum, w) => sum + w * Math.log(w), 0) / total;
  }

  function attempt() {
    const domains = start.slice();
    if (!propagate(domains, [...domains.keys()])) return null;
    for (;;) {
      let lowest = Infinity;
      let candidates = [];
      domains.forEach((mask, cell) => {
        if (!(mask & mask - 1)) return;
        const e = entropy(mask);
        if (e < lowest) [lowest, candidates] = [e, []];
        if (e === lowest) candidates.push(cell);
      });
      if (!candidates.length) return domains;
      const cell = candidates[next(candidates.length)];
      const choices = options(domains[cell]);
      let roll = next(choices.reduce((sum, i) => sum + tiles[ids[i]].weight, 0));
      domains[cell] = 1 << choices.find(i => (roll -= tiles[ids[i]].weight) < 0);
      if (!propagate(domains, [cell])) return null;
    }
  }

  for (let i = 0; i < attempts; i++) {
    const domains = attempt();
    if (domains) {
      return Array.from({ length: height }, (_, y) => Array.from({ length: width }, (_, x) => {
        const mask = domains[y * width + x];
        return mask ? ids[31 - Math.clz32(mask)] : null;
      }));
    }
  }
  throw new Error('These tiles cannot fill the map. Loosen their neighbours.');
}
