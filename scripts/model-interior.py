"""The farmhouse workshop's room, floors and walls, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-interior.py

Positions are the game's own: x right, y up, z toward the front. The room is built on
square metre tiles. What stands in it is made by `scripts/model-classics.py` and the rest.
"""
import math
import runpy
from pathlib import Path

import bpy

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
Kit, P, material, assets = base["Kit"], base["P"], base["material"], base["assets"]

# The floor, matching `src/farm/home.rs`.
COLUMNS, ROWS = 14, 10
DOOR = (6, 9)
TALL = 2.1
LOW = 0.55


def box(k, at, size, mats, bevel=0.02, yaw=0.0, roll=0.0):
    k.block(at, size, mats, bevel, yaw=yaw, roll=roll)


# ---------------------------------------------------------------------------
# The room itself.


def room(k):
    """The floor deck, the low near walls and the doorway."""
    box(k, (COLUMNS / 2, -0.075, ROWS / 2), (COLUMNS, 0.05, ROWS), k.timber[1], 0.01)

    # The far walls stand in the finish models; their sills and beams show here.
    for q in range(COLUMNS):
        x = q + 0.5
        box(k, (x, 0.05, 0.0), (1.0, 0.1, 0.3), k.stone, 0.02)
        box(k, (x, TALL - 0.04, 0.0), (1.0, 0.08, 0.32), k.timber, 0.02)
    for r in range(ROWS):
        z = r + 0.5
        box(k, (0.0, 0.05, z), (0.3, 0.1, 1.0), k.stone, 0.02)
        box(k, (0.0, TALL - 0.04, z + (0.08 if r == 0 else 0)), (0.32, 0.08, 0.84 if r == 0 else 1.0), k.timber, 0.02)
    box(k, (-0.08, TALL - 0.04, 0), (0.16, 0.08, 0.32), k.timber, 0.01)
    for q in range(COLUMNS + 1):
        box(k, (q, 1.01, 0.0), (0.13, 2.02, 0.24), k.timber, 0.025)
    for r in range(1, ROWS + 1):
        box(k, (0.0, 1.01, r), (0.24, 2.02, 0.13), k.timber, 0.025)

    # South and east walls, cut low so the room shows, and the doorway through the south.
    for start, length in ((0, DOOR[0]), (DOOR[0] + 2, COLUMNS - DOOR[0] - 2)):
        cx = start + length / 2
        box(k, (cx, LOW / 2, ROWS + 0.09), (length, LOW, 0.18), k.plaster[1], 0.02)
        box(k, (cx, LOW + 0.03, ROWS + 0.09), (length + 0.06, 0.07, 0.24), k.timber, 0.02)
        for q in range(start, start + length):
            box(k, (q + 0.5, 0.08, ROWS + 0.09), (1, 0.22, 0.24), k.stone, 0.02)
        for q in range(start, start + length + 1, 2):
            box(k, (q, 0.37, ROWS + 0.09), (0.12, 0.36, 0.21), k.timber, 0.012)
    box(k, (COLUMNS + 0.09, LOW / 2, ROWS / 2), (0.18, LOW, ROWS), k.plaster[1], 0.02)
    box(k, (COLUMNS + 0.09, LOW + 0.03, ROWS / 2), (0.24, 0.07, ROWS + 0.06), k.timber, 0.02)
    for r in range(ROWS):
        box(k, (COLUMNS + 0.09, 0.08, r + 0.5), (0.24, 0.22, 1), k.stone, 0.02)
    for r in range(0, ROWS + 1, 2):
        box(k, (COLUMNS + 0.09, 0.37, r), (0.21, 0.36, 0.12), k.timber, 0.012)

    box(k, (COLUMNS + 0.09, 0.08, ROWS + 0.09), (0.18, 0.22, 0.18), k.stone, 0.015)
    box(k, (COLUMNS + 0.09, 0.4, ROWS + 0.09), (0.2, 0.42, 0.2), k.timber, 0.012)

    # Keep the double doorway open so the player stays visible through the cutaway.
    centre = DOOR[0] + 1
    for side in (-1, 1):
        x = centre + side
        box(k, (x, 1, ROWS + 0.07), (0.2, 2, 0.28), k.timber, 0.02)
        box(k, (x, 0.16, ROWS + 0.07), (0.32, 0.36, 0.4), k.stone, 0.03)
        for y in (0.4, 1.78):
            box(k, (x, y, ROWS + 0.07), (0.23, 0.09, 0.31), k.iron, 0.01)
            box(k, (x, y, ROWS + 0.235), (0.05, 0.05, 0.03), k.brass, 0.008)
        box(k, (x - side * 0.21, 1.71, ROWS + 0.07),
            (0.55, 0.11, 0.18), k.timber, 0.012, roll=-side * math.pi / 4)
    box(k, (centre, 2, ROWS + 0.07), (2.48, 0.2, 0.34), k.timber, 0.025)
    box(k, (centre, 2.12, ROWS + 0.07), (2.56, 0.07, 0.4), k.plank[1], 0.012)
    box(k, (centre, 2, ROWS + 0.25), (0.15, 0.15, 0.04), k.brass, 0.01, roll=math.pi / 4)
    box(k, (centre, 0.02, ROWS), (1.68, 0.08, 0.36), k.timber, 0.012)
    for i in (-1, 0, 1):
        box(k, (centre + i * 0.76, 0, ROWS + 0.49), (0.76, 0.09, 0.6), k.stone, 0.02)


def floor_planks(k):
    """Narrow boards running north to south, with a border course."""
    width = 0.25
    count = round(COLUMNS / width)
    for i in range(count):
        x = (i + 0.5) * width
        # Two boards end to end, the joint wandering from course to course.
        split = ROWS * (0.38 + 0.24 * ((i * 7) % 5) / 4)
        for (z0, z1) in ((0.0, split), (split, ROWS)):
            box(
                k,
                (x, -0.03, (z0 + z1) / 2),
                (width - 0.008, 0.06, z1 - z0 - 0.006),
                [k.plank[i % 3]],
                0.005,
            )
    for (cx, cz, w, d) in (
        (COLUMNS / 2, 0.05, COLUMNS, 0.1),
        (COLUMNS / 2, ROWS - 0.05, COLUMNS, 0.1),
        (0.05, ROWS / 2, 0.1, ROWS),
        (COLUMNS - 0.05, ROWS / 2, 0.1, ROWS),
    ):
        box(k, (cx, -0.025, cz), (w, 0.07, d), k.timber[1], 0.008)


def floor_tiles(k):
    for q in range(COLUMNS):
        for r in range(ROWS):
            tone = k.stone[(q + r * 2) % 3]
            border = q in (0, COLUMNS - 1) or r in (0, ROWS - 1)
            box(k, (q + 0.5, -0.03, r + 0.5), (0.94, 0.06, 0.94), tone, 0.018)
            if border:
                box(k, (q + 0.5, -0.004, r + 0.5), (0.86, 0.012, 0.86), k.cream, 0.01)
    # A teal inlay runs from the doorway to the centre.
    for z in range(5, ROWS):
        for x in (6, 7):
            box(k, (x + 0.5, -0.002, z + 0.5), (0.9, 0.012, 0.9), k.teal[1], 0.01)
            box(k, (x + 0.5, 0.002, z + 0.5), (0.76, 0.01, 0.76), k.teal[2], 0.008)


def wall_segments():
    """The tall walls: north (side 0) and west (side 3), with the window pattern."""
    for q in range(COLUMNS):
        yield (q, 0), (q + 0.5, 0.0), 0.0, q % 4 == 1
    for r in range(ROWS):
        yield (0, r), (0.0, r + 0.5), math.pi / 2, r % 3 == 1


def wall(k, skin, panelled):
    sky = base["glow"]("Sky glass", "93D5EB", 0.85)
    haze = base["glow"]("Horizon glass", "D3EBD7", 0.65)
    for (_, (x, z), yaw, glazed) in wall_segments():
        if yaw:
            def at(u, y, d):
                return (x + d, y, z - u)
        else:
            def at(u, y, d):
                return (x + u, y, z + d)

        if glazed:
            box(k, at(0, 0.46, -0.09), (1, 0.92, 0.18), skin, 0.01, yaw=yaw)
            for u in (-0.45, 0.45):
                box(k, at(u, 1.47, -0.09), (0.1, 1.1, 0.18), skin, 0.01, yaw=yaw)
        else:
            box(k, at(0, 1.01, -0.09), (1, 2.02, 0.18), skin, 0.015, yaw=yaw)
        box(k, at(0, 0.09, 0.01), (1.0, 0.18, 0.04), k.timber, 0.008, yaw=yaw)
        if panelled:
            box(k, at(0, 0.52, 0.005), (0.94, 0.66, 0.02), k.cream, 0.006, yaw=yaw)
            for j in range(3):
                box(
                    k,
                    at(-0.32 + j * 0.32, 0.52, 0.02),
                    (0.035, 0.6, 0.02),
                    k.timber,
                    0.004,
                    yaw=yaw,
                )
            box(k, at(0, 0.87, 0.02), (0.96, 0.05, 0.03), k.timber, 0.006, yaw=yaw)
        if glazed:
            def trim(u, y, d, width, height, depth, finish):
                if d + depth / 2 > 0.0351:
                    raise ValueError('Window trim projects past the wall panelling')
                box(k, at(u, y, d), (width, height, depth), finish, 0.006, yaw=yaw)

            for sign in (-1, 1):
                trim(sign * 0.39, 1.47, -0.04, 0.08, 1.08, 0.14, k.timber)
                trim(sign * 0.335, 1.46, -0.01, 0.03, 0.96, 0.06, k.plank[1])
                trim(sign * 0.17, 1.69, -0.045, 0.34, 0.48, 0.025, sky)
                trim(sign * 0.17, 1.21, -0.045, 0.34, 0.48, 0.025, haze)
            trim(0, 1.97, -0.04, 0.86, 0.1, 0.14, k.timber)
            trim(0, 1.45, -0.01, 0.045, 0.96, 0.06, k.timber)
            trim(0, 1.45, -0.01, 0.66, 0.045, 0.06, k.timber)
            trim(0, 1.45, 0.015, 0.07, 0.07, 0.03, k.brass)
            trim(0, 0.93, -0.035, 0.87, 0.09, 0.14, k.plank[1])


def walls_plaster(k):
    wall(k, k.plaster[0], False)


def walls_sage(k):
    wall(k, material("Sage wash", "9DAF92"), True)


PIECES = (room, floor_planks, floor_tiles, walls_plaster, walls_sage)

(assets / "home").mkdir(exist_ok=True)
for seed, build in enumerate(PIECES):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(seed + 11)
    build(kit)
    # Blender stores game coordinates as (x, -z, height).
    if build is room:
        for x, z, height in kit.c.points:
            if height > 0.01 and 0.17 < x < COLUMNS - 0.17 and -ROWS + 0.19 < z < -0.17:
                raise ValueError(f"Room geometry intrudes on the floor at {(x, -z, height)}")
    if build in (walls_sage, walls_plaster) and max(v[2] for v in kit.c.points) > TALL + 0.001:
        raise ValueError("Window frame extends above the wall")
    name = build.__name__.replace("_", "-")
    kit.c.build(name)
    piece = bpy.data.objects[name]
    bpy.context.view_layer.objects.active = piece
    piece.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(assets / "home" / (name + ".glb")), export_format="GLB"
    )
    piece.data.calc_loop_triangles()
    print("triangles", name, len(piece.data.loop_triangles))
