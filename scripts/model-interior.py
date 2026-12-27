"""The farmhouse workshop and its furniture, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-interior.py

Positions are the game's own: x right, y up, z toward the front. The room is built on
square metre tiles. Every piece is modelled about the middle of its footprint with its
front toward +Z, then turned where it stands by `src/farm/home.rs`.
"""
import math
import runpy
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
Kit, P, material, assets = base["Kit"], base["P"], base["material"], base["assets"]

# The floor, matching `src/farm/home.rs`.
COLUMNS, ROWS = 14, 10
DOOR = (6, 9)
TALL = 2.1
LOW = 0.55


def placed(k, at, yaw, build):
    """Builds at the origin facing front, then turns it to `yaw` and stands it at `at`."""
    mark = len(k.c.points)
    build()
    turn = Matrix.Rotation(yaw, 3, "Z")
    for i in range(mark, len(k.c.points)):
        k.c.points[i] = tuple(turn @ Vector(k.c.points[i]) + P(at[0], 0, at[1]))


def box(k, at, size, mats, bevel=0.02, yaw=0.0, roll=0.0):
    k.block(at, size, mats, bevel, yaw=yaw, roll=roll)


def legs(k, xs, zs, height, thick=0.07):
    for x in xs:
        for z in zs:
            box(k, (x, height / 2, z), (thick, height, thick), k.timber, 0.015)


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


# ---------------------------------------------------------------------------
# Furniture. Front is +Z; the footprint is centred on the origin.


def bed(k):
    """2 by 2: headboard at the north end."""
    legs(k, (-0.72, 0.72), (-0.86, 0.86), 0.18, 0.1)
    box(k, (0, 0.24, 0), (1.7, 0.14, 1.9), k.plank[0], 0.03)
    box(k, (0, 0.37, 0.02), (1.6, 0.15, 1.78), k.cream, 0.05)
    box(k, (0, 0.45, 0.32), (1.5, 0.1, 1.16), k.teal[0], 0.035)
    box(k, (0, 0.49, -0.34), (1.5, 0.04, 0.16), k.cream, 0.012)
    for x in (-0.38, 0.38):
        box(k, (x, 0.5, -0.62), (0.68, 0.13, 0.36), k.plaster[2], 0.06, roll=0.05)
    box(k, (0, 0.62, -0.94), (1.7, 1.15, 0.1), k.timber, 0.035)
    box(k, (0, 0.62, -0.885), (1.54, 0.98, 0.05), k.plank[1], 0.02)
    box(k, (0, 0.4, 0.94), (1.7, 0.36, 0.09), k.timber, 0.025)


def sofa(k):
    """2 by 1."""
    legs(k, (-0.82, 0.82), (-0.3, 0.3), 0.12, 0.08)
    box(k, (0, 0.26, 0), (1.86, 0.28, 0.82), k.teal[1], 0.07)
    box(k, (0, 0.6, -0.32), (1.86, 0.56, 0.2), k.teal[1], 0.08)
    for x in (-0.84, 0.84):
        box(k, (x, 0.48, 0.02), (0.18, 0.34, 0.82), k.teal[0], 0.07)
    for x in (-0.42, 0.42):
        box(k, (x, 0.44, 0.06), (0.78, 0.14, 0.68), k.teal[2], 0.06)
    box(k, (-0.56, 0.62, -0.16), (0.3, 0.26, 0.12), k.red[0], 0.05, roll=0.18)
    box(k, (0.56, 0.61, -0.17), (0.28, 0.24, 0.12), k.cream, 0.05, roll=-0.16)


def table(k):
    """2 by 1, top at 0.76."""
    legs(k, (-0.7, 0.7), (-0.32, 0.32), 0.72, 0.08)
    box(k, (0, 0.755, 0), (1.76, 0.09, 0.82), k.plank[2], 0.025)
    box(k, (0, 0.71, 0), (1.56, 0.06, 0.66), k.timber, 0.02)
    box(k, (0, 0.8, 0), (0.52, 0.012, 0.5), k.cream, 0.004)
    k.lathe((0, 0.8, 0), [(0, 0.1), (0.09, 0.16)], k.clay, 12)
    for x, z in ((-0.1, 0.04), (0.04, -0.06), (0.12, 0.09)):
        k.blob((x, 0.9, z), (0.06,) * 3, k.red)


def chair(k):
    """1 by 1."""
    legs(k, (-0.27, 0.27), (-0.27, 0.27), 0.38, 0.06)
    box(k, (0, 0.41, 0), (0.74, 0.07, 0.74), k.plank[0], 0.02)
    legs(k, (-0.27, 0.27), (-0.3,), 0.86, 0.06)
    for y in (0.66, 0.83):
        box(k, (0, y, -0.3), (0.72, 0.1, 0.05), k.plank[1], 0.012)
    box(k, (0, 0.62, -0.24), (0.58, 0.4, 0.03), k.teal[0], 0.006, roll=-0.06)


def stool(k):
    for i in range(3):
        a = math.tau * i / 3
        k.rod(
            (math.sin(a) * 0.26, 0, math.cos(a) * 0.26),
            (math.sin(a) * 0.15, 0.36, math.cos(a) * 0.15),
            0.035,
            k.timber,
        )
    k.lathe((0, 0.35, 0), [(0, 0.28), (0.08, 0.3)], k.plank, 14)
    k.lathe((0, 0.43, 0), [(0, 0.23), (0.04, 0.17)], k.red, 14)


def shelf(k):
    """1 by 1 open shelf."""
    for x in (-0.4, 0.4):
        box(k, (x, 0.9, -0.04), (0.08, 1.8, 0.34), k.timber, 0.02)
    box(k, (0, 0.9, -0.18), (0.86, 1.78, 0.04), k.plank[1], 0.01)
    for y in (0.12, 0.52, 0.92, 1.34, 1.74):
        box(k, (0, y, -0.04), (0.86, 0.06, 0.36), k.plank[0], 0.012)
    for i in range(7):
        tall = k.rng.uniform(0.2, 0.3)
        box(
            k,
            (-0.3 + i * 0.1, 0.6 + tall / 2, -0.05),
            (0.075, tall, 0.24),
            k.pick([k.red[0], k.teal[0], k.cream, k.tile[1]]),
            0.01,
        )
    for x in (-0.24, 0.02, 0.26):
        k.lathe((x, 1.0, -0.04), [(0, 0.08), (0.16, 0.085), (0.2, 0.05)], k.clay, 10)
    k.pot(0, -0.04, 0.15, 0.82)


def dresser(k):
    """1 by 1, top at 0.9."""
    legs(k, (-0.38, 0.38), (-0.22, 0.22), 0.1, 0.08)
    box(k, (0, 0.47, -0.02), (0.92, 0.76, 0.5), k.plank[0], 0.03)
    box(k, (0, 0.87, -0.02), (0.98, 0.08, 0.56), k.timber, 0.02)
    for y in (0.27, 0.48, 0.69):
        box(k, (0, y, 0.24), (0.82, 0.18, 0.03), k.plank[2], 0.008)
        for x in (-0.2, 0.2):
            k.blob((x, y, 0.27), (0.032,) * 3, k.brass, 1)
    k.pot(-0.22, -0.02, 0.12, 0.91)


def stove(k):
    """1 by 1."""
    legs(k, (-0.3, 0.3), (-0.2, 0.2), 0.12, 0.08)
    box(k, (0, 0.44, -0.02), (0.76, 0.64, 0.52), k.iron, 0.05)
    box(k, (0, 0.78, -0.02), (0.84, 0.08, 0.6), k.iron, 0.02)
    box(k, (0, 0.42, 0.27), (0.4, 0.28, 0.02), k.glass, 0.008)
    for x in (-0.1, 0.1):
        box(k, (x, 0.42, 0.29), (0.03, 0.3, 0.02), k.iron, 0.005)
    k.rod((-0.24, 0.8, -0.24), (-0.24, 1.95, -0.24), 0.075, k.iron, 10)
    k.lathe((0.16, 0.82, 0.0), [(0, 0.13), (0.16, 0.16), (0.2, 0.1)], k.red[0], 14)


def lamp(k):
    k.lathe((0, 0, 0), [(0, 0.24), (0.06, 0.2), (0.1, 0.05)], k.timber[0], 12)
    k.rod((0, 0.05, 0), (0, 1.2, 0), 0.03, k.brass)
    k.lathe((0, 1.1, 0), [(0, 0.26), (0.3, 0.14)], k.glass, 14)
    k.lathe((0, 1.4, 0), [(0, 0.13), (0.035, 0.11)], k.timber[0], 14)


def plant(k):
    k.lathe((0, 0, 0), [(0, 0.2), (0.34, 0.28), (0.4, 0.3)], k.clay, 12)
    for _ in range(30):
        a, far = k.rng.uniform(0, math.tau), k.rng.uniform(0, 0.3)
        y = k.rng.uniform(0.5, 1.1) - far * 0.5
        k.blob((math.sin(a) * far, y, math.cos(a) * far), (0.15, 0.13, 0.15), k.leaf, 1, 0.3)


def rug(k):
    """2 by 2."""
    box(k, (0, 0.006, 0), (1.9, 0.012, 1.9), k.cream, 0.004)
    box(k, (0, 0.012, 0), (1.8, 0.01, 1.8), k.teal[0], 0.004)
    for i in range(5):
        z = -0.68 + i * 0.34
        box(k, (0, 0.018, z), (1.78, 0.006, 0.06), k.cream, 0.002)
    box(k, (0, 0.022, 0), (0.86, 0.008, 0.86), k.red[0], 0.004, yaw=math.pi / 4)
    box(k, (0, 0.027, 0), (0.58, 0.008, 0.58), k.cream, 0.004, yaw=math.pi / 4)
    box(k, (0, 0.031, 0), (0.3, 0.008, 0.3), k.red[1], 0.004, yaw=math.pi / 4)
    for i in range(15):
        u = -0.87 + i * 0.124
        for z in (0.95, -0.95):
            box(k, (u, 0.006, z), (0.05, 0.008, 0.09), k.cream, 0.002)


def runner(k):
    """3 by 1."""
    box(k, (0, 0.006, 0), (2.9, 0.012, 0.84), k.cream, 0.004)
    box(k, (0, 0.012, 0), (2.82, 0.01, 0.76), k.red[0], 0.004)
    for x in (-1.0, -0.5, 0.0, 0.5, 1.0):
        box(k, (x, 0.018, 0), (0.06, 0.006, 0.74), k.cream, 0.002)
    box(k, (0, 0.022, 0), (0.7, 0.008, 0.44), k.teal[1], 0.004, yaw=math.pi / 4)
    box(k, (0, 0.026, 0), (0.34, 0.008, 0.24), k.cream, 0.004, yaw=math.pi / 4)
    for x in (-1.46, 1.46):
        for i in range(8):
            box(k, (x, 0.006, -0.34 + i * 0.097), (0.08, 0.008, 0.03), k.cream, 0.002)


def armchair(k):
    legs(k, (-0.34, 0.34), (-0.3, 0.3), 0.1, 0.07)
    box(k, (0, 0.26, 0.02), (0.82, 0.28, 0.76), k.red[0], 0.07)
    box(k, (0, 0.62, -0.3), (0.78, 0.56, 0.2), k.red[0], 0.08)
    for x in (-0.35, 0.35):
        box(k, (x, 0.48, 0.02), (0.16, 0.32, 0.74), k.red[2], 0.06)
    box(k, (0, 0.45, 0.06), (0.52, 0.14, 0.58), k.red[1], 0.05)
    box(k, (0, 0.63, -0.17), (0.3, 0.24, 0.1), k.cream, 0.045, roll=0.12)


def side_table(k):
    """1 by 1, top at 0.58."""
    for i in range(3):
        a = math.tau * i / 3 + 0.4
        k.rod(
            (math.sin(a) * 0.28, 0, math.cos(a) * 0.28),
            (math.sin(a) * 0.1, 0.52, math.cos(a) * 0.1),
            0.035,
            k.timber,
        )
    k.lathe((0, 0.51, 0), [(0, 0.36), (0.08, 0.38)], k.plank, 6, yaw=math.pi / 2)
    k.lathe((0, 0.59, 0), [(0, 0.12), (0.04, 0.08)], k.teal[0], 12)


def mirror(k):
    """1 by 1, standing."""
    for x in (-0.32, 0.32):
        box(k, (x, 0.06, 0), (0.1, 0.12, 0.5), k.timber, 0.02)
        box(k, (x, 0.75, 0), (0.07, 1.34, 0.07), k.timber, 0.015)
    box(k, (0, 1.0, 0), (0.56, 1.2, 0.06), k.timber, 0.03)
    box(k, (0, 1.0, 0.035), (0.44, 1.06, 0.014), material("Mirror glass", "BFD6D6", 0.12), 0.008)
    for x in (-0.32, 0.32):
        k.blob((x, 1.0, 0.04), (0.04,) * 3, k.brass, 1)


def table_lamp(k):
    k.lathe((0, 0, 0), [(0, 0.12), (0.05, 0.14), (0.2, 0.07), (0.27, 0.03)], k.teal[0], 12)
    k.lathe((0, 0.24, 0), [(0, 0.2), (0.22, 0.12)], k.glass, 14)
    k.lathe((0, 0.46, 0), [(0, 0.12), (0.03, 0.1)], k.timber[0], 14)


def lantern(k):
    box(k, (0, 0.03, 0), (0.28, 0.05, 0.28), k.iron, 0.01)
    box(k, (0, 0.21, 0), (0.2, 0.34, 0.2), k.glass, 0.02)
    for x in (-0.11, 0.11):
        for z in (-0.11, 0.11):
            box(k, (x, 0.21, z), (0.03, 0.36, 0.03), k.iron, 0.005)
    k.lathe((0, 0.38, 0), [(0, 0.2), (0.1, 0.05)], k.iron, 4, yaw=math.pi / 4)
    k.rod((-0.06, 0.47, 0), (0.06, 0.58, 0), 0.014, k.iron)


def fern(k):
    k.lathe((0, 0, 0), [(0, 0.1), (0.2, 0.16), (0.24, 0.17)], k.clay, 12)
    for i in range(13):
        a = math.tau * i / 13 + k.rng.uniform(-0.2, 0.2)
        far = k.rng.uniform(0.24, 0.36)
        tip = (math.sin(a) * far, k.rng.uniform(0.26, 0.44), math.cos(a) * far)
        k.rod((0, 0.22, 0), tip, 0.014, k.leaf)
        for step in (0.55, 0.8, 1.0):
            k.blob(
                (tip[0] * step, 0.22 + (tip[1] - 0.22) * step + 0.03, tip[2] * step),
                (0.06, 0.028, 0.06),
                k.leaf,
                1,
                0.3,
            )


def palm(k):
    k.lathe((0, 0, 0), [(0, 0.2), (0.4, 0.26), (0.46, 0.26)], k.teal[1], 8)
    k.rod((0, 0.4, 0), (0.04, 1.4, 0), 0.055, k.timber[2], 8)
    for i in range(9):
        a = math.tau * i / 9
        for step, y in ((0.18, 1.5), (0.32, 1.48), (0.44, 1.36)):
            k.blob((math.sin(a) * step, y, math.cos(a) * step), (0.11, 0.05, 0.11), k.leaf, 1, 0.25)
    k.blob((0.04, 1.48, 0), (0.12,) * 3, k.leaf, 1, 0.25)


def round_rug(k):
    for radius, high, mat in (
        (0.9, 0.012, k.teal[1]),
        (0.7, 0.017, k.cream),
        (0.5, 0.022, k.teal[2]),
        (0.22, 0.027, k.red[1]),
    ):
        k.lathe((0, 0, 0), [(0, radius), (high, radius)], mat, 24)


def wardrobe(k):
    """2 by 1, 2.05 tall."""
    legs(k, (-0.8, 0.8), (-0.24, 0.24), 0.1, 0.09)
    box(k, (0, 1.04, -0.02), (1.86, 2.0, 0.62), k.plank[0], 0.03)
    box(k, (0, 2.08, -0.02), (1.96, 0.12, 0.7), k.timber, 0.025)
    box(k, (0, 0.12, 0.28), (1.9, 0.16, 0.04), k.timber, 0.01)
    for x in (-0.47, 0.47):
        box(k, (x, 1.04, 0.3), (0.86, 1.86, 0.03), k.plank[2], 0.01)
        box(k, (x, 1.04, 0.32), (0.7, 1.6, 0.015), k.plank[1], 0.006)
        for y in (0.6, 1.5):
            box(k, (x + (0.3 if x < 0 else -0.3), y, 0.35), (0.05, 0.16, 0.04), k.brass, 0.006)
    box(k, (0, 0.2, 0.34), (1.6, 0.05, 0.02), k.teal[0], 0.004)


def bookshelf(k):
    """2 by 1, 2.0 tall."""
    for x in (-0.9, 0.9):
        box(k, (x, 1.0, -0.02), (0.09, 2.0, 0.36), k.timber, 0.02)
    box(k, (0, 1.0, -0.18), (1.86, 1.98, 0.04), k.plank[1], 0.01)
    for y in (0.14, 0.6, 1.06, 1.52, 1.92):
        box(k, (0, y, -0.02), (1.86, 0.07, 0.4), k.plank[0], 0.012)
    for row in range(4):
        y = 0.2 + row * 0.46
        x = -0.76
        while x < 0.7:
            w = k.rng.uniform(0.07, 0.13)
            tall = k.rng.uniform(0.24, 0.34)
            box(
                k,
                (x + w / 2, y + tall / 2, -0.03),
                (w, tall, 0.26),
                k.pick([k.red[0], k.red[1], k.teal[0], k.teal[2], k.cream, k.tile[1], k.plaster[1]]),
                0.008,
            )
            x += w + 0.015
    k.pot(0.55, -0.02, 0.14, 1.62)
    k.lathe((-0.55, 1.58, -0.02), [(0, 0.09), (0.14, 0.1), (0.18, 0.06)], k.brass, 10)


def kitchen_counter(k):
    """2 by 1, top at 0.95."""
    box(k, (0, 0.44, -0.02), (1.9, 0.8, 0.8), k.plank[1], 0.02)
    box(k, (0, 0.9, -0.02), (1.98, 0.1, 0.88), k.cream, 0.02)
    box(k, (0, 0.06, 0.38), (1.9, 0.12, 0.06), k.timber, 0.01)
    for x in (-0.47, 0.47):
        box(k, (x, 0.46, 0.38), (0.8, 0.66, 0.03), k.plank[2], 0.008)
        box(k, (x, 0.46, 0.4), (0.66, 0.5, 0.012), k.plank[0], 0.005)
        box(k, (x, 0.72, 0.42), (0.2, 0.03, 0.02), k.brass, 0.005)
    # Sink and tap.
    box(k, (0.55, 0.89, -0.02), (0.56, 0.06, 0.44), k.stone[1], 0.02)
    box(k, (0.55, 0.9, -0.02), (0.46, 0.05, 0.34), k.iron, 0.05)
    k.rod((0.55, 0.93, -0.16), (0.55, 1.16, -0.16), 0.03, k.brass)
    k.rod((0.55, 1.16, -0.16), (0.55, 1.16, 0.0), 0.03, k.brass)
    # Board and jars along the other end.
    box(k, (-0.48, 0.93, 0.02), (0.5, 0.03, 0.36), k.plank[1], 0.01)
    for x in (-0.24, -0.02, 0.16):
        k.lathe((x, 0.96, 0.16), [(0, 0.06), (0.16, 0.065), (0.21, 0.04)], k.clay, 8)


def cabinet(k):
    """1 by 1, top at 1.0."""
    legs(k, (-0.36, 0.36), (-0.24, 0.24), 0.14, 0.08)
    box(k, (0, 0.55, -0.02), (0.92, 0.8, 0.56), k.plank[0], 0.025)
    box(k, (0, 0.98, -0.02), (0.98, 0.08, 0.62), k.timber, 0.02)
    for x in (-0.22, 0.22):
        box(k, (x, 0.55, 0.26), (0.4, 0.7, 0.03), k.plank[2], 0.008)
        box(k, (x + (0.13 if x < 0 else -0.13), 0.55, 0.29), (0.05, 0.06, 0.02), k.brass, 0.004)
    k.lathe((0.24, 1.02, 0.02), [(0, 0.1), (0.16, 0.11), (0.22, 0.07)], k.clay, 10)


def chest(k):
    """1 by 1, top at 0.6."""
    box(k, (0, 0.3, 0), (0.92, 0.56, 0.6), k.plank[0], 0.03)
    box(k, (0, 0.6, 0), (0.96, 0.1, 0.64), k.timber, 0.03)
    box(k, (0, 0.62, 0), (0.94, 0.08, 0.6), k.plank[1], 0.02)
    box(k, (0, 0.66, 0), (0.88, 0.04, 0.52), k.plank[2], 0.015)
    for x in (-0.4, 0.4):
        box(k, (x, 0.32, 0.0), (0.06, 0.48, 0.64), k.timber, 0.012)
    box(k, (0, 0.36, 0.31), (0.16, 0.16, 0.03), k.brass, 0.01)


def coat_rack(k):
    """1 by 1, 1.85 tall."""
    for i in range(3):
        a = math.tau * i / 3
        k.rod(
            (math.sin(a) * 0.3, 0, math.cos(a) * 0.3),
            (math.sin(a) * 0.1, 0.14, math.cos(a) * 0.1),
            0.035,
            k.timber,
        )
    k.rod((0, 0.1, 0), (0, 1.85, 0), 0.05, k.timber)
    for i in range(4):
        a = math.tau * i / 4
        k.rod(
            (math.sin(a) * 0.06, 1.6, math.cos(a) * 0.06),
            (math.sin(a) * 0.26, 1.5, math.cos(a) * 0.26),
            0.025,
            k.brass,
        )
    k.lathe((0, 1.66, 0), [(0, 0.2), (0.08, 0.24), (0.12, 0.14)], k.teal[0], 10)
    box(k, (0.12, 1.2, 0.16), (0.26, 0.7, 0.05), k.red[1], 0.02, roll=0.1)
    k.pot(-0.36, 0.18, 0.16, 0)


def writing_desk(k):
    """2 by 1, top at 0.79."""
    legs(k, (-0.7, 0.7), (-0.32, 0.32), 0.74, 0.08)
    box(k, (0, 0.785, 0), (1.82, 0.09, 0.84), k.plank[2], 0.025)
    for x in (-0.5, -0.28, -0.06):
        box(k, (x, 0.62, 0.35), (0.18, 0.24, 0.04), k.plank[0], 0.008)
        k.blob((x, 0.62, 0.38), (0.022,) * 3, k.brass, 1)
    box(k, (0, 0.5, 0.38), (1.6, 0.06, 0.05), k.timber, 0.01)
    box(k, (0.42, 0.83, 0.02), (0.5, 0.02, 0.34), k.cream, 0.004)
    box(k, (0.42, 0.85, 0.02), (0.3, 0.03, 0.22), k.cream, 0.004, roll=0.04)
    k.lathe((0.55, 0.86, 0.0), [(0, 0.03), (0.12, 0.1), (0.15, 0.03)], k.iron, 8)
    box(k, (-0.4, 0.82, -0.12), (0.26, 0.06, 0.3), k.red[0], 0.008)
    k.lathe((-0.18, 0.84, 0.1), [(0, 0.05), (0.08, 0.06)], k.glass, 8)


def screen(k):
    """2 by 1 folding screen."""
    for i, (x, z, yaw) in enumerate(((-0.62, 0.18, 0.5), (0.0, -0.12, -0.5), (0.62, 0.18, 0.5))):
        def panel(i=i):
            for edge in (-0.32, 0.32):
                box(k, (edge, 0.9, 0), (0.06, 1.8, 0.07), k.timber, 0.015)
            box(k, (0, 0.92, 0), (0.68, 1.6, 0.04), k.cream, 0.015)
            box(k, (0, 0.92, 0.025), (0.56, 1.42, 0.02), [k.teal[0], k.red[0], k.teal[2]][i], 0.01)
            k.blob((0, 1.5, 0.05), (0.14, 0.1, 0.03), k.bloom, 1, 0.2)

        placed(k, (x, z), yaw, panel)


def bench(k):
    """2 by 1."""
    legs(k, (-0.76, 0.76), (-0.16, 0.16), 0.42, 0.1)
    box(k, (0, 0.48, 0), (1.84, 0.1, 0.5), k.plank[0], 0.02)
    box(k, (0, 0.54, -0.2), (1.84, 0.24, 0.08), k.plank[2], 0.012)
    for x in (-0.5, 0.5):
        box(k, (x, 0.35, 0.28), (0.5, 0.06, 0.04), k.timber, 0.008)


def wall_shelf(k):
    """Hung on a wall: one metre wide, 0.34 deep."""
    for x in (-0.44, 0.44):
        box(k, (x, 0.18, -0.1), (0.08, 0.36, 0.22), k.timber, 0.01)
    box(k, (0, 0.02, -0.06), (1.0, 0.05, 0.42), k.plank[0], 0.01)
    box(k, (0, 0.46, -0.06), (1.0, 0.05, 0.42), k.plank[0], 0.01)
    box(k, (0, 0.84, -0.06), (1.0, 0.05, 0.42), k.plank[0], 0.01)
    for x, y in ((-0.28, 0.1), (0.0, 0.1), (0.28, 0.1)):
        k.lathe((x, y, -0.04), [(0, 0.07), (0.18, 0.075), (0.24, 0.05)], k.clay, 8)
    for x in (-0.28, 0.18):
        k.lathe((x, 0.54, -0.04), [(0, 0.08), (0.15, 0.09), (0.2, 0.06)], k.teal[0], 8)
    box(k, (-0.04, 0.92, -0.04), (0.5, 0.22, 0.2), k.red[0], 0.02)
    k.pot(0.35, -0.04, 0.12, 0.92)


def craft_table(k):
    """2 by 1 workbench, the one piece the room always holds."""
    legs(k, (-0.78, 0.78), (-0.34, 0.34), 0.82, 0.11)
    box(k, (0, 0.86, 0), (1.9, 0.09, 0.9), k.plank[2], 0.02)
    box(k, (0, 0.81, 0), (1.76, 0.05, 0.78), k.timber, 0.01)
    box(k, (0, 0.24, 0), (1.72, 0.05, 0.76), k.plank[1], 0.01)
    for x in (-0.7, 0.7):
        box(k, (x, 0.2, 0.34), (0.3, 0.36, 0.03), k.plank[0], 0.008)
    # Pegboard with the tools of the trade.
    box(k, (0, 1.36, -0.36), (1.86, 0.86, 0.05), k.plank[1], 0.02)
    for x in (-0.8, -0.7, 0.7, 0.8):
        box(k, (x, 1.36, -0.33), (0.03, 0.8, 0.02), k.timber, 0.004)
    k.rod((-0.58, 1.2, -0.3), (-0.58, 1.62, -0.3), 0.03, k.iron)
    box(k, (-0.58, 1.66, -0.3), (0.22, 0.14, 0.05), k.iron, 0.02)
    k.rod((-0.22, 1.1, -0.3), (-0.22, 1.7, -0.3), 0.026, k.timber)
    box(k, (-0.22, 1.74, -0.3), (0.3, 0.1, 0.06), k.iron, 0.02)
    k.rod((0.26, 1.1, -0.3), (0.26, 1.58, -0.3), 0.026, k.timber)
    box(k, (0.26, 1.62, -0.3), (0.16, 0.2, 0.05), k.brass, 0.02)
    k.lathe((0.62, 1.3, -0.3), [(0, 0.13), (0.12, 0.15)], k.teal[1], 10)
    # On the top: a cutting mat, rolled plans, jars of seed and a vice.
    box(k, (-0.35, 0.91, 0.06), (0.8, 0.012, 0.5), k.teal[1], 0.004)
    box(k, (-0.35, 0.918, 0.06), (0.7, 0.008, 0.4), k.teal[2], 0.003)
    for i in range(3):
        k.rod((0.15, 0.92, -0.24 + i * 0.07), (0.72, 0.98, -0.24 + i * 0.07), 0.035, k.cream)
    for x in (0.15, 0.3, 0.45):
        k.lathe((x, 0.92, 0.24), [(0, 0.06), (0.14, 0.065), (0.18, 0.04)], k.clay, 8)
    box(k, (0.72, 1.0, 0.12), (0.2, 0.18, 0.24), k.iron, 0.02)
    k.rod((0.72, 1.09, 0.12), (0.72, 1.09, 0.34), 0.03, k.brass)
    k.lathe((0.5, 0.92, -0.2), [(0, 0.1), (0.22, 0.11), (0.28, 0.07)], k.glass, 8)
    k.rod((-0.2, 0.92, -0.3), (-0.2, 1.45, -0.3), 0.025, k.brass)
    k.lathe((-0.2, 1.4, -0.3), [(0, 0.16), (0.18, 0.09)], k.glass, 12)


def lodge_bed(k):
    bed(k)
    for x in (-0.8, 0.8):
        for z, h in ((-0.92, 1.32), (0.92, 0.72)):
            box(k, (x, h / 2, z), (0.14, h, 0.14), k.timber)
            k.blob((x, h, z), (0.1,) * 3, k.brass, lumps=0)
    box(k, (0, 0.51, 0.32), (1.55, 0.08, 1.16), k.red[1])
    for z in (-0.18, 0.74, 0.81):
        box(k, (0, 0.55, z), (1.54, 0.014, 0.04), k.cream, 0.003)
    for x in (-0.48, 0, 0.48):
        for size, y, mat in ((0.3, 0.555, k.cream), (0.18, 0.562, k.tile[2])):
            box(k, (x, y, 0.28), (size, 0.01, size), mat, 0.002, yaw=math.pi / 4)


def hearth(k):
    box(k, (0, 0.1, 0), (1.86, 0.2, 0.92), k.stone, 0.04)
    box(k, (0, 0.65, -0.29), (1.5, 1, 0.2), k.iron)
    for side in (-1, 1):
        for row in range(3):
            box(k, (side * 0.69, 0.34 + row * 0.28, 0), (0.36, 0.28, 0.72), k.stone, 0.035)
        k.rod((-0.44, 0.26, side * 0.15 + 0.1), (0.44, 0.26, 0.1 - side * 0.15), 0.07, k.timber)
    for i in range(-2, 3):
        box(k, (i * 0.35, 1.16, 0), (0.35, 0.24, 0.74), k.stone)
        k.lathe((i * 0.17, 0.32, 0.04), [(0, 0.08), (0.14, 0.12), (0.52 - abs(i) * 0.11, 0.01)], k.glass, 7)
    box(k, (0, 1.35, 0), (1.92, 0.14, 0.83), k.timber)


def log_rack(k):
    box(k, (0, 0.08, 0), (0.92, 0.12, 0.6), k.timber)
    for x in (-0.43, 0.43):
        box(k, (x, 0.39, 0), (0.06, 0.7, 0.56), k.iron)
    for row in range(3):
        for i in range(4 - row):
            x, y = (i - 1.5 + row / 2) * 0.2, 0.24 + row * 0.175
            k.rod((x, y, -0.34), (x, y, 0.34), 0.1, k.timber, 9)
            k.rod((x, y, 0.34), (x, y, 0.35), 0.078, k.plank, 9)


def pine_weave(k):
    k.rod((-0.42, 0.5, 0.08), (0.42, 0.5, 0.08), 0.035, k.brass)
    box(k, (0, 0, 0.08), (0.7, 1, 0.04), k.red[1], 0.01)
    for x in (-0.3, 0.3):
        box(k, (x, 0, 0.11), (0.025, 0.96, 0.01), k.cream, 0.002)
    for i in range(3):
        for side in (-1, 1):
            box(k, (side * 0.1, 0.24 - 0.2 * i, 0.115), (0.32, 0.07, 0.02), k.cream, 0.004, roll=-side * 0.8)
    for i in range(-4, 5):
        box(k, (i * 0.075, -0.54, 0.08), (0.04, 0.1, 0.03), k.brass, 0.005)


def tide_chest(k):
    legs(k, (-0.35, 0.35), (-0.25, 0.25), 0.14)
    box(k, (0, 0.33, 0), (0.84, 0.46, 0.6), k.teal)
    for y in (0.23, 0.44):
        box(k, (0, y, 0.31), (0.76, 0.19, 0.05), k.cream)
        for x in (-0.22, 0.22):
            k.blob((x, y, 0.36), (0.04,) * 3, k.brass)
    box(k, (0, 0.57, 0), (0.92, 0.08, 0.67), k.plank)


def shore_rug(k):
    box(k, (0, 0.012, 0), (1.8, 0.02, 0.88), k.cream, 0.005)
    for i in range(-4, 5):
        box(k, (i * 0.2, 0.025, 0), (0.12, 0.01, 0.87), k.teal[i % 3], 0.002)
    for side in (-1, 1):
        for i in range(-6, 7):
            box(k, (side * 0.93, 0.013, i * 0.065), (0.09, 0.014, 0.036), k.plank[2], 0.003)


def model_boat(k):
    box(k, (0, 0.05, 0), (0.42, 0.1, 0.16), k.timber)
    box(k, (0, 0.11, 0), (0.56, 0.07, 0.2), k.teal)
    k.rod((0, 0.12, 0), (0, 0.64, 0), 0.016, k.brass)
    for side, h, mat in ((-1, 0.58, k.cream), (1, 0.49, k.red[0])):
        a, b, c = P(0.025 * side, 0.18, 0), P(0.25 * side, 0.18, 0), P(0.025 * side, h, 0)
        d = P(0.1 * side, 0.28, 0.06)
        k.solid([(a, b, c), (a, b, d), (b, c, d), (c, a, d)], mat)


def ships_wheel(k):
    def point(i, radius):
        angle = i * math.pi / 8
        return (math.cos(angle) * radius, math.sin(angle) * radius, 0.09)

    for i in range(16):
        k.rod(point(i, 0.31), point(i + 1, 0.31), 0.04, k.timber)
        if i % 2 == 0:
            k.rod(point(i, 0), point(i, 0.42), 0.024, k.plank)
            k.blob(point(i, 0.4), (0.04,) * 3, k.timber)
    k.rod((0, 0, 0), (0, 0, 0.17), 0.09, k.brass, 12)


def rose_seat(k):
    legs(k, (-0.79, 0.79), (-0.3, 0.3), 0.38, 0.1)
    box(k, (0, 0.38, 0), (1.84, 0.14, 0.85), k.tile)
    box(k, (0, 0.74, -0.34), (1.8, 0.72, 0.14), k.tile[2])
    for side in (-1, 1):
        box(k, (side * 0.86, 0.57, 0), (0.14, 0.35, 0.78), k.tile[1])
        box(k, (side * 0.39, 0.49, 0.06), (0.78, 0.16, 0.72), k.cream, 0.05)
        box(k, (side * 0.53, 0.77, -0.13), (0.4, 0.42, 0.2), k.bloom[0], 0.07, roll=side * 0.2)
        k.blob((side * 0.53, 0.77, -0.02), (0.045, 0.045, 0.02), k.cream)


def herb_steps(k):
    for row in range(2):
        z, h = 0.21 - row * 0.43, 0.26 + row * 0.43
        legs(k, (-0.39, 0.39), (z - 0.15, z + 0.15), h)
        box(k, (0, h, z), (0.93, 0.07, 0.42), k.plank)
        for x in (-0.22, 0.22):
            k.lathe((x, h + 0.035, z), [(0, 0.11), (0.21, 0.16)], k.clay)
            for i in (-1, 0, 1):
                k.blob((x + i * 0.1, h + 0.35, z), (0.09, 0.18 - abs(i) * 0.06, 0.1), k.leaf)


def bell_jar(k):
    k.lathe((0, 0, 0), [(0, 0.19), (0.06, 0.2), (0.09, 0.12)], k.tile[2])
    k.lathe((0, 0.09, 0), [(0, 0.12), (0.18, 0.18), (0.31, 0.09)], k.glass)
    for i in range(8):
        a = i * math.pi / 4
        k.blob((0.13 * math.cos(a), 0.16, 0.13 * math.sin(a)), (0.062, 0.1, 0.062), k.bloom[0])
    k.lathe((0, 0.4, 0), [(0, 0.13), (0.07, 0.04)], k.brass)
    k.blob((0, 0.49, 0), (0.04,) * 3, k.brass)


def wreath(k):
    for i in range(24):
        a = i * math.pi / 12
        x, y = 0.3 * math.cos(a), 0.3 * math.sin(a)
        k.blob((x, y, 0.09), (0.1, 0.1, 0.08), k.leaf)
        if i % 3 == 0:
            k.blob((x, y, 0.16), (0.075, 0.075, 0.06), k.bloom[i % 2])
            k.blob((x, y, 0.22), (0.025,) * 3, k.brass)


PIECES = (
    room,
    floor_planks,
    floor_tiles,
    walls_plaster,
    walls_sage,
    bed,
    sofa,
    table,
    chair,
    stool,
    shelf,
    dresser,
    stove,
    lamp,
    plant,
    rug,
    runner,
    armchair,
    side_table,
    mirror,
    table_lamp,
    lantern,
    fern,
    palm,
    round_rug,
    wardrobe,
    bookshelf,
    kitchen_counter,
    cabinet,
    chest,
    coat_rack,
    writing_desk,
    screen,
    bench,
    wall_shelf,
    craft_table,
    lodge_bed, hearth, log_rack, pine_weave,
    tide_chest, shore_rug, model_boat, ships_wheel,
    rose_seat, herb_steps, bell_jar, wreath,
)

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
