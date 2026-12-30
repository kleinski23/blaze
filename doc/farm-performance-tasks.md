# Orchard Farm performance and multiplayer tracker

Performance is the current development priority. The first target is a p95 frame time of 16.67 ms or less at 720p on the comparison PC while preserving the current art. Keep the existing [minimum hardware, memory and startup budgets](plan.md#release-targets-and-budgets).

## Progress

| Phase | Completed | Status |
|---|---:|---|
| 0. Baseline and tooling | 4 / 6 | In progress |
| 1. Startup and rebuilds | 3 / 5 | Active |
| 2. Steady-state CPU and rendering | 0 / 6 | Planned |
| 3. Visual optimization and release checks | 0 / 6 | Planned |
| 4. Co-op and shared-world scaling | 0 / 4 | Future |
| **Total** | **7 / 27** | **26% of listed tasks** |

The percentage counts checklist items. Frame-time and startup results are tracked separately in the [benchmark baseline](farm-performance.md#baseline).

## Phase 0 · Baseline and tooling

- [x] **P0.1** Profile the release web farm in overview and close view. Record frame times, draws and triangles, including the shadow pass. See the [baseline](farm-performance.md#baseline).
- [x] **P0.2** Correct the F3 monitor to include foreground stalls and reset after visibility changes. The Rust regression test passed. Chrome confirmed live readings and F3 toggling. The injected-stall browser check was inconclusive. See [perf.rs](../src/perf.rs) and [index.html](../web/index.html).
- [x] **P0.3** Add and run the Chrome benchmark for three samples per camera view. Record p50, p95, p99 and longest frames. See [bench-farm.py](../scripts/bench-farm.py).
- [x] **P0.4** Add a profiling web build that retains WebAssembly function names. Verify the build and collect a named Chrome CPU trace. See [build-web.ps1](../scripts/build-web.ps1).
- [ ] **P0.5** Stabilize the release benchmark by fixing the development save, camera route and warm-up conditions. Measure browser and native at 720p and 1080p and record run-to-run variance.
- [ ] **P0.6** Add representative developed-farm, town, sailing, diving, night and rain scenarios. Measure client memory over a 30-minute traversal.

## Phase 1 · Startup and rebuilds

- [x] **P1.1** Collect a named startup trace. WebGL program-status checks dominated the sample. Grass generation and PNG decoding also appeared. See the [baseline](farm-performance.md#baseline).
- [x] **P1.2** Reuse path wear per blade and scan grass chunk entities once per rebuild. Five grass tests and native and web builds passed. Timing gains remain unmeasured. See [grass.rs](../src/world/grass.rs).
- [x] **P1.3** Add a startup probe and compare three fresh contexts and three repeat launches. Record the first draw, first FPS report, longest stall, program IDs and camera response. The [startup comparison](farm-performance.md#startup-comparison) records the GPU cache and pipeline naming limits.
- [ ] **P1.4** Map slow WebGL programs to Bevy pipeline labels in fresh Chrome processes and test a smaller initial set of variants or staged preparation. Verify that first use of an interior, water or night lighting stays smooth and uses the intended materials.
- [ ] **P1.5 · Next** Attribute the repeatable 25-second pre-draw gap. Time WebAssembly transfer and initialization, first grass generation, building-move rebuilds, PNG decoding, mipmaps and uploads. Optimize the largest measured contributor and remeasure against the project startup and memory budgets.

## Phase 2 · Steady-state CPU and rendering

- [ ] **P2.1** Attribute the warm overview cost to Bevy gameplay systems, visibility, render preparation and GPU passes. Rank assets by draw count and submitted triangles.
- [ ] **P2.2** Remove the highest measured redundant updates. Check inactive gameplay modes, broad farm change detection, HUD writes and ECS ordering. Verify input, farming and save timing.
- [ ] **P2.3** Verify frustum and region culling for main and shadow views. Test transitions between outdoor, indoor and underwater scenes.
- [ ] **P2.4** Audit mesh and material sharing. Batch or instance the highest-cost compatible repeated assets and check that interactive objects can still move and update independently.
- [ ] **P2.5** Rebenchmark the same native and browser routes. Compare p95 and p99, CPU and GPU timings where available, draw counts, triangles and memory.
- [ ] **P2.6** Light map: draw the lamps into one top-down texture that the ground and props sample, keeping real lights for the campfire and the lamps nearest the farmer. First record lamps-on against lamps-off frame times, then prototype on the ground only. Follow the [lighting rules](lighting.md).

## Phase 3 · Visual optimization and release checks

- [ ] **P3.1** If shadow cost remains high, test proxy meshes for the largest casters. Compare shadow edges and stability across the camera route at day, dusk and night.
- [ ] **P3.2** If geometry cost remains high, test projected-size levels of detail on the largest asset families. Check silhouettes, vegetation coverage, texture clarity, character detail and transitions. Retain original assets.
- [ ] **P3.3** Profile foliage, water, particles, lighting and post-processing individually. Keep any change only after a repeatable improvement and a visual comparison.
- [ ] **P3.4** Verify performance and visuals on the comparison and minimum-spec PCs. Repeat startup, long traversal and save tests, then establish a repeatable regression check.
- [ ] **P3.5** Shrink the download: run `wasm-opt` on the 59 MB WebAssembly file and measure size and startup before and after. It is now sent gzipped (13 MB); `wasm-opt` is not tried yet.
- [ ] **P3.6** Shrink textures and assets (484 MB in `assets/`, no KTX2 files). Find what the game never loads, keep it out of the web build, and test GPU-compressed textures on the largest sets. The web build also keeps files that were since removed from `assets/`. Models are sent gzipped and 144 unused pictures stay out; GPU-compressed textures are not tried yet.

## Phase 4 · Co-op and shared-world scaling

Follow the [multiplayer design](multiplayer.md#roadmap-from-co-op-to-a-shared-world) and reuse the solo benchmark for comparisons.

- [ ] **P4.1** Verify authoritative two-player farm co-op. Test simultaneous harvest, retries, join and reconnect, shared inventory, and isolated local saves.
- [ ] **P4.2** Verify four-player sessions under latency and packet loss. Capture client frame times, server tick times, bandwidth per client and reconnect behavior.
- [ ] **P4.3** Pilot a shared town with spatial interest management. Load test increasing and clustered populations, then set a cap from measured client and server budgets.
- [ ] **P4.4** Validate connected regions with server-owned handoffs and persistent characters. Test reconnects during transfer, ownership conflicts and failure recovery before increasing realm capacity.

## Update after each task

1. Record the task ID, changed files, checks run, observed results and any unresolved limitation in the history below. Keep full benchmark results in the [performance plan](farm-performance.md).
2. Check off the task when its stated result is verified. Keep partly verified work open and write what evidence is missing.
3. Update the phase and total counts, then move the **Next** marker to the first remaining priority.

## History

| Tasks | Change and evidence |
|---|---|
| P2.1–P2.3, P2.5 in progress | Added a dev-only native benchmark in `src/main.rs` and `src/native_bench.rs`. `src/world/life.rs` skips distant wind animation and unchanged canopy tips. At warmup, 1,104 of 2,883 plant roots changed in wide view and 591 in close view. Camera-turn and fruit-reaction tests passed. The full suite passed 608 tests with one ignored. Native and quick web builds and Clippy passed with warnings. See [desktop measurements](farm-performance.md#native-desktop-2026-12-28). Moving routes and night lighting still need matched samples. |
| P3.5, P3.6, in progress | A build without `-Quick` runs `scripts/pack-web.mjs`: it puts a gzipped copy beside every model and the game, which `assets/farm/ui/retry.js` unpacks in the browser, or takes the original where it cannot. Vertex numbers in the copies are rounded to what can be seen. Ten interface pictures went from PNG to WebP (21 MB to 3). The townsfolk's and the farmer's files are no longer downloaded two to four times. From the title to the farm in WebGL 2, on the `-Quick` game: 180 MB (repeats not counted) before, 49 MB after, with each model fetched once. The release game is 59 MB, 13 MB gzipped, so about 47 MB in all. Start time on a real connection is not measured: the test browser drew only 2 to 3 frames a second. |
| P3.1, P3.2, P2.1, in progress | Far grass is one triangle a blade in 16-byte vertices, level ground and the daytime campfire skip the shadow maps, and automatic resolution now works below 10 frames a second. On integrated AMD graphics at 720p the overview fell from about 400 to 247 ms and the close view from about 200 to 139 ms, with day, sunset and night pictures unchanged to the eye. All 436 tests passed. Not measured on a faster PC. See [integrated graphics](farm-performance.md#integrated-graphics-2026-12-23). |
| P0.5, in progress | The page now reports its selected renderer package, and the benchmark rejects fallback, unavailable graphics and unidentified older pages before sampling. Steady-state results include `build_renderer`. Seven Chrome integration tests passed, covering the real page loader with stub renderer modules and adapters. Chrome on the current Intel Mac reports no WebGPU adapter in either headless or visible mode; no WebGPU frame-time claim is made. Native/1080p measurements and tail variance remain open. |
| P0.5, in progress | The benchmark now holds the hour, uncaps frames, uses a fresh browser per pass, reports median and spread and ranks meshes by triangles. Three 720p headless passes gave stable medians and unstable p95 and p99. Native, 1080p and the tail variance remain open. See [held-scene baseline](farm-performance.md#held-scene-baseline-2026-12-17). |
| P2.4, in progress | String lights now keep their three fixed meshes (bulbs, sockets, wires) and two fixture materials across layout rebuilds. The combined halo mesh still follows the pole positions. A headless ECS regression forces rebuilding, checks old-entity removal and verifies identical fixture handles and transforms with no extra fixture assets. Native `cargo check --locked`, 393 passing tests (one existing ignored), changed-file formatting and `cargo clippy --locked --all-targets` passed; Clippy retains existing warnings. Rendered appearance, draw counts and frame-time gains remain unmeasured. |
| P2.4, in progress | Street lamps now retain shared post meshes/materials, glazing and halo meshes across placement batches; fire pits retain one flame mesh. The caches are local to these prop systems, so caller-owned character materials remain independent. Headless regression tests check stable asset counts and handles across placements, independent lamp transforms/lights, and lamp removal/replacement. Native `cargo check --locked`, 392 passing tests (one existing ignored), changed-file formatting and `cargo clippy --locked --all-targets` passed; Clippy retains existing warnings. Rendered appearance, draw counts and frame-time gains remain unmeasured. Grass batching and highest-cost asset ranking remain open. |
| P2.4, in progress | Paving no longer casts shadows: about 2.0 million fewer triangles a frame, with no visible difference at dusk. Daytime shadows were not compared. |
| P3.1, in progress | Trees cast from coarser stand-ins only the lights see ([shade.rs](../src/shade.rs)). Triangles a frame fell from 7.1 to 6.5 million in overview and 2.8 to 2.5 million close up, draws rose by about 2%, and noon and late-afternoon shadows looked unchanged. All 326 tests passed. Four alternating pairs with and without the stand-ins showed no frame-time change beyond noise: median p50 20.1 against 21.0 ms in overview and 14.9 against 15.5 ms close up, with single passes spread from 20 to 27 ms. Other GPU load and a compile overlapped some passes. Buildings are unchanged. |
| P2.1, parked | Performance work paused at the owner's request. Next experiment: 6 m grass patches (`CHUNK` 6.0, `ROWS` 60 in `grass.rs`); built but not measured, then reverted. It needs 32-bit indices, so `a_chunk_is_packed_small` fails as written. |
| P2.1, in progress | CPU sets the close view's pace; `prepare_mesh_bind_groups` takes about 4 ms a frame and scales with the number of mesh assets. Lamp lighting costs nothing measurable at noon. See [where the frame goes](farm-performance.md#where-the-frame-goes-2026-12-17). |
| P0.1 | Initial 720p browser profiling established about 19.4 ms in overview and 14.9 ms in close view, with roughly 14 million submitted triangles in overview. |
| P0.2 | F3 stall handling landed with a regression test. The in-browser synthetic stall result remains inconclusive. |
| P0.3–P0.4, P1.1 | Three samples per view were recorded. The wide range calls for a more controlled baseline. A named startup trace surfaced WebGL program checks. |
| P1.2 | Grass rebuild changes passed all five grass tests. Formatting, native and web builds and the full 268-test suite passed. Strict Clippy reported issues outside these changes. |
| P1.3 | The browser probe verified camera input after startup on all six launches. Program checks added several multi-second waits on the first fresh launch. The repeatable pre-draw gap also occurred when status checks returned in milliseconds, so P1.5 moves ahead of P1.4. |
| P1.5, in progress | Measured 11.36–14.03 s of initial grass generation in the new sign-in flow. Restricted grass path sampling to nearby segments and verified equivalence across 8,100 samples. The path and opening-flow tests passed, the profiling build passed and Chrome verified opening and camera input in both launches. Timing changed with the new session flow, so the before/after wall-clock gain remains unmeasured. Building-move rebuilds and asset decode, mipmap and upload costs remain open. See [sign-in flow timing](farm-performance.md#sign-in-flow-timing). |
| P1.5, in progress | Limited building-move grass rebuilds to affected chunks. The representative greenhouse move selects 19 of 840 chunks. The regression test and WebAssembly release check passed. Browser move latency, terrain rebuilds and asset preparation timings remain open. See [building moves](farm-performance.md#building-moves). |
| P1.5, in progress | Base terrain updates colors near changed paths without regenerating geometry. The full rebuild comparison passed, as did the profiling web build. Added bounded terrain and grass timing marks. The browser selected the greenhouse but found no valid placement in the sampled points, so no move latency is recorded. |
| P1.5, in progress | Startup texture upload calls took 20.5–21.5 ms of CPU time across a fresh/repeat pair. PNG decoding, mipmaps and asynchronous GPU execution remain unmeasured. See [texture submission](farm-performance.md#texture-submission). |
| P1.5, in progress | Mipmaps now write directly into one reserved buffer. The isolated 2048 × 2048 RGBA benchmark improved from 33.2 ms to 23.5 ms median and verified byte-identical output. Three mipmap tests, the native build and profiling web build passed. A startup CPU profile sampled mipmaps and PNG decoding in milliseconds, while grass generation still took 6.6–8.0 seconds. Browser building-move latency, GPU execution and startup and memory budget checks remain open. |
| P1.4, in progress | Added opt-in pipeline batch and GLSL symbol profiling. The fresh Chrome launch associated multi-second WebGL status calls with PBR opaque and prepass batches containing shadow-sampling programs. The repeat launch's slowest status call was 7.8 ms. Native build, opening-flow test and profiling web build passed, and both browser launches verified camera input. Variant staging and transition checks remain open. See [pipeline attribution](farm-performance.md#pipeline-attribution). |
| P1.4, in progress | Tested deferring town scenery after the curtain cleared. Both variants linked 27 programs before release and spent about 18 s in fresh WebGL program status calls. Deferred runs responded to input later, so the switch was removed. See [deferred town experiment](farm-performance.md#deferred-town-experiment). |
| Characters | Joined each person's pieces into one mesh for each finish: 2,918 to 1,646 draws in the overview, 1,220 to 798 close up. The full test suite passed and pictures matched. Frame time did not measurably change on integrated graphics. |
| Tracking | Moved prior changes and pending work into this checklist. The multiplayer roadmap is documented and its implementation tasks are open. |
