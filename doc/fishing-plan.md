# Fishing overhaul plan

Goal: a big open sea you can fish anywhere, a boat that feels like a ship, a rod that bends, and a reason to keep going out.

## What is wrong today

| Problem | Cause in code |
|---|---|
| Sea feels tiny | Boat limits are x 6 to 22, z -28 to 8.4, about 16 × 36 m (`src/farm/fishing.rs:9`). Full sail crosses it in seconds. |
| Fishing points still show | Three named spots remain: flag buoys, map dots, bearings list, "charted" messages, 3 catches per spot per day. |
| Islands crowd the port | The dock is at (5.1, -25). One island is at (16, -21), another at (18, -8) (`src/world/relief.rs:82`). |
| Rocks stop the boat | Four sea stacks are solid (`src/farm/shore.rs:206`, `src/farm/solid.rs:215`). |
| Boat feels like a cart | Speed and turning snap toward a target, no drift, waves are only 5 to 13 cm, camera is locked to the hull. |
| Rod is stiff | The rod is rigid boxes (`scripts/rig-player.py:493`) and the line is one straight bar (`src/farm/effects.rs:318`). |
| Fight is shallow | One button, two meters, every fish behaves the same. |
| No sense of progress | Records are saved but barely shown. No fishing XP, gear or achievements. |

## Phase 1: Open sea

**Remove the points**
- Delete the three spots, their flag buoys, map dots, bearings list, charting and "Fishing spots charted".
- The sailing panel shows only the bearing home to port.
- What bites depends on how far out you are, with no markers:

| Water | Distance from port | Fish |
|---|---|---|
| Shore and dock | on foot | Perch, Tilapia, Catfish, Sardine, Golden koi |
| Coastal | under 25 m | Perch, Mackerel, Sardine |
| Offshore | 25 to 50 m | Mackerel, Snapper, Barracuda, Mahi-mahi |
| Deep | over 50 m | Grouper, Mahi-mahi, Yellowfin tuna, Blue marlin |

- Replace the per-spot daily cap: after 12 catches in a day bites slow down, but never stop.
- Old saves still load. The `charted` field is read and ignored.

**Make room**
- Grow the sailing area to x 6 to 66, z -55 to 45 (about 60 × 100 m, ten times today's).
- Remove all four sea stacks.
- Replace the four islands with three large ones, far out:

| Island | Position | Radius | From port |
|---|---|---|---|
| North-east | (48, -40) | 8 m | 45 m |
| East | (55, 0) | 10 m | 56 m |
| South | (40, 35) | 7 m | 69 m |

- Nothing solid within 30 m of the port except its own jetties and moored boats.
- Islands get a sandy shallow ring, and the hull slides along it instead of stopping dead.

**Also touches:** water mesh edge (`shore.rs`), island foam (`water.wesl`), radar and trail map (`web/index.html`, `scenery.rs`), dive bounds. Check first that land and coast look right north of the port.

## Phase 2: Ship on the sea

**Handling**
- Turning has momentum: the bow keeps swinging after you let go of the helm.
- The hull drifts slightly through turns, then the keel catches.
- Longer glide when you stop. A large sail boat accelerates slowly.
- Headwind slows you but never stops you (oars or minimum way), so you are never stranded.
- **Anchor** on Space when nearly stopped: the boat holds and swings gently while you fish.

**Waves**
- Calm in the harbour, rolling swell offshore (up to about 30 cm), stronger in drizzle.
- Pitch and roll lag the water through a damped spring, so the hull feels heavy.
- Change `WAVES` in `shore.rs` and `water.wesl` together.

**Camera and atmosphere**
- Camera trails the boat softly, looks ahead in the direction of travel and pulls back a little at speed.
- Bow spray, a longer widening wake, sail that fills and flutters.
- Sound that follows speed: water rush, hull creak, wind, gulls near islands.
- Reduced-motion setting damps camera sway and roll.

## Phase 3: Rod, line and cast

- Build the rod in code as six tapered segments on the hand socket, driven by a spring. It whips on the cast, bobs at rest, shakes on a nibble and bends hard under tension, toward the fish.
- Stiffness comes from the equipped rod.
- Line becomes a 16-point rope: sags when slack, tightens and straightens when reeling, trails in the wind.
- Real float shape with a small splash. It dips on nibbles before the true bite.
- Cast animation in three beats: back swing, snap forward, follow through.
- Cast toward where you point, not only where the farmer faces.
- A reel that spins with a click that speeds up.

## Phase 4: The fight

- The fish runs left, right or deep. Lean the rod against it (A/D, or drag on touch) to tire it.
- Each species has a style: sardine flickers, grouper dives, barracuda sprints, mahi-mahi jumps (let go on the jump), marlin does all of it in long rounds.
- The fish is visible: a shadow circling under the float, leaps for big ones.
- Tension reads from the rod bend and line first, meter second.
- Losing a fish says why and what to do next.

## Phase 5: Progression and the Fishing panel

One **Fishing** panel, opened from the HUD and a free key. Header: fishing level and XP bar. Gear and species show as picture slots in the approved HUD style.

| Tab | Shows |
|---|---|
| Records | Every species (silhouette until caught), count, heaviest and the day it was caught, total caught, total coins earned |
| Achievements | Unlocked and next up, with progress such as 7/25 |
| Gear | Rod, reel, line, bait: owned, equipped, locked by level |

**XP**: separate from farm XP, so farm unlocks do not change. XP comes from rarity and weight, with a bonus for a first catch or a new record. Levels 1 to 20.

**Gear** (bought with coins at the harbour fish market):

| Slot | Changes | Examples |
|---|---|---|
| Rod | cast distance, stiffness | Bamboo, Fibreglass, Carbon, Deep-sea |
| Reel | reel speed | Hand, Spinning, Trolling |
| Line | how much tension before it snaps | Cotton, Braided, Steel leader |
| Bait | bite wait, which fish come | Worm, Shrimp, Squid, Lure |

The free starter set behaves like today's rod. Marlin and tuna need Carbon or better to be landable comfortably.

**Achievements** (first set): First catch. 10, 100, 500 fish. Every common. Every species. A fish over 50 kg. Marlin landed. Golden koi landed. Catch in drizzle. Reach each island. Ten landed in a row without losing one.

Records and count-based achievements are worked out from the existing save, so past catches count.

## Order and checks

| Phase | Done when |
|---|---|
| 1 | Sail from port to all three islands with nothing blocking the way, cast anywhere, old save loads |
| 2 | Turning, stopping and waves feel weighty, and you can still moor without fighting the boat |
| 3 | Rod and line move in cast, wait, fight and walk-off |
| 4 | A marlin and a sardine play differently, with keyboard and touch |
| 5 | Panel works on phone, tablet and desktop, empty and full |

Each phase ships on its own and updates tests (`fishing.rs`, `species.rs`, `solid.rs`, `shore.rs`, `save.rs`) and the README. New saved fields default to zero.

Later, only if wanted: new deep-sea species (each needs a model and card art), weekly derby, trophy wall at home.

## Not checked yet

The game was not run for this plan. Multiplayer sync of boat position, dive seabed coverage and land north of the port still need a look before Phase 1.
