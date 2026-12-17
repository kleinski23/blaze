const test = require('node:test');
const assert = require('node:assert/strict');

test('Tripo actions require one valid action block', async () => {
  const { tripoAction } = await import('../web/workspace/agent-tripo.js');
  assert.deepEqual(tripoAction('Looking\n```tripo\n{"action":"look"}\n```'), { action: 'look' });
  assert.equal(tripoAction('```tripo\n{}\n```\n```tripo\n{}\n```'), null);
  assert.equal(tripoAction('```tripo\nnot json\n```'), null);
});

test('Tripo bridge checks origin and approval before interacting', async t => {
  const { executeTripo } = await import('../web/workspace/agent-tripo.js');
  const oldDocument = global.document;
  const oldWindow = global.window;
  t.after(() => { global.document = oldDocument; global.window = oldWindow; });
  let clicked = false;
  let approved = false;
  let url = 'https://studio.tripo3d.ai/';
  const view = { getURL: () => url, executeJavaScript: async source => {
    if (source.includes('const data')) throw new Error('Unexpected code');
    if (source.includes('return { label:')) return { label: 'Generate', kind: 'button', type: '', href: '' };
    clicked = true;
    return { ok: true };
  } };
  global.document = { querySelector: selector => selector === '#tripo' ? { hidden: false } : view };
  global.window = { confirm: () => approved };
  assert.equal((await executeTripo({ action: 'click', ref: 1 }, async () => approved)).ok, false);
  assert.equal(clicked, false);
  approved = true;
  assert.equal((await executeTripo({ action: 'click', ref: 1 }, async () => approved)).ok, true);
  url = 'https://example.com/';
  clicked = false;
  assert.equal((await executeTripo({ action: 'click', ref: 1 })).ok, false);
  assert.equal(clicked, false);
});

test('canvas clicks require approval and valid coordinates', async t => {
  const { executeTripo } = await import('../web/workspace/agent-tripo.js');
  const oldDocument = global.document;
  t.after(() => { global.document = oldDocument; });
  const events = [];
  const view = { clientWidth: 800, clientHeight: 600, getURL: () => 'https://studio.tripo3d.ai/',
    executeJavaScript: async () => ({ label: '', href: '', type: '', tag: 'CANVAS' }),
    sendInputEvent: event => events.push(event.type) };
  global.document = { querySelector: selector => selector === '#tripo' ? { hidden: false } : view };
  assert.equal((await executeTripo({ action: 'click', x: 900, y: 5 }, async () => true)).ok, false);
  assert.equal((await executeTripo({ action: 'click', x: 20, y: 30 }, async () => false)).ok, false);
  assert.deepEqual(events, []);
  assert.equal((await executeTripo({ action: 'click', x: 20, y: 30 }, async () => true)).ok, true);
  assert.deepEqual(events, ['mouseMove', 'mouseDown', 'mouseUp']);
});

test('screenshots are captured and attachment denial leaves the page untouched', async t => {
  const { executeTripo } = await import('../web/workspace/agent-tripo.js');
  const oldDocument = global.document;
  const oldWindow = global.window;
  t.after(() => { global.document = oldDocument; global.window = oldWindow; });
  let reads = 0;
  const view = { clientWidth: 640, getURL: () => 'https://studio.tripo3d.ai/',
    executeJavaScript: async () => ({ controls: [], text: 'Studio' }),
    capturePage: async () => ({ resize: () => ({ toDataURL: () => 'data:image/png;base64,AA==' }) }) };
  global.document = { querySelector: selector => selector === '#tripo' ? { hidden: false } : view };
  global.window = { orchardDesktop: { agents: { saveView: async () => 'view.png', workspaceImage: async () => { reads++; } } } };
  assert.equal((await executeTripo({ action: 'look' })).screenshot, 'view.png');
  assert.equal((await executeTripo({ action: 'attach', path: 'assets/image.png' }, async () => false)).ok, false);
  assert.equal(reads, 0);
});
