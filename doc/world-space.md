# World coordinates

BevyHorde uses meters in a right-handed world. **+X** points east, **+Y** points up, and **+Z** points south. The character faces local **+Z**. The training-yard spawn is at the origin, and input is world-relative. **W** moves north, **S** south, **A** west, and **D** east. Diagonal movement is normalized.

The training-yard camera is orthographic. Its offset from the player is `(3.8, 5.4, 6.8)` m and its look target is `(0, 1.23, -0.28)` m relative to the player. That places the view about **27.4° below horizontal**. The camera follows the player with that fixed orientation.

## Horde native maps

- One native cell spans **1 m**. Horde’s planar coordinates use **35 pixels per cell**. Divide its X and Y by 35 to obtain Bevy X and Z, respectively.
- Each native map is centered at the midpoint of its grid. A raw GAT cell at column `c`, row `r`, in a map of width `w` and height `h`, has center `(c + 0.5 - w/2, h/2 - r - 0.5)` in world X/Z. GAT rows grow northward.
- Scale native GLB geometry by **0.2**. Multiply raw GAT heights by **−0.2** to obtain Bevy Y, then reorder the stored corners from SW, SE, NW, NE to NW, NE, SW, SE. Retain all four heights for inclined cells.
- A world position maps to the cell containing it. The north and west map edges are included, and the south and east edges are excluded.

## Verified against Prontera

The current Horde catalog v1 lists Prontera as **312 × 392**. The scaled GLB terrain is centered at the origin and spans **311.990 × 392.000 m**, within 2 cm of the grid dimensions. The original Horde parser and renderer positioning function supplied the reference values below from `public/maps/native/prontera.gat`, SHA-256 `d78d5af39bf64d9095fe5165f969a38601e933b8cb929ffdb10d5eea9a04e837`.

| Raw GAT cell | Location | Bevy X/Z (m) | Y corners NW, NE, SW, SE (m) |
| --- | --- | --- | --- |
| 156, 195 | Spawn | 0.5, 0.5 | −0.2, −0.2, −0.2, −0.2 |
| 157, 195 | East of spawn | 1.5, 0.5 | −0.2, −0.2, −0.2, −0.2 |
| 156, 196 | North of spawn | 0.5, −0.5 | −0.2, −0.2, −0.2, −0.2 |
| 214, 340 | Inclined cell | 58.5, −144.5 | 0, 0, 0, 0.2 |
| 0, 391 | Northwest corner cell | −155.5, −195.5 | 0, 0, 0, 0 |
| 311, 0 | Southeast corner cell | 155.5, 195.5 | 0, 0, 0, 0 |

[Conversion code and tests](../src/map_space.rs) · [Horde native-map parser](<H:/RO/horde/src/native-map-data.ts>)
