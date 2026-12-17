const test = require('node:test');
const assert = require('node:assert/strict');

test('the default house recipe reproduces the original master prompt', async () => {
  const { DEFAULT_COLLECTIONS, DEFAULT_STYLES, composePrompt } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  const collection = DEFAULT_COLLECTIONS.find(item => item.id === 'house-exterior');
  const prompt = composePrompt({
    collection,
    style: DEFAULT_STYLES[0],
    columns: 4,
  });
  const expected = [
    'A clean 3D model sheet of 12 separate modular house building pieces for a cozy farming game, arranged in 3 rows of 4 with large empty gaps between them, all on the same scale grid where one wall module is exactly 2 meters wide and 2.5 meters tall, front three-quarter view, plain white background, no ground plane.',
    'Stylized cozy hand-painted style like Lightyear Frontier and Palia: chunky planks, slightly rounded bevelled edges, warm oak wood, cream plaster panels, aged copper nails and hinges, a few small moss patches at the bottom.',
    ...collection.items.map((item, index) => `${index + 1}) ${item}`),
    'Each piece fully separate, not touching.',
  ].join('\n');
  assert.equal(prompt, expected);
  assert.equal(prompt.split('\n').length, 15);
});

test('piece lists accept plain text, manual numbers and dash bullets', async () => {
  const { parseItems } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  assert.deepEqual(parseItems('straight wall 2x2.5 m\n\n2) wall with a door\n- floor tile 2x2 m\n1. roof panel\n'), [
    'straight wall 2x2.5 m',
    'wall with a door',
    'floor tile 2x2 m',
    'roof panel',
  ]);
});

test('sheet layout describes full rows, partial rows and single pieces', async () => {
  const { layoutPhrase } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  assert.equal(layoutPhrase(12, 4), 'arranged in 3 rows of 4 with large empty gaps between them');
  assert.equal(layoutPhrase(10, 4), 'arranged in 3 rows of up to 4 with large empty gaps between them');
  assert.equal(layoutPhrase(3, 4), 'arranged in a single row of 3 with large empty gaps between them');
  assert.equal(layoutPhrase(1, 4), 'placed alone with generous empty space around it');
  assert.equal(layoutPhrase(12, 99), 'arranged in 3 rows of 4 with large empty gaps between them');
});

test('single-piece mode builds one isolated prompt for the selected piece', async () => {
  const { DEFAULT_COLLECTIONS, DEFAULT_STYLES, composePrompt } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  const collection = DEFAULT_COLLECTIONS.find(item => item.id === 'interior-decor');
  const prompt = composePrompt({
    collection,
    style: DEFAULT_STYLES[0],
    items: collection.items,
    mode: 'single',
    pieceIndex: 1,
    columns: 4,
  });
  assert.match(prompt, /^A clean 3D model of one standalone nightstand with one drawer and a brass knob for a cozy farming game,/);
  assert.match(prompt, /sized to the same scale grid where one interior floor tile is exactly 2 meters by 2 meters/);
  assert.ok(prompt.includes(DEFAULT_STYLES[0].text));
  assert.ok(prompt.endsWith('One isolated piece, fully separate, not touching anything else.'));
  assert.ok(!prompt.includes('1) '));
  assert.ok(!prompt.includes('2) '));
});

test('built-in presets cover buildings, interiors, outdoors, materials, watercraft and props', async () => {
  const { DEFAULT_COLLECTIONS, DEFAULT_STYLES, composePrompt } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  assert.deepEqual(DEFAULT_COLLECTIONS.map(item => item.id), [
    'house-exterior',
    'interior-decor',
    'outdoor-kit',
    'cabin-kit',
    'town-buildings',
    'house-parts',
    'building-materials',
    'trees',
    'weeds',
    'crops',
    'cannabis',
    'boats',
    'decorations',
  ]);
  assert.deepEqual([...new Set(DEFAULT_COLLECTIONS.map(item => item.group))], [
    'Buildings',
    'Interiors',
    'Outdoors',
    'Materials',
    'Watercraft',
    'Props',
  ]);
  for (const collection of DEFAULT_COLLECTIONS) {
    assert.equal(collection.items.length, 12, collection.id);
    assert.ok(collection.subject, collection.id);
    assert.ok(collection.scale);
    const prompt = composePrompt({ collection, style: DEFAULT_STYLES[0], columns: 4 });
    assert.ok(prompt.startsWith(`A clean 3D model sheet of 12 separate ${collection.subject} for `), collection.id);
    assert.ok(prompt.endsWith('Each piece fully separate, not touching.'), collection.id);
    assert.equal(prompt.split('\n').length, 15, collection.id);
  }
  assert.equal(DEFAULT_STYLES.length, 14);
  assert.equal(new Set(DEFAULT_STYLES.map(style => style.id)).size, DEFAULT_STYLES.length);
  assert.equal(new Set(DEFAULT_STYLES.map(style => style.name)).size, DEFAULT_STYLES.length);
  assert.deepEqual([...new Set(DEFAULT_STYLES.map(style => style.group))], [
    'Signature styles',
    'Material studies',
  ]);
});

test('saved styles and custom collections merge without losing built-in presets', async () => {
  const {
    DEFAULT_COLLECTIONS,
    DEFAULT_STYLES,
    mergeStyles,
    mergeCollections,
  } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  const styles = mergeStyles([
    { id: 'cozy-handpainted', name: 'Cozy hand-painted', text: 'Edited house style.' },
    { id: 'custom-autumn', name: 'Autumn orchard', text: 'Amber leaves and russet timber.' },
  ]);
  assert.equal(styles.length, DEFAULT_STYLES.length + 1);
  assert.equal(styles.find(style => style.id === 'cozy-handpainted').text, 'Edited house style.');
  assert.equal(styles.find(style => style.id === 'custom-autumn').name, 'Autumn orchard');
  assert.equal(styles.find(style => style.id === 'cozy-handpainted').group, 'Signature styles');
  assert.equal(styles.find(style => style.id === 'custom-autumn').group, 'Custom');
  assert.ok(styles.some(style => style.id === 'clean-low-poly'));

  const collections = mergeCollections([
    {
      id: 'house-exterior',
      subject: 'modular market pieces',
      use: 'market game',
      scale: 'one stall module is 2 m wide',
      items: ['counter', '1) awning'],
    },
    {
      id: 'custom-market',
      name: 'Market stalls',
      subject: 'modular market stall pieces',
      use: 'market game',
      scale: 'one stall module is 2 m wide',
      items: ['counter', 'awning'],
    },
  ]);
  assert.equal(collections.length, DEFAULT_COLLECTIONS.length + 1);
  const house = collections.find(item => item.id === 'house-exterior');
  assert.equal(house.subject, 'modular market pieces');
  assert.deepEqual(house.items, ['counter', 'awning']);
  assert.ok(collections.some(item => item.id === 'interior-decor'));
  assert.ok(collections.some(item => item.id === 'custom-market' && item.name === 'Market stalls'));
  assert.equal(collections.find(item => item.id === 'custom-market').group, 'Custom');
  assert.equal(collections.find(item => item.id === 'house-exterior').group, 'Buildings');
});

test('explicitly cleared fields and empty lists survive reload merging', async () => {
  const {
    mergeStyles,
    mergeCollections,
  } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  const styles = mergeStyles([
    { id: 'cozy-handpainted', name: 'Cozy hand-painted', text: '' },
    { id: 'custom-blank', name: 'Blank style', text: '' },
  ]);
  assert.equal(styles.find(style => style.id === 'cozy-handpainted').text, '');
  assert.equal(styles.find(style => style.id === 'custom-blank').text, '');

  const collections = mergeCollections([
    { id: 'house-exterior', subject: '', use: '', scale: '', items: [] },
    { id: 'custom-blank', name: 'Blank set', subject: '', use: '', scale: '', items: [] },
  ]);
  const house = collections.find(collection => collection.id === 'house-exterior');
  assert.equal(house.subject, '');
  assert.equal(house.use, '');
  assert.equal(house.scale, '');
  assert.deepEqual(house.items, []);
  const custom = collections.find(collection => collection.id === 'custom-blank');
  assert.equal(custom.subject, '');
  assert.deepEqual(custom.items, []);

  const untouched = mergeCollections([{ id: 'trees', subject: 'Custom tree wording' }]);
  const trees = untouched.find(collection => collection.id === 'trees');
  assert.equal(trees.subject, 'Custom tree wording');
  assert.ok(trees.scale);
  assert.equal(trees.items.length, 12);
});

test('stored state rejects missing ids and clamps the selected piece', async () => {
  const {
    DEFAULT_COLLECTIONS,
    DEFAULT_STYLES,
    DEFAULT_STATE,
    VIEWS,
    normalizeState,
  } = await import('../web/workspace/tripo-prompt-plugin/prompt.js');
  const state = normalizeState({
    collectionId: 'missing',
    styleId: 'missing',
    mode: 'single',
    columns: 99,
    view: 'nonsense',
    background: 'nonsense',
    ground: 'nonsense',
    pieceIndex: 999,
  }, DEFAULT_COLLECTIONS, DEFAULT_STYLES);
  assert.equal(state.collectionId, DEFAULT_STATE.collectionId);
  assert.equal(state.styleId, DEFAULT_STATE.styleId);
  assert.equal(state.mode, 'single');
  assert.equal(state.columns, DEFAULT_STATE.columns);
  assert.equal(state.view, VIEWS[0]);
  assert.equal(state.pieceIndex, DEFAULT_COLLECTIONS[0].items.length - 1);

  const valid = normalizeState({
    collectionId: 'outdoor-kit',
    styleId: 'weathered-coastal',
    mode: 'sheet',
    columns: 5,
    view: 'top-down view',
    background: 'transparent background',
    ground: 'plain neutral ground plane',
    pieceIndex: 4,
  }, DEFAULT_COLLECTIONS, DEFAULT_STYLES);
  assert.equal(valid.collectionId, 'outdoor-kit');
  assert.equal(valid.styleId, 'weathered-coastal');
  assert.equal(valid.columns, 5);
  assert.equal(valid.view, 'top-down view');
  assert.equal(valid.pieceIndex, 4);
});
