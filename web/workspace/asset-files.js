import inventory from './asset-inventory.json' with { type: 'json' };

export function setupAssetFiles(openModel) {
  const search = document.querySelector('#asset-file-search');
  const list = document.querySelector('#asset-file-list');
  const more = document.querySelector('#asset-file-more');
  let limit = 60;
  function render() {
    const query = search.value.trim().toLowerCase();
    const files = inventory.filter(path => path.toLowerCase().includes(query));
    document.querySelector('#asset-file-count').textContent = `${files.length} files`;
    list.replaceChildren(...files.slice(0, limit).map(path => {
      const row = document.createElement('li');
      const link = document.createElement('a');
      link.textContent = path.slice('assets/'.length);
      link.href = '../' + path;
      if (path.endsWith('.glb') && path.startsWith('assets/farm/')) {
        link.onclick = event => { event.preventDefault(); openModel([link.textContent, path.slice(12, -4), 'Model']); };
      } else { link.target = '_blank'; link.rel = 'noopener'; }
      row.append(link);
      return row;
    }));
    more.hidden = files.length <= limit;
  }
  search.addEventListener('input', () => { limit = 60; render(); });
  more.addEventListener('click', () => { limit += 60; render(); });
  render();
}
