const NS = 'tripoPromptHelper';
const PANEL_ID = 'tripo-prompts';
const STORAGE_KEY = 'dsh.tripo-prompt-helper.library.v1';
const { useState, useEffect, useRef, useSyncExternalStore } = React;

const EN = {
  panel: 'Tripo prompts',
  title: 'Tripo prompt helper',
  subtitle: 'Compose modular asset-sheet prompts for Tripo',
  libraryCount: '{collections} collections · {styles} styles',
  autosaveHint: 'Changes save automatically in this browser. Reset restores a built-in; creating a custom copy keeps this version under a new name.',
  recipe: 'Recipe',
  subjectCard: 'Subject & scale',
  styleSection: 'Style',
  pieces: 'Pieces',
  preview: 'Prompt preview',
  collection: 'Collection',
  style: 'Style',
  output: 'Output',
  columns: 'Columns',
  piece: 'Piece',
  view: 'View',
  background: 'Background',
  ground: 'Ground',
  madeFor: 'Made for',
  subject: 'Subject phrase',
  scale: 'Scale rule',
  styleParagraph: 'Style paragraph',
  saveStyleAs: 'Create custom style from this',
  saveStyle: 'Create custom style',
  resetBuiltInStyle: 'Reset built-in style',
  deleteCustomStyle: 'Delete custom style',
  pieceList: 'Piece list',
  piecesHint: 'One piece per line. Numbers, counts and spacing are added when the prompt is composed.',
  saveCollectionAs: 'Create custom collection from this',
  saveCollection: 'Create custom collection',
  resetBuiltInCollection: 'Reset built-in collection',
  deleteCustomCollection: 'Delete custom collection',
  copyPrompt: 'Copy prompt',
  previewLabel: 'Composed Tripo prompt',
  styleNamePlaceholder: 'e.g. Autumn orchard',
  collectionNamePlaceholder: 'e.g. Market stalls',
  needPieces: 'Add at least one piece to generate a prompt.',
  needStyle: 'Add a style paragraph to generate a prompt.',
  sheetSummary: '{collection} · {rows} · {pieces}',
  rowCount: '{count} rows',
  rowCountOne: '1 row',
  singleSummary: '{collection} · {piece}',
  pieceCount: '{count} pieces',
  pieceCountOne: '1 piece',
  singleAsset: 'Single asset',
  collectionEdited: 'Collection edited',
  styleEdited: 'Style edited',
  perRow: '{count} per row',
  modeSheet: 'Sheet of separate pieces',
  modeSingle: 'One piece at a time',
  viewFront: 'Front three-quarter view',
  viewBack: 'Back three-quarter view',
  viewIsometric: 'Isometric three-quarter view',
  viewStraight: 'Straight-on front view',
  viewTopDown: 'Top-down view',
  backgroundPlainWhite: 'Plain white background',
  backgroundLightGrey: 'Soft light-grey background',
  backgroundTransparent: 'Transparent background',
  backgroundDark: 'Dark charcoal background',
  groundNone: 'No ground plane',
  groundShadow: 'Subtle contact shadows only',
  groundPlane: 'Plain neutral ground plane',
  groupBuildings: 'Buildings',
  groupInteriors: 'Interiors',
  groupOutdoors: 'Outdoors',
  groupMaterials: 'Materials',
  groupWatercraft: 'Watercraft',
  groupProps: 'Props',
  groupSignature: 'Signature styles',
  groupMaterialStudies: 'Material studies',
  groupCustom: 'Custom',
  groupCollections: 'Collections',
  groupStyles: 'Styles',
  copied: 'Prompt copied.',
  copyFallback: 'Copy the selected prompt with your keyboard.',
  styleNameFirst: 'Choose a name for this style first.',
  styleEmpty: 'The style paragraph cannot be empty.',
  styleExists: 'A style named “{name}” already exists. Choose another name.',
  styleSaved: 'Created the custom style “{name}”.',
  styleReset: '“{name}” reset to its built-in style.',
  confirmResetStyle: 'Reset “{name}” to its built-in style text?',
  styleDeleted: 'Deleted the custom style “{name}”.',
  confirmDeleteStyle: 'Delete the custom style “{name}”?',
  collectionNameFirst: 'Choose a name for this collection first.',
  collectionNoPieces: 'Add at least one piece before saving this collection.',
  collectionExists: 'A collection named “{name}” already exists. Choose another name.',
  collectionSaved: 'Created the custom collection “{name}”.',
  collectionReset: '“{name}” reset to its built-in collection.',
  confirmResetCollection: 'Reset “{name}” to its built-in pieces, scale and subject?',
  collectionDeleted: 'Deleted the custom collection “{name}”.',
  confirmDeleteCollection: 'Delete the custom collection “{name}”?',
  cancel: 'Cancel',
  resetAction: 'Reset',
  deleteAction: 'Delete',
  storageError: 'This browser cannot save prompt-helper changes. Copy the prompt before leaving.',
};

const ZH = {
  panel: 'Tripo 提示词',
  title: 'Tripo 提示词助手',
  subtitle: '为 Tripo 组合模块化资产表提示词',
  libraryCount: '{collections} 个资产集 · {styles} 种风格',
  autosaveHint: '修改会自动保存在此浏览器中。重置可恢复内置内容；另存为自定义副本即可在新名称下保留此版本。',
  recipe: '方案',
  subjectCard: '主体与比例',
  styleSection: '风格',
  pieces: '零件清单',
  preview: '提示词预览',
  collection: '资产集',
  style: '风格',
  output: '输出方式',
  columns: '列数',
  piece: '零件',
  view: '视角',
  background: '背景',
  ground: '地面',
  madeFor: '用途',
  subject: '主体短语',
  scale: '比例规则',
  styleParagraph: '风格段落',
  saveStyleAs: '由此创建自定义风格',
  saveStyle: '创建自定义风格',
  resetBuiltInStyle: '重置内置风格',
  deleteCustomStyle: '删除自定义风格',
  pieceList: '零件列表',
  piecesHint: '每行一个零件。组合提示词时会自动添加编号、数量和间距。',
  saveCollectionAs: '由此创建自定义资产集',
  saveCollection: '创建自定义资产集',
  resetBuiltInCollection: '重置内置资产集',
  deleteCustomCollection: '删除自定义资产集',
  copyPrompt: '复制提示词',
  previewLabel: '已组合的 Tripo 提示词',
  styleNamePlaceholder: '例如：秋日果园',
  collectionNamePlaceholder: '例如：集市摊位',
  needPieces: '至少添加一个零件才能生成提示词。',
  needStyle: '添加风格段落才能生成提示词。',
  sheetSummary: '{collection} · {rows} · {pieces}',
  rowCount: '{count} 行',
  rowCountOne: '1 行',
  singleSummary: '{collection} · {piece}',
  pieceCount: '{count} 件',
  pieceCountOne: '1 件',
  singleAsset: '单件资产',
  collectionEdited: '资产集已修改',
  styleEdited: '风格已修改',
  perRow: '每行 {count} 个',
  modeSheet: '分开零件的图集',
  modeSingle: '逐个生成单件',
  viewFront: '正面四分之三视角',
  viewBack: '背面四分之三视角',
  viewIsometric: '等距四分之三视角',
  viewStraight: '正面平视',
  viewTopDown: '俯视图',
  backgroundPlainWhite: '纯白背景',
  backgroundLightGrey: '柔和浅灰背景',
  backgroundTransparent: '透明背景',
  backgroundDark: '深炭灰背景',
  groundNone: '无地面',
  groundShadow: '仅轻微接触阴影',
  groundPlane: '素色中性地面',
  groupBuildings: '建筑',
  groupInteriors: '室内',
  groupOutdoors: '户外',
  groupMaterials: '材料',
  groupWatercraft: '船只',
  groupProps: '道具',
  groupSignature: '招牌风格',
  groupMaterialStudies: '材质研究',
  groupCustom: '自定义',
  groupCollections: '资产集',
  groupStyles: '风格',
  copied: '提示词已复制。',
  copyFallback: '请用键盘复制选中的提示词。',
  styleNameFirst: '请先为这个风格命名。',
  styleEmpty: '风格段落不能为空。',
  styleExists: '名为“{name}”的风格已存在，请换一个名称。',
  styleSaved: '已创建自定义风格“{name}”。',
  styleReset: '已重置内置风格“{name}”。',
  confirmResetStyle: '将“{name}”重置为内置风格文本？',
  styleDeleted: '已删除自定义风格“{name}”。',
  confirmDeleteStyle: '删除自定义风格“{name}”？',
  collectionNameFirst: '请先为这个资产集命名。',
  collectionNoPieces: '保存资产集前至少添加一个零件。',
  collectionExists: '名为“{name}”的资产集已存在，请换一个名称。',
  collectionSaved: '已创建自定义资产集“{name}”。',
  collectionReset: '已重置内置资产集“{name}”。',
  confirmResetCollection: '将“{name}”重置为内置零件、比例和主体？',
  collectionDeleted: '已删除自定义资产集“{name}”。',
  confirmDeleteCollection: '删除自定义资产集“{name}”？',
  cancel: '取消',
  resetAction: '重置',
  deleteAction: '删除',
  storageError: '此浏览器无法保存提示词助手的修改。离开前请复制提示词。',
};

const VIEW_KEYS = {
  'front three-quarter view': 'viewFront',
  'back three-quarter view': 'viewBack',
  'isometric three-quarter view': 'viewIsometric',
  'straight-on front view': 'viewStraight',
  'top-down view': 'viewTopDown',
};
const BACKGROUND_KEYS = {
  'plain white background': 'backgroundPlainWhite',
  'soft light-grey background': 'backgroundLightGrey',
  'transparent background': 'backgroundTransparent',
  'dark charcoal background': 'backgroundDark',
};
const GROUND_KEYS = {
  'no ground plane': 'groundNone',
  'subtle contact shadows only, no visible ground': 'groundShadow',
  'plain neutral ground plane': 'groundPlane',
};
const MODE_KEYS = { sheet: 'modeSheet', single: 'modeSingle' };
const GROUP_KEYS = {
  Buildings: 'groupBuildings',
  Interiors: 'groupInteriors',
  Outdoors: 'groupOutdoors',
  Materials: 'groupMaterials',
  Watercraft: 'groupWatercraft',
  Props: 'groupProps',
  'Signature styles': 'groupSignature',
  'Material studies': 'groupMaterialStudies',
  Custom: 'groupCustom',
  Collections: 'groupCollections',
  Styles: 'groupStyles',
};

const CSS = `
  .tph-root,.tph-root *{box-sizing:border-box;}
  .tph-root{display:flex;flex-direction:column;height:100%;min-width:0;min-height:0;container-type:inline-size;container-name:tph-root;
    background:var(--dsw-alias-bg-base, Canvas);color:var(--dsw-alias-label-primary, CanvasText);}
  .tph-head{display:flex;align-items:center;gap:10px;flex:none;min-height:54px;padding:8px 16px;
    background:var(--dsw-alias-bg-layer-1, Canvas);border-bottom:1px solid var(--dsw-alias-border-l1, GrayText);}
  .tph-titles{display:grid;gap:1px;min-width:0;}
  .tph-title{margin:0;font-size:14px;font-weight:600;line-height:1.25;letter-spacing:.01em;white-space:nowrap;}
  .tph-sub{font-size:11px;color:var(--dsw-alias-label-secondary, GrayText);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
  .tph-pill{margin-left:auto;display:inline-flex;align-items:center;min-height:24px;padding:0 9px;border-radius:999px;
    border:1px solid var(--dsw-alias-border-l1, GrayText);font-size:11px;color:var(--dsw-alias-label-secondary, GrayText);white-space:nowrap;}
  .tph-scroll{flex:1 1 auto;min-height:0;overflow-y:auto;padding:16px 20px 28px;}
  .tph-layout{display:grid;grid-template-columns:minmax(0, 480px) minmax(0, 1fr);gap:16px;align-items:start;
    width:100%;max-width:1280px;margin:0 auto;}
  .tph-form{display:grid;gap:12px;min-width:0;}
  .tph-card{display:grid;gap:10px;min-width:0;padding:12px 12px 14px;border:1px solid var(--dsw-alias-border-l1, GrayText);
    border-radius:10px;background:var(--dsw-alias-bg-layer-1, Canvas);}
  .tph-card h2{margin:0;font-size:11px;font-weight:600;letter-spacing:.08em;text-transform:uppercase;
    color:var(--dsw-alias-label-secondary, GrayText);}
  .tph-card-head{display:flex;align-items:center;justify-content:space-between;gap:8px;}
  .tph-edited{flex:none;padding:1px 7px;border:1px solid var(--dsw-alias-state-warn-primary, GrayText);border-radius:999px;
    font-size:10px;font-weight:600;letter-spacing:.04em;text-transform:uppercase;color:var(--dsw-alias-state-warn-primary, GrayText);white-space:nowrap;}
  .tph-grid2{display:grid;grid-template-columns:repeat(2, minmax(0, 1fr));gap:8px 10px;align-items:end;}
  .tph-field{display:grid;gap:4px;min-width:0;font-size:11px;color:var(--dsw-alias-label-secondary, GrayText);}
  .tph-field > span{line-height:1.3;}
  .tph-input,.tph-select,.tph-textarea{width:100%;min-width:0;font:inherit;font-size:12px;
    color:var(--dsw-alias-label-primary, CanvasText);background:var(--dsw-alias-bg-base, Canvas);
    border:1px solid var(--dsw-alias-border-l1, GrayText);border-radius:6px;padding:0 8px;min-height:30px;}
  .tph-textarea{display:block;padding:6px 8px;line-height:1.45;resize:vertical;}
  .tph-select{cursor:pointer;}
  .tph-input:focus,.tph-select:focus,.tph-textarea:focus{outline:2px solid var(--dsw-alias-brand-primary, CanvasText);outline-offset:1px;}
  .tph-input::placeholder,.tph-textarea::placeholder{color:var(--dsw-alias-label-secondary, GrayText);opacity:.8;}
  .tph-input[aria-invalid="true"],.tph-textarea[aria-invalid="true"]{border-color:var(--dsw-alias-state-error-primary, GrayText);}
  .tph-save-row{display:grid;grid-template-columns:minmax(0, 1fr) auto;align-items:end;gap:6px;}
  .tph-button-row{display:flex;flex-wrap:wrap;gap:6px;}
  .tph-btn{display:inline-flex;align-items:center;justify-content:center;gap:6px;min-height:30px;padding:0 11px;
    border:1px solid var(--dsw-alias-border-l1, GrayText);border-radius:7px;background:var(--dsw-alias-bg-layer-2, Canvas);
    color:var(--dsw-alias-label-primary, CanvasText);font:inherit;font-size:12px;cursor:pointer;white-space:nowrap;}
  .tph-btn:hover:not(:disabled){border-color:var(--dsw-alias-border-l2, CanvasText);}
  .tph-btn:focus-visible{outline:2px solid var(--dsw-alias-brand-primary, CanvasText);outline-offset:1px;}
  .tph-btn:disabled{opacity:.5;cursor:default;}
  .tph-btn.primary{border-color:var(--dsw-alias-brand-primary, CanvasText);color:var(--dsw-alias-brand-primary, CanvasText);font-weight:600;}
  .tph-btn.primary:hover:not(:disabled){background:var(--dsw-alias-bg-layer-1, Canvas);}
  .tph-note{margin:0;font-size:11px;line-height:1.5;color:var(--dsw-alias-label-secondary, GrayText);}
  .tph-compact{display:none;align-items:center;gap:10px;position:sticky;top:0;z-index:2;max-width:1280px;margin:0 auto 12px;
    padding:8px 10px;border:1px solid var(--dsw-alias-border-l1, GrayText);border-radius:8px;background:var(--dsw-alias-bg-layer-1, Canvas);}
  .tph-compact-info{flex:1;min-width:0;display:grid;gap:2px;}
  .tph-compact-summary{font-size:11px;line-height:1.4;color:var(--dsw-alias-label-secondary, GrayText);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
  .tph-compact-status{font-size:11px;line-height:1.4;color:var(--dsw-alias-label-secondary, GrayText);overflow-wrap:anywhere;}
  .tph-compact-status[data-tone="error"]{color:var(--dsw-alias-state-error-primary, GrayText);}
  .tph-compact-status[data-tone="success"]{color:var(--dsw-alias-state-success-primary, GrayText);}
  .tph-compact .tph-btn{flex:none;}
  .tph-preview{display:flex;flex-direction:column;gap:10px;align-self:start;min-width:0;padding:12px 12px 14px;
    position:sticky;top:0;max-height:calc(100dvh - 120px);overflow-y:auto;border:1px solid var(--dsw-alias-border-l1, GrayText);
    border-radius:10px;background:var(--dsw-alias-bg-layer-1, Canvas);}
  .tph-preview-head{display:flex;align-items:flex-start;justify-content:space-between;gap:10px;}
  .tph-preview h2{margin:0;font-size:13px;font-weight:600;}
  .tph-summary{margin:2px 0 0;font-size:11px;line-height:1.4;color:var(--dsw-alias-label-secondary, GrayText);overflow-wrap:anywhere;}
  .tph-badge{flex:none;display:inline-flex;align-items:center;min-height:24px;padding:0 8px;border-radius:999px;
    border:1px solid var(--dsw-alias-border-l1, GrayText);background:var(--dsw-alias-bg-layer-2, Canvas);
    font-size:11px;color:var(--dsw-alias-label-secondary, GrayText);white-space:nowrap;}
  .tph-output{display:block;width:100%;min-height:320px;height:clamp(300px, 54vh, 540px);padding:8px 10px;resize:vertical;
    border:1px solid var(--dsw-alias-border-l1, GrayText);border-radius:8px;background:var(--dsw-alias-bg-base, Canvas);
    color:var(--dsw-alias-label-primary, CanvasText);font:12px/1.5 ui-monospace, Consolas, "Liberation Mono", monospace;
    white-space:pre-wrap;}
  .tph-copy-row{display:flex;align-items:center;gap:8px;}
  .tph-status{margin:0;min-height:18px;font-size:11px;line-height:1.4;color:var(--dsw-alias-label-secondary, GrayText);overflow-wrap:anywhere;}
  .tph-status[data-tone="error"]{color:var(--dsw-alias-state-error-primary, GrayText);}
  .tph-status[data-tone="success"]{color:var(--dsw-alias-state-success-primary, GrayText);}
  .tph-inline-status{margin:0;font-size:11px;line-height:1.4;color:var(--dsw-alias-label-secondary, GrayText);overflow-wrap:anywhere;}
  .tph-inline-status[data-tone="error"]{color:var(--dsw-alias-state-error-primary, GrayText);}
  .tph-inline-status[data-tone="success"]{color:var(--dsw-alias-state-success-primary, GrayText);}
  .tph-sr{position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(50%);white-space:nowrap;border:0;}
  .tph-confirm{margin:auto;padding:0;border:0;background:none;color:inherit;width:min(420px, calc(100vw - 32px));}
  .tph-confirm::backdrop{background:color-mix(in srgb, var(--dsw-alias-bg-base, Canvas) 72%, transparent);}
  .tph-confirm-card{display:grid;gap:14px;padding:16px;border:1px solid var(--dsw-alias-border-l2, GrayText);border-radius:12px;
    background:var(--dsw-alias-bg-overlay, Canvas);color:var(--dsw-alias-label-primary, CanvasText);}
  .tph-confirm-card h2{margin:0;font-size:14px;font-weight:600;line-height:1.35;}
  .tph-confirm-actions{display:flex;justify-content:flex-end;flex-wrap:wrap;gap:6px;}
  @container tph-root (max-width: 940px){
    .tph-layout{grid-template-columns:minmax(0, 1fr);}
    .tph-preview{position:static;max-height:none;overflow:visible;}
    .tph-compact{display:flex;}
  }
  @media (max-width: 940px){
    .tph-layout{grid-template-columns:minmax(0, 1fr);}
    .tph-preview{position:static;max-height:none;overflow:visible;}
    .tph-compact{display:flex;}
  }
  @container tph-root (max-width: 620px){
    .tph-head{flex-wrap:wrap;padding:8px 12px;}
    .tph-pill{margin-left:0;}
    .tph-scroll{padding:12px 12px 24px;}
    .tph-grid2{grid-template-columns:minmax(0, 1fr);}
    .tph-save-row{grid-template-columns:minmax(0, 1fr);}
    .tph-save-row .tph-btn{width:100%;}
  }
  @media (max-width: 620px){
    .tph-head{flex-wrap:wrap;padding:8px 12px;}
    .tph-pill{margin-left:0;}
    .tph-scroll{padding:12px 12px 24px;}
    .tph-grid2{grid-template-columns:minmax(0, 1fr);}
    .tph-save-row{grid-template-columns:minmax(0, 1fr);}
    .tph-save-row .tph-btn{width:100%;}
  }
`;

function readLibrary() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const saved = raw ? JSON.parse(raw) : null;
    const styles = mergeStyles(saved && saved.styles);
    const collections = mergeCollections(saved && saved.collections);
    const state = normalizeState(saved && saved.state, collections, styles);
    return { styles, collections, state };
  } catch {
    return { styles: mergeStyles(null), collections: mergeCollections(null), state: normalizeState(null) };
  }
}

function optionGroups(entries) {
  const groups = new Map();
  for (const [value, label, group] of entries) {
    const heading = group || 'Collections';
    if (!groups.has(heading)) groups.set(heading, []);
    groups.get(heading).push([value, label]);
  }
  return [...groups];
}

function groupLabel(group, t) {
  const key = GROUP_KEYS[group];
  return key ? t(key) : group;
}

function renderOptionGroups(groups, t) {
  return groups.map(([group, options]) => h('optgroup', { key: group, label: groupLabel(group, t) },
    options.map(([value, label]) => h('option', { key: value, value }, label))));
}

function PromptMark(props) {
  const size = props && props.size ? props.size : 22;
  return h('svg', {
    width: size, height: size, viewBox: '0 0 36 36', 'aria-hidden': 'true', focusable: 'false',
    style: { display: 'block', flex: 'none' },
  },
    h('rect', { x: 5, y: 4, width: 20, height: 25, rx: 4, fill: '#3f6f8f', transform: 'rotate(-7 15 16.5)' }),
    h('rect', { x: 11, y: 8, width: 20, height: 24, rx: 4, fill: '#f3e7cb', stroke: '#b98b4c', strokeWidth: 1.2 }),
    h('path', {
      d: 'M15 15h12M15 19.5h9M15 24h6', fill: 'none', stroke: '#2d4357',
      strokeWidth: 1.8, strokeLinecap: 'round',
    }),
    h('path', {
      d: 'M27.5 5.5l1.3 3.1 3.1 1.3-3.1 1.3-1.3 3.1-1.3-3.1-3.1-1.3 3.1-1.3z',
      fill: '#e0a13e',
    })
  );
}

function PromptIcon(props) {
  return h(PromptMark, { size: props && props.size ? props.size : 18 });
}

function Field(props) {
  return h('label', { className: 'tph-field' }, h('span', null, props.label), props.children);
}

function Panel(props) {
  const { t, localeStore } = props;
  const localeRevision = useSyncExternalStore(localeStore.subscribe, localeStore.get, localeStore.get);
  const [data, setData] = useState(readLibrary);
  const initialCollection = data.collections.find(item => item.id === data.state.collectionId) || data.collections[0];
  const [itemsDraft, setItemsDraft] = useState(() => initialCollection.items.join('\n'));
  const [notice, setNotice] = useState(null);
  const [styleName, setStyleName] = useState('');
  const [collectionName, setCollectionName] = useState('');
  const [storageError, setStorageError] = useState(false);
  const [confirmState, setConfirmState] = useState(null);
  const outputRef = useRef(null);
  const confirmRef = useRef(null);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
      setStorageError(false);
    } catch {
      setStorageError(true);
    }
  }, [data]);

  useEffect(() => {
    if (!confirmState) return;
    const dialog = confirmRef.current;
    if (dialog && !dialog.open) dialog.showModal();
  }, [confirmState]);

  const collection = data.collections.find(item => item.id === data.state.collectionId) || data.collections[0];
  const style = data.styles.find(item => item.id === data.state.styleId) || data.styles[0];
  const items = collection.items;
  const pieceIndex = Math.max(0, Math.min(data.state.pieceIndex, Math.max(0, items.length - 1)));
  const builtInStyle = DEFAULT_STYLES.some(item => item.id === style.id);
  const builtInCollection = DEFAULT_COLLECTIONS.some(item => item.id === collection.id);
  const prompt = composePrompt({
    collection,
    style,
    mode: data.state.mode,
    columns: data.state.columns,
    view: data.state.view,
    background: data.state.background,
    ground: data.state.ground,
    pieceIndex,
  });
  const rows = Math.ceil(items.length / data.state.columns);
  const rowsLabel = rows === 1 ? t('rowCountOne') : t('rowCount', { count: rows });
  const piecesLabel = items.length === 1 ? t('pieceCountOne') : t('pieceCount', { count: items.length });
  const summary = !prompt
    ? (items.length ? t('needStyle') : t('needPieces'))
    : data.state.mode === 'single'
      ? t('singleSummary', { collection: collection.name, piece: items[pieceIndex] })
      : t('sheetSummary', { collection: collection.name, rows: rowsLabel, pieces: piecesLabel });
  const badge = data.state.mode === 'single' ? t('singleAsset') : piecesLabel;
  const defaultStyle = DEFAULT_STYLES.find(item => item.id === style.id);
  const styleEdited = Boolean(defaultStyle && (style.text !== defaultStyle.text || style.name !== defaultStyle.name));
  const defaultCollection = DEFAULT_COLLECTIONS.find(item => item.id === collection.id);
  const collectionEdited = Boolean(defaultCollection && (
    collection.subject !== defaultCollection.subject ||
    collection.use !== defaultCollection.use ||
    collection.scale !== defaultCollection.scale ||
    collection.items.length !== defaultCollection.items.length ||
    collection.items.some((item, index) => item !== defaultCollection.items[index])
  ));
  const storageNotice = storageError ? { key: 'storageError', tone: 'error' } : null;
  const status = storageNotice || notice;
  const statusText = status ? t(status.key, status.params) : '';
  const styleNotice = !storageError && notice && notice.area === 'style' ? notice : null;
  const collectionNotice = !storageError && notice && notice.area === 'collection' ? notice : null;
  const previewNotice = storageNotice || (notice && notice.area === 'copy' ? notice : null);
  const compactNotice = previewNotice;
  const styleNoticeText = styleNotice ? t(styleNotice.key, styleNotice.params) : '';
  const collectionNoticeText = collectionNotice ? t(collectionNotice.key, collectionNotice.params) : '';
  const previewNoticeText = previewNotice ? t(previewNotice.key, previewNotice.params) : '';
  const previewNoticeTone = previewNotice && previewNotice.tone ? previewNotice.tone : '';
  const compactNoticeText = compactNotice ? t(compactNotice.key, compactNotice.params) : '';
  const compactNoticeTone = compactNotice && compactNotice.tone ? compactNotice.tone : '';
  const styleNameInvalid = Boolean(styleNotice && (styleNotice.key === 'styleNameFirst' || styleNotice.key === 'styleExists'));
  const styleBodyInvalid = Boolean(styleNotice && styleNotice.key === 'styleEmpty');
  const collectionNameInvalid = Boolean(collectionNotice && (collectionNotice.key === 'collectionNameFirst' || collectionNotice.key === 'collectionExists'));
  const collectionItemsInvalid = Boolean(collectionNotice && collectionNotice.key === 'collectionNoPieces');

  const collectionGroups = optionGroups(data.collections.map(item => [item.id, item.name, item.group || 'Collections']));
  const styleGroups = optionGroups(data.styles.map(item => [item.id, item.name, item.group || 'Styles']));

  function edit(updater) {
    setNotice(null);
    setData(updater);
  }

  function fail(key, params, area) {
    setNotice({ key, params, tone: 'error', area });
  }

  function onCollectionChange(event) {
    const next = data.collections.find(item => item.id === event.target.value);
    if (!next) return;
    setNotice(null);
    setItemsDraft(next.items.join('\n'));
    setData(previous => ({
      ...previous,
      state: { ...previous.state, collectionId: next.id, pieceIndex: 0 },
    }));
  }

  function onStyleChange(event) {
    const id = event.target.value;
    edit(previous => ({ ...previous, state: { ...previous.state, styleId: id } }));
  }

  function onModeChange(event) {
    const mode = event.target.value === 'single' ? 'single' : 'sheet';
    edit(previous => ({ ...previous, state: { ...previous.state, mode } }));
  }

  function onColumnsChange(event) {
    const columns = Number(event.target.value);
    edit(previous => ({ ...previous, state: { ...previous.state, columns } }));
  }

  function onPieceChange(event) {
    const piece = Number(event.target.value) || 0;
    edit(previous => ({ ...previous, state: { ...previous.state, pieceIndex: piece } }));
  }

  function onPresentationChange(field) {
    return event => {
      const value = event.target.value;
      edit(previous => ({ ...previous, state: { ...previous.state, [field]: value } }));
    };
  }

  function onCollectionFieldChange(field) {
    return event => {
      const value = event.target.value;
      edit(previous => ({
        ...previous,
        collections: previous.collections.map(item => item.id === collection.id ? { ...item, [field]: value } : item),
      }));
    };
  }

  function onStyleTextChange(event) {
    const value = event.target.value;
    edit(previous => ({
      ...previous,
      styles: previous.styles.map(item => item.id === style.id ? { ...item, text: value } : item),
    }));
  }

  function onItemsChange(event) {
    const value = event.target.value;
    const nextItems = parseItems(value);
    setItemsDraft(value);
    setNotice(null);
    setData(previous => ({
      ...previous,
      collections: previous.collections.map(item => item.id === collection.id ? { ...item, items: nextItems } : item),
      state: {
        ...previous.state,
        pieceIndex: Math.min(previous.state.pieceIndex, Math.max(0, nextItems.length - 1)),
      },
    }));
  }

  function saveStyle() {
    const name = styleName.trim();
    const body = style.text.trim();
    if (!name) {
      fail('styleNameFirst', undefined, 'style');
      return;
    }
    if (!body) {
      fail('styleEmpty', undefined, 'style');
      return;
    }
    if (data.styles.some(item => item.name.toLowerCase() === name.toLowerCase())) {
      fail('styleExists', { name }, 'style');
      return;
    }
    const id = customStyleId(data.styles, name);
    setData(previous => ({
      ...previous,
      styles: [...previous.styles, { id, name, group: 'Custom', text: body }],
      state: { ...previous.state, styleId: id },
    }));
    setStyleName('');
    setNotice({ key: 'styleSaved', params: { name }, tone: 'success', area: 'style' });
  }

  function saveStyleOnEnter(event) {
    if (event.key === 'Enter' && !event.isComposing) {
      event.preventDefault();
      saveStyle();
    }
  }

  function onStyleNameChange(event) {
    setStyleName(event.target.value);
    setNotice(current => current && current.area === 'style' ? null : current);
  }

  function resetStyle() {
    const original = DEFAULT_STYLES.find(item => item.id === style.id);
    if (!original) return;
    setConfirmState({
      titleKey: 'confirmResetStyle',
      params: { name: original.name },
      actionKey: 'resetAction',
      onConfirm: () => {
        setData(previous => ({
          ...previous,
          styles: previous.styles.map(item => item.id === style.id ? { ...item, name: original.name, text: original.text } : item),
        }));
        setNotice({ key: 'styleReset', params: { name: original.name }, tone: 'success', area: 'style' });
      },
    });
  }

  function deleteStyle() {
    if (builtInStyle) return;
    const name = style.name;
    const remaining = data.styles.filter(item => item.id !== style.id);
    const fallback = remaining.find(item => item.id === DEFAULT_STYLES[0].id) || remaining[0];
    setConfirmState({
      titleKey: 'confirmDeleteStyle',
      params: { name },
      actionKey: 'deleteAction',
      onConfirm: () => {
        setData(previous => ({
          ...previous,
          styles: previous.styles.filter(item => item.id !== style.id),
          state: { ...previous.state, styleId: fallback.id },
        }));
        setNotice({ key: 'styleDeleted', params: { name }, tone: 'success', area: 'style' });
      },
    });
  }

  function saveCollection() {
    const name = collectionName.trim();
    if (!name) {
      fail('collectionNameFirst', undefined, 'collection');
      return;
    }
    if (!collection.items.length) {
      fail('collectionNoPieces', undefined, 'collection');
      return;
    }
    if (data.collections.some(item => item.name.toLowerCase() === name.toLowerCase())) {
      fail('collectionExists', { name }, 'collection');
      return;
    }
    const id = customCollectionId(data.collections, name);
    const nextCollection = {
      id,
      name,
      group: 'Custom',
      subject: collection.subject.trim() || `modular ${name.toLowerCase()} pieces`,
      use: collection.use.trim() || 'cozy farming game',
      scale: collection.scale.trim() || 'every piece fits the same 2 meter grid',
      items: [...collection.items],
    };
    setData(previous => ({
      ...previous,
      collections: [...previous.collections, nextCollection],
      state: { ...previous.state, collectionId: id, pieceIndex: 0 },
    }));
    setItemsDraft(nextCollection.items.join('\n'));
    setCollectionName('');
    setNotice({ key: 'collectionSaved', params: { name }, tone: 'success', area: 'collection' });
  }

  function saveCollectionOnEnter(event) {
    if (event.key === 'Enter' && !event.isComposing) {
      event.preventDefault();
      saveCollection();
    }
  }

  function onCollectionNameChange(event) {
    setCollectionName(event.target.value);
    setNotice(current => current && current.area === 'collection' ? null : current);
  }

  function resetCollection() {
    const original = mergeCollections(null).find(item => item.id === collection.id);
    if (!original) return;
    setConfirmState({
      titleKey: 'confirmResetCollection',
      params: { name: original.name },
      actionKey: 'resetAction',
      onConfirm: () => {
        setItemsDraft(original.items.join('\n'));
        setData(previous => ({
          ...previous,
          collections: previous.collections.map(item => item.id === collection.id ? original : item),
          state: { ...previous.state, pieceIndex: 0 },
        }));
        setNotice({ key: 'collectionReset', params: { name: original.name }, tone: 'success', area: 'collection' });
      },
    });
  }

  function deleteCollection() {
    if (builtInCollection) return;
    const name = collection.name;
    const remaining = data.collections.filter(item => item.id !== collection.id);
    const fallback = remaining[0];
    setConfirmState({
      titleKey: 'confirmDeleteCollection',
      params: { name },
      actionKey: 'deleteAction',
      onConfirm: () => {
        setItemsDraft(fallback.items.join('\n'));
        setData(previous => ({
          ...previous,
          collections: previous.collections.filter(item => item.id !== collection.id),
          state: { ...previous.state, collectionId: fallback.id, pieceIndex: 0 },
        }));
        setNotice({ key: 'collectionDeleted', params: { name }, tone: 'success', area: 'collection' });
      },
    });
  }

  async function copyPrompt() {
    if (!prompt) return;
    try {
      await navigator.clipboard.writeText(prompt);
      setNotice({ key: 'copied', tone: 'success', area: 'copy' });
    } catch {
      if (outputRef.current) {
        outputRef.current.focus();
        outputRef.current.select();
      }
      setNotice({ key: 'copyFallback', tone: 'error', area: 'copy' });
    }
  }

  const recipeCard = h('section', { className: 'tph-card' },
    h('div', { className: 'tph-card-head' },
      h('h2', null, t('recipe')),
      collectionEdited ? h('span', { className: 'tph-edited' }, t('collectionEdited')) : null
    ),
    h('div', { className: 'tph-grid2' },
      h(Field, { label: t('collection') },
        h('select', { className: 'tph-select', value: collection.id, onChange: onCollectionChange },
          renderOptionGroups(collectionGroups, t))),
      h(Field, { label: t('style') },
        h('select', { className: 'tph-select', value: style.id, onChange: onStyleChange },
          renderOptionGroups(styleGroups, t))),
      h(Field, { label: t('output') },
        h('select', { className: 'tph-select', value: data.state.mode, onChange: onModeChange },
          ['sheet', 'single'].map(value => h('option', { key: value, value }, t(MODE_KEYS[value]))))),
      data.state.mode === 'sheet'
        ? h(Field, { label: t('columns') },
          h('select', { className: 'tph-select', value: String(data.state.columns), onChange: onColumnsChange },
            COLUMN_OPTIONS.map(value => h('option', { key: value, value: String(value) }, t('perRow', { count: value })))))
        : h(Field, { label: t('piece') },
          h('select', {
            className: 'tph-select', value: items.length ? String(pieceIndex) : '', disabled: !items.length, onChange: onPieceChange,
          }, items.map((item, index) => h('option', { key: index, value: String(index) }, `${index + 1}. ${item}`)))),
      h(Field, { label: t('view') },
        h('select', { className: 'tph-select', value: data.state.view, onChange: onPresentationChange('view') },
          VIEWS.map(value => h('option', { key: value, value }, t(VIEW_KEYS[value]))))),
      h(Field, { label: t('background') },
        h('select', { className: 'tph-select', value: data.state.background, onChange: onPresentationChange('background') },
          BACKGROUNDS.map(value => h('option', { key: value, value }, t(BACKGROUND_KEYS[value]))))),
      h(Field, { label: t('ground') },
        h('select', { className: 'tph-select', value: data.state.ground, onChange: onPresentationChange('ground') },
          GROUNDS.map(value => h('option', { key: value, value }, t(GROUND_KEYS[value])))))
    )
  );

  const subjectCard = h('section', { className: 'tph-card' },
    h('h2', null, t('subjectCard')),
    h(Field, { label: t('madeFor') },
      h('input', { className: 'tph-input', value: collection.use, spellCheck: false, onChange: onCollectionFieldChange('use') })),
    h(Field, { label: t('subject') },
      h('input', { className: 'tph-input', value: collection.subject, spellCheck: false, onChange: onCollectionFieldChange('subject') })),
    h(Field, { label: t('scale') },
      h('input', { className: 'tph-input', value: collection.scale, spellCheck: false, onChange: onCollectionFieldChange('scale') }))
  );

  const styleCard = h('section', { className: 'tph-card' },
    h('div', { className: 'tph-card-head' },
      h('h2', null, t('styleSection')),
      styleEdited ? h('span', { className: 'tph-edited' }, t('styleEdited')) : null
    ),
    h(Field, { label: t('styleParagraph') },
      h('textarea', {
        className: 'tph-textarea', rows: 4, value: style.text, spellCheck: false, onChange: onStyleTextChange,
        'aria-invalid': styleBodyInvalid || undefined,
        'aria-describedby': styleNoticeText ? 'tph-style-status' : undefined,
      })),
    h('div', { className: 'tph-save-row' },
      h(Field, { label: t('saveStyleAs') },
        h('input', {
          className: 'tph-input', value: styleName, placeholder: t('styleNamePlaceholder'),
          spellCheck: false, onChange: onStyleNameChange, onKeyDown: saveStyleOnEnter,
          'aria-invalid': styleNameInvalid || undefined,
          'aria-describedby': styleNoticeText ? 'tph-style-status' : undefined,
        })),
      h('button', {
        type: 'button', className: 'tph-btn', onClick: saveStyle, disabled: !styleName.trim(),
      }, t('saveStyle'))
    ),
    h('div', { className: 'tph-button-row' },
      builtInStyle
        ? h('button', { type: 'button', className: 'tph-btn', onClick: resetStyle }, t('resetBuiltInStyle'))
        : h('button', { type: 'button', className: 'tph-btn', onClick: deleteStyle }, t('deleteCustomStyle'))
    ),
    styleNoticeText ? h('p', {
      id: 'tph-style-status',
      className: 'tph-inline-status',
      'data-tone': styleNotice && styleNotice.tone ? styleNotice.tone : undefined,
    }, styleNoticeText) : null
  );

  const piecesCard = h('section', { className: 'tph-card' },
    h('div', { className: 'tph-card-head' },
      h('h2', null, t('pieces')),
      collectionEdited ? h('span', { className: 'tph-edited' }, t('collectionEdited')) : null
    ),
    h(Field, { label: t('pieceList') },
      h('textarea', {
        className: 'tph-textarea', rows: 12, value: itemsDraft, spellCheck: false, onChange: onItemsChange,
        'aria-invalid': collectionItemsInvalid || undefined,
        'aria-describedby': collectionNoticeText ? 'tph-collection-status' : undefined,
      })),
    h('p', { className: 'tph-note' }, t('piecesHint')),
    h('div', { className: 'tph-save-row' },
      h(Field, { label: t('saveCollectionAs') },
        h('input', {
          className: 'tph-input', value: collectionName, placeholder: t('collectionNamePlaceholder'),
          spellCheck: false, onChange: onCollectionNameChange, onKeyDown: saveCollectionOnEnter,
          'aria-invalid': collectionNameInvalid || undefined,
          'aria-describedby': collectionNoticeText ? 'tph-collection-status' : undefined,
        })),
      h('button', {
        type: 'button', className: 'tph-btn', onClick: saveCollection, disabled: !collectionName.trim(),
      }, t('saveCollection'))
    ),
    h('div', { className: 'tph-button-row' },
      builtInCollection
        ? h('button', { type: 'button', className: 'tph-btn', onClick: resetCollection }, t('resetBuiltInCollection'))
        : h('button', { type: 'button', className: 'tph-btn', onClick: deleteCollection }, t('deleteCustomCollection'))
    ),
    collectionNoticeText ? h('p', {
      id: 'tph-collection-status',
      className: 'tph-inline-status',
      'data-tone': collectionNotice && collectionNotice.tone ? collectionNotice.tone : undefined,
    }, collectionNoticeText) : null
  );

  const previewCard = h('section', { className: 'tph-preview' },
    h('div', { className: 'tph-preview-head' },
      h('div', { style: { minWidth: 0 } },
        h('h2', null, t('preview')),
        h('p', { className: 'tph-summary' }, summary)
      ),
      h('span', { className: 'tph-badge' }, badge)
    ),
    h('textarea', {
      ref: outputRef, className: 'tph-output', value: prompt, readOnly: true, spellCheck: false,
      'aria-label': t('previewLabel'),
    }),
    h('div', { className: 'tph-copy-row' },
      h('button', { type: 'button', className: 'tph-btn primary', onClick: copyPrompt, disabled: !prompt }, t('copyPrompt'))
    ),
    h('p', { className: 'tph-status', 'data-tone': previewNoticeTone || undefined }, previewNoticeText)
  );

  const compactBar = h('div', { className: 'tph-compact' },
    h('div', { className: 'tph-compact-info' },
      h('span', { className: 'tph-compact-summary' }, summary),
      compactNoticeText ? h('span', {
        className: 'tph-compact-status',
        'data-tone': compactNoticeTone || undefined,
      }, compactNoticeText) : null
    ),
    h('button', {
      type: 'button', className: 'tph-btn primary', onClick: copyPrompt, disabled: !prompt,
    }, t('copyPrompt'))
  );

  const confirmDialog = confirmState ? h('dialog', {
    ref: confirmRef,
    className: 'tph-confirm',
    'aria-labelledby': 'tph-confirm-title',
    onClose: () => setConfirmState(null),
    onClick: event => {
      if (event.target === confirmRef.current) confirmRef.current.close();
    },
  },
    h('div', { className: 'tph-confirm-card' },
      h('h2', { id: 'tph-confirm-title' }, t(confirmState.titleKey, confirmState.params)),
      h('div', { className: 'tph-confirm-actions' },
        h('button', {
          type: 'button', className: 'tph-btn', onClick: () => confirmRef.current.close(),
        }, t('cancel')),
        h('button', {
          type: 'button', className: 'tph-btn', onClick: () => {
            const action = confirmState.onConfirm;
            confirmRef.current.close();
            if (action) action();
          },
        }, t(confirmState.actionKey))
      )
    )
  ) : null;

  return h('div', { className: 'tph-root', 'data-locale': localeRevision },
    h('style', null, CSS),
    h('p', {
      className: 'tph-sr', role: 'status', 'aria-live': 'polite', 'aria-atomic': 'true',
    }, statusText),
    h('header', { className: 'tph-head' },
      h(PromptMark, { size: 24 }),
      h('div', { className: 'tph-titles' },
        h('h1', { className: 'tph-title' }, t('title')),
        h('div', { className: 'tph-sub' }, t('subtitle'))
      ),
      h('span', { className: 'tph-pill' }, t('libraryCount', {
        collections: data.collections.length,
        styles: data.styles.length,
      }))
    ),
    h('div', { className: 'tph-scroll' },
      compactBar,
      h('div', { className: 'tph-layout' },
        h('div', { className: 'tph-form' },
          h('p', { className: 'tph-note' }, t('autosaveHint')),
          recipeCard,
          subjectCard,
          styleCard,
          piecesCard
        ),
        previewCard
      )
    ),
    confirmDialog
  );
}

function formatFallback(template, params) {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (match, key) => params[key] === undefined ? match : String(params[key]));
}

return {
  inject: ['slots', 'locale'],
  apply(ctx) {
    ctx.effect(() => ctx.locale.register(NS, 'en', EN));
    ctx.effect(() => ctx.locale.register(NS, 'zh', ZH));
    const translate = ctx.locale.bind(NS);
    const t = (key, params) => {
      const value = translate(key, params);
      if (value !== key) return value;
      return EN[key] === undefined ? key : formatFallback(EN[key], params);
    };
    const localeStore = {
      get: () => ctx.locale.getSnapshot().revision,
      subscribe: listener => ctx.locale.subscribe(listener),
    };
    function Page() {
      return h(Panel, { t, localeStore });
    }
    ctx.slots.inject('sidebar.panellist', () => ctx.slots.register({
      name: 'sidebar.panellist',
      id: PANEL_ID,
      order: 5,
      label: () => t('panel'),
    }, PromptIcon));
    ctx.slots.inject('main', () => ctx.slots.register({
      name: 'main',
      key: PANEL_ID,
    }, Page));
  },
};
