"""Dining sets in six woods, speakers, records, and a varsity corner for the farmhouse, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-den.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`.
The varsity pieces belong to a made-up school team, in claret and gold.
"""
import math
import re
import runpy
from pathlib import Path

lounge = runpy.run_path(str(Path(__file__).with_name("model-lounge.py")))
box, turned, disc, picture, export, material, glow = (
    lounge["retro"][n] for n in ("box", "turned", "disc", "picture", "export", "material", "glow"))
TAU = math.tau

LETTERS = {
    "A": (".##.", "#..#", "####", "#..#", "#..#"), "B": ("###.", "#..#", "###.", "#..#", "###."),
    "C": (".###", "#...", "#...", "#...", ".###"), "E": ("####", "#...", "###.", "#...", "####"),
    "G": (".###", "#...", "#.##", "#..#", ".###"), "H": ("#..#", "#..#", "####", "#..#", "#..#"),
    "L": ("#...", "#...", "#...", "#...", "####"), "M": ("#...#", "##.##", "#.#.#", "#...#", "#...#"),
    "O": (".##.", "#..#", "#..#", "#..#", ".##."), "S": (".###", "#...", ".##.", "...#", "###."),
    "T": ("###", ".#.", ".#.", ".#.", ".#."), "U": ("#..#", "#..#", "#..#", "#..#", ".##."),
    "V": ("#...#", "#...#", "#...#", ".#.#.", "..#.."), "Y": ("#.#", "#.#", ".#.", ".#.", ".#."),
    "P": ("###.", "#..#", "###.", "#...", "#..."), "Z": ("####", "...#", ".##.", "#...", "####"), "I": ("###", ".#.", ".#.", ".#.", "###"),
    "8": (".##.", "#..#", ".##.", "#..#", ".##."), "9": (".###", "#..#", ".###", "...#", "###."),
    "1": (".#.", "##.", ".#.", ".#.", "###"), "4": ("#..#", "#..#", "####", "...#", "...#"),
    "2": ("###.", "...#", ".##.", "#...", "####"), "7": ("####", "...#", "..#.", ".#..", ".#.."),
    " ": ("..",) * 5, ":": (".", "#", ".", "#", "."),
}


def paint(k):
    """Paints only these pieces use."""
    def tones(name, *colors):
        return [material(f"{name} {i}", color, 0.7) for i, color in enumerate(colors)]

    k.woods = {
        "oak": tones("Golden oak", "BE8A4F", "A9763E", "CF9C62"),
        "maple": tones("Maple", "E2BE88", "D2AB72", "EDCD9C"),
        "walnut": tones("Dark walnut", "6E4631", "5B3826", "80543C"),
        "cherry": tones("Cherry wood", "A2512F", "8A4226", "B4623C"),
        "pine": tones("Knotty pine", "E0B872", "CDA25C", "ECC98A"),
        "mahogany": tones("Mahogany", "6A2E22", "562318", "7E3C2C"),
    }
    k.claret = tones("Claret", "7C2430", "651B26", "93323E")
    k.gold = material("School gold", "D8A23A", 0.6)
    k.trophy = [material(f"Trophy {i}", c, 0.25) for i, c in enumerate(("D9A93E", "C3C6C4", "B07442"))]
    k.felt = material("Green felt", "4E6B50", 0.95)


def words(k, text, at, tall, mat, thick=0.012, backing=None):
    """Block capitals facing +Z about `at`, `tall` high, on a border of `backing` if given."""
    cell = tall / 5
    wide = sum(len(LETTERS[c][0]) + 1 for c in text) - 1
    left = at[0] - wide * cell / 2
    inked, x = set(), 0
    for c in text:
        for r, row in enumerate(LETTERS[c]):
            for run in re.finditer("#+", row):
                a, b = run.span()
                centre = (left + (x + (a + b) / 2) * cell, at[1] + (2 - r) * cell, at[2])
                box(k, centre, ((b - a) * cell + 0.0006, cell + 0.0006, thick), mat, 0.001)
                inked.update((x + n, r) for n in range(a, b))
        x += len(LETTERS[c][0]) + 1
    if not backing:
        return
    # In thirds of a cell, one flat sheet, so that no two pieces of it lie over each other.
    border = {(cx * 3 + i, r * 3 + j) for cx, r in inked for i in range(-1, 4) for j in range(-1, 4)}
    third, z = cell / 3, at[2] - thick * 0.42
    for row in sorted({j for _, j in border}):
        across = sorted(i for i, j in border if j == row)
        while across:
            n = 1
            while n < len(across) and across[n] == across[0] + n:
                n += 1
            x0, x1 = left + across[0] * third, left + (across[0] + n) * third
            y1 = at[1] + 2.5 * cell - row * third
            k.c.face([k.at(x0, y1 - third, z), k.at(x1, y1 - third, z), k.at(x1, y1, z), k.at(x0, y1, z)], backing)
            across = across[n:]


def hoop(k, at, rx, ry, thick, mat, flat=False, sides=8, count=28):
    x, y, z = at
    k.path([(x + math.cos(a) * rx, y, z + math.sin(a) * ry) if flat else (x + math.cos(a) * rx, y + math.sin(a) * ry, z)
            for a in (TAU * i / count for i in range(count + 1))], [thick] * (count + 1), mat, sides)


def planks(k, wide, deep, y, thick, wood, count, bevel=0.012):
    """A top laid of boards along X."""
    for i in range(count):
        box(k, (0, y - thick / 2, -deep / 2 + deep * (i + 0.5) / count), (wide, thick, deep / count - 0.002), wood[(i * 2) % 3], bevel)


def slab(k, half_x, half_z, y, thick, mat, power=1.0, edge=0.012):
    """A round, oval or round-cornered top: `power` 1 is an oval, lower is squarer."""
    n = 56

    def ring(grow, h):
        spots = []
        for i in range(n + 1):
            a = -TAU * i / n
            c, s = math.cos(a), math.sin(a)
            spots.append(k.at(math.copysign(abs(c) ** power, c) * half_x * grow, h, math.copysign(abs(s) ** power, s) * half_z * grow))
        return spots

    slim = 1 - edge / half_z
    k.cloth([ring(0.0, y - thick), ring(slim * 0.9, y - thick), ring(slim, y - thick), ring(1, y - thick + edge), ring(1, y - edge), ring(slim, y), ring(slim * 0.6, y), ring(0.0, y)], mat)


def turned_leg(k, x, z, tall, mat, thick=0.04):
    k.lathe((x, 0, z), [(0, thick * 0.6), (0.05, thick * 0.9), (0.09, thick * 0.6), (0.13, thick), (tall * 0.45, thick * 1.15), (tall * 0.62, thick * 0.7), (tall * 0.68, thick * 1.1), (tall * 0.74, thick * 0.75), (tall * 0.8, thick * 1.1), (tall, thick * 1.1)], mat, 16)


# ---------------------------------------------------------------------------
# Dining sets. The tables are about 0.74 tall and the seats about 0.46.


def oak_table(k):
    """3 by 1, top at 0.74: a long trestle table in golden oak."""
    wood = k.woods["oak"]
    planks(k, 2.84, 0.92, 0.74, 0.065, wood, 5, 0.014)
    for x in (-1.36, 1.36):
        box(k, (x, 0.7075, 0), (0.09, 0.07, 0.94), wood[1], 0.014)
    for x in (-0.95, 0.95):
        box(k, (x, 0.035, 0), (0.13, 0.07, 0.74), wood[1], 0.024)
        box(k, (x, 0.64, 0), (0.12, 0.07, 0.72), wood[1], 0.022)
        for way in (-1, 1):
            k.path([(x, 0.06, way * 0.24), (x, 0.34, way * 0.1), (x, 0.62, way * 0.24)], [0.055, 0.05, 0.055], wood[0], 12)
    box(k, (0, 0.33, 0), (2.2, 0.09, 0.05), wood[2], 0.016)
    for x in (-1.04, 1.04):
        box(k, (x, 0.33, 0), (0.06, 0.05, 0.1), wood[1], 0.014)


def oak_chair(k):
    """1 by 1: a ladder-back with a rush seat."""
    wood = k.woods["oak"]
    for x in (-0.21, 0.21):
        k.path([(x, 0, -0.2), (x, 0.46, -0.2), (x, 0.8, -0.225), (x, 1.04, -0.27)], [0.021, 0.025, 0.023, 0.018], wood[0], 12)
        k.blob((x, 1.06, -0.273), (0.027,) * 3, wood[1], 2, 0)
        k.lathe((x, 0, 0.2), [(0, 0.018), (0.1, 0.024), (0.44, 0.025), (0.475, 0.02)], wood[0], 12)
        for y in (0.16, 0.28):
            k.rod((x, y, -0.2), (x, y, 0.2), 0.0125, wood[1], 8)
    for y in (0.2, 0.32):
        k.rod((-0.21, y, 0.2), (0.21, y, 0.2), 0.0125, wood[1], 8)
    for i, y in enumerate((0.62, 0.77, 0.92)):
        z = -0.21 - (y - 0.46) * 0.09
        spots = [[k.at(-0.2 + 0.05 * j, y + s * (0.035 + 0.02 * math.sin(math.pi * j / 8)), z - 0.018 * math.sin(math.pi * j / 8) + d) for j in range(9)]
                 for s, d in ((-1, 0.008), (1, 0.008), (1, -0.008), (-1, -0.008), (-1, 0.008))]
        k.cloth(spots, wood[2])
    rush = [material(f"Rush {i}", c, 0.95) for i, c in enumerate(("CDB27A", "BC9F66"))]
    n = 12
    k.cloth([[k.at(-0.225 + 0.45 * j / n, 0.475 - 0.012 * math.sin(math.pi * i / n) * math.sin(math.pi * j / n), -0.215 + 0.43 * i / n) for j in range(n + 1)] for i in range(n + 1)],
            lambda i, j: rush[int(max(abs(i - 5.5), abs(j - 5.5))) % 2])
    for a, b in (((-0.225, 0.215), (0.225, 0.215)), ((-0.225, -0.215), (0.225, -0.215)), ((-0.225, 0.215), (-0.225, -0.215)), ((0.225, 0.215), (0.225, -0.215))):
        k.rod((a[0], 0.46, a[1]), (b[0], 0.46, b[1]), 0.02, rush[0], 9)


def maple_table(k):
    """2 by 1, top at 0.74: a pale oval on turned legs."""
    wood = k.woods["maple"]
    slab(k, 0.94, 0.46, 0.74, 0.045, wood[2], 0.8)
    box(k, (0, 0.655, 0), (1.3, 0.09, 0.5), wood[1], 0.016)
    for x in (-0.6, 0.6):
        for z in (-0.22, 0.22):
            turned_leg(k, x, z, 0.7, wood[0])


def maple_chair(k):
    """1 by 1: a hoop-backed Windsor chair."""
    wood = k.woods["maple"]
    for x in (-1, 1):
        for z in (-1, 1):
            k.path([(x * 0.23, 0, z * 0.21), (x * 0.19, 0.22, z * 0.175), (x * 0.15, 0.44, z * 0.14)], [0.014, 0.024, 0.017], wood[0], 11)
        k.rod((x * 0.19, 0.2, -0.175), (x * 0.19, 0.2, 0.175), 0.012, wood[1], 8)
    k.rod((-0.19, 0.2, 0), (0.19, 0.2, 0), 0.012, wood[1], 8)
    # The saddle of the seat.
    n = 32
    spots = []
    for r, y in ((0.0, 0.42), (0.9, 0.42), (1.0, 0.44), (1.0, 0.458), (0.94, 0.47), (0.7, 0.462), (0.35, 0.455), (0.0, 0.457)):
        spots.append([k.at(math.copysign(abs(math.cos(a)) ** 0.75, math.cos(a)) * 0.245 * r, y, math.copysign(abs(math.sin(a)) ** 0.75, math.sin(a)) * 0.23 * r) for a in (-TAU * i / n for i in range(n + 1))])
    k.cloth(spots, wood[2])
    bow = [(-math.cos(a) * 0.215, 0.46 + math.sin(a) ** 0.8 * 0.56 if 0 < a < math.pi else 0.46, -0.175 - 0.1 * math.sin(a)) for a in (math.pi * i / 22 for i in range(23))]
    k.path(bow, [0.017] * 23, wood[0], 11)
    for i in range(7):
        x = -0.15 + i * 0.05
        top_ = 0.46 + 0.56 * max(0.0, 1 - (x / 0.215) ** 2) ** 0.4
        k.rod((x * 0.85, 0.46, -0.175), (x, top_, -0.175 - 0.1 * math.sqrt(1 - (x / 0.215) ** 2)), 0.0085, wood[2], 7)


def walnut_table(k):
    """2 by 2, top at 0.74: a round pedestal table for four."""
    wood = k.woods["walnut"]
    slab(k, 0.86, 0.86, 0.74, 0.05, wood[2])
    hoop(k, (0, 0.7405, 0), 0.7, 0.7, 0.004, k.woods["maple"][0], flat=True, sides=5, count=48)
    k.lathe((0, 0.62, 0), [(0, 0.2), (0.04, 0.34), (0.07, 0.36)], wood[1], 32)
    k.lathe((0, 0.16, 0), [(0, 0.1), (0.05, 0.12), (0.1, 0.075), (0.18, 0.1), (0.26, 0.12), (0.36, 0.07), (0.44, 0.09), (0.48, 0.12)], wood[0], 28)
    for i in range(4):
        a = TAU * (i + 0.5) / 4
        c, s = math.cos(a), math.sin(a)
        k.path([(c * 0.06, 0.24, s * 0.06), (c * 0.25, 0.2, s * 0.25), (c * 0.42, 0.07, s * 0.42), (c * 0.52, 0.035, s * 0.52)], [0.06, 0.05, 0.04, 0.035], wood[0], 12)
        k.blob((c * 0.53, 0.035, s * 0.53), (0.045, 0.035, 0.045), wood[1], 2, 0)


def walnut_chair(k):
    """1 by 1: a mid-century chair with a curved back and a woven seat pad."""
    wood = k.woods["walnut"]
    for x in (-0.215, 0.215):
        k.rod((x * 1.1, 0, 0.22), (x, 0.44, 0.18), 0.014, wood[0], 11, 0.024)
        k.path([(x * 1.1, 0, -0.26), (x, 0.42, -0.19), (x, 0.7, -0.225), (x * 0.98, 0.82, -0.25)], [0.014, 0.025, 0.02, 0.015], wood[0], 11)
        box(k, (x, 0.42, 0), (0.03, 0.055, 0.38), wood[1], 0.012)
    for z in (-0.19, 0.18):
        box(k, (0, 0.42, z), (0.42, 0.055, 0.03), wood[1], 0.012)
    spots = []
    for y, d in ((0.68, 0.012), (0.72, 0.02), (0.8, 0.02), (0.855, 0.01), (0.855, -0.01), (0.8, -0.016), (0.72, -0.016), (0.68, -0.01), (0.68, 0.012)):
        spots.append([k.at(-0.26 + 0.52 * j / 14, y + 0.012 * math.sin(math.pi * j / 14), -0.17 - 0.09 * math.sin(math.pi * j / 14) + d - (y - 0.7) * 0.12) for j in range(15)])
    k.cloth(spots, wood[2])
    k.cushion((0, 0.465, 0), (0.45, 0.07, 0.42), k.moss[0], 0.35, 0.6, k.moss[1])


def cherry_table(k):
    """2 by 1, top at 0.74: a red cherry table with curved legs and a drawer."""
    wood = k.woods["cherry"]
    slab(k, 0.93, 0.44, 0.74, 0.04, wood[2], 0.3)
    box(k, (0, 0.645, 0), (1.52, 0.12, 0.64), wood[0], 0.016)
    box(k, (0, 0.645, 0.322), (0.5, 0.085, 0.016), wood[2], 0.007)
    k.blob((0, 0.645, 0.342), (0.016,) * 3, k.brass, 2, 0)
    for x in (-0.72, 0.72):
        for z in (-0.28, 0.28):
            sx, sz = math.copysign(1, x), math.copysign(1, z)
            k.path([(x, 0.66, z), (x + sx * 0.05, 0.54, z + sz * 0.035), (x + sx * 0.02, 0.3, z + sz * 0.015), (x - sx * 0.005, 0.1, z - sz * 0.005), (x + sx * 0.035, 0.025, z + sz * 0.03)], [0.045, 0.05, 0.034, 0.022, 0.03], wood[1], 12)


def cherry_chair(k):
    """1 by 1: a vase-backed chair with a cream seat."""
    wood = k.woods["cherry"]
    for x in (-0.215, 0.215):
        sx = math.copysign(1, x)
        k.path([(x, 0.42, 0.19), (x + sx * 0.03, 0.34, 0.215), (x + sx * 0.008, 0.16, 0.2), (x + sx * 0.02, 0.022, 0.225)], [0.03, 0.033, 0.02, 0.022], wood[0], 11)
        k.path([(x, 0, -0.25), (x, 0.42, -0.19), (x * 1.08, 0.66, -0.21), (x * 0.92, 0.88, -0.245), (x * 0.6, 0.985, -0.262)], [0.017, 0.024, 0.02, 0.02, 0.022], wood[0], 11)
    k.path([(-0.135, 0.98, -0.262), (-0.06, 1.0, -0.268), (0, 0.985, -0.268), (0.06, 1.0, -0.268), (0.135, 0.98, -0.262)], [0.021, 0.026, 0.024, 0.026, 0.021], wood[2], 12)
    box(k, (0, 0.415, 0), (0.45, 0.07, 0.42), wood[1], 0.016)
    shape = ((0.46, 0.06), (0.54, 0.045), (0.64, 0.035), (0.74, 0.075), (0.84, 0.085), (0.93, 0.045), (0.985, 0.05))
    k.cloth([[k.at(w * u, y, -0.2 - (y - 0.46) * 0.115 + d) for u, d in ((-1, 0.0), (-0.9, 0.012), (0.9, 0.012), (1, 0.0), (0.9, -0.01), (-0.9, -0.01), (-1, 0.0))] for y, w in shape], wood[2])
    k.cushion((0, 0.465, 0.005), (0.44, 0.08, 0.41), k.linen[0], 0.3, 0.6, k.claret[0])


def pine_table(k):
    """3 by 1, top at 0.74: a knotty farm table on square legs."""
    wood = k.woods["pine"]
    planks(k, 2.8, 0.9, 0.74, 0.055, wood, 6)
    box(k, (0, 0.63, 0), (2.5, 0.11, 0.7), wood[1], 0.014)
    for x in (-1.2, 1.2):
        for z in (-0.31, 0.31):
            box(k, (x, 0.34, z), (0.1, 0.68, 0.1), wood[0], 0.02)
    knot = material("Pine knot", "A8733A", 0.8)
    for i in range(17):
        k.blob((-1.3 + (i * 0.618 % 1) * 2.6, 0.7395, -0.38 + (i * 0.37 % 1) * 0.76), (0.022, 0.0022, 0.013), knot, 2, 0)


def pine_bench(k):
    """2 by 1, seat at 0.46: a plank bench to go with the farm table."""
    wood = k.woods["pine"]
    for z in (-0.095, 0.095):
        box(k, (0, 0.435, z), (1.8, 0.05, 0.186), wood[0 if z < 0 else 2], 0.014)
    for x in (-0.68, 0.68):
        box(k, (x, 0.21, 0), (0.06, 0.42, 0.3), wood[1], 0.016)
        box(k, (x, 0.04, 0), (0.08, 0.06, 0.38), wood[0], 0.018)
    box(k, (0, 0.24, 0), (1.32, 0.09, 0.04), wood[1], 0.014)


def mahogany_table(k):
    """3 by 1, top at 0.74: a formal table on two carved pedestals, with a lace runner."""
    wood = k.woods["mahogany"]
    slab(k, 1.42, 0.46, 0.74, 0.05, wood[2], 0.36, 0.016)
    box(k, (0, 0.665, 0), (2.4, 0.06, 0.62), wood[1], 0.02)
    for x in (-0.85, 0.85):
        k.lathe((x, 0.14, 0), [(0, 0.07), (0.06, 0.1), (0.14, 0.055), (0.24, 0.09), (0.34, 0.1), (0.42, 0.06), (0.5, 0.11)], wood[0], 24)
        for i in range(4):
            a = TAU * (i + 0.5) / 4
            c, s = math.cos(a), math.sin(a) * 0.85
            k.path([(x + c * 0.04, 0.2, s * 0.04), (x + c * 0.2, 0.15, s * 0.2), (x + c * 0.34, 0.04, s * 0.34)], [0.045, 0.036, 0.026], wood[1], 11)
            k.blob((x + c * 0.36, 0.03, s * 0.36), (0.034, 0.03, 0.034), k.brass, 2, 0)
    n, m = 34, 6
    k.cloth([[k.at(-0.95 + 1.9 * j / n, 0.7435, -0.15 + 0.3 * i / m) for j in range(n + 1)] for i in range(m + 1)], lambda i, j: k.linen[2] if (i + j) % 2 or i in (0, m - 1) else k.linen[1])


def mahogany_chair(k):
    """1 by 1: a carver in claret, for the head of the table."""
    wood = k.woods["mahogany"]
    for x in (-0.24, 0.24):
        k.lathe((x, 0, 0.21), [(0, 0.016), (0.04, 0.026), (0.07, 0.018), (0.3, 0.028), (0.34, 0.02), (0.4, 0.032)], wood[0], 14)
        k.path([(x, 0, -0.26), (x, 0.42, -0.21), (x, 0.8, -0.25), (x, 1.02, -0.3)], [0.018, 0.027, 0.024, 0.02], wood[0], 11)
        k.path([(x, 0.64, -0.23), (x * 1.08, 0.665, -0.05), (x * 1.08, 0.65, 0.13), (x * 1.06, 0.62, 0.17)], [0.02, 0.024, 0.026, 0.02], wood[2], 11)
        k.path([(x * 1.07, 0.64, 0.12), (x * 1.04, 0.54, 0.08), (x, 0.42, 0.12)], [0.018, 0.016, 0.02], wood[0], 10)
    box(k, (0, 0.41, -0.01), (0.52, 0.08, 0.46), wood[1], 0.018)
    k.path([(-0.24, 1.02, -0.3), (-0.12, 1.06, -0.31), (0, 1.09, -0.312), (0.12, 1.06, -0.31), (0.24, 1.02, -0.3)], [0.026, 0.028, 0.034, 0.028, 0.026], wood[2], 12)
    k.cushion((0, 0.47, 0.0), (0.49, 0.1, 0.45), k.claret[0], 0.3, 0.6, k.gold)
    turned(k, (0, 0.79, -0.245), lambda: k.cushion((0, 0, 0), (0.42, 0.09, 0.42), k.claret[0], 0.4, 0.6, k.gold), lean=1.44)


# ---------------------------------------------------------------------------
# Sound.


def cone(k, x, y, z, r, rim, paper, cap):
    """A speaker cone facing +Z."""
    k.cloth([[k.at(x + math.cos(a) * r * s, y + math.sin(a) * r * s, z + d) for a in (TAU * i / 32 for i in range(33))]
             for s, d in ((1.0, 0.0), (1.0, 0.014), (0.9, 0.016), (0.84, 0.006), (0.3, -0.03), (0.0, -0.03))], lambda i, j: rim if i < 3 else paper)
    k.blob((x, y, z - 0.02), (r * 0.3, r * 0.3, r * 0.16), cap, 2, 0)


def tower_speaker(k):
    """1 by 1, 1.12 tall: a walnut floor speaker, its cones showing."""
    box(k, (0, 0.05, 0), (0.42, 0.06, 0.36), k.black, 0.015)
    box(k, (0, 0.6, 0), (0.5, 1.04, 0.42), k.timber[0], 0.03)
    box(k, (0, 0.6, 0.205), (0.44, 0.98, 0.02), k.brown, 0.008)
    cone(k, 0, 0.36, 0.222, 0.175, k.black, k.grey, k.orange)
    cone(k, 0, 0.7, 0.222, 0.115, k.black, k.grey, k.orange)
    cone(k, -0.08, 0.92, 0.222, 0.05, k.chrome, k.black, k.chrome)
    for i in range(3):
        disc(k, (0.07 + i * 0.045, 0.92, 0.214), 0.013, k.chrome, 0.014, 14)
    box(k, (0, 1.03, 0.217), (0.14, 0.022, 0.006), k.brass, 0.002)


def shelf_speakers(k):
    """Small: a pair of bookshelf speakers, one with its cloth on."""
    for x, bare in ((-0.14, True), (0.14, False)):
        box(k, (x, 0.19, 0), (0.23, 0.38, 0.22), k.timber[2], 0.018)
        if bare:
            box(k, (x, 0.19, 0.108), (0.2, 0.35, 0.012), k.black, 0.005)
            cone(k, x, 0.13, 0.118, 0.08, k.chrome, k.brown, k.cream)
            cone(k, x, 0.285, 0.118, 0.04, k.chrome, k.brown, k.cream)
        else:
            n, m = 12, 20
            k.cloth([[k.at(x - 0.1 + 0.2 * j / n, 0.02 + 0.34 * i / m, 0.113 + 0.003 * ((i + j) % 2)) for j in range(n + 1)] for i in range(m + 1)], lambda i, j: k.orange if (i // 2 + j // 2) % 2 else k.mustard)
            box(k, (x + 0.06, 0.045, 0.12), (0.05, 0.014, 0.006), k.brass, 0.002)


def horn_speaker(k):
    """1 by 1, 1.5 tall: a picture-house speaker, a great horn over its cabinet."""
    box(k, (0, 0.36, -0.04), (0.78, 0.7, 0.56), k.teal[1], 0.035)
    box(k, (0, 0.36, 0.236), (0.7, 0.62, 0.02), k.black, 0.01)
    cone(k, 0, 0.36, 0.254, 0.25, k.chrome, k.grey, k.black)
    for x in (-0.355, 0.355):
        for y in (0.055, 0.665):
            k.blob((x, y, 0.225), (0.032,) * 3, k.brass, 2, 0)
    # The horn, square in the mouth.
    rows = []
    for z, w, h in ((-0.3, 0.05, 0.05), (-0.18, 0.07, 0.06), (-0.04, 0.13, 0.1), (0.1, 0.24, 0.17), (0.22, 0.4, 0.27), (0.25, 0.42, 0.29), (0.23, 0.38, 0.25), (0.08, 0.2, 0.13), (-0.1, 0.05, 0.04)):
        rows.append([k.at(math.copysign(abs(math.cos(a)) ** 0.45, math.cos(a)) * w, 1.1 + math.copysign(abs(math.sin(a)) ** 0.45, math.sin(a)) * h, z) for a in (TAU * i / 36 for i in range(37))])
    k.cloth(rows, lambda i, j: k.claret[0] if i < 5 else k.gold if i == 5 else k.black)
    for x in (-0.12, 0, 0.12):
        box(k, (x, 1.1, 0.16), (0.012, 0.36, 0.08), k.gold, 0.004)
    k.rod((0, 1.1, -0.36), (0, 1.1, -0.28), 0.1, k.black, 22)
    for x in (-0.24, 0.24):
        k.path([(x, 0.7, -0.1), (x, 0.84, 0.02), (x * 0.8, 0.9, 0.08)], [0.017] * 3, k.brass, 9)


def gramophone(k):
    """Small: a wind-up gramophone with a brass flower of a horn."""
    box(k, (0, 0.08, 0), (0.34, 0.14, 0.34), k.timber[0], 0.025)
    box(k, (0, 0.016, 0), (0.38, 0.032, 0.38), k.timber[1], 0.012)
    k.lathe((0, 0.15, 0.01), [(0, 0.145), (0.012, 0.145)], k.claret[1], 30)
    k.lathe((0, 0.162, 0.01), [(0, 0.138), (0.006, 0.138)], k.vinyl, 32)
    k.lathe((0, 0.168, 0.01), [(0, 0.045), (0.002, 0.045)], k.gold, 22)
    k.path([(0.17, 0.08, 0.05), (0.23, 0.08, 0.05), (0.23, 0.03, 0.05), (0.27, 0.03, 0.05)], [0.009] * 4, k.brass, 8)
    k.path([(0, 0.13, -0.17), (0, 0.3, -0.2), (0, 0.38, -0.13), (0, 0.4, -0.06)], [0.017, 0.018, 0.022, 0.028], k.brass, 12)
    k.path([(0, 0.24, -0.19), (0.06, 0.21, -0.08), (0.07, 0.19, 0.02)], [0.011, 0.01, 0.014], k.brass, 9)
    rows = []
    petals = 9
    for t, r in ((0.0, 0.028), (0.25, 0.05), (0.5, 0.085), (0.75, 0.14), (0.92, 0.2), (1.0, 0.215), (0.9, 0.185), (0.6, 0.09)):
        line = []
        for i in range(petals * 4 + 1):
            a = TAU * i / (petals * 4)
            ripple = 1 + (0.07 * abs(math.sin(a * petals / 2)) ** 0.6) * t
            x, y = math.cos(a) * r * ripple, math.sin(a) * r * ripple
            line.append(k.at(x, 0.4 + 0.16 * t + y * 0.86, -0.06 + 0.24 * t - y * 0.5))
        rows.append(line)
    k.cloth(rows, lambda i, j: k.brass if i < 5 else k.claret[2])


# Records. Each is a disc drawn half out of its sleeve, standing on a little easel.


def spin(k, at, r, groove, label, art, thick=0.008):
    """A record facing +Z. `art(ring, turn)` paints its face, `ring` from 0 at the rim to 7."""
    x, y, z = at
    rings = (1.0, 0.94, 0.86, 0.78, 0.7, 0.62, 0.54, 0.46, 0.36)
    n = 48
    k.rod((x, y, z - thick), (x, y, z), r, groove, 40)
    k.cloth([[k.at(x + math.cos(a) * r * s, y + math.sin(a) * r * s, z + 0.0012 + 0.0007 * (i % 2)) for a in (TAU * j / n for j in range(n + 1))] for i, s in enumerate(rings)], art)
    disc(k, (x, y, z), r * 0.37, label, 0.0035, 26)
    disc(k, (x, y, z), r * 0.05, k.black, 0.0045, 10)


def record_on_easel(k, cover, groove, label, art):
    for x in (-0.12, 0.08):
        k.path([(x, 0.0, 0.1), (x, 0.03, 0.07), (x, 0.3, -0.03)], [0.009] * 3, k.brass, 7)
        k.rod((x, 0.24, -0.02), (x, 0.0, -0.13), 0.008, k.brass, 7)
    k.rod((-0.15, 0.022, 0.085), (0.11, 0.022, 0.085), 0.009, k.brass, 7)

    def both():
        spin(k, (0.1, 0.165, 0.0), 0.15, groove, label, art)
        box(k, (-0.045, 0.165, 0.012), (0.33, 0.33, 0.012), k.linen[2], 0.003)
        cover()

    turned(k, (0, 0.035, 0.07), both, lean=0.3)


def vinyl_sunset(k):
    """Small: a sunset in the grooves."""
    bands = (k.plum[1], k.plum[0], k.claret[2], k.red[2], k.orange, k.mustard, k.linen[2], k.linen[2])

    def cover():
        for i, mat in enumerate((k.plum[1], k.plum[0], k.claret[2], k.orange, k.mustard)):
            box(k, (-0.045, 0.3 - i * 0.052, 0.0195), (0.31, 0.052, 0.003), mat, 0.0005)
        disc(k, (-0.045, 0.14, 0.02), 0.06, k.linen[2], 0.003, 28)
        box(k, (-0.045, 0.045, 0.024), (0.31, 0.085, 0.003), k.teal[1], 0.0005)

    record_on_easel(k, cover, k.plum[1], k.linen[2], lambda i, j: bands[i])


def vinyl_splatter(k):
    """Small: clear cream vinyl thrown with colour."""
    inks = (k.red[0], k.teal[0], k.mustard)

    def art(i, j):
        n = (j * 7 + i * 13 + (j * j) % 11) % 9
        return inks[n % 3] if n < 4 else k.linen[2]

    def cover():
        for i in range(22):
            a, r = i * 2.4, 0.02 + (i * 0.618 % 1) * 0.12
            k.blob((-0.045 + math.cos(a) * r, 0.165 + math.sin(a) * r, 0.019), (0.012 + (i % 4) * 0.005,) * 2 + (0.003,), inks[i % 3], 2, 0.1)

    record_on_easel(k, cover, k.linen[1], k.black, art)


def vinyl_swirl(k):
    """Small: orange and cream in a swirl."""
    def cover():
        for i in range(12):
            a = TAU * i / 12
            b = TAU * (i + 0.5) / 12
            k.c.face([k.at(-0.045, 0.165, 0.0195), k.at(-0.045 + math.cos(a) * 0.15, 0.165 + math.sin(a) * 0.15, 0.0195), k.at(-0.045 + math.cos(b) * 0.15, 0.165 + math.sin(b) * 0.15, 0.0195)], k.orange)
        disc(k, (-0.045, 0.165, 0.0195), 0.05, k.brown, 0.004, 24)

    record_on_easel(k, cover, k.orange, k.brown, lambda i, j: k.orange if (j + i * 3) % 12 < 6 else k.linen[2])


def vinyl_leaf(k):
    """Small: translucent green, with a leaf on its sleeve."""
    greens = (k.moss[1], k.moss[0], k.moss[2])

    def cover():
        box(k, (-0.045, 0.165, 0.0195), (0.31, 0.31, 0.003), k.teal[1], 0.0005)
        for i in range(7):
            a = math.pi / 2 + (i - 3) * 0.52
            long = 0.13 - abs(i - 3) * 0.022
            tip = (-0.045 + math.cos(a) * long, 0.12 + math.sin(a) * long)
            side = (-math.sin(a) * 0.017, math.cos(a) * 0.017)
            mid = (-0.045 + math.cos(a) * long * 0.45, 0.12 + math.sin(a) * long * 0.45)
            k.c.face([k.at(-0.045, 0.12, 0.022), k.at(mid[0] - side[0], mid[1] - side[1], 0.022), k.at(*tip, 0.022), k.at(mid[0] + side[0], mid[1] + side[1], 0.022)], k.moss[2])
        k.rod((-0.045, 0.12, 0.022), (-0.045, 0.06, 0.022), 0.004, k.moss[2], 6)

    record_on_easel(k, cover, k.moss[1], k.linen[0], lambda i, j: greens[(i + (j // 6)) % 3])


def rainbow_records(k):
    """Hung, 1 wide: six records in six colours."""
    for i, (mat, other) in enumerate(((k.red[0], k.linen[2]), (k.orange, k.brown), (k.mustard, k.claret[0]), (k.moss[0], k.linen[0]), (k.teal[0], k.mustard), (k.plum[0], k.linen[2]))):
        x, y = -0.3 + (i % 3) * 0.3, 0.155 - (i // 3) * 0.31
        spin(k, (x, y, 0.022), 0.14, mat, other, lambda a, b, mat=mat: k.vinyl if a % 3 == 1 else mat)


def gold_record(k):
    """Hung: a gold disc in a walnut frame, for services to the valley."""
    box(k, (0, 0, 0.012), (0.6, 0.72, 0.024), k.timber[0], 0.01)
    box(k, (0, 0, 0.024), (0.52, 0.64, 0.01), k.claret[1], 0.002)
    spin(k, (0, 0.08, 0.042), 0.21, k.trophy[0], k.linen[2], lambda i, j: k.trophy[0] if i % 2 else k.gold)
    box(k, (0, -0.22, 0.032), (0.26, 0.09, 0.008), k.brass, 0.003)
    for i in range(2):
        box(k, (0, -0.205 - i * 0.03, 0.037), (0.18 - i * 0.05, 0.008, 0.002), k.brown, 0.0005)


def record_browser(k):
    """2 by 1, 0.95 tall: bins of records from a shop, some shown face out."""
    for x in (-0.86, 0.86):
        for z in (-0.3, 0.3):
            box(k, (x, 0.3, z), (0.07, 0.6, 0.07), k.timber[1], 0.018)
    box(k, (0, 0.46, 0), (1.8, 0.05, 0.72), k.timber[0], 0.014)
    box(k, (0, 0.16, 0), (1.72, 0.04, 0.62), k.timber[0], 0.012)
    for z, tall in ((0.35, 0.2), (-0.35, 0.36)):
        box(k, (0, 0.48 + tall / 2, z), (1.8, tall, 0.04), k.timber[2], 0.014)
    for x in (-0.89, -0.3, 0.3, 0.89):
        box(k, (x, 0.58, 0), (0.04, 0.24, 0.7), k.timber[0], 0.012)
    sleeves = (k.red[0], k.teal[0], k.mustard, k.linen[0], k.plum[0], k.orange, k.moss[0], k.brown, k.claret[0], k.teal[2])
    for b, x in enumerate((-0.595, 0.0, 0.595)):
        for i in range(17):
            z = 0.29 - i * 0.036
            turned(k, (x, 0.49, z), lambda: box(k, (0, 0.2 + 0.006 * ((i * 5) % 3), 0), (0.4 + 0.012 * ((i * 7) % 3), 0.4, 0.013), sleeves[(i * 3 + b * 4) % 10], 0.003), lean=0.17)
        # The front one, with its picture.
        def front(b=b):
            box(k, (0, 0.2, 0.0), (0.41, 0.41, 0.013), k.linen[2], 0.003)
            for n, r in enumerate((0.17, 0.13, 0.09, 0.05)):
                if b == 0:
                    disc(k, (0, 0.2, 0.0065), r, (k.orange, k.mustard, k.red[0], k.brown)[n], 0.003 + n * 0.002, 28)
                elif b == 1:
                    box(k, (-0.135 + n * 0.09, 0.2, 0.0085), (0.06, 0.36, 0.004), (k.teal[0], k.mustard, k.red[0], k.plum[0])[n], 0.001)
                else:
                    box(k, (0, 0.2, 0.008 + n * 0.002), (r * 1.7, r * 1.7, 0.004), (k.moss[0], k.linen[1], k.claret[0], k.mustard)[n], 0.001, roll=math.pi / 4)

        turned(k, (x, 0.49, 0.325), front, lean=0.17)
        box(k, (x, 0.585, 0.373), (0.24, 0.07, 0.008), k.linen[2], 0.003)
    for i in range(20):
        box(k, (-0.78 + i * 0.05, 0.33 - 0.004 * (i % 3), 0), (0.036, 0.29, 0.42), sleeves[(i * 7) % 10], 0.004)
    for i, mat in enumerate((k.red[0], k.linen[0], k.teal[0])):
        box(k, (0.55, 0.205 + i * 0.05, 0), (0.4 - i * 0.03, 0.046, 0.4), mat, 0.012)


# ---------------------------------------------------------------------------
# Varsity.


def cup(k, at, s, metal, base=None):
    """A two-handled trophy cup, `s` times 0.4 m tall."""
    x, y, z = at
    base = base or k.woods["mahogany"][1]
    box(k, (x, y + 0.03 * s, z), (0.15 * s, 0.06 * s, 0.15 * s), base, 0.008 * s + 0.001)
    box(k, (x, y + 0.032 * s, z + 0.0755 * s), (0.09 * s, 0.026 * s, 0.003), k.gold, 0.0005)
    k.lathe((x, y + 0.06 * s, z), [(0, 0.055 * s), (0.012 * s, 0.05 * s), (0.03 * s, 0.018 * s), (0.08 * s, 0.013 * s), (0.095 * s, 0.024 * s), (0.11 * s, 0.018 * s), (0.13 * s, 0.045 * s), (0.18 * s, 0.078 * s), (0.27 * s, 0.092 * s), (0.31 * s, 0.1 * s), (0.315 * s, 0.093 * s), (0.25 * s, 0.075 * s)], metal, 26)
    for way in (-1, 1):
        k.path([(x + way * r * s, y + h * s, z) for r, h in ((0.085, 0.33), (0.145, 0.345), (0.16, 0.29), (0.125, 0.235), (0.07, 0.22))], [0.008 * s, 0.011 * s, 0.011 * s, 0.009 * s, 0.007 * s], metal, 9)


def figure(k, at, s, metal):
    """A little winner with arms up, on a tall plinth."""
    x, y, z = at
    box(k, (x, y + 0.03 * s, z), (0.13 * s, 0.06 * s, 0.13 * s), k.woods["mahogany"][1], 0.007)
    k.lathe((x, y + 0.06 * s, z), [(0, 0.04 * s), (0.02 * s, 0.026 * s), (0.13 * s, 0.024 * s), (0.15 * s, 0.045 * s), (0.165 * s, 0.04 * s)], k.claret[0], 20)
    foot = y + 0.225 * s
    for way in (-1, 1):
        k.path([(x + way * 0.022 * s, foot, z), (x + way * 0.014 * s, foot + 0.06 * s, z)], [0.01 * s, 0.014 * s], metal, 9)
        k.path([(x + way * 0.02 * s, foot + 0.12 * s, z), (x + way * 0.05 * s, foot + 0.155 * s, z), (x + way * 0.04 * s, foot + 0.21 * s, z)], [0.01 * s, 0.009 * s, 0.008 * s], metal, 8)
    k.path([(x, foot + 0.05 * s, z), (x, foot + 0.09 * s, z), (x, foot + 0.13 * s, z)], [0.019 * s, 0.018 * s, 0.025 * s], metal, 12)
    k.blob((x, foot + 0.165 * s, z), (0.02 * s,) * 3, metal, 2, 0)
    k.blob((x + 0.038 * s, foot + 0.232 * s, z), (0.024 * s,) * 3, metal, 2, 0)


def basketball(k, at, r):
    x, y, z = at
    k.blob(at, (r,) * 3, material("Basketball", "C2662E", 0.8), 3, 0)
    hoop(k, at, r * 1.0, r * 1.0, r * 0.035, k.black, flat=True, sides=5)
    hoop(k, at, r * 1.0, r * 1.0, r * 0.035, k.black, sides=5)
    k.path([(x, y + math.cos(a) * r, z + math.sin(a) * r) for a in (TAU * i / 28 for i in range(29))], [r * 0.035] * 29, k.black, 5)


def pigskin(k, at, long, yaw=0.0):
    hide = material("Pigskin", "8A4A28", 0.8)

    def ball():
        k.path([(t * long / 2, 0, 0) for t in (-1, -0.8, -0.5, 0, 0.5, 0.8, 1)], [long * r for r in (0.01, 0.13, 0.235, 0.29, 0.235, 0.13, 0.01)], hide, 20)
        for t in (-0.62, 0.62):
            r = long * 0.205
            k.path([(t * long / 2, math.cos(a) * r, math.sin(a) * r) for a in (TAU * i / 20 for i in range(21))], [long * 0.018] * 21, k.linen[2], 5)
        k.rod((-long * 0.12, long * 0.29, 0), (long * 0.12, long * 0.29, 0), long * 0.012, k.linen[2], 5)
        for i in range(5):
            x = (-0.1 + i * 0.05) * long
            k.rod((x, long * 0.291, -long * 0.035), (x, long * 0.291, long * 0.035), long * 0.011, k.linen[2], 5)

    turned(k, at, ball, yaw)


def trophy_case(k):
    """2 by 1, 1.9 tall: a school's glass case in mahogany, lit from inside."""
    wood = k.woods["mahogany"]
    box(k, (0, 0.05, 0), (1.76, 0.1, 0.6), wood[1], 0.012)
    box(k, (0, 0.31, 0), (1.86, 0.46, 0.7), wood[0], 0.025)
    for x in (-0.46, 0.46):
        box(k, (x, 0.31, 0.352), (0.84, 0.36, 0.022), wood[2], 0.01)
        box(k, (x, 0.31, 0.366), (0.72, 0.25, 0.012), wood[0], 0.006)
        k.blob((x - math.copysign(0.37, x), 0.31, 0.375), (0.018,) * 3, k.brass, 2, 0)
    box(k, (0, 0.55, 0), (1.92, 0.05, 0.76), wood[2], 0.018)
    box(k, (0, 1.15, -0.31), (1.8, 1.16, 0.03), k.claret[0], 0.004)
    for x in (-0.89, 0.89):
        for z in (-0.29, 0.31):
            box(k, (x, 1.15, z), (0.06, 1.16, 0.06), wood[0], 0.014)
    box(k, (0, 1.15, 0.325), (0.04, 1.16, 0.035), wood[0], 0.01)
    # Open on top, for the game looks down into it.
    box(k, (0, 1.76, -0.27), (1.92, 0.1, 0.22), wood[0], 0.025)
    box(k, (0, 1.76, 0.33), (1.92, 0.1, 0.09), wood[0], 0.02)
    for x in (-0.91, 0.91):
        box(k, (x, 1.76, 0.03), (0.1, 0.1, 0.52), wood[0], 0.02)
    words(k, "CHAMPS", (0, 1.755, 0.385), 0.058, k.gold, 0.008)
    for y in (0.95, 1.36):
        deep = 0.36 if y < 1 else 0.24
        box(k, (0, y, -0.29 + deep / 2), (1.72, 0.022, deep), k.linen[1], 0.004)
        k.rod((-0.86, y, -0.29 + deep), (0.86, y, -0.29 + deep), 0.0095, k.brass, 8)
    k.rod((-0.8, 1.7, 0.27), (0.8, 1.7, 0.27), 0.015, k.warm, 10)
    low, mid, high = 0.577, 0.963, 1.373
    front, middle, back = 0.17, -0.11, -0.18
    cup(k, (0, low, front), 0.95, k.trophy[0])
    basketball(k, (-0.4, low + 0.13, front), 0.115)
    hoop(k, (-0.4, low + 0.012, front), 0.06, 0.06, 0.012, k.brass, flat=True)
    cup(k, (-0.7, low, front), 0.72, k.trophy[1])
    box(k, (0.36, low + 0.015, front), (0.14, 0.03, 0.12), wood[1], 0.008)
    pigskin(k, (0.36, low + 0.1, front), 0.3, 0.35)
    figure(k, (0.7, low, front), 0.8, k.trophy[0])
    for x, s, make, metal in ((-0.72, 0.78, figure, 1), (-0.42, 0.8, cup, 0), (0.42, 0.8, cup, 2), (0.72, 0.78, figure, 0)):
        make(k, (x, mid, middle), s, k.trophy[metal])
    # A folded jersey with its number showing.
    turned(k, (0, mid + 0.15, middle), lambda: (box(k, (0, 0, 0), (0.36, 0.28, 0.04), k.linen[2], 0.018), words(k, "98", (0, 0, 0.024), 0.16, k.claret[0], 0.01)), lean=0.2)
    for x, metal in ((-0.66, 0), (-0.38, 2), (0.38, 1), (0.66, 0)):
        cup(k, (x, high, back), 0.74, k.trophy[metal])

    def team():
        """The team, in a frame."""
        box(k, (0, 0, 0), (0.34, 0.25, 0.02), wood[2], 0.008)
        box(k, (0, 0, 0.012), (0.28, 0.19, 0.008), k.linen[1], 0.002)
        for i in range(5):
            k.blob((-0.09 + i * 0.045, -0.01 + 0.02 * (i % 2), 0.018), (0.017, 0.026, 0.006), (k.claret[0], k.gold)[i % 2], 2, 0)

    turned(k, (0, high + 0.13, back), team, lean=0.15)


def trophy_cup(k):
    """Small: one gold cup with ribbons in the school colours."""
    cup(k, (0, 0, 0), 1.0, k.trophy[0])
    for way, mat in ((-1, k.claret[0]), (1, k.gold)):
        k.path([(way * 0.012, 0.165, 0.02), (way * 0.045, 0.12, 0.06), (way * 0.04, 0.06, 0.085), (way * 0.06, 0.012, 0.1)], [0.007, 0.01, 0.01, 0.012], mat, 7)


def game_balls(k):
    """Small: a basketball and a pigskin from the big game."""
    basketball(k, (-0.1, 0.12, -0.02), 0.12)
    pigskin(k, (0.13, 0.085, 0.05), 0.28, -0.5)


def varsity_pennants(k):
    """Hung, 1 wide: felt pennants on a string."""
    for (x, y, long, tilt), mat, ink, text in (((-0.42, 0.17, 0.84, -0.1), k.claret[0], k.gold, "BLAZE"), ((-0.38, -0.12, 0.78, 0.07), k.gold, k.claret[0], "VALLEY")):
        def flag(long=long, mat=mat, ink=ink, text=text):
            n = 10
            k.cloth([[k.at(long * j / n, (1 - 2 * i) * 0.115 * (1 - 0.86 * j / n), 0.02 + 0.006 * math.sin(j * 0.9)) for j in range(n + 1)] for i in (1, 0)], mat)
            box(k, (0.012, 0, 0.022), (0.034, 0.25, 0.014), ink, 0.005)
            words(k, text, (long * 0.36, 0, 0.032), 0.075, ink, 0.008)
            for way in (-0.09, 0.09):
                k.rod((0.0, way, 0.02), (-0.045, way * 1.15, 0.02), 0.006, ink, 5)

        mark = len(k.c.points)
        flag()
        c, s = math.cos(tilt), math.sin(tilt)
        for i in range(mark, len(k.c.points)):
            px, py, pz = k.c.points[i]
            k.c.points[i] = (x + px * c - pz * s, py, y + px * s + pz * c)


def letterman_jacket(k):
    """Hung, 1 wide: a claret wool jacket with cream leather sleeves and a big gold B."""
    k.path([(0, 0.44, 0.05), (0.03, 0.47, 0.05), (0.0, 0.5, 0.05), (-0.03, 0.47, 0.05)], [0.006] * 4, k.brass, 6)
    k.path([(-0.24, 0.33, 0.06), (-0.1, 0.4, 0.06), (0.1, 0.4, 0.06), (0.24, 0.33, 0.06)], [0.017] * 4, k.timber[2], 9)
    rows = []
    for y, w, d in ((-0.36, 0.235, 0.055), (-0.3, 0.25, 0.07), (-0.05, 0.255, 0.075), (0.18, 0.26, 0.075), (0.3, 0.24, 0.065), (0.37, 0.12, 0.045)):
        rows.append([k.at(math.cos(a) * w, y, 0.075 + math.copysign(abs(math.sin(a)) ** 0.7, math.sin(a)) * d) for a in (-TAU * i / 36 for i in range(37))])
    k.cloth(rows, lambda i, j: k.claret[0])
    for y, mat in ((-0.38, k.claret[1]), (-0.4, k.gold), (-0.42, k.claret[1])):
        k.path([(math.cos(a) * 0.225, y, 0.075 + math.copysign(abs(math.sin(a)) ** 0.7, math.sin(a)) * 0.052) for a in (TAU * i / 32 for i in range(33))], [0.013] * 33, mat, 6)
    for way in (-1, 1):
        k.path([(way * 0.22, 0.29, 0.075), (way * 0.33, 0.18, 0.08), (way * 0.37, -0.04, 0.09), (way * 0.37, -0.25, 0.1)], [0.065, 0.074, 0.066, 0.055], k.linen[0], 16)
        for n, mat in enumerate((k.claret[1], k.gold, k.claret[1])):
            hoop(k, (way * 0.37, -0.265 - n * 0.022, 0.1), 0.047, 0.047, 0.012, mat, flat=True, sides=6, count=18)
        k.path([(way * 0.012, 0.24, 0.15), (way * 0.06, 0.35, 0.13), (way * 0.1, 0.39, 0.075)], [0.02, 0.022, 0.018], k.claret[1], 9)
        k.rod((way * 0.16, -0.22, 0.142), (way * 0.09, -0.13, 0.152), 0.008, k.linen[0], 6)
    k.rod((0, -0.36, 0.137), (0, 0.24, 0.152), 0.006, k.claret[1], 6)
    for i in range(6):
        k.blob((0.018, -0.31 + i * 0.1, 0.146 + (0.008 if 0 < i < 5 else 0)), (0.0125, 0.0125, 0.008), k.gold, 2, 0)
    words(k, "B", (0.125, 0.12, 0.158), 0.15, k.gold, 0.012, k.linen[2])


def varsity_letter(k):
    """Hung: a chenille letter, framed."""
    box(k, (0, 0, 0.014), (0.66, 0.66, 0.028), k.woods["mahogany"][0], 0.012)
    box(k, (0, 0, 0.028), (0.56, 0.56, 0.01), k.linen[1], 0.002)
    words(k, "B", (0, 0, 0.05), 0.4, k.claret[0], 0.022, k.gold)


def scoreboard(k):
    """Hung, 1 wide: a gym scoreboard with its bulbs lit."""
    box(k, (0, 0, 0.05), (0.96, 0.6, 0.1), k.claret[1], 0.02)
    box(k, (0, 0, 0.1), (0.9, 0.54, 0.008), k.felt, 0.003)
    lamp = glow("Score bulb", "FFB347", 2.4)
    words(k, "HOME", (-0.24, 0.2, 0.108), 0.055, k.linen[2], 0.005)
    words(k, "GUEST", (0.24, 0.2, 0.108), 0.055, k.linen[2], 0.005)
    for x, text in ((-0.24, "98"), (0.24, "74")):
        box(k, (x, 0.04, 0.106), (0.32, 0.21, 0.008), k.black, 0.003)
        cell = 0.033
        left = x - (sum(len(LETTERS[c][0]) + 1 for c in text) - 2) * cell / 2
        for c in text:
            for r, row in enumerate(LETTERS[c]):
                for n, on in enumerate(row):
                    if on == "#":
                        k.blob((left + n * cell, 0.04 + (2 - r) * cell, 0.113), (0.0135, 0.0135, 0.008), lamp, 1, 0)
            left += (len(LETTERS[c][0]) + 1) * cell
    box(k, (0, -0.16, 0.106), (0.34, 0.12, 0.008), k.black, 0.003)
    words(k, "2:14", (0, -0.16, 0.113), 0.075, lamp, 0.006)


def gym_hoop(k):
    """Hung, 1 wide: a small backboard and its net."""
    box(k, (0, 0.12, 0.035), (0.86, 0.58, 0.035), k.linen[2], 0.014)
    for a, b, c, d in ((0, 0.4, 0.86, 0.03), (0, -0.155, 0.86, 0.03)):
        box(k, (a, b, 0.054), (c - 0.01, d, 0.006), k.claret[0], 0.002)
    for x in (-0.415, 0.415):
        box(k, (x, 0.12, 0.054), (0.03, 0.57, 0.006), k.claret[0], 0.002)
    for x in (-0.13, 0.13):
        box(k, (x, 0.07, 0.054), (0.022, 0.2, 0.006), k.claret[0], 0.002)
    for y in (-0.02, 0.16):
        box(k, (0, y, 0.054), (0.28, 0.022, 0.006), k.claret[0], 0.002)
    box(k, (0, -0.1, 0.07), (0.12, 0.09, 0.04), k.orange, 0.012)
    middle = 0.25
    hoop(k, (0, -0.1, middle), 0.155, 0.155, 0.0125, k.orange, flat=True, sides=8)
    for i in range(12):
        a = TAU * i / 12
        for way in (-1, 1):
            k.path([(math.cos(a + way * t * 0.52) * r, -0.1 - t * 0.27, middle + math.sin(a + way * t * 0.52) * r) for t, r in ((0, 0.155), (0.35, 0.125), (0.7, 0.1), (1, 0.095))], [0.0055] * 4, k.linen[2], 4)


def gym_lockers(k):
    """1 by 1, 1.7 tall: two claret lockers, one ajar with a cap and a ball inside."""
    box(k, (0, 0.05, -0.04), (0.88, 0.1, 0.54), k.black, 0.01)
    box(k, (0, 0.89, -0.29), (0.92, 1.58, 0.03), k.claret[1], 0.006)
    for x in (-0.45, 0.0, 0.45):
        box(k, (x, 0.89, -0.04), (0.025, 1.58, 0.52), k.claret[1], 0.006)
    for y in (0.11, 1.68):
        box(k, (0, y, -0.04), (0.92, 0.03, 0.54), k.claret[1], 0.008)
    box(k, (-0.225, 0.89, 0.225), (0.43, 1.52, 0.025), k.claret[0], 0.01)
    for i in range(5):
        for y in (1.5, 0.3):
            box(k, (-0.225, y - i * 0.034, 0.24), (0.24, 0.014, 0.006), k.claret[1], 0.002)
    box(k, (-0.225, 1.24, 0.24), (0.1, 0.05, 0.005), k.gold, 0.002)
    box(k, (-0.06, 0.92, 0.245), (0.035, 0.13, 0.02), k.chrome, 0.008)
    words(k, "9", (-0.225, 1.0, 0.243), 0.11, k.linen[2], 0.004)

    def open_door():
        box(k, (0.2, 0, 0), (0.41, 1.52, 0.022), k.claret[2], 0.01)
        box(k, (0.36, 0.03, 0.016), (0.035, 0.13, 0.02), k.chrome, 0.008)

    turned(k, (0.45, 0.89, 0.225), open_door, -1.25)
    box(k, (0.225, 1.3, -0.05), (0.42, 0.018, 0.48), k.claret[1], 0.004)
    basketball(k, (0.225, 1.44, -0.02), 0.115)
    k.path([(0.225, 1.24, -0.04), (0.225, 1.2, -0.04)], [0.008] * 2, k.chrome, 6)
    k.path([(0.225, 1.2, -0.05), (0.225, 1.0, -0.05), (0.225, 0.72, -0.05)], [0.07, 0.11, 0.115], k.gold, 14)
    box(k, (0.225, 0.98, 0.066), (0.15, 0.02, 0.01), k.linen[2], 0.003)
    for x in (0.15, 0.29):
        k.path([(x, 0.17, 0.12), (x, 0.17, 0.0), (x, 0.2, -0.1)], [0.036, 0.045, 0.045], k.linen[2], 11)
        k.path([(x, 0.19, -0.09), (x, 0.3, -0.1)], [0.045, 0.043], k.linen[2], 11)


def locker_bench(k):
    """2 by 1, seat at 0.46: a team bench padded in claret, with a towel and a bag beneath."""
    for x in (-0.72, 0.72):
        k.path([(x, 0, -0.18), (x, 0.36, -0.14), (x, 0.36, 0.14), (x, 0, 0.18)], [0.022] * 4, k.chrome, 11)
    k.rod((-0.72, 0.2, 0), (0.72, 0.2, 0), 0.016, k.chrome, 10)
    for x in (-0.72, 0.72):
        k.rod((x, 0.2, -0.16), (x, 0.2, 0.16), 0.014, k.chrome, 9)
    box(k, (0, 0.39, 0), (1.8, 0.035, 0.42), k.woods["maple"][1], 0.012)
    box(k, (0, 0.435, 0), (1.78, 0.07, 0.41), k.claret[0], 0.03)
    for z in (-0.12, 0.12):
        box(k, (0, 0.4705, z), (1.7, 0.004, 0.018), k.gold, 0.001)
    k.path([(-0.5, 0.11, 0.0), (-0.45, 0.115, 0.0), (0.02, 0.115, 0.0), (0.07, 0.11, 0.0)], [0.085, 0.112, 0.112, 0.085], k.felt, 20)
    k.path([(-0.35, 0.18, 0.08), (-0.3, 0.29, 0.05), (-0.14, 0.29, 0.05), (-0.09, 0.18, 0.08)], [0.009] * 4, k.gold, 7)


def varsity_rug(k):
    """2 by 2: a round rug with the year in gold."""
    n = 60
    rings = (1.0, 0.94, 0.84, 0.8, 0.5, 0.0)
    k.cloth([[k.at(math.cos(a) * 0.93 * s, 0.016, math.sin(a) * 0.93 * s) for a in (-TAU * i / n for i in range(n + 1))] for s in rings],
            lambda i, j: (k.gold, k.claret[0], k.gold, k.linen[2], k.linen[2])[i])
    k.path([(math.cos(a) * 0.93, 0.01, math.sin(a) * 0.93) for a in (TAU * i / n for i in range(n + 1))], [0.012] * (n + 1), k.claret[1], 6)
    turned(k, (0, 0.018, 0), lambda: words(k, "98", (0, 0, 0), 0.68, k.claret[0], 0.006, k.gold), lean=math.pi / 2)


PIECES = (
    oak_table, oak_chair, maple_table, maple_chair, walnut_table, walnut_chair, cherry_table,
    cherry_chair, pine_table, pine_bench, mahogany_table, mahogany_chair,
    tower_speaker, shelf_speakers, horn_speaker, gramophone, vinyl_sunset, vinyl_splatter,
    vinyl_swirl, vinyl_leaf, rainbow_records, gold_record, record_browser,
    trophy_case, trophy_cup, game_balls, varsity_pennants, letterman_jacket, varsity_letter,
    scoreboard, gym_hoop, gym_lockers, locker_bench, varsity_rug,
)


def painted(build):
    def run(k):
        paint(k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 501)
