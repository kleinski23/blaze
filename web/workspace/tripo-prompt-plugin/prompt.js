import {
  VIEWS,
  BACKGROUNDS,
  GROUNDS,
  COLUMN_OPTIONS,
  DEFAULT_STYLES,
  DEFAULT_COLLECTIONS,
  DEFAULT_STATE,
} from './presets.js';

export * from './presets.js';

export const STORAGE_KEYS = {
  styles: 'orchard-workspace.composer.styles.v1',
  collections: 'orchard-workspace.composer.collections.v1',
  state: 'orchard-workspace.composer.state.v1',
};

const clone = value => JSON.parse(JSON.stringify(value));
const text = value => typeof value === 'string' ? value.trim() : '';

export function cleanPiece(line) {
  return String(line ?? '')
    .replace(/^\s*\d+\s*[).:-]\s+/, '')
    .replace(/^\s*[-*•]\s+/, '')
    .trim();
}

export function parseItems(value) {
  return String(value ?? '').split(/\r?\n/).map(cleanPiece).filter(Boolean);
}

export function normalizeItems(items) {
  if (typeof items === 'string') return parseItems(items);
  if (!Array.isArray(items)) return [];
  return items.map(cleanPiece).filter(Boolean);
}

export function withArticle(value) {
  const phrase = text(value) || 'cozy farming game';
  return /^(a|an|the|my|our|your|their|this|that|these|those|some|any)\b/i.test(phrase)
    ? phrase
    : 'a ' + phrase;
}

export function stripLeadingArticle(value) {
  return text(value).replace(/^(a|an|the)\s+/i, '');
}

export function normalizeColumns(columns) {
  const value = Number(columns);
  return COLUMN_OPTIONS.includes(value) ? value : 4;
}

export function layoutPhrase(count, columns) {
  const cols = normalizeColumns(columns);
  if (count === 1) return 'placed alone with generous empty space around it';
  if (count <= cols) return `arranged in a single row of ${count} with large empty gaps between them`;
  const rows = Math.ceil(count / cols);
  if (count % cols === 0) {
    return `arranged in ${rows} rows of ${cols} with large empty gaps between them`;
  }
  return `arranged in ${rows} rows of up to ${cols} with large empty gaps between them`;
}

export function mergeStyles(stored) {
  const result = clone(DEFAULT_STYLES);
  if (!Array.isArray(stored)) return result;
  for (const raw of stored) {
    if (!raw || typeof raw.id !== 'string') continue;
    const id = raw.id.trim();
    if (!id) continue;
    const existing = result.find(style => style.id === id);
    const name = text(raw.name);
    const body = typeof raw.text === 'string' ? raw.text.trim() : undefined;
    if (existing) {
      if (name) existing.name = name;
      if (body !== undefined) existing.text = body;
    } else {
      if (!name && body === undefined) continue;
      result.push({
        id,
        name: name || 'Custom style',
        group: text(raw.group) || 'Custom',
        text: body ?? '',
      });
    }
  }
  return result;
}

export function mergeCollections(stored) {
  const result = clone(DEFAULT_COLLECTIONS);
  if (!Array.isArray(stored)) return result;
  const builtIns = new Set(DEFAULT_COLLECTIONS.map(collection => collection.id));
  for (const raw of stored) {
    if (!raw || typeof raw.id !== 'string') continue;
    const id = raw.id.trim();
    if (!id) continue;
    const items = normalizeItems(raw.items);
    const hasItems = Array.isArray(raw.items) || typeof raw.items === 'string';
    const field = (key, fallback) => typeof raw[key] === 'string' ? raw[key].trim() : fallback;
    const existing = result.find(collection => collection.id === id);
    if (builtIns.has(id) && existing) {
      existing.subject = field('subject', existing.subject);
      existing.use = field('use', existing.use);
      existing.scale = field('scale', existing.scale);
      if (hasItems) existing.items = items;
      continue;
    }
    if (!existing) {
      const name = text(raw.name);
      if (!name) continue;
      result.push({
        id,
        name,
        group: text(raw.group) || 'Custom',
        subject: field('subject', `modular ${name.toLowerCase()} pieces`),
        use: field('use', 'cozy farming game'),
        scale: field('scale', 'every piece fits the same 2 meter grid'),
        items: hasItems ? items : [],
      });
    } else {
      if (text(raw.name)) existing.name = text(raw.name);
      existing.group = text(raw.group) || existing.group;
      existing.subject = field('subject', existing.subject);
      existing.use = field('use', existing.use);
      existing.scale = field('scale', existing.scale);
      if (hasItems) existing.items = items;
    }
  }
  return result;
}

export function customStyleId(styles, name) {
  const base = 'custom-' + (text(name).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'style');
  let id = base;
  for (let suffix = 2; styles.some(style => style.id === id); suffix++) id = `${base}-${suffix}`;
  return id;
}

export function customCollectionId(collections, name) {
  const base = 'custom-' + (text(name).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'collection');
  let id = base;
  for (let suffix = 2; collections.some(collection => collection.id === id); suffix++) id = `${base}-${suffix}`;
  return id;
}

export function normalizeState(raw, collections = DEFAULT_COLLECTIONS, styles = DEFAULT_STYLES) {
  const state = { ...DEFAULT_STATE };
  if (!raw || typeof raw !== 'object') return state;
  if (collections.some(collection => collection.id === raw.collectionId)) state.collectionId = raw.collectionId;
  if (styles.some(style => style.id === raw.styleId)) state.styleId = raw.styleId;
  if (raw.mode === 'sheet' || raw.mode === 'single') state.mode = raw.mode;
  state.columns = normalizeColumns(raw.columns);
  if (VIEWS.includes(raw.view)) state.view = raw.view;
  if (BACKGROUNDS.includes(raw.background)) state.background = raw.background;
  if (GROUNDS.includes(raw.ground)) state.ground = raw.ground;
  const collection = collections.find(collection => collection.id === state.collectionId) ?? collections[0];
  const pieces = collection?.items ?? [];
  const index = Number(raw.pieceIndex);
  state.pieceIndex = Number.isInteger(index) ? Math.max(0, Math.min(index, Math.max(0, pieces.length - 1))) : 0;
  return state;
}

export function composePrompt({
  collection,
  style,
  items,
  mode = 'sheet',
  use,
  subject,
  scale,
  columns = 4,
  view = VIEWS[0],
  background = BACKGROUNDS[0],
  ground = GROUNDS[0],
  pieceIndex = 0,
} = {}) {
  const pieces = normalizeItems(items ?? collection?.items ?? []);
  const styleText = text(typeof style === 'string' ? style : style?.text);
  const usePhrase = text(use) || text(collection?.use) || 'cozy game';
  const subjectPhrase = text(subject) || text(collection?.subject) || 'modular building pieces';
  const scalePhrase = text(scale) || text(collection?.scale) || 'every piece fits the same 2 meter grid';
  const presentation = [text(view), text(background), text(ground)].filter(Boolean).join(', ');
  if (!pieces.length || !styleText) return '';
  if (mode === 'single') {
    const index = Math.max(0, Math.min(Number.isInteger(pieceIndex) ? pieceIndex : 0, pieces.length - 1));
    const piece = stripLeadingArticle(pieces[index]);
    const header = `A clean 3D model of one standalone ${piece} for ${withArticle(usePhrase)}, sized to the same scale grid where ${scalePhrase}, ${presentation}.`;
    return [header, styleText, 'One isolated piece, fully separate, not touching anything else.'].join('\n');
  }
  const header = `A clean 3D model sheet of ${pieces.length} separate ${subjectPhrase} for ${withArticle(usePhrase)}, ${layoutPhrase(pieces.length, columns)}, all on the same scale grid where ${scalePhrase}, ${presentation}.`;
  return [
    header,
    styleText,
    ...pieces.map((piece, index) => `${index + 1}) ${piece}`),
    'Each piece fully separate, not touching.',
  ].join('\n');
}
