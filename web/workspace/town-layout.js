export function footprint(at, size, degrees = 0, scale = 1) {
  const angle = degrees * Math.PI / 180, c = Math.abs(Math.cos(angle)), s = Math.abs(Math.sin(angle));
  const x = (size[0] * c + size[1] * s) * scale / 2;
  const z = (size[0] * s + size[1] * c) * scale / 2;
  return { min: [at[0] - x, at[1] - z], max: [at[0] + x, at[1] + z] };
}

// Snap the nearest pair of edges only when their other axis also meets or overlaps.
export function snapEdges(box, others, reach = 0.35) {
  const shift = [0, 0], best = [reach + 1e-9, reach + 1e-9];
  for (const other of others) {
    for (const axis of [0, 1]) {
      const cross = 1 - axis;
      if (box.max[cross] < other.min[cross] - reach || box.min[cross] > other.max[cross] + reach) continue;
      for (const a of [box.min[axis], box.max[axis]]) for (const b of [other.min[axis], other.max[axis]]) {
        const gap = b - a;
        if (Math.abs(gap) < best[axis]) { best[axis] = Math.abs(gap); shift[axis] = gap; }
      }
    }
  }
  return shift;
}
