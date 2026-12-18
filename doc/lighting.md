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

## Before shipping a lighting change

Open the browser console at night, zoomed both in and out. There should be no
`index lists are full` or `max_uniform_buffer_clusterable_objects` warnings.
Check the frame monitor in Settings on the busiest farm.
