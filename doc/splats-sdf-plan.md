# Splats, SDFs and meshes: world-building plan

## What each one is

| | Stores | Renders by | Good at | Bad at |
| --- | --- | --- | --- | --- |
| **Mesh** | Triangles, UVs, textures | Rasterizing triangles | Anything that moves, collides, casts shadows; every engine path | Fine organic detail costs triangles and texture MB |
| **SDF** | A function (or 3D grid) giving distance to the nearest surface | Ray marching, or meshing it once (marching cubes) | Tiny to store, smooth blends, carving, cheap soft shadows/AO, procedural variation | Slow to ray march at scale; no authoring tools; animation is hard |
| **3D Gaussian splat (3DGS)** | Millions of soft, colored, oriented ellipsoids from a photo/video capture | Sorting the points by depth and alpha-blending them | Photoreal scans of real places; foliage, fur and haze that meshes fake badly | Static; no real collision, no shadows or relighting; 50-300 MB per scene; needs compute or heavy sorting |
| **Splat "frosting"** | A mesh layer fitted around the splats (Gaussian Frosting, SuGaR) | Splats bound to a thin shell so they can be edited, deformed, relit and collided | Making splats usable in a game | Research code, no Bevy implementation |

Frosting is the bridge from "a scan you can only look at" to "a thing you can deform". It remains a research technique, not a drop-in.

## What our game is

- Bevy 0.20.1, Windows plus **WebGL2 browser build** (`web/index.html` rejects browsers without WebGL2).
- Release wasm is **106 MB**.
- `assets/farm` holds 404 GLBs, 276 MB and 4.2 M triangles. The heaviest are the farmer variants (`supplier-field` 475k tris, `supplier` 334k), `pier` (78k), `oak-tree` (72k) and the town buildings (30-45k each, mostly textured).
- Our look (see `doc/art-style.md`) is chunky faceted low poly with a world-space painted grain shader (`assets/shaders/grain.wesl`). Tripo models are the off-brand ones, because they are dense and photoreal-ish.

## Findings

1. **Gaussian splats do not fit this game.** Splat crates (`bevy_gaussian_splatting`, `bevy_spark`) trail our Bevy version (their compatibility tables stop at 0.17 and 0.18) and want WebGPU compute. Our browser target is WebGL2. Splats also cannot take our grain shader, cast shadows or collide, and a scan looks real, which is the opposite of the faceted brand style. Not worth it for the farm. The one defensible use is a static, non-interactive backdrop at the far edge of the world, and only after a WebGPU-only build exists.
2. **Frosting is out for now.** No Bevy implementation; it requires a splat pipeline first.
3. **SDFs are the strong fit, used offline.** Our style is blobby and faceted, and SDF modelling produces exactly that: smooth-union a few shapes, add noise, mesh with marching cubes at a chosen resolution, then let the grain shader do the rest. Output stays a plain low-poly mesh, so WebGL2, collision, shadows and the existing loader all keep working.
4. **Meshes are still the runtime format.** The savings come from making fewer, lighter, on-brand ones and instancing them.

## Plan

### A. Cut weight now (no new tech)

1. Audit: script that lists every GLB with triangle count, texture MB and whether the game actually loads it (`src/` references versus files on disk). Delete or move unused ones out of `assets/farm`.
2. Decimate off-brand Tripo meshes with the existing `scripts/reduce-tripo.py` (target 6-12k tris, 1024 px textures). Start with `oak-tree`, `pine-tree`, `pier`, the farmer variants and town buildings.
3. Instance repeats: crops, flora, fences and rocks should share one mesh handle. Check `src/world/flora.rs` and `src/farm/scenery.rs`.
4. Compress: meshopt and KTX2 textures for the wasm bundle (adds a loader dependency, so decide once the audit shows the gain).

### B. SDF world kit (the new workspace piece)

1. Add `scripts/sdf-kit.py` (or JS in `web/workspace`) with primitives (sphere, box, capsule, torus), smooth union, subtract and noise displacement.
2. Mesh with marching cubes or surface nets, flat-shaded, vertex-colored from the farm palette, then decimate.
3. Author families, not single assets: boulders, cliffs, hedges, tree canopies, haystacks, mushroom clusters, each with a seed so one recipe yields dozens of variants at about 1-4k tris.
4. Surface them in the Module Lab (`web/workspace/module-lab.js`): pick a recipe, seed and size, preview, export GLB to `assets/farm/world`. The Lab's WFC layouts already carry flora and fauna per biome in `biomes.js`, so recipes plug in there.
5. Optional later: a runtime SDF pass in a shader for water edges, fog volumes or terrain blends. Skip until a concrete need exists.

### C. Splats, only if wanted

Prototype in a separate WebGPU-only branch with a pinned splat crate, one backdrop scene, and measure size and frame time. Decide after A and B land.

## Open questions

- Is WebGL2 browser support a hard requirement? If WebGPU-only is acceptable, option C improves.
- Which assets feel most off-brand to you? That sets the order for A2 and B3.
- Do you prefer the SDF kit in Python (matches the Blender scripts) or JS (lives in the workspace and previews live)?

## Sources

- [bevy_gaussian_splatting](https://lib.rs/crates/bevy_gaussian_splatting) and its [features](https://www.lib.rs/crates/bevy_gaussian_splatting/features) (WebGPU-only on wasm)
- [bevy_spark](https://docs.rs/crate/bevy_spark/latest) (targets Bevy 0.18)
- [WebSplatter](https://arxiv.org/html/2602.03207) (browser 3DGS needs WebGPU)
- Gaussian Frosting and SuGaR: general background from memory, not verified here.
