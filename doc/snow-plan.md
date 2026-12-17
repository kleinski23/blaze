# Snow: falling, piling up, walked through and ploughed

Status: phases 1 (look), 2 (depth) and 3 (walking) are built. Phase 4 (shovel and plough) was dropped as not needed; phase 5 is not built.

## What the player gets

- Snow falls, and the farm whitens over a few minutes rather than all at once.
- It piles up on open ground like the grass grows: thin first, then deep enough to hide short grass.
- Walking presses footprints and, when deep, a trail. Fresh snow slowly fills them.
- A shovel clears a path; a larger plough clears a wide lane and banks the snow at its sides.
- Roads, paths and doorsteps the player clears stay usable.
- The whole world turns to winter, not only the ground.

## What turns winter

| Thing | Winter look | Interactive | Phase |
|---|---|---|---|
| Ground, lanes, painted tiles | Whitened, then piled deep | Footprints, shovel, plough | 1, then 2–4 |
| Roads | Snowed over, edges still readable | Walking packs a snow track; clearing shows the paving | 2–4 |
| Grass and flowers | Frosted, then buried | Parts as you wade through | 1–2 |
| Trees and bushes | Bare or snow-laden crowns | Snow drops off when bumped | 5 |
| Roofs, fences, walls, benches, rocks | Snow caps | Sitting brushes a seat clear | 5 |
| Pond, river, sea edge | Ice along the banks | Not walkable at first | 5 |
| Sky and light | Cool, flat daylight, warm windows at night | None | 1 |
| Farmer and animals | Visible breath, prints | Leave prints | 3, 5 |

Crops and the economy stay as they are (see Decisions).

## Snow on roads

- A road is where snow is most worth touching, so it behaves as its own surface.
- Fresh snow covers it thinly, with the kerb line still showing where the road runs.
- Walking it packs the snow into a smooth track instead of separate deep prints.
- The shovel and plough clear down to the paving. A cleared road fills again only while it snows.
- The snow reads `Painted::road_at`, so roads drawn in build mode work with no extra setup.

## Decisions

| Question | Recommendation | Why |
|---|---|---|
| When is it winter? | **Decided:** a Season switch in Settings, off by default. A calendar replaces or drives it later | Snow on demand now; keep the switch behind one `winter()` check so a calendar can take over |
| Does snow affect crops? | Not in the first release | Keeps saves and balance untouched; add frost later |
| Does deep snow slow walking? | Slightly (about 15%) once above ankle depth | Makes ploughing worth doing without punishing |
| Are cleared paths saved? | Yes, as a coarse grid | A ploughed lane that returns on reload feels broken |

## How it fits the game today

- `src/weather.rs` is a pure function of the clock, so sea, sky and boat agree. Snowfall stays that way: add a `snow` value to `Weather`, used only in winter.
- `src/world/grass.rs` sows tufts in 3 m chunks and `meadow.wesl` already bends them around the farmer. Snow reads the same depth texture to shorten and whiten blades.
- `Painted::at`, `Sites` and the beds already say what each spot is, so the snow knows where it may settle.
- The web build draws with WebGL: **no compute shaders**. Depth is kept on the CPU and sent to the GPU as a texture.
- `rain_water` waters beds from the weather. It must not fire while the fall is snow.

## Design

### Depth grid

- One byte per 0.25 m over the field (72 × 104 m), about 120,000 cells and 120 KB.
- `depth = settled(time) − removed(cell)`. Falling snow raises `settled` once for the whole map and shrinks `removed` only in cells that were disturbed, so idle snow costs nothing.
- Footsteps and ploughs only add to `removed`. A second small value holds banked snow beside a ploughed lane.
- Upload at most 10 times a second, and only when something changed.

### Drawing

- A snow layer built in the same 3 m chunks as the grass, one vertex every 0.25 m, lifted in the vertex shader by the depth texture. Chunks with no snow are not drawn.
- Normals come from neighbouring depths, so prints and ruts catch the low sun. A blue tint in the hollows sells the depth.
- Roofs, fences and trees do not collect real snow. They get a whitening term in the shared paint material (`grain.wesl`), the same route wetness uses.
- Falling flakes reuse the rain system's approach with slower, drifting quads.

### Footprints

- Stamp every stride of ground covered, oriented along the heading, alternating left and right.
- Deep snow also drags a shallow trough between the prints.
- Animals and visitors can stamp the same way later.

### Shovel and plough

- Shovel: a tool in the hotbar; each swing clears about 1 m² ahead and drops it beside.
- Plough: pushed by hand at first, clears a 1.2 m lane at walking pace and heaps two banks.
- A Road from build mode can offer "keep clear" later, so laid paths stay open.

## Phases

Each one ships on its own.

1. **Look.** Season switch, snowfall, winter sky and light, whitened ground, roads and grass, rain does not water in winter. No interaction.
2. **Depth.** Raised snow sheet, gradual piling up, melting when the season is switched off. One depth for the whole map; the per-cell grid arrives with footprints in phase 3, which is the first thing to need it.
3. **Walking.** Footprints, trails, packed tracks on roads, refilling, slight slow-down.
4. **Clearing.** Shovel, then plough and banks, saved cleared areas.
5. **Everything else.** Snow on trees, roofs, fences and props, ice on water edges, then snowballs or building a snowman.

## Performance budget

The farm already runs near 19 ms a frame in overview (`doc/farm-performance.md`) and is slow to start.

- Snow may cost at most 1.5 ms a frame on the baseline PC and nothing when the season is off.
- No new startup work when off: build snow chunks only once winter starts.
- Measure phase 2 on the web build before starting phase 3. If over budget, halve the grid to 0.5 m away from the farmer.

## Risks

- **Vertex texture reads on phones** vary in speed. Fall back to flat whitened ground with decal footprints.
- **Z-fighting** with painted tiles and roads, which sit 3–5 cm up. Snow starts above them and is cut out below 2 cm depth.
- **Raised land and ponds** move the ground; snow must sample the same height function as the terrain.
- **Save size.** Store cleared areas at 1 m, run-length packed, and drop them when the season ends.

## Done when

- A winter farm reads as snowy from the overview and close camera, day and night.
- Walking leaves prints that fade, and a ploughed lane survives a reload.
- With the season off, the game looks and performs exactly as before.
