const test = require('node:test');
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const { resolve } = require('node:path');
const load = file => import(pathToFileURL(resolve(__dirname, '../web/workspace/', file)).href);

test('activity validates ordered timed routes and overnight shop hours', async () => {
  const { activityProblems, minuteText, minuteValue } = await load('town-activity.js');
  assert.deepEqual(activityProblems(), []);
  assert.deepEqual(activityProblems({ routes: { kenji: [{ minute: 540, at: [0,0] }, { minute: 1200, at: [-20,30] }] }, shops: { stand: { open: 1200, close: 360 } } }), []);
  for (const minute of [0, 540, 1439]) assert.equal(minuteValue(minuteText(minute)), minute);
  for (const text of ['24:00', '09:99', '', 'nine']) assert.ok(Number.isNaN(minuteValue(text)));
  for (const bad of [null, { routes: { a: [] } }, { routes: { a: [{ minute: 1440, at: [0,0] }] } }, { routes: { a: [{ minute: 5, at: [NaN,0] }] } }, { shops: { stand: { open: 60, close: 60 } } }]) assert.ok(activityProblems(bad).length);
});

test('activity edits round-trip through maps, undo and redo', async () => {
  const { createTownEditor } = await load('town-edit.js');
  const town = { version: 1, buildings: [], objects: [], paths: [], trees: [], lanterns: [], fountain: { model: 'fountain', at: [0,0] } };
  const editor = createTownEditor(town);
  const activity = { routes: { kenji: [{ minute: 540, at: [0,0] }] }, shops: { stand: { open: 540, close: 1080 } } };
  editor.setActivity(activity); activity.routes.kenji[0].at[0] = 10;
  assert.equal(editor.toTown().activity.routes.kenji[0].at[0], 0);
  editor.undo(); assert.equal(editor.toTown().activity, undefined);
  editor.redo(); assert.equal(editor.toTown().activity.shops.stand.open, 540);
});
