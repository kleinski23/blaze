const test = require('node:test');
const assert = require('node:assert/strict');
const { openAssetTool } = require('./asset-tools.cjs');

test('only opens the configured local studios when reachable', async t => {
  const opened = [];
  const open = url => opened.push(url);
  const request = t.mock.method(global, 'fetch', async () => Response.json({}));
  await assert.rejects(openAssetTool('https://example.com', open), /Unknown asset tool/);
  assert.equal(request.mock.callCount(), 0);
  assert.equal(await openAssetTool('h3', open), 'missing-node');
  request.mock.mockImplementation(async url => Response.json(url.includes('/models/')
    ? [] : { MiniMaxH3ImageCharacterSheetDesigner: {} }));
  assert.equal(await openAssetTool('h3', open), 'missing-models');
  assert.equal(await openAssetTool('trellis', open), 'opened');
  request.mock.mockImplementation(async () => new Response(null, { status: 503 }));
  assert.equal(await openAssetTool('trellis', open), 'offline');
  assert.deepEqual(opened, ['http://127.0.0.1:8188/', 'http://127.0.0.1:8188/', 'http://127.0.0.1:7860/']);
});
