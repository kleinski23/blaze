# Handover: farmer fixes, Tripo assets, water (2026-12-12)

## Continuation update

- Later Tripo work completed eight textured props, three jar variants, and two zip-lock variants in the same canvas. The three jars were flagged there as missing the intended style. Current displayed balance is 1,445 credits. No further generation was started in this continuation.
- Requested exports of the original yacht and greenhouse without generation. Tripo returned: `Export didn't finish: the export service ran into an error. Please try again later`. The desktop Tripo Inbox has no exports from this batch, so none were integrated.

- Rebuilt the web output; `target/web/assets/farm/supplier-rig.glb` matches the rebuilt source asset. In-game visual verification is still pending.
- Started the eight-prop batch in Tripo Canvas: `https://studio.tripo3d.ai/canvas/projects/01a2699f-06cb-7ae7-ae54-1c69073b92a3`. It was still planning when last checked, with 2,585 credits shown. Review output before integrating models.
- Corrected two reversed `smoothstep` ranges in `assets/shaders/water.wesl` for shallow ripples and shoreline foam. Boat and remaining water work are pending.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` passed.

This folder is not a git repository, so there is no diff to review. Project brief: `doc/task.md`.
Constraints: keep existing saves loading; do not touch the player's browser save at
`http://127.0.0.1:8037/`.

## What the user asked last

1. Fix the pixel tearing on the farmer (outfit, limbs; a kneeling screenshot showed torn cloth).
2. Use the Tripo tab in Orchard Farm Workspace to generate structures, plant varieties,
   cannabis buds and equipment.
3. Fix the boat (or yacht), add wave mechanics, improve the water and shoreline.

1 is done but not checked in the game. 2 and 3 are not started.

## Done: farmer (item 1)

Edited `scripts/rig-player.py`, added `scripts/clean_texture.py`, rebuilt
`assets/farm/supplier-rig.glb`.

- Texture cracks: black UV gutters are filled, island fringes trimmed, Tripo normal maps removed,
  denim hatching smoothed. Triangle reduction was removed (file is about 6.5 MB).
- Parts pulling apart: seam weights are joined; shirt and satchel follow the jacket; forearm and
  hand weights removed from the jacket body.
- Holes Tripo cut in the jacket: covered by a denim lining built into the `JacketLining` node.
- Old hidden socks that stretched through the trouser cuffs are emptied.

Checked in Blender renders of kneel, run, harvest and idle. `cargo test` passes (2 + 32).
**Not** checked in the running game, and the web build is older than this change:

```powershell
powershell -NoProfile -File scripts/build-web.ps1
```

Small flaws still visible up close: faint speckles on the jacket back and dotted marks at the
wrists (painted into Tripo's textures).

## Not started: Tripo assets (item 2)

Nothing was sent and no credits were spent (balance seen: 2,585). The old rig file attached to the
chat box was removed. Keep the agent chat on "Control" mode. Observed cost: concept images free,
H3.0 Standard textured model 25 credits. Shrink exports with `scripts/reduce-tripo.py`.

Prompt I was about to send:

> New batch of 8 game props for Orchard Farm, a cozy stylized low-poly coastal cannabis farm with
> hand-painted warm textures. For each, make one isolated concept image on a plain white background
> (3/4 view, full object, no ground, no people, no text), then one H3.0 model with Standard texture.
> No rigging, retopology, parts or animation. Spend at most 30 credits per model and 240 total.
> 1) small wooden sailing yacht, cream sail, teal hull trim, cabin. 2) glass greenhouse with timber
> frame and potted seedlings. 3) open timber drying shed with hanging cannabis branches. 4) potting
> workbench with tools, pots and soil sacks. 5) open glass curing jar full of dense cannabis buds
> with cork lid. 6) stone water well with wooden roof and bucket. 7) mature purple cannabis plant
> with large frosty colas in a terracotta pot. 8) coastal lighthouse, white stone with teal top.

Bonsai and orchid breeds were discussed earlier but the user said not to model them yet.

## Not started: boat, waves, shoreline (item 3)

- Boat model: `sailboat()` in `scripts/model-farm.py`, exported as `assets/farm/sailboat.glb`,
  spawned at `MOORED` near the end of `src/farm/scenery.rs`.
- Sailing bounds: `BOAT_MIN` / `BOAT_MAX` in `src/farm/fishing.rs`. The diving ladder is attached
  to the boat entity (`dive_scene::ladder_marker`), so re-check it after replacing the model.
- Water mesh, coastline shape and `WATER_LEVEL`: `src/farm/shore.rs`; `coast(z)` defines the edge.
- Water shader: `assets/shaders/water.wesl`.

## Earlier work this session (done)

Grain shader and mipmaps, three-stage crops with several plants per bed, per-bed soil, harvest
effects, detailed trees and farmhouse, yard flora (`scripts/model-flora.py`,
`src/world/flora.rs`), and buyable planter beds (save version 7; versions 5 and 6 still load).
Farm stand, chicken coop, stone wall, stepping stones and boat still have the older plain look.
Nothing in the yard blocks movement.

## Checks

```powershell
cargo fmt
cargo clippy -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
node --test desktop/*.test.cjs
```

Clippy and the desktop tests last passed before the farmer change, which touched no Rust or
desktop code.
