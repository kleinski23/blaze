import shopCatalog from './shop-catalog.json' with { type: 'json' };

const paths = [
  ['house', 'Structures', 'Cold frame', 'Greenhouse', 'Ventilated glasshouse'],
  ['press', 'Machines', 'Screw press', 'Flywheel press', 'Hydraulic press'],
  ['water', 'Irrigation', 'Rain barrel', 'Raised cistern', 'Water tower'],
  ['mill', 'Wind power', 'Orchard wind pump', 'Stone windmill', 'Gallery mill'],
];

const steamPaths = [
  ['lumen', 'Lighting', 'Sunhook lamp', 'Arc lantern trio', 'Helios LED gantry'],
  ['tide', 'Auto watering', 'Dew dripper', 'Flywheel pump', 'Rain carousel'],
  ['draft', 'Climate', 'Brass circulator', 'Twin flue cooler', 'Gale condenser'],
  ['atrium', 'Structures', 'Seedling cloche', 'Copper rotunda', 'Crystal conservatory'],
];

const gothicPaths = [
  ['cloister', 'Stained glass', 'Jewel glasshouse', 'Amber cloister', 'Prism arboretum'],
  ['chapel', 'Chapel', 'Wayside chapel', 'Bell chapel', 'Rose cathedral'],
  ['gate', 'Castle entrance', 'Castle arch', 'Twin spire gate', 'Drawbridge keep'],
];

const itemAtlases = [
  ['Food & beverages', 'items-food-beverages-atlas'],
  ['Herbs, kush & farming', 'items-herbs-kush-atlas'],
  ['Buildings & structures', 'items-buildings-structures-atlas'],
  ['Machines & workshop', 'items-machines-workshop-atlas'],
  ['Tools, fishing & tiers', 'items-tools-fishing-tiers-atlas'],
  ['Warehouse customization', 'items-warehouse-customization-atlas'],
  ['Cultivation materials', 'items-cultivation-production-materials-atlas'],
  ['Finished products', 'items-finished-products-sales-atlas'],
  ['Kush seeds & buds', 'items-kush-seeds-buds-atlas'],
  ['Kush rarity variants', 'items-kush-rarity-variants-atlas'],
  ['Legendary kush buds', 'items-legendary-kush-buds-atlas'],
  ['Legendary seed pouches', 'items-exotic-legendary-seed-pouches-atlas'],
  ['Premium hybrid buds', 'items-premium-hybrid-buds-atlas'],
  ['Indoor decoration', 'items-indoor-decor-atlas'],
  ['Coastal activity HUD', 'items-coastal-activity-hud-atlas'],
];

function catalog(rows, prefix = '') {
  return rows.flatMap(([id, group, ...names]) =>
    names.map((name, i) => [name, `upgrades/${id}-${i+1}`, `${prefix}${group} · Tier ${i+1}`]));
}

const decorGroups = shopCatalog.decor;

const collections = {
  boats: ['Honey oak rowboat', 'Hibiscus outrigger', 'Reed Inlet dory', 'Coral canopy',
    'Saffron lugger', 'Harbor launch', 'Woven riverboat', 'North Star ketch', 'Orchard ferry']
    .map((name, i) => [name, `upgrades/boat-a${i+1}`, `Boat · A${i+1}`]),
  decor: decorGroups.flatMap(([id, category, ...names]) => names.map((name, i) =>
    [name, `upgrades/decor-${id}-${String(i+1).padStart(2,'0')}`, 'Decor · ' + category])),
  shops: shopCatalog.shops.map(([name, id, style]) => [name, 'upgrades/shop-' + id, 'Dispensary shop · ' + style]),
  upgrades: catalog(paths),
  steampunk: catalog(steamPaths, 'Steampunk · '),
  gothic: catalog(gothicPaths, 'Gothic · '),
};
export const upgrades = Object.values(collections).flat();

export function setupBoard(openModel) {
  const canvas = document.querySelector('#asset-canvas');
  const world = document.querySelector('#board-world');
  const boards = new Map();
  const category = document.querySelector('#decor-category');
  for (const [key, label] of decorGroups) category.add(new Option(label, key));
  for (const [id, assets] of Object.entries(collections)) {
    const models = document.getElementById(id);
    const lines = models.querySelector('svg');
    const columns = lines || id === 'boats' ? 3 : 5;
    const nodes = assets.map((asset, i) => {
      const [name, path] = asset;
      const button = document.createElement('button');
      button.className = 'upgrade';
      button.title = id === 'items' ? 'Open item atlas' : 'Open in 3D Library';
      const image = new Image();
      image.alt = '';
      image.loading = 'lazy';
      image.src = id === 'items' ? '../assets/items/' + path + '.png' : 'concepts/' + path + '.png';
      image.onerror = () => { image.alt = 'Preview unavailable'; };
      const label = document.createElement('span');
      const tier = document.createElement('small');
      tier.textContent = id === 'boats' ? 'A' + (i+1) : String(1 + (lines ? i%columns : i)).padStart(2, '0');
      label.append(tier, name);
      button.append(image, label);
      button.onclick = () => id === 'items'
        ? window.open('../assets/items/' + path + '.png', '_blank', 'noopener')
        : openModel(asset);
      models.append(button);
      const edge = lines && i%columns ? document.createElementNS(lines.namespaceURI, 'path') : null;
      if (edge) lines.append(edge);
      const group = id === 'decor' ? path.split('-')[1] : null;
      const index = group ? i%10 : i;
      return { button, edge, group, x: index%columns * (lines ? 360 : 264), y: Math.floor(index/columns) * 244 };
    });

    boards.set(id, nodes);
    positionNodes(nodes);
  }
  let nodes = boards.get('upgrades');

  function positionNodes(nodes) {
    nodes.forEach(({ button, edge, x, y }, i) => {
      button.style.transform = `translate(${x}px,${y}px)`;
      if (!edge) return;
      const from = nodes[i-1];
      const start = from.x + 240, end = x - 6;
      edge.setAttribute('d', `M${start} ${from.y+103} C${start+64} ${from.y+103} ${end-64} ${y+103} ${end} ${y+103} m-8 -6 l8 6 -8 6`);
    });
  }
  let scale = 1, x = 0, y = 0;
  function paint() {
    world.style.transform = `translate(${x}px,${y}px) scale(${scale})`;
    canvas.style.backgroundPosition = `${x}px ${y}px`;
    canvas.style.backgroundSize = `${24*scale}px ${24*scale}px`;
  }
  function fit(overview = true) {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    const left = nodes.length ? Math.min(...nodes.map(n => n.x)) : 0;
    const top = nodes.length ? Math.min(...nodes.map(n => n.y)) : 0;
    const width = nodes.length ? Math.max(...nodes.map(n => n.x)) + 240 - left : world.offsetWidth;
    const height = nodes.length ? Math.max(...nodes.map(n => n.y)) + 206 - top : world.offsetHeight;
    scale = Math.min((w-40)/width, (h-40)/height, 1.6);
    x = (w-width*scale)/2 - left*scale;
    y = (h-height*scale)/2 - top*scale;
    if (!overview && scale < .78 && w < 800) {
      scale = .78;
      x = 16 - left*scale;
      y = Math.max(16, (h-height*scale)/2) - top*scale;
    }
    paint();
  }
  function zoom(factor, cx = canvas.clientWidth/2, cy = canvas.clientHeight/2) {
    const next = Math.max(.15, Math.min(3, scale*factor));
    x = cx + (x-cx)*next/scale;
    y = cy + (y-cy)*next/scale;
    scale = next;
    paint();
  }
  const tabs = document.querySelectorAll('[data-board]');
  const sheets = document.querySelectorAll('[data-sheet]');
  const dialog = document.querySelector('#boat-sheet');
  for (const button of sheets) button.onclick = () => {
    const image = dialog.querySelector('img');
    image.src = `concepts/boats-${button.dataset.sheet}.png`;
    image.alt = button.textContent;
    dialog.showModal();
  };
  function showDecor() {
    nodes = boards.get('decor').filter(node => {
      node.button.hidden = node.group !== category.value;
      return !node.button.hidden;
    });
    fit(false);
  }
  category.addEventListener('change', showDecor);
  for (const tab of tabs) tab.onclick = () => {
    for (const item of tabs) item.setAttribute('aria-pressed', String(item === tab));
    for (const board of world.children) board.hidden = board.id !== tab.dataset.board;
    category.hidden = tab.dataset.board !== 'decor';
    for (const button of sheets) button.hidden = tab.dataset.board !== 'boats';
    if (!category.hidden) return showDecor();
    nodes = boards.get(tab.dataset.board) ?? [];
    fit(tab.dataset.board === 'strains');
  };
  document.querySelector('#board-in').onclick = () => zoom(1.25);
  document.querySelector('#board-out').onclick = () => zoom(.8);
  document.querySelector('#board-fit').onclick = () => fit();
  canvas.addEventListener('wheel', event => {
    event.preventDefault();
    const rect = canvas.getBoundingClientRect();
    zoom(Math.exp(-event.deltaY*.0015), event.clientX-rect.left, event.clientY-rect.top);
  }, { passive: false });

  let drag, moved = false;
  canvas.onpointerdown = event => {
    if (event.button || !event.isPrimary) return;
    moved = false;
    const node = nodes.find(n => n.button === event.target.closest('.upgrade'));
    drag = { node, x: event.clientX, y: event.clientY, id: event.pointerId };
    event.target.setPointerCapture(event.pointerId);
  };
  canvas.ondragstart = () => false;
  canvas.onpointermove = event => {
    if (drag?.id !== event.pointerId) return;
    const dx = event.clientX-drag.x, dy = event.clientY-drag.y;
    if (!moved && Math.hypot(dx,dy)<5) return;
    moved = true;
    if (drag.node) {
      drag.node.x += dx/scale;
      drag.node.y += dy/scale;
      positionNodes(nodes);
    } else {
      x += dx;
      y += dy;
      paint();
    }
    drag.x = event.clientX;
    drag.y = event.clientY;
  };
  canvas.onlostpointercapture = () => { drag = undefined; };
  canvas.addEventListener('click', event => {
    if (moved && event.detail) {
      event.preventDefault();
      event.stopPropagation();
    }
  }, true);
  canvas.onfocusin = event => {
    if (event.target === canvas || !event.target.matches(':focus-visible')) return;
    const rect = event.target.getBoundingClientRect();
    const view = canvas.getBoundingClientRect();
    if (rect.left < view.left || rect.right > view.right || rect.top < view.top || rect.bottom > view.bottom) {
      x += view.left + (view.width-rect.width)/2 - rect.left;
      y += view.top + (view.height-rect.height)/2 - rect.top;
      paint();
    }
  };
  canvas.onkeydown = event => {
    switch (event.key) {
      case 'ArrowLeft': x += 55; break;
      case 'ArrowRight': x -= 55; break;
      case 'ArrowUp': y += 55; break;
      case 'ArrowDown': y -= 55; break;
      case 'Home': fit(); break;
      case '+': case '=': zoom(1.25); break;
      case '-': zoom(.8); break;
      default: return;
    }
    event.preventDefault();
    paint();
  };
  const resize = new ResizeObserver(() => {
    if (!canvas.clientWidth) return;
    canvas.style.setProperty('--board-top', canvas.getBoundingClientRect().top + window.scrollY + 'px');
    fit(false);
  });
  for (const el of [canvas, document.querySelector('.app-bar'), document.querySelector('.board-bar')]) resize.observe(el);
}
