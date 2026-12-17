// World edits as plain JSON, for scripts and agents. The CLI (scripts/world.mjs apply) runs them
// on an editor, so they undo, validate and save exactly like hand edits.
//
//   { "op": "rename", "name": "Mill Creek" }
//   { "op": "paint", "ground": "water", "rect": [[-2, 0], [2, 1]] }
//   { "op": "raise", "by": 1, "at": [3, -2], "radius": 2 }
//   { "op": "place", "id": "apple-tree", "at": [4, 2], "rot": 0, "scale": 1 }
//   { "op": "turn", "at": [4, 2], "by": 1 }
//   { "op": "line", "kind": "fence", "from": [-5, 3], "to": [5, 3] }
//   { "op": "erase", "cells": [[0, 0], [1, 0]] }
//
// Where cells are wanted, give exactly one of: "cells" (a list), "at" (one cell, with an optional
// "radius" of 1 to 5 for a round brush) or "rect" (two opposite corners, columns and rows between).
import { brush, cellLine } from './world-edit.js';
import { GROUNDS, LIMITS, PATH_KINDS } from './world-schema.js';

const isCell = value => Array.isArray(value) && value.length === 2 && value.every(Number.isInteger);
const KEYS = {
  rename: ['name'],
  paint: ['ground'], raise: ['by'], erase: [],
  place: ['id', 'at', 'rot', 'scale'],
  turn: ['at', 'by'],
  line: ['kind', 'from', 'to', 'points'],
};
const SELECTORS = ['cells', 'at', 'radius', 'rect'];

function select(op) {
  const given = SELECTORS.filter(name => op[name] !== undefined && name !== 'radius');
  if (given.length !== 1) throw new Error('give exactly one of cells, at or rect');
  if (op.cells !== undefined) {
    if (!Array.isArray(op.cells) || !op.cells.every(isCell)) throw new Error('cells must be a list of [column, row]');
    return op.cells;
  }
  if (op.at !== undefined) {
    if (!isCell(op.at)) throw new Error('at must be [column, row]');
    const radius = op.radius ?? 1;
    if (!Number.isInteger(radius) || radius < 1 || radius > 5) throw new Error('radius must be a whole number from 1 to 5');
    return brush(op.at[0], op.at[1], radius);
  }
  if (!Array.isArray(op.rect) || op.rect.length !== 2 || !op.rect.every(isCell)) throw new Error('rect must be two [column, row] corners');
  const [[c1, r1], [c2, r2]] = op.rect;
  if ((Math.abs(c2 - c1) + 1) * (Math.abs(r2 - r1) + 1) > 4000) throw new Error('rect covers too many cells');
  const cells = [];
  for (let row = Math.min(r1, r2); row <= Math.max(r1, r2); row++) {
    for (let column = Math.min(c1, c2); column <= Math.max(c1, c2); column++) cells.push([column, row]);
  }
  return cells;
}

function one(editor, op, assets) {
  if (!op || typeof op !== 'object' || Array.isArray(op)) throw new Error('must be an object');
  if (!(op.op in KEYS)) throw new Error(`unknown op "${op.op}"; use ${Object.keys(KEYS).join(', ')}`);
  const wanted = [...KEYS[op.op], 'op', ...(['paint', 'raise', 'erase'].includes(op.op) ? SELECTORS : [])];
  const stray = Object.keys(op).filter(name => !wanted.includes(name));
  if (stray.length) throw new Error(`unknown field ${stray.map(name => `"${name}"`).join(', ')} for ${op.op}`);
  switch (op.op) {
    case 'rename':
      if (typeof op.name !== 'string' || !op.name.trim() || op.name.length > LIMITS.name) throw new Error(`name needs 1 to ${LIMITS.name} characters`);
      editor.name = op.name;
      return;
    case 'paint':
      if (!GROUNDS.includes(op.ground)) throw new Error(`ground must be one of ${GROUNDS.join(', ')}`);
      editor.paint(select(op), op.ground);
      return;
    case 'raise':
      if (op.by !== undefined && (!Number.isInteger(op.by) || !op.by)) throw new Error('by must be a nonzero whole number');
      editor.raise(select(op), op.by ?? 1);
      return;
    case 'erase':
      editor.erase(select(op));
      return;
    case 'place': {
      if (!assets.has(op.id)) throw new Error(`unknown asset "${op.id}"; list them with: node scripts/world.mjs list-assets`);
      if (!isCell(op.at)) throw new Error('at must be [column, row]');
      if (op.rot !== undefined && (!Number.isInteger(op.rot) || op.rot < 0 || op.rot > 5)) throw new Error('rot must be a whole number from 0 to 5');
      if (op.scale !== undefined && !(op.scale >= LIMITS.scale[0] && op.scale <= LIMITS.scale[1])) throw new Error(`scale must be ${LIMITS.scale[0]} to ${LIMITS.scale[1]}`);
      if (!editor.place(op.id, op.at[0], op.at[1], op.rot ?? 0, op.scale)) throw new Error(`cell ${op.at} has no dry ground`);
      return;
    }
    case 'turn':
      if (!isCell(op.at)) throw new Error('at must be [column, row]');
      if (!editor.turn(op.at[0], op.at[1], op.by ?? 1)) throw new Error(`no prop at ${op.at}`);
      return;
    case 'line': {
      if (!PATH_KINDS.includes(op.kind)) throw new Error(`kind must be one of ${PATH_KINDS.join(', ')}`);
      if ((op.points !== undefined) === (op.from !== undefined || op.to !== undefined)) throw new Error('give from and to, or points');
      const points = op.points ?? (isCell(op.from) && isCell(op.to) ? cellLine(op.from, op.to) : undefined);
      if (!points) throw new Error('from and to must be [column, row]');
      if (!editor.line(op.kind, points)) throw new Error('a line needs 2 or more touching cells, all with ground');
      return;
    }
  }
}

// Runs the ops in order as one undo step each. Returns the problems found, each with the
// number of the op that caused it; the caller discards the editor when there are any.
export function applyOps(editor, ops, assets) {
  if (!Array.isArray(ops)) return ['ops: must be a list'];
  const errors = [];
  ops.forEach((op, i) => {
    try { one(editor, op, assets); } catch (error) { errors.push(`ops[${i}]: ${error.message}`); }
  });
  return errors;
}
