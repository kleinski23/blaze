"""Build the pieces of a player's house from the same parts as the farm's buildings.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-house.py -- [name ...]

Writes assets/farm/house. A new style is one entry in WALLS, ROOFS, WINDOWS or DOORS here
and one line in `src/farm/house.rs`, then this script and render-build-icons.py. So is a floor,
in FLOORS. A door is its frame and, apart from it, the leaves that swing.

Each piece stands on its own middle; wall pieces run along x and face +z. Roof strips have
their ridge along z, and roof ends face +z. The sizes match `src/farm/house.rs`.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Matrix

buildings = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
Kit, P = buildings["Kit"], buildings["P"]
out = Path(__file__).resolve().parents[1] / "assets/farm/house"

# Walls stand a quarter taller than they were first drawn, to suit the farmer.
TALL = 1.25
CELL, WALL, EAVE, PITCH = 0.92, 1.7 * TALL, 0.24, 0.66
# How far up a window sits from where it is drawn.
LIFT = 0.3
DEPTHS = range(1, 7)
# Half the width of a doorway, and the height doors are drawn and then stretched to.
HOLE, DOOR = 0.29, 1.4
HEAD = DOOR * TALL


def paints(k, *colors, name="Tone"):
    return [buildings["material"](f"{name} {c}", c) for c in colors]


def bricks(k):
    return paints(k, "B0603F", "9E5236", "BD7049", name="Brick")


def sandstone(k):
    return paints(k, "DBB281", "D0A674", "E4C094", name="Sandstone")


def bluestone(k):
    return paints(k, "798399", "6C768C", "8690A6", name="Bluestone")


def pane(k):
    """Glass clear enough to see into the room."""
    mat = buildings["material"]("House glass", "BFE6DC", 0.15)
    mat.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.14
    mat.surface_render_method = "BLENDED"
    return mat


def sheet(k, corners, mat):
    """One flat face, so glass is a single layer."""
    k.c.face([P(*c) for c in corners], mat)


def upright(k, x0, x1, y0, y1, mat, z=0.0):
    if isinstance(k, Pierced) and y0 < HEAD and x0 < HOLE and x1 > -HOLE:
        for a, b in outside(x0, x1):
            sheet(k, [(a, y0, z), (b, y0, z), (b, y1, z), (a, y1, z)], mat)
        sheet(k, [(-HOLE, HEAD, z), (HOLE, HEAD, z), (HOLE, y1, z), (-HOLE, y1, z)], mat)
        return
    sheet(k, [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], mat)


def outside(lo, hi):
    """What is left of a run from `lo` to `hi` either side of a doorway."""
    return [(a, b) for a, b in ((lo, min(hi, -HOLE)), (max(lo, HOLE), hi)) if b - a > 0.015]


class Pierced(Kit):
    """A kit whose work stops at the edges of a doorway."""

    def block(self, at, size, mats, bevel=0.025, roll=0.0, yaw=0.0, pitch=0.0):
        (x, y, z), (w, h, d) = at, size
        low, high = y - h / 2, y + h / 2
        if x + w / 2 <= -HOLE or x - w / 2 >= HOLE or low >= HEAD:
            super().block(at, size, mats, bevel, roll, yaw, pitch)
            return
        if roll:
            return
        mat = self.pick(mats)
        for a, b in outside(x - w / 2, x + w / 2):
            super().block(((a + b) / 2, y, z), (b - a, h, d), mat, bevel)
        if high - HEAD > 0.015:
            a, b = max(x - w / 2, -HOLE), min(x + w / 2, HOLE)
            super().block(((a + b) / 2, (HEAD + high) / 2, z), (b - a, high - HEAD, d), mat, bevel)

    def rod(self, a, b, radius, mats, sides=7, end=None):
        if a[1] >= HEAD:
            super().rod(a, b, radius, mats, sides, end)
            return
        mat = self.pick(mats)
        for lo, hi in outside(a[0], b[0]):
            super().rod((lo, a[1], a[2]), (hi, b[1], b[2]), radius, mat, sides, end)


def stones(k, height=0.2):
    """River stones along both faces of a wall."""
    for z in (-0.07, 0.07):
        for i in range(3):
            tall = height * k.rng.uniform(0.75, 1.1)
            k.block(((i - 1) * CELL / 3, tall / 2, z), (CELL / 3 * 0.96, tall, 0.1), k.stone, 0.05)


def masonry(k, y0, y1, half, z=0.0, depth=0.12, narrow=None, mats=None, course=0.19, long=0.3):
    """Staggered courses of stone or brick from `y0` to `y1`; `narrow` gives the half width
    at a height."""
    mats = mats or k.stone
    rows = max(1, round((y1 - y0) / course))
    tall = (y1 - y0) / rows
    for row in range(rows):
        y = y0 + (row + 0.5) * tall
        wide = half if narrow is None else narrow(y)
        step = wide * 2 / max(1, round(wide * 2 / long))
        shift = row % 2 / 2
        count = round(wide * 2 / step)
        for i in range(count + row % 2):
            lo, hi = max(-wide, -wide + (i - shift) * step), min(wide, -wide + (i + 1 - shift) * step)
            tone = mats if hi - lo > step * 0.75 else mats[row // 2 % len(mats)]
            k.block(((lo + hi) / 2, y, z), ((hi - lo) * 0.95, tall * 0.9, depth), tone,
                    min(0.035, tall * 0.2))


def boards(k, y0, y1, half, narrow=None):
    """Horizontal cedar boards on both faces."""
    rows = max(1, round((y1 - y0) / 0.21))
    tall = (y1 - y0) / rows
    for row in range(rows):
        y = y0 + (row + 0.5) * tall
        wide = half if narrow is None else narrow(y)
        k.block((0, y, 0), (wide * 2, tall * 0.93, 0.12), k.timber[row % len(k.timber)], 0.022)


def logs(k, y0, y1, half, narrow=None):
    rows = max(1, round((y1 - y0) / 0.15))
    tall = (y1 - y0) / rows
    for row in range(rows):
        y = y0 + (row + 0.5) * tall
        wide = half if narrow is None else narrow(y)
        k.rod((-wide, y, 0), (wide, y, 0), min(0.076, tall * 0.55), k.timber[row % 3], 9)


# ---- walls: each gives its body up to `top`, and its infill under a gable


def plaster_body(k, top):
    k.block((0, top / 2, 0), (CELL, top, 0.11), k.plaster[0], 0.012)


def half_timber_body(k, top):
    plaster_body(k, top)
    if top < WALL:
        return
    k.block((0, 0.72 * TALL, 0), (CELL, 0.09, 0.14), k.timber, 0.02)
    for side in (-1, 1):
        k.block((side * 0.2, 1.17 * TALL, 0), (0.08, 0.98 * TALL, 0.135), k.timber, 0.018,
                roll=side * 0.42)
    k.block((0, 0.44 * TALL, 0), (0.08, 0.52 * TALL, 0.135), k.timber, 0.018)


def timber_body(k, top):
    k.block((0, top / 2, 0), (CELL, top, 0.08), k.timber[1], 0.008)
    boards(k, 0, top, CELL / 2)


def log_body(k, top):
    k.block((0, top / 2, 0), (CELL, top, 0.07), k.timber[1], 0.008)
    logs(k, 0, top, CELL / 2)


def painted_body(k, top):
    """Upright teal boards with cream battens."""
    k.block((0, top / 2, 0), (CELL, top, 0.09), k.teal[1], 0.008)
    for i in range(5):
        k.block(((i - 2) * CELL / 5, top / 2, 0), (CELL / 5 - 0.022, top, 0.115), k.teal, 0.012)


def laid(mats, course=0.19, long=0.3):
    """A wall of blocks in `mats(k)`."""

    def build(k, top):
        tones = mats(k)
        k.block((0, top / 2, 0), (CELL, top, 0.07), tones[1], 0.008)
        masonry(k, 0, top, CELL / 2, mats=tones, course=course, long=long)

    return build


def glass_body(k, top):
    """A brick sill with framed panes above."""
    sill = min(top, 0.3)
    k.block((0, sill / 2, 0), (CELL, sill, 0.07), bricks(k)[1], 0.008)
    masonry(k, 0, sill, CELL / 2, mats=bricks(k), course=0.1, long=0.3)
    if top <= sill:
        return
    upright(k, -CELL / 2, CELL / 2, sill, top, pane(k))
    for x in (-CELL / 2 + 0.025, CELL / 2 - 0.025):
        k.block((x, (sill + top) / 2, 0), (0.04, top - sill, 0.08), k.teal, 0.01)
    for y in (sill + 0.025, sill + (top - sill) * 0.66):
        k.block((0, y, 0), (CELL, 0.04, 0.08), k.teal, 0.01)


def plain(mats):
    return lambda k, half, top, narrow: k.gable_wall(0, half, WALL, top, 0.0, mats(k), 0.11)


def faced(mats, face):
    """A gable of `mats` behind, dressed by `face`."""

    def build(k, half, top, narrow):
        k.gable_wall(0, half, WALL, top, 0.0, mats(k), 0.08)
        face(k, half, top, narrow)

    return build


def coursed(mats, course=0.19):
    return faced(lambda k: mats(k)[1], lambda k, half, top, narrow: masonry(
        k, WALL, top - 0.1, half, narrow=narrow, mats=mats(k), course=course))


def braced(k, half, top, narrow):
    k.block((0, (WALL + top) / 2 - 0.05, 0), (0.1, top - WALL - 0.1, 0.15), k.timber, 0.02)


def battens(k, half, top, narrow):
    count = max(1, round(half * 2 / 0.19))
    for i in range(count):
        x = -half + (i + 0.5) * half * 2 / count
        high = (top - WALL) * (1 - abs(x) / half)
        k.block((x, WALL + high / 2, 0), (half * 2 / count - 0.03, high, 0.11), k.teal, 0.01)


def glazed_gable(k, half, top, narrow):
    sheet(k, [(-half, WALL, 0), (half, WALL, 0), (0, top, 0)], pane(k))
    for i in range(1, round(half * 2 / 0.46)):
        x = -half + i * 0.46
        high = (top - WALL) * (1 - abs(x) / half)
        k.block((x, WALL + high / 2, 0), (0.04, high, 0.06), k.teal, 0.01)


# name -> (body, gable)
WALLS = {
    "plaster": (plaster_body, plain(lambda k: k.plaster)),
    "halftimber": (half_timber_body, faced(lambda k: k.plaster[0], braced)),
    "timber": (timber_body, faced(lambda k: k.timber[1], lambda k, half, top, narrow: boards(
        k, WALL, top - 0.1, half, narrow))),
    "log": (log_body, faced(lambda k: k.timber[1], lambda k, half, top, narrow: logs(
        k, WALL, top - 0.1, half, narrow))),
    "painted": (painted_body, faced(lambda k: k.teal[1], battens)),
    "stone": (laid(lambda k: k.stone), coursed(lambda k: k.stone)),
    "brick": (laid(bricks, 0.12, 0.26), coursed(bricks, 0.12)),
    "sandstone": (laid(sandstone, 0.21, 0.36), coursed(sandstone, 0.21)),
    "bluestone": (laid(bluestone), coursed(bluestone)),
    "glass": (glass_body, glazed_gable),
}


def trim(style):
    """What caps a wall and marks its corners."""
    return lambda k: {"glass": k.teal, "painted": k.cream, "sandstone": k.cream}.get(style, k.timber)


def beam(k, style):
    k.block((0, WALL - 0.055, 0), (CELL, 0.14, 0.17), trim(style)(k), 0.035)


def wall(k, style):
    WALLS[style][0](k, WALL)
    if style != "glass":
        stones(k)
    beam(k, style)


def doorbase(k, style):
    """A wall with no stones at its foot, for a door to stand in."""
    WALLS[style][0](k, WALL)
    beam(k, style)


def post(k, style):
    blocks = {"stone": lambda: k.stone, "sandstone": lambda: sandstone(k),
              "bluestone": lambda: bluestone(k)}.get(style)
    if blocks:
        mats = blocks()
        for i in range(6):
            high = (WALL + 0.02) / 6
            k.block((0, (i + 0.5) * high, 0), (0.2 + i % 2 * 0.03, high * 0.94,
                                               0.2 + (i + 1) % 2 * 0.03), mats, 0.045)
        return
    thick = 0.11 if style == "glass" else 0.18
    k.block((0, WALL / 2 + 0.01, 0), (thick, WALL + 0.02, thick), trim(style)(k), 0.03)
    k.block((0, 0.14, 0), (thick + 0.07, 0.28, thick + 0.07),
            bricks(k) if style in ("glass", "brick") else k.stone, 0.07)


def stub(k, style):
    """What is left of a wall cut away to see indoors."""
    WALLS[style][0](k, 0.22)
    if style != "glass":
        stones(k, 0.18)
    k.block((0, 0.25, 0), (CELL, 0.06, 0.16), k.timber, 0.02)


def stub_post(k):
    k.block((0, 0.15, 0), (0.19, 0.3, 0.19), k.timber, 0.04)


def strips(k, mats):
    for i in range(5):
        k.block(((i - 2) * CELL / 5, 0.03, 0), (CELL / 5 - 0.012, 0.06, CELL - 0.006), mats, 0.012)


def plank_floor(k):
    strips(k, k.plank)


def walnut_floor(k):
    strips(k, paints(k, "6E4630", "5F3B28", "7C5138", name="Walnut"))


def flagstone_floor(k):
    k.block((0, 0.015, 0), (CELL, 0.03, CELL), k.stone[1], 0.004)
    for x, z, w, d in ((-0.22, -0.23, 0.46, 0.44), (0.25, -0.25, 0.4, 0.4), (-0.25, 0.23, 0.4, 0.42),
                       (0.22, 0.2, 0.46, 0.48)):
        k.block((x, 0.04, z), (w - 0.035, 0.05, d - 0.035), k.stone, 0.022)


def brick_floor(k):
    k.block((0, 0.015, 0), (CELL, 0.03, CELL), k.plaster[0], 0.004)
    mats = bricks(k)
    for row in range(4):
        for col in range(2):
            along, across = (col - 0.5) * CELL / 2, (row - 1.5) * CELL / 4
            k.block((along + (row % 2 - 0.5) * 0.02, 0.04, across),
                    (CELL / 2 - 0.025, 0.05, CELL / 4 - 0.022), mats, 0.012)


def tile_floor(k):
    k.block((0, 0.015, 0), (CELL, 0.03, CELL), k.plaster[0], 0.004)
    for row in range(4):
        for col in range(4):
            tone = k.cream if (row + col) % 2 else k.teal[1]
            k.block(((col - 1.5) * CELL / 4, 0.04, (row - 1.5) * CELL / 4),
                    (CELL / 4 - 0.012, 0.05, CELL / 4 - 0.012), tone, 0.01)


FLOORS = {"plank": plank_floor, "walnut": walnut_floor, "flagstone": flagstone_floor,
          "brick": brick_floor, "tile": tile_floor}


# ---- stairs: two squares long, rising one storey towards +z, in the material of a floor

TREADS = 11
STAIR_MATS = {
    "plank": lambda k: k.plank,
    "walnut": lambda k: paints(k, "6E4630", "5F3B28", "7C5138", name="Walnut"),
    "flagstone": lambda k: k.stone,
    "brick": bricks,
    "tile": lambda k: k.teal,
}


def stairs(mats):
    def build(k):
        m = mats(k)
        run = 2 * CELL / TREADS
        for i in range(TREADS):
            top = 0.06 + (i + 1) * WALL / TREADS
            k.block((0, top / 2, -CELL + (i + 0.5) * run), (CELL - 0.02, top, run - 0.004), m, 0.012)
    return build


def walnut(k):
    return paints(k, "6E4630", "5F3B28", "7C5138", name="Walnut")


def flight():
    """Each tread: the height of its top, and the middle of it along the flight."""
    run = 2 * CELL / TREADS
    return [(0.06 + (i + 1) * WALL / TREADS, -CELL + (i + 0.5) * run) for i in range(TREADS)], run


def rail(k, x, height, mats, thick, start=0, end=TREADS - 1):
    steps, run = flight()
    (y0, z0), (y1, z1) = steps[start], steps[end]
    k.path([(x, y0 + height, z0), (x, (y0 + y1) / 2 + height, (z0 + z1) / 2), (x, y1 + height, z1)], [thick] * 3, mats, 10)


def newel(k, x, y, z, tall, mats, cap):
    k.block((x, y + tall / 2, z), (0.085, tall, 0.085), mats, 0.016)
    k.block((x, y + tall * 0.42, z), (0.1, 0.05, 0.1), mats, 0.014)
    k.block((x, y + tall + 0.012, z), (0.115, 0.03, 0.115), mats, 0.012)
    k.blob((x, y + tall + 0.065, z), (0.05,) * 3, cap, 2, 0)


def closed(k, wood, risers, half=CELL - 0.02):
    """Treads with a nosing over painted risers, between two strings."""
    steps, run = flight()
    for top, z in steps:
        k.block((0, (top - 0.045) / 2, z), (half - 0.05, top - 0.045, run), risers, 0.004)
        k.block((0, top - 0.0225, z - 0.012), (half, 0.045, run + 0.03), wood[0], 0.014)
    # The tall back is framed and panelled.
    back = CELL + 0.004
    for y in (0.07, WALL * 0.5, WALL - 0.06):
        k.block((0, y, back), (half - 0.05, 0.11, 0.024), wood, 0.008)
    for x in (-half / 2 + 0.07, 0.0, half / 2 - 0.07):
        k.block((x, WALL / 2, back - 0.002), (0.09, WALL - 0.1, 0.024), wood, 0.008)


def banister_stairs(k):
    wood, white = walnut(k), paints(k, "EFE2C6", "E6D7B8", name="Riser")
    closed(k, wood, white)
    steps, run = flight()
    for x in (-0.4, 0.4):
        for i, (top, z) in enumerate(steps):
            for dz in (-run / 4, run / 4):
                foot, head = top, top + 0.72 + dz * WALL / (2 * CELL)
                k.path([(x, foot, z + dz), (x, foot + 0.1, z + dz), (x, foot + 0.2, z + dz), (x, foot + 0.42, z + dz), (x, head, z + dz)],
                       [0.014, 0.022, 0.012, 0.02, 0.012], white, 8)
        rail(k, x, 0.74, wood[2], 0.034)
        newel(k, x, 0.0, steps[0][1] - 0.02, 1.02, wood, wood[2])
        newel(k, x, steps[-1][0], steps[-1][1] + 0.03, 0.82, wood, wood[2])


def runner_stairs(k):
    """Oak, a striped seventies carpet held by brass rods, and ironwork at the sides."""
    oak = paints(k, "B07B4C", "A46F42", "BD8A59", name="Oak")
    stripes = [buildings["material"](f"Stair carpet {c}", c) for c in ("5A3626", "C4622D", "D9A036", "EFE2C6", "D9A036", "C4622D", "5A3626")]
    iron = paints(k, "2F3133", name="Stair iron")
    closed(k, oak, oak[1])
    steps, run = flight()
    wide = 0.56 / len(stripes)
    for i, (top, z) in enumerate(steps):
        below = steps[i - 1][0] if i else 0.02
        front = z - 0.012 - (run + 0.03) / 2
        for n, mat in enumerate(stripes):
            x = (n - 3) * wide
            k.block((x, top + 0.006, z - 0.004), (wide, 0.016, run + 0.03), mat, 0.002)
            k.block((x, (top + below) / 2 + 0.006, front - 0.004), (wide, top - below + 0.012, 0.016), mat, 0.002)
        k.rod((-0.31, below + 0.022, front - 0.016), (0.31, below + 0.022, front - 0.016), 0.008, k.brass, 8)
        for x in (-0.31, 0.31):
            k.blob((x, below + 0.022, front - 0.016), (0.015,) * 3, k.brass, 1, 0)
    for x in (-0.4, 0.4):
        for i, (top, z) in enumerate(steps):
            k.rod((x, top, z), (x, top + 0.74, z), 0.011, iron, 8)
            # A scroll on every other bar, a brass collar on the rest.
            if i % 2:
                k.blob((x, top + 0.4, z), (0.024, 0.034, 0.024), k.brass, 2, 0)
            else:
                for way in (-1, 1):
                    curl = [(x, top + 0.4 + way * 0.13 * math.cos(a * 0.5), z + way * 0.05 * math.sin(a)) for a in (math.pi * 2 * n / 12 for n in range(13))]
                    k.path(curl, [0.007] * 13, iron, 6)
        rail(k, x, 0.75, oak[0], 0.03)
        for top, z in (steps[0], steps[-1]):
            k.rod((x, top - 0.04, z), (x, top + 0.8, z), 0.024, iron, 12)
            k.blob((x, top + 0.84, z), (0.045,) * 3, k.brass, 3, 0)


def floating_stairs(k):
    """Thick walnut treads on one steel beam, with nothing between them."""
    wood, steel = walnut(k), paints(k, "2B2D30", name="Stair steel")
    steps, run = flight()
    for i, (top, z) in enumerate(steps):
        k.block((0, top - 0.035, z), (CELL - 0.06, 0.07, run + 0.05), wood[i % 3], 0.02)
        k.block((0, top - 0.1, z), (0.2, 0.07, 0.1), steel, 0.008)
    (y0, z0), (y1, z1) = steps[0], steps[-1]
    lean = math.atan2(y1 - y0, z1 - z0)
    long = math.hypot(y1 - y0, z1 - z0) + 0.16
    k.block((0, (y0 + y1) / 2 - 0.2, (z0 + z1) / 2), (0.1, 0.16, long), steel, 0.012, pitch=-lean)
    k.block((0, 0.02, z0), (0.3, 0.04, 0.24), steel, 0.01)
    x = -0.4
    for i, (top, z) in enumerate(steps):
        if i % 2 == 0:
            k.rod((x, top - 0.05, z), (x, top + 0.78, z), 0.013, steel, 10)
    for height in (0.2, 0.36, 0.52):
        rail(k, x, height, steel, 0.007)
    rail(k, x, 0.79, wood[2], 0.028)


# ---- windows, set on a wall; the back pane is what shows indoors


def back(k, width, height, y=1.0):
    k.block((0, y, -0.065), (width, height, 0.02), k.glass, 0.005)
    for u, v, w, h in ((0, height / 2 + 0.035, width + 0.16, 0.08),
                       (0, -height / 2 - 0.035, width + 0.18, 0.09),
                       (-width / 2 - 0.035, 0, 0.07, height), (width / 2 + 0.035, 0, 0.07, height),
                       (0, 0, 0.035, height), (0, 0, width, 0.035)):
        k.block((u, y + v, -0.085), (w, h, 0.05), k.cream, 0.014)


def cottage_window(k):
    k.window(0, 1.0, 0.05, 0.3, 0.55)
    back(k, 0.3, 0.55)


def arched_window(k):
    r, spring = 0.19, 1.12
    k.block((0, 0.96, 0.05), (r * 2, 0.34, 0.07), k.glass, 0.005)
    k.rod((0, spring, 0.015), (0, spring, 0.083), r, k.glass, 24)
    for side in (-1, 1):
        k.block((side * (r + 0.035), 0.96, 0.075), (0.08, 0.34, 0.09), k.cream, 0.02)
    for i in range(7):
        a = math.pi * (i + 0.5) / 7
        k.block(((r + 0.035) * math.cos(a), spring + (r + 0.035) * math.sin(a), 0.075),
                (0.08, math.pi * (r + 0.035) / 7 * 1.04, 0.09), k.cream, 0.02, roll=a)
    k.block((0, 0.75, 0.09), (r * 2 + 0.22, 0.09, 0.14), k.stone, 0.03)
    k.block((0, 1.06, 0.095), (0.035, 0.5, 0.03), k.cream, 0.008)
    k.block((0, spring, 0.095), (r * 2, 0.035, 0.03), k.cream, 0.008)
    back(k, r * 2, 0.5, 1.02)


def round_window(k):
    y, r = 1.08, 0.23
    k.rod((0, y, 0.015), (0, y, 0.085), r, k.glass, 24)
    for i in range(14):
        a = math.tau * i / 14
        k.block(((r + 0.02) * math.cos(a), y + (r + 0.02) * math.sin(a), 0.08),
                (0.09, math.tau * r / 14 * 1.15, 0.1), k.timber, 0.022, roll=a)
    for w, h in ((r * 2, 0.04), (0.04, r * 2)):
        k.block((0, y, 0.095), (w, h, 0.03), k.cream, 0.008)
    k.rod((0, y, -0.085), (0, y, -0.015), r, k.glass, 24)
    k.block((0, y, -0.095), (r * 2, 0.035, 0.03), k.cream, 0.008)


def wide_window(k):
    k.window(0, 1.0, 0.05, 0.6, 0.62, shutters=False, box=False)
    for x in (-0.15, 0.15):
        k.block((x, 1.0, 0.095), (0.035, 0.62, 0.05), k.cream, 0.008)
    k.block((0, 0.6, 0.1), (0.78, 0.08, 0.14), k.plank, 0.025)
    back(k, 0.6, 0.62)


WINDOWS = {"cottage": cottage_window, "arched": arched_window, "round": round_window,
           "wide": wide_window}


# ---- doors, set in a wall's doorbase: a frame, and the leaves hung in it


def framed(k):
    """Timber jambs, lintel and doorstep."""
    for side in (-1, 1):
        k.block((side * 0.34, DOOR / 2, 0), (0.1, DOOR, 0.22), k.timber, 0.025)
    k.block((0, DOOR + 0.04, 0), (0.8, 0.1, 0.24), k.timber, 0.03)
    k.block((0, 0.03, 0.06), (0.86, 0.06, 0.26), k.stone, 0.025)


def arched_frame(k):
    """A ring of stones round a round head."""
    r, spring = HOLE, DOOR - HOLE
    for i in range(4):
        y = (i + 0.5) * spring / 4
        for side in (-1, 1):
            k.block((side * (r + 0.08), y, 0), (0.17, spring / 4 * 0.94, 0.19), k.stone, 0.04)
    for i in range(7):
        a = math.pi * (i + 0.5) / 7
        k.block(((r + 0.08) * math.cos(a), spring + (r + 0.08) * math.sin(a), 0),
                (0.17, math.pi * (r + 0.08) / 7 * 0.96, 0.19), k.stone, 0.04, roll=a)
    for side in (-1, 1):
        k.block((side * 0.245, DOOR - 0.055, 0), (0.09, 0.11, 0.17), k.stone, 0.025)
    k.block((0, 0.03, 0.06), (0.94, 0.06, 0.24), k.stone, 0.025)


def porch_frame(k):
    framed(k)
    for row in range(2):
        for i in range(6):
            k.block(((i - 2.5) * 0.14, 1.66 - row * 0.07, 0.14 + row * 0.13),
                    (0.135, 0.05, 0.17), k.red, 0.012, pitch=0.45)


def arched_leaf(k):
    r, spring = HOLE - 0.01, DOOR - HOLE
    for i in range(4):
        u = -r + (i + 0.5) * r / 2
        top = spring + math.sqrt(max(0.0, r * r - u * u))
        k.block((u, (0.07 + top) / 2, 0), (r / 2 * 0.95, top - 0.07, 0.08), k.teal, 0.016)
    for y in (0.36, 1.0):
        for z in (-0.05, 0.05):
            k.block((-0.09, y, z), (0.34, 0.065, 0.025), k.iron, 0.008)
    for z in (-0.06, 0.06):
        k.blob((0.17, 0.72, z), (0.045, 0.045, 0.035), k.brass)


def plank_leaf(k):
    for i in range(4):
        k.block(((i - 1.5) * 0.141, 0.72, 0), (0.134, 1.3, 0.08), k.plank, 0.014)
    for y in (0.36, 1.1):
        for z in (-0.05, 0.05):
            k.block((-0.09, y, z), (0.34, 0.07, 0.025), k.iron, 0.008)
    for z in (-0.06, 0.06):
        k.blob((0.18, 0.72, z), (0.045, 0.045, 0.035), k.brass)


def glazed_leaf(k):
    for x in (-0.245, 0.245):
        k.block((x, 0.72, 0), (0.08, 1.3, 0.08), k.cream, 0.018)
    k.block((0, 0.32, 0), (0.42, 0.5, 0.06), k.teal, 0.016)
    k.block((0, 1.33, 0), (0.42, 0.08, 0.08), k.cream, 0.016)
    k.block((0, 0.6, 0), (0.42, 0.08, 0.08), k.cream, 0.016)
    upright(k, -0.21, 0.21, 0.64, 1.29, pane(k))
    for w, h in ((0.035, 0.66), (0.42, 0.035)):
        k.block((0, 0.965, 0), (w, h, 0.05), k.cream, 0.008)
    for z in (-0.05, 0.05):
        k.blob((0.17, 0.62, z), (0.04, 0.04, 0.03), k.brass)


def double_leaf(side):
    def build(k):
        k.block((side * 0.142, 0.73, 0), (0.276, 1.32, 0.08), k.red[0], 0.02)
        for z in (-0.045, 0.045):
            for y in (0.42, 1.04):
                k.block((side * 0.142, y, z), (0.18, 0.42 if y < 1 else 0.5, 0.025), k.red, 0.012)
            k.blob((side * 0.05, 0.75, z * 1.4), (0.035, 0.035, 0.03), k.brass)

    return build


# name -> (frame, leaf hung on the left, leaf hung on the right)
DOORS = {"plank": (porch_frame, plank_leaf, None), "glazed": (framed, glazed_leaf, None),
         "arched": (arched_frame, arched_leaf, None),
         "double": (framed, double_leaf(-1), double_leaf(1))}


# ---- roofs


def measures(depth):
    half = depth * CELL / 2 + EAVE
    eave, ridge = WALL - EAVE * PITCH, WALL + depth * CELL / 2 * PITCH
    rise, length = ridge - eave, math.hypot(half, ridge - eave)
    return half, eave, ridge, length, math.atan2(rise, half)


def shingles(*colors, name, width=0.31, thick=0.075):
    return (lambda k: paints(k, *colors, name=name), width, thick)


# name -> (tones, shingle width, shingle thickness); glass has no shingles
ROOFS = {
    "red": (lambda k: k.red, 0.31, 0.075),
    "green": (lambda k: k.tile, 0.31, 0.075),
    "slate": shingles("56606E", "49525F", "636E7B", name="Slate"),
    "thatch": shingles("C9A253", "B8903F", "D7B267", "A98438", name="Thatch", width=0.19,
                       thick=0.13),
    "clay": shingles("C97A45", "B8693A", "D68B52", name="Clay", width=0.21, thick=0.11),
    "glass": None,
}


def tones(k, colour):
    return ROOFS[colour][0](k) if ROOFS[colour] else k.teal


def course(k, colour, row, z0, z1, place):
    """One row of staggered shingles from z0 to z1; `place` sets each one down."""
    mats, width, thick = tones(k, colour), ROOFS[colour][1], ROOFS[colour][2]
    count = max(1, round((z1 - z0) / width))
    step, shift = (z1 - z0) / count, row % 2 / 2
    # The half shingles of a staggered row share a tone, so two squares join as one.
    halves = mats[row // 2 % len(mats)]
    for i in range(count + row % 2):
        lo, hi = max(z0, z0 + (i - shift) * step), min(z1, z0 + (i + 1 - shift) * step)
        if hi - lo < 0.02:
            continue
        whole = hi - lo > step * 0.75
        tall = thick * (k.rng.uniform(0.85, 1.2) if whole else 1.0)
        place((lo + hi) / 2, (hi - lo) * 0.95, tall, mats if whole else halves)


def slopes(k, colour, depth, z0, z1):
    """Both slopes over `depth` squares, from z0 to z1 along the ridge."""
    half, eave, ridge, length, angle = measures(depth)
    rows = max(5, round(length / 0.27))
    for side in (-1, 1):
        k.block((side * half / 2, (eave + ridge) / 2 - 0.05, (z0 + z1) / 2),
                (length, 0.08, z1 - z0), k.timber[1], 0.008, roll=-side * angle)
        for row in range(rows):
            t = (row + 0.5) / rows
            course(k, colour, row, z0, z1, lambda z, wide, tall, mat: k.block(
                (side * half * (1 - t), eave + (ridge - eave) * t + 0.035, z),
                (length / rows * 1.28, tall, wide), mat, 0.028, roll=-side * (angle - 0.07)))


def glazing(k, depth, z0, z1, rafters):
    """Both slopes in panes on teal bars; `rafters` are the z of the sloping ones."""
    half, eave, ridge, length, angle = measures(depth)
    for side in (-1, 1):
        sheet(k, [(side * half, eave, z0), (side * half, eave, z1), (0, ridge, z1),
                  (0, ridge, z0)], pane(k))
        for z in rafters:
            k.block((side * half / 2, (eave + ridge) / 2 + 0.01, z), (length, 0.045, 0.04),
                    k.teal, 0.01, roll=-side * angle)
        k.block((side * half, eave, (z0 + z1) / 2), (0.07, 0.07, z1 - z0), k.teal, 0.012)


def ridge_beam(k, colour, depth, z0, z1, parts):
    ridge = measures(depth)[2]
    fat = 0.11 if ROOFS[colour] else 0.05
    step = (z1 - z0) / parts
    for i in range(parts):
        k.rod((0, ridge + 0.08, z0 + i * step), (0, ridge + 0.08, z0 + (i + 1) * step - 0.02),
              fat, tones(k, colour), 8, fat * 0.87)


def roof(k, colour, depth):
    """One square's length of a ridged roof."""
    if ROOFS[colour]:
        slopes(k, colour, depth, -CELL / 2, CELL / 2)
    else:
        glazing(k, depth, -CELL / 2, CELL / 2, (-CELL / 2, 0.0))
    ridge_beam(k, colour, depth, -CELL / 2, CELL / 2, 3)


def end(k, colour, depth):
    """One end of a gable roof: the overhang and its barge boards."""
    half, eave, ridge, length, angle = measures(depth)
    if ROOFS[colour]:
        slopes(k, colour, depth, 0.0, EAVE)
    else:
        glazing(k, depth, 0.0, EAVE, ())
    for side in (-1, 1):
        k.block((side * half / 2, (eave + ridge) / 2 - 0.02, EAVE), (length + 0.08, 0.14, 0.11),
                k.timber if ROOFS[colour] else k.teal, 0.035, roll=-side * angle)
    ridge_beam(k, colour, depth, 0.0, EAVE + 0.04, 1)
    k.blob((0, ridge + 0.2, EAVE), (0.09, 0.09, 0.09), k.brass)


def hip(k, colour, depth):
    """One end of a hip roof: the two sides drawing in and the slope that closes them."""
    half, eave, ridge, length, angle = measures(depth)
    inner = -depth * CELL / 2
    rows = max(5, round(length / 0.27))
    rise = ridge - eave
    for side in (-1, 1):
        under = [(side * half, eave - 0.03, inner), (side * half, eave - 0.03, EAVE),
                 (0, ridge - 0.03, inner)]
        sheet(k, under, k.timber[1] if ROOFS[colour] else pane(k))
    sheet(k, [(-half, eave - 0.03, EAVE), (half, eave - 0.03, EAVE), (0, ridge - 0.03, inner)],
          k.timber[1] if ROOFS[colour] else pane(k))
    if ROOFS[colour]:
        for row in range(rows):
            t = (row + 0.5) / rows
            y = eave + rise * t + 0.035
            for side in (-1, 1):
                course(k, colour, row, inner, EAVE - half * t, lambda z, wide, tall, mat: k.block(
                    (side * half * (1 - t), y, z), (length / rows * 1.28, tall, wide), mat,
                    0.028, roll=-side * (angle - 0.07)))
            course(k, colour, row, -half * (1 - t), half * (1 - t),
                   lambda x, wide, tall, mat: k.block(
                       (x, y, EAVE - half * t), (wide, tall, length / rows * 1.28), mat, 0.028,
                       pitch=angle - 0.07))
    for side in (-1, 1):
        k.rod((side * half, eave + 0.07, EAVE), (0, ridge + 0.08, inner),
              0.085 if ROOFS[colour] else 0.04, tones(k, colour), 8)
    k.block((0, eave - 0.02, EAVE), (half * 2, 0.08, 0.08),
            k.timber if ROOFS[colour] else k.teal, 0.02)
    k.blob((0, ridge + 0.2, inner), (0.09, 0.09, 0.09), k.brass)


def flat(k, colour):
    """One square of a flat roof."""
    if ROOFS[colour]:
        k.block((0, WALL + 0.05, 0), (CELL, 0.09, CELL), tones(k, colour)[0], 0.01)
        for i in range(3):
            k.block(((i - 1) * CELL / 3, WALL + 0.1, 0), (CELL / 3 - 0.05, 0.03, CELL - 0.05),
                    tones(k, colour), 0.01)
        return
    y = WALL + 0.06
    half = CELL / 2
    sheet(k, [(-half, y, -half), (half, y, -half), (half, y, half), (-half, y, half)], pane(k))
    for x, z, w, d in ((0, -half, CELL, 0.05), (0, 0, CELL, 0.035), (-half, 0, 0.05, CELL)):
        k.block((x, y, z), (w, 0.06, d), k.teal, 0.01)


def parapet(k, colour):
    """The low wall round a flat roof, capped in its covering."""
    if ROOFS[colour] is None:
        k.block((0, WALL + 0.09, 0), (CELL + 0.06, 0.12, 0.12), k.teal, 0.025)
        return
    k.block((0, WALL + 0.14, 0), (CELL + 0.08, 0.22, 0.15), k.plaster[0], 0.02)
    for i in range(3):
        k.block(((i - 1) * CELL / 3, WALL + 0.29, 0), (CELL / 3 - 0.012, 0.09, 0.23),
                tones(k, colour), 0.028)


def gable(k, style, depth):
    """The wall under one end of a gable roof."""
    half, top = depth * CELL / 2, measures(depth)[2] - 0.08

    def narrow(y):
        return half * max(0.08, (top - y) / (top - WALL))

    WALLS[style][1](k, half, top, narrow)
    k.block((0, WALL, 0.02), (depth * CELL + 0.12, 0.13, 0.17), trim(style)(k), 0.035)


def of(build, *given):
    return lambda k: build(k, *given)


PIECES = {"stub-post": stub_post}
PIECES |= {f"floor-{name}": build for name, build in FLOORS.items()}
PIECES |= {f"stairs-{name}": stairs(mats) for name, mats in STAIR_MATS.items()}
# The doorways are cut as the parts are laid, and a leaf is moved to turn on its hinge.
CUT, HUNG = set(), {}
for style in WALLS:
    for name, build in (("wall", wall), ("doorbase", doorbase), ("post", post), ("stub", stub)):
        PIECES[f"{style}-{name}"] = of(build, style)
    CUT.add(f"{style}-doorbase")
    PIECES |= {f"{style}-gable-{d}": of(gable, style, d) for d in DEPTHS}
PIECES |= {f"window-{name}": build for name, build in WINDOWS.items()}
for name, (frame, left, right) in DOORS.items():
    PIECES[f"door-{name}"] = frame
    for leaf, build, shift in ((f"leaf-{name}", left, HOLE), (f"leaf-{name}-r", right, -HOLE)):
        if build:
            PIECES[leaf], HUNG[leaf] = build, shift
for colour in ROOFS:
    PIECES |= {f"{colour}-flat": of(flat, colour), f"{colour}-parapet": of(parapet, colour)}
    for name, build in (("roof", roof), ("end", end), ("hip", hip)):
        PIECES |= {f"{colour}-{name}-{d}": of(build, colour, d) for d in DEPTHS}

# Last, so that the pieces before them stay as they were.
PIECES |= {"stairs-banister": banister_stairs, "stairs-runner": runner_stairs, "stairs-floating": floating_stairs}
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []

out.mkdir(parents=True, exist_ok=True)
for old in out.glob("*.glb"):
    if old.stem not in PIECES:
        old.unlink()
for seed, (name, build) in enumerate(PIECES.items()):
    if wanted and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = (Pierced if name in CUT else Kit)(seed + 101)
    build(kit)
    kit.c.build(name)
    bpy.ops.object.select_all(action="SELECT")
    bpy.context.view_layer.objects.active = bpy.data.objects[name]
    if len(bpy.context.selected_objects) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.data.transform(obj.matrix_world)
    obj.matrix_world.identity()
    if name.startswith(("door-", "leaf-")):
        obj.data.transform(Matrix.Scale(TALL, 4, (0.0, 0.0, 1.0)))
    lift = LIFT if name.startswith("window-") else 0.0
    obj.data.transform(Matrix.Translation((HUNG.get(name, 0.0), 0.0, lift)))
    bpy.ops.export_scene.gltf(filepath=str(out / (name + ".glb")), export_format="GLB")
