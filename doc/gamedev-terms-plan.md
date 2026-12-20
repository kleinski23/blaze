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
| 3.1 | **In progress:** street lamps and fire pits reuse geometry across placement batches; string lights retain fixture assets across layout rebuilds, with headless sharing/independence checks. Merge grass patches and rank/batch the highest-cost repeated props next (Instancing, Draw Call Batching). Frame-time gains remain unmeasured. | P2.4 |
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

### Ambient particle implementation in progress

Task 2.1 now shares the effects particle path for dusk fireflies and fair-weather daytime motes. Spawning is capped at 32 live ambient flecks, with shared meshes and materials, emissive fireflies, finite lifetimes, winter suppression and reduced-motion suppression. Interiors and sailing clear existing ambient particles and suppress spawning. Autumn now has a saved web setting and a native `ORCHARD_AUTUMN` switch. Winter takes precedence if both native switches are set. Autumn uses warm canopy foliage and tumbling petal geometry for falling leaves; trunk geometry and canopy wind layering are preserved. Build, visual checks and the batch performance gate remain pending because this cloud session has no Rust toolchain installed.

#### Task 2.1 verification when Rust is available

- Run `cargo check --locked` and the existing test suite with `cargo test --locked`.
- Build the web version using the repository build workflow. In fair weather, check sparse daytime motes and emissive fireflies after 18:00 with both renderers.
- Enter an interior, board a boat, enable winter and enable reduced motion. Each should remove ambient particles and stop new ones. Disable each condition and confirm spawning resumes outdoors.
- Check rain suppresses new particles and existing particles expire within seven seconds. Confirm no ambient particles spawn while diving.
- Observe at phone, tablet and desktop widths, including dusk transitions and ending the day. Confirm particles remain subtle and readable without looking like tool rewards.
- Run the batch performance gate above and compare frame times against the baseline before marking 2.1 complete. The maximum is 32 live ambient entities and one spawn per update, even following a long frame.

- Autumn verification: toggle autumn, winter and neither in Settings, reload and confirm the selected season persists. Check oak, apple and pear canopies, their wind and harvest animations, and the trunk colour. Confirm leaves tumble only in autumn, stop in rain and under the same suppression conditions as other ambient particles, and return to motes/fireflies when autumn is disabled. Native runs use `ORCHARD_AUTUMN=1 cargo run --locked`.

Autumn polish: falling leaves now originate near broadleaf tree roots at crown height, use three shared amber/gold/rust materials, and remain active under overcast skies. Leaf geometry, wind drift, finite lifetime and the global ambient cap are shared with the existing effects path. Check leaf placement on raised terrain and transformed trees during the manual pass.

### Task 2.2 implementation awaiting verification

Added a pool of eight additive sunlight cards sharing one mesh and material. Vertex alpha softens the edges and fades the beam toward the floor. Nearby broadleaf trees supply outdoor anchors; window wall sections supply indoor anchors. Cards are hidden outside daylight, in rain, cloud, winter and while sailing. They are static, without animation that requires a reduced-motion exception.

Cargo compilation, both-renderer screenshots and the batch performance gate remain pending. Verify window anchors on upper storeys, hidden/cutaway walls, entering and leaving interiors, and raised ground. The current direction is an artistic fixed angle and does not track the sun or compute occlusion. Check for beams crossing solid walls or floors before enabling this for release. Tune opacity at phone/tablet/desktop sizes and ensure the eight-card cap remains stable as trees and buildings are changed.

### Remaining Phase 2 implementation awaiting verification

Tasks 2.1, 2.2, 2.6, 2.7 and 2.8 now have local implementations. Keep them open in the verified progress table until Cargo, renderer checks and the batch performance gate pass.

- 2.6 extends the existing rain/drying path with stationary puddle masks, lower roughness and a view-dependent sky wash. Wetness continues to decay over roughly 50 seconds. Masks target low, upward-facing surfaces. Raised terrain and interior shelter need review; this does not calculate roof occlusion or real reflections.
- 2.7 audit found shoreline-depth foam, procedural flow drift, rain rings, wakes and lamp reflections already present. Added Schlick Fresnel to the sea sky tint. Existing procedural drift is retained instead of adding another flow texture.
- 2.8 selects dawn/day/evening/night music, with rain or heavy cloud selecting the grove mix. Both native and browser players crossfade over three seconds, loop the selected mix, respect volume controls and retire faded players. A four-second hold prevents rapid switching. These are crossfades between the existing full mixes; no separate musical stems were available.

Verification still required

1. Run `cargo check --locked`, `cargo check --locked --target wasm32-unknown-unknown`, and `cargo test --locked`, including the new day/weather music-selection test.
2. Build and run WebGL 2 and WebGPU. Inspect puddle formation and drying through a full rain cycle, night, winter, interiors and raised ground. Check reflections do not glow at night or obscure the painted surface.
3. Inspect sea foam and Fresnel from close and overview cameras, sailing, shore, islands and night. Existing drift should remain continuous.
4. Listen through dawn/day/evening/night and rain transitions. Check browser autoplay after the first click, mute/unmute during a fade, tab suspension, day reset and sustained playback. Confirm the outgoing player stops and no overlapping players accumulate.
5. Run the three-pass batch benchmark, night warning checks, reduced-motion pass and phone/tablet/desktop screenshots described above.

Next implementation work after this verification is Batch C item 1.6, foliage rim light and backlight. Phase 3 performance work remains open and can begin with measured bottlenecks after the new effects have been benchmarked.

### Batch C implementation complete, validation pending

Item 1.6 now adds a sun-facing rim and warm two-sided backlight to broadleaf sprays, strengthening at low sun. It uses the existing painted-material shader and the spare `snow.z` uniform channel to identify foliage. It adds no shader variants, textures or render passes. Light strength follows the directional sun and is suppressed by snow and cloud shadow. Bark and other painted materials retain the default zero foliage flag. Autumn colour changes now update painted material handles as well as standard handles, fixing the conversion gap found during review.

All four Batch C items (2.1, 2.2, 2.6, 1.6) have local code. This is implementation completion only. Keep the progress checklist open until the required Cargo, renderer and performance gates pass.

Additional 1.6 checks: inspect oak/apple/pear from both sides at noon, golden hour and night in summer/autumn/winter. Confirm bark and buildings receive no foliage glow, snow suppresses it, wind and harvesting still work, autumn toggles update painted trees, and the night palette remains dark. Compare startup shader compilation and the three-run benchmark against the baseline. No Rust toolchain is currently available in this cloud session, so Rust/WESL compilation and these runtime checks remain pending.

Next task is Batch C validation, followed by Phase 3 profiling of measured CPU/GPU bottlenecks.

### Performance preparation with runtime validation deferred

Removed scene-sized temporary allocations from the new ambient effects. Sunlight cards now retain the nearest eight anchors in fixed storage instead of collecting and sorting the entire scene each frame. Autumn leaf spawning selects a nearby tree with two allocation-free traversals. The FPS monitor uses a deque so retiring its oldest frame does not shift the full history every frame. Added tests for nearest-anchor ordering, radius/invalid-anchor rejection and frame-history eviction, to run with the deferred Cargo checks.

This prepares P2.2/Phase 3 work without claiming measured frame-time improvements or marking profiling tasks complete. Runtime validation remains deferred at the owner's request. Next implementation candidate is 3.4, an explicit render-scale setting before automatic resolution adjustment; baseline comparisons and sharpen-pass tuning will require the renderer.

### Task 3.4 render-scale implementation, validation deferred

Browser Settings now provides saved 100%, 85%, 75%, 50% and Automatic render resolution modes. The default remains 100%. The Rust window path adjusts the scale-factor override while preserving logical dimensions so DOM controls keep their CSS size and camera pointer coordinates remain logical. Device scale factor changes are included when applying the requested resolution.

Automatic mode warms up for five seconds, then adjusts scale in five-percentage-point steps after three-second sampling windows, bounded to 50–100%. It ignores invalid deltas and pauses longer than 100 ms, and resets sampling while the document is hidden. It uses real frame time as a load signal, not GPU timing, so CPU-bound scenes may reach the minimum without improving speed. Added a controller test covering downscaling, bounds, recovery and stall rejection for the deferred test run.

Render scale and optional sharpening are implemented, pending native/web compilation and live checks. Task 3.4 remains unverified. Verify canvas physical size, CSS layout, picking, touch, fullscreen, resizing, moving between different-DPI displays and Automatic mode on both renderers. Confirm 100% restores the original output and compare frame times and readability before changing defaults. Runtime validation remains deferred at the owner's request.


### Local continuation — 19 December 2026

Recovered the cloud patch and both new source files from `blaze-cloud-changes.zip` onto its exact base commit, `50675408c8b95ce14d6fcfb4392172ddeb169864`, in branch `codex/finish-cloud-upgrades`.

Task 3.4 now includes a saved **Sharpen image** checkbox. It uses Bevy's contrast-adaptive sharpening at strength 0.35, defaults off, and removes the camera component when disabled so no sharpening pass runs. New farm cameras inherit the current setting. Native runs can enable it with `ORCHARD_SHARPEN=1`. Automatic resolution restarts its five-second warmup after a hidden tab. Ambient particles and sunlight cards now explicitly suppress themselves while diving; existing ambient flecks are removed immediately rather than relying on the player's elevation.

Installed Rust 1.100.1, rustfmt, Clippy and the WebAssembly target locally. Native `cargo check --locked`, inline browser JavaScript syntax, focused formatting and whitespace checks pass. Fixed mutable material bindings in the recovered canopy season system. Both frame-monitor tests pass independently. `cargo check --locked --target wasm32-unknown-unknown` also passes, covering the browser-only resolution and audio paths. The full test suite now passes; see the 20 December results below. Strict Clippy still reports existing dead code, unused mutability and other lints across the repository; the whole-repo formatting check also reports existing differences in 16 files. The cloud-added window and ambient-effect code now precedes the test modules. The renderer, listening checks, resolution/picking/fullscreen checks and benchmark gates above remain required before marking the batch verified. Compare sharpening off/on at every scale, inspect fine foliage and painted grain for halos or shimmer, and confirm the checkbox persists through reloads and area changes. Sharpening runs at the canvas render resolution; browser scaling still enlarges that canvas to its CSS size.


### Local validation — 20 December 2026

`cargo test --locked` passes: six library tests and 383 game tests, with one existing ignored test for the hidden shoal. The canopy sharing test now expects the intentional bark/foliage material split and checks that each material is shared across trees while the two sets remain distinct. Music, sunlight-anchor selection, frame history and all automatic-resolution controller tests pass.

Native and default WebAssembly source checks passed during this continuation. Browser JavaScript syntax, focused Rust formatting and whitespace checks pass. Strict Clippy and whole-repository formatting still have the existing issues noted above. `cargo build --locked` passes and produces `target/debug/bevy-horde`. Run it from the repository root with `source "$HOME/.cargo/env"` followed by `cargo run --locked -- --dev`. WebGPU-specific compilation, shader/rendering checks, audio listening, device-size/pointer checks and benchmarks remain pending; Batch C and task 3.4 are not yet visually or performance verified.


### Browser validation continuation

A browser coordinate probe found that changing the window resolution also changed the canvas's CSS size, shrinking the displayed game. The canvas now tracks the effective render scale in its layout size and applies the inverse visual transform; a browser probe at 50% confirmed that the resulting canvas covers the full 800 × 400 area and that a pointer at (400, 200) maps to logical (400, 200). The game still needs end-to-end checks for rendering, mouse, touch, resizing and device-pixel-ratio changes in both browsers/renderers.

Native `cargo build --locked` succeeded, but an attempted run on this Intel Mac (macOS 15.7.1) failed before game startup: the installed Metal compiler rejected the Metal 3.2 language version requested by wgpu. An OpenGL backend attempt found no compatible GPU. This machine has Intel Iris Pro and AMD Radeon R9 M370X graphics; a successful compile is not evidence the game starts here. See the browser packaging and smoke-test result below.

An isolated browser copy of the game page verified that the 50% selector and sharpening and winter controls persist across reloads, and that enabling winter disables autumn. A simulated 50% effective scale exercised the actual page CSS and observer: the canvas layout width became 297.5 CSS pixels while its transformed dimensions matched the 595 × 736 container. The in-app browser reported WebGL 2 unavailable, so no game rendering or picking was exercised there.


`cargo build --locked --target wasm32-unknown-unknown` completed successfully with the resolution change, and `wasm-bindgen` 0.2.130 packaged a development WebGL build in `target/web/pkg`. The local package uses links to the checkout’s assets and workspace and is for this machine only, not a release artifact. The repository Chrome benchmark was attempted with one short run. Chrome selected SwiftShader software rendering; the game did not reach `orchard:curtain-revealed` after more than four minutes, so the run was stopped without a frame-time result. Shader visuals, in-game input, audio, the WebGPU build and the performance gate remain unverified. A hardware-accelerated browser or supported GPU is needed for a meaningful benchmark.

### Merge and WebGPU source validation — 20 December 2026

The environmental, audio and resolution upgrades were committed as `713eab2`, published on `codex/finish-cloud-upgrades` and fast-forwarded into GitHub's `main` at the owner's request. The transfer archive is excluded from Git.

The final `cargo test --locked` run passed all 390 tests (six library tests and 384 game tests), with one existing game test ignored. This includes the headless light-shaft system test alongside the music, frame-history and adaptive-resolution tests.

WebGPU source validation also passed with the same unstable browser API flag used by `scripts/build-web.ps1`:

```bash
cargo check --locked --target wasm32-unknown-unknown --features webgpu \
  --config "target.wasm32-unknown-unknown.rustflags=['--cfg=web_sys_unstable_apis']"
```

This closes the outstanding WebGPU source compilation check. A complete WebGPU build/package, shader execution, visual and audio checks, in-game pointer/touch and resize checks, and release benchmarks on supported hardware remain open. Batch C and task 3.4 still require that runtime evidence; merging does not mark their visual or performance gates complete.

A headless Bevy ECS test also ran the sunlight preparation and update systems with a player and tree present. It passed without query conflicts and confirmed the eight cards share one mesh and one material.

### WebGPU package and benchmark selection — 20 December 2026

The full development WebGPU build passed with `cargo build --locked --target wasm32-unknown-unknown --features webgpu` and the same `web_sys_unstable_apis` configuration used above. `wasm-bindgen` 0.2.130 generated `target/web/pkg-gpu`; its WebAssembly file is 154,400,126 bytes, its WebAssembly header is valid and its generated JavaScript passes syntax checking. This is a development package, with the existing local asset/workspace links, rather than a portable release artifact.

Fresh headless and visible Chrome sessions both reported no WebGPU adapter on this Intel Mac. The packaged `--webgpu --headless --runs 1 --seconds 1` benchmark selected the page's WebGL fallback and was correctly rejected before recording any frame times. Previously that fallback could have been measured as if it were the requested WebGPU build.

The page now exposes its selected package through `data-renderer-package`. The benchmark verifies it before entering the farm, rejects unidentified older pages and failed initialization, and includes `build_renderer` in steady-state reports. Seven browser integration tests passed against the real page loader with stub renderer modules and adapters; run `python3 scripts/test-bench-renderer.py` with Chrome and Playwright installed. This is P0.5 benchmark preparation, not measured performance improvement.

The WebGPU development build and package are now verified. Shader execution, visual/audio/input checks and the three-run release benchmark gates still require supported GPU hardware. Batch C and task 3.4 remain open for that runtime evidence.
