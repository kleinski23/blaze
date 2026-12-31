# Blaze Valley native desktop plan

Keep Rust and Bevy. Benchmark the existing Windows executable before porting menus or changing the launcher. Use Bevy UI for native gameplay if the benchmark supports the move. Keep HTML and CSS for the browser game and the desktop workspace.

Vulkan is the main version. The **Blaze Valley** shortcut runs `scripts/start-native.ps1 -Backend vulkan` and **Blaze Valley - DirectX 12** runs it with `-Backend dx12`, both against `target/release/bevy-horde.exe` and the same native farm. **Blaze Valley - Browser** opens the Electron game, which has its own save and HTML HUD. Append `-Dev` to the script command for an isolated test farm.

[The native panel](../src/farm/hud/panel.rs) draws every menu that is a list of pictures or buttons: build (P), decorating (L), arranging, nursery, coop, terrace, boats, kitchen, shop display (B at the shop), the end-of-day choice, and the gear menu with tools, bike, rest and settings. F3 or `--stats` shows the frame rate. Each button sends the command the page sends.

**Town editor** in the build bar opens [the page's editor](town-decorating.md) in a window over the game ([town-window.cjs](../desktop/town-window.cjs), using the workspace's Electron). So does clicking something in the town with the build arrow that cannot be moved in the game itself. Every edit is written to `%LOCALAPPDATA%/BevyHorde/town.json` (`town-dev.json` with `--dev`, or the file named by `ORCHARD_TOWN`). When the window closes, an edited town [starts the game again](../src/farm/town_desk.rs) straight back in the yard. Delete that file to go back to the built-in town. Moving a farm building in build mode does the same without the editor.

The helm, reel gauge, catch card, reef finds and football HUD show on both, from the same state and the same art: `Farm::reel`, `Farm::catch_card`, `Helm::dial` and football's `Board` say what to show, and the page and [sea.rs](../src/farm/hud/sea.rs) or [caption.rs](../src/football/caption.rs) only draw it. Add to those first, so the two cannot drift.

Still browser-only: the character creator's page controls, the solar workshop guide, the settings button on the football card, and the frame around a football replay.

Open the native Field Notes settings with the gear or F10. Use Up and Down to choose a row, Left and Right to adjust it, K for keys and Escape to return. F11 switches between windowed and borderless fullscreen. The window size setting controls the desktop window, not the internal render scale. Full and Low graphics take effect at the next launch. Both backends share `%LOCALAPPDATA%/BevyHorde/settings.json`. A `--dev` run uses `settings-dev.json` instead.

To check menus without touching the mouse, run `bevy-horde.exe --dev --tour=steps.txt`. [The steps](../src/native_tour.rs) press buttons by name and save pictures. Point `LOCALAPPDATA` at an empty folder to keep the dev save out of it.

## 1. Decide whether native is faster

[The desktop launcher](../scripts/start-game.ps1) starts [Electron](../desktop/game.cjs) and loads the web game. Full graphics defaults to WebGL 2. In the farm test at 1536 × 864 on an RTX 3060 Ti, Full ran around 30 FPS and Low reached 75–80 FPS in the wide view. Halving both dimensions on Full barely helped. These were Chrome measurements. Low also changes scene detail and effects, so the results cannot isolate browser overhead. WebGPU stalled at character creation in the Full test.

Start with the native release build from the repository root.

```powershell
$env:ORCHARD_TIME = '3'
$env:WGPU_BACKEND = 'vulkan'
cargo run --locked --release --bin bevy-horde -- --dev --bench
```

Run in a fresh PowerShell session. Repeat with `$env:WGPU_BACKEND = 'dx12'`. Check the adapter and backend in the startup log. The benchmark runs only with both flags, uses the native dev save, advances through startup and exits after sampling both views. Leave the controls alone during the run. For direct executable launches set `$env:BEVY_ASSET_ROOT = $PWD.Path` from the repo root.

The default size is 1920 × 1080. Append `--864p` for 1536 × 864. The benchmark requests uncapped presentation, warms up for 15 seconds in wide view and five in close view, then samples 60 seconds per view. Search the log for `BENCH`. Percentiles use the same nearest-rank convention as [the browser probe](../scripts/bench-farm.py). The mesh and plant counts measure changed transforms at the end of warmup, not draw calls. Use `--gpu-timings` in a separate profiling run for the five slowest instrumented GPU passes where timestamps are supported.

Windows native builds use DXC when available. For distribution place `dxcompiler.dll` beside the executable. Local Cargo builds under `target` can also use Electron’s copy in `desktop/node_modules/electron/dist`. Without DXC the game retains Bevy’s FXC fallback.

Explicit `WGPU_BACKEND=dx12` launches use direct draws with full adapter limits. Automatic backend selection stays unchanged. To compare indirect draws, set `$env:WGPU_SETTINGS_PRIO = 'functionality'` for a separate run. Also set `$env:WGPU_DX12_COMPILER = 'fxc'` to reproduce the original baseline. Use a fresh shell for normal runs.

- [x] Compare DirectX 12 and Vulkan on the RTX 3060 Ti. See [farm timings](farm-performance.md). Bevy fell back to FXC without a local DXC library.
- [ ] Compare against the release web build in Electron and Chrome using `?dev&graphics=full&renderer=webgl2&stats=on`. Use an isolated test launch. Never open the normal player save for benchmarks.
- [ ] Match the farm layout, outfit, population, daylight, weather, camera, physical render size, quality and frame cap. Begin at 1536 × 864, then test 1920 × 1080. Record missing native features, especially the HTML HUD. Compare the scene alone and repeat with equivalent UI before claiming a platform win.
- [ ] After assets and shaders settle, run each route three times for 60 seconds. Measure startup separately. Use the same frame-time calculation on both platforms. Record median, p95 and p99 frame times, 1% low FPS, CPU render preparation, GPU time where available, draws, triangles and peak memory.

| Route | What to exercise |
| --- | --- |
| Farmhouse | Stand still in wide view, then repeat in close view with R |
| Field to town | Walk past beds, grass, trees and ridges, then return |
| Night and rain | Repeat the wide view with lamps, wet ground and reflections |
| Transitions | Enter and exit the farmhouse, open inventory, start fishing and return |

**Decision gate** — Target a 1080p Full p95 frame time of 16.7 ms or less on the reference PC. Treat 90 FPS as a stretch goal. If native still misses 60 FPS, profile the slowest route before committing to a full UI port. If native and web perform similarly, prioritize shared scene fixes. Record the results in [farm performance](farm-performance.md).

## 2. Optimize the measured bottleneck

Follow [P2.1–P2.5](farm-performance-tasks.md#phase-2--steady-state-cpu-and-rendering). Change one thing per comparison and rerun the same route.

| If time goes to | First experiment | Protect |
| --- | --- | --- |
| Render preparation and submission | Rank repeated meshes and materials. Reuse existing [static joining](../src/still.rs) for fixed scenery or instance identical props. | Individual interaction, movement, seasonal visibility and construction |
| Visibility and geometry | Measure visible grass chunks, distant tree detail and offscreen shadow casters. Test distance-based detail on the largest contributors. | Dense grass up close, ridge silhouettes and smooth camera changes |
| GPU passes | Time shadows, ambient occlusion, reflections and motion effects separately. Reduce only the expensive pass. | Night lighting, water, foliage motion and image clarity |
| UI and simulation | Measure idle versus active menus. Update changed values only and stop inactive screens from processing input. | Input responsiveness, pause rules and save timing |

Keep WebGPU diagnosis separate. Capture the first error or stalled startup stage on Full before rerunning the same routes. Preserve WebGL 2 fallback.

## 3. Prove the native HUD with one playable flow

Run `desktop/node_modules/electron/dist/electron.exe design/previews/field-notes/launch.cjs` from the repository root to try the collection. The preview loads the farmer and wardrobe GLBs, renders on appearance changes and uses sample stats and unlocks. Opening the HTML directly uses a cached default portrait. No preview settings are written to farm saves.

Vulkan and DX12 share [the Bevy HUD](../src/farm/hud.rs). Click the portrait to browse frames or press I for the backpack. Use arrows and Enter to select and Escape to return. In the backpack, use [ and ] to change tabs, the wheel or Page Up / Page Down to scroll, and + to add six slots. Extra rows are saved with the farm. The grid starts at 24 and grows to fit existing stacks automatically. Native frames are session-only cosmetics with no reward restrictions yet. The native portrait uses a cached render of the default farmer. Click the minimap or press Tab to toggle the valley map. Click to place or move a waypoint, then click the pin again to clear it. The live markers use the browser map coordinates. The base layer comes from the preview's default town layout and does not reflect moved buildings. Press M at the farm stand or west greenhouse. Press F at the breeding table in the big greenhouse: click seeds, boxes, pots and dishes, or use U, G and 1 to 5, and F to breed. [The table](../src/farm/hud/bench.rs) uses the pictures of the browser version. Select a slot with the mouse or arrow keys. At the greenhouse, the number keys buy seeds immediately. X opens the sale list. Review all pages before confirming the entire sale. Escape goes back. The live wardrobe editor remains in the preview. Append `--hud`, `--bag`, `--map`, `--badges`, `--shop`, `--greenhouse` or `--selling` to `--dev --bench` for benchmarks with UI. The baseline omits the HUD.

Use the Bevy UI support already enabled in [Cargo.toml](../Cargo.toml) and the native nodes, text and buttons in [startup.rs](../src/startup.rs). Reuse the illustrated HUD assets. Check image format support, font metrics and transparent edges before converting any assets. Avoid adding a second browser runtime for the overlay.

**First milestone** — Load the farm, read the clock and wallet, select a tool, open the backpack, equip seeds, close it and plant. This tests both display and interaction before a larger port.

- [ ] Keep farm state and rules in Rust. Feed native buttons and keyboard shortcuts into the same actions used by [the web command handler](../src/farm.rs). Keep DOM parsing on the web side. Adapt one screen at a time.
- [ ] Render the clock, wallet, stamina and tool belt with Bevy UI. Update individual values and selection only when they change. Preserve artwork proportions and tile stretchable textures.
- [ ] Build the backpack as the first menu. Verify keyboard focus, mouse and controller navigation, Escape/back, focus restoration, empty slots and full inventory. A menu click must never till soil or move the farmer.
- [ ] Compare the native and browser flows at 1280 × 720, 1920 × 1080 and ultrawide, including Windows display scaling. Check readability, focus, reduced motion, long labels and 44 px minimum targets. Check browser touch layouts separately.
- [ ] Measure the same scene with the HUD hidden, visible and with the backpack open. Check repeated open/close cycles for duplicate actions, retained entities and frame spikes.

If the first flow passes, port pause/settings and save feedback, then shops, crafting, dialogue, building and character creation. Audit fishing, diving, sailing, football and other mode-specific controls against [main.rs](../src/main.rs) and the browser UI. Keep the HTML workspace and editors independent. Reconsider a shared Bevy HUD for the web only after browser accessibility and touch parity are demonstrated.

## 4. Ship without losing progress

- [ ] Keep native opt-in until the routes, menus and controls pass. Package assets and verify the executable works outside the repository without the local web server.
- [ ] Browser storage and [native save files](../src/farm/save.rs) are separate. Test versioned export/import with disposable dev saves. Validate before writing, back up the destination, require confirmation before replacing an existing farm, and verify reload and rollback. Check outfits, settings and town layouts separately.
- [ ] Run `cargo test --locked`, `cargo clippy --locked --all-targets`, `cargo build --locked` and `pwsh -File scripts/build-web.ps1 -Quick`. Repeat release benchmarks and check both games in person.
- [ ] Switch the desktop launcher only after performance, visual parity and save recovery are verified. Retain the web launch option and document how to switch back. Saves do not automatically sync.
