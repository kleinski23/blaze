# BevyHorde task tracker

Track Orchard Farm optimization and multiplayer work in the [performance and multiplayer tracker](farm-performance-tasks.md).

**Active direction** A legal cannabis cultivation and shop-management simulator with variety rarity, breeding, wholesale orders, store decoration and a coastal storyline. The existing garden, farm stand, shoreline, diving and chicken coop are playable prototypes. New mechanics are planned. Build the interactive foundation in Bevy and replace initial assets with reviewed Tripo models as they become available. [Farming roadmap](farm-roadmap.md)

**Next gameplay milestone** Grow one fictional starter variety, harvest it, stock the player's shop, sell to a customer, and reload the saved result. Measure frame time and asset memory before optimizing. Preserve existing saves while adding the new inventory and shop state.

## Horde client prototype record

**Progress** `████░░░░░░░░░░░░░░░░` **22% (8 of 37 tasks)**  
**Current phase** 1 · Client foundation  
**Last pending task** 1.5 · Add boot, loading, play, and error states

Each numbered checkbox counts equally. Check a task when its deliverable is verified, then recalculate the percentage as completed tasks divided by total tasks and round to the nearest whole percent. Fill one of the 20 bar cells per 5%. This measures checklist completion. Record blockers and evidence in the relevant phase as work proceeds.

Read [project plan](plan.md), [multiplayer design](multiplayer.md), and [VPS runbook](vps.md).

## Phase 0 · Baseline and scope

- [x] **0.1** Create the new project folder and documentation directory.
- [x] **0.2** Document client scope, asset workflow, multiplayer architecture, hosting, and release gates.
- [x] **0.3** Record the current game and prototype revisions or source checksums, supported launch targets, current protocol version, and reference footage. Capture a repeatable frame-time and memory baseline for one map and one crowded encounter.
- [x] **0.4** Record release targets, minimum test hardware, expected launch concurrency, performance budgets, and backup recovery objectives. Preserve browser play as a launch target unless the product decision changes.

See the [baseline record](baseline.md) for source identity and capture evidence and the [release targets](plan.md#release-targets-and-budgets) for test hardware and budgets.

**Exit gate** The comparison scene, devices, and release targets are identifiable and reproducible.

## Phase 1 · Client foundation

- [x] **1.1** Check Rust and Windows build prerequisites with the Bevy quick start. Pick the tested toolchain and Bevy 0.20 patch. Initialize one Cargo package and commit the application lockfile when version control starts.
- [x] **1.2** Launch a window with a camera, lighting, and a visible test scene. Build the same scene for the browser and launch it from HTTP.
- [x] **1.3** Add format, Clippy, tests, native build, and browser build commands. Run them on a clean checkout or clean copy and document prerequisites.
- [x] **1.4** Set world units, axes, camera pitch, input mapping, and map-to-world conversion. Test representative conversions against the current map.
- [ ] **1.5** Set up explicit boot, loading, play, and error states. Verify recovery when an asset is missing.

The [training yard](../README.md) launches on Windows with Bevy 0.20.1 and Rust 1.99.1 MSVC. The WebAssembly release build ran over loopback HTTP in Chrome 158 with WebGL 2 and SwiftShader. Verified keyboard focus, walking, weapon swapping, and resizing at desktop, tablet, and phone viewport sizes. The application lockfile is present for when version control starts.

Formatting, Clippy, the rig test, the Windows build, and the WebAssembly release build passed from a clean source copy with an empty build directory.

The [world-space reference](world-space.md) records the camera and input axes plus conversion evidence from the current Prontera GAT and GLB.

**Exit gate** A second developer can launch the project on Windows and load the same scene in a supported browser.

## Phase 2 · Playable offline slice and art

- [ ] **2.1** Import one existing map fixture through a read-only export. Validate version, asset IDs, coordinates, and bounds.
- [ ] **2.2** Draw terrain, roads, a cottage, and a ramp. Use the same elevation and footprints for walking and world placement.
- [ ] **2.3** Add camera-relative movement, 45-degree camera rotation, targeting, and collision. Test slopes, occlusion, and click alignment.
- [ ] **2.4** Add Acolyte 07 from approved SpriteCast output. Verify eight facings, anchor points, idle, walk, and layering at game scale.
- [ ] **2.5** Add one reviewed Tripo GLB landmark with a separate collider. Verify import scale, pivot, materials, and placement.
- [ ] **2.6** Add a small HUD, one enemy wave, a pickup, and restart. Verify the loop at desktop and browser sizes, then compare performance and content iteration with Phase 0.

**Exit gate** The offline loop is playable and the migration decision is recorded against the baseline.

## Phase 3 · Local multiplayer

- [ ] **3.1** Audit the deployed TypeScript server and protocol schema. Capture sanitized message fixtures and verify native and browser transport plus authentication behavior.
- [ ] **3.2** Implement connection, version handshake, login, character list, create/select, and join against a local test server.
- [ ] **3.3** Apply snapshots and events to the Bevy world. Send sequenced movement and action intents. Add interpolation and test timing under latency.
- [ ] **3.4** Play a full encounter in a party up to the existing supported limit. Verify rewards, inventory, saves, and visibility against the authoritative server.
- [ ] **3.5** Test disconnect, reconnect, expired login, mismatched protocol/content, slow clients, capacity, and isolated test save recovery.

**Exit gate** Two independent clients can join, fight, reconnect, and observe the same saved outcome.

## Phase 4 · VPS staging and operations

- [ ] **4.1** Size a candidate Linux VPS from local measurements. Set up staging DNS, restricted SSH, firewall, service accounts, and an isolated database.
- [ ] **4.2** Build and deploy the TypeScript game service, PostgreSQL, and proxy using the existing deployment conventions. Verify HTTPS/WSS, origins, trusted proxy behavior, and private admin access.
- [ ] **4.3** Run a remote playtest on native and browser clients. Verify network reachability, party join, reconnect, persistence, and service restart.
- [ ] **4.4** Set up encrypted off-host database backups and monitoring. Restore a backup into an isolated database and measure recovery.
- [ ] **4.5** Run a realistic socket load test and soak. Set admission limits from tick, memory, latency, and save measurements.
- [ ] **4.6** Rehearse draining, updating, and rollback. Verify alerts, private operator access, and rollback compatibility with saves.

**Exit gate** Staging survives a restart, a tested rollback, and a backup restore within the agreed budgets.

## Phase 5 · Production parity and content workflow

- [ ] **5.1** Inventory player flows and content from current Horde. Classify each as launch parity, explicitly deferred, or retired by a product decision.
- [ ] **5.2** Port launch-critical combat, classes, items, enemy behavior, progression, HUD, menus, settings, and recovery. Verify each with existing fixtures or end-to-end checks.
- [ ] **5.3** Export and validate launch maps, art, and server/client content versions. Review permissions for every shipped asset.
- [ ] **5.4** Verify offline-world export/import if existing browser saves are supported. Exercise online save compatibility against a staging backup.
- [ ] **5.5** Automate the approved asset export and map validation loop. Add a Cargo workspace only when a second maintained Rust package needs shared tooling or types.
- [ ] **5.6** Verify minimum hardware, supported browsers, resize, input, long sessions, asset failure, and download/update behavior with release builds.

**Exit gate** The release candidate meets the recorded parity and compatibility targets.

## Phase 6 · Launch and expansion

- [ ] **6.1** Publish a closed beta after approval. Track client crashes, input latency, tick health, save issues, and player feedback.
- [ ] **6.2** Fix launch blockers, repeat the capacity and recovery drills, and approve the release checklist and on-call ownership.
- [ ] **6.3** Release native and browser builds with a documented rollback window and matched content/protocol versions.
- [ ] **6.4** Review live load and operating costs. Raise admission caps only after another representative test.
- [ ] **6.5** Evaluate shared social hubs, additional realm workers, and the expansion tooling workspace against measured demand and the game design.

**Exit gate** Live operations and support are documented and exercised. Expansion has measured triggers and a separately scoped backlog.

