const test = require('node:test');
const assert = require('node:assert/strict');

test('command search matches terms across a title and its keywords', async () => {
  const { matchCommands } = await import('../web/workspace/command-search.js');
  const commands = [
    ['Tripo Studio', '3D generation'],
    ['Tripo export inbox', 'download GLB'],
  ];
  assert.deepEqual(matchCommands(commands, '  GLB  Tripo '), [commands[1]]);
  assert.deepEqual(matchCommands(commands, '  '), commands);
  assert.deepEqual(matchCommands(commands, 'download generation'), []);
});
