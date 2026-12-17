const test = require('node:test');
const assert = require('node:assert/strict');

test('default item rows have ten slots without losing items', async () => {
  const { defaultRows, validRows } = await import('../assets/farm/ui/hotbar.js');
  const ids = ['0', '9', '10', '1', '2', '3', '4', '5', '6', '7', '8', '11', '12', '13', '14'];
  const rows = defaultRows(ids);
  assert.equal(rows.length, 2);
  assert.ok(rows.every(row => row.length === 10));
  assert.deepEqual(rows.flat().filter(id => id !== null), ids);
  assert.ok(validRows(rows, ids));
  assert.deepEqual(defaultRows([]), [Array(10).fill(null)]);
});

test('saved rows reject malformed, oversized and unknown item layouts', async () => {
  const { validRows } = await import('../assets/farm/ui/hotbar.js');
  const ids = ['0', '1'];
  const empty = Array(10).fill(null);
  for (const rows of [null, {}, [], [null], [['0']], [Array(10).fill('99')], [Array(10).fill(0)], Array(21).fill(empty)]) {
    assert.equal(validRows(rows, ids), false, JSON.stringify(rows));
  }
  assert.equal(validRows([empty, ['0', '1', ...Array(8).fill(null)]], ids), true);
});
