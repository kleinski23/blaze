import {
  STORAGE_KEYS,
  VIEWS,
  BACKGROUNDS,
  GROUNDS,
  COLUMN_OPTIONS,
  MODES,
  DEFAULT_STYLES,
  DEFAULT_COLLECTIONS,
  mergeStyles,
  mergeCollections,
  normalizeState,
  parseItems,
  composePrompt,
  customStyleId,
  customCollectionId,
} from './prompt.js';

const label = value => value.charAt(0).toUpperCase() + value.slice(1);
const clone = value => JSON.parse(JSON.stringify(value));

function readJson(key, fallback) {
  try {
    const value = localStorage.getItem(key);
    return value === null ? fallback : JSON.parse(value);
  } catch {
    return fallback;
  }
}

function writeJson(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

function setOptions(select, entries) {
  const previous = select.value;
  select.replaceChildren(...entries.map(([value, name]) => new Option(name, value)));
  if (entries.some(([value]) => value === previous)) select.value = previous;
}

function setGroupedOptions(select, entries) {
  const previous = select.value;
  const groups = new Map();
  for (const [value, name, group] of entries) {
    const heading = group || 'Other';
    if (!groups.has(heading)) groups.set(heading, []);
    groups.get(heading).push([value, name]);
  }
  select.replaceChildren(...[...groups].map(([heading, items]) => {
    const optionGroup = document.createElement('optgroup');
    optionGroup.label = heading;
    optionGroup.replaceChildren(...items.map(([value, name]) => new Option(name, value)));
    return optionGroup;
  }));
  if ([...select.options].some(option => option.value === previous)) select.value = previous;
}

export function setupPromptComposer() {
  const toolbar = document.querySelector('#tripo .studio-toolbar');
  if (!toolbar) return null;

  let styles = mergeStyles(readJson(STORAGE_KEYS.styles, null));
  let collections = mergeCollections(readJson(STORAGE_KEYS.collections, null));
  let state = normalizeState(readJson(STORAGE_KEYS.state, null), collections, styles);

  const openButton = document.createElement('button');
  openButton.type = 'button';
  openButton.id = 'tripo-prompt-open';
  openButton.className = 'button';
  openButton.textContent = 'Prompt composer';
  openButton.setAttribute('aria-haspopup', 'dialog');
  openButton.title = 'Compose modular Tripo prompts from reusable pieces and styles';
  const briefPopover = toolbar.querySelector('.brief-popover');
  toolbar.insertBefore(openButton, briefPopover);

  const dialog = document.createElement('dialog');
  dialog.id = 'tripo-prompt-dialog';
  dialog.className = 'composer-dialog';
  dialog.setAttribute('aria-labelledby', 'tripo-prompt-title');
  dialog.innerHTML = `
    <header class="composer-head">
      <div>
        <p class="composer-kicker">Tripo plugin</p>
        <h2 id="tripo-prompt-title">Prompt composer</h2>
        <p class="composer-intro">Mix a collection, a style and a presentation into a ready-to-paste Tripo prompt. Changes save in this workspace automatically.</p>
      </div>
      <button class="button" id="tripo-prompt-close" type="button">Close</button>
    </header>
    <div class="composer-body">
      <form id="tripo-prompt-form" class="composer-form" novalidate>
        <fieldset class="composer-section">
          <legend>Recipe</legend>
          <div class="composer-grid">
            <label>Collection <select id="tripo-prompt-collection"></select></label>
            <label>Style <select id="tripo-prompt-style"></select></label>
            <label>Output <select id="tripo-prompt-mode"></select></label>
            <label id="tripo-prompt-columns-label">Columns <select id="tripo-prompt-columns"></select></label>
            <label id="tripo-prompt-piece-label" hidden>Piece <select id="tripo-prompt-piece"></select></label>
            <label>View <select id="tripo-prompt-view"></select></label>
            <label>Background <select id="tripo-prompt-background"></select></label>
            <label>Ground <select id="tripo-prompt-ground"></select></label>
          </div>
          <label>Made for <input id="tripo-prompt-use" type="text" maxlength="80" placeholder="cozy farming game"></label>
          <label>Subject phrase <input id="tripo-prompt-subject" type="text" maxlength="120"></label>
          <label>Scale rule <input id="tripo-prompt-scale" type="text" maxlength="180"></label>
        </fieldset>
        <fieldset class="composer-section">
          <legend>Style</legend>
          <label>Style paragraph <textarea id="tripo-prompt-style-text" rows="4"></textarea></label>
          <div class="composer-save-row">
            <label>Save this style as <input id="tripo-prompt-style-name" type="text" maxlength="60" placeholder="e.g. Autumn orchard"></label>
            <button class="button" id="tripo-prompt-save-style" type="button">Save style</button>
          </div>
          <div class="composer-button-row">
            <button class="button" id="tripo-prompt-reset-style" type="button">Reset built-in style</button>
            <button class="button" id="tripo-prompt-delete-style" type="button" hidden>Delete custom style</button>
          </div>
        </fieldset>
        <fieldset class="composer-section">
          <legend>Pieces</legend>
          <label>Piece list <textarea id="tripo-prompt-items" rows="12" spellcheck="false"></textarea></label>
          <p class="composer-note">One piece per line. Numbers, counts and spacing are added when the prompt is composed.</p>
          <div class="composer-save-row">
            <label>Save this set as <input id="tripo-prompt-collection-name" type="text" maxlength="60" placeholder="e.g. Market stalls"></label>
            <button class="button" id="tripo-prompt-save-collection" type="button">Save collection</button>
          </div>
          <div class="composer-button-row">
            <button class="button" id="tripo-prompt-reset-collection" type="button">Reset built-in collection</button>
            <button class="button" id="tripo-prompt-delete-collection" type="button" hidden>Delete custom collection</button>
          </div>
        </fieldset>
      </form>
      <section class="composer-preview" aria-labelledby="tripo-prompt-preview-title">
        <header class="composer-preview-head">
          <div>
            <h3 id="tripo-prompt-preview-title">Prompt preview</h3>
            <p id="tripo-prompt-summary"></p>
          </div>
          <span id="tripo-prompt-count" class="composer-count">0 pieces</span>
        </header>
        <textarea id="tripo-prompt-output" class="composer-output" readonly spellcheck="false" aria-label="Composed Tripo prompt"></textarea>
        <div class="composer-copy-row">
          <button class="button primary" id="tripo-prompt-copy" type="button">Copy prompt</button>
        </div>
        <p id="tripo-prompt-status" class="result composer-status" role="status" aria-live="polite"></p>
      </section>
    </div>`;
  document.body.append(dialog);
  openButton.setAttribute('aria-controls', dialog.id);

  const $ = id => dialog.querySelector('#tripo-prompt-' + id);
  const collectionSelect = $('collection');
  const styleSelect = $('style');
  const modeSelect = $('mode');
  const columnsSelect = $('columns');
  const columnsLabel = $('columns-label');
  const pieceSelect = $('piece');
  const pieceLabel = $('piece-label');
  const viewSelect = $('view');
  const backgroundSelect = $('background');
  const groundSelect = $('ground');
  const useInput = $('use');
  const subjectInput = $('subject');
  const scaleInput = $('scale');
  const styleText = $('style-text');
  const styleNameInput = $('style-name');
  const saveStyleButton = $('save-style');
  const resetStyleButton = $('reset-style');
  const deleteStyleButton = $('delete-style');
  const itemsInput = $('items');
  const collectionNameInput = $('collection-name');
  const saveCollectionButton = $('save-collection');
  const resetCollectionButton = $('reset-collection');
  const deleteCollectionButton = $('delete-collection');
  const output = $('output');
  const summary = $('summary');
  const countBadge = $('count');
  const copyButton = $('copy');
  const status = $('status');
  const closeButton = $('close');

  setOptions(modeSelect, MODES);
  setOptions(columnsSelect, COLUMN_OPTIONS.map(columns => [String(columns), `${columns} per row`]));
  setOptions(viewSelect, VIEWS.map(view => [view, label(view)]));
  setOptions(backgroundSelect, BACKGROUNDS.map(background => [background, label(background)]));
  setOptions(groundSelect, GROUNDS.map(ground => [ground, label(ground)]));

  function currentCollection() {
    return collections.find(collection => collection.id === state.collectionId) ?? collections[0];
  }

  function currentStyle() {
    return styles.find(style => style.id === state.styleId) ?? styles[0];
  }

  function clampPieceIndex(collection) {
    const index = Number.isInteger(state.pieceIndex) ? state.pieceIndex : 0;
    return collection.items.length ? Math.max(0, Math.min(index, collection.items.length - 1)) : 0;
  }

  function ensureSelection() {
    const collection = currentCollection();
    if (collection.id !== state.collectionId) state.collectionId = collection.id;
    const style = currentStyle();
    if (style.id !== state.styleId) state.styleId = style.id;
    state.pieceIndex = clampPieceIndex(collection);
  }

  function refreshCollectionOptions() {
    setGroupedOptions(collectionSelect, collections.map(collection => [collection.id, collection.name, collection.group]));
    collectionSelect.value = state.collectionId;
  }

  function refreshStyleOptions() {
    setGroupedOptions(styleSelect, styles.map(style => [style.id, style.name, style.group]));
    styleSelect.value = state.styleId;
  }

  function refreshPieceOptions() {
    const collection = currentCollection();
    state.pieceIndex = clampPieceIndex(collection);
    setOptions(pieceSelect, collection.items.map((item, index) => [String(index), `${index + 1}. ${item}`]));
    pieceSelect.disabled = !collection.items.length;
    pieceSelect.value = collection.items.length ? String(state.pieceIndex) : '';
  }

  function syncVisibility() {
    const sheet = state.mode === 'sheet';
    columnsLabel.hidden = !sheet;
    pieceLabel.hidden = sheet;
    const builtInStyle = DEFAULT_STYLES.some(style => style.id === state.styleId);
    resetStyleButton.hidden = !builtInStyle;
    deleteStyleButton.hidden = builtInStyle;
    const builtInCollection = DEFAULT_COLLECTIONS.some(collection => collection.id === state.collectionId);
    resetCollectionButton.hidden = !builtInCollection;
    deleteCollectionButton.hidden = builtInCollection;
  }

  function updatePreview() {
    const collection = currentCollection();
    const prompt = composePrompt({
      collection,
      style: currentStyle().text,
      items: collection.items,
      mode: state.mode,
      use: collection.use,
      subject: collection.subject,
      scale: collection.scale,
      columns: state.columns,
      view: state.view,
      background: state.background,
      ground: state.ground,
      pieceIndex: state.pieceIndex,
    });
    output.value = prompt;
    copyButton.disabled = !prompt;
    const count = collection.items.length;
    countBadge.textContent = state.mode === 'single'
      ? 'Single asset'
      : `${count} piece${count === 1 ? '' : 's'}`;
    if (!prompt) {
      summary.textContent = !count
        ? 'Add at least one piece to generate a prompt.'
        : 'Add a style paragraph to generate a prompt.';
    } else if (state.mode === 'single') {
      summary.textContent = `${collection.name} · ${collection.items[state.pieceIndex]}`;
    } else {
      const rows = Math.ceil(count / state.columns);
      summary.textContent = `${collection.name} · ${rows} row${rows === 1 ? '' : 's'} · ${count} piece${count === 1 ? '' : 's'}`;
    }
  }

  function setStatus(message, tone = '') {
    status.textContent = message;
    if (tone) status.dataset.tone = tone;
    else delete status.dataset.tone;
  }

  function autosave() {
    const saved = writeJson(STORAGE_KEYS.styles, styles)
      && writeJson(STORAGE_KEYS.collections, collections)
      && writeJson(STORAGE_KEYS.state, state);
    if (!saved) setStatus('This browser could not save composer changes. Copy the prompt before leaving.', 'error');
    return saved;
  }

  function syncControls() {
    ensureSelection();
    refreshCollectionOptions();
    refreshStyleOptions();
    refreshPieceOptions();
    const collection = currentCollection();
    const style = currentStyle();
    modeSelect.value = state.mode;
    columnsSelect.value = String(state.columns);
    viewSelect.value = state.view;
    backgroundSelect.value = state.background;
    groundSelect.value = state.ground;
    useInput.value = collection.use;
    subjectInput.value = collection.subject;
    scaleInput.value = collection.scale;
    itemsInput.value = collection.items.join('\n');
    styleText.value = style.text;
    syncVisibility();
    updatePreview();
  }

  function commit(message = '') {
    const saved = autosave();
    updatePreview();
    if (saved) setStatus(message);
  }

  openButton.addEventListener('click', () => {
    syncControls();
    if (!dialog.open) dialog.showModal();
    collectionSelect.focus();
  });
  closeButton.addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => openButton.focus());
  dialog.addEventListener('click', event => {
    if (event.target !== dialog) return;
    const rect = dialog.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom) {
      dialog.close();
    }
  });
  window.addEventListener('hashchange', () => { if (dialog.open) dialog.close(); });

  collectionSelect.addEventListener('change', () => {
    state.collectionId = collectionSelect.value;
    state.pieceIndex = 0;
    ensureSelection();
    syncControls();
    commit();
  });

  styleSelect.addEventListener('change', () => {
    state.styleId = styleSelect.value;
    ensureSelection();
    styleText.value = currentStyle().text;
    syncVisibility();
    commit();
  });

  modeSelect.addEventListener('change', () => {
    state.mode = modeSelect.value === 'single' ? 'single' : 'sheet';
    syncVisibility();
    commit();
  });

  columnsSelect.addEventListener('change', () => {
    state.columns = Number(columnsSelect.value);
    commit();
  });

  pieceSelect.addEventListener('change', () => {
    state.pieceIndex = Number(pieceSelect.value) || 0;
    commit();
  });

  for (const [select, key] of [[viewSelect, 'view'], [backgroundSelect, 'background'], [groundSelect, 'ground']]) {
    select.addEventListener('change', () => {
      state[key] = select.value;
      commit();
    });
  }

  for (const [input, key] of [[useInput, 'use'], [subjectInput, 'subject'], [scaleInput, 'scale']]) {
    input.addEventListener('input', () => {
      currentCollection()[key] = input.value;
      commit();
    });
  }

  itemsInput.addEventListener('input', () => {
    const collection = currentCollection();
    collection.items = parseItems(itemsInput.value);
    refreshPieceOptions();
    commit();
  });

  styleText.addEventListener('input', () => {
    currentStyle().text = styleText.value;
    commit();
  });

  copyButton.addEventListener('click', async () => {
    if (!output.value) return;
    try {
      await navigator.clipboard.writeText(output.value);
      setStatus('Prompt copied.');
    } catch {
      output.focus();
      output.select();
      setStatus('Copy the selected prompt with your keyboard.');
    }
  });

  saveStyleButton.addEventListener('click', () => {
    const name = styleNameInput.value.trim();
    const body = styleText.value.trim();
    if (!name) {
      setStatus('Choose a name for this style first.', 'error');
      styleNameInput.focus();
      return;
    }
    if (!body) {
      setStatus('The style paragraph cannot be empty.', 'error');
      styleText.focus();
      return;
    }
    if (styles.some(style => style.name.toLowerCase() === name.toLowerCase())) {
      setStatus(`A style named “${name}” already exists. Choose another name.`, 'error');
      styleNameInput.focus();
      return;
    }
    const id = customStyleId(styles, name);
    styles.push({ id, name, group: 'Custom', text: body });
    state.styleId = id;
    styleNameInput.value = '';
    syncControls();
    if (autosave()) setStatus(`Style saved as “${name}”.`);
  });

  resetStyleButton.addEventListener('click', () => {
    const original = DEFAULT_STYLES.find(style => style.id === state.styleId);
    if (!original) return;
    if (!window.confirm(`Reset “${original.name}” to its built-in style text?`)) return;
    const style = currentStyle();
    style.name = original.name;
    style.text = original.text;
    styleText.value = style.text;
    if (autosave()) setStatus(`“${original.name}” reset to its built-in style.`);
    updatePreview();
  });

  deleteStyleButton.addEventListener('click', () => {
    const style = currentStyle();
    if (DEFAULT_STYLES.some(builtIn => builtIn.id === style.id)) return;
    if (!window.confirm(`Delete the custom style “${style.name}”?`)) return;
    styles = styles.filter(item => item.id !== state.styleId);
    state.styleId = styles[0].id;
    ensureSelection();
    syncControls();
    if (autosave()) setStatus(`Deleted the custom style “${style.name}”.`);
  });

  saveCollectionButton.addEventListener('click', () => {
    const name = collectionNameInput.value.trim();
    const collection = currentCollection();
    if (!name) {
      setStatus('Choose a name for this collection first.', 'error');
      collectionNameInput.focus();
      return;
    }
    if (!collection.items.length) {
      setStatus('Add at least one piece before saving this collection.', 'error');
      itemsInput.focus();
      return;
    }
    if (collections.some(item => item.name.toLowerCase() === name.toLowerCase())) {
      setStatus(`A collection named “${name}” already exists. Choose another name.`, 'error');
      collectionNameInput.focus();
      return;
    }
    const id = customCollectionId(collections, name);
    collections.push({
      id,
      name,
      group: 'Custom',
      subject: collection.subject.trim() || `modular ${name.toLowerCase()} pieces`,
      use: collection.use.trim() || 'cozy farming game',
      scale: collection.scale.trim() || 'every piece fits the same 2 meter grid',
      items: [...collection.items],
    });
    state.collectionId = id;
    state.pieceIndex = 0;
    collectionNameInput.value = '';
    syncControls();
    if (autosave()) setStatus(`Collection saved as “${name}”.`);
  });

  resetCollectionButton.addEventListener('click', () => {
    const original = mergeCollections(null).find(collection => collection.id === state.collectionId);
    if (!original) return;
    if (!window.confirm(`Reset “${original.name}” to its built-in pieces, scale and subject?`)) return;
    Object.assign(currentCollection(), clone(original));
    syncControls();
    if (autosave()) setStatus(`“${original.name}” reset to its built-in collection.`);
  });

  deleteCollectionButton.addEventListener('click', () => {
    const collection = currentCollection();
    if (DEFAULT_COLLECTIONS.some(builtIn => builtIn.id === collection.id)) return;
    if (!window.confirm(`Delete the custom collection “${collection.name}”?`)) return;
    collections = collections.filter(item => item.id !== state.collectionId);
    state.collectionId = collections[0].id;
    state.pieceIndex = 0;
    ensureSelection();
    syncControls();
    if (autosave()) setStatus(`Deleted the custom collection “${collection.name}”.`);
  });

  syncControls();
  return { dialog, openButton };
}

if (typeof document !== 'undefined') setupPromptComposer();
