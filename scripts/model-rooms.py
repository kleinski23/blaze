"""Pieces that shape the farmhouse: dividers for the lines between tiles, and sunken floors.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-rooms.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`.

A divider is one tile long, runs along X and looks the same from either side. A stout post at each
end covers the joint with the next. The solid ones are cut low like the room's own near walls, so
that they never hide what is behind them.

A sunken floor goes into a hole that `src/farm/pit.rs` cuts to its footprint. Its steps come down
from the middle of the front.
"""
import math
import runpy
from pathlib import Path

den = runpy.run_path(str(Path(__file__).with_name("model-den.py")))
lounge = den["lounge"]
box, turned, export, material, glow = (lounge["retro"][n] for n in ("box", "turned", "export", "material", "glow"))
hoop = den["hoop"]
TAU = math.tau
LOW = 1.02
# As in `src/farm/pit.rs`.
DEPTH = 0.5


def paint(k):
    lounge["paint"](k)
    den["paint"](k)
    k.brick = [material(f"Hearth brick {i}", c, 0.9) for i, c in enumerate(("A3553C", "B46247", "8F4733", "BE7353", "9A4E3A"))]
    k.mortar = material("Mortar", "CBB89C", 0.95)
    k.wash = material("Limewash", "EADCC0", 0.95)
    k.breeze = [material(f"Breeze block {i}", c, 0.95) for i, c in enumerate(("E9DFC9", "DDD1B8", "F2EAD8"))]
    k.block_glass = []
    for i, c in enumerate(("BFE0D8", "A9D2CB", "D3EBE3")):
        glass = material(f"Glass block {i}", c, 0.12)
        glass.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.42
        glass.surface_render_method = "BLENDED"
        k.block_glass.append(glass)


def posts(k, tall, wood=None, thick=0.13):
    wood = wood or k.timber
    for x in (-0.5, 0.5):
        box(k, (x, tall / 2, 0), (thick, tall, thick), wood[0], 0.018)
        box(k, (x, 0.05, 0), (thick + 0.03, 0.1, thick + 0.03), wood[1], 0.014)
        box(k, (x, tall + 0.012, 0), (thick + 0.035, 0.035, thick + 0.035), wood[2], 0.014)


def low_wall(k, skin, thick=0.085):
    """The body between two posts, with a skirting and a rail along the top."""
    box(k, (0, LOW / 2 - 0.02, 0), (0.92, LOW - 0.06, thick), skin, 0.004)
    box(k, (0, 0.06, 0), (0.9, 0.12, thick + 0.028), k.timber[1], 0.01)
    box(k, (0, LOW - 0.03, 0), (0.94, 0.055, 0.15), k.timber[2], 0.02)


def plaster_wall(k):
    """1.02 tall: limewashed plaster between oak posts."""
    posts(k, LOW)
    low_wall(k, k.wash)


def panel_wall(k):
    """1.02 tall: seventies wood panelling."""
    posts(k, LOW)
    low_wall(k, k.timber[1], 0.06)
    tones = (k.plank[0], k.plank[2], k.plank[1], k.timber[2], k.plank[0], k.plank[1], k.plank[2])
    for i, wood in enumerate(tones):
        for z in (-0.04, 0.04):
            box(k, (-0.375 + i * 0.125, 0.545, z), (0.119, 0.84, 0.02), wood, 0.007)


def brick_wall(k):
    """1.02 tall: a brick half wall under a timber rail."""
    posts(k, LOW)
    box(k, (0, 0.47, 0), (0.9, 0.94, 0.08), k.mortar, 0.004)
    rows, high = 12, 0.94 / 12
    for r in range(rows):
        cuts = (-0.44, -0.22, 0.0, 0.22, 0.44) if r % 2 == 0 else (-0.44, -0.33, -0.11, 0.11, 0.33, 0.44)
        for n, (a, b) in enumerate(zip(cuts, cuts[1:])):
            box(k, ((a + b) / 2, (r + 0.5) * high, 0), (b - a - 0.012, high - 0.012, 0.106 + k.rng.uniform(-0.004, 0.004)), k.brick[k.rng.randrange(5)], 0.0115)
    box(k, (0, LOW - 0.03, 0), (0.94, 0.06, 0.16), k.timber[2], 0.022)


def glass_block_wall(k):
    """1.5 tall: glass blocks that let the light through."""
    tall = 1.52
    posts(k, tall)
    box(k, (0, 0.05, 0), (0.9, 0.1, 0.12), k.timber[1], 0.014)
    box(k, (0, tall - 0.03, 0), (0.92, 0.06, 0.13), k.timber[2], 0.02)
    cols, rows = 4, 6
    w, h = 0.87 / cols, 1.36 / rows
    for c in range(cols + 1):
        box(k, (-0.435 + c * w, 0.78, 0), (0.014, 1.36, 0.06), k.wash, 0.002)
    for r in range(rows + 1):
        box(k, (0, 0.1 + r * h, 0), (0.87, 0.014, 0.06), k.wash, 0.002)
    for c in range(cols):
        for r in range(rows):
            x, y = -0.435 + (c + 0.5) * w, 0.1 + (r + 0.5) * h
            box(k, (x, y, 0), (w - 0.016, h - 0.016, 0.09), k.block_glass[(c * 2 + r) % 3], 0.011)
            for z in (-0.047, 0.047):
                hoop(k, (x, y, z), w * 0.27, h * 0.27, 0.005, k.linen[2], sides=3, count=12)


def breeze_wall(k):
    """1.9 tall: pierced concrete blocks, each a ring in a square."""
    tall = 1.9
    posts(k, tall)
    box(k, (0, 0.045, 0), (0.9, 0.09, 0.12), k.breeze[1], 0.014)
    box(k, (0, tall - 0.03, 0), (0.92, 0.06, 0.13), k.timber[2], 0.02)
    size = 0.29
    for c in range(3):
        for r in range(6):
            x, y = (c - 1) * size, 0.09 + (r + 0.5) * size
            tone = k.breeze[(c + r) % 3]
            for way in (-1, 1):
                box(k, (x + way * (size / 2 - 0.012), y, 0), (0.024, size, 0.085), tone, 0.004)
                box(k, (x, y + way * (size / 2 - 0.012), 0), (size - 0.046, 0.024, 0.085), tone, 0.005)
            ring = [[k.at(x + math.cos(a) * q, y + math.sin(a) * q, z) for a in (TAU * n / 14 for n in range(15))]
                    for q, z in ((0.1, 0.035), (0.075, 0.035), (0.075, -0.035), (0.1, -0.035), (0.1, 0.035))]
            k.cloth(ring, tone)
            for n in range(4):
                a = math.pi / 4 + n * math.pi / 2
                box(k, (x + math.cos(a) * 0.135, y + math.sin(a) * 0.135, 0), (0.09, 0.024, 0.07), tone, 0.004, roll=a)


def slat_wall(k):
    """1.95 tall: walnut slats, seen through from one room to the next."""
    tall = 1.95
    posts(k, tall)
    box(k, (0, 0.05, 0), (0.9, 0.1, 0.1), k.timber[1], 0.014)
    box(k, (0, tall - 0.035, 0), (0.92, 0.07, 0.11), k.timber[2], 0.02)
    for i in range(7):
        box(k, (-0.375 + i * 0.125, 0.99, 0), (0.034, 1.8, 0.075), k.plank[i % 3], 0.01)
    box(k, (0, 1.0, 0), (0.88, 0.03, 0.03), k.timber[1], 0.006)


def spindle_rail(k):
    """0.86 tall: a turned balustrade, for the edge of a sunken floor."""
    posts(k, 0.84, thick=0.1)
    for x in (-0.5, 0.5):
        k.blob((x, 0.915, 0), (0.052,) * 3, k.timber[2], 3, 0)
    box(k, (0, 0.1, 0), (0.92, 0.045, 0.06), k.timber[1], 0.014)
    box(k, (0, 0.77, 0), (0.94, 0.055, 0.085), k.timber[2], 0.024)
    for i in range(6):
        k.lathe((-0.375 + i * 0.15, 0.12, 0), [(0, 0.018), (0.06, 0.018), (0.09, 0.028), (0.12, 0.014), (0.24, 0.03), (0.33, 0.034), (0.44, 0.014), (0.48, 0.027), (0.52, 0.016), (0.63, 0.016)], k.plank[i % 3], 16)


def doorway(k):
    """2.05 tall: a timber doorway to walk through."""
    for x in (-0.5, 0.5):
        box(k, (x, 0.98, 0), (0.14, 1.96, 0.14), k.timber[0], 0.02)
        box(k, (x, 0.08, 0), (0.18, 0.16, 0.18), k.timber[1], 0.02)
        box(k, (x - math.copysign(0.1, x), 1.8, 0), (0.24, 0.05, 0.07), k.timber[2], 0.012, roll=math.copysign(math.pi / 4, x) * -1)
    box(k, (0, 1.97, 0), (1.18, 0.13, 0.16), k.timber[0], 0.026)
    box(k, (0, 2.05, 0), (1.26, 0.045, 0.21), k.plank[1], 0.014)
    box(k, (0, 0.006, 0), (0.88, 0.014, 0.16), k.timber[1], 0.004)


def archway(k):
    """2.05 tall: a round plaster arch to walk through."""
    r, spring, top, deep = 0.4, 1.36, 2.0, 0.07
    n = 24
    arch = [(math.cos(math.pi * i / n) * -r, spring + math.sin(math.pi * i / n) * r) for i in range(n + 1)]
    outer = [(max(-0.5, min(0.5, x * 1.6)), top if 0 < i < n and abs(x) < r * 0.98 else spring + (top - spring) * (i not in (0, n))) for i, (x, _) in enumerate(arch)]
    for z in (deep, -deep):
        face = [[k.at(x, y, z) for x, y in arch], [k.at(x, y, z) for x, y in outer]]
        k.cloth(face if z < 0 else face[::-1], k.wash)
    k.cloth([[k.at(x, y, -deep) for x, y in arch], [k.at(x, y, deep) for x, y in arch]], k.linen[1])
    k.cloth([[k.at(x, y, deep) for x, y in arch], [k.at(x, y, -deep) for x, y in arch]], k.linen[1])
    for x in (-0.485, 0.485):
        box(k, (x, spring / 2, 0), (0.17, spring, deep * 2), k.wash, 0.01)
        box(k, (x, 0.07, 0), (0.19, 0.14, deep * 2 + 0.03), k.timber[1], 0.012)
        box(k, (x, spring, 0), (0.2, 0.05, deep * 2 + 0.03), k.timber[2], 0.014)
    for z in (-deep - 0.004, deep + 0.004):
        k.path([(x * 1.03, spring + (y - spring) * 1.03, z) for x, y in arch], [0.02] * (n + 1), k.red[0], 8)
    box(k, (0, top + 0.025, 0), (1.14, 0.06, deep * 2 + 0.05), k.timber[2], 0.018)


def bead_doorway(k):
    """2.05 tall: a doorway hung with a sunset in beads."""
    doorway(k)
    for i in range(12):
        x = -0.385 + i * 0.07
        foot = 0.5 + 0.55 * (1 - abs(x) / 0.4) ** 1.4
        k.rod((x, 1.9, 0), (x, foot, 0), 0.0035, k.rope, 3)
        count = int((1.86 - foot) / 0.082)
        for n in range(count + 1):
            y = 1.86 - n * 0.082
            far = math.hypot(x, y - 1.42)
            mat = k.mustard if far < 0.17 else k.orange if far < 0.28 else k.red[1] if far < 0.4 else k.brown if y > 1.42 else k.teal[0]
            k.lathe((x, y - 0.03, 0), [(0, 0.008), (0.03, 0.026), (0.06, 0.008)], mat, 6)


# ---------------------------------------------------------------------------
# Sunken floors.


def shag(k, x0, x1, z0, z1, y, tones, step=0.09):
    """Deep carpet: tufts that rise and fall, in close tones."""
    cols, rows = max(1, round((x1 - x0) / step)), max(1, round((z1 - z0) / step))
    height = [[y + (k.rng.uniform(0.0, 0.026) if 0 < i < rows and 0 < j < cols else 0.004) for j in range(cols + 1)] for i in range(rows + 1)]
    spots = [[k.at(x0 + (x1 - x0) * j / cols, height[i][j], z0 + (z1 - z0) * i / rows) for j in range(cols + 1)] for i in range(rows, -1, -1)]
    choice = [[k.rng.choice(tones) for _ in range(cols)] for _ in range(rows)]
    k.cloth(spots, lambda i, j: choice[i][j])


def step_span(wide):
    """How far either side of the middle the steps reach: one tile, or two in an even width."""
    return 0.5 if wide % 2 else 1.0


def hollow(k, wide, deep, tread, side):
    """The lined hole, a rim round it and two steps at the front."""
    w, d, reach = wide / 2, deep / 2, step_span(wide)
    t = 0.05
    for x in (-w + t / 2, w - t / 2):
        box(k, (x, -DEPTH / 2, 0), (t, DEPTH, deep), side, 0.004)
    for z in (-d + t / 2, d - t / 2):
        box(k, (0, -DEPTH / 2, z), (wide - 2 * t, DEPTH, t), side, 0.004)
    # The rim laps over the cut edge of the boards.
    for x in (-w + 0.02, w - 0.02):
        box(k, (x, 0.002, 0), (0.15, 0.036, deep + 0.11), k.timber[2], 0.014)
    box(k, (0, 0.002, -d + 0.02), (wide - 0.19, 0.036, 0.15), k.timber[2], 0.014)
    box(k, (0, 0.002, d - 0.02), (wide - 0.19, 0.036, 0.15), k.timber[2], 0.014)
    # A pale sill and a post at either side show the way in.
    box(k, (0, 0.016, d - 0.02), (reach * 2 - 0.1, 0.03, 0.17), k.plank[2], 0.012)
    for x in (-reach, reach):
        box(k, (x, 0.2, d - 0.02), (0.085, 0.4, 0.085), k.timber[0], 0.02)
        box(k, (x, 0.41, d - 0.02), (0.11, 0.03, 0.11), k.timber[2], 0.012)
        k.blob((x, 0.465, d - 0.02), (0.045,) * 3, k.brass, 3, 0)
    rise = DEPTH / 3
    for n in (1, 2):
        far = d - 0.06 - (n - 1) * 0.45
        near = d - 0.06 - n * 0.45
        y = -rise * n
        box(k, (0, (y - DEPTH) / 2, (far + near) / 2), (reach * 2 - 0.04, DEPTH + y, far - near), side, 0.008)
        tread(-reach + 0.02, reach - 0.02, near + 0.01, far, y + 0.004)
        k.path([(-reach + 0.03, y - 0.004, near + 0.002), (reach - 0.03, y - 0.004, near + 0.002)], [0.012] * 2, k.brass, 8)


def built_in(k, wide, deep, seat, back, piping, scatter):
    """A bench round three sides, its cushions a tile long, and pillows along it."""
    w, d = wide / 2, deep / 2
    floor, top = -DEPTH, -DEPTH + 0.36
    # Each run: where it starts, which way it goes, which way it looks, and its length.
    runs = [((-w + 1, -d), (1, 0), (0, 1), wide - 2), ((-w, -d + 1), (0, 1), (1, 0), deep - 1), ((w, -d + 1), (0, 1), (-1, 0), deep - 1)]
    for (x0, z0), along, look, long in runs:
        yaw = math.atan2(look[0], look[1])
        for n in range(long):
            mx, mz = x0 + along[0] * (n + 0.5) + look[0] * 0.5, z0 + along[1] * (n + 0.5) + look[1] * 0.5

            def one():
                box(k, (0, 0.09, -0.04), (1.0, 0.18, 0.82), k.timber[0], 0.006)
                box(k, (0, 0.17, 0.375), (1.0, 0.05, 0.03), k.timber[2], 0.008)
                k.cushion((0, 0.265, 0.03), (0.985, 0.21, 0.86), seat, 0.16, 0.45, piping)
                turned(k, (0, 0.52, -0.33), lambda: k.cushion((0, 0, 0), (0.97, 0.4, 0.22), back, 0.2, 0.5, piping), 0, 0.14)

            turned(k, (mx, floor, mz), one, yaw)
    for side in (-1, 1):
        def corner():
            box(k, (0, 0.09, 0), (1.0, 0.18, 1.0), k.timber[0], 0.006)
            k.cushion((side * -0.03, 0.265, 0.03), (0.93, 0.21, 0.93), seat, 0.16, 0.45, piping)
            turned(k, (side * -0.02, 0.52, -0.33), lambda: k.cushion((0, 0, 0), (0.93, 0.4, 0.22), back, 0.2, 0.5, piping), 0, 0.14)
            turned(k, (side * 0.33, 0.52, 0.09), lambda: k.cushion((0, 0, 0), (0.8, 0.4, 0.22), back, 0.2, 0.5, piping), -side * math.pi / 2, 0.14)

        turned(k, (side * (w - 0.5), floor, -d + 0.5), corner)
    spots = [(-w + 0.62, -d + 0.62, 0.78), (w - 0.62, -d + 0.62, -0.78), (-w + 0.42, d - 0.45, 1.45), (w - 0.42, d - 0.45, -1.45), (-w + 0.42, d - 1.35, 1.7), (0.35, -d + 0.42, -0.1)]
    for i, (x, z, yaw) in enumerate(spots):
        mat, trim = scatter[i % len(scatter)]
        k.pillow((x, top + 0.2, z), (0.4, 0.38, 0.19), mat, yaw, 0.32, 0.0, trim)


def lounge_pit(k, wide, deep, carpet, side, seat, back, piping, scatter):
    def tread(x0, x1, z0, z1, y):
        shag(k, x0, x1, z0, z1, y, carpet)

    hollow(k, wide, deep, tread, side)
    built_in(k, wide, deep, seat, back, piping, scatter)
    shag(k, -wide / 2 + 0.8, wide / 2 - 0.8, -deep / 2 + 0.8, deep / 2 - 0.05, -DEPTH + 0.002, carpet)


def tones(name, *colors):
    return [material(f"{name} {i}", c, 0.98) for i, c in enumerate(colors)]


def sunken_lounge(k):
    """5 by 4: burnt orange shag and mustard cushions."""
    carpet = tones("Orange shag", "B9552A", "C4622D", "CE7138", "AE4D25")
    lounge_pit(k, 5, 4, carpet, k.timber[1], k.gold, k.mustard, k.brown,
               ((k.orange, k.brown), (k.linen[0], k.brown), (k.brown, k.mustard), (k.teal[0], k.linen[0])))


def sunken_lounge_moss(k):
    """5 by 4: avocado shag and oatmeal wool."""
    carpet = tones("Avocado shag", "77803F", "6B743A", "848C4A", "626B34")
    lounge_pit(k, 5, 4, carpet, k.timber[1], k.wool[0], k.wool[1], k.brown,
               ((k.moss[0], k.moss[1]), (k.orange, k.brown), (k.mustard, k.brown), (k.linen[2], k.moss[1])))


def grand_lounge(k):
    """6 by 5: a wide well in cream shag, with tan leather."""
    carpet = tones("Cream shag", "E6D7B6", "DCCBA7", "EEE1C5", "D6C49E")
    hide = k.hide
    lounge_pit(k, 6, 5, carpet, k.timber[1], hide[2], hide[0], hide[1],
               ((k.teal[0], k.teal[1]), (k.linen[0], k.linen[1]), (k.red[0], k.red[1]), (k.mustard, k.brown)))


def sunken_floor(k):
    """4 by 3: a bare well in oak, to furnish."""
    def tread(x0, x1, z0, z1, y):
        box(k, ((x0 + x1) / 2, y - 0.01, (z0 + z1) / 2), (x1 - x0, 0.028, z1 - z0), k.plank[2], 0.008)

    hollow(k, 4, 3, tread, k.timber[0])
    for i in range(16):
        x = -1.875 + i * 0.25
        split = -0.6 + 1.2 * ((i * 7) % 5) / 4
        for a, b in ((-1.5, split), (split, 1.5)):
            box(k, (x, -DEPTH - 0.02, (a + b) / 2), (0.243, 0.05, b - a - 0.006), k.plank[i % 3], 0.005)


PIECES = (
    plaster_wall, panel_wall, brick_wall, glass_block_wall, breeze_wall, slat_wall, spindle_rail,
    doorway, archway, bead_doorway,
    sunken_lounge, sunken_lounge_moss, grand_lounge, sunken_floor,
)


def painted(build):
    def run(k):
        paint(k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 701)
