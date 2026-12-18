# Game-dev vocabulary: what we use, what we add

Source: the senior-dev term list in `Documents/gamedevterm.md`. This maps each group onto Orchard Farm (Bevy 0.20.1, WebGL 2 browser build plus Windows) and ranks what is worth building.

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
| 0.2 | Fallback: build with both backends and choose at runtime (WebGPU if `navigator.gpu` gives an adapter, else WebGL 2), or ship two wasm files and choose in `index.html`. Test that the choice works. | Safari, Firefox and a phone fall back and play. |
| 0.3 | Walk every scene on WebGPU: night, rain, snow, interiors, sailing, diving, settings palettes, resize. Watch the console for validation errors. | No warnings; screenshots match WebGL 2. |
| 0.4 | Startup: re-measure shader and pipeline compile time. | Gap against the 25 s baseline recorded. |
| 0.5 | Re-evaluate the lamp budget in [lighting](lighting.md); with storage buffers the 204-lamp and 64-tile limits may not apply on WebGPU. | Limits documented per backend. |
| 0.6 | Re-rank Phase 1 to 3: compute effects (SSAO, TAA, volumetric fog, auto-exposure) become real options on WebGPU only, as an optional quality tier. | Plan updated. |

### Phase 1: Atmosphere and readability (cheap, no new draws)

| # | Feature (terms) | Why | Risk |
| --- | --- | --- | --- |
| 1.1 | **Cloud shadows**: scroll a noise mask over the sun term in the grain/ground shaders, driven by `Weather.cloud` and wind. | Grain already works in world space and weather already knows cloud. Biggest "alive" gain for the least cost. | Per-pixel only. |
| 1.2 | **Exposure curve + vignette**: hand-driven `Exposure` (EV100) per time-of-day keyframe, soft vignette in `grade.wesl`. | Auto-exposure needs compute; a keyframed curve gives the same dusk-to-night read. | None. |
| 1.3 | **Height/distance fog and aerial perspective**: warm-to-cool fall-off with distance, tinted by sky keyframe, thicker in morning and mist. | Separates the overview layers and hides far pop-in, which lets LOD distances come in. | Must apply to the custom shaders too. |
| 1.4 | **Hemisphere ambient**: sky colour above, ground bounce below (Spherical Harmonics-style, 2 colours) driven by the clock, replacing the flat `GlobalAmbientLight`. | Cheap fake of skylight and colour bleeding; undersides stop looking flat. | Check material variants. |
| 1.5 | **Fake AO**: baked vertex AO in the Blender scripts, plus soft blob/contact decals under props and the farmer. | SSAO is not available; the grain already hides banding. | Decals add draws: batch them. |
| 1.6 | **Rim light and leaf backlight**: sun-facing rim in the foliage shader, two-sided translucency on canopies at low sun. | Foliage glows at golden hour, strengthens silhouettes. | Extra shader variants: check P1.4 compile time. |

### Phase 2: Life and game feel

| # | Feature (terms) | Why | Risk |
| --- | --- | --- | --- |
| 2.1 | **Ambient particles**: fireflies at dusk, drifting leaves in autumn, pollen and dust motes in sun shafts. | Reuse the `effects.rs` particle path, seasonal and clock-gated. | Cap counts. |
| 2.2 | **God rays as cards**: additive light-shaft cards from windows, tree gaps and the low sun (Crepuscular Rays, faked). | Real volumetric fog is not on WebGL 2. | Alpha overdraw: few, large, faded. |
| 2.3 | **Squash and stretch, anticipation, follow-through** on harvest pop, planting, tool swings, chest and door opens; **easing curves** everywhere things move. | Core of the "Juice" and "Animation Canceling" terms and the clearest feel win for a farm sim. | Small per-effect code. |
| 2.4 | **Camera lag, look-ahead, smoothing**: damped follow with a short look-ahead on movement, gentle shake on felling a tree. | Terms from Game Feel; the camera currently follows without these. | Keep motion sickness low: reduced-motion off switch. |
| 2.5 | **Input buffering** for tool use and menu actions (queue one action during an animation). | Removes dropped clicks on the web. | Test with pointer and touch. |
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
