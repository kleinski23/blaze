"""The ornaments of the house, the yard and the shops: pots, flowers, small pieces, prints and neon.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-ornaments.py -- [name ...] [--models-only]

Writes `assets/farm/upgrades/decor-*.glb` under the names the catalogues know. Positions are
the game's own: x right, y up, the front facing +Z.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy
from mathutils import Vector

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
material, assets, glow, P = base["material"], base["assets"], base["glow"], base["P"]
Kit = runpy.run_path(str(here.with_name("craft.py")))["kit"](base)
thumbnail = runpy.run_path(str(here.with_name("thumbnail.py")))["thumbnail"]


def tone(name, colour, rough=0.9):
    return material(name, colour, rough)


def around(n, turn=0.0):
    for i in range(n):
        a = i * math.tau / n + turn
        yield i, a, math.cos(a), math.sin(a)


def bloom(k, at, size, petal, heart, out=(0, 0.35, 1), petals=9, rows=1):
    """An open flower looking along `out`, its petals broad and a little cupped."""
    out = Vector(out).normalized()
    side = out.cross(Vector((0, 1, 0)))
    side = side.normalized() if side.length > 1e-3 else Vector((1, 0, 0))
    up = side.cross(out)
    at = Vector(at)
    for row in range(rows):
        for _, a, c, s in around(petals, row * 0.35):
            way = side * c + up * s
            across = up * c - side * s
            far = size * (1 - 0.28 * row)
            wide = far * 2.3 / petals
            root = at + out * size * 0.03 * row
            waist = root + way * far * 0.58 + out * far * 0.10
            tip = root + way * far + out * far * 0.16
            face = [root, waist - across * wide, tip, waist + across * wide]
            k.c.face([P(*v) for v in face], k.pick(petal))
    dome = [(0.26, 0.02), (0.22, 0.10), (0.12, 0.15), (0.01, 0.17)]
    loops = [[at + (side * c + up * s) * r * size + out * h * size for _, a, c, s in around(12)] for r, h in dome]
    for low, high in zip(loops, loops[1:]):
        for i in range(12):
            j = (i + 1) % 12
            k.c.face([P(*low[i]), P(*low[j]), P(*high[j]), P(*high[i])], heart)


def posy(k, at, count, spread, tall, colours, size):
    """Stems fanning from one place, a flower on each and leaves between."""
    x, y, z = at
    for i in range(count):
        a, r = i * 2.4, spread * math.sqrt((i + 0.4) / count)
        c, s = math.cos(a), math.sin(a)
        tip = (x + c * r, y + tall * (1 - 0.32 * (r / spread) ** 2) + 0.02 * (i % 3), z + s * r * 0.8)
        k.path([(x + c * r * 0.25, y - 0.02, z + s * r * 0.2), (x + c * r * 0.5, y + tall * 0.5, z + s * r * 0.45), tip],
               [0.008, 0.007, 0.006], k.ivy)
        bloom(k, tip, size * (1 - 0.12 * (i % 3)), colours[i % len(colours)], k.brass, (c * r * 3, 0.9, s * r * 3 + 0.5), 8, 2)
        for n in (0.35, 0.65):
            k.broad((x + c * r * n, y + tall * n, z + s * r * n * 0.8),
                    (x + c * r * n + math.cos(a + 2 * n) * size * 1.4, y + tall * n + 0.02, z + s * r * n * 0.8 + math.sin(a + 2 * n) * size * 1.4),
                    size * 0.35, k.ivy, 0.03)


def saucer(k, radius, mat, y=0.0):
    k.lathe((0, y, 0), [(0, radius * 0.82), (0.012, radius * 0.96), (0.035, radius), (0.04, radius * 0.95), (0.024, radius * 0.86)], mat)


def dots(k, y, radius, count, mat, size=0.013):
    for _, a, c, s in around(count):
        k.blob((c * radius, y, s * radius), (size,) * 3, mat, 1, 0)


def cactus(k, at, height, radius, ribs=9, bud=True):
    """A ribbed column with pale spines along each rib."""
    x, y, z = at
    green = tone("Cactus", "5C8552")
    steps = 11
    count = ribs * 4

    def point(i, j):
        t = j / steps
        a = i * math.tau / count
        r = radius * (0.80 + 0.2 * math.sin(min(1, t * 2.2) * math.pi / 2)) * math.sqrt(max(0, 1 - max(0, (t - 0.72) / 0.28) ** 2.2))
        r *= 0.90 + 0.10 * math.cos(a * ribs)
        return (x + math.cos(a) * r, y + height * t, z + math.sin(a) * r)

    start = len(k.c.faces)
    for j in range(steps):
        for i in range(count):
            q = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)]
            if j == steps - 1:
                q = [q[0], q[1], q[3]]
            k.c.face([P(*v) for v in q], green)
    k.c.soft.update(range(start, len(k.c.faces)))
    for i in range(ribs):
        for j in range(2, steps - 1, 2):
            px, py, pz = point(i * 4, j)
            out = Vector((px - x, 0.3 * radius, pz - z)).normalized()
            for lean in (-0.5, 0.5):
                tip = Vector((px, py, pz)) + (out + Vector((-out.z, 0, out.x)) * lean) * 0.028
                k.rod((px, py, pz), tuple(tip), 0.003, k.linen[2], end=0.001)
    if bud:
        bloom(k, (x, y + height * 0.99, z), 0.062, tone("Cactus flower", "E57FA0"), k.brass, (0.1, 1, 0.5), 9, 2)


# ---------------------------------------------------------------------------
# Pots.


def pots_01(k):
    """Terracotta pot."""
    saucer(k, 0.225, k.clay)
    k.vessel((0, 0.02, 0), [(0, 0.15), (0.015, 0.165), (0.2, 0.205), (0.345, 0.225)], k.clay)
    k.lathe((0, 0.15, 0), [(0, 0.192), (0.008, 0.204), (0.016, 0.196)], k.clay)


def pots_02(k):
    """Cobalt urn."""
    blue = tone("Cobalt glaze", "2F4E8C", 0.3)
    k.vessel((0, 0, 0), [(0, 0.13), (0.025, 0.145), (0.045, 0.115), (0.12, 0.21), (0.22, 0.262), (0.32, 0.245),
                         (0.40, 0.18), (0.44, 0.165), (0.50, 0.19)], blue)
    for y, r in ((0.17, 0.247), (0.29, 0.257)):
        k.lathe((0, y, 0), [(0, r - 0.002), (0.006, r + 0.008), (0.012, r - 0.002)], k.linen[2])
    for i, a, c, s in around(14):
        k.blob((c * 0.262, 0.235, s * 0.262), (0.02, 0.026, 0.02), k.linen[2], 1, 0)
    dots(k, 0.42, 0.17, 18, k.brass, 0.01)


def pots_03(k):
    """Jade bowl."""
    jade = tone("Jade glaze", "5E9A80", 0.32)
    for i, a, c, s in around(3, 0.5):
        k.blob((c * 0.17, 0.025, s * 0.17), (0.045, 0.035, 0.045), jade, 2, 0)
    k.vessel((0, 0.03, 0), [(0, 0.14), (0.02, 0.21), (0.10, 0.295), (0.20, 0.325), (0.25, 0.33)], jade)
    # Lotus petals pressed round the outside.
    for i, a, c, s in around(16):
        k.path([(c * 0.215, 0.05, s * 0.215), (c * 0.287, 0.11, s * 0.287), (c * 0.318, 0.185, s * 0.318)], [0.02, 0.032, 0.006], jade, 9)


def pots_04(k):
    """Barrel cactus, in half a cask."""
    for i, a, c, s in around(20):
        k.block((c * 0.31, 0.235, s * 0.31), (0.045, 0.43, 0.098), k.plank[i % 3], 0.012, yaw=-a)
    for y in (0.08, 0.36):
        k.lathe((0, y, 0), [(0, 0.333), (0.004, 0.343), (0.034, 0.343), (0.038, 0.333)], k.iron)
    k.lathe((0, 0.03, 0), [(0, 0.29), (0.37, 0.29), (0.385, 0.18), (0.39, 0.03)], tone("Potting soil", "3B2A1E"))
    cactus(k, (0, 0.40, 0), 0.40, 0.115)
    cactus(k, (-0.165, 0.39, 0.06), 0.27, 0.085, 8)
    cactus(k, (0.17, 0.39, 0.03), 0.22, 0.082, 8)
    for i in range(12):
        a = i * 2.4
        k.blob((math.cos(a) * 0.24, 0.415, math.sin(a) * 0.24), (0.028, 0.018, 0.024), k.stone, 1)


def pots_05(k):
    """A fern in a cream pot on a stand."""
    for i, a, c, s in around(4, math.pi / 4):
        k.path([(c * 0.25, 0, s * 0.25), (c * 0.225, 0.4, s * 0.225), (c * 0.235, 0.56, s * 0.235)], [0.02, 0.024, 0.02], k.timber[2])
        k.blob((c * 0.235, 0.575, s * 0.235), (0.024, 0.022, 0.024), k.timber[2], 1, 0)
    for turn in (0, math.pi / 2):
        k.block((0, 0.27, 0), (0.44, 0.04, 0.04), k.timber[2], 0.01, yaw=turn + math.pi / 4)
    k.vessel((0, 0.29, 0), [(0, 0.13), (0.02, 0.15), (0.2, 0.2), (0.32, 0.213)], k.linen[2])
    k.lathe((0, 0.40, 0), [(0, 0.174), (0.05, 0.188)], k.teal[2])
    for i in range(19):
        a = i * 2.4
        far = 0.24 + 0.15 * ((i * 7) % 5) / 4
        k.frond((0, 0.57, 0), (math.sin(a) * far, 1.0 - far * 1.0, math.cos(a) * far), 0.105, k.leaf, 0.2, 11)


def pots_06(k):
    """Pampas grass in a tall glazed vase."""
    glaze = tone("Sea glaze", "3F7F7C", 0.3)
    k.vessel((0, 0, 0), [(0, 0.12), (0.02, 0.135), (0.04, 0.12), (0.18, 0.215), (0.32, 0.245), (0.45, 0.19), (0.54, 0.11), (0.62, 0.135)], glaze)
    k.lathe((0, 0.25, 0), [(0, 0.234), (0.006, 0.25), (0.09, 0.256), (0.096, 0.24)], k.linen[1])
    for i, a, c, s in around(12):
        k.block((c * 0.254, 0.297, s * 0.254), (0.012, 0.04, 0.04), k.teal[1], 0.004, yaw=-a, pitch=math.pi / 4)
    plume = [tone(f"Pampas {i}", c) for i, c in enumerate(("EAD9B4", "F3E7CC", "DCC697"))]
    for i in range(7):
        a, r = i * 2.4, 0.035 + 0.03 * i
        c, s = math.cos(a), math.sin(a)
        head = Vector((c * r, 1.18 + 0.05 * (i % 3), s * r))
        k.path([(c * 0.03, 0.58, s * 0.03), (c * r * 0.5, 0.95, s * r * 0.5), tuple(head)], [0.007] * 3, k.plank[2])
        for n in range(46):
            t = n / 46
            b = n * 2.4
            root = head + Vector((c * 0.12 * t * t, 0.40 * t - 0.03, s * 0.12 * t * t))
            fan = 0.075 * math.sin(math.pi * (0.12 + 0.80 * t)) + 0.012
            tip = root + Vector((math.cos(b) * fan, 0.08, math.sin(b) * fan))
            k.broad(tuple(root), tuple(tip), 0.012, plume, 0.01)


def pots_07(k):
    """Cacti in a carved stone trough."""
    k.vessel((0, 0, 0), [(0, 0.22), (0.02, 0.24), (0.12, 0.29), (0.30, 0.33), (0.36, 0.335)], k.stone[1])
    for i, a, c, s in around(18):
        k.path([(c * 0.265, 0.06, s * 0.265), (c * 0.318, 0.24, s * 0.318)], [0.012, 0.016], k.stone[3], 8)
    cactus(k, (0.03, 0.31, -0.03), 0.34, 0.10)
    cactus(k, (-0.15, 0.31, 0.07), 0.20, 0.085, 8)
    # A round one, and pebbles.
    cactus(k, (0.17, 0.30, 0.10), 0.145, 0.095, 11, False)
    for i in range(16):
        a = i * 2.4
        r = 0.12 + 0.011 * i
        k.blob((math.cos(a) * r, 0.335, math.sin(a) * r), (0.026, 0.016, 0.024), k.stone, 1)


def pots_08(k):
    """Plum bud vase."""
    plum = tone("Plum glaze", "6E3F5C", 0.3)
    k.vessel((0, 0, 0), [(0, 0.10), (0.02, 0.11), (0.035, 0.095), (0.14, 0.18), (0.26, 0.205), (0.36, 0.16), (0.45, 0.085), (0.53, 0.105)], plum)
    k.lathe((0, 0.44, 0), [(0, 0.092), (0.006, 0.10), (0.014, 0.092)], k.brass)
    for i, a, c, s in around(9):
        k.broad((c * 0.185, 0.16, s * 0.185), (c * 0.206, 0.30, s * 0.206), 0.03, k.linen[2], 0.0)
    posy(k, (0, 0.51, 0), 7, 0.19, 0.27, (k.bloom[0], k.linen[2], k.red[2]), 0.085)


def pots_09(k):
    """A brass watering can, planted."""
    k.vessel((0, 0, 0), [(0, 0.19), (0.015, 0.2), (0.05, 0.2), (0.3, 0.225), (0.36, 0.235)], k.brass)
    for y in (0.06, 0.29):
        k.lathe((0, y, 0), [(0, 0.2 + y * 0.09), (0.008, 0.212 + y * 0.09), (0.016, 0.2 + y * 0.09)], k.brass)
    k.path([(0.19, 0.09, 0), (0.33, 0.17, 0), (0.43, 0.32, 0), (0.5, 0.44, 0)], [0.05, 0.035, 0.026, 0.024], k.brass, 16)
    k.rod((0.49, 0.42, 0), (0.545, 0.5, 0), 0.03, k.brass, 18, 0.065)
    k.path([(-0.21, 0.33, 0), (-0.36, 0.36, 0), (-0.40, 0.24, 0), (-0.33, 0.12, 0), (-0.2, 0.08, 0)], [0.017] * 5, k.brass)
    for i in range(15):
        a, r = i * 2.4, 0.10 + 0.012 * i
        k.broad((math.cos(a) * 0.05, 0.33, math.sin(a) * 0.05), (math.cos(a) * r, 0.58 - 0.4 * r, math.sin(a) * r), 0.045, k.leaf, 0.10)
    posy(k, (0, 0.36, 0), 6, 0.15, 0.24, (k.bloom[3], k.linen[2]), 0.07)


def pots_10(k):
    """A palm in a fluted column pot."""
    k.lathe((0, 0, 0), [(0, 0.27), (0.02, 0.29), (0.05, 0.27)], k.stone[1])
    k.lathe((0, 0.04, 0), [(0, 0.24), (0.31, 0.28)], k.teal[1])
    for i, a, c, s in around(26):
        k.path([(c * 0.244, 0.05, s * 0.244), (c * 0.284, 0.34, s * 0.284)], [0.022, 0.026], k.teal[0], 9)
    k.vessel((0, 0.33, 0), [(0, 0.27), (0.02, 0.3), (0.10, 0.315)], k.teal[1])
    for i in range(12):
        a = i * 2.4
        far = 0.22 + 0.012 * i
        hand = (math.cos(a) * far, 0.98 - 0.032 * i, math.sin(a) * far)
        k.path([(math.cos(a) * 0.03, 0.40, math.sin(a) * 0.03), (math.cos(a) * far * 0.4, 0.75 - 0.01 * i, math.sin(a) * far * 0.4), hand],
               [0.013, 0.011, 0.007], k.leaf)
        # A fan of pleated fingers.
        for f in range(-5, 6):
            b = a + f * 0.33
            long = 0.27 * (1 - 0.035 * abs(f))
            k.broad(hand, (hand[0] + math.cos(b) * long, hand[1] + 0.07 - 0.014 * abs(f), hand[2] + math.sin(b) * long), 0.027, k.ivy if i % 2 else k.leaf, 0.05)


# ---------------------------------------------------------------------------
# Flowers.


def trough(k, width, height, depth, y=0.0, boards=2):
    """A boarded box with a lip, filled with soil."""
    tall = height / boards
    for i in range(boards):
        at = y + tall * (i + 0.5)
        for z in (-1, 1):
            k.block((0, at, z * (depth / 2 - 0.015)), (width, tall - 0.006, 0.03), k.plank[(i + (z > 0)) % 3], 0.01)
        for x in (-1, 1):
            k.block((x * (width / 2 - 0.015), at, 0), (0.03, tall - 0.006, depth - 0.05), k.plank[(i + 1) % 3], 0.01)
    k.block((0, y + 0.015, 0), (width - 0.04, 0.03, depth - 0.04), k.timber[1], 0.004)
    k.block((0, y + height - 0.035, 0), (width - 0.05, 0.03, depth - 0.05), tone("Potting soil", "3B2A1E"), 0.006)


def flowers_01(k):
    """A window box."""
    trough(k, 1.22, 0.25, 0.3)
    for x in (-0.46, 0.46):
        k.path([(x, 0.25, 0.158), (x, 0.03, 0.158), (x, -0.05, 0.06), (x, -0.06, -0.12)], [0.012] * 4, k.iron)
        k.path([(x, -0.02, 0.1), (x + 0.03, -0.05, 0.05), (x, -0.07, 0.03), (x - 0.02, -0.04, 0.04)], [0.007] * 4, k.iron)
    for i in range(5):
        x = (i - 2) * 0.235
        posy(k, (x, 0.23, 0.02), 5, 0.13, 0.25 + 0.03 * (i % 2), ((k.bloom[0], k.linen[2]), (k.red[2], k.bloom[3]))[i % 2], 0.08)
    # Ivy falling over the front.
    for i in range(7):
        x = (i - 3) * 0.18
        k.creeper([(x, 0.25, 0.13), (x + 0.02, 0.2, 0.19), (x - 0.02, 0.02 - 0.05 * (i % 3), 0.18)], (0, 0, 1), 0.045, None, 70, 0.055)


def flowers_02(k):
    """A garland ring with a ribbon."""
    for turn in range(3):
        k.path([(math.cos(a) * (0.36 + 0.014 * math.sin(a * 6 + turn * 2)), 0.47 + math.sin(a) * (0.36 + 0.014 * math.sin(a * 6 + turn * 2)),
                 0.02 + 0.014 * math.cos(a * 6 + turn * 2.1)) for a in (i * math.tau / 34 for i in range(35))], [0.014] * 35, k.timber[turn])
    for i in range(190):
        a, r = i * 2.39996, 0.36 + 0.085 * math.sin(i * 1.7)
        k.leaf_at((math.cos(a) * r, 0.47 + math.sin(a) * r, 0.045 + 0.04 * abs(math.cos(i * 1.7))),
                  (math.cos(a) * (r - 0.36) * 6, math.sin(a) * (r - 0.36) * 6, 1), 0.055, k.ivy if i % 3 else k.leaf)
    for i in range(12):
        a = 2.5 + i * 0.27
        bloom(k, (math.cos(a) * 0.36, 0.47 + math.sin(a) * 0.36, 0.105), 0.085 - 0.004 * abs(i - 6), (k.bloom[0], k.linen[2], k.red[2])[i % 3], k.brass,
              (math.cos(a) * 0.3, math.sin(a) * 0.3, 1), 8, 2)
    for side in (-1, 1):
        k.cloth(lambda u, v, side=side: (0.25 + side * (0.02 + 0.05 * v) + (u - 0.5) * 0.06, 0.17 - v * 0.27, 0.115 + 0.012 * math.sin(v * 7)),
                k.red[1], 3, 10, 0.006)
        k.cushion((0.25 + side * 0.06, 0.18, 0.12), (0.12, 0.075, 0.045), k.red[0], 0.6, roll=side * 0.3)
    k.blob((0.25, 0.18, 0.135), (0.026, 0.028, 0.022), k.red[1], 2, 0)


def flowers_03(k):
    """Wisteria hanging from a rail."""
    k.path([(-0.86, 0.785, 0), (-0.3, 0.80, 0.01), (0.3, 0.78, -0.01), (0.86, 0.79, 0)], [0.034, 0.03, 0.032, 0.034], k.timber)
    k.path([(-0.8 + i * 0.133, 0.785 + 0.045 * math.sin(i * 1.5), 0.045 * math.cos(i * 1.5)) for i in range(13)], [0.014] * 13, k.timber[2])
    shades = [tone(f"Wisteria {i}", c) for i, c in enumerate(("7F63B8", "9A80CE", "BBA6E2", "DACDF0"))]
    for i in range(12):
        x = (i - 5.5) * 0.142
        long = 0.34 + 0.17 * abs(math.sin(i * 2.2))
        z = 0.05 + 0.03 * (i % 2)
        k.path([(x, 0.78, 0), (x, 0.72, z), (x, 0.74 - long, z)], [0.006] * 3, k.leaf)
        count = round(long * 110)
        for n in range(count):
            t = n / count
            a = n * 2.4
            r = 0.062 * (1 - t) ** 0.7 + 0.006
            k.blob((x + math.cos(a) * r, 0.72 - long * t, z + math.sin(a) * r), (0.021 - 0.009 * t,) * 3, shades[min(3, int(t * 3.2 + (n % 3) * 0.3))], 1, 0)
    for i in range(16):
        x = (i - 7.5) * 0.108
        s = 1 if i % 2 else -1
        k.frond((x, 0.80, 0.02), (x + s * 0.12, 0.74, 0.17), 0.06, k.leaf, 0.06, 6)


def flowers_04(k):
    """A hanging basket."""
    for i in range(6):
        r = 0.13 + 0.17 * math.sin((i + 0.5) / 6 * math.pi / 2)
        k.lathe((0, 0.02 + i * 0.05, 0), [(0, r - 0.02), (0.025, r + 0.004), (0.05, r)], k.plank[i % 3])
    k.lathe((0, 0.32, 0), [(0, 0.30), (0.012, 0.318), (0.026, 0.30), (0.015, 0.05)], k.timber[2])
    for i, a, c, s in around(3, 0.5):
        k.rod((c * 0.3, 0.33, s * 0.3), (0, 1.0, 0), 0.007, k.iron)
    k.path([(math.cos(a) * 0.045, 1.045 + math.sin(a) * 0.045, 0) for a in (i * math.tau / 16 for i in range(17))], [0.008] * 17, k.iron)
    posy(k, (0, 0.32, 0), 11, 0.24, 0.24, (k.bloom[0], k.linen[2], k.bloom[2]), 0.085)
    for i, a, c, s in around(9):
        low = 0.02 - 0.09 * (i % 3)
        k.creeper([(c * 0.26, 0.34, s * 0.26), (c * 0.34, 0.28, s * 0.34), (c * 0.33, low, s * 0.33)], (c, 0, s), 0.035, 0 if i % 3 == 0 else None, 60, 0.05)


def flowers_05(k):
    """Sunflowers in a crate."""
    trough(k, 0.76, 0.33, 0.5, boards=3)
    for x in (-0.36, 0.36):
        for z in (-0.235, 0.235):
            k.block((x, 0.175, z), (0.05, 0.35, 0.05), k.timber[0], 0.012)
    gold, amber = tone("Sunflower", "F0B429"), tone("Sunflower deep", "DB8F1F")
    seed = tone("Sunflower heart", "5A3522")
    for i, (x, z, top) in enumerate(((-0.24, 0.05, 0.93), (0.02, -0.08, 1.17), (0.25, 0.07, 1.0))):
        head = (x * 1.1, top, z + 0.07)
        k.path([(x * 0.8, 0.29, z), (x, top * 0.65, z - 0.02), (x * 1.1, top - 0.02, z)], [0.022, 0.019, 0.015], k.leaf[0])
        out = (0.12 * (i - 1), 0.22, 1)
        bloom(k, head, 0.205, amber, seed, out, 15)
        bloom(k, (head[0], head[1], head[2] + 0.014), 0.175, gold, seed, out, 13)
        for n in range(4):
            a = n * 2.0 + i
            y = 0.4 + n * 0.12
            k.broad((x * 0.9, y, z), (x * 0.9 + math.cos(a) * 0.2, y + 0.04, z + math.sin(a) * 0.17), 0.075, k.ivy, 0.06)


def flowers_06(k):
    """Lilac in a blue vase."""
    blue = tone("Delft glaze", "46699A", 0.3)
    k.vessel((0, 0, 0), [(0, 0.11), (0.02, 0.12), (0.035, 0.105), (0.15, 0.165), (0.27, 0.178), (0.38, 0.13), (0.45, 0.085), (0.54, 0.105)], blue)
    k.lathe((0, 0.2, 0), [(0, 0.172), (0.004, 0.182), (0.06, 0.186), (0.064, 0.176)], k.linen[2])
    shades = [tone(f"Lilac {i}", c) for i, c in enumerate(("8E74C4", "AD95D8", "CFBEEA"))]
    for i in range(6):
        a, r = i * 2.4, 0.06 + 0.026 * i
        c, s = math.cos(a), math.sin(a)
        head = (c * r, 0.70 - 0.012 * i, s * r)
        k.path([(c * 0.02, 0.5, s * 0.02), head], [0.008, 0.007], k.timber)
        for n in range(46):
            t = n / 46
            b = n * 2.4
            w = 0.068 * (1 - t) ** 0.75
            k.blob((head[0] + math.cos(b) * w + c * 0.05 * t, head[1] + 0.2 * t, head[2] + math.sin(b) * w + s * 0.05 * t), (0.018,) * 3, shades[(n + i) % 3], 1, 0)
        k.broad((c * r * 0.6, 0.6, s * r * 0.6), (c * (r + 0.17), 0.64, s * (r + 0.17)), 0.05, k.ivy, 0.05)


def flowers_07(k):
    """An arch of roses on two timber posts."""
    for side in (-1, 1):
        x = side * 0.67
        for z in (-0.09, 0.09):
            k.block((x, 0.85, z), (0.06, 1.62, 0.05), k.timber[0], 0.012)
        for i in range(6):
            k.block((x, 0.28 + i * 0.25, 0), (0.035, 0.035, 0.2), k.plank[2], 0.008)
        k.block((x, 0.04, 0), (0.2, 0.08, 0.42), k.stone, 0.025)
    bow = [(math.cos(a) * 0.67, 1.6 + math.sin(a) * 0.62) for a in (math.pi * i / 16 for i in range(17))]
    for z in (-0.09, 0.09):
        k.path([(x, y, z) for x, y in bow], [0.03] * 17, k.timber[2])
    for x, y in bow[1::2]:
        k.rod((x, y, -0.14), (x, y, 0.14), 0.016, k.plank[2])
    for side in (-1, 1):
        k.creeper([(side * 0.70, 0.08, 0.12), (side * 0.64, 0.6, 0.15), (side * 0.70, 1.1, 0.12), (side * 0.67, 1.6, 0.14)], (side * 0.3, 0.2, 1), 0.09, None, 70, 0.07)
        k.creeper([(side * x, y + 0.02, 0.10) for x, y in bow[:9]], (side * 0.2, 0.8, 0.8), 0.11, None, 80, 0.07)
    for i in range(23):
        a = math.pi * (i + 0.5) / 23
        x, y = math.cos(a) * 0.67, 1.62 + math.sin(a) * 0.62
        bloom(k, (x + 0.03 * math.sin(i * 5), y + 0.03 * math.cos(i * 3), 0.17), 0.085 if i % 2 else 0.068, (k.bloom[0], k.linen[2], k.red[2])[i % 3], k.brass,
              (math.cos(a) * 0.5, 0.4, 1), 8, 2)
    for side in (-1, 1):
        for i in range(5):
            bloom(k, (side * (0.67 + 0.05 * (i % 2)), 0.4 + i * 0.26, 0.19), 0.07, (k.bloom[0], k.linen[2])[i % 2], k.brass, (side * 0.3, 0.3, 1), 8, 2)


def flowers_08(k):
    """Daisies in a trug."""
    for i in range(5):
        # Bent slats running the length of it, highest at the sides.
        s = (i - 2) / 2
        z, y = s * 0.17, 0.05 + 0.13 * s * s
        k.path([(-0.42, y + 0.06, z), (-0.3, y, z), (0.3, y, z), (0.42, y + 0.06, z)], [0.02, 0.026, 0.026, 0.02], k.plank[i % 3], 10)
    for z in (-0.185, 0.185):
        k.path([(-0.43, 0.21, z), (0.43, 0.21, z)], [0.02, 0.02], k.timber[2])
    for x in (-0.43, 0.43):
        k.rod((x, 0.21, -0.185), (x, 0.21, 0.185), 0.02, k.timber[2])
    k.block((0, 0.15, 0), (0.78, 0.07, 0.32), tone("Potting soil", "3B2A1E"), 0.03)
    k.path([(0, 0.2 + 0.27 * math.sin(a), 0.2 * math.cos(a)) for a in (math.pi * i / 14 for i in range(15))], [0.016] * 15, k.timber[2])
    for i in range(26):
        x, z = k.rng.uniform(-0.36, 0.36), k.rng.uniform(-0.13, 0.13)
        top = 0.30 + 0.09 * k.rng.random() - 0.04 * abs(x)
        k.rod((x * 0.9, 0.17, z), (x, top, z), 0.005, k.leaf)
        bloom(k, (x, top, z), 0.062, k.linen[2], k.bloom[3], (x * 0.4, 1, 0.5 + z), 11)
        for n in range(3):
            a = n * 2.1 + i
            k.broad((x, 0.18, z), (x + math.cos(a) * 0.08, 0.24, z + math.sin(a) * 0.07), 0.014, k.leaf, 0.02)


def flowers_09(k):
    """A trellis of climbing flowers in a box."""
    trough(k, 0.76, 0.2, 0.28)
    for i in range(4):
        x = (i - 1.5) * 0.2
        k.block((x, 0.84, 0), (0.035, 1.32, 0.03), k.plank[i % 3], 0.008)
        k.lathe((x, 1.49, 0), [(0, 0.024), (0.05, 0.002)], k.plank[i % 3], 4, math.pi / 4)
    for i in range(6):
        k.block((0, 0.34 + i * 0.205, 0.022), (0.74, 0.03, 0.02), k.timber[2], 0.006)
    k.creeper([(-0.2, 0.18, 0.05), (-0.3, 0.6, 0.05), (-0.12, 1.0, 0.05), (-0.26, 1.4, 0.05)], (0, 0.2, 1), 0.10, None, 70, 0.07)
    k.creeper([(0.22, 0.18, 0.05), (0.1, 0.55, 0.05), (0.28, 0.95, 0.05), (0.1, 1.3, 0.05)], (0, 0.2, 1), 0.10, None, 70, 0.07)
    for i in range(17):
        x = (-0.21 if i % 2 else 0.18) + k.rng.uniform(-0.11, 0.11)
        bloom(k, (x, 0.36 + i * 0.068, 0.125), 0.08, (k.bloom[0], k.linen[2], k.bloom[3])[i % 3], k.brass, (x * 0.6, 0.35, 1), 8, 2)


def flowers_10(k):
    """A flower seller's barrow."""
    for i in range(3):
        for z in (-0.33, 0.33):
            k.block((0, 0.30 + i * 0.085, z), (1.04 + i * 0.02, 0.08, 0.03), k.teal[i % 3], 0.01)
        for x in (-0.52, 0.52):
            k.block((x * (1 + 0.01 * i), 0.30 + i * 0.085, 0), (0.03, 0.08, 0.64), k.teal[(i + 1) % 3], 0.01)
    k.block((0, 0.26, 0), (1.02, 0.04, 0.64), k.timber[0], 0.01)
    k.block((0, 0.455, 0), (0.98, 0.04, 0.62), tone("Potting soil", "3B2A1E"), 0.01)
    k.rod((-0.22, 0.287, -0.42), (-0.22, 0.287, 0.42), 0.022, k.iron)
    for z in (-0.39, 0.39):
        k.path([(-0.22 + math.cos(a) * 0.24, 0.287 + math.sin(a) * 0.24, z) for a in (i * math.tau / 28 for i in range(29))], [0.026] * 29, k.timber[2])
        k.path([(-0.22 + math.cos(a) * 0.262, 0.287 + math.sin(a) * 0.262, z) for a in (i * math.tau / 28 for i in range(29))], [0.011] * 29, k.iron)
        for i, a, c, s in around(8):
            k.rod((-0.22, 0.287, z), (-0.22 + c * 0.23, 0.287 + s * 0.23, z), 0.014, k.plank[2])
        k.rod((-0.22, 0.287, z - 0.045), (-0.22, 0.287, z + 0.045), 0.05, k.timber[0], 18)
        k.rod((-0.22, 0.287, z + 0.045), (-0.22, 0.287, z + 0.055), 0.026, k.brass)
    for z in (-0.27, 0.27):
        k.path([(0.3, 0.28, z), (0.62, 0.38, z), (0.95, 0.50, z)], [0.026, 0.026, 0.02], k.timber[2])
        k.lathe((0.41, 0, z), [(0, 0.022), (0.02, 0.03), (0.26, 0.028)], k.timber[2])
        k.path([(0.86, 0.468, z), (0.96, 0.504, z)], [0.027, 0.027], k.red[1])
    for i in range(8):
        x, z = ((i % 4) - 1.5) * 0.24, 0.15 if i < 4 else -0.15
        colours = ((k.bloom[0], k.red[2]), (k.linen[2], k.bloom[3]), (k.bloom[2], k.linen[2]), (k.red[0], k.bloom[3]))[(i + i // 4) % 4]
        posy(k, (x, 0.46, z), 5, 0.13, 0.27 + 0.03 * (i % 2), colours, 0.088)


# ---------------------------------------------------------------------------
# Small pieces.


def leaf_mark(k, at, size, mat, tilt=0.0):
    x, y, z = at
    for i in range(-3, 4):
        a = i * 0.52
        far = size * (1 - abs(i) * 0.16)
        k.broad((x, y, z), (x + math.sin(a) * far, y + math.cos(a) * far, z - math.cos(a) * far * tilt), size * 0.10, mat, 0.0)
    k.rod((x, y, z), (x, y - size * 0.35, z + size * 0.35 * tilt), 0.006, mat)


def accents_01(k):
    """A folding chalkboard."""
    slate = tone("Slate board", "38423F")
    for side in (-1, 1):
        lean = -side * 0.27
        for x in (-0.355, 0.355):
            k.block((x, 0.58, side * 0.155), (0.06, 1.18, 0.045), k.timber[0], 0.012, pitch=lean)
        for y in (0.16, 1.07):
            k.block((0, y, side * (0.155 - (y - 0.58) * 0.275)), (0.68, 0.07, 0.04), k.timber[2], 0.012, pitch=lean)
        k.block((0, 0.615, side * 0.146), (0.66, 0.86, 0.02), slate, 0.004, pitch=lean)
    for x in (-0.28, 0.28):
        k.blob((x, 1.145, 0), (0.03, 0.02, 0.03), k.brass, 1, 0)
    for x in (-0.36, 0.36):
        k.rod((x, 0.34, -0.21), (x, 0.34, 0.21), 0.006, k.iron)
    chalk = k.linen[2]

    def on(x, y):
        return (x, y, 0.166 - (y - 0.615) * 0.277)

    leaf_mark(k, on(0, 0.46), 0.22, tone("Chalk green", "A9C98A"), 0.277)
    k.path([on(-0.26, 0.24), on(0.26, 0.24)], [0.005, 0.005], chalk)
    for s in (-1, 1):
        k.path([on(s * 0.29, 0.98), on(s * 0.29, 0.9)], [0.005, 0.005], chalk)
        k.path([on(s * 0.29, 0.98), on(s * 0.22, 0.98)], [0.005, 0.005], chalk)


def accents_02(k):
    """A round wall clock."""
    k.rod((0, 0.422, -0.05), (0, 0.422, 0.03), 0.4, k.timber[0], 40)
    k.path([(math.cos(a) * 0.375, 0.422 + math.sin(a) * 0.375, 0.035) for a in (i * math.tau / 40 for i in range(41))], [0.034] * 41, k.timber[2])
    k.rod((0, 0.422, 0.03), (0, 0.422, 0.042), 0.35, k.linen[2], 40)
    k.path([(math.cos(a) * 0.338, 0.422 + math.sin(a) * 0.338, 0.046) for a in (i * math.tau / 40 for i in range(41))], [0.008] * 41, k.brass)
    for i, a, c, s in around(12):
        k.block((s * 0.28, 0.422 + c * 0.28, 0.046), (0.022 if i % 3 == 0 else 0.012, 0.07 if i % 3 == 0 else 0.04, 0.008), k.iron, 0.002, roll=a)
    for a, far, w in ((5.25, 0.17, 0.014), (0.95, 0.25, 0.01)):
        k.path([(-math.sin(a) * 0.04, 0.422 - math.cos(a) * 0.04, 0.058), (math.sin(a) * far * 0.6, 0.422 + math.cos(a) * far * 0.6, 0.058),
                (math.sin(a) * far, 0.422 + math.cos(a) * far, 0.058)], [w * 0.6, w, 0.003], k.iron)
    k.blob((0, 0.422, 0.062), (0.024, 0.024, 0.014), k.brass, 2, 0)


def accents_03(k):
    """A copper ship's lantern."""
    copper = tone("Bright copper", "C27A4E", 0.35)
    light = glow("Lit lantern", "FFC766", 0.9)
    k.lathe((0, 0, 0), [(0, 0.19), (0.02, 0.205), (0.05, 0.2), (0.07, 0.16), (0.1, 0.17)], copper)
    k.lathe((0, 0.1, 0), [(0, 0.125), (0.1, 0.15), (0.3, 0.15), (0.42, 0.125)], light)
    for i, a, c, s in around(8):
        k.path([(c * 0.165, 0.09, s * 0.165), (c * 0.178, 0.3, s * 0.178), (c * 0.155, 0.53, s * 0.155)], [0.009] * 3, copper)
    for y in (0.22, 0.38):
        k.path([(math.cos(a) * 0.178, y, math.sin(a) * 0.178) for a in (i * math.tau / 30 for i in range(31))], [0.007] * 31, copper)
    k.lathe((0, 0.52, 0), [(0, 0.17), (0.02, 0.215), (0.045, 0.21), (0.10, 0.13), (0.16, 0.095), (0.2, 0.05), (0.235, 0.06), (0.25, 0.02)], copper)
    k.path([(math.cos(a) * 0.09, 0.80 + math.sin(a) * 0.09, 0) for a in (i * math.tau / 22 for i in range(23))], [0.011] * 23, copper)


def accents_04(k):
    """A rack of preserves."""
    for x in (-0.63, 0.63):
        k.block((x, 0.73, 0), (0.05, 1.46, 0.4), k.timber[0], 0.016)
    k.boards((0, 0.74, -0.19), (1.22, 1.36, 0.02), k.plank, 7, "y", 0.004, 0.004)
    for j in range(4):
        y = 0.1 + j * 0.42
        k.block((0, y, 0), (1.22, 0.035, 0.38), k.plank[0], 0.01)
        k.block((0, y + 0.05, 0.185), (1.22, 0.022, 0.02), k.timber[2], 0.006)
    k.block((0, 1.46, 0), (1.36, 0.045, 0.44), k.timber[2], 0.014)
    fills = [tone(f"Preserve {i}", c, 0.35) for i, c in enumerate(("A8323A", "E09A2F", "6E3F6B", "7E9A3F", "D8683A"))]
    check = (k.red[2], k.linen[2], k.teal[2])
    for j in range(3):
        for i in range(5):
            x, y = (i - 2) * 0.23, 0.118 + j * 0.42
            k.lathe((x, y, 0.02), [(0, 0.075), (0.012, 0.086), (0.16, 0.086), (0.19, 0.066), (0.21, 0.066)], fills[(i * 2 + j) % 5])
            # A cloth cap tied over the lid.
            k.lathe((x, y + 0.195, 0.02), [(0, 0.10), (0.012, 0.082), (0.02, 0.074), (0.045, 0.074), (0.055, 0.05)], check[(i + j) % 3])
            k.lathe((x, y + 0.208, 0.02), [(0, 0.076), (0.004, 0.082), (0.01, 0.076)], k.brass)
            k.block((x, y + 0.085, 0.105), (0.085, 0.06, 0.008), k.linen[2], 0.003)
    for x in (-0.4, 0.4):
        k.pot(x, 0.0, 0.8, 1.482)


def accents_05(k):
    """A slatted garden bench with cast ends."""
    for x in (-0.66, 0.66):
        for path in ([(x, 0, 0.23), (x, 0.24, 0.2), (x, 0.46, 0.24)], [(x, 0, -0.26), (x, 0.24, -0.2), (x, 0.46, -0.19), (x, 1.0, -0.31)],
                     [(x, 0.46, 0.24), (x, 0.46, -0.19)], [(x, 0.46, 0.22), (x, 0.66, 0.25), (x, 0.70, 0.12), (x, 0.70, -0.23)]):
            k.path(path, [0.022] * len(path), k.teal[1])
        k.path([(x, 0.46 - 0.10 + math.sin(a) * r, math.cos(a) * r) for a, r in ((i * 0.6, 0.095 - 0.007 * i) for i in range(11))], [0.011] * 11, k.teal[1])
        k.path([(x, 0.70, 0.13), (x, 0.70, -0.22)], [0.03, 0.03], k.plank[2])
    for j in range(5):
        k.block((0, 0.492, (j - 2) * 0.096 + 0.02), (1.6, 0.036, 0.083), k.plank[j % 3], 0.012)
    for j in range(4):
        y = 0.62 + j * 0.115
        k.block((0, y, -0.205 - (y - 0.5) * 0.21), (1.6, 0.095, 0.03), k.plank[(j + 1) % 3], 0.012, pitch=-0.21)


def accents_06(k):
    """A bistro table laid for two."""
    for i, a, c, s in around(3, 0.5):
        k.path([(c * 0.33, 0.015, s * 0.33), (c * 0.22, 0.08, s * 0.22), (c * 0.08, 0.13, s * 0.08), (0, 0.24, 0)], [0.026, 0.02, 0.022, 0.026], k.iron)
        k.path([(c * 0.03, 0.55, s * 0.03), (c * 0.2, 0.68, s * 0.2), (c * 0.34, 0.75, s * 0.34)], [0.014] * 3, k.iron)
    k.lathe((0, 0.18, 0), [(0, 0.026), (0.16, 0.026), (0.18, 0.045), (0.2, 0.026), (0.56, 0.026)], k.iron)
    k.lathe((0, 0.75, 0), [(0, 0.50), (0.01, 0.525), (0.035, 0.53), (0.05, 0.51)], k.plank[2])
    k.lathe((0, 0.765, 0), [(0, 0.531), (0.006, 0.54), (0.014, 0.531)], k.brass)

    def drape(u, v):
        # A small square of check laid corner to the front.
        x, z = (u - 0.5) * 0.62, (v - 0.5) * 0.62
        return ((x - z) * 0.707, 0.806 + 0.002 * math.sin(x * 30), (x + z) * 0.707)

    k.cloth(drape, lambda u, v: k.red[2] if (int(u * 8) + int(v * 8)) % 2 else k.linen[2], 16, 16, 0.006)
    k.lathe((0, 0.81, 0), [(0, 0.045), (0.015, 0.055), (0.08, 0.06), (0.13, 0.03), (0.16, 0.036)], k.teal[2])
    posy(k, (0, 0.96, 0), 4, 0.07, 0.15, (k.linen[2], k.bloom[3]), 0.055)
    for s in (-1, 1):
        k.lathe((s * 0.28, 0.80, 0.1), [(0, 0.05), (0.006, 0.085), (0.014, 0.09)], k.linen[2])
        k.vessel((s * 0.28, 0.812, 0.1), [(0, 0.03), (0.01, 0.036), (0.06, 0.05)], k.linen[2], soil=False)
        k.lathe((s * 0.28, 0.858, 0.1), [(0, 0.043), (0.004, 0.02)], tone("Coffee", "4A2C1C", 0.3))


def accents_07(k):
    """Three candles on a tray."""
    k.cushion((0, 0.03, 0), (0.9, 0.05, 0.42), k.timber[2], 0.35)
    k.path([(math.copysign(abs(math.cos(a)) ** 0.35, math.cos(a)) * 0.43, 0.055, math.copysign(abs(math.sin(a)) ** 0.35, math.sin(a)) * 0.19)
            for a in (i * math.tau / 48 for i in range(49))], [0.018] * 49, k.timber[0])
    flame = glow("Lit candle", "FFB850", 1.4)
    for x, z, h, r in ((-0.24, 0.03, 0.27, 0.085), (0.02, -0.04, 0.48, 0.09), (0.26, 0.03, 0.35, 0.08)):
        k.lathe((x, 0.055, z), [(0, 0.115), (0.012, 0.12), (0.02, 0.10)], k.brass)
        k.lathe((x, 0.07, z), [(0, r * 0.98), (h * 0.5, r), (h - 0.02, r * 0.99), (h, r * 0.9), (h - 0.012, r * 0.6), (h - 0.018, 0.01)], k.linen[2])
        # Wax that ran and set.
        for i, a, c, s in around(5, x * 9):
            long = 0.05 + 0.07 * abs(math.sin(i * 2 + x * 7))
            k.path([(x + c * r * 0.93, 0.07 + h - 0.006, z + s * r * 0.93), (x + c * r * 1.03, 0.06 + h - long * 0.5, z + s * r * 1.03), (x + c * r * 1.02, 0.07 + h - long, z + s * r * 1.02)],
                   [0.012, 0.011, 0.015], k.linen[2])
        k.rod((x, 0.04 + h, z), (x, 0.09 + h, z), 0.005, k.iron)
        k.flame((x, 0.085 + h, z), 0.115, flame)
    for i in range(9):
        a = i * 2.4
        k.broad((-0.36 + 0.09 * i, 0.06, 0.13 * (-1) ** i), (-0.36 + 0.09 * i + math.cos(a) * 0.07, 0.075, 0.13 * (-1) ** i + math.sin(a) * 0.05), 0.02, k.ivy, 0.015)


def accents_08(k):
    """A stack of books and a mug."""
    y = 0.0
    for i, (w, h, d, mat, yaw) in enumerate(((0.62, 0.12, 0.46, k.red[1], 0.05), (0.57, 0.10, 0.42, k.teal[0], -0.09), (0.52, 0.12, 0.39, k.tile[2], 0.12))):
        for up in (0.009, h - 0.009):
            k.block((0, y + up, 0), (w, 0.018, d), mat, 0.006, yaw=yaw)
        c, s = math.cos(yaw), math.sin(yaw)
        k.block((0, y + h / 2, 0), (w - 0.03, h - 0.034, d - 0.04), k.linen[2], 0.003, yaw=yaw)
        # The spine runs along the back, rounded and banded.
        back = d / 2 - 0.012
        for n in range(5):
            k.block((s * -back, y + h * (0.14 + 0.18 * n), -c * back), (w, h * 0.19, 0.026), mat, 0.006, yaw=yaw)
        for u in (-0.3, 0.3):
            k.block((u * w * c - s * (back + 0.01), y + h / 2, -u * w * s - c * (back + 0.01)), (0.02, h * 0.98, 0.02), k.brass, 0.004, yaw=yaw)
        y += h
    k.block((0.16, y - 0.05, 0.215), (0.03, 0.11, 0.004), k.red[0], 0.001)
    k.vessel((0, y, 0), [(0, 0.085), (0.012, 0.10), (0.08, 0.108), (0.2, 0.105)], k.linen[1], soil=False)
    for h in (0.05, 0.075):
        k.lathe((0, y + h, 0), [(0, 0.106), (0.005, 0.111), (0.01, 0.106)], k.teal[0])
    k.lathe((0, y + 0.165, 0), [(0, 0.094), (0.004, 0.03)], tone("Coffee", "4A2C1C", 0.3))
    k.path([(0.095, y + 0.16, 0), (0.17, y + 0.165, 0), (0.185, y + 0.1, 0), (0.15, y + 0.045, 0), (0.1, y + 0.045, 0)], [0.015] * 5, k.linen[1])


def accents_09(k):
    """Bulbs strung along a branch."""
    k.path([(-0.9, 0.74, 0), (-0.4, 0.77, 0.015), (0.1, 0.75, 0), (0.55, 0.775, -0.01), (0.9, 0.75, 0)], [0.026, 0.034, 0.03, 0.028, 0.02], k.timber)
    for x, s in ((-0.55, 1), (0.3, -1), (0.7, 1)):
        k.path([(x, 0.765, 0), (x + s * 0.06, 0.83, 0.02), (x + s * 0.07, 0.87, 0.02)], [0.014, 0.01, 0.005], k.timber)
        for n in range(4):
            k.broad((x + s * 0.06, 0.83 + n * 0.01, 0.02), (x + s * (0.06 + 0.06 * math.cos(n)), 0.87 + 0.03 * (n % 2), 0.02 + 0.06 * math.sin(n * 2)), 0.017, k.leaf, 0.01)
    warm = glow("Lit bulb", "FFCB74", 1.5)
    for j in range(7):
        x = (j - 3) * 0.253
        y = 0.425 - 0.149 * math.cos(j * 1.047 - 3.141)
        k.rod((x, 0.76, 0), (x, y, 0), 0.006, k.iron)
        k.lathe((x, y - 0.05, 0), [(0, 0.03), (0.02, 0.034), (0.05, 0.034), (0.075, 0.012)], k.brass)
        k.lathe((x, y - 0.21, 0), [(0, 0.008), (0.015, 0.038), (0.05, 0.062), (0.09, 0.063), (0.13, 0.042), (0.165, 0.028)], warm)
        k.path([(x - 0.045, 0.785, 0.02), (x, 0.79, 0.03), (x + 0.045, 0.785, 0.02)], [0.007] * 3, k.iron)


def accents_10(k):
    """A crate of apples."""
    for x in (-0.5, 0.5):
        for j in range(3):
            k.block((x, 0.09 + j * 0.155, 0), (0.028, 0.14, 0.62), k.plank[(j + 1) % 3], 0.01)
        for z in (-0.29, 0.29):
            k.block((x * 0.95, 0.25, z), (0.05, 0.49, 0.05), k.timber[0], 0.012)
    for z in (-0.33, 0.33):
        for j in range(3):
            k.block((0, 0.09 + j * 0.155, z), (1.08, 0.14, 0.028), k.plank[(j + (z > 0)) % 3], 0.01)
    k.block((0, 0.03, 0), (1.0, 0.04, 0.62), k.timber[1], 0.008)
    k.cushion((0, 0.36, 0), (0.98, 0.16, 0.6), k.plank[2], 0.3)
    skins = [tone(f"Apple {i}", c, 0.4) for i, c in enumerate(("B8322C", "CC4A34", "A9B544", "D8763C"))]
    for j in range(4):
        for i in range(3):
            x, z = (j - 1.5) * 0.232 + 0.02 * (i % 2), (i - 1) * 0.185
            y = 0.43 + 0.05 * math.sin(j * 3 + i * 5)
            k.lathe((x, y, z), [(0.0, 0.045), (0.02, 0.08), (0.08, 0.112), (0.13, 0.108), (0.175, 0.07), (0.178, 0.04), (0.16, 0.008)], skins[(j * 2 + i) % 4])
            k.path([(x, y + 0.155, z), (x + 0.012, y + 0.205, z)], [0.006, 0.008], k.timber[1])
            if (i + j) % 2:
                k.broad((x + 0.005, y + 0.18, z), (x + 0.075, y + 0.205, z + 0.03), 0.02, k.leaf, 0.015)
    for x, z in ((-0.12, 0.09), (0.13, -0.08)):
        k.lathe((x, 0.55, z), [(0.0, 0.045), (0.02, 0.08), (0.08, 0.112), (0.13, 0.108), (0.175, 0.07), (0.178, 0.04), (0.16, 0.008)], skins[1 if x > 0 else 0])
        k.path([(x, 0.705, z), (x + 0.012, 0.755, z)], [0.006, 0.008], k.timber[1])


# ---------------------------------------------------------------------------
# Prints and neon. `src/farm/signs.json` letters them: prints below 0.26 at 0.063 out,
# neon at 0.126 out.


def cut(k, points, z, mat):
    """A flat shape of cut paper, facing the front."""
    k.c.face([P(x, y, z) for x, y in points], mat)


def oval(x, y, rx, ry=None, n=40, start=0.0, sweep=math.tau):
    ry = rx if ry is None else ry
    return [(x + math.cos(start + sweep * i / n) * rx, y + math.sin(start + sweep * i / n) * ry) for i in range(n + (sweep < math.tau))]


def paper_leaf(k, at, turn, long, wide, z, mat, rib=None):
    """A leaf from `at`, pointing `turn` clockwise of straight up."""
    c, s = math.cos(turn), math.sin(turn)
    side = [(math.sin(math.pi * t ** 0.8) * wide, long * t) for t in (i / 10 for i in range(11))]
    shape = side + [(-x, y) for x, y in reversed(side[1:-1])]
    cut(k, [(at[0] + x * c + y * s, at[1] - x * s + y * c) for x, y in reversed(shape)], z, mat)
    if rib:
        thin = [(-0.003, 0), (0.003, 0), (0.001, long * 0.86), (-0.001, long * 0.86)]
        cut(k, [(at[0] + x * c + y * s, at[1] - x * s + y * c) for x, y in thin], z + 0.0015, rib)


LEFT, RIGHT, LOW, HIGH = -0.345, 0.345, 0.305, 1.06


def ridge(k, height, z, mat, steps=48):
    """Everything below the line `height(x)`, in the picture's window."""
    xs = [LEFT + (RIGHT - LEFT) * i / steps for i in range(steps + 1)]
    for a, b in zip(xs, xs[1:]):
        ya, yb = (min(HIGH, max(LOW, height(x))) for x in (a, b))
        if max(ya, yb) > LOW:
            cut(k, [(a, LOW), (b, LOW), (b, yb + 1e-4), (a, ya + 1e-4)], z, mat)


def framed(k, frame, mount, field):
    """A moulded frame round a mount, with the picture's own ground in its window."""
    k.block((0, 0.576, -0.012), (0.84, 1.12, 0.03), k.timber[1], 0.004)
    for x in (-0.412, 0.412):
        k.block((x, 0.576, 0.006), (0.044, 1.15, 0.062), frame, 0.012)
        k.block((x * 0.94, 0.576, 0.012), (0.012, 1.07, 0.04), k.brass, 0.004)
    for y in (0.023, 1.129):
        k.block((0, y, 0.006), (0.866, 0.044, 0.062), frame, 0.012)
        k.block((0, 0.576 + (y - 0.576) * 0.956, 0.012), (0.78, 0.012, 0.04), k.brass, 0.004)
    k.block((0, 0.576, 0.01), (0.80, 1.08, 0.012), mount, 0.002)
    cut(k, [(LEFT, LOW), (RIGHT, LOW), (RIGHT, HIGH), (LEFT, HIGH)], 0.018, field)


def ink(name, colour):
    return tone(f"Print {name}", colour, 0.95)


def poster_01(k):
    """Bloom."""
    framed(k, k.timber[0], ink("plum", "5B3352"), ink("rose", "E9C3B4"))
    cut(k, oval(0.02, 0.72, 0.27), 0.0195, ink("blush", "F3DCC9"))
    greens = ink("fern", "5F7D4E"), ink("moss", "87A065")
    for i, (x, y, size, mat) in enumerate(((-0.13, 0.56, 0.15, ink("coral", "D9694F")), (0.15, 0.62, 0.13, ink("gold", "E3A33C")), (0.0, 0.86, 0.17, ink("cherry", "B5435A")))):
        cut(k, [(x - 0.005, y), (x * 0.3 - 0.005, LOW), (x * 0.3 + 0.007, LOW), (x + 0.006, y)], 0.021, greens[0])
        for n in range(3):
            paper_leaf(k, (x * (0.5 + 0.15 * n), LOW + (y - LOW) * (0.25 + 0.2 * n)), (-1) ** n * 1.0, 0.13, 0.03, 0.022 + 0.0005 * n, greens[n % 2], greens[(n + 1) % 2])
        for row, (count, far) in enumerate(((9, 1.0), (9, 0.68))):
            for n in range(count):
                paper_leaf(k, (x, y), n * math.tau / count + row * 0.35, size * far, size * 0.21 * far, 0.026 + 0.003 * i + 0.0015 * row + 0.0001 * n, mat if row == 0 else ink("petal", "F6E3CF"))
        cut(k, oval(x, y, size * 0.24), 0.031 + 0.003 * i, ink("heart", "6B3A26"))
        for n in range(9):
            cut(k, oval(x + math.cos(n * 2.4) * size * 0.05 * math.sqrt(n), y + math.sin(n * 2.4) * size * 0.05 * math.sqrt(n), size * 0.028, n=8), 0.032 + 0.003 * i, ink("gold", "E3A33C"))


def poster_02(k):
    """High Tide."""
    framed(k, k.timber[2], ink("navy", "2B4562"), ink("dusk", "F0CFA0"))
    cut(k, oval(0.1, 0.80, 0.16), 0.020, ink("sun", "E58A4A"))
    cut(k, oval(0.1, 0.80, 0.125), 0.021, ink("low sun", "F0A95B"))
    seas = ("8FB9B4", "5C98A0", "3F7689", "2F5B75", "264863")
    for i, c in enumerate(seas):
        ridge(k, lambda x, i=i: 0.72 - i * 0.085 + 0.024 * math.sin(x * (13 - i) + i * 1.9), 0.0225 + i * 0.002, ink(f"sea {i}", c))
        k.path([(LEFT + 0.02 + n * 0.05, 0.722 - i * 0.085 + 0.024 * math.sin((LEFT + 0.02 + n * 0.05) * (13 - i) + i * 1.9), 0.0225 + i * 0.002) for n in range(14)], [0.003] * 14, ink("foam", "F4EBD8"), 5)
    for x, y, s in ((-0.2, 0.93, 1), (-0.1, 0.98, 0.7), (-0.25, 0.86, 0.6)):
        for side in (-1, 1):
            k.path([(x, y, 0.022), (x + side * 0.02 * s, y + 0.014 * s, 0.022), (x + side * 0.045 * s, y + 0.004 * s, 0.022)], [0.0035, 0.003, 0.001], ink("gull", "3D4A55"), 5)


def poster_03(k):
    """Solstice."""
    framed(k, k.timber[0], ink("rust", "A44A32"), ink("sand", "EFD3A2"))
    for n in range(24):
        a = n * math.tau / 24
        far = 0.31 if n % 2 else 0.255
        c, s = math.cos(a), math.sin(a)
        cut(k, [(0.165 * c + 0.016 * s, 0.70 + 0.165 * s - 0.016 * c), (far * c, 0.70 + far * s), (0.165 * c - 0.016 * s, 0.70 + 0.165 * s + 0.016 * c)], 0.0205, ink("ray", "D8703A") if n % 2 else ink("gold", "E3A33C"))
    for i, (r, c) in enumerate(((0.155, "D8703A"), (0.135, "F2B752"), (0.10, "F7CE7C"))):
        cut(k, oval(0, 0.70, r), 0.022 + i * 0.0015, ink(f"disc {i}", c))
    for i, c in enumerate(("B8663F", "8E4A35")):
        ridge(k, lambda x, i=i: 0.43 - i * 0.06 + 0.035 * math.sin(x * 7 + i * 2.4), 0.0265 + i * 0.0015, ink(f"dune {i}", c))


def poster_04(k):
    """Night Sky."""
    framed(k, k.timber[2], ink("ink", "20283C"), ink("night", "2F3D5E"))
    pale, gold = ink("moonlight", "F1E6C8"), ink("gold", "E3A33C")
    for r in (0.27, 0.2):
        k.path([(math.cos(a) * r, 0.72 + math.sin(a) * r, 0.02) for a in (i * math.tau / 44 for i in range(45))], [0.0028] * 45, gold, 5)
    cut(k, oval(0, 0.72, 0.105), 0.021, ink("planet", "C98BA6"))
    for i, y in enumerate((0.76, 0.715, 0.672)):
        half = math.sqrt(max(0, 0.105 ** 2 - (y - 0.72) ** 2)) * 0.97
        cut(k, [(-half, y - 0.007), (half, y - 0.007), (half, y + 0.007), (-half, y + 0.007)], 0.022, ink("band", "E6B9BE"))
    k.path([(math.cos(a) * 0.175, 0.72 + math.sin(a) * 0.045 + math.cos(a) * 0.045, 0.026) for a in (i * math.tau / 40 for i in range(41))], [0.005] * 41, pale, 6)
    for n, r, size in ((0, 0.27, 0.021), (2, 0.2, 0.016), (4, 0.27, 0.014)):
        cut(k, oval(math.cos(n) * r, 0.72 + math.sin(n) * r, size, n=20), 0.024, ink("small moon", "8FB9B4"))
    for i in range(30):
        x, y, s = LEFT + 0.03 + (i * 0.618 % 1) * 0.63, LOW + 0.03 + (i * 0.7549 % 1) * 0.69, 0.006 + 0.012 * (i % 5 == 0)
        cut(k, [(x + math.cos(n * math.pi / 4) * s * (1 if n % 2 == 0 else 0.35), y + math.sin(n * math.pi / 4) * s * (1 if n % 2 == 0 else 0.35)) for n in range(8)], 0.0195, pale)


def poster_05(k):
    """The Grove: one leaf over ranks of hills."""
    framed(k, k.timber[0], ink("pine", "2F5146"), ink("mist", "DDE3C4"))
    cut(k, oval(0, 0.76, 0.24), 0.0195, ink("pale sun", "F0D58E"))
    for i, c in enumerate(("9DB58A", "6F9470", "4A7359")):
        ridge(k, lambda x, i=i: 0.52 - i * 0.075 + 0.03 * math.sin(x * 9 + i * 2), 0.0205 + i * 0.0015, ink(f"hill {i}", c))
    dark, light = ink("leaf", "2F6B4A"), ink("rib", "A9C98A")
    for i in range(-3, 4):
        long = 0.36 * (1 - 0.17 * abs(i))
        paper_leaf(k, (0, 0.62), i * 0.55, long, 0.040, 0.027 + 0.0006 * (3 - abs(i)), dark, light)
    cut(k, [(-0.006, 0.40), (0.006, 0.40), (0.005, 0.63), (-0.005, 0.63)], 0.027, dark)


def poster_06(k):
    """Citrus."""
    framed(k, k.plank[0], ink("cream", "F4E8CC"), ink("sky", "BFD8CC"))
    for x, y, r, z, skin, flesh in ((-0.1, 0.80, 0.19, 0.020, "E58A2E", "F4AE4E"), (0.13, 0.55, 0.17, 0.027, "D9B52C", "F3D964")):
        cut(k, oval(x, y, r), z, ink("rind " + skin, skin))
        cut(k, oval(x, y, r * 0.90), z + 0.0012, ink("pith", "FBF1D8"))
        for n in range(9):
            a = n * math.tau / 9
            wedge = [(x + math.cos(a) * r * 0.10, y + math.sin(a) * r * 0.10)] + oval(x + math.cos(a) * r * 0.04, y + math.sin(a) * r * 0.04, r * 0.78, n=6, start=a - 0.29, sweep=0.58)
            cut(k, wedge, z + 0.0024, ink("flesh " + flesh, flesh))
    for at, turn in (((0.02, 0.97), 1.1), ((-0.23, 0.55), -2.6), ((0.2, 0.72), 0.5)):
        paper_leaf(k, at, turn, 0.15, 0.035, 0.032, ink("fern", "5F7D4E"), ink("moss", "A3BB7C"))


def poster_07(k):
    """Peaks."""
    framed(k, k.timber[2], ink("deep green", "2F5A55"), ink("dawn", "F2D3B0"))
    cut(k, oval(0.13, 0.90, 0.09), 0.0195, ink("sun", "E58A4A"))
    snow = ink("snow", "F6F0E2")
    for i, (x, top, half, c) in enumerate(((0.17, 0.88, 0.32, "9FB4B8"), (-0.12, 0.97, 0.36, "6C8C99"), (0.1, 0.72, 0.28, "49697A"))):
        z = 0.0205 + i * 0.002

        def line(u, x=x, top=top, half=half, i=i):
            return top - abs(u - x) / half * (top - 0.36) + 0.012 * math.sin(u * 55 + i)

        ridge(k, line, z, ink(f"peak {i}", c), 60)
        cap = [(x + (n - 6) * 0.013, line(x + (n - 6) * 0.013) + 0.0004) for n in range(13)]
        drip = [(x + (6 - n) * 0.013, line(x + (6 - n) * 0.013) - (0.012 if n in (0, 12) else 0.045 + 0.022 * (n % 2))) for n in range(13)]
        for a in range(12):
            lo = drip[::-1]
            cut(k, [lo[a], lo[a + 1], cap[a + 1], cap[a]], z + 0.001, snow)
    ridge(k, lambda x: 0.42 + 0.03 * math.sin(x * 8), 0.0275, ink("meadow", "5F7D4E"))
    for i in range(15):
        x = LEFT + 0.03 + i * 0.045
        y, h = 0.36 + 0.02 * (i % 3), 0.09 + 0.025 * (i * 7 % 4)
        for n in range(3):
            w = 0.026 * (1 - n * 0.22)
            cut(k, [(x - w, y + n * h * 0.27), (x + w, y + n * h * 0.27), (x, y + n * h * 0.27 + h * 0.5)], 0.029 + 0.0002 * n, ink("firs", "2B4A3D"))


def poster_08(k):
    """Orchard."""
    framed(k, k.timber[0], ink("brick", "9A3B32"), ink("cream", "F1E0BE"))
    skin, shade, shine = ink("apple", "C4453A"), ink("apple shade", "9F302E"), ink("shine", "EE9A7C")
    for x, y, r, z in ((-0.12, 0.62, 0.16, 0.021), (0.13, 0.56, 0.15, 0.027), (0.02, 0.82, 0.15, 0.033)):
        def fruit(grow, x=x, y=y, r=r):
            shape = []
            for n in range(44):
                a = n * math.tau / 44
                dip = 1 - 0.18 * max(0, math.sin(a)) ** 14 - 0.10 * max(0, -math.sin(a)) ** 18
                shape.append((x + math.cos(a) * r * 1.03 * dip * grow, y + math.sin(a) * r * dip * grow))
            return shape

        # Fans, for the outline dips at the stalk.
        for grow, mat, dx, up in ((1.0, shade, 0, 0), (0.9, skin, -r * 0.07, 0.0012)):
            shape = [(px + dx, py) for px, py in fruit(grow)]
            for n in range(44):
                cut(k, [(x + dx, y), shape[n], shape[(n + 1) % 44]], z + up, mat)
        cut(k, [(px, py) for px, py in oval(x - r * 0.45, y + r * 0.32, r * 0.10, r * 0.22, 16)], z + 0.0024, shine)
        k.path([(x, y + r * 0.8, z + 0.002), (x + 0.012, y + r * 1.25, z + 0.002)], [0.005, 0.006], ink("stalk", "5A3522"), 6)
        paper_leaf(k, (x + 0.008, y + r * 1.02), 1.05, 0.12, 0.027, z + 0.003, ink("fern", "5F7D4E"), ink("moss", "A3BB7C"))


def poster_09(k):
    """Moonrise."""
    framed(k, k.timber[2], ink("dark blue", "22344F"), ink("evening", "4C6A8E"))
    ridge(k, lambda x: 0.95, 0.0186, ink("evening low", "6F8BA6"))
    ridge(k, lambda x: 0.80, 0.0192, ink("evening glow", "A9AFB5"))
    moon = ink("moon", "F6E7BC")
    cut(k, oval(0.03, 0.78, 0.17), 0.0205, moon)
    for x, y, r in ((-0.02, 0.83, 0.035), (0.08, 0.76, 0.045), (0.0, 0.70, 0.022), (0.1, 0.86, 0.018)):
        cut(k, oval(x, y, r, n=24), 0.0215, ink("crater", "E2CB93"))
    ridge(k, lambda x: 0.58 + 0.05 * math.sin(x * 6 + 1) + 0.015 * math.sin(x * 19), 0.0225, ink("far shore", "3A5170"))
    ridge(k, lambda x: 0.50, 0.024, ink("lake", "2F4A6B"))
    for j in range(8):
        w = 0.15 - 0.014 * j
        y = 0.485 - j * 0.022
        cut(k, oval(0.03 + 0.02 * math.sin(j * 2), y, w, 0.004, 20), 0.0255, moon)
    for i in range(7):
        x = LEFT + 0.02 + i * 0.022
        k.path([(x, LOW, 0.027), (x + 0.01, 0.42 + 0.05 * (i % 3), 0.027), (x + 0.03, 0.50 + 0.05 * (i % 3), 0.027)], [0.004, 0.003, 0.001], ink("reeds", "17263B"), 5)


def poster_10(k):
    """Botanica: a pressed sprig."""
    framed(k, k.plank[0], ink("cream", "F4E8CC"), ink("paper", "FAF3DF"))
    green, pale, dark = ink("fern", "5F7D4E"), ink("moss", "A3BB7C"), ink("deep leaf", "3E5F45")
    stem = [(0.035 * math.sin(i * 0.5), 0.34 + i * 0.058, 0.021) for i in range(12)]
    k.path(stem, [0.006 - 0.0003 * i for i in range(12)], dark, 6)
    for i in range(1, 11):
        x, y, _ = stem[i]
        for side in (-1, 1):
            paper_leaf(k, (x, y), side * (1.15 - 0.055 * i), 0.24 - 0.014 * i, 0.034, 0.0225 + 0.0005 * i, green if (i + side) % 3 else dark, pale)
    paper_leaf(k, stem[-1][:2], 0.1, 0.09, 0.022, 0.029, green, pale)
    for i in range(3):
        cut(k, oval(-0.25 + i * 0.035, 0.345, 0.012, n=16), 0.021, (ink("cherry", "B5435A"), ink("gold", "E3A33C"), green)[i])


def tube(k, points, mat, r=0.014):
    """A run of lit glass, held off the board by clips."""
    k.path(points, [r] * len(points), mat, 10)
    for x, y, z in points[:: max(1, len(points) // 4)]:
        k.rod((x, y, 0.05), (x, y, z), 0.006, k.linen[2])


def ring_of(x, y, r, z=0.1, n=28, turn=0.0):
    return [(x + math.cos(a) * r, y + math.sin(a) * r, z) for a in (turn + i * math.tau / n for i in range(n + 1))]


def neon_board(k, width, trim):
    """A painted tin board with rounded corners, hung on two chains."""
    back = tone("Neon board", "2A2F38", 0.5)
    k.block((0, 0.405, 0), (width, 0.76, 0.075), k.timber[0], 0.034)
    k.block((0, 0.405, 0.032), (width - 0.07, 0.69, 0.03), back, 0.014)
    w, h, r = width / 2 - 0.075, 0.305, 0.07
    edge = []
    for cx, cy, a0 in ((w - r, h - r, 0), (-w + r, h - r, 1), (-w + r, -h + r, 2), (w - r, -h + r, 3)):
        edge += [(cx + math.cos((a0 + i / 6) * math.pi / 2) * r, 0.405 + cy + math.sin((a0 + i / 6) * math.pi / 2) * r, 0.078) for i in range(7)]
    tube(k, edge + edge[:1], trim, 0.009)
    for x in (-width / 2 + 0.05, width / 2 - 0.05):
        for y in (0.07, 0.74):
            k.rod((x, y, 0.036), (x, y, 0.044), 0.012, k.brass, 12)


PINK, MINT, AMBER = ("Pink", "FF7FA8"), ("Mint", "79E8C4"), ("Amber", "FFBE5C")


def lit(which):
    return glow(f"{which[0]} neon", which[1], 1.6)


def neon_01(k):
    """Open."""
    neon_board(k, 1.37, lit(MINT))
    tube(k, [(-0.42 + i * 0.07, 0.205 + 0.016 * math.sin(i * 1.05), 0.1) for i in range(13)], lit(MINT), 0.011)


def neon_leaf(k, x, y, size, mat, turn=0.0, wide=0.24):
    edge = [(math.sin(math.pi * t) * size * wide * s, size * t) for s, ts in ((1, [i / 8 for i in range(9)]), (-1, [1 - i / 8 for i in range(1, 9)])) for t in ts]
    c, s = math.cos(turn), math.sin(turn)
    tube(k, [(x + u * c + v * s, y - u * s + v * c, 0.1) for u, v in edge], mat, 0.009)


def neon_02(k):
    """Grow."""
    neon_board(k, 1.37, lit(AMBER))
    for side in (-1, 1):
        neon_leaf(k, side * 0.40, 0.605, 0.13, lit(MINT), side * 1.15)
        neon_leaf(k, side * 0.40, 0.605, 0.10, lit(MINT), -side * 0.7)
    tube(k, [(-0.34, 0.605, 0.1), (0.34, 0.605, 0.1)], lit(MINT), 0.009)


def neon_03(k):
    """Round the clock."""
    neon_board(k, 1.37, lit(PINK))
    for y in (0.18, 0.64):
        for i in range(9):
            k.blob(((i - 4) * 0.13, y, 0.07), (0.02, 0.02, 0.02), lit(AMBER), 2, 0)


def neon_04(k):
    """Love."""
    neon_board(k, 1.37, lit(AMBER))
    for size, mat in ((1.0, lit(PINK)), (0.62, lit(AMBER))):
        heart = []
        for i in range(33):
            a = i * math.tau / 32
            heart.append((-0.38 + 0.0125 * size * 16 * math.sin(a) ** 3 * 0.92,
                          0.42 + 0.0125 * size * (13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a)), 0.1))
        tube(k, heart, mat, 0.014 if size == 1 else 0.009)


def neon_05(k):
    """Leaf."""
    neon_board(k, 1.37, lit(AMBER))
    for i in range(-3, 4):
        neon_leaf(k, -0.38, 0.36, 0.26 * (1 - 0.15 * abs(i)), lit(MINT), i * 0.56, 0.13)
    tube(k, [(-0.38, 0.36, 0.1), (-0.38, 0.22, 0.1)], lit(MINT), 0.010)


def neon_06(k):
    """Bloom."""
    neon_board(k, 1.37, lit(MINT))
    for i, a, c, s in around(6, math.pi / 2):
        petal = [(-0.38 + math.cos(a + d) * r, 0.41 + math.sin(a + d) * r, 0.1) for d, r in ((-0.42, 0.075), (-0.5, 0.13), (-0.34, 0.185), (0, 0.205), (0.34, 0.185), (0.5, 0.13), (0.42, 0.075))]
        tube(k, petal, lit(PINK), 0.012)
    tube(k, ring_of(-0.38, 0.41, 0.045), lit(AMBER), 0.013)


def neon_07(k):
    """Sun."""
    neon_board(k, 1.37, lit(PINK))
    tube(k, ring_of(-0.38, 0.41, 0.10), lit(AMBER), 0.015)
    for i, a, c, s in around(12):
        far = 0.215 if i % 2 == 0 else 0.185
        tube(k, [(-0.38 + c * 0.14, 0.41 + s * 0.14, 0.1), (-0.38 + c * far, 0.41 + s * far, 0.1)], lit(AMBER), 0.011)


def neon_08(k):
    """Coffee."""
    neon_board(k, 1.37, lit(PINK))
    x, y = -0.40, 0.40
    tube(k, [(x - 0.13, y + 0.05, 0.1), (x - 0.12, y - 0.07, 0.1), (x - 0.07, y - 0.13, 0.1), (x + 0.07, y - 0.13, 0.1), (x + 0.12, y - 0.07, 0.1), (x + 0.13, y + 0.05, 0.1), (x - 0.13, y + 0.05, 0.1)], lit(MINT))
    tube(k, [(x + 0.13, y + 0.02, 0.1), (x + 0.20, y + 0.015, 0.1), (x + 0.20, y - 0.06, 0.1), (x + 0.12, y - 0.075, 0.1)], lit(MINT), 0.011)
    tube(k, [(x - 0.17, y - 0.17, 0.1), (x + 0.17, y - 0.17, 0.1)], lit(MINT), 0.010)
    for s in (-1, 0, 1):
        tube(k, [(x + s * 0.06 + 0.016 * math.sin(i * 1.4), y + 0.09 + i * 0.022, 0.1) for i in range(6)], lit(AMBER), 0.008)


def neon_09(k):
    """Luna."""
    neon_board(k, 1.37, lit(MINT))
    moon = [(-0.38 + math.cos(a) * 0.19, 0.41 + math.sin(a) * 0.19, 0.1) for a in (0.75 + i * (math.tau - 1.5) / 24 for i in range(25))]
    inner = [(-0.30 + math.cos(a) * 0.142, 0.41 + math.sin(a) * 0.142, 0.1) for a in (-1.15 - i * (math.tau - 2.3) / 18 for i in range(19))]
    tube(k, moon + inner + moon[:1], lit(PINK), 0.013)
    for x, y, s in ((-0.27, 0.45, 0.045), (-0.22, 0.34, 0.03)):
        for a in (0, math.pi / 2):
            tube(k, [(x - math.cos(a) * s, y - math.sin(a) * s, 0.1), (x + math.cos(a) * s, y + math.sin(a) * s, 0.1)], lit(AMBER), 0.007)


def neon_10(k):
    """Welcome."""
    neon_board(k, 1.69, lit(PINK))
    tube(k, [(-0.5 + i * 0.0714, 0.20 + 0.014 * math.sin(i * 1.1), 0.1) for i in range(15)], lit(AMBER), 0.010)


PIECES = (
    pots_01, pots_02, pots_03, pots_04, pots_05, pots_06, pots_07, pots_08, pots_09, pots_10,
    flowers_01, flowers_02, flowers_03, flowers_04, flowers_05, flowers_06, flowers_07, flowers_08, flowers_09, flowers_10,
    accents_01, accents_02, accents_03, accents_04, accents_05, accents_06, accents_07, accents_08, accents_09, accents_10,
    poster_01, poster_02, poster_03, poster_04, poster_05, poster_06, poster_07, poster_08, poster_09, poster_10,
    neon_01, neon_02, neon_03, neon_04, neon_05, neon_06, neon_07, neon_08, neon_09, neon_10,
)

wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
for seed, build in enumerate(PIECES):
    name = "decor-" + build.__name__.replace("_", "-")
    if set(wanted) - {"--models-only"} and name not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(seed + 301)
    build(kit)
    kit.c.build(name)
    piece = bpy.data.objects[name]
    piece.data.calc_loop_triangles()
    bpy.ops.export_scene.gltf(filepath=str(assets / "upgrades" / f"{name}.glb"), export_format="GLB")
    if "--models-only" not in sys.argv:
        bpy.context.view_layer.objects.active = piece
        thumbnail(here.parent.parent / "web/workspace/concepts/upgrades" / f"{name}.png")
    print("triangles", name, len(piece.data.loop_triangles))
