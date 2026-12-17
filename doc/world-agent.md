# World files for agents

Worlds are JSON (`world.json` version 1, see [world-editor-plan.md](world-editor-plan.md)). Edit them with the CLI, never by hand: it runs the same operations as the World Editor, rejects anything invalid, and writes nothing unless every operation and the result are valid. Run all commands from the project root. Worlds live in `web/workspace/worlds/`.

| Command | Does |
| --- | --- |
| `node scripts/world.mjs list-assets` | Prints every prop id, name, footprint and model |
| `node scripts/world.mjs new <file> [name] [columns rows]` | A new grass lawn (default 13 by 9); refuses to overwrite |
| `node scripts/world.mjs apply <file> <ops.json or -> [--out other.json]` | Applies a list of operations (below) |
| `node scripts/world.mjs show <file>` | A text map with a legend; read this to learn coordinates |
| `node scripts/world.mjs render <file> <out.png>` | A top-down picture; read it to check the result |
| `node scripts/world.mjs validate <file>` | Lists every problem in a file |

## Coordinates

Cells are `[column, row]` on the game's hex grid. Rows run north (negative) to south; odd rows sit half a cell east of even rows. A cell is 0.92 m across. `show` prints the columns and rows it covers.

## Operations

`apply` takes a list. Wherever cells are wanted, give exactly one of `cells` (a list), `at` (one cell, with an optional `radius` from 1 to 5 for a round brush) or `rect` (two opposite corners).

| Operation | Fields |
| --- | --- |
| `rename` | `name` |
| `paint` | `ground` (`grass`, `dirt`, `sand`, `cobble`, `water`) and cells; creates cells where there are none, and water clears props on it |
| `raise` | `by` (whole number, default 1, negative lowers; height runs -4 to 8) and cells |
| `place` | `id` (from `list-assets`), `at`, optional `rot` (0 to 5, a sixth of a turn each) and `scale` (0.5 to 2); the cell needs dry ground, and replaces any prop there |
| `turn` | `at`, optional `by` |
| `line` | `kind` (`fence`, `path`, `hedge`) and `from` and `to` (drawn as touching cells), or `points`; every cell needs ground |
| `erase` | cells; removes a prop, else the lines through the cell, else the ground |

```json
[
  { "op": "paint", "ground": "water", "rect": [[-2, 0], [2, 1]] },
  { "op": "place", "id": "apple-tree", "at": [4, 2] },
  { "op": "line", "kind": "fence", "from": [-5, 3], "to": [5, 3] }
]
```

Errors name the operation by number (`ops[2]: unknown asset "ufo"`). Fix the list and run it again; the file is untouched after a failure.

## Seeing and playing it

After editing, run `show` and `render` and look at the picture. In the desktop workspace, **World Editor → Open** loads the file to edit by hand, and **Play** walks it in the game. Hedges are heavy models (about 29k triangles a cell), so prefer short runs.

## The town

The town is `assets/farm/town.json` (format in [world-editor-plan.md](world-editor-plan.md#editing-the-town)). An agent edits the JSON directly, then:

```
node scripts/world.mjs validate-town assets/farm/town.json   # names every problem and where
```

Models are listed in `web/workspace/town-assets.json` (`id`, `name`, `group`): use the `id` as an object's `model`. Add a shop front with `{"model":"upgrades/shop-bloom","at":[4,36],"rot":0}`. Keep `buildings[].sign` unchanged when moving a building so its sign text stays.
