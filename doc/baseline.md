# Horde baseline · 2026-12-09

| Build | Source identity | Launch targets |
| --- | --- | --- |
| Horde 0.1.0 | `H:/RO/horde` at `659be38da9157a2070c099a417cfba6144702256` plus local edits. Source fingerprint `b05cbc1bfd365e032f18440f1e9f026e148713573b0e5253099051d4f051a39f`. | Browser (Vite) and Windows desktop (Electron). |
| Horde 3D renderer prototype | `H:/Noob/Noob Workspace/prototypes/ro-engine-test/horde`. `ro-view.js` SHA-256 `3ab0f5a658897767e0ad5204618e919d7b616e9e49ea8dcf11425b3a05cdcf37`. `vite.config.mjs` SHA-256 `4334a2946ec91e3ebd64dcddf27edc783ca9df6777966f45e9486b3e4e987e4b`. | Browser via the `horde-ro` launcher, with a Windows app-window shortcut. |
| HORDE First Release Prototype | `H:/gamedev/HORDE/workspace/godot`, source fingerprint `b0e4cce7c958befa7bf8203884f12abefa24763bf412ca2ed158c8c6448f46d1`. The entry scene is `StonefordGreybox.tscn` (Hearthwall). | Windows Desktop and Linux Server export presets. |
| BevyHorde | Planning documents only. | Windows and browser planned. |

The current Horde source declares WebSocket protocol **1**. The locally modified `src/net/protocol.ts` has SHA-256 `0023bbfeb584fdbbcfa05af820db0f2e31ea3a5002b7b04f53eac4a3f9e31eb8`. [Protocol source](<H:/RO/horde/src/net/protocol.ts>)

Each fingerprint hashes sorted relative paths as UTF-8, each followed by a NUL and the raw SHA-256 of that file. Horde covers the 154 present tracked and nonignored files under `src`, `server`, and `electron`, plus `package.json`, `package-lock.json`, `vite.config.ts`, and `index.html`. Godot covers 843 `.gd`, `.tscn`, `.godot`, `.gdshader`, and `.cfg` files outside dot directories. These scopes identify source and scene content. Art assets and built packages require separate fingerprints for a release comparison.

## Browser capture

The capture uses a fresh Vite production build of the Horde source fingerprint above, served over localhost with the existing `public` directory. Its entry module `assets/index-FVSDqRKO.js` has SHA-256 `f46b87972edccd4ed2fca066148d2c88dd780ad8532a4613375a88559f770b36`.

Run a Vite production build and serve it over loopback. Use foreground Chrome 158.0.8127.108 at 1280 × 720 on Windows with a Ryzen 7 5700X, 32 GiB RAM, and RTX 3060 Ti. Use a fresh browser profile, a new offline world with seed `bevy-baseline`, and the default Swordsman. Keep the default graphics settings and 60 FPS limit. Travel to Prontera and stay still. After six seconds, start the in-game recorder with F8, sample `Runtime.getHeapUsage.usedSize` at 0, 2, 4, and 6 seconds, then press F8 at 8 seconds to download the report. Travel to Wilderness and hold `D` from arrival through the six-second warm-up and eight-second capture. The hero was alive at every sample and at the end of the encounter. Enemy counts come from the final frame. Memory samples represent JavaScript heap used. Recording footage during the run may affect timings.

| Scene | Enemies at end | Frames | Median / p95 / p99 (ms) | Stalls over 50 ms | JS heap samples (MiB) |
| --- | ---: | ---: | --- | ---: | --- |
| [Prontera](baseline/prontera.json) | 0 | 467 | 18.2 / 18.3 / 18.7 | 0 | 64.8, 82.8, 48.0, 39.5 |
| [Wilderness](baseline/wilderness.json) | 35 | 467 | 18.2 / 18.3 / 19.1 | 0 | 54.9, 36.4, 59.1, 49.2 |

[Reference footage of both scenes](baseline/horde-browser.webm)
