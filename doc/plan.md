# BevyHorde project plan

The active project is now the [3D farming simulator](farm-roadmap.md). The plan below records the Horde client prototype and its release assumptions.

BevyHorde is a fresh Rust client for Horde. The first milestone is one recognizable, playable encounter. Build Windows and browser targets early because Horde currently supports browser-first play and an Electron desktop launcher. Keep the current authoritative TypeScript server as the online foundation. Porting it to Rust is a separate decision driven by profiling and maintenance needs.

## Project boundaries

| Area | Initial approach |
| --- | --- |
| Client | One Cargo package using a tested Bevy 0.20 patch and locked dependencies. Organize modules around world, presentation, session, and network responsibilities as they emerge. |
| World | Import one bounded fixture from the existing authoring workflow. Version the export. Record units, origin, axis conversions, stable IDs, heights, footprints, and spawn points. |
| Simulation | Let offline play own a local state and online play consume server state through the same presentation systems. Keep prediction limited to behavior the server can reconcile. |
| Content | Keep Module Lab and SpriteCast as authoring tools. The game consumes approved exports and metadata through stable asset IDs. |
| Expansion | Add a Cargo workspace once a second Rust tool or package exists. Keep a separate authoring workspace if it improves the content team's edit and preview loop. |

See [world coordinates](world-space.md) for the camera, input, and native-map conversion rules.

## Art production

Use the [art style guide](art-style.md) for environment shapes, class silhouettes, and equipment origins.

Generate terrain, roads, ramps, repeating buildings, and fences from data. Share heights and footprints between placement, collision, and presentation. Store the seed and generator version for reproducibility. Precompute or cache expensive assets if a profile shows a loading bottleneck.

Keep Tripo → Blender → SpriteCast for player art. Use Acolyte 07 to verify facing, frame anchors, equipment layers, foot contact, and animation pacing. Import selected GLBs for unique landmarks or creatures. Check scene, scale, pivot, materials, LOD needs, and texture cost at target zoom. Keep source rigs and tools outside runtime bundles and track redistribution rights with approved exports.

## Prototype decision

Use the same map fixture, comparable game load, machine, resolution, and graphics settings for the current client and Bevy. Record startup, memory, frame-time percentiles, hitching, and crowd size. Try the same cottage edit and character art replacement in both workflows. Run native and browser release builds and include the real browser download in the startup measurement. Decide whether to proceed before porting the full UI and content.

## Release targets and budgets

These are planning targets for the first public realm. Record measured results in staging before setting the admission cap or approving release.

- **Release targets.** Ship a Windows 11 x64 desktop build and an HTTPS browser build for desktop Chrome, Edge, and Firefox. Test the stable browser versions available at release and record their exact versions and graphics backend.
- **Minimum test hardware.** Use a Windows 11 PC with a Ryzen 5 5600G, integrated Radeon graphics, 16 GiB dual-channel RAM, and an SSD at 1280 × 720 on Low. Run the native and browser builds on the same machine. Retain the Ryzen 7 5700X and RTX 3060 Ti from the [Horde baseline](baseline.md) as the comparison machine.
- **Launch concurrency.** Plan for 32 simultaneous players on one realm. Test 32 solo rooms and eight four-player rooms as separate workloads so that room overhead and party combat are both covered. Run a 30-minute peak and a 24-hour soak at the planned load. Exercise login and reconnect at twice the observed peak arrival rate. Set the admission cap from measured capacity with 30% CPU, memory, and network headroom.

| Budget | Release gate |
| --- | --- |
| Client frame time | At 720p Low on the minimum test PC, target p95 ≤ 33.3 ms on native and browser. On the comparison PC at 720p, target p95 ≤ 20 ms. Measure both a normal map and an active encounter with four players and 200 enemies. |
| Client memory and startup | Use at most 1 GiB of private working set for the native process or the total above an idle browser profile in an isolated browser session. Measure after warm-up and during a 30-minute combat and travel loop. Reach the playable scene within 30 seconds from a cold browser cache at 25 Mbps download and 60 ms RTT. |
| Server simulation and latency | At 60 Hz, aggregate tick work p99 ≤ 12 ms, scheduled tick lateness p99 < 5 ms, and fewer than 0.1% of ticks over 16.67 ms. Input to authoritative snapshot p95 < 150 ms at RTT ≤ 60 ms. |
| Backup and recovery | Progression RPO ≤ 15 seconds after worker loss. PostgreSQL point-in-time recovery RPO ≤ 5 minutes after database loss. Realm RTO ≤ 30 minutes from incident declaration until verified play can resume. |

Verify recovery by restoring an encrypted off-host backup and archived WAL into an isolated database. Check character progression and inventory, then measure the actual data-loss window and elapsed recovery time. Daily backups provide a starting point for staging. The launch RPO also requires continuous WAL archiving. [VPS runbook](vps.md) · [Horde scaling budgets](<H:/RO/horde/docs/server-scaling.md>)

## Build and handoff

Use `cargo run` for the first local client. Verify changes with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release`. Phase 1 records the selected browser build command and tool versions after a successful smoke test. The first commit is a separate version control action.

See the [tracker](task.md), [multiplayer design](multiplayer.md), and [VPS runbook](vps.md).

[Bevy quick start](https://bevy.org/learn/quick-start/getting-started/setup/) · [Bevy 0.20](https://bevy.org/news/bevy-0-20/) · [Cargo workspaces](https://doc.rust-lang.org/stable/cargo/reference/workspaces.html)
