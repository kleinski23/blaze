const test = require('node:test');
const assert = require('node:assert/strict');
const { PassThrough } = require('node:stream');
const { EventEmitter } = require('node:events');
const { createCodexRpc } = require('./codex-rpc.cjs');

test('routes replies and requires an explicit decision for each approval', async () => {
  const child = new EventEmitter();
  child.stdin = new PassThrough(); child.stdout = new PassThrough(); child.stderr = new PassThrough();
  child.kill = () => child.emit('close');
  let output = '';
  child.stdin.on('data', data => { output += data; });
  const approvals = [];
  const rpc = createCodexRpc('codex', [], { cwd: '.', launch: () => child, onNotification: () => {}, onApproval: item => approvals.push(item) });
  const response = rpc.request('initialize', {});
  child.stdout.write('{"id":1,"result":{"ready":true}}\n');
  assert.deepEqual(await response, { ready: true });
  child.stdout.write('{"id":42,"method":"item/commandExecution/requestApproval","params":{"command":"test"}}\n');
  assert.equal(approvals[0].params.command, 'test');
  rpc.decide(42, false);
  assert.match(output, /"id":42,"result":\{"decision":"decline"\}/);
  assert.throws(() => rpc.decide(42, true), /no longer available/);
  child.stdout.write('{"id":43,"method":"item/fileChange/requestApproval","params":{}}\n');
  rpc.decide(43, true);
  assert.match(output, /"id":43,"result":\{"decision":"accept"\}/);
  const waiting = rpc.request('turn/start', {});
  rpc.stop();
  await assert.rejects(waiting, /closed/);
});
