# Game-dev vocabulary: what we use, what we add

Source: the senior-dev term list in `Documents/gamedevterm.md`. This maps each group onto Orchard Farm (Bevy 0.20.1, WebGL 2 browser build plus Windows) and ranks what is worth building.

## Progress

Updated 2026-12-18. 11 of 29 done (38%), 2 in progress, 1 deferred, 15 not started.

| Phase | Done | Open | Items |
| --- | ---: | ---: | --- |
| 0 WebGPU shippable | 4 | 2 | 0.1, 0.4, 0.5, 0.6 done. 0.2 in progress (Chrome tested). 0.3 in progress (automated pass done, night lighting fixed; snow recheck, interiors, sailing, diving left). |
| 1 Atmosphere | 4 | 2 | 1.1, 1.2, 1.3 done (1.3 on WebGPU only). 1.4 deferred. 1.5 done. 1.6 open. |
| 2 Life and game feel | 3 | 5 | 2.3, 2.4, 2.5 done. 2.1, 2.2, 2.6, 2.7, 2.8 open. |
| 3 Performance | 0 | 8 | 3.1 to 3.8 |
| 4 World-building craft | 0 | 1 | Review rubric, applies to every new scene |
| **Total** | **11** | **18** | |

- [x] 0.1 Release builds, both backends
- [ ] 0.2 Runtime fallback (Safari, Firefox, phone left)
- [ ] 0.3 Walk every scene on WebGPU (interiors, sailing, diving need a manual pass)
- [x] 0.4 Startup compile time
- [x] 0.5 Lamp budget per backend
- [x] 0.6 Re-rank Phases 1 to 3
- [x] Batch A: 1.1, 1.2, 1.3 (1.4 deferred: needs an environment map, WebGPU-only spike)
- [x] Batch B: 2.3, 2.4, 2.5, 1.5
- [ ] Batch C: 2.1, 2.2, 2.6, 1.6
- [ ] Remaining: 2.7, 2.8, Phase 3, Phase 4

## WebGPU spike result (2026-12-18)

Same commit, `web-quick` builds, headless Chrome, RTX 3060 Ti, 1280 x 720, noon held, 3 passes x 10 s, medians. Scratch script reusing `bench-farm.py` helpers. Screenshots of both builds match.

| View | WebGL 2 p50 | WebGPU p50 | Change | WebGL 2 p95 | WebGPU p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Overview | 22.1 ms | 13.5 ms | -39% | 23.7 | 14.5 |
| Close | 15.9 ms | 10.8 ms | -32% | 31.7 | 11.8 |

**Gate passed (25%).** Both views clear the 16.67 ms target on WebGPU. Absolute numbers are higher than the release baseline below because these are `web-quick` builds; compare only the pair.

**Release builds (Phase 0.1), same setup, `python scripts/bench-farm.py --headless --runs 3`, WebGPU with `--webgpu --web-dir`:**

| View | WebGL 2 p50 | WebGPU p50 | Change | WebGL 2 p95 | WebGPU p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Overview | 22.6 ms | 14.2 ms | -37% | 27.1 | 17.3 |
| Close | 16.1 ms | 11.7 ms | -27% | 31.8 | 13.8 |

Wasm size is 55.96 MB on WebGL 2 and 56.10 MB on WebGPU. WebGL 2 draws 1,693 and 972 per frame (9.8 M and 3.5 M triangles); WebGPU counts are not measured. The WebGL 2 figures run slower than the 2026-12-17 baseline below because the farm has grown since it was taken. Overview p95 on WebGPU varies a lot between passes (spread 15.6 ms); read p50.

**Release rerun (2026-12-18, task 0.1).** Same setup, `release` builds, 3 passes x 10 s, medians. Frame times only; the draw probe hooks WebGL.

| View | WebGL 2 p50 | WebGPU p50 | Change | WebGL 2 p95 | WebGPU p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Overview | 22.7 ms | 13.8 ms | -39% | 26.1 | 15.0 (one pass 29.8) |
| Close | 15.8 ms | 10.9 ms | -31% | 31.7 | 12.9 |

The gain holds on release. WebGL 2 overview reads 22.7 ms against the 19.6 ms baseline below, so that baseline is not reproduced on this machine today; compare only the pair. WebGPU overview p95 had one 29.8 ms pass and needs a longer run.

**Scene pass (2026-12-18, task 0.3).** Release builds, Chrome headless, 1280 x 720. Each scene screenshotted on both backends: 8 times of day, 4 palettes, close view, phone, tablet and desktop sizes, rain, winter snow, snow at night.

- **No WebGPU validation errors** in the console. Only a 404 and a preload warning that WebGL 2 also shows, plus Chrome's `powerPreference` notice.
- **Daytime, palettes, sizes, close view, rain:** match WebGL 2 (mean pixel difference 1.2 to 3.5 of 255).
- **Night lighting, fixed.** Mean difference 5.0 at Night, 6.2 at Midnight, 3.5 at Evening: on WebGPU the lamp and campfire glow on the ground and buildings was much weaker. Cause: the fixed 64-tile `lamp_clusters()` layout meant for WebGL 2. WebGPU now uses Bevy's default clustering; midnight difference to WebGL 2 fell from 6.4 to 0.6, and p50 is unchanged (midnight overview 14.6 to 14.8 ms, close 12.6 to 11.8 ms).
- **Snow:** difference 15.2, but the two frames sit at different points of the weather turn (WebGL 2 ran at 5 fps), so it proves nothing yet. Rerun with the weather held.
- **Not covered:** interiors, sailing, diving, because each needs the player walked to a spot first.

**Startup (2026-12-18, task 0.4).** Release builds, headless Chrome, 3 fresh browsers, medians. Time from navigation to the farm being revealed (`orchard:curtain-revealed`), with the sign-in and character-select keys pressed by the script, so it includes the script's waits. Cold is a new browser; warm is a second navigation in it.

| Backend | Cold | Warm |
| --- | ---: | ---: |
| WebGL 2 | 54.0 s | 12.0 s |
| WebGPU | 16.7 s | 15.8 s |

WebGPU starts 3x faster cold. Warm WebGL 2 is a little faster than warm WebGPU. The cold WebGL 2 cost is the shader compile the [performance tracker](farm-performance-tasks.md) already points at; WebGPU does not pay it. Not measured: Safari, Firefox, a phone, and what the page shows while waiting.

**Batch A (2026-12-18).** Release builds, same benchmark. No cost on either backend: WebGL 2 overview 22.3 ms (22.7 before), close 15.8 ms (15.8); WebGPU overview 13.5 ms (13.1 to 13.8 before), close 10.8 ms (10.3 to 10.9). Screenshots differ from before by 1 to 4 of 255 in the mean: soft corner darkening and gentle cloud patches, nothing heavy.

- **1.1 Cloud shadows:** drifting cool shadow patches on the painted ground and the grass, strength from `Weather.cloud` with a small floor on fair days. Off indoors and under water. Both backends.
- **1.2 Vignette:** corners darken softly, 0.12 by day to 0.28 at night, in the grade pass, which now always runs (neutral colours when no palette is chosen). No separate exposure value: the sun and ambient keyframes already carry the dusk-to-night exposure. Both backends.
- **1.3 Distance fog, WebGPU only.** Kept faint on purpose: 12% at the far edge, up to 37% in mist, starting beyond the view's centre. WebGL 2 cannot have it: the fog uniform is a 13th fragment uniform buffer and WebGL 2 allows 12, so every pipeline failed and the farm never loaded. The sea, water and underwater shaders are not fogged.
- **1.4 Hemisphere ambient, deferred.** Needs an environment map: two more textures per material, and WebGL 2 is already at its binding limits (see 1.3). A WebGPU-only spike, after Batch B.

**Batch B (2026-12-18).** Release builds, same benchmark. No cost: WebGL 2 overview 22.7 ms, close 15.8 ms (both as before); WebGPU overview 13.9 ms, close 10.9 ms (13.5 and 10.8 before). The farmer walks and stops with no console errors on either backend.

- **2.4 Camera:** the view eases after the farmer (about 0.14 s behind) and looks 0.25 s ahead of their walk. A jump of more than 2.5 m snaps, as does reduced motion. New test: `the_view_trails_a_walking_farmer_and_snaps_to_a_jump`. Shake added afterwards: 0.06 m when a tree lands, 0.03 m when a rock cracks, decaying in about 0.3 s.
- **2.5 Input buffering:** one click or tap during a swing is replayed when it lands; walking cancels it. HUD buttons pressed mid-swing are kept the same way.
- **2.3 Squash and stretch:** plant pops stretch tall, squash wide and settle, volume kept; reduced motion keeps the plain pop. Tool swings are rig clips and the game has no chest or door open animation, so nothing more to do.
- **1.5 Contact shadow:** one soft quad under the farmer, one draw, hidden indoors, at sea and under water. Faint beside the sun's own shadow. Patches under every trunk, rock and shrub were added afterwards as one merged mesh. Not done: baked vertex AO in the Blender scripts.
- **Not checked by eye:** the camera lag and the plant pop in motion, only screenshots and the console. Worth a play-through.

What the spike needed:

- `webgpu` crate feature (`bevy/webgpu`) and `RUSTFLAGS=--cfg=web_sys_unstable_apis`. Adding the feature pulls a few crates into `Cargo.lock`.
- `web-sys` feature `PerformanceMark`, because the unstable cfg changes the type `Performance::mark` returns.
- **16-bit textures:** 97 of our GLB models embed 16-bit PNGs, and WebGPU has no `Rgba16Unorm` format, so the first run panicked. `mipmaps.rs` now narrows them to 8 bits at load (same values, half the memory), and also reacts to `LoadedWithDependencies`, the only event a model's own textures send. Good for WebGL 2 as well.

Not yet checked: night and rain scenes, all interiors, underwater and fullscreen shaders at length, Safari, Firefox, Android, and a runtime fallback to WebGL 2 from one binary. `bench-farm.py --webgpu` reports frame times only; its draw counts and startup probes hook WebGL. Startup time was not measured.

## Hard constraints that decide everything

- **On WebGL 2 there are no compute shaders.** That rules out anything Bevy runs on compute: SSAO/GTAO, auto-exposure, SSR, volumetric fog, TAA, occlusion culling, meshlets. WebGPU lifts this; verify each in a spike before committing.
- **Frame time is CPU-bound up close** (render schedule 10 ms of 14 ms; per-mesh bind groups) and **GPU-bound in overview** (19.6 ms p50, 7.1 M triangles). Anything that adds draws or per-pixel cost needs a [benchmark](farm-performance.md) before and after. The 16.67 ms p95 target is not yet met in overview.
- **Lamp budget** is fixed: see [lighting](lighting.md). No new real lights without a reason.
- **Look is painted low poly with world-space grain** ([art style](art-style.md)). Realism terms are used to read better, not to look photographic.
- **Audio is background music only** (project decision). Sound-effect terms are out.

## What the game already has

| Term | Where |
| --- | --- |
| HDR, Bloom, Color Grading, LUT-style palettes | `world.rs` camera, `grade.rs` (10 palettes) |
| Time-of-day lighting, Kelvin-style sun tint, dusk/night keyframes | `world/light.rs` |
| Cascaded shadow maps, cascade tuning per view | `world.rs` |
| Emissive lighting, halo cards instead of lights, fire shader | `world/fire.rs`, `fire.wesl` |
| Weather system: rain, snow, mist, cloud, wind, swell | `weather.rs`, `weather.wesl` |
| Snow accumulation, footprints, tracks | `grass/snow.rs`, `grass/tracks.rs`, `snow.wesl` |
| Vertex wind, grass instancing, grass interaction | `grass.rs`, `meadow.wesl` |
| Water, caustics, ripples, underwater fog, reef shader | `water.wesl`, `sea.wesl`, `ripple.wesl`, `underwater.wesl` |
| GPU-style particles on CPU: spray, petals, chips, sparks | `farm/effects.rs` |
| Procedural placement, biome-ish scatter, streaming by zone | `world/flora.rs`, `world.rs` zones |
| Mipmaps, texture grain, tileable detail | `mipmaps.rs`, `grain.wesl` |
| Cluster tuning for lamps (Tiled/Clustered Lighting) | `lamp_clusters()` |

## Plan

Each item: what, why it fits, cost risk. Build in batches of three to five, then one web build.

### Phase 0: Make WebGPU shippable

| # | Task | Done when |
| --- | --- | --- |
| 0.1 | **Done.** Release builds on both backends, benchmark run for both. `bench-farm.py` has `--webgpu` and `--web-dir` (frame times only; draws via Chrome tracing later). | Table above. |
| 0.2 | Fallback: two wasm files, chosen in `index.html` (`?renderer=webgpu` tries `pkg-gpu`, else `pkg`). **Tested in Chrome 2026-12-18** on release builds: default loads `pkg`; `?renderer=webgpu` loads `pkg-gpu`; no `navigator.gpu` and a missing `pkg-gpu` both fall back to `pkg` and enter the farm. Still to do: Safari, Firefox, a phone, and making WebGPU the default once 0.3 passes. | Safari, Firefox and a phone fall back and play. |
| 0.3 | Walk every scene on WebGPU: night, rain, snow, interiors, sailing, diving, settings palettes, resize. Watch the console for validation errors. | No warnings; screenshots match WebGL 2. |
| 0.4 | **Done.** Startup measured on both backends (table above). | Gap against the 25 s baseline recorded. |
| 0.5 | **Done.** Limits documented per backend in [lighting](lighting.md), from the Bevy source; a stress test on WebGPU is still to do. | Limits documented per backend. |
| 0.6 | **Done.** See "WebGPU quality tier" below. | Plan updated. |

### WebGPU quality tier (0.6)

Phase 1 to 3 stay as written and ship on both backends first. WebGPU adds optional extras, each behind its own spike on Bevy 0.20.1 and a Settings toggle, never on by default until it passes the batch gate:

| Extra | Replaces or adds to | Verdict |
| --- | --- | --- |
| Real ambient occlusion (SSAO or GTAO) | Fake AO (1.5) | Try after Batch B; keep 1.5 for WebGL 2 |
| Auto-exposure | Keyframed exposure (1.2) | Skip: the keyframed curve is predictable and already enough |
| Volumetric fog and light shafts | Fog (1.3), god-ray cards (2.2) | Try after Batch C; the cards stay for WebGL 2 |
| Screen-space reflections | Wet pass (2.6) | Skip: water and puddles are small, the sky tint is enough |
| GPU occlusion culling | Visibility ranges (3.2) | Try beside 3.1; may cut CPU draws, the close-view limit |
| TAA | none | Still out: grass would ghost. Use SMAA (3.5) |

### Phase 1: Atmosphere and readability (cheap, no new draws)

| # | Feature (terms) | Why | Risk |
| --- | --- | --- | --- |
| 1.1 | **Done.** **Cloud shadows**: scroll a noise mask over the sun term in the grain/ground shaders, driven by `Weather.cloud` and wind. | Grain already works in world space and weather already knows cloud. Biggest "alive" gain for the least cost. | Per-pixel only. |
| 1.2 | **Done as vignette only.** **Exposure curve + vignette**: hand-driven `Exposure` (EV100) per time-of-day keyframe, soft vignette in `grade.wesl`. | Auto-exposure needs compute; a keyframed curve gives the same dusk-to-night read. | None. |
| 1.3 | **Done, WebGPU only.** **Height/distance fog and aerial perspective**: warm-to-cool fall-off with distance, tinted by sky keyframe, thicker in morning and mist. | Separates the overview layers and hides far pop-in, which lets LOD distances come in. | Must apply to the custom shaders too. |
| 1.4 | **Deferred.** **Hemisphere ambient**: sky colour above, ground bounce below (Spherical Harmonics-style, 2 colours) driven by the clock, replacing the flat `GlobalAmbientLight`. | Cheap fake of skylight and colour bleeding; undersides stop looking flat. | Check material variants. |
| 1.5 | **Done:** soft patches under the farmer and every trunk, rock and shrub; baked vertex AO in the Blender scripts is not done. **Fake AO**: baked vertex AO in the Blender scripts, plus soft blob/contact decals under props and the farmer. | SSAO is not available; the grain already hides banding. | Decals add draws: batch them. |
| 1.6 | **Rim light and leaf backlight**: sun-facing rim in the foliage shader, two-sided translucency on canopies at low sun. | Foliage glows at golden hour, strengthens silhouettes. | Extra shader variants: check P1.4 compile time. |

### Phase 2: Life and game feel

| # | Feature (terms) | Why | Risk |
| --- | --- | --- | --- |
| 2.1 | **Ambient particles**: fireflies at dusk, drifting leaves in autumn, pollen and dust motes in sun shafts. | Reuse the `effects.rs` particle path, seasonal and clock-gated. | Cap counts. |
| 2.2 | **God rays as cards**: additive light-shaft cards from windows, tree gaps and the low sun (Crepuscular Rays, faked). | Real volumetric fog is not on WebGL 2. | Alpha overdraw: few, large, faded. |
| 2.3 | **Done:** plant pop; the game has no door or chest open animation and tool swings are rig clips. **Squash and stretch, anticipation, follow-through** on harvest pop, planting, tool swings, chest and door opens; **easing curves** everywhere things move. | Core of the "Juice" and "Animation Canceling" terms and the clearest feel win for a farm sim. | Small per-effect code. |
| 2.4 | **Done**, with a shake when a tree lands or a rock cracks. **Camera lag, look-ahead, smoothing**: damped follow with a short look-ahead on movement, gentle shake on felling a tree. | Terms from Game Feel; the camera currently follows without these. | Keep motion sickness low: reduced-motion off switch. |
| 2.5 | **Done** for clicks, taps and HUD buttons. **Input buffering** for tool use and menu actions (queue one action during an animation). | Removes dropped clicks on the web. | Test with pointer and touch. |
| 2.6 | **Wet and puddle pass**: rain darkens albedo, drops roughness, adds puddle masks with a cheap sky-tint reflection; dries on a timer. | Wetness, Reflections without SSR. Snow already does the same trick. | Per-pixel only. |
| 2.7 | **Water polish**: shoreline foam band from depth, Fresnel sky tint, flow-map drift. | Terms already half there in `water.wesl`. | Audit first, ship only the gaps. |
| 2.8 | **Adaptive music**: crossfade the BGM layers by time of day and weather. | Fits the music-only rule. | Web streams music off-thread: test. |

### Phase 3: Performance terms that map to the open tracker

These are the [performance tracker](farm-performance-tasks.md) items, relabelled with the new vocabulary. They win over any visual work if frame time is the goal.

| # | Feature (terms) | Tracker |
| --- | --- | --- |
| 3.1 | Merge grass patches, instance repeated props (Instancing, Draw Call Batching). Attacks the 4 ms bind-group cost. | P2.4 |
| 3.2 | **Visibility ranges with dithered LOD crossfade** (HLOD, Dithered LOD Transition, Distance Culling) on trees, props and far grass. | P3.2 |
| 3.3 | **Impostors / billboards** for the farthest trees (Octahedral Impostors). | P3.2 |
| 3.4 | **Render scale with dynamic resolution** plus a sharpen pass, in Settings (Dynamic Resolution, Sharpening; stand-in for DLSS/FSR). | New, overview is GPU-bound |
| 3.5 | **SMAA/FXAA option** beside MSAA (cheaper at 1080p overview). TAA is out: grass would ghost. | New |
| 3.6 | Shader precompile and staged PSO warm-up (Shader Caching, PSO Precaching). | P1.4 |
| 3.7 | Lamp light map (Tiled Lighting, Light Probes idea). | P2.6 |
| 3.8 | Texture streaming and mip bias audit. | P1.5 |

### Phase 4: World-building craft (checks, not code)

Use the list as a review rubric on every new scene: **silhouette readability** (crops against soil from the gameplay camera), **value hierarchy** (interactables brighter than set dressing), **scale reference**, **leading lines** from paths, **color scripting** per time of day, **clutter vs props** budget. Add one line each to the art-style doc and run the squint test in screenshots.

## Not for us, and why

| Terms | Reason |
| --- | --- |
| Path tracing, RT shadows/GI/reflections, BVH, TLAS/BLAS, ReSTIR, denoisers, Lumen-style GI, DDGI, surfel/voxel GI, MegaLights | No hardware ray tracing or compute on WebGL 2. Baked or faked light covers the look. |
| Nanite-style virtual geometry, meshlets, virtual shadow maps, virtual texturing, bindless, async compute, variable rate shading, render graph work | Needs compute or APIs WebGL 2 lacks; our geometry budget is low poly by choice. |
| DLSS, XeSS, frame generation, TSR | Vendor or compute based. Replaced by 3.4. |
| SSAO/HBAO/GTAO, SSR, SSGI, contact shadows (screen space), SSS | Screen-space compute passes; faked in 1.5, 2.6. |
| Control Rig, motion matching, full-body IK, strand hair, cloth, destruction, vehicle and soft-body physics | Out of scope for a farm sim with a low-poly rig. Foot IK is the one to revisit later for slopes. |
| Spatial audio, HRTF, convolution reverb, procedural audio, footstep surfaces | Project is music only. |
| Open-world streaming, World Partition, data layers | Zone streaming already exists. |

## Order and gates

0. **Done: WebGPU spike, gate passed.** Next: Phase 0 below.
1. Spike first: confirm each Phase 1 and 2 item works on the chosen backend with Bevy 0.20.1 in a throwaway branch.
2. Batch A: 1.1, 1.2, 1.3, 1.4 (one web build). Batch B: 2.3, 2.4, 2.5, 1.5. Batch C: 2.1, 2.2, 2.6, 1.6. Phase 3 interleaves, starting with 3.1 and 3.4.
3. Gate for every batch: `python scripts/bench-farm.py --headless --runs 3`, p50 no worse than baseline (overview 19.6 ms, close 14.0 ms), no `index lists are full` warnings at night, light and dark checks at phone, tablet and desktop widths, reduced-motion respected.
4. Anything that fails its gate is cut or made a Settings toggle, not shipped on by default.
