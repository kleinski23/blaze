# Hex direction

Plan to move Orchard Farm from a square grid and box buildings to a hex world, with a new HUD, new tool-driven play, detailed buildings and decoratable interiors. Status: **phases 1 (hex grid), 2 (HUD), 3 (held items, moisture, irrigator), 4 (hex paths and yards), 5 (hex farmhouse) and 6 (farmhouse interior: 20 pieces, 2 floors, 2 wall finishes and the 50 shop decorations) and 7 (wildflowers, hedges, neighbour bonuses, wildlife and the Hedgerow Meadow) built. Phase 8 (rebuilding the buildings in hex) is dropped: the buildings stay gabled, including the farmhouse**.

Regreening is the reference for feel only: hex ground, soft painted terrain, layered buildings, a quiet HUD. Every name, model, icon, pattern and layout we ship is our own. Orchard Farm keeps its coast, its strains, its shop and its boats.

## 1. Where we are

| Area | Today | Source |
| --- | --- | --- |
| Beds | Square grid, 0.92 spacing, 9 garden + 3 planters + 140 field plots | `src/farm.rs` (`plot_cell`, `plot_center`, `plot_at`) |
| Soil | Generated rounded-square mound per bed | `src/farm/soil.rs` |
| Hover and goal | Four bars in a square | `src/farm/pointer.rs` |
| Walking | Free movement, routed on a fine 0.2 grid around circles and thicket squares | `src/farm/route.rs` |
| HUD | HTML over the canvas, browser only. The desktop build puts status in the window title | `web/index.html`, `assets/farm/hud.css` |
| Buildings | One GLB each, from Blender scripts | `scripts/model-buildings.py` and others |
| Interiors | None | |
| Decorating | Shop front only, five fixed slots, 19 storefronts, 50 pieces | `src/farm/shop.rs` |
| Save | Version 14, beds stored by index | `src/farm/save.rs` |

## 2. The hex grid

One new module, `src/farm/hex.rs`, owns all grid math. Nothing else does its own.

- **Orientation:** pointy-top. Rows stay horizontal, so today's rows and columns map straight across.
- **Size:** 0.92 across the flats (today's bed spacing). Row step is 0.92 × √3/2 ≈ 0.797. Odd rows shift by 0.46.
- **Coordinates:** axial `(q, r)` for neighbours, distance, rings and rotation. Beds keep their offset `(column, row)` from `plot_cell`, converted at the edge.
- **API:** `center`, `cell_at(point)`, `neighbors`, `ring(radius)`, `distance`, `rotate(steps)`.
- **Tests:** `cell_at(center(c)) == c` for every bed, six neighbours at equal distance, six rotations return to start, no two beds share a cell.

**Save compatibility:** bed index N stays bed index N; only its position changes. Old saves load unchanged.

**Knock-on changes**

- The field gets about 13% shallower. Recheck `in_field`, flora placement, paths and fences.
- Arrow keys: left and right move along a row; up and down alternate the half-step so repeated presses go straight.
- Thickets collide as hexes (half width 0.47). Neighbours still overlap, so a patch stays a wall, and the farmer slides along slanted faces.
- Walking stays free. Only placement, farming and clicking snap to hexes.

## 3. The world

- **Ground:** each hex has a ground state (dry sand, stony, prepared, damp, living, path, plank). Edges between states are ragged and blended, so you read the hex when working and see a landscape otherwise.
- **Shapes:** yards, patios, paths, ponds and building footprints are unions of hexes. No rectangles.
- **Height:** cliffs, terraces and steps are stacked hex columns with painted rock faces. Visual only at first; walkable heights come later (needs routing changes).
- **Light:** keep the current camera angle, day cycle and weather.

## 4. Gameplay

### The held item decides the action

Today E or a click does "the next step" for you. New: pick an item on the bar, then use it on a hex.

| Slot | Item | Use | Shown on the slot |
| --- | --- | --- | --- |
| 1 | Hoe | Clear weeds, rocks, logs, stumps; till | |
| 2 | Watering can | Water a hex; refill at the water tower | Fill % |
| 3 | Basket | Harvest, pick fruit, collect finds | |
| 4–0 | Seed pouches | Plant | Count |

As built: every strain keeps its own slot (keys 4–0 and -), so keys never move. An owned irrigator adds a slot (=).

- Click or tap a hex: walk there and use the held item.
- E: use it on the hex you face.
- Hover outline is green when the item works there, red when it does not.
- F stays for fishing and interacting. B, V and boat controls stay.

### Moisture and regreening

The new loop, layered on top of growing and selling:

1. **Prepare** a dry hex.
2. **Water** it. Moisture is 0–100% per hex and drops each night.
3. **Plant.** Crops need moisture above a threshold to advance.
4. **Spread.** Living hexes slow drying on their six neighbours.
5. **Automate.** Place an irrigator; it waters its ring (radius 1, later 2). Reuses the irrigation models (`upgrades/water-1` to `water-3`).
6. **Restore.** Turn enough connected hexes green and wildlife returns (butterflies, then a named habitat goal).

### Neighbour bonuses

Six neighbours make layout a decision:

- A flower hex next to a crop adds 1 to that crop's harvest (does not stack).
- Three of the same strain in a triangle: one extra watered night is forgiven.
- A windbreak (shrub or hedge hex) keeps moisture on breezy days.

Numbers are starting points; tune after a playtest.

### Kept as is

Shop, packing, drying shed, coop, fishing, diving, sailing, boat decoration, daily customer, weather.

## 5. UI redesign

**Highlight of this change.** Permanent HUD is exactly two things: the item bar and the radar.

```
┌──────────────────────────────────────────────────────┐
│                                              ╭─────╮ │
│                                              │radar│ │
│                                              ╰─────╯ │
│                                               Day 12 │
│                                                      │
│                     (the world)                      │
│                                                      │
│      ┌──┬──┬──┬──┬──┬──┬──┬──┬──┬──┐  ┌───┐          │
│      │1 │2 │3 │4 │5 │6 │7 │8 │9 │0 │  │bag│          │
│      └──┴──┴──┴──┴──┴──┴──┴──┴──┴──┘  └───┘          │
└──────────────────────────────────────────────────────┘
```

As built: the bar holds the three tools (keys 1–3), the eight seeds (4–0 and -), an irrigator when you own one (=) and the bag. Prompts sit just above the bar rather than over the object, so they never move under a finger.

### Radar

- Round compass dial: farmer in the centre, buildings, boat, fishing spots, north mark.
- Rim shows time of day; wind arrow appears while sailing.
- Click or tap for the full trail map. Day number sits under it.

### Item bar

- Ten slots and the bag. Selected slot lifts and changes fill, so it reads without colour.
- Counts and water % in the slot corner, tabular numbers.

### Where everything else goes

| Today | New home |
| --- | --- |
| Coins | Shop panel and bag |
| Backpack, Farmer profile | Bag (I) |
| Chat | Enter key; a tab in the bag on touch |
| Close / wide view | R; a toggle in the bag |
| Trail map button | The radar |
| Work, Pick, End day, Farm stand, coop buttons | One prompt over the object you are next to |
| Sit, Crawl, Climb | T, Z, X; prompt at the ladder |
| Messages | Short line above the farmer, then gone |
| Save problem | Stays on screen until fixed |
| Sailing helm | Keys; small helm on touch screens while sailing only |

### Style

- Flat cream paper, one thin ink edge, one corner radius. No glow, gradients or ornament.
- Neutrals: cream and ink. Accent: deep sea teal. Green and red only mean can and cannot.
- One rounded humanist typeface, self-hosted.
- Icons: one set, hand-painted items on plain slots.
- Motion 150–200 ms, off under reduced motion.
- Phone: bar scrolls sideways with 44 px slots, radar shrinks to 96 px. Keyboard focus visible everywhere. Text contrast AA in both day and dusk.

### UI art from Tripo (later)

Made in the Orchard workspace Tripo as 2D images: radar face and rim, slot normal and selected, bag, 3 tool icons, 8 seed pouches, panel paper. Brief: *flat hand-painted, cream paper, thin dark ink line, muted coastal colours, no bevel, no glow, plain background.* Layout, text and numbers stay HTML so they stay sharp and accessible.

## 6. Buildings

Buildings stop being single boxes. Each is assembled from hex modules.

**Kit**

| Group | Pieces |
| --- | --- |
| Base | Stone footing edge, deck, steps |
| Walls | Plaster, timber, glazed; plain, window, door, arch |
| Roofs | Hex cone, ridge, half barrel, flat deck with rail, canvas patch |
| Extras | Ribs, awnings, solar panel, water tank, pipes, chimney, vents, painted house number, planters |

**Rules**

- Footprint 3–12 hexes, never a plain rectangle.
- At least two roof heights and one thing that sticks out (porch, bay, tank).
- Walls sit on hex edges; the door faces a walkable hex.
- Each building has one landmark feature readable from the gameplay camera.

**Order:** farmhouse (sets the style), farm stand, greenhouse, drying shed, coop, water tower, lighthouse and terrace, then the 19 storefronts and upgrade families. Old GLBs stay until the replacement is reviewed.

Collision changes from one circle per building to its hex footprint.

## 7. Interiors and decorating

**Entering:** walk to a door and use it. The yard hides (the same approach diving uses in `hide_land`) and the room shows with front walls cut away. Use the door to leave. First room: the farmhouse; then greenhouse and shop.

**Decorate mode** (from a prompt inside your home):

- A catalogue panel on one side with categories: floors, walls, furniture, light, plants, hangings.
- Pick a piece, hover a hex, **R** rotates by 60°, click places.
- Click a placed piece to move, rotate or put it away. Esc cancels. Nothing is destroyed; it returns to the catalogue.
- Layers per hex: floor, rug, furniture, tabletop, wall. Large pieces cover several hexes.
- A placement that blocks the door is refused.
- Touch: tap to preview, buttons for rotate and place.

**Data:** save version 17 adds `home: [{ item, q, r, turn }]` per room. Older saves get an empty, furnished-by-default room. Catalogue order is stable, like the shop arrays.

**First catalogue (24):** bed, sofa, 2 chairs, stool, 2 tables, shelf, dresser, stove, mirror, 3 lamps, 3 plants, 3 rugs, 2 floors, 2 wall finishes. The existing 50 decorations join as they are.

## 8. Assets

| Kind | How | Why |
| --- | --- | --- |
| Walls, floors, roofs, footings | Blender scripts | Edges must meet exactly |
| Furniture, extras, landmarks, plants | Tripo | Character and detail |
| UI art | Tripo 2D | See section 5 |

Tripo cost observed in December 2026: images free, H3.0 Standard textured model 25 credits. About 24 furniture and 12 building extras is about 900 credits before retries; recheck the price first. Shrink every export with `scripts/reduce-tripo.py`, and set origin at the hex centre on the ground, front facing +Z.

**Budgets:** module under 2k triangles, furniture under 4k, one building under 40k, textures 1024. Reuse materials so the browser build stays light.

## 9. Phases

Each phase ends playable, with `cargo fmt`, `clippy`, `test`, both builds, and a browser check at phone, tablet and desktop widths.

| # | Phase | Done when |
| --- | --- | --- |
| 1 | Hex grid | Beds, soil, hover, clicking and collision are hexagonal; old save loads |
| 2 | HUD | Only radar and bar are permanent; every old action is still reachable by key, mouse and touch |
| 3 | Item tools and moisture | Held item drives actions; water spreads; irrigator works |
| 4 | Hex ground | Terrain, paths and yards follow hexes with soft edges |
| 5 | Farmhouse | Kit-built farmhouse replaces the old one |
| 6 | Interior and decorating | Enter, place, rotate, remove, save, reload |
| 7 | Habitat and bonuses | First habitat restores and wildlife returns |
| 8 | Remaining buildings | Dropped: the gabled buildings stay |

Phases 1–3 are the first playable slice.

## 10. Risks

- **Two sessions editing at once.** The project has no git, so there is no undo. Run `git init` and commit before phase 1, and have one writer in `src/farm*` at a time.
- **Planted layouts shift** when rows stagger. Data survives; the look changes once.
- **HUD removal hides features.** Phase 2 ticks off the table in section 5 one row at a time.
- **Browser performance** with many modules. Measure after phase 5 before rebuilding the rest.

## 11. Decisions to confirm

| Question | Proposed |
| --- | --- |
| Does the desktop build need the new HUD too? | No. Browser first; desktop keeps keys and window title |
| Building kit in Blender or Tripo? | Blender for snapping pieces. Test one Tripo wall before committing |
| Held-item actions replace "next step" completely? | Yes |
| Should moisture punish (crops die)? | No. They pause |
| Tools on slots 1–3 change today's 1–8 seed keys | Accept |
