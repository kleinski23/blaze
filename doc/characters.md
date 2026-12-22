# Modular characters: handoff

Branch `claude/modular-characters`. It is based on `claude/strain-registry`, whose commit is not in `main` yet. No pull request is open.

**Goal:** an original farmer and villagers in a soft, Coral Island-like style, easy to redesign, with costumes and items.

## State

- Done: modular models, five villagers in the game, the optional new farmer. 411 tests pass (1 ignored). The wasm target passed `cargo check` after the code was wired in.
- Seen: still renders of the idle pose only ([cast](../design/characters-cast.png), [farmer](../design/characters-farmer.png)). The cast image shows farmer, Marisol, Bram on top and Nia, Theo, Ines below.
- **Not seen:** the running game, any other animation, tools or props in hand.

## Files

| File | Role |
| --- | --- |
| `scripts/model-people.py` | Builds every part in code, skins it, exports both GLBs, renders previews |
| `assets/farm/people/cast.json` | Who wears what, colours, position, facing, lines |
| `assets/farm/people/player.glb` | New farmer: all parts, tools, 25 clips |
| `assets/farm/people/villagers.glb` | All parts, `idle` and `walk` only, no tools |
| `src/character/villagers.rs` | Spawn, dress, tint, idle, turn and speak; asset tests |
| `src/character/animate.rs` | `rig()` picks the farmer model; skips villager rigs |

Small changes: `world.rs` (villagers block walking), `farm/solid.rs` (placement test), `farm/smoke.rs` (breath smoke uses the farmer's head, not a villager's), `farm/reward.rs` (`say`), `main.rs` (systems).

## Run

```bash
cargo test --locked --bins
ORCHARD_FARMER=new cargo run --locked
blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py -- --preview target/people
```

PowerShell: `$env:ORCHARD_FARMER="new"; cargo run --locked`. In the browser add `?farmer=new`. Without the switch the old farmer is used.

`--preview` is optional and renders front, angle and back with Cycles on the CPU. Leave it off to only rebuild the models.

## Rules that keep it working

- **Skeleton:** the script takes bones, clips and tools from `assets/farm/supplier-rig.glb`. Keep the `mixamorig:`, `Tool_` and `Tip_` names. Rerun the script if that file changes.
- **Parts:** a function marked `@part("slot.name")`. The dot matters: `villagers.rs` treats dotted node names as parts.
- **Colours:** material names `skin hair eyes lips blush top trim bottom shoes sole hat band accent`. `lash` follows `hair`.
- **Height tables** (`HEAD`, `TORSO`, `SKIRT`) must run from low to high. A reversed `SKIRT` collapsed the skirts.
- **Coordinates in the script:** Z up, the character faces -Y, left is +X.
- **cast.json** is compiled into the game (`include_str!`). Rebuild after editing. Changes to `player` also need the model script.
- `at` is x, z in game metres. `face` is degrees from south.
- Every character needs shoes, a top, and a bottom unless the top is `top.dress`. Use `hair.cropped` under `hat.cap`.

Parts now: `hair.short cropped swept bob bun curly`, `hat.straw cap beanie`, `face.glasses beard`, `top.tee shirt dress vest coat`, `bottom.trousers shorts skirt`, `shoes.boots sneakers`, `extra.apron scarf satchel`. `body.head` and `body.arms` are always worn.

## To fix

Visible in the renders:

1. Proportions are tall and thin. A bigger head, shorter legs and thicker arms would be closer to the target style. The skeleton sets limb lengths, so changing those affects clips and tool grips.
2. Shoulders and the vest top are angular.
3. Hands are stiff, and there is a small seam at the forearm.
4. Trousers have a ridge at the hips.
5. Shoe soles look like flat plates.
6. The coat tails on Ines read as two flaps.

Check in the game:

7. Clipping in walk, run, sit, crawl, climb and swim, especially skirts, coat, apron and satchel.
8. Tool grips, headphones and smoking props. They were fitted to the old hands and head.
9. Villager spots against buildings and decorations.

## Limits

- Villagers stand in place. `walk` is exported but unused; there are no schedules, quests or trading.
- Speech shows only in the browser, in the bubble over the farmer.
- The workspace's outfit choices do not apply to the new farmer.
- Made with Blender 4.5.18 LTS. Blender 5.x has not been tried with this script. On the Intel Mac used, the Blender window crashes in Metal startup, but headless build and CPU render work.
