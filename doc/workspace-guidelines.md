# Workspace guidelines

## Save and resume a town map

1. Name the map in the toolbar and click **Save map**. **Maps** lists saved prototypes with thumbnails.
2. Each changed save adds a version. Choose an earlier version and **Open** to restore it into the draft; save again to create a new version. **Save copy** starts a separate prototype. Editing the toolbar name and saving renames the current map.
3. Use **File → Download JSON** for a portable backup, then **File → Open** to import it on another browser or computer.

The library keeps up to 50 maps and the newest 20 versions per map, in this browser and address. It does not replace portable backups. Storage failures leave the previous library intact and keep the current draft. Deleting a named map requires confirmation; it does not remove the open draft.

The browser draft is automatic, but belongs to that browser and address, including its port. It is not a portable backup. Download a checkpoint before replacing a town, farm or countryside template. **History** and **Undo** recover editing steps; keep separate JSON files for prototype alternatives.

**Play** previews the editor draft with the development game save. **Back to game** returns from an embedded editor. Saving a JSON file does not replace the repository's built-in town. The desktop editor's **Make it the town** is a separate action that writes `assets/farm/town.json`, keeps the previous file, and requires a game rebuild.

## Record an upgrade

**Upgrades** in the workspace lists a before and after report for each visual upgrade, newest first. To add one:

1. Take the same view before and after the change, from the running game at 1280 × 720.
2. Make `web/workspace/upgrades/<date>-<name>/` with an `index.html` and its pictures beside it as JPEG. Start from the newest report.
3. Say what changed, what it costs to run with measured numbers, and what is unfinished or unchecked.
4. Add the folder to the top of `web/workspace/upgrades/upgrades.json`.

Never rewrite an old report. Commit each one with the change it describes.

## Lay out the prototype

- Keep the main town inland to the west and reserve the farm's expansion side before adding decoration. **Market town** is a starting layout, not a finished simulation.
- Place routes and entrances first. Keep shop doors, bridges and the archway opening clear. Put seating, market carts and lamps at destinations rather than filling every empty patch.
- Use **Land → Planting area** for fields. Select a field to change its position, width and depth; duplicate or delete it with undo. Field changes can reset prototype crops.
- Work within the current world: X −140 to 28 m and Z −46 to 58 m. Planting areas are limited to 100 rectangles totalling 10,000 m². Leave planting on dry, level ground. An unbounded farm requires world streaming, not just larger rectangles.
- Test the map at the gameplay camera, not only from above. Walk the entrance → shops → farm route and check that buildings do not hide the player or the next destination.

## Layout and activity

**Snap edges** joins nearby object, building and field bounds within 0.35 m. Hedge joins use their nominal footprints rather than leaf overhangs. **Footprints** shows these bounds; other props use their rendered world-aligned bounds. Hold **Alt** while dragging to bypass edge snapping. The quarter-metre movement grid still applies. Footprints describe placement, not walkable collision.

Open **Activity**, choose a villager and a stop time, then **Pick stop** and click the ground. Edit or remove stops in the list; Undo restores each change. Routes repeat daily, using the most recent stop time, including the previous evening before the first stop. A route holds up to 16 distinct times. The captain keeps the football position and is excluded. Unconfigured villagers keep their usual wandering and campfire visits.

The game routes villagers around obstacles toward the scheduled stop and keeps them there until the next one. Destinations must be inside the current world; choose dry, reachable ground. If a route cannot be found, the villager waits and retries rather than teleporting. Lines in the editor connect destinations; the game finds the walkable path. Reload **Play** to apply edits.

Set opening and closing times for the **Farm stand** or **Greenhouse**. Opening is inclusive and closing is exclusive; a closing time earlier than opening spans midnight. **Open all day** removes the restriction. Both shops keep their existing behavior in maps without hours. Closed shops cannot open their trading menu, and an open menu closes at closing time. Decorative town frontages do not become new trading systems.

## Modular boxwood hedge kit

Find the new kit under **Nature**, or search **Boxwood**. The retired hedge models remain hidden.

| Piece | Nominal run × depth | Nominal height | Stack step |
| --- | --- | --- | --- |
| 1×1 | 1 × 1 m | 1 m | 0.8 m |
| 1×2 | 2 × 1 m | 1 m | 0.8 m |
| 1×3 | 3 × 1 m | 1 m | 0.8 m |
| 1×4 | 4 × 1 m | 1 m | 0.8 m |
| Archway | 4 × 1 m | 3 m | 3 m |
| Wall | 2 × 1 m | 2 m | 1.8 m |
| Trellis wall | 2 × 1 m | 2 m | 1.8 m |

All models have a ground-level pivot at the centre of the footprint. The run follows X; GLB uses Y up. Rounded shrub crowns, small leaf sprays and a leaf-textured interior replace the old box silhouette. Foliage may grow up to 0.2 m outside the nominal footprint and height. Overlap softens joins; there is no soil base or pot. **R** turns these pieces by 90°. Keep **Size** at 1 for a consistent metre grid.

Select a piece and click **Stack** to copy it directly above itself. The copy keeps its position, rotation and scale. The normal hedge overlaps vertically by 0.2 m so the foliage blends. One undo removes that copy. The inspector's **Height** is the bottom elevation, not the model's physical height. Stacking respects scale and the editor's 20 m elevation limit.

For a horizontal join, separate centres by half the sum of their lengths: a 1×2 at X = 0 joins a 1×3 at X = 2.5. The editor's 0.25 m movement grid supports these half-metre offsets. Rotate before aligning. Do not stretch a model to close a gap.

The archway has a real opening, 2 m wide at ground level and 2.4 m high at its centre. The trellis wall uses the same foliage with cedar diamond lattice. The game uses rotated core footprints for these props; the archway blocks only its two piers. This collision is automatic, independent of the circular **Blocks** field. Pieces raised at least 2 m above ground let walkers pass underneath. All seven pieces are also available in the outdoor building catalogue under fences. Stack support physics are not simulated.

## Asset authoring contract

- Use `yard/hedge-module-*` for this family. Do not reuse retired hedge IDs or replace existing player assets.
- Use nominal metre-grid dimensions, applied scale, a ground-level centre origin and declared stack height and foliage allowance. Keep all geometry inside the declared growth bounds; do not hard-clip the crown into a box.
- Match the muted boxwood palette, irregular shrub crowns, small rounded leaves and the original embedded 512 px leaf wash. Do not add a separate material per leaf, transparent leaf overdraw, soil bases, or decorative overhangs that break joins.
- Keep each piece below 16,000 triangles and two materials. Check the exported GLB after importing it again; a source mesh or beauty render alone does not prove its runtime bounds.
- Check a straight run, a corner, a three-level stack and an unobstructed archway. Review both a close view and the actual workspace/game camera before calling an asset ready.
- Record source, tool version, footprint, stacking and collision status in `web/workspace/hedge-kit.json`. Model geometry is original procedural work; the leaf texture is generated in the Blender source, and no external models or textures are used.

Regenerate the kit, icons and catalogue from the project root:

```powershell
& 'C:/Program Files/Blender Foundation/Blender 5.3/blender.exe' -b --factory-startup --python-exit-code 1 -P scripts/model-hedge-kit.py
```

Append `-- 1x2` to rebuild only that piece. The editable procedural source is `scripts/model-hedge-kit.py`. A complete build also writes an editable review scene, preview and dimension report to `target/hedge-kit/`.

## Next workspace priorities

1. Collision overlays and supported stacking rules.
2. More interactive town businesses with owners, stock and service counters.
3. Chunk streaming and farm expansion beyond the current world bounds.

## Workspace assets

Assets → Project files searches every file under `assets/`. Models open in the 3D Library; other files open directly. The library includes every farm GLB, including indoor pieces and character parts. Starting the workspace or building the web version refreshes both the file inventory and Town Editor model catalogue. To refresh manually, run `node scripts/asset-inventory.mjs` and `node scripts/world.mjs export-town-assets`. The retired World Editor is no longer loaded; its prototype files remain available on disk.

Town templates include shared tea gardens, vegetable plots, herb beds and flower courtyards between neighbouring buildings. Existing drafts and saved maps stay as saved; choose a template to use the revised layout.

New town templates also include staggered morning and afternoon visits between neighbourhood courtyards, with an evening return home. Edit their stops in **Activity**. Changing the farm or countryside preserves the town routes.
