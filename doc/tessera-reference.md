# Tessera gameplay reference

The target feel for BevyHorde, taken from the owner's earlier game (`tessera-gameplay-1080p.mp4`, 72 s, kept outside the repo). Frames are in [art-reference/tessera](art-reference/tessera). Numbers marked "about" are read off the footage by eye.

## Mechanics seen

| Time | Mechanic | What makes it work | BevyHorde today |
| --- | --- | --- | --- |
| 0:01–0:07 | Chop and mine | Target gets a white outline; each swing shows damage, chips fly, the tree topples and the rock breaks apart | Clearing and `chop` clip exist; no outline, numbers or topple |
| 0:16–0:22 | House building | Teal ghost just ahead of the farmer; on placing it turns amber and the planks drop in one by one (about half a second) while the next ghost is already usable | Teal ghost and drop-in assembly (`src/farm/assembly.rs`); no floors, walls or roofs |
| 0:20 | Roof | One teal shell previews the whole roof over the walls | None |
| 0:25–0:29 | Fence, lamp, well | Fence runs curve, one section at a time as the farmer walks; lamps light at night | Drag-to-lay straight fence runs, lamps with glow |
| 0:30–0:36 | Interior | Roof and near walls cut away on entering; furniture uses the same ghost | Separate 14 × 10 m room with furniture |
| 0:37 | Farming | Raised beds in rows, crops large enough to read from above (planting itself is not shown) | Full plant, water and harvest loop |
| 0:39–0:47 | Sit, swim, fish | Bench sitting, wading, timing bar | All present |
| 0:48–1:04 | Combat | See below | A sword swing only; no enemies |

## Combat

1. The monster winds up while a pink circle or lane fills on the ground.
2. The hit lands with a short arc trail; the thing hit flashes solid white for a few frames.
3. A ring burst and a damage number mark the contact.
4. The player answers with slashes and homing orbs; a small green ring by the farmer shows the dodge or stamina cooldown.

The fluid look comes from anticipation, a fast strike and a slow recovery in the clips, with flat, hard-edged effect shapes on top.

## Art style

Anime-styled, cel-shaded chibi characters (about three heads tall) in a soft, hand-painted stylized 3D world, seen from a tilted perspective camera.

| Ingredient | In the footage | How to get there here |
| --- | --- | --- |
| Camera | Perspective with a narrow lens, about 45° down | Done: a 28° lens at the same pitch (`src/world.rs`); a steeper pitch is still open |
| Shading | Two or three flat tones, little gloss | Done for painted surfaces (`assets/shaders/grain.wesl`); the farmer is not banded yet |
| Shadows | Tinted blue-violet, never black | Done: stronger violet-blue fill and a softer sun (`src/world/light.rs`) |
| Ground | Dense grass the same green as the soil under it, ragged dirt patches | Tune `src/world/grass.rs` and the ground palette |
| Foliage | Clumps of leaf cards with lit tops | New canopy models from `scripts/model-world.py` and `model-flora.py` |
| Atmosphere | Warm sun haze, floating motes, lantern bloom at night | Bloom and grading exist; add haze and motes |
| Effects | White hit flash, flat telegraphs and trails | New, with combat |

## Swapping the main character

The farmer is one file, `assets/farm/supplier-rig.glb`, loaded by `src/character/animate.rs`. A replacement drops in if it keeps:

- the Mixamo skeleton and bone names;
- the 25 clip names listed in `CLIPS`;
- the `Tool_*`, `Tip_*` and `Slot_*` nodes;
- a `worn` glTF extra on each optional outfit part.

Chibi proportions would also need seat heights, stride speed and tool placement retuned.

## Build order

1. **Build feel (done):** teal ghost and drop-in assembly for decorations, furniture and kits.
2. **Look pass (done):** toon ramp, tinted shadows, perspective camera. Ground, foliage and atmosphere remain.
3. **Building (modular, done):** nothing is ready-made. Floors are painted square by square, walls along their edges, windows and doors set into walls, and a roof pressed onto a floor or dragged over part of it (`src/farm/house.rs`). Each piece has its own material, listed in upgrade order in the `styles!` lists, and the Upgrade tool raises the piece pressed; a right-click takes it down. The roof and near walls cut away inside, and doors swing open as the farmer reaches them. Each piece costs wood, stone or fiber (a roof per square); taking one down or undoing refunds it, and walls keep 0.55 m clear of fixed solids and wide decorations for the eaves. A second storey goes up with the arrow buttons, **+** and **-**, or Page Up and Page Down: floors need a floor below, walls a floor beside them, and stairs (two squares, turned with R) need floors at both ends and an upper floor where they land. Taking a floor down takes what stands on it, and the roof always goes on the top. Planting indoors and a third storey remain (`STOREYS` in `house.rs`).
4. **Gathering feel (done):** white rim, damage numbers, chips, shudder, several swings, topple and rock break (`src/farm/gather.rs`). Fruit trees set out as decorations are not choppable.
5. **Combat:** one monster with one telegraphed attack, then more.
