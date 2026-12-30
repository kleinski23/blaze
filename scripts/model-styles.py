"""Two matching sets for the farmhouse, boho and Scandinavian, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-styles.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`.
Boho is rattan, jute, rust and mustard, fringes and dried grass. Scandinavian is pale birch,
white linen, grey wool and a little dusty blue.
"""
import math
import runpy
from pathlib import Path

from mathutils import Vector

lounge = runpy.run_path(str(Path(__file__).with_name("model-lounge.py")))
box, turned, splayed, disc, export, material, glow, pillow, spread, mattress, fold, throw, books = (
    lounge[n] for n in ("box", "turned", "splayed", "disc", "export", "material", "glow", "pillow",
                        "spread", "mattress", "fold", "throw", "books"))
TAU = math.tau


def paint(k):
    """Paints only these pieces use."""
    def tones(name, *colors):
        return [material(f"{name} {i}", color, 0.8) for i, color in enumerate(colors)]

    k.cane = tones("Cane", "C4935A", "AD7C46", "D6A970")
    k.jute = tones("Jute", "CBAA74", "B8935C", "DDC08D")
    k.birch = tones("Birch", "DDBD90", "CFAC7C", "E8CDA5")
    k.wool = tones("Wool", "B7B3A9", "9F9B92", "CDC9BF")
    k.fleece = tones("Fleece", "F1EADB", "E3D9C5", "FAF5EA")
    k.dusk = tones("Dusty blue", "7F97A3", "69828F", "9BB0B9")
    k.coal = material("Charcoal", "43454A", 0.7)
    k.plume = tones("Pampas", "E6D2A8", "D8BF8F", "F0E1BF")
    k.lit = glow("Lit linen", "FFE3B0", 1.5)
    k.shade = glow("Lit linen fold", "F3CB8C", 1.1)


def arc(count, start=0.0, end=TAU):
    return [start + (end - start) * i / count for i in range(count + 1)]


def hoop(k, at, rx, ry, thick, mat, flat=False, sides=8, start=0.0, end=TAU, count=32):
    """A ring about `at`, facing +Z, or lying down if `flat`."""
    x, y, z = at
    ring = [(x + math.cos(a) * rx, y, z + math.sin(a) * ry) if flat else (x + math.cos(a) * rx, y + math.sin(a) * ry, z)
            for a in arc(count, start, end)]
    k.path(ring, [thick] * len(ring), mat, sides)


def fringe(k, x0, x1, y, z, length, mat, count, flat=False):
    for i in range(count):
        x = x0 + (x1 - x0) * i / (count - 1)
        k.rod((x, y, z), (x, y, z + length) if flat else (x, y - length, z), 0.008, mat, 5)


def flat_rug(k, wide, deep, pattern, cols, rows, thick=0.018):
    """A woven rug: `pattern` names the yarn of each cell."""
    half = wide / 2, deep / 2
    k.cloth([[k.at(-half[0] + wide * j / cols, thick, -half[1] + deep * i / rows) for j in range(cols + 1)]
             for i in range(rows + 1)], pattern)
    for z in (-half[1], half[1]):
        box(k, (0, thick / 2, z), (wide, thick, 0.02), k.linen[1], 0.004)
    for x in (-half[0], half[0]):
        box(k, (x, thick / 2, 0), (0.02, thick, deep), k.linen[1], 0.004)


def fluffy(k, spots, out, mat):
    """Shaggy fleece over a grid of game positions: locks of wool combed toward the last row, each
    lying on the one after it. `out` is the way up from the grid at a row."""
    rng = k.rng
    rows, cols = len(spots), len(spots[0])
    k.cloth([[k.at(*v) for v in row] for row in spots], mat[1])
    for i in range(rows - 1):
        for j in range(cols):
            a, b = Vector(spots[i][j]), Vector(spots[i + 1][j])
            side = Vector(spots[i][min(cols - 1, j + 1)]) - Vector(spots[i][max(0, j - 1)])
            wide = side.length * (0.42 if 0 < j < cols - 1 else 0.7)
            side = side.normalized() if side.length > 1e-6 else Vector((1, 0, 0))
            up = Vector(out(i)).normalized()
            along = (b - a) * rng.uniform(1.7, 2.3) + side * rng.uniform(-0.3, 0.3) * wide
            at = a + side * rng.uniform(-0.2, 0.2) * wide
            lock = []
            for t, w, h in ((0.0, 0.5, 0.006), (0.35, 1.0, 0.034), (0.75, 0.75, 0.03), (1.0, 0.1, 0.012)):
                mid = at + along * t
                lock.append([k.at(*(mid + side * wide * w * u + up * h * (1 - 0.5 * abs(u)))) for u in (-1, -0.4, 0.4, 1)])
            k.cloth(lock, mat[rng.randrange(3)])


# ---------------------------------------------------------------------------
# Boho.


def rattan_bed(k):
    """1 by 2: a sunburst of cane at its head, under rust linen with a fringed throw."""
    for x in (-0.42, 0.42):
        k.rod((x, 0, -0.9), (x, 0.66, -0.9), 0.034, k.cane[0], 12)
        k.rod((x, 0, 0.88), (x, 0.36, 0.88), 0.034, k.cane[0], 12)
        k.rod((x, 0.25, -0.9), (x, 0.25, 0.88), 0.03, k.cane[1], 10)
    for y in (0.25, 0.34):
        k.rod((-0.42, y, 0.88), (0.42, y, 0.88), 0.024, k.cane[0], 10)
    hoop(k, (0, 0.64, -0.9), 0.44, 0.5, 0.036, k.cane[0], start=0, end=math.pi, count=24)
    hoop(k, (0, 0.64, -0.9), 0.2, 0.22, 0.022, k.cane[1], start=0, end=math.pi, count=16)
    for a in arc(14, 0, math.pi):
        k.rod((math.cos(a) * 0.2, 0.64 + math.sin(a) * 0.22, -0.9), (math.cos(a) * 0.43, 0.64 + math.sin(a) * 0.49, -0.9), 0.0125, k.cane[2], 7)
    k.rod((-0.42, 0.64, -0.9), (0.42, 0.64, -0.9), 0.026, k.cane[0], 10)
    for i in range(9):
        x = -0.36 + i * 0.09
        k.rod((x, 0.25, -0.9), (x, 0.64, -0.9), 0.0125, k.cane[2], 7)
    mattress(k, 0.5)
    spread(k, 0.4, -0.28, 0.85, 0.53, 0.2, k.red[0], (4, 6), foot=False)
    fold(k, 0.4, -0.33, 0.53, k.linen[2])
    rows = [[k.at(-0.46 + j * 0.092, 0.562 + (0.005 if j % 2 else 0) - (0.14 if j in (0, 10) else 0), 0.3 + i * 0.075) for j in range(11)] for i in range(6)]
    k.cloth(rows, lambda i, j: k.mustard if i == 2 else k.linen[1] if (i + j) % 2 else k.linen[0])
    pillow(k, (0, 0.62, -0.66), (0.68, 0.4, 0.2), k.linen[2], lean=1.0)
    pillow(k, (-0.14, 0.7, -0.5), (0.34, 0.32, 0.17), k.mustard, lean=0.8, yaw=-0.15, trim=k.brown)
    pillow(k, (0.18, 0.69, -0.47), (0.3, 0.28, 0.15), k.teal[1], lean=0.8, yaw=0.15, trim=k.linen[1])


def peacock_chair(k):
    """1 by 1, 1.45 tall: the great fanned wicker chair of the seventies."""
    for y, r in ((0.02, 0.3), (0.2, 0.21), (0.38, 0.33)):
        hoop(k, (0, y, 0.05), r, r * 0.92, 0.022, k.cane[1], flat=True)
    for i in range(20):
        a, b = TAU * i / 20, TAU * (i + 1.5) / 20
        k.path([(math.cos(a) * 0.3, 0.02, 0.05 + math.sin(a) * 0.276), (math.cos((a + b) / 2) * 0.2, 0.2, 0.05 + math.sin((a + b) / 2) * 0.19),
                (math.cos(b) * 0.33, 0.38, 0.05 + math.sin(b) * 0.3)], [0.011] * 3, k.cane[0], 6)
    k.cushion((0, 0.43, 0.06), (0.58, 0.13, 0.54), k.red[0], 0.8, 0.55, k.red[1])

    def fan(a, r):
        """A spot on the back: it curls forward toward its rim and round into the arms."""
        x, y = math.cos(a) * r, math.sin(a) * r
        return (x * 0.69, 0.42 + 1.42 * r * math.sin(a) ** 0.8, -0.2 + 0.42 * (abs(math.cos(a)) * r / 0.5) ** 2 * (1 - 0.45 * math.sin(a)) - 0.1 * y)

    for a in arc(26, 0.04, math.pi - 0.04):
        k.path([fan(a, r) for r in (0.1, 0.28, 0.5, 0.66 + 0.02 * math.sin(a))], [0.01] * 4, k.cane[2], 6)
    for r, thick, mat in ((0.28, 0.014, k.cane[1]), (0.46, 0.014, k.cane[1]), (0.5, 0.012, k.cane[0]), (0.68, 0.03, k.cane[0])):
        k.path([fan(a, r) for a in arc(30, 0, math.pi)], [thick] * 31, mat, 8)
    for i in range(26):
        a = math.pi * (i + 0.5) / 26
        x, y, z = fan(a, 0.57)
        k.blob((x, y, z), (0.026, 0.026, 0.012), k.cane[1], 1, 0)
    pillow(k, (0, 0.66, -0.06), (0.36, 0.32, 0.16), k.linen[0], lean=0.3, trim=k.mustard)


def egg_chair(k):
    """1 by 1, 1.85 tall: a wicker egg hung from a bent stand."""
    hoop(k, (0, 0.025, 0), 0.4, 0.38, 0.028, k.cane[1], flat=True)
    k.path([(0, 0.03, -0.37), (0, 0.6, -0.47), (0, 1.3, -0.46), (0, 1.72, -0.3), (0, 1.84, -0.05), (0, 1.78, 0.06)], [0.034, 0.034, 0.034, 0.032, 0.03, 0.026], k.cane[0], 12)
    k.rod((0, 1.78, 0.06), (0, 1.56, 0.06), 0.009, k.rope, 6)
    mid = 0.95

    def shell(a, b):
        """`a` round, `b` from foot to top. The front stands open."""
        w = math.cos(b)
        return (math.sin(a) * w * 0.41, mid + math.sin(b) * 0.6, 0.06 - math.cos(a) * w * 0.4)

    for i in range(-8, 9):
        a = i / 8 * 1.95
        k.path([shell(a, b) for b in arc(12, -1.5, 1.5)], [0.011] * 13, k.cane[2], 6)
    for j in range(-6, 7):
        b = j / 7 * 1.45
        k.path([shell(a, b) for a in arc(16, -1.95, 1.95)], [0.009] * 17, k.cane[0], 5)
    for a in (-1.95, 1.95):
        k.path([shell(a, b) for b in arc(16, -1.55, 1.55)], [0.024] * 17, k.cane[0], 9)
    k.cushion((0, 0.6, 0.06), (0.58, 0.19, 0.52), k.linen[0], 0.7, 0.6, k.linen[1])
    pillow(k, (-0.09, 0.82, -0.1), (0.36, 0.34, 0.17), k.red[0], lean=0.35, yaw=0.15, trim=k.mustard)
    pillow(k, (0.13, 0.78, -0.02), (0.28, 0.26, 0.14), k.teal[0], lean=0.35, yaw=-0.25, trim=k.linen[1])


def floor_cushions(k):
    """1 by 1: a pile of kilim cushions to sit on."""
    k.cushion((0, 0.09, 0), (0.84, 0.18, 0.84), k.red[1], 0.3, 0.55, k.mustard)
    turned(k, (0.03, 0.245, -0.02), lambda: k.cushion((0, 0, 0), (0.7, 0.15, 0.7), k.linen[1], 0.3, 0.55, k.red[0]), 0.3)
    pillow(k, (-0.16, 0.42, -0.2), (0.46, 0.42, 0.2), k.mustard, lean=0.45, yaw=0.35, trim=k.brown)
    pillow(k, (0.2, 0.4, -0.12), (0.4, 0.38, 0.18), k.plum[0], lean=0.5, yaw=-0.3, trim=k.linen[1])
    for x in (-0.4, 0.4):
        for z in (-0.4, 0.4):
            k.lathe((x, 0.03, z), [(0, 0.03), (0.05, 0.022), (0.065, 0.026), (0.08, 0.01)], k.mustard, 10)


def leather_pouf(k):
    """1 by 1: a stitched pouf in tan leather, with a star on top."""
    tan, dark = material("Tan hide 0", "B9793F", 0.6), material("Tan hide 1", "94592B", 0.6)
    spots = []
    for h, r in ((0.01, 0.24), (0.05, 0.33), (0.14, 0.385), (0.24, 0.38), (0.32, 0.32), (0.365, 0.21), (0.372, 0.09), (0.36, 0.0)):
        spots.append([k.at(math.cos(a) * r * (0.955 + 0.045 * abs(math.sin(a * 4)) ** 0.5), h, math.sin(a) * r * (0.955 + 0.045 * abs(math.sin(a * 4)) ** 0.5))
                      for a in (-TAU * i / 48 for i in range(49))])
    k.cloth(spots, tan)
    for i in range(8):
        a = TAU * i / 8
        k.path([(math.cos(a) * r, h, math.sin(a) * r) for h, r in ((0.05, 0.32), (0.14, 0.372), (0.24, 0.368), (0.325, 0.31), (0.372, 0.2))], [0.006] * 5, k.linen[0], 5)
        for off in (-0.19, 0.19):
            k.path([(math.cos(a) * 0.255, 0.358, math.sin(a) * 0.255), (math.cos(a + off * 2) * 0.12, 0.379, math.sin(a + off * 2) * 0.12)], [0.006] * 2, dark, 5)
    k.blob((0, 0.368, 0), (0.035, 0.014, 0.035), dark, 2, 0)


def carved_table(k):
    """1 by 1, top at 0.44: a brass tray on a folding carved stand."""
    for i in range(6):
        a = TAU * i / 6
        lean = a + 0.75
        k.rod((math.cos(a) * 0.3, 0, math.sin(a) * 0.3), (math.cos(lean) * 0.28, 0.4, math.sin(lean) * 0.28), 0.022, k.timber[0], 10)
        k.blob((math.cos(a + 0.375) * 0.272, 0.2, math.sin(a + 0.375) * 0.272), (0.036,) * 3, k.timber[2], 2, 0)
    k.lathe((0, 0.395, 0), [(0, 0.38), (0.012, 0.42), (0.045, 0.435), (0.05, 0.425), (0.045, 0.41)], k.brass, 36)
    k.lathe((0, 0.42, 0), [(0, 0.41), (0.02, 0.409)], k.brass, 36)
    k.cloth([[k.at(math.cos(a) * r, 0.444, math.sin(a) * r) for a in (-TAU * i / 48 for i in range(49))] for r in (0.408, 0.33, 0.25, 0.16, 0.08, 0.0)],
            lambda i, j: k.cane[1] if (i == 1 and j % 4 < 2) or (i == 3 and j % 8 < 4) else k.brass)


def cane_sideboard(k):
    """2 by 1, top at 0.8: walnut with woven cane doors."""
    splayed(k, (-0.76, 0.76), (-0.22, 0.22), 0.2, k.timber[1], 0.04)
    box(k, (0, 0.48, 0), (1.76, 0.58, 0.6), k.timber[0], 0.03)
    box(k, (0, 0.78, 0), (1.84, 0.045, 0.68), k.timber[2], 0.018)
    for x in (-0.57, 0, 0.57):
        box(k, (x, 0.48, 0.302), (0.53, 0.5, 0.03), k.timber[2], 0.012)
        cells = 12
        k.cloth([[k.at(x - 0.215 + 0.43 * j / cells, 0.28 + 0.4 * (cells - i) / cells, 0.3195 + 0.003 * ((i + j) % 2)) for j in range(cells + 1)] for i in range(cells + 1)][::-1],
                lambda i, j: k.cane[2] if (i + j) % 2 else k.cane[1])
        k.blob((x + 0.238, 0.48, 0.326), (0.018,) * 3, k.brass, 2, 0)


def pampas_grass(k):
    """1 by 1, 1.5 tall: dried grass in a big ribbed clay jar."""
    k.lathe((0, 0, 0), [(0, 0.12), (0.03, 0.15), (0.1, 0.2), (0.2, 0.235), (0.3, 0.225), (0.4, 0.16), (0.47, 0.095), (0.52, 0.1), (0.55, 0.12), (0.55, 0.1), (0.5, 0.08)], k.red[0], 32)
    for y, r in ((0.16, 0.226), (0.22, 0.239), (0.28, 0.232)):
        hoop(k, (0, y, 0), r, r, 0.009, k.linen[0], flat=True, sides=6)
    for i in range(11):
        a = i * 2.4
        out = 0.08 + (i % 4) * 0.05
        tall = 1.02 + (i * 0.37 % 1) * 0.28
        x, z = math.sin(a) * out, math.cos(a) * out
        k.path([(x * 0.2, 0.45, z * 0.2), (x * 0.6, 0.8, z * 0.6), (x, tall, z)], [0.006, 0.006, 0.005], k.jute[1], 5)
        k.path([(x * (1 + 0.24 * t), tall - 0.06 + 0.36 * t - 0.09 * t * t, z * (1 + 0.24 * t) + 0.02 * math.sin(t * 3)) for t in (0, 0.15, 0.35, 0.6, 0.85, 1.05)],
               [0.012, 0.045, 0.056, 0.048, 0.028, 0.006], k.plume[i % 3], 9)


def wicker_lamp(k):
    """1 by 1, 1.55 tall: a woven dome shade over a wooden stem."""
    k.lathe((0, 0, 0), [(0, 0.18), (0.025, 0.19), (0.05, 0.14), (0.07, 0.03)], k.timber[0], 28)
    k.lathe((0, 0.06, 0), [(0, 0.022), (0.3, 0.02), (0.5, 0.034), (0.7, 0.02), (1.06, 0.018)], k.timber[2], 14)
    k.blob((0, 1.27, 0), (0.1,) * 3, k.lit, 3, 0)

    def dome(a, t):
        r = 0.31 * math.sin(0.25 + t * 1.45) ** 0.8
        return (math.cos(a) * r, 1.54 - 0.4 * t, math.sin(a) * r)

    for i in range(26):
        a = TAU * i / 26
        k.path([dome(a, t) for t in (0, 0.2, 0.45, 0.75, 1)], [0.0095] * 5, k.cane[2], 6)
    for t, thick in ((0, 0.016), (0.14, 0.01), (0.3, 0.01), (0.46, 0.01), (0.62, 0.01), (0.78, 0.01), (1, 0.02)):
        k.path([dome(a, t) for a in arc(32)], [thick] * 33, k.cane[0], 6)


def pierced_lanterns(k):
    """Small: two pierced brass lanterns with a candle's glow inside."""
    for x, z, s in ((-0.09, -0.03, 1.0), (0.12, 0.05, 0.72)):
        k.lathe((x, 0, z), [(0, 0.07 * s), (0.015 * s, 0.075 * s), (0.03 * s, 0.06 * s)], k.brass, 24)
        k.lathe((x, 0.03 * s, z), [(0, 0.055 * s), (0.05 * s, 0.085 * s), (0.12 * s, 0.092 * s), (0.18 * s, 0.07 * s), (0.2 * s, 0.05 * s)], k.lit, 20)
        for i in range(10):
            a = TAU * i / 10
            k.path([(x + math.cos(a) * r * s, (0.03 + y) * s, z + math.sin(a) * r * s) for y, r in ((0, 0.06), (0.05, 0.09), (0.12, 0.097), (0.18, 0.074), (0.2, 0.054))], [0.007 * s] * 5, k.brass, 5)
        for y, r in ((0.05, 0.091), (0.12, 0.098)):
            hoop(k, (x, (0.03 + y) * s, z), r * s, r * s, 0.007 * s, k.brass, flat=True, sides=5, count=24)
        k.lathe((x, 0.225 * s, z), [(0, 0.062 * s), (0.03 * s, 0.05 * s), (0.07 * s, 0.014 * s), (0.09 * s, 0.018 * s), (0.1 * s, 0.004)], k.brass, 20)
        hoop(k, (x, 0.35 * s, z), 0.028 * s, 0.028 * s, 0.006 * s, k.brass, sides=5, count=16)


def macrame_wall(k):
    """Hung, 1 wide: knotted cotton on a driftwood stick."""
    k.path([(-0.46, 0.4, 0.05), (-0.2, 0.415, 0.05), (0.15, 0.405, 0.05), (0.46, 0.42, 0.05)], [0.018, 0.022, 0.021, 0.015], k.jute[1], 9)
    k.path([(-0.34, 0.42, 0.05), (0, 0.6, 0.03), (0.34, 0.42, 0.05)], [0.007] * 3, k.fleece[1], 6)
    for i in range(23):
        x = -0.385 + i * 0.035
        end = -0.12 - 0.34 * (1 - abs(x) / 0.4)
        k.path([(x, 0.42, 0.05), (x, 0.1, 0.052), (x + 0.004 * math.sin(i * 2), end, 0.05)], [0.0135, 0.012, 0.014], k.fleece[i % 3], 6)
    for row in range(4):
        reach = 0.36 - row * 0.09
        for way in (-1, 1):
            k.path([(way * reach, 0.33 - row * 0.05, 0.07), (way * reach * 0.5, 0.2 - row * 0.055, 0.074), (0, 0.09 - row * 0.06, 0.076)], [0.012] * 3, k.fleece[2], 6)
        k.blob((0, 0.085 - row * 0.06, 0.08), (0.02,) * 3, k.cane[0] if row % 2 else k.red[0], 2, 0)


def basket_wall(k):
    """Hung, 1 wide: five woven trays."""
    for x, y, r, n in ((-0.24, 0.13, 0.215, 0), (0.17, 0.2, 0.165, 1), (0.27, -0.13, 0.19, 2), (-0.07, -0.21, 0.14, 1), (-0.36, -0.2, 0.115, 2)):
        inks = ((k.red[0], k.jute[2]), (k.teal[1], k.jute[2]), (k.brown, k.jute[0]))[n]
        rings = (1.0, 0.92, 0.72, 0.54, 0.36, 0.18, 0.0)
        spots = [[k.at(x + math.cos(a) * r * s, y + math.sin(a) * r * s, 0.022 + 0.045 * s ** 3) for a in (TAU * i / 40 for i in range(41))] for s in rings]
        k.cloth(spots, lambda i, j, inks=inks, n=n: inks[0] if (i == 1 and (j + 2 * n) % 8 < 4) or i == 3 or (i == 4 and j % 10 < 5) else inks[1])
        hoop(k, (x, y, 0.066), r, r, 0.012, k.jute[1], sides=6, count=28)


def sunburst_mirror(k):
    """Hung, 1 wide: a round glass in rays of cane."""
    for i in range(36):
        a = TAU * i / 36
        far = (0.46, 0.37, 0.41)[i % 3]
        k.rod((math.cos(a) * 0.17, math.sin(a) * 0.17, 0.025), (math.cos(a) * far, math.sin(a) * far, 0.025), 0.0125, k.cane[i % 3], 7)
    hoop(k, (0, 0, 0.03), 0.3, 0.3, 0.01, k.cane[1], sides=6)
    hoop(k, (0, 0, 0.035), 0.19, 0.19, 0.026, k.cane[0], sides=9)
    disc(k, (0, 0, 0.02), 0.185, material("Looking glass", "A9C3CB", 0.12), 0.016, 32)
    for x in (-0.035, 0.03):
        box(k, (x, 0, 0.0375), (0.016 if x > 0 else 0.03, 0.2, 0.002), k.fleece[2], 0.0005, roll=-0.7)


def kilim_rug(k):
    """3 by 2: a flat-woven rug in bands of diamonds."""
    cols, rows = 60, 38

    def yarn(i, j):
        i = min(i, rows - 1 - i)
        if i < 2:
            return k.red[1]
        if i < 4:
            return k.linen[0] if j % 4 < 2 else k.brown
        if i < 6:
            return k.mustard
        if i < 11:
            step = abs((j % 12) - 5.5)
            return k.linen[0] if step < i - 5 else k.teal[1]
        if i < 13:
            return k.linen[0]
        step = abs((j % 20) - 9.5) + (18.5 - i) * 1.5
        return k.mustard if step < 3 else k.linen[0] if step < 5 else k.brown if step < 7.5 else k.red[0]

    flat_rug(k, 2.7, 1.8, yarn, cols, rows)
    for z, way in ((0.9, 1), (-0.9, -1)):
        fringe(k, -1.33, 1.33, 0.012, z, 0.075 * way, k.linen[0], 46, flat=True)


def jute_rug(k):
    """2 by 2: a round braid of jute with a petalled edge."""
    rings = 10
    for n in range(rings):
        r = 0.07 + n * 0.078
        hoop(k, (0, 0.014, 0), r, r, 0.04, k.red[0] if n in (5, 8) else k.jute[n % 3], flat=True, sides=6, count=20 + n * 4)
    k.blob((0, 0.016, 0), (0.05, 0.03, 0.05), k.jute[1], 2, 0)
    for i in range(26):
        a = TAU * i / 26
        hoop(k, (math.cos(a) * 0.845, 0.012, math.sin(a) * 0.845), 0.075, 0.075, 0.014, k.jute[2], flat=True, sides=5, count=12)


# ---------------------------------------------------------------------------
# Scandinavian.


def birch_bed(k):
    """1 by 2: a spindle-headed birch bed in white linen, a grey knit across its foot."""
    for x in (-0.42, 0.42):
        for z, tall in ((-0.9, 0.92), (0.9, 0.42)):
            k.lathe((x, 0, z), [(0, 0.024), (0.2, 0.036), (tall - 0.02, 0.034), (tall, 0.022)], k.birch[0], 14)
        box(k, (x, 0.28, 0), (0.05, 0.13, 1.76), k.birch[1], 0.02)
    k.path([(-0.42, 0.88, -0.9), (-0.2, 0.92, -0.92), (0.2, 0.92, -0.92), (0.42, 0.88, -0.9)], [0.03] * 4, k.birch[2], 10)
    k.rod((-0.42, 0.42, -0.9), (0.42, 0.42, -0.9), 0.024, k.birch[1], 10)
    k.rod((-0.42, 0.34, 0.9), (0.42, 0.34, 0.9), 0.026, k.birch[2], 10)
    for i in range(9):
        k.rod((-0.34 + i * 0.085, 0.42, -0.9), (-0.34 + i * 0.085, 0.9, -0.915), 0.012, k.birch[2], 8)
    mattress(k, 0.48)
    spread(k, 0.4, -0.28, 0.86, 0.51, 0.18, k.fleece[0], (3, 5), foot=False, plump=0.022)
    fold(k, 0.4, -0.33, 0.51, k.dusk[2])
    rows = [[k.at((-0.46 + j * 0.0657), 0.558 + (0.008 if (i + j) % 2 else 0) - (0.17 if j in (0, 14) else 0.01 if j in (1, 13) else 0), 0.36 + i * 0.042) for j in range(15)] for i in range(10)]
    k.cloth(rows, k.wool[0])
    for i in range(14):
        for x in (-0.468, 0.468):
            z = 0.37 + i * 0.027
            k.rod((x, 0.39, z), (x, 0.35, z), 0.007, k.wool[2], 5)
    pillow(k, (0, 0.6, -0.66), (0.68, 0.4, 0.2), k.fleece[2], lean=1.0)
    pillow(k, (0.06, 0.68, -0.5), (0.34, 0.32, 0.17), k.dusk[0], lean=0.8, yaw=0.12, trim=k.dusk[1])


def wool_sofa(k):
    """2 by 1: grey wool cushions in an open birch frame."""
    for x in (-0.86, 0.86):
        for z in (-0.36, 0.34):
            k.lathe((x * (1.02 if z > 0 else 1), 0, z), [(0, 0.02), (0.3, 0.034), (0.55, 0.026)], k.birch[0], 12)
        k.path([(x, 0.56, -0.42), (x, 0.585, -0.1), (x * 1.01, 0.585, 0.25), (x * 1.01, 0.56, 0.4)], [0.026, 0.036, 0.04, 0.03], k.birch[2], 12)
    box(k, (0, 0.26, 0.0), (1.74, 0.08, 0.76), k.birch[1], 0.025)
    k.rod((-0.86, 0.72, -0.42), (0.86, 0.72, -0.42), 0.026, k.birch[2], 10)
    for i in range(11):
        k.rod((-0.8 + i * 0.16, 0.3, -0.37), (-0.8 + i * 0.16, 0.72, -0.42), 0.012, k.birch[0], 8)
    for x in (-0.41, 0.41):
        k.cushion((x, 0.385, 0.04), (0.82, 0.2, 0.74), k.wool[0], 0.2, 0.5, k.wool[1])
        turned(k, (x, 0.63, -0.26), lambda: k.cushion((0, 0, 0), (0.8, 0.2, 0.46), k.wool[2], 0.24, 0.5, k.wool[1]), lean=1.36)
    pillow(k, (-0.58, 0.63, -0.08), (0.38, 0.36, 0.18), k.dusk[0], lean=0.35, yaw=0.2, trim=k.dusk[1])
    pillow(k, (-0.3, 0.6, -0.02), (0.32, 0.3, 0.16), k.fleece[0], lean=0.35, yaw=-0.1, trim=k.fleece[1])
    throw(k, 0.5, 0.42, 0.47, k.fleece[0], k.dusk[0], 0.34)


def fleece_chair(k):
    """1 by 1: a low lounge chair in bent birch, a sheepskin thrown over it."""
    for x in (-0.33, 0.33):
        k.path([(x, 0.0, 0.34), (x, 0.3, 0.36), (x, 0.52, 0.3), (x, 0.55, 0.0), (x, 0.52, -0.25), (x, 0.0, -0.42)], [0.022, 0.026, 0.03, 0.032, 0.028, 0.022], k.birch[0], 10)
        k.rod((x, 0.33, 0.33), (x, 0.24, -0.33), 0.02, k.birch[1], 8)
    for z, y in ((0.32, 0.32), (-0.3, 0.24)):
        k.rod((-0.33, y, z), (0.33, y, z), 0.02, k.birch[1], 8)

    def sling(t):
        """The line of the seat, from its front lip up to the head."""
        line = ((0.36, 0.33), (0.3, 0.375), (0.05, 0.33), (-0.16, 0.31), (-0.26, 0.45), (-0.36, 0.72), (-0.44, 0.96), (-0.47, 1.0))
        at = min(t, 0.9999) * (len(line) - 1)
        a, b = line[int(at)], line[int(at) + 1]
        return tuple(a[n] + (b[n] - a[n]) * (at % 1) for n in (0, 1))

    k.cloth([[k.at(-0.28 + j * 0.07, sling(i / 20)[1] - 0.03, sling(i / 20)[0]) for j in range(9)] for i in range(21)][::-1], k.dusk[1])
    fleece = []
    for i in range(24):
        z, y = sling(0.98 - i * 0.041)
        half = 0.29 + 0.03 * math.sin(i * 0.9)
        fleece.append([((n / 9 * 2 - 1) * half, y + 0.004, z + 0.012) for n in range(10)])
    fluffy(k, fleece, lambda i: (0, 0.35, 1) if i < 9 else (0, 1, 0.1), k.fleece)


def wishbone_chair(k):
    """1 by 1: a round-backed birch chair with a woven cord seat. It faces +Z."""
    for x in (-0.23, 0.23):
        k.rod((x * 1.08, 0, 0.22), (x, 0.44, 0.2), 0.018, k.birch[0], 10, 0.024)
        k.path([(x * 0.9, 0, -0.27), (x * 0.95, 0.4, -0.2), (x * 1.15, 0.6, -0.14), (x * 1.18, 0.74, -0.06)], [0.017, 0.024, 0.022, 0.018], k.birch[0], 10)
        k.rod((x, 0.2, 0.21), (x * 0.92, 0.2, -0.235), 0.012, k.birch[1], 8)
    k.path([(math.sin(a) * 0.29, 0.745 + 0.02 * math.cos(a), 0.02 - math.cos(a) * 0.26) for a in arc(18, -1.75, 1.75)], [0.016] + [0.025] * 17 + [0.016], k.birch[2], 10)
    k.path([(0, 0.44, -0.2), (0, 0.55, -0.215), (-0.07, 0.75, -0.235)], [0.02, 0.018, 0.014], k.birch[0], 9)
    k.path([(0, 0.44, -0.2), (0, 0.55, -0.215), (0.07, 0.75, -0.235)], [0.02, 0.018, 0.014], k.birch[0], 9)
    cells = 14

    def cord(i, j):
        u, v = abs(i - 6.5), abs(j - 6.5)
        return k.jute[2] if int(max(u, v)) % 2 else k.jute[0]

    k.cloth([[k.at((-0.235 + 0.47 * j / cells) * (1 - 0.06 * (1 - i / cells)), 0.462 - 0.012 * math.sin(math.pi * i / cells) * math.sin(math.pi * j / cells), -0.2 + 0.42 * i / cells) for j in range(cells + 1)] for i in range(cells + 1)], cord)
    for a, b in (((-0.235, 0.22), (0.235, 0.22)), ((-0.22, -0.2), (0.22, -0.2)), ((-0.235, 0.22), (-0.22, -0.2)), ((0.235, 0.22), (0.22, -0.2))):
        k.rod((a[0], 0.447, a[1]), (b[0], 0.447, b[1]), 0.02, k.jute[1], 8)


def birch_table(k):
    """2 by 1, top at 0.72: rounded birch on tapered legs."""
    splayed(k, (-0.7, 0.7), (-0.26, 0.26), 0.68, k.birch[1], 0.07)
    box(k, (0, 0.63, 0), (1.5, 0.08, 0.6), k.birch[1], 0.02)
    box(k, (0, 0.6975, 0), (1.84, 0.045, 0.86), k.birch[2], 0.02)


def birch_sideboard(k):
    """2 by 1, top at 0.72: birch with white sliding doors and a row of drawers."""
    splayed(k, (-0.72, 0.72), (-0.2, 0.2), 0.22, k.birch[1], 0.05)
    box(k, (0, 0.46, 0), (1.76, 0.5, 0.58), k.birch[0], 0.03)
    for x, wide in ((-0.55, 0.56), (0.03, 0.56)):
        box(k, (x, 0.46, 0.288), (wide, 0.42, 0.025), k.fleece[2 if x < 0 else 0], 0.01)
        k.rod((x + 0.2, 0.46, 0.296), (x + 0.2, 0.46, 0.304), 0.032, k.birch[1], 20)
    for i, mat in enumerate((k.dusk[0], k.fleece[1], k.wool[0])):
        box(k, (0.59, 0.6 - i * 0.142, 0.288), (0.5, 0.13, 0.025), mat, 0.01)
        k.blob((0.59, 0.6 - i * 0.142, 0.31), (0.018,) * 3, k.birch[2], 2, 0)
    box(k, (0, 0.7, 0), (1.8, 0.04, 0.62), k.birch[2], 0.018)


def cone_fireplace(k):
    """1 by 1, 1.95 tall: a white cone fireplace, its flames lit by `src/farm/lamps.rs`."""
    k.lathe((0, 0, 0), [(0, 0.36), (0.03, 0.38), (0.05, 0.36)], k.coal, 36)
    k.lathe((0, 0.05, 0), [(0, 0.12), (0.12, 0.1), (0.2, 0.16)], k.coal, 24)
    # The bowl, and the hood over an opening that looks to the front.
    k.lathe((0, 0.24, 0), [(0, 0.14), (0.05, 0.3), (0.12, 0.38), (0.16, 0.39)], k.fleece[2], 36)
    spots = []
    for h, r in ((0.4, 0.39), (0.72, 0.385), (0.86, 0.32), (1.02, 0.2), (1.14, 0.12), (1.2, 0.09)):
        open_ = 0.95 if h < 0.8 else 0.0
        spots.append([k.at(math.sin(a) * r, h, math.cos(a) * r) for a in arc(36, open_, TAU - open_)])
    k.cloth(spots, k.fleece[2])
    k.cloth([[k.at(math.sin(a) * r * 0.93, h, math.cos(a) * r * 0.93) for a in arc(24, 0.95, TAU - 0.95)][::-1] for h, r in ((0.4, 0.39), (0.72, 0.385), (0.86, 0.32))], k.coal)
    k.rod((0, 1.18, 0), (0, 1.95, 0), 0.085, k.fleece[0], 20)
    hoop(k, (0, 1.2, 0), 0.092, 0.092, 0.014, k.brass, flat=True, sides=7)
    k.lathe((0, 0.36, 0), [(0, 0.34), (0.03, 0.33)], k.coal, 28)
    for i in range(3):
        a = i * 1.05 + 0.3
        k.rod((-math.cos(a) * 0.2, 0.42 + i * 0.03, -math.sin(a) * 0.2), (math.cos(a) * 0.2, 0.42 + i * 0.03, math.sin(a) * 0.2), 0.036, k.timber[1], 10)


def tripod_lamp(k):
    """1 by 1, 1.45 tall: a linen drum on three birch legs."""
    for i in range(3):
        a = TAU * i / 3 + 0.5
        k.rod((math.sin(a) * 0.3, 0, math.cos(a) * 0.3), (math.sin(a) * 0.03, 1.08, math.cos(a) * 0.03), 0.017, k.birch[0], 10, 0.021)
        k.rod((math.sin(a) * 0.17, 0.5, math.cos(a) * 0.17), (0, 0.56, 0), 0.009, k.brass, 7)
    k.lathe((0, 1.04, 0), [(0, 0.05), (0.04, 0.055), (0.06, 0.02), (0.12, 0.018)], k.brass, 18)
    k.lathe((0, 1.13, 0), [(0, 0.245), (0.32, 0.2)], k.lit, 36)
    for y, r in ((1.13, 0.247), (1.45, 0.202)):
        hoop(k, (0, y, 0), r, r, 0.009, k.fleece[1], flat=True, sides=6)


def candle_arch(k):
    """Small: seven candles stepping up to the middle of a birch arch."""
    box(k, (0, 0.012, 0), (0.44, 0.024, 0.08), k.birch[1], 0.008)
    k.path([(math.cos(a) * 0.2, 0.024 + math.sin(a) * 0.17, 0) for a in arc(18, 0, math.pi)], [0.014] * 19, k.birch[2], 8)
    for i in range(7):
        x = -0.186 + i * 0.062
        y = 0.028 + 0.17 * math.sqrt(max(0.0, 1 - (x / 0.2) ** 2))
        k.lathe((x, y, 0), [(0, 0.018), (0.012, 0.02), (0.02, 0.014)], k.birch[0], 12)
        k.rod((x, y + 0.02, 0), (x, y + 0.085, 0), 0.0095, k.fleece[2], 8)
        k.lathe((x, y + 0.085, 0), [(0, 0.006), (0.012, 0.0115), (0.035, 0.001)], k.lit, 8)


def paper_star(k):
    """Hung: a folded paper star with a lamp inside."""
    k.rod((0, 0.42, 0.1), (0, 0.2, 0.12), 0.004, k.coal, 5)
    points = []
    for i in range(14):
        a = math.pi / 2 + TAU * i / 14
        r = 0.33 if i % 2 == 0 else 0.135
        points.append((math.cos(a) * r, math.sin(a) * r, 0.12))
    for z in (0.215, 0.025):
        for i in range(14):
            a, b = points[i], points[(i + 1) % 14]
            face = [k.at(0, 0, z), k.at(*a), k.at(*b)]
            k.c.face(face if z > 0.1 else face[::-1], k.lit if i % 2 else k.shade)


def string_shelf(k):
    """Hung, 1 wide: birch boards in a white wire ladder, with cups, books and a fern."""
    for x in (-0.43, 0.43):
        for z in (0.015, 0.21):
            k.rod((x, -0.42, z), (x, 0.42, z), 0.0095, k.fleece[2], 7)
        for i in range(9):
            y = -0.4 + i * 0.1
            k.rod((x, y, 0.015), (x, y, 0.21), 0.0065, k.fleece[2], 6)
    for y in (-0.3, 0.0, 0.3):
        box(k, (0, y, 0.115), (0.9, 0.025, 0.21), k.birch[2], 0.01)
    books(k, -0.38, 0.02, 0.013, 0.11, 0.2, 0.15)
    for x, mat in ((0.12, k.dusk[0]), (0.23, k.fleece[0]), (0.34, k.dusk[1])):
        k.lathe((x, 0.013, 0.12), [(0, 0.03), (0.02, 0.04), (0.075, 0.042), (0.075, 0.034), (0.02, 0.03)], mat, 18)
        hoop(k, (x + 0.045, 0.055, 0.12), 0.022, 0.024, 0.007, mat, sides=6, count=14)
    k.lathe((-0.24, -0.287, 0.12), [(0, 0.05), (0.03, 0.07), (0.11, 0.075), (0.12, 0.06)], k.fleece[2], 22)
    for i in range(16):
        a = i * 2.4
        k.leaf_at((-0.24 + math.sin(a) * 0.05, -0.12 + (i % 4) * 0.02, 0.12 + math.cos(a) * 0.04), (math.sin(a), 0.7, math.cos(a) + 0.4), 0.085, k.ivy)
    for n, mat in enumerate((k.wool[0], k.dusk[2], k.fleece[1])):
        box(k, (0.18, -0.265 + n * 0.046, 0.115), (0.34 - n * 0.03, 0.044, 0.17), mat, 0.018)
    k.lathe((-0.3, 0.313, 0.12), [(0, 0.04), (0.05, 0.055), (0.1, 0.03), (0.17, 0.018), (0.18, 0.024)], k.dusk[0], 20)
    k.blob((0.0, 0.36, 0.12), (0.05, 0.047, 0.05), k.fleece[1], 3, 0)
    box(k, (0.27, 0.37, 0.09), (0.16, 0.11, 0.02), k.birch[1], 0.006, pitch=-0.12)


def painted_horse(k):
    """Small: a carved wooden horse in red, with a flowered saddle."""
    coat = material("Horse red", "B8432F", 0.5)
    for x in (-0.075, 0.075):
        for z in (-0.028, 0.028):
            k.lathe((x, 0, z), [(0, 0.021), (0.05, 0.022), (0.13, 0.034)], coat, 12)
    k.path([(-0.125, 0.15, 0), (-0.09, 0.165, 0), (0, 0.158, 0), (0.08, 0.17, 0), (0.12, 0.21, 0)], [0.036, 0.057, 0.055, 0.056, 0.046], coat, 16)
    k.path([(0.09, 0.19, 0), (0.125, 0.25, 0), (0.135, 0.29, 0)], [0.054, 0.043, 0.036], coat, 14)
    k.path([(0.115, 0.298, 0), (0.16, 0.285, 0), (0.198, 0.262, 0)], [0.036, 0.033, 0.024], coat, 14)
    for z in (-0.017, 0.017):
        k.lathe((0.118, 0.318, z), [(0, 0.012), (0.03, 0.002)], coat, 8)
        k.blob((0.158, 0.296, z * 1.75), (0.005,) * 3, k.coal, 1, 0)
    k.path([(0.0, 0.158 + math.cos(a) * 0.058, math.sin(a) * 0.058) for a in arc(18, -1.7, 1.7)], [0.0165] * 19, k.dusk[0], 7)
    for x in (-0.022, 0.022):
        k.path([(x, 0.158 + math.cos(a) * 0.061, math.sin(a) * 0.061) for a in arc(18, -1.7, 1.7)], [0.0065] * 19, k.fleece[2], 6)
    k.path([(0.075, 0.235, 0), (0.098, 0.285, 0), (0.112, 0.318, 0)], [0.017, 0.021, 0.014], k.fleece[2], 9)
    for i in range(5):
        a = TAU * i / 5
        for z in (-0.066, 0.066):
            k.blob((-0.07 + math.cos(a) * 0.017, 0.165 + math.sin(a) * 0.017, z * 0.86), (0.009, 0.009, 0.005), k.mustard, 1, 0)


def olive_tree(k):
    """1 by 1, 1.6 tall: a slim olive tree in a round white pot."""
    k.lathe((0, 0, 0), [(0, 0.15), (0.03, 0.2), (0.14, 0.235), (0.28, 0.215), (0.33, 0.19), (0.33, 0.165), (0.29, 0.17)], k.fleece[2], 32)
    k.lathe((0, 0.29, 0), [(0, 0.18), (0.012, 0.165)], k.brown, 20)
    grey = [material(f"Olive leaf {i}", c, 0.85) for i, c in enumerate(("7F8F62", "93A277", "69794F"))]
    k.path([(0, 0.29, 0), (0.02, 0.55, 0.01), (-0.01, 0.8, -0.01), (0.015, 1.02, 0)], [0.026, 0.021, 0.019, 0.015], k.wool[1], 10)
    for i in range(12):
        a = i * 2.4
        base = 0.78 + (i % 6) * 0.05
        far, tall = 0.2 + (i % 3) * 0.05, base + 0.24 + (i * 0.37 % 1) * 0.26
        tip = (math.sin(a) * far, tall, math.cos(a) * far)
        k.path([(0, base, 0), (tip[0] * 0.45, base + (tall - base) * 0.6, tip[2] * 0.45), tip], [0.009, 0.007, 0.004], k.wool[1], 6)
        for n in range(11):
            t = 0.3 + n * 0.07
            at = (tip[0] * t, base + (tall - base) * t ** 0.8, tip[2] * t)
            turn = a + (1.3 if n % 2 else -1.3)
            k.leaf_at(at, (math.sin(turn), 0.8, math.cos(turn)), 0.085, grey)


def sheepskin(k):
    """2 by 1: a white sheepskin on the floor."""
    skin = []
    for i in range(25):
        x = -0.84 + i * 0.068
        # Broad flanks, drawn in at the middle and at the neck, with four short legs.
        half = 0.3 + 0.1 * math.cos((x + 0.05) * 7.5) * (1 if abs(x) < 0.75 else 0.2) - 0.16 * max(0.0, abs(x) - 0.62) / 0.22
        skin.append([(x, 0.014 + 0.012 * (1 - abs(n / 5 - 1)), (n / 5 - 1) * half) for n in range(11)])
    fluffy(k, skin, lambda i: (0, 1, 0), k.fleece)


def lattice_rug(k):
    """3 by 2: cream wool with a thin charcoal lattice."""
    cols, rows = 72, 48

    def yarn(i, j):
        a, b = (i + j) % 12, (i - j) % 12
        return k.coal if a == 0 or b == 0 else k.fleece[0]

    flat_rug(k, 2.7, 1.8, yarn, cols, rows, 0.022)
    for z, way in ((0.9, 1), (-0.9, -1)):
        fringe(k, -1.33, 1.33, 0.014, z, 0.075 * way, k.fleece[1], 46, flat=True)


PIECES = (
    rattan_bed, peacock_chair, egg_chair, floor_cushions, leather_pouf, carved_table, cane_sideboard,
    pampas_grass, wicker_lamp, pierced_lanterns, macrame_wall, basket_wall, sunburst_mirror,
    kilim_rug, jute_rug,
    birch_bed, wool_sofa, fleece_chair, wishbone_chair, birch_table, birch_sideboard, cone_fireplace,
    tripod_lamp, candle_arch, paper_star, string_shelf, painted_horse, olive_tree, sheepskin,
    lattice_rug,
)


def painted(build):
    def run(k):
        paint(k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 301)
