"""Build the football clubs' houses in the village style.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-clubhouses.py -- [name ...]

Each is as deep as the houses of model-town.py and faces the same way, so the town takes either.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy

town = runpy.run_path(str(Path(__file__).with_name("model-town.py")))
Kit, material, assets, shell, wing, hip, entry, porch, dial, round_roof, stack, slate = (town[n] for n in (
    "Kit", "material", "assets", "shell", "wing", "hip", "entry", "porch", "dial", "round_roof", "stack", "slate"))
P = town["base"]["P"]


def paints(name, *colors):
    return [material(f"{name} {i}", color) for i, color in enumerate(colors)]


def football(k, x, y, z, r):
    """The club's ball, with its dark panels to the front."""
    k.blob((x, y, z), (r,) * 3, k.cream, 3, 0)
    for a in range(-1, 5):
        tilt = 0 if a < 0 else 1.05
        turn = a * math.tau / 5 + math.pi / 2
        out = (math.sin(tilt) * math.cos(turn), math.sin(tilt) * math.sin(turn), math.cos(tilt))
        near, far = [tuple(c + o * d for c, o in zip((x, y, z), out)) for d in (r * 0.86, r * 1.015)]
        k.rod(near, far, r * 0.36, k.iron, 5)


def pennant(k, x, y, z, first, second, length=0.62):
    """A swallow-tailed flag in the club's colours, blown to the right."""
    k.rod((x, y - 0.72, z), (x, y + 0.24, z), 0.024, k.timber)
    k.blob((x, y + 0.27, z), (0.05,) * 3, k.brass, 1, 0)
    for i in range(7):
        tall = 0.36 - i * 0.026
        k.block((x + 0.05 + (i + 0.5) * length / 7, y - i * 0.012, z + 0.05 * math.sin(i * 1.1)), (length / 7 + 0.012, tall, 0.03),
                first if i % 4 < 2 else second, 0.006)


def bunting(k, a, b, colors, drop=0.16, count=11):
    line = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - drop * math.sin(math.pi * t), a[2] + (b[2] - a[2]) * t) for t in (i / count for i in range(count + 1))]
    k.path(line, [0.011] * len(line), k.cream, 5)
    for i, (p, q) in enumerate(zip(line, line[1:])):
        middle = [(m + n) / 2 for m, n in zip(p, q)]
        corners = [P(*p), P(*q), P(middle[0], middle[1] - 0.19, middle[2] + 0.02)]
        mat = colors[i % len(colors)]
        k.c.face(corners, mat)
        k.c.face(corners[::-1], mat)


def bench(k, x, z, width, top):
    for side in (-1, 1):
        k.block((x + side * width * 0.38, 0.17, z), (0.09, 0.34, 0.26), k.timber)
    k.block((x, 0.37, z), (width, 0.07, 0.31), top)


def boards(k, half, height, z, mats, step=0.2):
    """Weatherboard over a front."""
    for i in range(int(height / step)):
        k.block((0, 0.12 + i * step, z), (half * 2 - 0.1, step * 0.95, 0.06), mats, 0.012)


def blaze(k):
    """The home side's: a patched-up shed under an old fire lookout."""
    ember, teal = paints("Ember", "DF6B2D", "CC5B24", "E8803F"), paints("Pine teal", "28555C", "21484E", "30636B")
    worn = paints("Sunbleached board", "B99468", "AA8459", "C6A378")
    wing(k, 0.55, 1.42, 2.08, 1.12, worn[0], [*ember, ember[0], k.plank[0]])
    for i in range(10):
        k.block((0.55, 0.13 + i * 0.2, 1.14), (2.72, 0.19, 0.06), worn, 0.012)
    # Patches nailed on where the weather came in.
    for x, y, w, h, roll in ((1.52, 0.52, 0.5, 0.3, 0.08), (1.6, 1.78, 0.4, 0.26, -0.1), (-0.52, 1.84, 0.46, 0.22, 0.06)):
        k.block((x, y, 1.19), (w, h, 0.04), k.plank, 0.01, roll=roll)
        for dx in (-0.4, 0.4):
            k.blob((x + dx * w, y, 1.215), (0.017,) * 3, k.iron, 1, 0)
    entry(k, 0.16, teal)
    k.window(1.34, 1.18, 1.2, 0.62, 0.6, False, True)
    k.window(1.99, 1.18, 0, 0.62, 0.62, False, False, True)
    football(k, 0.55, 2.66, 1.26, 0.27)
    # The lookout: four legs, a ladder, a railed deck and a bell under a little roof.
    x0, z0, deck = -1.42, 0.25, 3.02
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.rod((x0 + sx * 0.52, 0, z0 + sz * 0.52), (x0 + sx * 0.4, deck, z0 + sz * 0.4), 0.075, k.timber, 8)
            k.rod((x0 + sx * 0.4, deck, z0 + sz * 0.4), (x0 + sx * 0.4, deck + 1.2, z0 + sz * 0.4), 0.05, k.timber, 8)
            k.block((x0 + sx * 0.52, 0.1, z0 + sz * 0.52), (0.27, 0.2, 0.27), k.stone, 0.05)
    for y in (0.95, 1.95):
        r = 0.5 - 0.035 * y
        for s in (-1, 1):
            k.rod((x0 - r, y, z0 + s * r), (x0 + r, y + 0.62, z0 + s * r), 0.034, k.timber)
            k.rod((x0 + s * r, y, z0 - r), (x0 + s * r, y + 0.62, z0 + r), 0.034, k.timber)
    k.block((x0, deck, z0), (1.18, 0.1, 1.18), k.plank)
    for s in (-1, 1):
        for y in (deck + 0.24, deck + 0.44):
            k.block((x0, y, z0 + s * 0.5), (1.04, 0.05, 0.045), ember if s > 0 and y > deck + 0.3 else k.timber)
            k.block((x0 + s * 0.5, y, z0), (0.045, 0.05, 1.04), k.timber)
    k.lathe((x0, deck + 1.16, z0), [(0, 0.88), (0.07, 0.88), (0.62, 0.05)], teal, 4, math.pi / 4)
    k.blob((x0, deck + 1.82, z0), (0.065,) * 3, k.brass, 1, 0)
    k.lathe((x0, deck + 0.62, z0), [(0, 0.18), (0.05, 0.17), (0.16, 0.115), (0.29, 0.08), (0.34, 0.02)], k.brass, 14)
    k.rod((x0, deck + 0.94, z0), (x0, deck + 1.2, z0), 0.02, k.iron)
    k.blob((x0, deck + 0.6, z0), (0.05,) * 3, k.iron, 1, 0)
    for s in (-0.15, 0.15):
        k.rod((x0 + s, 0, z0 + 0.86), (x0 + s, deck, z0 + 0.56), 0.027, k.plank)
    for i in range(10):
        y = 0.24 + i * 0.29
        k.rod((x0 - 0.15, y, z0 + 0.86 - 0.1 * y), (x0 + 0.15, y, z0 + 0.86 - 0.1 * y), 0.021, k.plank)
    bunting(k, (x0 + 0.5, deck + 0.42, z0 + 0.54), (1.95, 2.2, 1.42), [ember[0], k.cream, teal[0]])
    bench(k, 1.35, 1.6, 1.05, ember)
    football(k, 0.72, 0.13, 1.72, 0.13)


def harbour(k):
    """Harbour Rovers': an upturned hull for a roof."""
    sea, red, night = paints("Harbour green", "1F7F70", "1A6E61", "298F7F"), paints("Hull red", "B9473A", "A83E33", "C65546"), material("Keel navy", "2B3345")
    shell(k, 3.7, 1.95, sea[1])
    boards(k, 1.85, 1.9, 1.15, sea)
    # The hull lies keel up, its bow to the right.
    count, rows = 14, 8
    def rib(i):
        t = i / count
        x = -2.12 + 4.3 * t
        # Blunt astern, sharp ahead.
        full = min(1, 0.80 + 0.9 * t) if t < 0.3 else math.cos((t - 0.3) / 0.7 * math.pi / 2) ** 0.62
        return x, 1.62 * full, 1.86 + 0.30 * max(0, t - 0.6) ** 2 * 6, 1.50 * (0.30 + 0.70 * full ** 0.75)
    def skin(i, j, grow=0.0):
        x, deep, foot, rise = rib(i)
        a = math.pi * j / rows
        return x, foot + (rise + grow) * math.sin(a) ** 0.78, -(deep + grow) * math.cos(a)
    for i in range(count):
        for j in range(rows):
            paint = k.cream if j in (1, rows - 2) else red[(i // 3 + j) % 3]
            quad = [skin(i, j), skin(i + 1, j), skin(i + 1, j + 1), skin(i, j + 1)]
            inner = [skin(i, j, -0.07), skin(i + 1, j, -0.07), skin(i + 1, j + 1, -0.07), skin(i, j + 1, -0.07)]
            k.solid([[P(*p) for p in quad], [P(*p) for p in inner]] + [[P(*quad[n - 1]), P(*quad[n]), P(*inner[n]), P(*inner[n - 1])] for n in range(4)], paint)
    # Straked, with a wale at the foot and the keel on top.
    for j in range(1, rows):
        k.path([skin(i, j, 0.012) for i in range(count + 1)], [0.021] * (count + 1), night if j in (1, rows - 1) else red[1], 5)
    for j in (0, rows):
        k.path([skin(i, j, 0.03) for i in range(count + 1)], [0.062] * (count + 1), k.timber, 7)
    k.path([(p[0], p[1] + 0.03, p[2]) for p in (skin(i, rows // 2) for i in range(count + 1))], [0.066] * (count + 1), night, 7)
    stern = [P(*skin(0, j, -0.02)) for j in range(rows + 1)]
    for n in range(1, rows):
        for face in ([stern[0], stern[n], stern[n + 1]], [stern[0], stern[n + 1], stern[n]]):
            k.c.face(face, red[1])
    entry(k, 0, red)
    for x in (-1.22, 1.22):
        k.window(x, 1.2, 1.19, 0.56, 0.58, False, x > 0)
    # Lifebuoys, a net hung to dry with its floats, crossed oars, and a mast for the pennant.
    for x, y, r in ((-0.72, 0.62, 0.21), (1.86, 1.0, 0.0)):
        for i in range(12) if r else ():
            a, b = i * math.tau / 12, (i + 1) * math.tau / 12
            k.rod((x + r * math.cos(a), y + r * math.sin(a), 1.27), (x + r * math.cos(b), y + r * math.sin(b), 1.27), 0.058, red[0] if i % 3 else k.cream)
    for i in range(8):
        k.rod((1.93, 0.42 + i * 0.02, -0.92 + i * 0.25), (1.93, 1.72 - 0.16 * math.sin(i * 0.9), -0.92 + i * 0.25), 0.011, k.cream, 4)
    for i in range(6):
        y = 0.5 + i * 0.22
        k.rod((1.94, y, -0.92), (1.94, y, 0.83), 0.011, k.cream, 4)
    for i in range(6):
        k.blob((1.98, 1.7 - 0.1 * (i % 2), -0.88 + i * 0.34), (0.085,) * 3, k.bloom[3] if i % 2 else red[0], 1, 0)
    k.rod((-1.9, 0, 1.42), (-1.9, 4.05, 1.42), 0.052, k.timber, 8, 0.034)
    k.rod((-2.2, 3.2, 1.42), (-1.55, 3.2, 1.42), 0.026, k.timber)
    pennant(k, -1.9, 3.92, 1.42, sea[0], k.cream, 0.8)
    bunting(k, (-1.85, 3.18, 1.42), (1.98, 2.18, 1.6), [sea[0], k.cream, red[0]], 0.12, 13)
    # An anchor against the wall.
    x, z = 1.62, 1.55
    k.rod((x, 0.1, z), (x - 0.1, 0.92, z - 0.16), 0.036, k.iron)
    k.path([(x + 0.3 * math.cos(a), 0.36 + 0.3 * math.sin(a), z) for a in (math.pi * (1 + i / 8) for i in range(9))], [0.02, *[0.042] * 7, 0.02], k.iron)
    k.rod((x - 0.29, 0.8, z - 0.13), (x + 0.12, 0.8, z - 0.13), 0.026, k.iron)
    k.barrel(-1.5, 1.5, 1.1)
    k.barrel(-1.12, 1.6, 0.8)


def foundry(k):
    """Foundry Athletic's: a brick shop with a saw-tooth roof and a chimney."""
    brick, amber = paints("Soot brick", "8C4A3A", "7D4033", "9A5746", "6E3A30"), paints("Foundry amber", "E6A62E", "D69626", "F0B544")
    dark = paints("Works iron", "33313A", "3D3B45", "2B2931")
    shell(k, 3.96, 2.3, brick[1])
    # Brickwork in courses at the corners and along the foot of the front.
    for row in range(14):
        y = 0.36 + row * 0.135
        for side in (-1, 1):
            for j in range(2):
                k.block((side * (1.83 - j * 0.27 - (row % 2) * 0.11), y, 1.16), (0.25, 0.115, 0.07), brick, 0.012)
    for i in range(16):
        k.block((-1.86 + i * 0.248, 2.24, 1.19), (0.235, 0.13, 0.14), brick, 0.015)
        k.block((-1.86 + i * 0.248, 2.4, 1.16), (0.12, 0.13, 0.13), brick, 0.015)
    # Three teeth, each with its glass to the left and its slope to the right.
    for n in range(3):
        left = -1.98 + n * 1.32
        for z in (-1.17, 1.13):
            k.solid([[P(left, 2.3, z + d), P(left + 1.32, 2.3, z + d), P(left, 3.28, z + d)] for d in (-0.06, 0.06)] +
                    [[P(*a, z - 0.06), P(*b, z - 0.06), P(*b, z + 0.06), P(*a, z + 0.06)] for a, b in (((left, 2.3), (left + 1.32, 2.3)), ((left + 1.32, 2.3), (left, 3.28)), ((left, 3.28), (left, 2.3)))], brick[n])
        angle = math.atan2(0.98, 1.32)
        for row in range(5):
            t = (row + 0.5) / 5
            for i in range(6):
                k.block((left + 1.32 * t, 3.32 - 0.98 * t, -1.13 + i * 0.45), (0.40, 0.06, 0.435), dark, 0.018, roll=-angle)
        k.block((left - 0.02, 2.82, 0), (0.06, 0.8, 2.2), k.glass, 0.01)
        for i in range(6):
            k.block((left - 0.05, 2.82, -1.1 + i * 0.44), (0.05, 0.84, 0.05), dark[0])
        k.block((left - 0.04, 3.29, 0), (0.12, 0.1, 2.5), amber, 0.02)
        k.block((left - 0.04, 2.4, 0), (0.12, 0.09, 2.4), dark[0], 0.02)
    # The chimney, banded in the club's amber.
    k.block((1.42, 1.4, -1.0), (0.78, 2.8, 0.7), brick[3], 0.03)
    k.lathe((1.42, 2.7, -1.0), [(0, 0.40), (0.95, 0.35), (1.25, 0.34), (1.9, 0.31), (2.2, 0.30), (2.28, 0.37), (2.42, 0.37)],
            [brick[1], amber[0], brick[1], amber[0], brick[0], dark[0]], 16)
    # The works door, two leaves on iron straps, under a great cog.
    for side in (-1, 1):
        for i in range(3):
            k.block((side * (0.12 + i * 0.215), 0.95, 1.21), (0.205, 1.7, 0.08), amber, 0.015)
        for y in (0.42, 1.42):
            k.block((side * 0.34, y, 1.27), (0.6, 0.075, 0.035), dark[0], 0.01)
        k.block((side * 0.76, 0.97, 1.2), (0.13, 1.86, 0.15), dark[0], 0.02)
        k.blob((side * 0.07, 0.92, 1.29), (0.045,) * 3, k.brass, 1, 0)
        k.lantern(side * 1.02, 1.62, 1.32)
    k.block((0, 1.9, 1.2), (1.66, 0.14, 0.17), dark[0], 0.02)
    k.block((0, 0.06, 1.45), (1.6, 0.12, 0.42), k.stone, 0.03)
    x, y, z = 0, 2.84, 1.36
    k.block((0, 2.6, 1.22), (0.16, 0.9, 0.12), dark[0])
    for i in range(10):
        a = i * math.tau / 10
        k.block((x + 0.47 * math.sin(a), y + 0.47 * math.cos(a), z - 0.02), (0.17, 0.2, 0.13), amber, 0.02, roll=a)
    dial(k, x, y, z + 0.05, 0.45, amber[1], amber[0])
    football(k, x, y, z + 0.05, 0.23)
    k.window(-1.42, 1.16, 1.19, 0.6, 0.86, False, False)
    k.window(1.42, 1.16, 1.19, 0.6, 0.86, False, False)
    # Barrels of coke and a stack of ingots.
    k.barrel(-1.62, 1.6, 1.05)
    for i in range(9):
        k.blob((-1.62 + k.rng.uniform(-0.13, 0.13), 0.56, 1.6 + k.rng.uniform(-0.13, 0.13)), (0.075,) * 3, dark, 1, 0.3)
    for x, y in ((1.2, 0.08), (1.5, 0.08), (1.8, 0.08), (1.35, 0.2), (1.65, 0.2), (1.5, 0.32)):
        k.block((x, y, 1.6), (0.27, 0.115, 0.4), k.stone[0] if y < 0.3 else amber[0], 0.035)


DIGITS = {"1": "cf", "2": "abged", "7": "abc"}


def digit(k, x, y, z, tall, what, mat):
    """A figure of a scoreboard, in bars."""
    w, h = tall * 0.46, tall / 2
    bars = {"a": (0, h, 1), "g": (0, 0, 1), "d": (0, -h, 1), "b": (w / 2, h / 2, 0), "c": (w / 2, -h / 2, 0), "f": (w / 2, h / 2, 0), "e": (-w / 2, -h / 2, 0)}
    for bar in DIGITS[what]:
        dx, dy, lying = bars[bar]
        k.block((x + dx, y + dy, z), (w, 0.055, 0.03) if lying else (0.055, h, 0.03), mat, 0.008)


def club_town(k):
    """Town's: a social club with a scoreboard over its awning and a floodlight at each end."""
    blue, white = paints("Club blue", "35629C", "2D568A", "4272AD"), material("Club white", "F1E9D3")
    wash = material("Club limewash", "E9DDBF")
    shell(k, 3.9, 2.9, wash)
    hip(k, 2.88, slate(k), 2.14, 1.36)
    for i in range(13):
        k.block((-1.86 + i * 0.31, 0.44, 1.16), (0.3, 0.6, 0.07), blue, 0.012)
    for side in (-1, 1):
        k.block((side * 1.24, 0.77, 1.18), (1.44, 0.07, 0.11), white, 0.015)
    entry(k, 0, blue)
    for x in (-1.22, 1.22):
        k.window(x, 1.27, 1.17, 0.94, 0.66, False, False)
        for i in range(9):
            cloth = blue[0] if i % 2 == 0 else white
            at = x + 1.3 * (i - 4) / 9
            k.block((at, 1.86, 1.42), (1.3 / 9 + 0.004, 0.07, 0.66), cloth, pitch=0.42)
            k.block((at, 1.67, 1.71), (1.3 / 9, 0.16, 0.06), cloth, 0.03)
    # The scoreboard: home two, away one.
    k.block((0, 2.92, 1.36), (2.5, 1.06, 0.16), k.timber[1], 0.03)
    k.block((0, 2.92, 1.44), (2.34, 0.92, 0.05), material("Scoreboard green", "2C4A3C"), 0.015)
    for x, paint, score in ((-0.6, blue[2], "2"), (0.6, k.red[0], "1")):
        k.block((x, 3.22, 1.48), (0.86, 0.17, 0.03), paint, 0.01)
        k.block((x, 2.8, 1.475), (0.5, 0.58, 0.03), k.iron, 0.01)
        digit(k, x if score != "1" else x - 0.1, 2.8, 1.5, 0.4, score, k.cream)
    for y in (2.72, 2.9):
        k.block((0, y, 1.48), (0.06, 0.06, 0.03), k.cream, 0.008)
    football(k, 0, 3.62, 1.36, 0.2)
    for side in (-1, 1):
        k.rod((side * 1.02, 3.42, 1.36), (side * 1.02, 3.62, 1.36), 0.03, k.iron)
        # Four lamps on a leaning mast.
        x = side * 1.86
        k.rod((x, 2.6, -0.86), (x, 4.62, -0.86), 0.05, k.iron, 8, 0.036)
        for y in (3.4, 4.0):
            k.rod((x - 0.1, y, -0.86), (x + 0.1, y + 0.3, -0.86), 0.014, k.iron, 5)
        k.block((x, 4.78, -0.8), (0.72, 0.52, 0.07), k.iron, 0.02, pitch=0.3)
        for dx in (-0.17, 0.17):
            for dy in (-0.12, 0.12):
                k.rod((x + dx, 4.78 + dy, -0.8), (x + dx, 4.76 + dy, -0.7), 0.105, k.cream, 12)
                k.rod((x + dx, 4.76 + dy, -0.7), (x + dx, 4.757 + dy, -0.685), 0.082, k.glass, 12)
        bench(k, side * 1.3, 1.62, 0.95, blue)
        k.pot(side * 0.62, 1.55, 1.1)


def trophy(k, x, y, z, size, name="Champion gold"):
    gold = [material(name, "EDB73A", 0.35)]
    k.lathe((x, y, z), [(h * size, r * size) for h, r in ((0, 0.24), (0.08, 0.24), (0.12, 0.13), (0.26, 0.06), (0.36, 0.09), (0.46, 0.24), (0.66, 0.33), (0.92, 0.36), (0.97, 0.40), (1.0, 0.40), (1.0, 0.33), (0.9, 0.28))], gold, 20)
    for side in (-1, 1):
        k.path([(x + side * r * size, y + h * size, z) for r, h in ((0.33, 0.88), (0.50, 0.90), (0.56, 0.74), (0.46, 0.58), (0.27, 0.52))], [0.035 * size] * 5, gold)


def summit(k):
    """Summit United's: marble, banners and a golden cup nobody could miss."""
    wine, marble = paints("Champion wine", "7C2440", "6C1E37", "8B2D4B"), paints("Pale marble", "EFE6D2", "E4D9C2", "F6EFDF")
    # Marble at the corners too, where the village has oak.
    oak, k.timber = k.timber, marble
    shell(k, 3.72, 3.3, marble[0])
    k.timber = oak
    hip(k, 3.32, wine, 2.0, 1.32)
    for y, grow, tall in ((2.06, 0.12, 0.13), (3.2, 0.26, 0.16)):
        k.block((0, y, 0), (3.78 + grow, tall, 2.36 + grow), marble[2], 0.03)
    # A round tower at each front corner.
    for side in (-1, 1):
        x, z = side * 1.74, 0.94
        k.lathe((x, 0, z), [(0, 0.5), (0.34, 0.5), (0.42, 0.48), (2.0, 0.48), (2.1, 0.53), (2.18, 0.48), (3.5, 0.48), (3.62, 0.54), (3.74, 0.54)],
                [k.stone[1], marble[2], marble[0], marble[2], marble[2], marble[0], marble[2], k.brass], 18)
        round_roof(k, x, 3.76, z, 0.54, 0.86, wine)
        k.blob((x, 4.72, z), (0.11,) * 3, k.brass, 2, 0)
        for y in (1.24, 2.72):
            k.window(x, y, z + 0.48, 0.3, 0.62, False, False)
        # A banner beside the door, gold on wine.
        k.rod((side * 1.24, 3.02, 1.3), (side * 0.72, 3.02, 1.3), 0.024, k.brass)
        k.block((side * 0.98, 2.56, 1.29), (0.44, 0.88, 0.03), wine[0], 0.006)
        k.block((side * 0.98, 2.16, 1.29), (0.24, 0.24, 0.028), wine[0], 0.004, roll=math.pi / 4)
        k.block((side * 0.98, 2.62, 1.315), (0.09, 0.8, 0.02), k.brass, 0.004)
        dial(k, side * 0.98, 2.62, 1.34, 0.15, marble[2], k.brass)
        k.lathe((side * 0.64, 0, 1.6), [(0, 0.19), (0.24, 0.19), (0.3, 0.13), (1.86, 0.115), (1.92, 0.18), (2.02, 0.18)], marble[2], 14)
        k.lantern(side * 1.06, 1.42, 1.32)
        # Clipped trees in gilded tubs.
        k.lathe((side * 1.2, 0, 1.68), [(0, 0.13), (0.22, 0.17), (0.26, 0.18)], k.brass, 12)
        k.rod((side * 1.2, 0.24, 1.68), (side * 1.2, 0.5, 1.68), 0.03, k.timber)
        for y, r in ((0.6, 0.18), (0.86, 0.13), (1.04, 0.08)):
            k.blob((side * 1.2, y, 1.68), (r,) * 3, k.ivy, 2, 0.1)
    k.window(0, 2.68, 1.18, 0.62, 0.8, False, False)
    k.door(0, 1.2, 0.84, 1.62, wine, 0.24)
    for i in range(2):
        k.block((0, 0.06 + i * 0.1, 1.62 - i * 0.13), (1.72 - i * 0.2, 0.12, 0.42), marble[1], 0.02)
    k.block((0, 2.08, 1.48), (1.66, 0.13, 0.62), marble[2], 0.03)
    k.block((0, 2.2, 1.5), (1.74, 0.09, 0.68), k.brass, 0.02)
    # The cup, on a plinth over the front.
    k.block((0, 3.62, 0.86), (0.92, 0.74, 0.66), marble[2], 0.04)
    k.block((0, 4.0, 0.86), (1.06, 0.1, 0.8), k.brass, 0.02)
    for x in (-0.24, 0, 0.24):
        k.blob((x, 3.66, 1.2), (0.075, 0.075, 0.03), k.brass, 1, 0)
    trophy(k, 0, 4.05, 0.86, 1.24)


def cup(k):
    """The same cup once Blaze have won it, on what they had lying about. Summit's own is hidden by
    its paint, so this one's has another name."""
    ember = paints("Ember", "DF6B2D", "CC5B24", "E8803F")
    k.block((0, 0.05, 0), (0.78, 0.1, 0.72), k.stone, 0.03)
    for i in range(4):
        k.block((0, 0.19 + i * 0.15, 0), (0.62, 0.135, 0.56), k.plank, 0.014)
    for sx in (-1, 1):
        for sz in (-1, 1):
            k.block((sx * 0.3, 0.42, sz * 0.27), (0.07, 0.64, 0.07), k.timber, 0.012)
    k.block((0, 0.77, 0), (0.74, 0.07, 0.68), k.timber, 0.016)
    # A cloth in the club's colours, hanging down the front.
    k.block((0, 0.815, 0.02), (0.44, 0.022, 0.7), ember[0], 0.006)
    k.block((0, 0.62, 0.365), (0.44, 0.4, 0.02), ember[0], 0.006)
    k.block((0, 0.44, 0.367), (0.44, 0.05, 0.022), k.cream, 0.004)
    trophy(k, 0, 0.82, 0, 1.1, "Cup gold")


models = {"club-cup": cup, "club-blaze": blaze, "club-harbour": harbour, "club-foundry": foundry, "club-town": club_town, "club-summit": summit}
if __name__ == "__main__":
    finish = runpy.run_path(str(Path(__file__).with_name("town-finish.py")))
    selected = set(sys.argv[sys.argv.index("--") + 1:]) if "--" in sys.argv else set()
    if selected - models.keys():
        raise ValueError(f"Unknown models {selected - models.keys()}")
    for seed, (name, build) in enumerate(models.items(), 90):
        if selected and name not in selected:
            continue
        bpy.ops.wm.read_factory_settings(use_empty=True)
        kit = Kit(seed)
        build(kit)
        finish["finer"](kit)
        kit.c.build(name)
        finish["shade"](kit, name)
        bpy.ops.export_scene.gltf(filepath=str(assets / "town" / (name + ".glb")), export_format="GLB",
                                  export_vertex_color="ACTIVE")
