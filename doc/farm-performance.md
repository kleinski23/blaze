# Orchard Farm performance

The [performance task tracker](farm-performance-tasks.md) records completed changes, the active task and the evidence required to close each phase. Update it in the same change whenever a tracked task is finished.

## Baseline

### Native desktop, 2026-12-28

On Windows with an RTX 3060 Ti, the [native benchmark](native-desktop.md) uses the dev farm, Full graphics, a fixed noon sun and uncapped presentation. Each view gets 60 seconds after warmup. The weather continues to advance, so compare wide against wide and close against close. The native game lacks the browser HUD.

The comparison binary used the release profile with ThinLTO and eight code generation units for the final crate. The ordinary release profile is unchanged. To reproduce the binary from the repository root, use the following PowerShell commands in a new session.

```powershell
cargo rustc --locked --release --bin bevy-horde -- -C lto=thin -C codegen-units=8
$env:BEVY_ASSET_ROOT = $PWD.Path
$env:ORCHARD_TIME = '3'
$env:WGPU_BACKEND = 'vulkan'
.\target\release\bevy-horde.exe --dev --bench
```

| Renderer | Canvas | Wide FPS | Wide p95 ms | Close FPS | Close p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| Electron WebGL 2 | 1920 × 1050 | 29.1 | 48.8 | 31.3 | 69.7 |
| Chrome WebGL 2 | 1920 × 1080 | 38.4 | 37.8 | — | — |
| Vulkan, builds finished | 1920 × 1080 | 85.8 | 12.61 | 116.4 | 9.61 |
| DirectX 12, FXC, builds finished | 1920 × 1080 | 28.0 | 42.78 | 32.6 | 47.80 |
| DirectX 12, DXC, indirect draws, builds finished | 1920 × 1080 | 36.6 | 32.97 | 50.8 | 27.11 |
| DirectX 12, DXC, direct draws, builds finished | 1920 × 1080 | 83.0 | 13.46 | 112.1 | 9.99 |
| Vulkan | 1920 × 1080 | 62.9 | 31.44 | 82.3 | 31.94 |
| DirectX 12 | 1920 × 1080 | 27.0 | 48.97 | 45.8 | 29.94 |
| Vulkan | 1536 × 864 | 105.6 | 10.44 | 121.8 | 11.38 |
| DirectX 12 | 1536 × 864 | 34.3 | 39.28 | 54.0 | 23.60 |

Each row is one run. The 1080p Vulkan repeat after compilation met the 16.7 ms p95 target in both views, with p99 of 13.21 ms wide and 11.24 ms close. Switching the same native executable from FXC to DXC improved both DirectX 12 views but missed the target. The rebuilt DXC release with direct draws met the p95 target in both views, with p99 of 18.14 ms wide and 17.94 ms close. The unlabeled 1080p native runs overlapped compilation. The 864p Vulkan close view still spiked to 62.39 ms at p99.

Browser samples used the earlier release web build before the foliage change and football merge. These are directional comparisons, not an isolated measurement of the cost of WebGL. Without a backend override Bevy selected Vulkan on this machine. Keep the default and verify the adapter on other hardware.

**What changed.** The old wind system changed all 2,883 plant roots per frame. With the new camera test, 1,104 changed in the wide sample and 591 in the close sample. The margin covers nearby plants and allows extra room for trees casting shadows into view. Contact reactions settle even outside the frame. Wind resumes at the current time when the camera returns. These counts measure avoided transform work. They cannot establish how much of a frame-rate difference comes from animation alone.

### Where the frame goes, 2026-12-17

Named release build, headless Chrome, RTX 3060 Ti, noon, uncapped.

**Limit by view.** Close view took 13.5 to 14.0 ms at 640 × 360, 720p and 1080p alike, so the CPU sets its pace. Overview took 20.4, 25.2 to 27.1 and 34.3 ms at those sizes, so GPU pixel cost matters there. Other GPU load raised these overview figures; a later quiet run measured about 19 ms at 720p.

**CPU.** Almost all of it is Bevy rendering; game systems are small. Close view, ms per frame: render schedule 10.1, of which `prepare_mesh_bind_groups` 4.2 and command submission 3.2; main app 3.4. Overview: render schedule 19.2, `prepare_mesh_bind_groups` 4.4, submission 9.1.

**Why bind groups cost so much.** Without storage buffers (WebGL 2), Bevy 0.20.1 gives each mesh its own metadata buffer and rebuilds three bind groups per buffer every frame, visible or not. Grass alone is 769 meshes. Fewer mesh assets should cut this; merging grass patches is the first thing to try. Not yet tested.

**Lamps.** Switching point lighting off in the running shader left overview at noon unchanged (18.4 to 19.1 ms with, 18.6 to 19.1 ms without). The 64-tile lamp fix is not a cost there, and a light map would not speed up this view on this PC. Night was not timed.

### Held-scene baseline, 2026-12-17

`python scripts/bench-farm.py --headless --runs 3`: release web build, RTX 3060 Ti, 1280 × 720, noon held, frame cap and vsync off, a fresh browser for each pass, 10 s per sample. Medians of the three passes, with the spread between them.

| View | p50 | p95 | p99 | Draws | Triangles |
|---|---:|---:|---:|---:|---:|
| Overview | 19.6 ms (spread 1.1) | 24.5 ms (14.6) | 30.7 ms (20.0) | 1,510 | 7.1 million |
| Close | 14.0 ms (spread 0.3) | 30.0 ms (15.5) | 32.0 ms (16.1) | 812 | 2.8 million |

Compare p50 between builds. p95 and p99 vary too much between passes to show a change. The 16.67 ms p95 target is not met in overview, and the close view met it in only one pass.

The build includes the paving no longer casting shadows. A one-pass trial without that change submitted 9.2 million triangles in overview and 4.9 million close up, so it saves about 2.0 million a frame. That trial ran during a compile, so its frame times are not comparable.

Built from a working tree that other work was also changing, so rebuild and remeasure before judging a later change against these numbers.

### Integrated graphics, 2026-12-23

AMD Radeon graphics (Ryzen 5 5625U, 512 MB dedicated), headless Edge, WebGL 2, 1280 × 720, overview at the start point, on the first morning, frame cap and vsync off. A `web-quick` build with switches to hide groups of things in one running game, 4.5 s per sample. Repeats of the same switch differed by about 10%.

| Drawn | Median frame | Draws | Triangles |
|---|---:|---:|---:|
| Everything (4 samples) | 405–440 ms | 3,380 | 11.8 million |
| Without grass (2) | 251, 273 ms | 3,200 | 7.7 million |
| Without sun shadows (1) | 335 ms | 1,570 | 7.6 million |
| At half resolution (2) | 316, 354 ms | 3,380 | 11.8 million |
| Without characters (1) | 403 ms | 1,810 | 10.1 million |
| Without bloom (1) | 422 ms | 3,370 | 11.8 million |
| Without characters, shadows and grass (1) | 91 ms, uneven | 810 | 2.8 million |

- Grass is the largest single cost. Characters cost little time here, though they are nearly half of all draws.
- Dedicated graphics memory was full (about 480 MB) with 1.0 to 1.4 GB more in shared memory. An earlier run on the same build had longer frames (574 ms) and one 13-second stall.
- The published release build, on the same PC and settings, showed 680 to 890 ms a frame in its own monitor soon after entering.

**After the changes below**, same PC, build profile and start point, one page load for each build, 4 s per sample. Pictures of both builds at the start point looked the same by day, at sunset and at night, and while zooming in.

| View | Median frame before | After | Draws | Triangles | Graphics memory |
|---|---:|---:|---:|---:|---:|
| Overview (4 samples) | 390–405 ms | 245–250 ms | 3,380 → 2,915 | 11.8 → 8.1 million | 794 → 691 MB |
| Close (3) | 189–205 ms | 136–144 ms | 1,665 → 1,220 | 4.5 → 3.4 million | |

- **Grass** draws one triangle a blade instead of three from more than 22 m, which is always the case in the overview. Squares nearer than that are sown again with bent blades as the camera reaches them (`refine` in `grass.rs`), and let go at 26 m. Every blade is still there. A vertex is 16 bytes instead of 28.
- **Do not use `compress_positions` on a mesh kept only on the GPU.** Bevy 0.20.1 recomputes its bounds from the packed positions as it is extracted, gets none, and unpacks every point to one spot: the grass vanished without an error. Grass packs its own positions and unpacks them with its transform. That also leaves it without the metadata that costs three bind groups a mesh each frame in WebGL 2.
- **Ground** zones with no slope steeper than the lowest sun can throw no shadow, so 48 of 80 skip the shadow maps (`lies_flat` in `world.rs`).
- **The campfire** throws no shadows by day, when the sun hides them. Its six maps took over 400 draws. Its light is the same; the shadows fade in as dusk begins (`shaded_share` in `light.rs`).
- **Automatic resolution** ignored every frame longer than 0.1 s, so it never helped below 10 frames a second. It now ignores only single ones. Tried live: it went from full to half resolution in about 25 s, and the overview from about 260 to 178 ms. It stays off unless picked in Settings.
- A profile of the new build spends most of what is left in WebGL calls, above all draw submission; game systems are small. Fewer draws is the next lever: characters are nearly half of them.
- Benchmark with the game's canvas focused. Without focus the game paces its frames differently.

**Joining each person's pieces**, the same day (`join.rs`). A person was 35 to 57 pieces, one for each paint of each part, and each is a draw, again in every shadow map. Now they are one mesh for each finish: clothes, shiny, hair, blush and outline.

| View | Draws before | After | Median frame before, 2 loads | After, 3 loads |
|---|---:|---:|---:|---:|
| Overview | 2,918 | 1,646 | 292, 245 ms | 252, 317, 283 ms |
| Close | 1,220 | 798 | 168, 139 ms | 130, 198, 157 ms |

- **No gain in frame time on this PC.** Builds took turns, one page load each, five samples of 3 s. The same build differed by more from load to load than the two builds did. The quickest single samples were 239 against 248 ms in the overview and 137 against 128 ms close up. An earlier try and a last pair were thrown out because other programs had the processor. A faster graphics card, which waits more on draws, was not tried.
- Old and new pictures matched by eye with all 27 villagers lined up in front of the camera, by day and at night, and with the farmer changing into store clothes and back.
- A joined skinned mesh needs `generate_skinned_mesh_bounds` and `DynamicSkinnedMeshBounds`. Without them villagers vanished from view, while their shadows stayed. The ordinary view did not show it; the line-up did.

### Low graphics, 2026-12-23

**Settings → Graphics → Low** is a mode of its own ([quality.rs](../src/quality.rs)); Full draws what it did before. It holds from start to close. `?graphics=low` or `full` decides for one visit, and `ORCHARD_GRAPHICS=low` for a native run.

Low has a quarter of the grass, each blade plain and twice as broad, in 8 m meshes; no sun or fire shadows, bloom, edge smoothing or character outlines; path stones with half the sides; villagers who stand still; 75% resolution unless changed, kept apart from Full's choice; and WebGPU where the browser has it.

The same integrated-graphics PC and method as above, release builds as the installer unpacks them, one page load each, 4 s samples after 45 s to settle.

| Mode | Overview, median frame | Average fps | Close, median frame | Average fps |
|---|---:|---:|---:|---:|
| Full, WebGL 2 | 253–260 ms | 4 | 147–148 ms | 7 |
| Low, WebGPU | 36–41 ms | 23–24 | 29 ms | 34 |

Full submitted 1,647 draws in overview, as it did before Low was added. The farm was entered after 82 s in Full and 27 s in Low.

- WebGPU is a large part of the gain. An earlier Low build, on an older commit, took 89–104 ms in overview on WebGL 2, and with still villagers 39–41 ms on WebGPU.
- Low was held back by the processor here, by Bevy's work for each object. The next section deals with that.
- Night, snow and the settings panel were checked by eye on WebGPU. Interiors, sailing and diving were not.

`scripts/build-installer.ps1` packs the game with both renderers, a launcher and an installer into `target/installer/Blaze Valley Setup.exe`.

### Joined scenery in Low, 2026-12-23

Low joins scenery that never moves into one mesh per finish for each 16 m of ground ([still.rs](../src/still.rs)): wild plants, rocks, the jetty, port, bridge and camp pieces. Lamp posts, field debris, lotus floats, fences and the coop are joined each on its own. A block is joined again when paving, shaped ground or a building covers or bares one of its plants. Plants no longer sway in Low. Trees stay apart, as they shake and shed.

The game's objects fell from 20,700 to about 8,000, and those with a mesh from 8,364 to about 3,450.

Same PC, quick (not release) WebGPU builds taken in turn, one 4 s sample per launch. Ranges cover the settled samples.

| View | Resolution | Processor time a frame, before | After | Average fps, before | After |
|---|---|---:|---:|---:|---:|
| Overview | 75% | 28–30 ms | 21–23 ms | 24–28 | 24–27 |
| Close | 75% | 24–25 ms | 18–20 ms | 37–39 | 36–42 |
| Overview | 50% | 28 ms | 21 ms | 35 | 38 |
| Close | 50% | 19 ms | 19 ms | 48 | 52 |

- One After sample, taken while the PC was busy, had 33 ms of processor time and is left out of the range.
- At 75% the graphics chip is now the limit in overview, so average fps there did not rise. Every few frames the game waits about 100 ms for it to catch up, before and after. Lowering the resolution raises fps, so the cost is mostly pixels. The next section deals with that.
- Blocks of 8 m drew 4% fewer triangles and were no faster.
- Paving over plants and removing it, night and snow were checked in the game. Moving a building and working the field were not.

### Cheaper pixels in Low, 2026-12-23

WebGPU timestamps put 32–34 of the 34–36 ms the graphics chip spent on a Low overview frame in the main opaque pass. Water, grading and tone mapping took about 1.5 ms together. Variants of the shader, switched every half second within one page so that other programs disturbed them alike, split that pass up:

| Variant | Opaque pass, overview |
|---|---:|
| Low as it was | 36.4 ms |
| No painted grain | 29.9 ms |
| No grain, a bare sun and sky | 15.4 ms |
| No scenery pixels at all | 11.9 ms |

So Low builds the scenery, grass and snow shaders with `LOW_GRAPHICS` (`lighten` in [quality.rs](../src/quality.rs)):

- [plain.wesl](../assets/shaders/plain.wesl) lights them with the same sun, lamps, sky and highlights as Bevy's shader, without shadows, reflections or lamps with a size. **It ignores shadow maps, so a light that casts shadows in Low needs them added there.** Characters and see-through things keep Bevy's lighting.
- The grain keeps its washes and dabs, from two flat noises instead of five solid ones. The fine tooth and flecks are gone.
- Outdoor lamps are out by day. The sun drowned their faint glow, but every pixel in reach still paid for it, about 4 ms in overview. They come up as dusk begins.

Same PC, quick WebGPU builds at 75%, one launch each. Before is the joined scenery above.

| View | Graphics chip, before | After | Average fps, before | After |
|---|---:|---:|---:|---:|
| Overview, day | 34 ms | 17 ms | 19 | 36 |
| Overview, night | 34 ms | 19 ms | 28 | 44 |
| Close, day | 24 ms | 10 ms | 42 | 57 |
| Close, night | 22 ms | 12 ms | 43 | 55 |
| Close, winter | 23 ms | 11 ms | 39 | 55 |

- The before overview read 19 fps here but 24–27 in the runs above, so trust the chip times over the fps.
- Most of what is left of the pass is there without any scenery pixels: 3 million triangles, the grass and the characters. In close view the processor is the limit again.
- Full took 111.5 ms of the chip in overview with the old code and the new.
- Low on WebGL 2 was checked by eye by day and at night. Interiors, sailing and diving were not.

### Earlier exploratory samples

The release browser build on an RTX 3060 Ti at 1280 × 720 averaged 19.4 ms per frame in the farm overview and 14.9 ms in close view. The overview submitted about 1,456 draws and 14 million triangles, including 3.9 million shadow triangles. These are short exploratory samples. Suppressing WebGL draws left about 18.9 ms per frame, so the next trace should identify time in gameplay systems, visibility, render preparation and browser scheduling before attributing cost to individual systems.

The first scripted Chrome baseline had overview p95 values of 109.1, 30.3 and 30.3 ms. Close-view p95 was 24.2, 54.7 and 60.5 ms. The run-to-run spread is too large to resolve small improvements. Measure grass generation and building-move rebuilds directly, since the idle camera samples rarely execute that code.

A named Chrome CPU trace from startup through first play was dominated by WebGL program-status calls (`getProgramParameter`). Grass generation and PNG decoding also appeared. Prioritize measuring which shader variants are built before the first playable frame. Compare cold and warm caches, and test whether preparing fewer variants up front or staging their creation reduces the longest stalls while keeping the same materials in play.

### Startup comparison

The instrumented named release build ran in headless Chrome at 1280 × 720 on the RTX 3060 Ti. Three fresh browser contexts were paired with a second navigation in the same context. All six launches responded to the camera control after the first FPS report.

| Pair | Fresh context first draw | Fresh context first FPS report | Repeat first draw | Repeat first FPS report |
|---|---:|---:|---:|---:|
| 1 | 26.3 s | 67.4 s | 25.3 s | 26.7 s |
| 2 | 26.6 s | 28.1 s | 24.9 s | 26.3 s |
| 3 | 26.4 s | 27.8 s | 26.3 s | 27.7 s |

Only program 1 was queued in the longest frame gap on each launch. The first fresh context linked 43 programs by the first FPS report. Its three slowest status checks belonged to programs 40, 42 and 38, each first drawn at 1280 × 720. They took 3.60, 3.50 and 3.40 seconds respectively. The remaining launches measured a maximum individual program-status wait of 17.3 ms and still had a 24.6–26.2 second gap before the first draw. WebGL program identifiers in this probe are local to each launch and cannot establish Bevy pipeline names. The original comparisons reused one Chrome process, so the later fresh contexts may have inherited GPU cache state.

A follow-up pair with a fresh Chrome process reproduced the split. The named WebAssembly download finished within 0.39 seconds on both launches, with the full payload transferred both times. The first draw still took 25.5 and 25.4 seconds. Program 1's shader outputs match wgpu's sRGB presentation shaders and its link check took no measurable time. The first FPS reports arrived at 68.3 and 26.8 seconds, and the camera responses were verified at 72.1 and 28.9 seconds. The repeat launch measured renderer warm-up with the payload fetched again. This run did not establish an HTTP-cache hit.

Prioritize the repeatable pre-draw gap before changing shader variants. Split post-download time into WebAssembly compilation and initialization, grass generation, asset decoding and other startup systems. Measure shader preparation separately on a fresh browser process.

### Sign-in flow timing

The client now has a sign-in and character selection flow. A first WebGL draw or FPS report can belong to the opening screen. The benchmark enters the farm via keyboard, waits for the yard curtain to clear, then verifies camera input. Compare these timings only with builds that use this flow.

| Stage | Fresh launch | Repeat launch |
|---|---:|---:|
| WebAssembly instantiation | 0.41 s | 0.42 s |
| Terrain setup | 1.13 s | 0.85 s |
| Initial grass generation | 14.03 s | 11.36 s |
| Curtain released, since navigation | 83.84 s | 35.72 s |
| Camera response verified, since navigation | 88.30 s | 36.78 s |

These are one instrumented pair on the RTX 3060 Ti at 720p. The fresh run included the daily recap. Grass generation is a substantial measured cost on both launches. The grass sampler now filters each chunk's candidate path segments against its bounds before evaluating individual blades. On the fixed map, a chunk retains a mean of 0.41 of 63 fixed segments, before adding movable-building paths. The regression test matches the full path-wear calculation across 8,100 samples at chunk centers and edges. The benchmark pair includes the optimization. There is no equivalent pre-change run with the new session flow to quantify the wall-clock gain.

### Building moves

Grass rebuilds previously considered all 840 chunks any time a building moved. A rebuild now selects chunks that intersect the old or new footprint, apron or access path, plus chunks affected by changed beds. A representative greenhouse move selects 19 chunks, about 98% fewer candidates. A regression test sampled grass growth and path wear across the full grid and found no sampled changes outside the selected chunks. This measures regeneration scope. The elapsed time of a building move in the browser and the separate terrain rebuild cost still need measurement.

The base terrain now recalculates colors only within the changed access paths. A regression test verified that positions, normals and colors exactly match a full rebuild after the representative greenhouse move. Bare-earth and paving meshes still rebuild, and Bevy can still re-upload the updated base mesh. The browser probe selected the greenhouse, but the attempted placements did not succeed. The timing marks for terrain and grass rebuilds are ready for a successful move.

### Texture submission

On one instrumented RTX 3060 Ti Chrome pair at 720p, the WebGL texture upload calls took 20.5 ms of browser CPU time across 941 calls on the fresh launch and 21.5 ms across 928 calls on the repeat launch. The longest individual calls took 4.2 and 5.1 ms. These timings cover CPU time inside the WebGL calls. They exclude PNG decoding, CPU mipmap generation and asynchronous GPU execution.

The mipmap generator now reserves the texture's final buffer once and writes each level directly into it. An isolated optimized native benchmark on a synthetic 2048 × 2048 RGBA texture measured median generation time of 33.2 ms before and 23.5 ms after, across seven samples per version. Outputs matched byte for byte on square, odd-sized and one-pixel-wide or one-pixel-high inputs. This benchmark measures mipmap generation in isolation.

A named Chrome startup trace on the RTX 3060 Ti attributed 6.9 and 3.0 sampled ms to mipmaps and 13.5 and 12.0 sampled ms to PNG decoding on one fresh/repeat pair. These groups had only two to seven samples each. Their timings are coarse, but the trace gives no reason to prioritize more work here ahead of startup stages measured in seconds. Grass took 8.0 and 6.6 seconds, and camera input was verified at 71.8 and 27.6 seconds after navigation. The profile adds overhead and does not establish an end-to-end improvement.

## First performance milestone

After building the web game, run `python scripts/bench-farm.py` with Python Playwright and Chrome installed. The script runs three samples per camera view in a fresh browser context. Use `--width 1920 --height 1080` for the 1080p run. The samples measure browser animation frame delivery. Use the in-game monitor and a CPU or GPU trace to attribute slow frames.

Build with `pwsh -File scripts/build-web.ps1 -Profile` for Chrome CPU traces with WebAssembly function names. Use the default build for delivery benchmarks.

Run `python scripts/bench-farm.py --startup --headless` for three startup pairs. Each pair uses a new Chrome process followed by a second navigation in the same browser. The JSON lines include WebAssembly transfer and instantiation, the first animation callback after a WebGL draw, the first FPS report, startup marks, a camera-input verification timestamp, program link, status and draw timing, and CPU time spent in WebGL texture upload calls. The probe adds instrumentation overhead. Compare runs using the same build and probe settings.

Add `--cpu-profile` with a named profiling build to sample Chrome stacks during startup. The report groups samples for PNG decoding and mipmaps. Use the sample counts as estimates of time spent on those stacks.

Add `--pipeline-profile` to correlate WebGL program creation with Bevy pipeline batches before the curtain clears and through the first camera response. Find the batch whose start and end timestamps contain a slow program's link timestamp. The WebGL backend does not attach Bevy pipeline labels to individual programs. A batch with multiple new labels gives candidates, and GLSL function names can help distinguish shader families.

### Pipeline attribution

One RTX 3060 Ti Chrome startup pair recorded 46 WebGL programs and nine Bevy pipeline batches through the first camera response on a fresh process. The repeat navigation recorded 45 programs and eight batches. Fresh-launch programs 45 and 30 spent 3.38 s and 3.23 s in WebGL status calls. Both had Bevy PBR shadow-sampling functions in their generated source. Program 45 linked in a batch containing only `pbr_prepass_pipeline` and `pbr_opaque_mesh_pipeline`, and program 30 linked in another batch containing those same pipeline families. The slowest status call on the repeat launch took 7.8 ms. Camera response was confirmed at 65.9 s and 26.5 s respectively.

### Deferred town experiment

An opt-in trial delayed the town scenery spawn until five seconds after the curtain cleared. Each treatment ran once on a fresh Chrome process and once on repeat navigation at 720p.

| Configuration | Launch | Programs by curtain release | Program status calls | Curtain release | Camera response |
|---|---|---:|---:|---:|---:|
| Normal | Fresh | 27 | 18.05 s | 42.57 s | 67.70 s |
| Deferred town | Fresh | 27 | 17.87 s | 51.65 s | 78.01 s |
| Normal | Repeat | 27 | 54 ms | 26.46 s | 28.73 s |
| Deferred town | Repeat | 27 | 59 ms | 30.92 s | 32.92 s |

Deferring the town did not reduce program count or materially reduce the fresh shader waits. Both deferred starts took longer in this small sample, so the experimental switch was removed. The comparison cannot establish the cause of the timing difference. The next variant test should trace shader definitions and vertex layouts within the opaque PBR batches and narrow the experiment to a pipeline variant that the starting view can do without. Check interior, water and night transitions before retaining a change.

1. Repeat the same farm overview and close-view route three times with a development save. Use a foreground browser, record cold startup separately and capture frame-time p50, p95, p99 and the longest stalls. Run the equivalent native release route for comparison.
2. Attribute the busiest frames to Bevy systems, render preparation and GPU passes where timings are available. Rank scene assets by submitted draw count and geometry. Aim for a p95 frame time of 16.67 ms or less at 720p on the comparison PC, then check the existing minimum hardware and 1080p.
3. Fix the largest measured costs one at a time. Start with unnecessary updates, inactive regions and duplicated render work. Measure the same route after each change.
4. If geometry remains expensive, test shared meshes and materials, spatial batching, shadow proxies and projected-size mesh detail. Review the same camera paths at day, dusk and night. Preserve silhouettes, vegetation coverage, character detail and stable shadows.
5. Trace startup stalls separately. Compare asset decoding and upload, procedural mesh generation, mipmap generation and pipeline preparation before changing the loading sequence.

Use these scenarios as the solo baseline for [co-op and shared-world load tests](multiplayer.md).

