# Lighting rules

The game runs on WebGL 2 by default, where Bevy 0.20 sorts lamps into screen tiles on the CPU
and has fixed room for the result.

| Limit | Value | What happens past it |
| --- | --- | --- |
| Lamps reaching the view | 204 | The extra lamps are not drawn |
| Tile-lamp pairs | 16,384 | Whole tiles lose their light and flicker |
| Screen tiles | 4,096 | Hard ceiling |

On WebGPU the 204-lamp cap and the pair limit do not apply: Bevy 0.20.1 keeps lamps in storage buffers (`max_clustered_lights` is `None`) and sorts them on the GPU where compute shaders exist, which Chrome on Windows has. This comes from reading the Bevy source, not from a stress test: before relying on it, add lamps past 204 in a WebGPU build and look for dropped lights. The WebGL 2 budget stays the design limit while WebGL 2 ships. Also, on WebGPU `lamp_clusters()` keeps Bevy's default there, because the fixed layout left night lamps dim.

On WebGL 2 we use 64 tiles (`WEB_CLUSTERS` in `src/world.rs`): 64 x 204 = 13,056, so the pair
limit cannot be reached. Do not raise it above 80 (80 x 204 = 16,320).

## Adding something that glows

1. Make it glow without a light first: emissive glass, a halo (`fire::haloes`) and bloom.
2. Add a `PointLight` only if it must light the ground or the farmer.
3. One light per cluster of bulbs, not one per bulb.
4. Keep `range` as short as the look allows. Cost grows with the area a lamp covers.
5. No shadows on lamps. Only the sun and one campfire light cast them.
6. Anything the player can place without limit counts against the 204.

## The picture in Full

Low graphics has none of this and keeps its own look. In Full, in order:

1. `src/heavens.rs` paints an HDR sky from the hour, sun and weather on the CPU, blurs it for every roughness and lights the scene with it. `GlobalAmbientLight` still sets how bright it is. It repaints in place, at most every 1.5 s and only when the sky has changed.
2. `src/surface.rs` makes the normal, roughness and height maps at startup. `grain.wesl` picks one by a surface's colour, metalness and slant, so a new model needs no maps, but an odd colour can be read as the wrong stuff: see `make_of`.
3. `src/optics.rs` runs the passes: `noted` and `moved` (motion vectors), `air` (contact shade, thin shadows, reflections in water and puddles, distance haze), `settle` (temporal anti-aliasing) and `smear` (motion blur, off for reduced motion). Bloom, the ACES curve and `grade.wesl` follow.

What WebGL 2 forced: no compute, so Bevy's SSAO, SSR and sky filtering cannot run; Bevy's TAA shader does not compile there; and depth textures cannot be copied, so `noted` draws the movers' depth out between the prepass and the main pass. Only standard materials and football's `Paint` go through the prepass: anything else is taken to stand still.

`world::fill` adds one short light on the farmer from the camera's side, so that their face reads by day and they can be found at night. The moon and the sky's light are stronger in Full than in Low for the same reason.

Alpha in the HDR picture says what a surface is: 1 for most, less the more it mirrors, 0 for open water, 2 for the painted sky.

## Lamps at night

A lantern (`lantern()` in `world/light.rs`: path lamps, the port, the marina and yard lanterns) lays a pool of light only once the sun is down: `POOL` and `POOL_LOW` say how much brighter it gets than at dusk, less over snow. In Low it reaches no further than by day, because Low weighs every lamp for each pixel in its reach.

The moon in Full stands high (`moonrise`). When it was low, the board of the dock's sign threw a black patch on the grass six metres from its posts, which looked like a mistake. Turn it only after looking at that sign's shadow.

## Lamps in the farmhouse

A piece of furniture that glows has a row in `LAMPS` in `src/farm/lamps.rs`: where the light sits, its colour, strength, reach and whether it stirs. The room lights at most 28 of them in Full and 10 in Low (`MOST`, `MOST_LOW`), however many the player sets out, and the strongest go first.

The room is left dim on purpose, so that lamps are worth placing. The overhead light is faint, and the sun indoors goes from daylight through gold to a weak moon. `grain.wesl` adds what the room's missing roof would do: light that falls in at the windows, and shade along the walls and in the corners. The numbers there follow the windows and the size of the farmhouse. In Full the hearth throws the one shadow map WebGL 2 allows, so the campfire gives its own up while the player is indoors. A lamp in hand already lights the room, and the farmer grumbles in the evening when there are two lamps or fewer (`LINES.dim` in `banter.js`).

## Aquariums

`src/farm/aquarium.rs` fills each tank in `TANKS` with fish, weed, bubbles and water, as one mesh, and `assets/shaders/tank.wesl` moves it.

## Before shipping a lighting change

Open the browser console at night, zoomed both in and out. There should be no
`index lists are full` or `max_uniform_buffer_clusterable_objects` warnings.
Check the frame monitor in Settings on the busiest farm.
