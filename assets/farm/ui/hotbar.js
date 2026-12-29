const ROW_SIZE = 10;
const MAX_ROWS = 20;

export function defaultRows(ids) {
  return Array.from({ length: Math.ceil(ids.length / ROW_SIZE) || 1 }, (_, row) =>
    Array.from({ length: ROW_SIZE }, (_, slot) => ids[row * ROW_SIZE + slot] ?? null));
}

export function validRows(rows, ids) {
  return Array.isArray(rows) && rows.length > 0 && rows.length <= MAX_ROWS &&
    rows.every(row => Array.isArray(row) && row.length === ROW_SIZE &&
      row.every(id => id === null || ids.includes(id)));
}

/** Puts `id` in the first empty slot, or in a new row. Returns whether it is in the rows. */
export function placeItem(rows, id) {
  if (rows.some(row => row.includes(id))) return true;
  for (const row of rows) {
    const slot = row.indexOf(null);
    if (slot >= 0) {
      row[slot] = id;
      return true;
    }
  }
  if (rows.length >= MAX_ROWS) return false;
  rows.push([id, ...Array(ROW_SIZE - 1).fill(null)]);
  return true;
}

export function setupHotbar(controls, canvas) {
  const bar = controls.querySelector('#seeds');
  const sources = [...controls.querySelectorAll('#hotbar-source > button')];
  const ids = sources.map(button => button.dataset.action);
  const items = new Map(sources.map(button => [button.dataset.action, button]));
  const up = controls.querySelector('#hotbar-up');
  const down = controls.querySelector('#hotbar-down');
  const add = controls.querySelector('#hotbar-add');
  const remove = controls.querySelector('#hotbar-remove');
  // Rows taken off this session, so that adding one brings the last back.
  const removed = [];
  const counter = controls.querySelector('#hotbar-row');
  const picker = controls.querySelector('#hotbar-picker');
  const select = controls.querySelector('#hotbar-item');
  const storageKey = controls.hasAttribute('data-dev') ? 'orchard-hotbar-dev' : 'orchard-hotbar';
  // Bred seeds join the rows when the first ones are had, once each, and can be taken off again.
  const bred = sources.filter(button => button.hasAttribute('data-bred')).map(button => button.dataset.action);
  let placed = [];
  let rows = defaultRows(ids.filter(id => !bred.includes(id)));
  let current = 0;
  let editing = 0;
  let storage;
  function storageError() {
    controls.querySelector('#farm-message').textContent = 'Item rows could not be saved. Changes will last for this session.';
  }
  try {
    storage = window.localStorage;
    const saved = storage.getItem(storageKey);
    if (saved) {
      const state = JSON.parse(saved);
      if (state && validRows(state.rows, ids)) {
        rows = state.rows;
        if (Array.isArray(state.placed)) placed = state.placed.filter(id => bred.includes(id));
        current = Number.isInteger(state.current) && state.current >= 0 && state.current < rows.length ? state.current : 0;
      } else {
        controls.querySelector('#farm-message').textContent = 'Saved item rows could not be loaded. Using the default rows.';
      }
    }
  } catch {
    storageError();
  }
  function save() {
    try {
      storage?.setItem(storageKey, JSON.stringify({ rows, current, placed }));
    } catch {
      storageError();
    }
  }
  const empty = document.createElement('option');
  empty.value = '';
  empty.textContent = 'Empty';
  select.append(empty);
  for (const source of sources) {
    const option = document.createElement('option');
    option.value = source.dataset.action;
    option.textContent = source.getAttribute('aria-label');
    select.append(option);
  }
  function edit(slot) {
    editing = slot;
    for (const option of select.options) {
      option.hidden = option.disabled = bred.includes(option.value) && items.get(option.value).hidden && !placed.includes(option.value);
    }
    select.value = rows[current][slot] ?? '';
    controls.querySelector('#hotbar-picker-label').textContent = `Slot ${slot === 9 ? 0 : slot + 1} item`;
    picker.showModal();
    select.focus();
  }
  const buttons = Array.from({ length: ROW_SIZE }, (_, slot) => {
    const button = document.createElement('button');
    button.type = 'button';
    const key = String((slot + 1) % ROW_SIZE);
    button.setAttribute('aria-keyshortcuts', key);
    const label = document.createElement('kbd');
    label.textContent = key;
    const count = document.createElement('span');
    count.className = 'count';
    button.append(label, count);
    button.addEventListener('click', () => {
      if (!button.dataset.action) edit(slot);
    });
    button.addEventListener('contextmenu', event => {
      event.preventDefault();
      edit(slot);
    });
    button.addEventListener('keydown', event => {
      if (event.key === 'F10' && event.shiftKey) {
        event.preventDefault();
        edit(slot);
      }
    });
    bar.append(button);
    return button;
  });
  function attribute(button, key, value) {
    if (value === null) {
      if (button.hasAttribute(key)) button.removeAttribute(key);
    } else if (button.getAttribute(key) !== value) {
      button.setAttribute(key, value);
    }
  }
  function placeBred() {
    const fresh = bred.filter(id => !items.get(id).hidden && !placed.includes(id));
    const added = fresh.filter(id => placeItem(rows, id));
    if (added.length === 0) return;
    placed.push(...added);
    save();
  }
  function render() {
    placeBred();
    const keys = rows[current].map((id, slot) => {
      const source = items.get(id);
      const button = buttons[slot];
      const unavailable = source?.hidden ?? false;
      attribute(button, 'data-action', source ? id : null);
      attribute(button, 'data-tool', source?.getAttribute('data-tool') ?? null);
      attribute(button, 'data-strain', source?.getAttribute('data-strain') ?? null);
      attribute(button, 'aria-pressed', source?.getAttribute('aria-pressed') ?? 'false');
      attribute(button, 'aria-label', source ? `${source.getAttribute('aria-label')}${unavailable ? ', out of stock' : ''}` : `Assign item to slot ${(slot + 1) % ROW_SIZE}`);
      attribute(button, 'aria-disabled', unavailable ? 'true' : null);
      attribute(button, 'data-empty', source ? null : '');
      const count = source?.querySelector('.count')?.textContent ?? '';
      if (button.lastElementChild.textContent !== count) button.lastElementChild.textContent = count;
      return source && !unavailable ? id : '';
    });
    attribute(bar, 'data-hotbar', keys.join(','));
    const rowLabel = `${current + 1}/${rows.length}`;
    if (counter.textContent !== rowLabel) counter.textContent = rowLabel;
    attribute(up, 'disabled', current === 0 ? '' : null);
    attribute(down, 'disabled', current === rows.length - 1 ? '' : null);
    attribute(add, 'disabled', rows.length >= MAX_ROWS ? '' : null);
    attribute(remove, 'disabled', rows.length <= 1 ? '' : null);
  }
  // Stock and held state stay owned by the game; these ten buttons mirror them.
  new MutationObserver(render).observe(controls.querySelector('#hotbar-source'), {
    subtree: true, childList: true, characterData: true, attributes: true,
    attributeFilter: ['hidden', 'aria-pressed'],
  });
  function change(row) {
    current = row;
    render();
    bar.scrollLeft = 0;
    save();
  }
  up.addEventListener('click', () => { if (current > 0) change(current - 1); });
  down.addEventListener('click', () => { if (current + 1 < rows.length) change(current + 1); });
  add.addEventListener('click', () => {
    if (rows.length >= MAX_ROWS) return;
    rows.push(removed.pop() ?? Array(ROW_SIZE).fill(null));
    change(rows.length - 1);
    buttons[0].focus();
  });
  remove.addEventListener('click', () => {
    if (rows.length <= 1) return;
    removed.push(...rows.splice(current, 1));
    change(Math.min(current, rows.length - 1));
  });
  bar.addEventListener('click', event => {
    if (event.target.closest('[aria-disabled="true"]')) event.stopImmediatePropagation();
  });
  picker.querySelector('form').addEventListener('submit', event => {
    event.preventDefault();
    if (select.value) rows[current] = rows[current].map(id => id === select.value ? null : id);
    rows[current][editing] = select.value || null;
    render();
    save();
    picker.close();
  });
  controls.querySelector('#hotbar-cancel').addEventListener('click', () => picker.close());
  // Modal keys must not reach the game's keyboard handler.
  picker.addEventListener('keydown', event => event.stopPropagation());
  picker.addEventListener('keyup', event => event.stopPropagation());
  picker.addEventListener('close', () => buttons[editing].focus());
  controls.querySelector('.hotbar-nav').addEventListener('keydown', event => {
    if (event.key === 'Escape') canvas.focus({ preventScroll: true });
  });
  render();
}
