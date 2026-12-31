import { createMapLibrary } from './town-library.js';

export function wireMapLibrary({ storage, validate, town, thumbnail, open, say }) {
  const $ = id => document.getElementById(id);
  const library = createMapLibrary(storage, validate);
  const name = $('town-map-name'), state = $('town-map-state'), dialog = $('town-library');
  let active, saved, savedName;
  try { const map = library.active(); if (map) { active = map.id; name.value = savedName = map.name; saved = JSON.stringify(map.versions[0].town); } }
  catch (error) { say(error.message); }
  const changed = () => { state.textContent = savedName === name.value && saved === JSON.stringify(town()) ? 'Saved' : 'Unsaved changes'; };
  name.addEventListener('input', () => { state.textContent = 'Unsaved changes'; });
  function save(copy = false) {
    try {
      const map = library.save(copy ? `${name.value.slice(0, 75)} copy` : name.value, town(), thumbnail(), copy ? null : active);
      active = map.id; name.value = savedName = map.name; saved = JSON.stringify(map.versions[0].town);
      changed(); say(`Saved ${map.name}.`); return true;
    } catch (error) { state.textContent = 'Not saved'; say(error.message); return false; }
  }
  $('town-save').addEventListener('click', () => save());
  $('town-library-copy').addEventListener('click', () => { if (save(true)) render(); });
  $('town-library-close').addEventListener('click', () => dialog.close());
  function render() {
    const list = $('town-library-list'); list.replaceChildren();
    try {
      const maps = library.list();
      if (!maps.length) { const empty = document.createElement('p'); empty.textContent = 'No saved maps'; list.append(empty); }
      for (const map of maps) {
        const row = document.createElement('article');
        const image = document.createElement('img'); image.alt = ''; image.width = 200; image.height = 120;
        if (map.versions[0].thumbnail) { image.src = map.versions[0].thumbnail; row.append(image); }
        const heading = document.createElement('h3'); heading.textContent = map.name; row.append(heading);
        const versions = document.createElement('select'); versions.setAttribute('aria-label', `${map.name} version`);
        for (const [index, version] of map.versions.entries()) {
          const option = document.createElement('option'); option.value = version.id;
          option.textContent = `${index ? 'Version' : 'Latest'} · ${new Date(version.at).toLocaleString()}`; versions.append(option);
        }
        const load = document.createElement('button'); load.type = 'button'; load.className = 'button'; load.textContent = 'Open';
        load.setAttribute('aria-label', `Open ${map.name}`);
        load.addEventListener('click', () => {
          try {
            const next = library.get(map.id, versions.value); library.activate(map.id); open(next.town);
            active = map.id; name.value = savedName = next.name;
            saved = JSON.stringify(library.get(map.id, map.versions[0].id).town);
            changed(); dialog.close(); say(`Opened ${map.name}.`);
          } catch (error) { say(error.message); }
        });
        versions.addEventListener('change', () => { const version = map.versions.find(version => version.id === versions.value); image.src = version.thumbnail; image.hidden = !version.thumbnail; });
        const remove = document.createElement('button'); remove.type = 'button'; remove.className = 'button'; remove.textContent = 'Delete'; remove.setAttribute('aria-label', `Delete ${map.name}`);
        remove.addEventListener('click', () => {
          if (!window.confirm(`Delete “${map.name}” and all its saved versions? The open draft will remain.`)) return;
          try { library.remove(map.id); if (active === map.id) { active = undefined; saved = undefined; changed(); } render(); }
          catch (error) { say(error.message); }
        });
        row.append(versions, load, remove); list.append(row);
      }
    } catch (error) { say(error.message); }
  }
  $('town-library-open').addEventListener('click', () => { render(); dialog.showModal(); });
  changed();
  return { changed, imported(filename) { try { library.activate(null); } catch (error) { say(error.message); } active = undefined; saved = undefined; name.value = filename.replace(/\.json$/i, '') || 'Untitled town'; changed(); } };
}
