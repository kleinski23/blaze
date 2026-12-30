"""The camping ground's pieces: a tent, furniture and poles for the fairy lights.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-camp.py

Positions are the game's own: x right, y up, z toward the front. Colours are the pastel
"pencil box" set. `src/farm/yard.rs` places them and `src/world/strings.rs` strings the
lights from the poles, at the heights given there.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy

base = runpy.run_path(str(Path(__file__).with_name("model-buildings.py")))
Kit, material, assets, glow = base["Kit"], base["material"], base["assets"], base["glow"]
Kit = runpy.run_path(str(Path(__file__).with_name("craft.py")))["kit"](base)

PLUM = "7C4A5E"
CORAL = "D35A62"
CLAY = "C08A70"
APRICOT = "D9A276"
CREAM = "E3D5A8"
SAGE = "9FA381"
TEAL = "4C8494"
AQUA = "98C2C0"
BLUE = "7C9FC0"
WOOD = "8A5A3C"
BARK = "5E3E30"
BIRCH = "DDD6C4"
STONE = "9C948C"
BAMBOO = "B7A45F"
LAMP = "lamp"


def paint(mat):
    """Materials are made afresh for each piece, as each starts from an empty file."""
    if mat == LAMP:
        return glow("Camp lamp", "FFC97A", 2.2)
    return material("Camp " + mat, mat) if isinstance(mat, str) else mat


def box(k, at, size, mat, bevel=0.02, yaw=0.0, roll=0.0, pitch=0.0):
    k.block(at, size, [paint(mat)], bevel, yaw=yaw, roll=roll, pitch=pitch)


def rod(k, a, b, radius, mat, sides=9, end=None):
    k.rod(a, b, radius, [paint(mat)], sides, end)


def blob(k, at, radii, mat, lumps=0.06):
    k.blob(at, radii, [paint(mat)], 2, lumps)


def tri(k, a, b, c, mat):
    """A two-sided triangle of cloth."""
    P = base["P"]
    k.solid([[P(*a), P(*b), P(*c)], [P(*c), P(*b), P(*a)]], paint(mat))


def quad(k, a, b, c, d, mat):
    tri(k, a, b, c, mat)
    tri(k, a, c, d, mat)


def tent(k):
    """A ridge tent, open at the front (+Z): canvas that sags between its poles, and a bed inside."""
    wide, tall, front, back = 0.95, 1.45, 0.72, -0.78
    P = base["P"]
    teal, dark, cream, blue = (paint(c) for c in (TEAL, "3F7180", CREAM, BLUE))
    for side in (-1, 1):
        def slope(u, v, side=side):
            z = back - 0.03 + (front - back + 0.06) * u
            belly = math.sin(u * math.pi) * math.sin(v * math.pi)
            return (side * (wide * v - 0.09 * belly), tall - 0.03 * math.sin(u * math.pi) * (1 - v) - (tall - 0.02) * v - 0.05 * belly, z)

        def panels(u, v):
            if v > 0.93 or 0.74 < v < 0.79:
                return cream
            return dark if abs(u * 4 - round(u * 4)) < 0.045 else teal

        k.cloth(slope, panels, 32, 22, 0.02)
    k.c.face([P(-wide, 0.02, back), P(0, tall, back), P(wide, 0.02, back)], blue)
    # The door flaps, gathered and tied to either side.
    for side in (-1, 1):
        def flap(u, v, side=side):
            edge = 1 - v
            gather = 1 - 0.55 * math.sin(min(1, v * 1.35) * math.pi) ** 0.8
            x = side * (wide * v - (0.42 * v) * u * gather)
            return (x, tall * edge + 0.02, front + 0.03 + 0.05 * math.sin(u * 13) * v)

        k.cloth(flap, cream, 14, 14, 0.012)
        rod(k, (side * 0.36, 0.78, front + 0.1), (side * 0.52, 0.76, front + 0.03), 0.022, CORAL)
    rod(k, (0, tall + 0.01, back - 0.12), (0, tall + 0.01, front + 0.14), 0.032, WOOD)
    for z in (back - 0.02, front + 0.05):
        k.lathe((0, 0, z), [(0, 0.03), (0.04, 0.034), (tall, 0.026)], paint(WOOD))
        blob(k, (0, tall + 0.09, z), (0.042, 0.05, 0.042), APRICOT, 0)
    # Guy lines with their runners, and pegs driven in at a slant.
    for z, out in ((back - 0.05, -0.42), (front + 0.05, 0.42)):
        for x in (-0.36, 0.36):
            rod(k, (0, tall, z), (x, 0.05, z + out), 0.006, CREAM, 5)
            rod(k, (x * 0.6, tall * 0.42, z + out * 0.6), (x * 0.66, tall * 0.36, z + out * 0.66), 0.014, WOOD)
            rod(k, (x, -0.02, z + out + 0.02), (x * 1.06, 0.12, z + out + 0.06), 0.018, WOOD, 8)
    box(k, (0, 0.03, -0.04), (1.5, 0.04, 1.42), CLAY)
    # A made-up bed: a pad, a quilt turned back, and a pillow.
    k.cushion((-0.24, 0.12, -0.08), (0.58, 0.16, 1.16), paint(CREAM), 0.25)
    k.cloth(lambda u, v: (-0.24 + (u - 0.5) * 0.68, 0.205 - 0.12 * max(0, abs(u - 0.5) * 2 - 0.8) * 5, -0.28 + v * 0.8),
            lambda u, v: paint(APRICOT) if (int(u * 5) + int(v * 6)) % 2 else paint(CORAL), 20, 18, 0.018)
    k.cushion((-0.24, 0.24, -0.48), (0.44, 0.15, 0.26), paint(AQUA), 0.5, pitch=0.2)
    lantern_body(k, 0.28, 0.16, 0.2, BARK, 0.9)
    k.woven(0.62, 0.3, lambda x, z: paint(SAGE) if int((x + 1) * 14) % 2 else paint(CREAM), paint(CREAM), 0.04, 0.03)


def bunting(k, a, b, count=7):
    colors = (CORAL, APRICOT, CREAM, SAGE, AQUA, BLUE, PLUM)
    for i in range(count):
        t = (i + 0.5) / count
        x = a[0] + (b[0] - a[0]) * t
        y = a[1] + (b[1] - a[1]) * t - 0.5 * t * (1 - t)
        z = a[2] + (b[2] - a[2]) * t
        tri(k, (x - 0.07, y, z), (x + 0.07, y, z), (x, y - 0.15, z), colors[i % len(colors)])


def bench(k):
    """2 by 1: a low cushioned bench facing +Z, seat at 0.36."""
    for x in (-0.6, 0.6):
        box(k, (x, 0.19, 0.16), (0.1, 0.38, 0.11), WOOD)
        box(k, (x, 0.38, -0.2), (0.1, 0.76, 0.11), WOOD, pitch=-0.12)
        box(k, (x, 0.45, 0.0), (0.14, 0.06, 0.46), BARK)
        blob(k, (x, 0.8, -0.25), (0.06, 0.05, 0.06), APRICOT, 0)
    for z in (-0.14, 0.0, 0.14):
        box(k, (0, 0.27, z), (1.2, 0.06, 0.13), WOOD)
    for y in (0.54, 0.7):
        box(k, (0, y, -0.21 - (y - 0.38) * 0.12), (1.2, 0.11, 0.05), WOOD)
    box(k, (-0.14, 0.34, 0.02), (0.76, 0.07, 0.36), SAGE, 0.035)
    box(k, (-0.34, 0.5, -0.14), (0.28, 0.24, 0.11), CORAL, 0.05, roll=0.14)
    box(k, (0.04, 0.48, -0.15), (0.25, 0.21, 0.1), CREAM, 0.045, roll=-0.1)
    box(k, (0.38, 0.33, 0.02), (0.3, 0.07, 0.42), BLUE, 0.03)
    for x in (0.31, 0.45):
        box(k, (x, 0.335, 0.02), (0.04, 0.072, 0.43), CREAM, 0.008)


def blanket(k):
    """A picnic spread, walked over: gingham, a hamper of bread, a flask and two cushions."""
    red, pink, cream = paint(CORAL), paint("E39A8E"), paint(CREAM)

    def gingham(x, z):
        if 0.65 - abs(x) < 0.05 or 0.52 - abs(z) < 0.05:
            return red
        a, b = int((x + 0.65) / 0.1) % 2, int((z + 0.52) / 0.1) % 2
        return red if a and b else pink if a or b else cream

    k.woven(1.3, 1.04, gingham, cream, 0.05, 0.022)
    k.cushion((-0.36, 0.085, -0.2), (0.36, 0.14, 0.32), paint(SAGE), 0.5, sag=0.12, piping=cream)
    k.cushion((-0.18, 0.085, 0.26), (0.36, 0.14, 0.32), paint(PLUM), 0.5, sag=0.12, piping=cream)
    # The hamper, woven in rounds, with a cloth and rolls in it.
    for i in range(5):
        r = 0.16 + 0.009 * i
        k.lathe((0.3, 0.02 + i * 0.03, -0.12), [(0, r - 0.006), (0.015, r + 0.006), (0.03, r - 0.003)], paint(WOOD if i % 2 else CLAY))
    k.path([(0.3 + math.cos(a) * 0.2, 0.17 + math.sin(a) * 0.2, -0.12) for a in (math.pi * i / 10 for i in range(11))], [0.013] * 11, paint(WOOD))
    k.cushion((0.3, 0.16, -0.12), (0.33, 0.07, 0.33), cream, 0.9, sag=0.3)
    for x, z, a in ((0.22, -0.15, 0.4), (0.34, -0.06, 1.4), (0.37, -0.19, 2.2)):
        blob(k, (x, 0.2, z), (0.075, 0.045, 0.05), APRICOT, 0.04)
        for n in (-1, 0, 1):
            rod(k, (x + n * 0.03 - 0.01, 0.242, z - 0.025), (x + n * 0.03 + 0.01, 0.242, z + 0.025), 0.005, CREAM)
    k.lathe((0.12, 0.02, 0.24), [(0, 0.05), (0.01, 0.055), (0.13, 0.055), (0.16, 0.035), (0.17, 0.03)], paint(TEAL))
    k.lathe((0.12, 0.19, 0.24), [(0, 0.036), (0.04, 0.034), (0.045, 0.02)], paint(CREAM))
    for x, z, mat in ((0.32, 0.3, CLAY), (0.45, 0.22, AQUA)):
        k.vessel((x, 0.02, z), [(0, 0.036), (0.01, 0.042), (0.085, 0.048)], paint(mat), soil=False)
        k.path([(x + 0.045, 0.085, z), (x + 0.08, 0.08, z), (x + 0.075, 0.045, z), (x + 0.043, 0.04, z)], [0.007] * 4, paint(mat))


def bedroll(k):
    """A quilt rolled and strapped, against a buckled canvas pack."""
    quilt, inner = paint(SAGE), paint(CREAM)
    k.path([(-0.4, 0.15, 0.14), (-0.385, 0.15, 0.14), (0.305, 0.15, 0.14), (0.32, 0.15, 0.14)], [0.13, 0.148, 0.148, 0.13], quilt, 28)
    # The roll's end, coiled.
    for side, x in ((-1, -0.402), (1, 0.322)):
        turns = 40
        k.path([(x, 0.15 + math.sin(a) * r, 0.14 + math.cos(a) * r) for a, r in
                ((i * 0.45, 0.014 + 0.115 * i / turns) for i in range(turns + 1))], [0.012] * (turns + 1), inner, 6)
    for x in (-0.24, 0.16):
        rod(k, (x - 0.022, 0.15, 0.14), (x + 0.022, 0.15, 0.14), 0.155, BARK, 28)
        box(k, (x, 0.22, 0.285), (0.06, 0.05, 0.018), APRICOT, 0.006, pitch=-0.5)
    k.cushion((-0.04, 0.27, -0.16), (0.46, 0.52, 0.28), paint(CORAL), 0.3)
    k.cushion((-0.04, 0.48, -0.15), (0.48, 0.18, 0.32), paint(PLUM), 0.35)
    k.cushion((-0.04, 0.2, 0.0), (0.28, 0.2, 0.1), paint(PLUM), 0.32)
    for x in (-0.16, 0.08):
        box(k, (x, 0.36, 0.0), (0.035, 0.24, 0.014), CREAM, 0.004)
        box(k, (x, 0.3, 0.012), (0.055, 0.045, 0.014), APRICOT, 0.005)
    # A rolled mat across the top.
    k.path([(-0.3, 0.62, -0.15), (0.22, 0.62, -0.15)], [0.065, 0.065], paint(AQUA), 20)
    for x in (-0.18, 0.1):
        rod(k, (x - 0.014, 0.62, -0.15), (x + 0.014, 0.62, -0.15), 0.071, BARK, 20)


def woodpile(k):
    """2 by 1: cut and cleft logs stacked on bearers between two lashed stakes."""
    for z in (-0.15, 0.15):
        rod(k, (-0.6, 0.035, z), (0.6, 0.035, z), 0.035, BARK, 7)
    for row, count in enumerate((5, 4, 3)):
        for i in range(count):
            x = (i - (count - 1) / 2) * 0.22 + k.rng.uniform(-0.008, 0.008)
            y = 0.17 + row * 0.188
            z = k.rng.uniform(-0.035, 0.035)
            a, b = (x, y, z - 0.25), (x, y, z + 0.25)
            if (row, i) in ((0, 3), (1, 1), (2, 2)):
                # Halves and a quarter, round side up.
                sweep = math.pi if row < 2 else math.pi * 1.5
                k.log(a, b, 0.108, split=(k.rng.uniform(-0.3, 0.3), sweep))
            else:
                k.log(a, b, k.rng.uniform(0.096, 0.11))
    for x in (-0.6, 0.6):
        rod(k, (x, 0, 0), (x, 0.56, 0), 0.042, WOOD, 8, 0.036)
        rod(k, (x, 0.56, 0), (x, 0.63, 0), 0.036, CREAM, 8, 0.004)
        for y in (0.42, 0.455):
            rod(k, (x, y, 0), (x, y + 0.028, 0), 0.05, APRICOT, 10)
    # Moss on the weather side, two toadstools and the bark that fell.
    for x, y in ((-0.44, 0.27), (-0.2, 0.46), (0.02, 0.64), (0.1, 0.645)):
        blob(k, (x, y, k.rng.uniform(-0.1, 0.12)), (0.06, 0.018, 0.075), "6F8A45", 0.3)
    for x, z, size in ((-0.66, 0.2, 1.0), (-0.56, 0.29, 0.7)):
        rod(k, (x, 0, z), (x, 0.08 * size, z), 0.016 * size, CREAM, 7)
        blob(k, (x, 0.09 * size, z), (0.048 * size, 0.03 * size, 0.048 * size), CORAL, 0)
    for x, z, yaw in ((-0.3, 0.34, 0.5), (0.14, 0.36, -0.9), (0.42, 0.31, 1.9), (0.5, 0.38, 0.2)):
        box(k, (x, 0.012, z), (0.035, 0.018, 0.1), BARK, 0.004, yaw=yaw)


def roots(k, radius):
    for i in range(5):
        a = math.tau * i / 5 + 0.4
        dx, dz = math.sin(a), math.cos(a)
        rod(k, (dx * radius * 0.75, 0.1, dz * radius * 0.75),
            (dx * radius * 1.3, 0.0, dz * radius * 1.3), 0.055, BARK, 7, 0.018)


def chopping_block(k):
    k.log((0, 0, 0), (0, 0.31, 0), 0.23, sides=21)
    roots(k, 0.22)
    # A hatchet bitten into the top: a curved haft and a wedge of a head.
    k.path([(0.02, 0.37, 0), (0.14, 0.48, 0.012), (0.24, 0.57, 0.03), (0.33, 0.63, 0.045)],
           [0.022, 0.02, 0.022, 0.028], [paint(WOOD)], 8)
    box(k, (0.03, 0.385, 0), (0.085, 0.1, 0.05), "5A5F66", 0.012, roll=0.75)
    box(k, (-0.012, 0.338, 0), (0.092, 0.05, 0.022), "C9CDD0", 0.006, roll=0.75)
    # Billets just split, and the chips around them.
    k.log((-0.38, 0.045, 0.02), (-0.24, 0.045, 0.3), 0.09, split=(0, math.pi))
    k.log((0.2, 0.0, 0.34), (0.22, 0.27, 0.33), 0.085, split=(0.3, math.pi * 0.66))
    k.log((0.27, 0.05, 0.14), (0.46, 0.05, -0.08), 0.07, split=(0.2, math.pi * 1.1))
    for x, z, yaw in ((-0.12, 0.34, 0.7), (0.05, 0.38, -0.4), (-0.34, -0.18, 1.3), (0.34, 0.3, 2.4)):
        box(k, (x, 0.008, z), (0.028, 0.012, 0.07), CREAM, 0.003, yaw=yaw)


def camp_table(k):
    """2 by 1: where the food is made ready."""
    for x in (-0.42, 0.42):
        rod(k, (x, 0, -0.2), (x, 0.44, 0.2), 0.03, BARK)
        rod(k, (x, 0, 0.2), (x, 0.44, -0.2), 0.03, BARK)
    for z in (-0.18, 0.0, 0.18):
        box(k, (0, 0.47, z), (1.08, 0.055, 0.17), WOOD)
    box(k, (-0.22, 0.51, 0.02), (0.38, 0.03, 0.28), CREAM)
    for x, z in ((-0.3, 0.0), (-0.19, 0.07), (-0.14, -0.05)):
        blob(k, (x, 0.56, z), (0.05, 0.045, 0.045), "EBC65A", 0.05)
    for x, z, mat in ((0.14, -0.1, CORAL), (0.32, 0.08, TEAL)):
        rod(k, (x, 0.5, z), (x, 0.57, z), 0.07, mat, 12, 0.1)
    rod(k, (0.1, 0.5, 0.13), (0.1, 0.71, 0.13), 0.06, AQUA, 12, 0.045)
    for i, x in enumerate((0.06, 0.1, 0.15)):
        blob(k, (x, 0.75 + 0.02 * (i == 1), 0.13), (0.035, 0.035, 0.035), (CORAL, APRICOT, PLUM)[i])


def stump_table(k):
    k.log((0, 0, 0), (0, 0.38, 0), 0.235, sides=21)
    roots(k, 0.23)
    for x, y, z in ((-0.2, 0.1, 0.1), (-0.17, 0.16, 0.15), (0.21, 0.06, 0.08)):
        blob(k, (x, y, z), (0.055, 0.035, 0.055), "6F8A45", 0.3)
    for x, z, mat in ((-0.08, 0.04, CORAL), (0.08, -0.05, AQUA)):
        rod(k, (x, 0.38, z), (x, 0.48, z), 0.045, mat, 10)
        rod(k, (x + 0.04, 0.44, z), (x + 0.085, 0.43, z), 0.012, mat, 6)


def lantern_body(k, x, y, z, frame, size=1.0):
    w = 0.09 * size
    box(k, (x, y, z), (w * 1.5, w * 2.0, w * 1.5), LAMP, 0.03 * size)
    box(k, (x, y - w * 1.2, z), (w * 2.0, w * 0.4, w * 2.0), frame, 0.01)
    box(k, (x, y + w * 1.15, z), (w * 2.2, w * 0.35, w * 2.2), frame, 0.01)
    rod(k, (x, y + w * 1.2, z), (x, y + w * 1.9, z), w * 0.7, frame, 8, 0.01)
    for sx in (-1, 1):
        for sz in (-1, 1):
            rod(k, (x + sx * w * 0.8, y - w, z + sz * w * 0.8), (x + sx * w * 0.8, y + w, z + sz * w * 0.8), 0.009 * size, frame, 5)


def ground_lantern(k):
    for i in range(6):
        a = math.tau * i / 6
        blob(k, (math.sin(a) * 0.17, 0.035, math.cos(a) * 0.17), (0.07, 0.045, 0.07), STONE, 0.15)
    box(k, (0, 0.08, 0), (0.22, 0.1, 0.22), STONE, 0.03)
    lantern_body(k, 0, 0.26, 0, TEAL, 1.15)


def foot(k, mat=STONE):
    for i in range(5):
        a = math.tau * i / 5
        blob(k, (math.sin(a) * 0.13, 0.05, math.cos(a) * 0.13), (0.1, 0.07, 0.1), mat, 0.18)


def pole_rope(k):
    """A round oak post bound with rope. Lights tie on at 2.45."""
    foot(k)
    rod(k, (0, 0, 0), (0, 2.55, 0), 0.075, WOOD, 10, 0.055)
    for y in (0.55, 0.62, 2.3, 2.37, 2.44):
        rod(k, (0, y, 0), (0, y + 0.05, 0), 0.085, CREAM, 10)
    blob(k, (0, 2.62, 0), (0.09, 0.09, 0.09), APRICOT, 0)
    lantern_body(k, 0.19, 1.75, 0, BARK)
    rod(k, (0, 2.0, 0), (0.19, 1.96, 0), 0.018, BARK)


def pole_birch(k):
    """A birch trunk with a crossbar and two hanging lanterns. Lights tie on at 2.6."""
    foot(k, SAGE)
    rod(k, (0, 0, 0), (0, 2.75, 0), 0.085, BIRCH, 9, 0.055)
    for i, y in enumerate((0.3, 0.72, 1.05, 1.5, 1.82, 2.2)):
        a = i * 2.3
        box(k, (math.sin(a) * 0.062, y, math.cos(a) * 0.062), (0.07, 0.025, 0.03), BARK, 0.008, yaw=a)
    rod(k, (-0.42, 2.3, 0), (0.42, 2.34, 0), 0.03, BIRCH)
    for x, drop in ((-0.36, 0.34), (0.36, 0.42)):
        rod(k, (x, 2.32, 0), (x, 2.32 - drop + 0.14, 0), 0.008, BARK, 5)
        lantern_body(k, x, 2.32 - drop, 0, PLUM, 0.85)
    for x, z, y in ((0.08, 0.04, 2.66), (-0.1, -0.02, 2.55), (0.02, -0.08, 2.76)):
        blob(k, (x, y, z), (0.13, 0.09, 0.12), SAGE, 0.3)


def pole_hook(k):
    """A slate-blue shepherd's crook with one large lantern. Lights tie on at 2.35."""
    iron = material("Camp slate iron", "5D5A86", 0.6)
    foot(k)
    k.path([(0, 0, 0), (0, 1.9, 0), (0.02, 2.3, 0), (0.18, 2.52, 0), (0.38, 2.46, 0), (0.44, 2.26, 0)], [0.04, 0.035, 0.032, 0.028, 0.024, 0.02], [iron], 8)
    for y in (0.4, 2.0):
        rod(k, (0, y, 0), (0, y + 0.06, 0), 0.055, APRICOT, 10)
    k.path([(0, 1.6, 0), (0.14, 1.78, 0), (0.1, 1.9, 0), (0.02, 1.86, 0)], [0.016] * 4, [iron], 6)
    lantern_body(k, 0.44, 2.04, 0, iron, 1.25)


def pole_paper(k):
    """A bamboo pole with three round paper lanterns. Lights tie on at 2.7."""
    foot(k, CLAY)
    rod(k, (0, 0, 0), (0, 2.85, 0), 0.055, BAMBOO, 9, 0.045)
    for y in (0.5, 1.0, 1.5, 2.0, 2.5):
        rod(k, (0, y, 0), (0, y + 0.03, 0), 0.066, BARK, 9)
    rod(k, (0, 2.45, 0), (0.55, 2.5, 0), 0.025, BAMBOO)
    for x, y, hex_color in ((0.2, 2.2, "FF9C8A"), (0.5, 2.08, "FFD08A"), (0.36, 1.78, "F5A0B5")):
        shade = glow("Camp paper " + hex_color, hex_color, 1.6)
        rod(k, (x, y + 0.1, 0), (x, 2.48, 0), 0.006, BARK, 5)
        blob(k, (x, y, 0), (0.12, 0.13, 0.12), shade, 0)
        for dy in (-0.13, 0.13):
            rod(k, (x, y + dy - 0.015, 0), (x, y + dy + 0.015, 0), 0.055, BARK, 10)


def pole_bunting(k):
    """A striped mast flying pennants. Lights tie on at 2.8."""
    foot(k)
    for i in range(9):
        rod(k, (0, i * 0.32, 0), (0, (i + 1) * 0.32, 0), 0.06, CORAL if i % 2 else CREAM, 10)
    blob(k, (0, 2.96, 0), (0.08, 0.08, 0.08), APRICOT, 0)
    for i, mat in enumerate((TEAL, APRICOT, PLUM)):
        y = 2.7 - i * 0.22
        tri(k, (0.05, y, 0), (0.55 - i * 0.07, y - 0.08, 0), (0.05, y - 0.17, 0), mat)
    lantern_body(k, -0.18, 1.6, 0, TEAL)
    rod(k, (0, 1.86, 0), (-0.18, 1.82, 0), 0.018, BARK)


def pole_festoon(k):
    """A black iron mast crowned with a lantern. Lights tie on at 2.6."""
    iron = material("Camp black iron", "33333A", 0.55)
    foot(k)
    rod(k, (0, 0, 0), (0, 2.62, 0), 0.055, iron, 10, 0.038)
    for y in (0.3, 1.3, 2.52):
        rod(k, (0, y, 0), (0, y + 0.07, 0), 0.075, "B8893E", 10)
    for x in (-1, 1):
        k.path([(0, 2.2, 0), (x * 0.18, 2.3, 0), (x * 0.24, 2.45, 0), (x * 0.14, 2.52, 0)], [0.018] * 4, [iron], 6)
    lantern_body(k, 0, 2.74, 0, iron, 1.0)


def pole_star(k):
    """A pale mast with soft painted rings and a brass star. Lights tie on at 2.7."""
    foot(k)
    rod(k, (0, 0, 0), (0, 2.72, 0), 0.075, CREAM, 10, 0.055)
    for i, mat in enumerate((SAGE, CLAY, SAGE, CLAY, SAGE)):
        y = 0.35 + i * 0.3
        rod(k, (0, y, 0), (0, y + 0.13, 0), 0.085, mat, 10)
    for i in range(5):
        a, b = math.tau * i / 5, math.tau * (i + 2) / 5
        rod(k, (math.sin(a) * 0.17, 2.88 + math.cos(a) * 0.17, 0),
            (math.sin(b) * 0.17, 2.88 + math.cos(b) * 0.17, 0), 0.025, "B8893E", 6)
    lantern_body(k, 0, 2.02, 0.2, BARK, 0.9)
    rod(k, (0, 2.24, 0), (0, 2.2, 0.2), 0.018, BARK)


def pole_blossom(k):
    """A garden post wound with a flowering vine. Lights tie on at 2.6."""
    foot(k, SAGE)
    rod(k, (0, 0, 0), (0, 2.66, 0), 0.07, WOOD, 9, 0.055)
    for i in range(22):
        y = 0.15 + i * 0.115
        a = i * 1.15
        x, z = math.sin(a) * 0.085, math.cos(a) * 0.085
        blob(k, (x, y, z), (0.055, 0.045, 0.055), "6F8A45", 0.3)
        if i % 2:
            blob(k, (x * 1.5, y + 0.03, z * 1.5), (0.04, 0.04, 0.04), "F0A8B8" if i % 4 == 1 else "F7E6DA", 0.1)
    for x, y, z in ((0, 2.72, 0), (-0.1, 2.64, 0.05), (0.09, 2.66, -0.06), (0.02, 2.62, 0.1)):
        blob(k, (x, y, z), (0.11, 0.09, 0.11), "F0A8B8", 0.3)
    rod(k, (0, 2.2, 0), (0.3, 2.22, 0), 0.022, BARK)
    rod(k, (0.3, 2.22, 0), (0.3, 2.06, 0), 0.008, BARK, 5)
    lantern_body(k, 0.3, 1.95, 0, PLUM, 0.9)


def solar_controller(k):
    """A weatherproof cabinet on a post: a dial, a charge strip and two cables."""
    box(k, (0, 0.05, 0), (0.56, 0.1, 0.42), STONE, 0.03)
    k.block((0, 0.4, -0.05), (0.1, 0.72, 0.09), [paint(WOOD)], 0.018)
    box(k, (0, 0.59, 0.04), (0.44, 0.46, 0.2), TEAL, 0.03)
    k.block((0, 0.845, 0.05), (0.52, 0.035, 0.28), [paint(BARK)], 0.012, pitch=0.12)
    box(k, (0, 0.59, 0.145), (0.38, 0.4, 0.02), AQUA, 0.014)
    rod(k, (-0.08, 0.67, 0.15), (-0.08, 0.67, 0.17), 0.075, APRICOT, 24)
    rod(k, (-0.08, 0.67, 0.165), (-0.08, 0.67, 0.175), 0.062, CREAM, 24)
    rod(k, (-0.08, 0.67, 0.18), (-0.045, 0.71, 0.18), 0.005, CORAL)
    charge = glow("Camp charge", "9BE07A", 1.2)
    for i in range(4):
        k.block((0.09, 0.61 + i * 0.04, 0.16), (0.08, 0.026, 0.012), [charge if i < 3 else paint(BARK)], 0.004)
    rod(k, (-0.1, 0.49, 0.15), (-0.1, 0.49, 0.18), 0.026, CORAL, 16)
    box(k, (-0.1, 0.5, 0.185), (0.012, 0.045, 0.014), CREAM, 0.004)
    for x in (0.05, 0.12):
        rod(k, (x, 0.49, 0.15), (x, 0.49, 0.168), 0.02, BARK, 14)
    for y in (0.45, 0.73):
        box(k, (0.2, y, 0.155), (0.03, 0.05, 0.02), APRICOT, 0.006)
    for x, mat in ((-0.12, CORAL), (0.12, BARK)):
        k.path([(x, 0.37, 0.05), (x, 0.24, 0.07), (x * 1.3, 0.14, 0.1), (x * 1.7, 0.1, 0.12)], [0.014] * 4, paint(mat))


def solar_path_light(k):
    """A low wooden post with a lit lantern under a small tilted panel."""
    foot(k)
    k.lathe((0, 0, 0), [(0, 0.06), (0.1, 0.055), (1.3, 0.042), (1.34, 0.06), (1.38, 0.06)], paint(WOOD))
    for y in (0.4, 0.44, 1.2):
        rod(k, (0, y, 0), (0, y + 0.025, 0), 0.06, CREAM, 14)
    box(k, (0, 1.4, 0), (0.24, 0.04, 0.24), TEAL, 0.012)
    box(k, (0, 1.52, 0), (0.17, 0.2, 0.17), CREAM, 0.02)
    for x in (-0.095, 0.095):
        for z in (-0.095, 0.095):
            rod(k, (x, 1.41, z), (x, 1.64, z), 0.011, TEAL)
    box(k, (0, 1.65, 0), (0.26, 0.035, 0.26), TEAL, 0.012)
    cell = material("Camp cell", "2B4668", 0.25)
    k.block((0, 1.73, 0.0), (0.42, 0.035, 0.32), [paint(BARK)], 0.01, pitch=0.3)
    for i in range(3):
        for j in range(2):
            k.block(((i - 1) * 0.128, 1.752 - (j - 0.5) * 0.043, (j - 0.5) * 0.138), (0.118, 0.012, 0.128), [cell], 0.003, pitch=0.3)


def torch_post(k):
    """A bound post with an iron basket of fire."""
    foot(k)
    k.lathe((0, 0, 0), [(0, 0.075), (0.2, 0.062), (1.5, 0.05), (1.56, 0.06)], paint(WOOD))
    for y in (0.5, 0.55, 1.3, 1.35, 1.4):
        rod(k, (0, y, 0), (0, y + 0.035, 0), 0.068, CREAM, 14)
    k.lathe((0, 1.54, 0), [(0, 0.05), (0.03, 0.09), (0.05, 0.1), (0.06, 0.06)], paint("4A4644"))
    for i in range(8):
        a = math.tau * i / 8
        c, s = math.cos(a), math.sin(a)
        k.path([(c * 0.08, 1.58, s * 0.08), (c * 0.13, 1.7, s * 0.13), (c * 0.15, 1.84, s * 0.15), (c * 0.175, 1.88, s * 0.175)],
               [0.012] * 4, paint("4A4644"))
    k.path([(math.cos(a) * 0.14, 1.76, math.sin(a) * 0.14) for a in (i * math.tau / 20 for i in range(21))], [0.011] * 21, paint("4A4644"))
    for i in range(4):
        a = i * 1.7
        rod(k, (math.cos(a) * 0.08, 1.64, math.sin(a) * 0.08), (-math.cos(a) * 0.05, 1.82, -math.sin(a) * 0.05), 0.026, BARK, 10)
    for i, (x, z, h, colour) in enumerate(((0, 0, 0.42, "F08A32"), (0.05, 0.03, 0.28, "FFC05A"), (-0.05, 0.02, 0.3, "FFC05A"), (0.01, -0.05, 0.26, "F08A32"))):
        k.flame((x, 1.72, z), h, glow(f"Camp torch {i % 2}", colour, 1.6))


PIECES = (
    tent, bench, blanket, bedroll, woodpile, chopping_block, camp_table, stump_table,
    ground_lantern, pole_rope, pole_birch, pole_hook, pole_paper, pole_bunting,
    pole_festoon, pole_star, pole_blossom, solar_controller, solar_path_light, torch_post,
)

(assets / "camp").mkdir(exist_ok=True)
# Names after `--` model just those.
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
for seed, build in enumerate(PIECES):
    if wanted and build.__name__.replace("_", "-") not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(seed + 7)
    build(kit)
    name = build.__name__.replace("_", "-")
    kit.c.build(name)
    piece = bpy.data.objects[name]
    bpy.context.view_layer.objects.active = piece
    piece.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(assets / "camp" / (name + ".glb")), export_format="GLB"
    )
    piece.data.calc_loop_triangles()
    print("triangles", name, len(piece.data.loop_triangles))
