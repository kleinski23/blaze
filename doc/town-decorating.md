# Decorating the town

**In the game (web build):** open Build and press **Town editor**. The editor opens over the game with every building, shop, decor piece, boat, tree, lantern and path. Edit, then press **Back to game**: the game reloads with your town, and keeps using it on later visits. **Built-in** in the editor goes back to the original.

**In the workspace:** open **Town Editor** (desktop or `workspace/#town`). Your last draft comes back on its own.

1. Open the Town Editor.
2. Pick a model in the list (search or filter by group: Shops, Decor, Boats, Structures, Yard, Flora, SDF props, Town layout) and click the ground to place it. Click again for more; Escape stops.
3. Click a placed model to select it. Drag to move (0.25 m steps), or use the fields: X, Z, Turn, Size/Scale, Height, Blocks (a radius the farmer cannot walk through; 1 to 1.5 m for a shop front). Arrow keys nudge, R turns 45 degrees, Delete removes, Ctrl+Z undoes.
4. Boats sit on the sea at Height -0.5. Decor that belongs on a shop (signs, awnings, shelves) goes at the shop's X/Z; raise it with Height.
5. **Play** opens the game beside the editor, on your draft; it reloads after each edit. Walk south of the fields to see the town.
6. When it looks right, press **Make it the town**. It writes `assets/farm/town.json` and keeps the old one as `town.previous.json`. Then rebuild:

```powershell
powershell -NoProfile -File scripts/build-web.ps1
```

Undo a published town by copying `town.previous.json` back over `town.json`.

The town's first trees can also be picked up, moved and removed with the game's own Arrange and Remove decor tools.
