# Workspace guidelines

## Save and resume a town map

1. Click **Save map** in the Town Editor toolbar. It downloads `town.json`.
2. Give the downloaded file a useful name, such as `market-town-01.json`.
3. Use **File → Open** and choose that JSON file to resume it.

The browser draft is automatic, but belongs to that browser and address, including its port. It is not a portable backup. Download a checkpoint before replacing a town, farm or countryside template. **History** and **Undo** recover editing steps; keep separate JSON files for prototype alternatives.

**Play** previews the editor draft with the development game save. **Back to game** returns from an embedded editor. Saving a JSON file does not replace the repository's built-in town. The desktop editor's **Make it the town** is a separate action that writes `assets/farm/town.json`, keeps the previous file, and requires a game rebuild.

## Lay out the prototype

- Keep the main town inland to the west and reserve the farm's expansion side before adding decoration. **Market town** is a starting layout, not a finished simulation.
- Place routes and entrances first. Keep shop doors, bridges and the archway opening clear. Put seating, market carts and lamps at destinations rather than filling every empty patch.
- Use **Land → Planting area** for fields. Select a field to change its position, width and depth; duplicate or delete it with undo. Field changes can reset prototype crops.
- Work within the current world: X −140 to 28 m and Z −46 to 58 m. Planting areas are limited to 100 rectangles totalling 10,000 m². Leave planting on dry, level ground. An unbounded farm requires world streaming, not just larger rectangles.
- Test the map at the gameplay camera, not only from above. Walk the entrance → shops → farm route and check that buildings do not hide the player or the next destination.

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

1. A named map library with thumbnails, explicit save status and separate prototype versions.
2. Edge snapping, measured footprints and collision overlays, followed by stack-support rules.
3. Villager spawn points, daily routes and shop schedules so town activity can be prototyped alongside its buildings.
