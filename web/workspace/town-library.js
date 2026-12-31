const KEY = 'orchard-town-library';
export const VERSIONS = 20;
const clone = value => JSON.parse(JSON.stringify(value));

export function mapFilename(name) {
  let stem = name.normalize('NFKD').replace(/[^a-zA-Z0-9_-]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 80) || 'town';
  if (/^(con|prn|aux|nul|com\d|lpt\d)$/i.test(stem)) stem = `map-${stem}`;
  return `${stem}.json`;
}

export function createMapLibrary(storage, validate, now = () => Date.now(), id = () => crypto.randomUUID()) {
  function read() {
    let raw;
    try { raw = storage.getItem(KEY); }
    catch { throw new Error('The map library is unavailable. Download your map to keep a backup.'); }
    if (!raw) return { version: 1, maps: [], active: null };
    let data;
    try { data = JSON.parse(raw); } catch { throw new Error('The map library cannot be read. Your draft is still available; download it before continuing.'); }
    if (data?.version !== 1 || !Array.isArray(data.maps) || data.maps.length > 50 ||
        !data.maps.every(map => typeof map.id === 'string' && typeof map.name === 'string' &&
          Array.isArray(map.versions) && map.versions.length > 0 && map.versions.length <= VERSIONS &&
          map.versions.every(v => typeof v.id === 'string' && Number.isFinite(v.at) && typeof v.thumbnail === 'string' &&
            v.thumbnail.length <= 120000 && (!v.thumbnail || /^data:image\/webp;base64,[A-Za-z0-9+/=]+$/.test(v.thumbnail)) && v.town && typeof v.town === 'object'))) {
      throw new Error('This map library has an unsupported format. Your draft has not changed.');
    }
    return data;
  }
  function write(data) {
    try { storage.setItem(KEY, JSON.stringify(data)); }
    catch { throw new Error('The map library is full or unavailable. Download your map; the previous library is unchanged.'); }
  }
  return {
    list() { return read().maps.map(({ id, name, versions }) => ({ id, name, versions: versions.map(({ id, at, thumbnail }) => ({ id, at, thumbnail })) })); },
    active() { const data = read(); return data.maps.find(map => map.id === data.active); },
    activate(mapId) { const data = read(); if (mapId !== null && !data.maps.some(map => map.id === mapId)) throw new Error('That map is no longer available.'); data.active = mapId; write(data); },
    remove(mapId) { const data = read(); data.maps = data.maps.filter(map => map.id !== mapId); if (data.active === mapId) data.active = null; write(data); },
    get(mapId, versionId) {
      const map = read().maps.find(map => map.id === mapId);
      const version = map?.versions.find(version => version.id === versionId);
      if (!version) throw new Error('That map version is no longer available.');
      const problems = validate(version.town);
      if (problems.length) throw new Error(`Cannot open this map: ${problems[0]}`);
      return { name: map.name, town: clone(version.town) };
    },
    save(name, town, thumbnail = '', mapId = null) {
      name = name.trim();
      if (!name || name.length > 80) throw new Error('Give the map a name of 1–80 characters.');
      const problems = validate(town);
      if (problems.length) throw new Error(`Cannot save this map: ${problems[0]}`);
      if (thumbnail.length > 120000 || thumbnail && !/^data:image\/webp;base64,[A-Za-z0-9+/=]+$/.test(thumbnail)) throw new Error('The map preview could not be saved. Try again.');
      const data = read();
      let map = mapId && data.maps.find(map => map.id === mapId);
      if (mapId && !map) throw new Error('That map is no longer in the library. Save a copy instead.');
      if (!map) {
        if (data.maps.length >= 50) throw new Error('The library holds 50 maps. Download a JSON copy of this map.');
        map = { id: id(), name, versions: [] };
        data.maps.unshift(map);
      }
      const text = JSON.stringify(town);
      if (!map.versions.length || JSON.stringify(map.versions[0].town) !== text) {
        map.versions.unshift({ id: id(), at: now(), thumbnail, town: clone(town) });
        map.versions = map.versions.slice(0, VERSIONS);
      }
      map.name = name;
      data.active = map.id;
      write(data);
      return clone(map);
    },
  };
}
