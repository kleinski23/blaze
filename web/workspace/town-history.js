// Recovery points for the town: a short list of earlier versions kept in the browser, newest first.
const KEY = 'orchard-town-history';
export const MAX = 40;

const count = town => ({
  buildings: town.buildings?.length ?? 0,
  objects: town.objects?.length ?? 0,
  trees: town.trees?.length ?? 0,
  paths: town.paths?.length ?? 0,
});

export function createHistory(storage, now = () => Date.now()) {
  const read = () => {
    try {
      const list = JSON.parse(storage.getItem(KEY));
      return Array.isArray(list) ? list : [];
    } catch { return []; }
  };
  const write = list => {
    // Storage is limited: drop the oldest until it fits.
    for (let keep = list.slice(0, MAX); ; keep.pop()) {
      try { storage.setItem(KEY, JSON.stringify(keep)); return keep; } catch { if (!keep.length) return []; }
    }
  };
  return {
    list: () => read().map(({ id, at, label, summary }) => ({ id, at, label, summary })),
    // Adds the town as a recovery point unless the newest one is already the same.
    snapshot(town, label = 'Edit') {
      const list = read();
      const text = JSON.stringify(town);
      if (list.length && JSON.stringify(list[0].town) === text) return false;
      const at = now();
      list.unshift({ id: `${at}-${list.length}`, at, label, summary: count(town), town: JSON.parse(text) });
      write(list);
      return true;
    },
    get: id => read().find(entry => entry.id === id)?.town,
    remove(id) { write(read().filter(entry => entry.id !== id)); },
  };
}
