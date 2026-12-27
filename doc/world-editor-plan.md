# World editor for the workspace

## What the video shows

[Silicon Jungle's inkwell clip](https://x.com/JungleSilicon/status/2132585058926284847) (30 s; I sampled frames at 3, 10, 17 and 24 s, no audio). It is a creator mode inside an action RPG, described as feeling like Tiny Glade or Super Mario Maker, with a CLI so agents can mod it.

- A tilted top-down view of a painted, hand-made-looking world: river, grass, dirt paths, a plank bridge, stone ruins, mushrooms, crystals, clay pots, trees.
- A thin editor bar top-left (undo and redo, a few mode icons) and a **Play** button top-right. You build, press Play, and walk the same map as the hero.
- A bottom palette of about a dozen placeable items, with a smaller tool row beneath.
- A circular brush cursor on the ground for painting terrain.
- The author says it took days on top of two years of tools, so the lesson is the loop (build, play, tweak) and a strong asset kit, not a one-off feature.

## What we already have

- A hex world (`src/farm/hex.rs`, [hex-direction.md](hex-direction.md)), with a decoration catalogue and footprints in `src/farm/yard.rs` and `catalogue.rs`, and flora placed by `src/world/flora.rs`.
- Module Lab: seeded Wave Function Collapse layouts per biome, a 3D preview (`farm-preview.js`) and JSON export, but "the game does not load them yet".
- Agents tab and Tripo inbox in the desktop workspace.
- A palette-sized GLB set once the audit cleanup lands (see below).

The gap is an **authoring loop**: hand editing, saving, and loading the result in the game.

## Proposal: World Editor tab

One new tab beside Module Lab, using the same 3D preview.

1. **Paint:** circular brush over hex cells for ground type (grass, dirt, sand, water, cobble). Radius slider on the mouse wheel. Raise and lower for terraces.
2. **Place:** bottom palette of props from the catalogue (trees, flora, rocks, fences, buildings, yard decorations). Click to place on a cell, `R` rotates, drag to move, `Del` removes. Footprints block overlaps.
3. **Auto-dress, Tiny Glade style:** draw a line and it becomes a fence, path or hedge, using the pieces we already have. Start with fence and path.
4. **Undo and redo**, unlimited per session.
5. **Play:** opens the game on the current draft in a pane next to the editor. Same map, same camera.
6. **Save and share:** one `world.json` file, named worlds in the workspace's local storage, import and export.
7. **Agent hooks:** a CLI, `scripts/world.mjs`, with `validate`, `apply <ops.json>`, `render <png>` and `list-assets`. The existing Agents chat can then edit a world by emitting the same ops the editor uses ("add a bridge over the river at 12,8"). The viewer is the check.

## Data format (`world.json`, version 1)

```json
{ "version": 1, "name": "Mill Creek", "seed": 17, "biome": "grassland",
  "cells": [[column, row, "grass", 0], ...],
  "props": [{ "id": "apple-tree", "column": -4, "row": -3, "rot": 0, "scale": 1.0 }],
  "paths": [{ "kind": "fence", "points": [[-5, 3], [5, 3]] }] }
```

Cells use the game's hex offsets (`[column, row]`, odd rows shifted east, `src/farm/hex.rs`). Ground is `grass`, `dirt`, `sand`, `cobble` or `water`; `rot` counts the six sides. Built: `web/workspace/world-schema.js` (validator), `scripts/world.mjs` (`validate`, `list-assets`), `src/world_file.rs` (Rust parser), `web/workspace/worlds/mill-creek.json` (sample) and tests in `desktop/world.test.cjs`.

- Ground is a sparse list of hex cells with type and height step. Props reference catalogue ids, never file paths, so models can be swapped or replaced by SDF-made ones without touching worlds.
- Every operation (paint, place, move, delete, line) is a small JSON op. The editor, the CLI and agents all go through them, which gives undo, redo and replay for free.
- Rust reads it with `serde` and the same schema is checked in `desktop/*.test.cjs`. New fields are optional so version 1 files keep loading.

## Phases

| # | Scope | Done when |
| --- | --- | --- |
| 1 ✔ | Schema, validator, `world.mjs validate/list-assets`, tests | A sample world validates in Node and parses in Rust |
| 2 ✔ | Editor tab: paint, place, rotate, delete, undo and redo, save and load | A world can be built and reloaded in the browser |
| 3 ✔ | Game loads `world.json` (a "Custom world" entry, draft via URL or file) and the Play pane | The built world is walkable in Chrome |
| 4 ✔ | Auto-dress lines (fence, path, hedge), terraces | One drawn line produces a clean fence |
| 5 ✔ | Agent CLI `apply` and `render`, Agents tab prompt | An agent adds a bridge from a text request |
| 6 ✔ | SDF prop kit as palette content ([splats-sdf-plan.md](splats-sdf-plan.md), B) | Seeded rocks and canopies appear in the palette |

Phases 1 to 3 are the minimum for a real feature. Everything after builds on the same ops.

## Decisions to confirm

- Hex cells are the editing grid (matches the game), with free placement only for loose props.
- The editor lives in the workspace first (browser), not inside the game, so it stays out of the shipped wasm.
- Existing farm progress and saves are untouched: custom worlds are separate files.

## Audit follow-up

- Four raw Tripo exports (418 MB) moved to `../BevyHorde-archive/glb`.
- All 19 `shop-*` and 50 `decor-*` upgrade models are used through `shop-catalog.json`, so keep them.
- Ten tiered families (`atrium`, `chapel`, `cloister`, `draft`, `gate`, `house`, `lumen`, `mill`, `press`, `tide`; about 64 MB) are only listed in the workspace's `asset-board.js`. The game never loads them. They stay in the repo for now, and you decide whether they ship.
- `supplier-male` and `supplier-female` (9 MB) are older starter files kept for compatibility.
- `plants/*-flowering` (13 MB) are awaiting integration.

## Editor notes (phase 2)

- Code: `web/workspace/world-edit.js` (hex maths and undoable edits, no DOM), `world-editor.js` (3D view and panel), `world-assets.json` (generated; `node scripts/world.mjs export-assets`, a test fails when it drifts).
- Controls: left-drag paints, raises or lowers; Place puts the chosen prop on a cell; Erase removes a prop, or bare ground; right-drag orbits, middle-drag pans, wheel zooms; `R` turns the next prop, `[` and `]` size the brush, Ctrl+Z and Ctrl+Y undo and redo. A drag is one undo step.
- The draft autosaves in the browser; Download JSON and Open move files in and out.
- `rot` turns a prop 60 degrees per step clockwise seen from above, from the model's native facing. The game must read it the same way in phase 3.
- Multi-cell footprints (the 2x1 bench) are not enforced yet; a prop occupies its anchor cell.

## Playing a world (phase 3)

- The editor's **Play** button saves the draft and opens the game in a pane with `?world=draft`; **Edit** returns. A desktop run reads the file named by the `ORCHARD_WORLD` environment variable.
- `src/custom_world.rs` builds the hex cells and props 400 m south of the farm, so the farm and its sea are untouched, puts the farmer on a dry cell near the middle, keeps them on dry ground at the height of the cell (water and the edge stop them), and widens the walking box to the world. Props use the yard catalogue's model and scale (`catalog_model` in `src/farm/yard.rs`), or `flora/<id>` for the rest.
- Verified in Chrome: the editor's draft renders in the game, hexes line up with the editor, the farmer stands on it and WASD moves them. Click-to-walk is the farm's and says "Can't walk there" in a custom world; use the keys.
- Lines (phase 4): the Line tool draws fence (picket fence arms), path (ochre cells) and hedge (`hedge-1x1`, 29k triangles each, to be replaced by a lighter SDF piece) along touching cells; each point must touch the one before. Seen in the editor and the game.
- Not yet: multi-cell footprints, the farm's interactions and a way back to the farm from a custom world do not apply.

## Agents (phase 5)

`node scripts/world.mjs new | apply | show | render` (ops in `web/workspace/world-ops.js`, views in `scripts/world-view.mjs`, reference in [world-agent.md](world-agent.md)). **Ask agent** in the editor drafts the prompt in the desktop Agents chat, naming `web/workspace/worlds/<name>.json`. The editor's draft lives in browser storage, so an agent works on a file and you **Open** it afterwards; the editor does not watch files yet.

## SDF prop kit (phase 6)

`node scripts/sdf-kit.mjs` writes 18 props to `assets/farm/sdf` (boulders, flat rocks, haystacks, hedges, round bushes, toadstools) and `kit.json`, which the palette, the CLI and the validator read, so ids like `sdf-boulder-2` work in any world. Each is an SDF (spheres, boxes and capsules melted together with noise) turned into a mesh by surface nets, flat-shaded with vertex colours from the farm palette, 430 to 1,110 triangles, stood on y = 0 and sized to a cell. The whole kit generates in under half a second and is deterministic: the same recipe and variant give the same file.

- Hedge lines now use `sdf-hedge-1` (about 1,050 triangles, 25 times lighter than `hedge-1x1`), cut square so a row runs on unbroken.
- Add a recipe in `recipes` (shape, box, grid step, face colour), give it a count in `VARIANTS`, and rerun; the test checks every prop rests on the ground, fits a cell and stays under 1,400 triangles. Run `node scripts/world.mjs export-assets` after.
- Not done: SDF trees, cliffs and walls, and swapping the town's Tripo foliage for SDF versions.

## Editing the town

The town is data now: `assets/farm/town.json`, built into the game and read by `src/world/town.rs`. Nothing about it is hard-coded; the paving, tree clearance, collision and door stops are all computed from it.

```
{ "version": 1,
  "fountain":  { "model": "fountain", "at": [-9.5, 36] },
  "buildings": [ { "model": "bakery", "at": [-14, 40], "half_width": 1.95, "entry": -1.1, "sign": "town/bakery/-14/40" }, ... ],
  "objects":   [ { "model": "upgrades/shop-bloom", "at": [4, 36], "rot": 90, "scale": 1 }, ... ] }
```

- `buildings` are the street frontages (a name inside `assets/farm/town`): they wear paving, block walking and keep trees back. `entry` is the door's offset along the front and must lie inside `half_width`. `sign` is where the building's sign text is saved, so the text stays when it moves.
- `objects` are any model anywhere in the town, by path under `assets/farm`: shop fronts (`upgrades/shop-*`), decoration (`upgrades/decor-*`), boats (`upgrades/boat-*`, `sailboat`), yard and flora pieces, SDF props. About 230 models are listed, grouped Town buildings, Shops, Decor, Boats, Structures, Yard, Flora, SDF props, World, Farm. An object is scenery unless it has `solid`, a radius in metres (0 to 6, set with Blocks in the editor) that the farmer cannot walk through.
- `trees` are the town's first trees as `[x, z, size, turn, kind]`; the game plants them on the hex grid (so a tree snaps to its hex) and picks the model from where it stands and its size. `paths` are the fixed dirt paths, each a list of `[x, z]` points (two at least; they may run at any angle). `lanterns` are `[x, z]` lamp posts.
- Metres on the ground plane, x east, z south. Fronts face south, or turn with `rot` (0, 90, 180 or 270 for buildings). For objects `rot` is any degrees, `scale` 0.1 to 5, `y` (Height in the editor) lifts an object off the ground: -0.5 sits a boat on the sea.

**Town layout** in the palette adds a tree, a lantern post or a dirt path (click its points, Escape ends it). Trees and lanterns drag like buildings; every path point is a handle you can drag or delete.

**Town Editor** (workspace, `#town`): drag a model to move it (0.25 m grid), click one to edit X, Z, turn, scale, width and door, Duplicate, Delete. Pick a model in the list and click the ground to place it. Arrow keys nudge (Shift for 1 m), R turns, Delete removes, Escape drops the model in hand, Ctrl+Z / Ctrl+Y undo and redo. The fountain can move but not be deleted. The editor autosaves a draft in the browser; **Play** puts the game beside the editor on the draft (`?town=draft`) and reloads it 1.5 s after each edit, **Save** downloads `town.json`, **Built-in** restores the one in the game, **Open** loads a file.

To make an edit the town for good: in the desktop workspace press **Make it the town** (it validates, writes `assets/farm/town.json` and keeps the old one as `town.previous.json`), then rebuild. In a plain browser, Save and put the file there yourself. On desktop, `ORCHARD_TOWN=path\to\town.json` runs a file without copying it.

Checks: `node scripts/world.mjs validate-town town.json`; after adding models, `node scripts/world.mjs export-town-assets` refreshes the palette.

Not yet: objects that carry signs, arranging the town while playing, and the farm's own structures (house, stand, tower, dock, pond), which are still constants in `src/farm.rs`; the greenhouse, nursery, shed and terrace move with Arrange mode in the game.
