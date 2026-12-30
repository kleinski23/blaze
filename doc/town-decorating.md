# Decorating the town

**In the game (web build):** open Build and press **Town editor**. The editor opens over the game with every building, shop, decor piece, boat, tree, lantern and path. Edit, then press **Back to game**: the game reloads with your town, and keeps using it on later visits. **Built-in** in the editor goes back to the original.

**In the native game (Vulkan or DirectX 12):** press Build, then **Town editor**. The same editor opens in its own window. **Back to game**, or closing it, starts the game again in your town.

**In the workspace:** open **Town Editor** (desktop or `workspace/#town`). Your last draft comes back on its own.

1. Open the Town Editor.
2. Start from a finished layout. **Town template** lays out the town in the west: Round Green, Octagon Town, Long Park, Crescent or Garden Squares, each with the town square before the town hall and a park with the fountain in front. **Farm template** lays out the farm itself, from the beds to the lighthouse and the pond: Original farm, Courtyard, Avenue, Round Yard, Seaside, Main Street, Kitchen Garden, Orchard House, Crossroads, Paddock or Horseshoe, each with the farmhouse and every farm building in new places. **Countryside** lays out the fields between the two and the long road's planting: Meadows, Orchards, Flower Fields or Paddocks. Any of each goes with any of the others, and changing one keeps your edits in the rest. A new farm also goes in beside the Original town; a new town takes the Original town's place. Undo or History brings yours back. The beds, the piers and the coast stay, and the villagers move to the new houses. A farm already being played moves over the next time it loads: its greenhouse, nursery, drying station and terrace (unless the player moved them), the camp and the house's fence go to their new places, and whatever the player stood in the way moves aside.
3. Pick a shelf (Roads, Land, Buildings, Nature, Decorations, Boats) or search, then drag a tile onto the map, or click it and click the ground. Click again for more; R turns it, Escape puts it down. Dragging with trees, plants or street lamps lays many. **From above** looks straight down.
4. **Roads:** pick a type and drag to draw it; hold Shift for a straight line, or click point by point. Its ends join any road close by, and drawing on from the end of a road of the same type makes that road longer. Click a road to choose it: drag a big point to move it (roads that meet there stay joined), a small one to bend it, or the road itself to move all of it. The bar under the map changes its type, rounds or straightens it, and deletes it or one bend.
5. **Land:** hills, hollows, plateaus, ravines, bridges and boulders. Click one to choose it, drag its middle to move it, its rim to size it, and use the sliders. A bridge lands square across a ravine and goes with it. The yard and the beds always stay level. Without a bridge or with a ravine all round, a place cannot be walked to: the pond needs the bridge, or no ravine.
6. **Erase** (E) rubs out the roads, trees, lamps and decorations it is dragged over. Buildings and land are deleted one by one.
7. Click a placed model to select it. Drag to move (0.25 m steps), or use the fields: X, Z, Turn, Size, Height, Blocks (a radius the farmer cannot walk through). Arrow keys nudge, R turns it (town buildings by quarters), Delete removes. Drag empty ground to look around. **Undo** and **Redo** (Ctrl+Z, Ctrl+Y) go back 200 steps, and the last 30 are still there after a trip to the game.
8. Boats sit on the sea at Height -0.5. Decor that belongs on a shop (signs, awnings, shelves) goes at the shop's X/Z; raise it with Height.
9. **Play** opens the game beside the editor, on your draft; it reloads after each edit. Take the long road west from the fields to a template's town; the Original town is south of the fields.
10. When it looks right, press **Make it the town**. It writes `assets/farm/town.json` and keeps the old one as `town.previous.json`. Then rebuild:

```powershell
powershell -NoProfile -File scripts/build-web.ps1
```

The world map in the game draws its land, roads and buildings from the town (`assets/farm/ui/town-map.js`), so it follows by itself. The painted land under it comes from `scripts/draw-map.py`; `python scripts/draw-map.py bare` redraws the editor's.

Undo a published town by copying `town.previous.json` back over `town.json`.

The town's first trees can also be picked up, moved and removed with the game's own Arrange and Remove decor tools.

The templates are drawn up in `scripts/town-templates.mjs`. Run `node scripts/town-templates.mjs` after changing one: it checks whole valleys with every template in at least one, writes `web/workspace/town-templates.json` and names anything that stands in a road, a wall or the sea, or a door nobody can reach.
