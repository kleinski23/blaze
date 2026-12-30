"""Beds, couches, shelves, room dividers and small decor for the farmhouse, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-lounge.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`.
"""
import math
import runpy
from pathlib import Path

retro = runpy.run_path(str(Path(__file__).with_name("model-retro.py")))
box, turned, splayed, disc, trail, export, material, glow = (
    retro[n] for n in ("box", "turned", "splayed", "disc", "trail", "export", "material", "glow"))


def pillow(k, at, size, mat, yaw=0.0, lean=0.0, roll=0.0, trim=None):
    k.pillow(at, size, mat, yaw, lean, roll, trim)


def spread(k, half, z0, z1, top, drop, mats, puffs=(4, 6), foot=True, plump=0.016):
    """A quilt over a mattress: it falls over both sides, and over the foot if `foot`. `mats` may be
    a function of the patch across and along."""
    across, along = puffs
    fine = 4
    sides = []
    for i in range(4):
        sides.append((half + 0.028 - i * 0.004, top - drop + i * (drop - 0.05) / 3))
    corner = [(half + 0.012 - 0.05 * (1 - math.cos(a)), top - 0.05 + 0.05 * math.sin(a)) for a in (0.5, 1.1)]
    flat = [(half - 0.05 - (2 * half - 0.1) * i / (across * fine), top) for i in range(across * fine + 1)]
    section = sides + corner + flat + [(-x, y) for x, y in reversed(sides + corner)]
    lead = len(sides + corner)
    rows = [(z0 + (z1 - 0.05 - z0) * i / (along * fine), 0.0) for i in range(along * fine + 1)]
    if foot:
        rows += [(z1 - 0.02, 0.014), (z1 + 0.006, 0.05), (z1 + 0.018, drop * 0.6), (z1 + 0.026, drop)]
    spots = []
    for r, (z, fall) in enumerate(rows):
        line = []
        for c, (x, y) in enumerate(section):
            u = (c - lead) / fine
            swell = plump * (abs(math.sin(math.pi * u)) * abs(math.sin(math.pi * min(r, along * fine) / fine))) ** 0.5 if 0 <= u <= across else 0
            wave = 0.008 * math.sin(z * 17 + x * 3) if y < top - 0.06 else 0
            line.append(k.at(x + math.copysign(wave, x), min(y, top - fall) + (swell if not fall else 0), z))
        spots.append(line)

    def patch(i, j):
        return mats(min(across - 1, max(0, (j - lead) // fine)), min(along - 1, i // fine)) if callable(mats) else mats

    k.cloth(spots, patch)
    # A rolled hem at the head.
    k.path([(x, y + 0.006, z0) for x, y in section], [0.016] * len(section), mats(0, 0) if callable(mats) else mats, 6)


def mattress(k, top, half=0.4, z0=-0.86, z1=0.86):
    box(k, (0, top - 0.11, (z0 + z1) / 2), (half * 2, 0.22, z1 - z0), k.linen[0], 0.07)


def fold(k, half, z, top, mat):
    """The sheet turned down over the quilt."""
    box(k, (0, top + 0.012, z), (half * 2 + 0.05, 0.045, 0.17), mat, 0.02)
    for x in (-half - 0.018, half + 0.018):
        box(k, (x, top - 0.09, z), (0.03, 0.2, 0.17), mat, 0.012)


def post(k, x, z, tall, mat, thick=0.045):
    """A turned post with a ball on top."""
    k.lathe((x, 0, z), [(0, thick * 0.8), (0.03, thick * 1.15), (0.09, thick), (tall - 0.03, thick), (tall, thick * 1.25), (tall + 0.02, thick * 0.7)], mat, 16)
    k.blob((x, tall + 0.055, z), (thick * 1.25,) * 3, mat, 3, 0)


def books(k, x0, x1, y, z, tallest=0.28, deep=0.2, gap=0.12):
    """A row of books standing on a shelf at `y`, with a lean and a gap here and there."""
    paints = [k.red[0], k.red[1], k.teal[0], k.teal[2], k.cream, k.mustard, k.orange, k.brown, k.tile[1]]
    x = x0
    while x < x1 - 0.06:
        w = k.rng.uniform(0.026, 0.055)
        tall = tallest * k.rng.uniform(0.72, 1.0)
        if k.rng.random() < gap:
            box(k, (x + w * 1.6, y + tall / 2, z), (w, tall, deep), k.pick(paints), 0.004, roll=0.22)
            x += w + 0.07
            continue
        mat = k.pick(paints)
        box(k, (x + w / 2, y + tall / 2, z), (w, tall, deep), mat, 0.004)
        box(k, (x + w / 2, y + tall * 0.78, z + deep / 2), (w * 0.8, 0.012, 0.004), k.brass, 0.001)
        x += w + 0.004


def potted(k, x, y, z, size, mat, count=26, falls=()):
    """A small leafy pot, with stems trailing from it if `falls` says how far."""
    k.lathe((x, y, z), [(0, size * 0.7), (size * 1.2, size), (size * 1.3, size * 0.85)], mat, 14)
    for i in range(count):
        a = i * 2.4
        r = size * (0.3 + (i % 5) * 0.16)
        k.leaf_at((x + math.sin(a) * r, y + size * 1.6 + (4 - i % 5) * size * 0.2, z + math.cos(a) * r),
                  (math.sin(a), 0.7, math.cos(a)), size * 0.95, k.ivy)
    for n, drop in enumerate(falls):
        trail(k, (x + (n - (len(falls) - 1) / 2) * size * 0.8, y + size * 1.3, z + size), drop, n - 1.0, 0.06)


# ---------------------------------------------------------------------------
# Single beds, 1 by 2. The head stands at the back.


def single_bed(k):
    """1 by 2: walnut with ball posts, under a teal quilt."""
    for x in (-0.43, 0.43):
        post(k, x, -0.9, 0.98, k.timber[0])
        post(k, x, 0.9, 0.56, k.timber[0])
        box(k, (x, 0.27, 0), (0.06, 0.2, 1.74), k.timber[1], 0.02)
    box(k, (0, 0.62, -0.9), (0.82, 0.62, 0.06), k.timber[2], 0.025)
    for x in (-0.25, 0, 0.25):
        box(k, (x, 0.66, -0.866), (0.2, 0.44, 0.03), k.plank[0], 0.014)
    box(k, (0, 0.95, -0.9), (0.84, 0.07, 0.1), k.timber[0], 0.03)
    box(k, (0, 0.36, 0.9), (0.82, 0.34, 0.06), k.timber[2], 0.025)
    box(k, (0, 0.54, 0.9), (0.84, 0.06, 0.09), k.timber[0], 0.025)
    mattress(k, 0.5)
    spread(k, 0.4, -0.26, 0.84, 0.53, 0.2, lambda i, j: k.teal[(i + j) % 2 * 2], (3, 5), foot=False)
    fold(k, 0.4, -0.31, 0.53, k.linen[2])
    pillow(k, (0, 0.62, -0.66), (0.68, 0.4, 0.2), k.linen[2], lean=1.0)
    pillow(k, (0.02, 0.7, -0.5), (0.36, 0.34, 0.17), k.red[0], lean=0.8, yaw=0.12, trim=k.red[1])


def arched_bed(k):
    """1 by 2: a round-headed bed with a drawer beneath."""
    box(k, (0, 0.2, 0.02), (0.94, 0.32, 1.86), k.timber[0], 0.03)
    box(k, (0, 0.05, 0.02), (0.88, 0.1, 1.8), k.timber[1], 0.02)
    for z in (-0.38, 0.46):
        box(k, (0.475, 0.2, z), (0.03, 0.2, 0.74), k.plank[0], 0.014)
        k.blob((0.505, 0.2, z), (0.028,) * 3, k.brass, 2, 0)
    box(k, (0, 0.5, -0.9), (0.94, 0.72, 0.09), k.timber[0], 0.03)
    k.rod((0, 0.84, -0.94), (0, 0.84, -0.86), 0.45, k.timber[0], 36)
    k.path([(math.cos(a) * 0.44, 0.84 + math.sin(a) * 0.44, -0.9) for a in (math.pi * i / 16 for i in range(17))], [0.05] * 17, k.timber[2], 10)
    k.rod((0, 0.82, -0.86), (0, 0.82, -0.845), 0.34, k.plank[0], 32)
    mattress(k, 0.54, 0.42)
    spread(k, 0.42, -0.4, 0.88, 0.565, 0.16, k.linen[1], (4, 6))
    box(k, (0, 0.6, 0.62), (0.94, 0.04, 0.34), k.red[0], 0.016)
    for x in (-0.462, 0.462):
        box(k, (x, 0.5, 0.62), (0.03, 0.2, 0.34), k.red[0], 0.012)
    pillow(k, (-0.02, 0.68, -0.68), (0.7, 0.42, 0.2), k.linen[2], lean=0.95)
    pillow(k, (-0.14, 0.77, -0.55), (0.36, 0.34, 0.17), k.teal[0], lean=0.75, yaw=-0.1, trim=k.teal[1])
    k.path([(0.06, 0.665, -0.34), (0.08, 0.665, -0.34), (0.32, 0.665, -0.38), (0.34, 0.665, -0.38)], [0.05, 0.085, 0.085, 0.05], k.red[2], 18)


def canopy_bed(k):
    """1 by 2, 1.9 tall: four stout posts, a linen roof and curtains tied back."""
    for x in (-0.43, 0.43):
        for z in (-0.9, 0.9):
            post(k, x, z, 1.82, k.timber[0], 0.042)
            box(k, (x, 0.09, z), (0.12, 0.18, 0.12), k.timber[1], 0.025)
        box(k, (x, 1.74, 0), (0.06, 0.08, 1.76), k.timber[2], 0.02)
        box(k, (x, 0.28, 0), (0.06, 0.2, 1.74), k.timber[1], 0.02)
    for z in (-0.9, 0.9):
        box(k, (0, 1.74, z), (0.82, 0.08, 0.06), k.timber[2], 0.02)
    box(k, (0, 0.62, -0.9), (0.82, 0.62, 0.06), k.timber[2], 0.025)
    box(k, (0, 0.64, -0.866), (0.66, 0.42, 0.03), k.plank[0], 0.016)
    box(k, (0, 0.32, 0.9), (0.82, 0.24, 0.06), k.timber[2], 0.025)
    # The roof sags a little between its rails, open toward the foot so the bed shows.
    rows = []
    for i in range(7):
        z = -0.88 + i * 0.13
        rows.append([k.at(-0.42 + j * 0.12, 1.79 - 0.05 * math.sin(math.pi * j / 7) * math.sin(math.pi * i / 6), z) for j in range(8)])
    k.cloth(rows, k.linen[2])
    for x in (-0.43, 0.43):
        for z, way in ((-0.82, 1), (0.82, -1)):
            for n in range(4):
                off = n * 0.045
                k.path([(x, 1.72, z + way * off * 1.7), (x * 1.03, 1.3, z + way * off * 1.1), (x * 1.04, 0.92, z + way * off * 0.35),
                        (x * 1.05, 0.6, z + way * off * 0.8), (x * 1.05, 0.3, z + way * off)], [0.036, 0.034, 0.022, 0.034, 0.04], k.linen[n % 2], 8)
            k.path([(x * 1.1, 0.93, z - way * 0.03), (x * 1.13, 0.9, z + way * 0.03), (x * 1.1, 0.93, z + way * 0.08)], [0.016] * 3, k.brass, 6)
    mattress(k, 0.5)
    spread(k, 0.4, -0.26, 0.85, 0.53, 0.2, lambda i, j: k.plum[(i + j) % 2], (3, 5), foot=False)
    fold(k, 0.4, -0.31, 0.53, k.linen[2])
    pillow(k, (0, 0.62, -0.66), (0.68, 0.4, 0.2), k.linen[2], lean=1.0)
    pillow(k, (0.02, 0.7, -0.5), (0.36, 0.34, 0.17), k.plum[2], lean=0.8, yaw=-0.12, trim=k.plum[1])


def platform_bed(k):
    """1 by 2: a low walnut platform and a slatted head, in seventies stripes."""
    box(k, (0, 0.06, 0.04), (0.72, 0.12, 1.6), k.timber[1], 0.02)
    box(k, (0, 0.17, 0.02), (0.96, 0.12, 1.92), k.timber[0], 0.045)
    box(k, (0, 0.54, -0.91), (0.96, 0.66, 0.08), k.timber[0], 0.035)
    for i in range(7):
        box(k, (-0.366 + i * 0.122, 0.55, -0.862), (0.1, 0.5, 0.04), k.plank[i % 3], 0.018)
    mattress(k, 0.42, 0.42, -0.84, 0.88)
    stripes = (k.orange, k.orange, k.mustard, k.linen[0], k.brown, k.orange, k.orange)
    spread(k, 0.42, -0.3, 0.9, 0.45, 0.17, lambda i, j: stripes[j % 7], (4, 7), plump=0.01)
    fold(k, 0.42, -0.35, 0.45, k.linen[2])
    pillow(k, (0, 0.55, -0.66), (0.7, 0.4, 0.2), k.linen[2], lean=0.95)
    pillow(k, (-0.08, 0.62, -0.5), (0.4, 0.3, 0.16), k.brown, lean=0.8, yaw=0.1, trim=k.mustard)


def brass_bed(k):
    """1 by 2: a brass bedstead under a patchwork quilt."""
    for z, tall in ((-0.9, 1.08), (0.9, 0.7)):
        for x in (-0.42, 0.42):
            k.rod((x, 0, z), (x, tall, z), 0.03, k.brass, 14)
            k.blob((x, tall + 0.045, z), (0.055,) * 3, k.brass, 3, 0)
        k.path([(-0.42 + i * 0.07, tall - 0.06 + 0.13 * math.sin(math.pi * i / 12), z) for i in range(13)], [0.024] * 13, k.brass, 10)
        k.rod((-0.42, 0.34, z), (0.42, 0.34, z), 0.02, k.brass, 10)
        for i in range(1, 5):
            x = -0.42 + i * 0.168
            k.rod((x, 0.34, z), (x, tall - 0.06 + 0.13 * math.sin(math.pi * i / 5), z), 0.014, k.brass, 8)
            k.blob((x, (0.34 + tall) / 2, z), (0.028,) * 3, k.brass, 2, 0)
    box(k, (0, 0.28, 0), (0.8, 0.1, 1.74), k.timber[1], 0.02)
    mattress(k, 0.52)
    patches = (k.red[0], k.linen[0], k.teal[0], k.mustard, k.linen[1], k.moss[0], k.plum[0])
    spread(k, 0.4, -0.28, 0.84, 0.55, 0.2, lambda i, j: patches[(i * 3 + j * 2) % 7], (4, 6), foot=False)
    fold(k, 0.4, -0.33, 0.55, k.linen[2])
    pillow(k, (0, 0.64, -0.66), (0.68, 0.4, 0.2), k.linen[2], lean=1.0)
    pillow(k, (0, 0.72, -0.5), (0.34, 0.32, 0.17), k.red[0], lean=0.8, trim=k.red[1])


def daybed(k):
    """2 by 1: a cane-sided bed for the afternoon."""
    splayed(k, (-0.8, 0.8), (-0.3, 0.3), 0.24, k.timber[1], 0.03)
    box(k, (0, 0.27, 0), (1.88, 0.1, 0.88), k.timber[0], 0.035)
    for x in (-0.9, 0.9):
        box(k, (x, 0.54, 0), (0.07, 0.54, 0.86), k.timber[0], 0.03)
        box(k, (x - math.copysign(0.03, x), 0.55, 0), (0.03, 0.34, 0.66), k.rattan, 0.004)
    box(k, (0, 0.6, -0.4), (1.8, 0.58, 0.07), k.timber[0], 0.03)
    k.cushion((0, 0.42, 0.03), (1.74, 0.24, 0.8), k.moss[0], 0.16, 0.45, k.moss[1])
    for x, mat, trim in ((-0.56, k.linen[0], k.linen[1]), (-0.15, k.mustard, k.brown), (0.26, k.linen[0], k.linen[1]), (0.64, k.red[0], k.red[1])):
        pillow(k, (x, 0.71, -0.24), (0.44, 0.4, 0.2), mat, lean=0.25, yaw=x * 0.1, trim=trim)
    throw(k, 0.36, 0.41, 0.55, k.linen[1], k.red[0], 0.4)


# ---------------------------------------------------------------------------
# Couches and chairs.


def throw(k, x, front, top, mat, stripe, wide=0.34, drop=0.26):
    """A blanket over the front of a seat, fringed."""
    front += 0.02
    line = [(-0.12, top + 0.045), (0.08, top + 0.05), (front - 0.05, top + 0.045), (front + 0.012, top - 0.03), (front + 0.03, top - drop * 0.55), (front + 0.034, top - drop * 0.8), (front + 0.034, top - drop)]
    rows = [[k.at(x + (j / 6 - 0.5) * wide, y + 0.006 * math.sin(j * 1.9), z + 0.007 * math.sin(j * 2.3)) for j in range(7)] for z, y in line]
    k.cloth(rows, lambda i, j: stripe if i == 4 else mat)
    for j in range(9):
        at = x + (j / 8 - 0.5) * wide * 0.96
        k.rod((at, top - drop, front + 0.034), (at, top - drop - 0.05, front + 0.036), 0.007, mat, 5)


def rolled_arm(k, x, z0, z1, y, radius, hide, dark, foot=0.16):
    """An upholstered arm with a scroll at the top and a row of tacks down its face."""
    box(k, (x, (foot + y) / 2, (z0 + z1) / 2), (radius * 1.75, y - foot, z1 - z0), hide, 0.045)
    out = x + math.copysign(radius * 0.22, x)
    k.path([(out, y, z0), (out, y, z0 + 0.03), (out, y, z1 - 0.02), (out, y, z1 + 0.012)], [radius * 0.86, radius, radius, radius * 0.84], hide, 20)
    k.path([(out + math.cos(a) * radius * 0.8, y + math.sin(a) * radius * 0.8, z1 + 0.012) for a in (math.tau * i / 16 for i in range(17))], [0.011] * 17, dark, 6)
    k.blob((out, y, z1 + 0.016), (0.022, 0.022, 0.012), k.brass, 2, 0)
    for i in range(6):
        k.blob((x, foot + 0.03 + i * (y - foot - radius) / 6, z1 + 0.004), (0.011,) * 3, k.brass, 1, 0)


def tufted(k, wide, y0, y1, z, thick, mat, across, rows, lean=0.05):
    """A deep-buttoned back: it swells between the buttons and sinks at each."""
    fine_x, fine_y = across * 4, rows * 4
    spots = []
    for i in range(fine_y + 1):
        v = i / fine_y
        line = []
        for j in range(fine_x + 1):
            u = j / fine_x
            a, b = u * across, v * rows
            puff = abs(math.cos(math.pi * (a + b) / 1)) * abs(math.cos(math.pi * (a - b) / 1))
            edge = min(1, min(u, 1 - u) * across * 1.6) * min(1, min(v, 1 - v) * rows * 2.2)
            line.append(k.at((u - 0.5) * wide, y0 + (y1 - y0) * v, z + thick * (0.35 + 0.65 * puff) * edge ** 0.5 - lean * v))
        spots.append(line)
    k.cloth(spots, mat)
    for i in range(1, rows * 2):
        for j in range(across * 2 + 1):
            if (i + j) % 2:
                u, v = j / (across * 2), i / (rows * 2)
                if 0.02 < u < 0.98:
                    k.blob(((u - 0.5) * wide, y0 + (y1 - y0) * v, z + thick * 0.42 - lean * v), (0.014, 0.014, 0.009), k.hide[1] if mat in k.hide else k.brass, 1, 0)


def feet(k, xs, zs, tall=0.12, mat=None):
    for x in xs:
        for z in zs:
            k.lathe((x, 0, z), [(0, 0.026), (0.03, 0.04), (0.06, 0.046), (tall, 0.034)], mat or k.timber[1], 14)


def leather_couch(k):
    """2 by 1: a buttoned leather couch with rolled arms."""
    hide, dark, light = k.hide
    feet(k, (-0.8, 0.8), (-0.32, 0.32))
    box(k, (0, 0.23, 0), (1.72, 0.26, 0.82), dark, 0.05)
    box(k, (0, 0.52, -0.33), (1.7, 0.56, 0.17), dark, 0.07)
    tufted(k, 1.5, 0.42, 0.84, -0.262, 0.085, hide, 6, 2)
    k.path([(-0.84, 0.83, -0.35), (-0.8, 0.84, -0.35), (0.8, 0.84, -0.35), (0.84, 0.83, -0.35)], [0.09, 0.105, 0.105, 0.09], hide, 20)
    for x in (-0.82, 0.82):
        rolled_arm(k, x, -0.38, 0.4, 0.62, 0.105, hide, dark)
    for x in (-0.485, 0, 0.485):
        k.cushion((x, 0.43, 0.085), (0.49, 0.2, 0.66), light, 0.24, 0.5, dark)
    pillow(k, (-0.52, 0.68, -0.08), (0.38, 0.36, 0.18), k.linen[0], lean=0.35, yaw=0.25, trim=k.linen[1])
    pillow(k, (0.55, 0.67, -0.08), (0.36, 0.34, 0.18), k.teal[0], lean=0.35, yaw=-0.25, trim=k.teal[1])
    throw(k, 0.2, 0.4, 0.52, k.linen[1], k.red[0], 0.32)


def leather_armchair(k):
    """1 by 1: a winged leather chair with a knitted throw over its back."""
    hide, dark, light = k.hide
    feet(k, (-0.32, 0.32), (-0.3, 0.3))
    box(k, (0, 0.23, 0), (0.8, 0.26, 0.76), dark, 0.05)
    box(k, (0, 0.66, -0.31), (0.72, 0.8, 0.16), dark, 0.075)
    tufted(k, 0.62, 0.42, 1.0, -0.245, 0.08, hide, 3, 3)
    k.path([(-0.34, 1.0, -0.33), (-0.2, 1.05, -0.33), (0, 1.07, -0.33), (0.2, 1.05, -0.33), (0.34, 1.0, -0.33)], [0.07, 0.08, 0.085, 0.08, 0.07], hide, 18)
    for x in (-0.36, 0.36):
        box(k, (x, 0.78, -0.19), (0.1, 0.44, 0.24), hide, 0.045, yaw=-0.16 * math.copysign(1, x))
        rolled_arm(k, x, -0.3, 0.37, 0.58, 0.09, hide, dark)
    k.cushion((0, 0.43, 0.08), (0.56, 0.2, 0.62), light, 0.24, 0.5, dark)
    pillow(k, (0, 0.67, -0.07), (0.38, 0.34, 0.17), k.linen[0], lean=0.3, trim=k.linen[1])
    k.cloth([[k.at(-0.14 + j * 0.056, y + 0.004 * (j % 2), z) for j in range(6)] for y, z in
             ((0.7, -0.17), (0.86, -0.18), (1.02, -0.215), (1.115, -0.27), (1.15, -0.33), (1.12, -0.41), (0.9, -0.425))],
            lambda i, j: k.linen[1 + (i % 2)])


def ottoman(k):
    """1 by 1: a round buttoned stool, its sides in pleats."""
    feet(k, (-0.2, 0.2), (-0.2, 0.2), 0.13)
    sides, spots = 48, []
    for height, radius, deep in ((0.12, 0.34, 0.0), (0.15, 0.385, 0.02), (0.25, 0.4, 0.028), (0.34, 0.385, 0.028), (0.4, 0.33, 0.026), (0.425, 0.22, 0.02), (0.41, 0.1, 0.008), (0.385, 0.0, 0.0)):
        spots.append([k.at(math.cos(a) * r, height, math.sin(a) * r) for a, r in
                      ((-math.tau * i / sides, radius - deep * (1 - abs(math.sin(math.tau * i / sides * 6))) ** 2) for i in range(sides + 1))])
    k.cloth(spots, lambda i, j: k.plum[0])
    k.blob((0, 0.392, 0), (0.03, 0.016, 0.03), k.plum[1], 2, 0)
    k.path([(math.cos(a) * 0.375, 0.145, math.sin(a) * 0.375) for a in (math.tau * i / 32 for i in range(33))], [0.014] * 33, k.plum[1], 6)


def corduroy_sofa(k):
    """3 by 1: a long, low, soft couch in ribbed mustard."""
    box(k, (0, 0.06, 0.0), (2.6, 0.1, 0.7), k.timber[1], 0.02)

    def ribbed(at, wide, tall, deep, lean):
        """A fat cushion whose ribs run over its top."""
        def build():
            ribs, ring = 10, 14
            spots = []
            for n in range(ring + 1):
                a = math.tau * n / ring
                zz, yy = math.cos(a), math.sin(a)
                line = []
                for j in range(ribs * 3 + 1):
                    u = j / (ribs * 3) * 2 - 1
                    end = (1 - abs(u) ** 5) ** 0.4 if abs(u) < 1 else 0.0
                    rib = 1 - 0.035 * (j % 3 == 0)
                    line.append(k.at(u * wide / 2, math.copysign(abs(yy) ** 0.6, yy) * tall / 2 * rib * (0.35 + 0.65 * end),
                                     math.copysign(abs(zz) ** 0.5, zz) * deep / 2 * rib * (0.6 + 0.4 * end)))
                spots.append(line)
            k.cloth(spots, k.gold)

        turned(k, at, build, lean=lean)

    for x in (-0.87, 0, 0.87):
        ribbed((x, 0.24, 0.03), 0.9, 0.3, 0.84, 0)
        ribbed((x, 0.42, 0.09), 0.87, 0.2, 0.72, 0)
        ribbed((x, 0.66, -0.27), 0.87, 0.5, 0.28, 0.14)
    for x in (-1.37, 1.37):
        box(k, (x, 0.35, 0.02), (0.22, 0.52, 0.86), k.gold, 0.1)
    pillow(k, (-1.04, 0.71, -0.03), (0.4, 0.38, 0.19), k.brown, lean=0.3, yaw=0.3, trim=k.orange)
    pillow(k, (-0.7, 0.69, -0.04), (0.36, 0.34, 0.18), k.linen[0], lean=0.3, yaw=-0.1, trim=k.linen[1])
    pillow(k, (1.04, 0.71, -0.03), (0.4, 0.38, 0.19), k.red[0], lean=0.3, yaw=-0.3, trim=k.red[1])


def velvet_loveseat(k):
    """2 by 1: a shell-backed seat in plum velvet."""
    splayed(k, (-0.62, 0.62), (-0.2, 0.24), 0.18, k.brass, 0.04)
    box(k, (0, 0.27, 0.02), (1.6, 0.2, 0.74), k.plum[1], 0.09)
    # A curved back in channels, tallest in the middle, that runs round into the arms.
    channels, fine = 15, 4
    count = channels * fine
    spots = []
    for face in range(2):
        rows = []
        for i in range(8):
            v = i / 7
            row = []
            for j in range(count + 1):
                t = j / count * 2 - 1
                a = t * 1.32
                x, z = math.sin(a) * 0.8, 0.2 - math.cos(a) * 0.52
                top = 0.98 - 0.36 * abs(t) ** 2.4
                puff = abs(math.sin(math.pi * j / fine)) ** 0.6
                thick = (0.035 + 0.03 * puff) * (1 - v ** 6) ** 0.5 if not face else -0.045 * (1 - v ** 6) ** 0.5
                row.append(k.at(x - math.sin(a) * thick, 0.26 + (top - 0.26) * v, z + math.cos(a) * thick))
            rows.append(row)
        k.cloth(rows if face else [r[::-1] for r in rows], k.plum[0] if not face else k.plum[1])
    k.cushion((0, 0.42, 0.08), (1.42, 0.2, 0.66), k.plum[2], 0.4, 0.5, k.plum[1])
    pillow(k, (0.42, 0.66, -0.04), (0.38, 0.36, 0.18), k.linen[0], lean=0.35, yaw=-0.25, trim=k.brass)


def rocking_chair(k):
    """1 by 1: a spindle-backed rocker with a knitted throw."""
    for x in (-0.26, 0.26):
        k.path([(x, 0.13, -0.46), (x, 0.045, -0.24), (x, 0.02, 0.02), (x, 0.045, 0.26), (x, 0.11, 0.42)], [0.022] * 5, k.timber[0], 7)
        k.rod((x, 0.04, 0.22), (x * 0.92, 0.62, 0.26), 0.02, k.timber[0], 8)
        k.rod((x, 0.04, -0.2), (x * 0.92, 0.4, -0.2), 0.02, k.timber[0], 8)
        k.rod((x * 0.92, 0.4, -0.2), (x * 0.96, 1.1, -0.4), 0.022, k.timber[0], 8)
        box(k, (x * 1.04, 0.64, 0.02), (0.07, 0.03, 0.56), k.plank[0], 0.012)
    box(k, (0, 0.41, 0.03), (0.56, 0.05, 0.52), k.plank[0], 0.02)
    k.cushion((0, 0.47, 0.04), (0.5, 0.11, 0.48), k.teal[0], 0.4, 0.55, k.teal[1])
    for i in range(6):
        x = -0.18 + i * 0.072
        k.rod((x, 0.43, -0.21), (x * 1.05, 1.02, -0.38), 0.011, k.plank[1], 6)
    box(k, (0, 1.06, -0.39), (0.58, 0.14, 0.035), k.timber[0], 0.03)
    box(k, (0.06, 1.01, -0.36), (0.3, 0.3, 0.09), k.cream, 0.02)
    for i in range(3):
        box(k, (0.06, 0.92 + i * 0.09, -0.312), (0.302, 0.03, 0.01), (k.red[1], k.mustard, k.teal[1])[i], 0.003)


# ---------------------------------------------------------------------------
# Tables.


def coffee_table(k):
    """2 by 1, top at 0.42: a surfboard of walnut on hairpin legs, with a magazine shelf."""
    splayed(k, (-0.6, 0.6), (-0.2, 0.2), 0.39, k.timber[1], 0.06)
    spots = []
    for y, r in ((0.365, 0.0), (0.365, 0.3), (0.375, 0.325), (0.39, 0.34), (0.405, 0.34), (0.416, 0.33), (0.42, 0.315), (0.42, 0.16), (0.42, 0.0)):
        loop = [(math.copysign(0.5, math.cos(a) or 1) + math.cos(a) * r, y, math.sin(a) * r)
                for a in (-math.tau * (n + 0.5) / 40 for n in range(41))]
        spots.append([k.at(*v) for v in loop])
    k.cloth(spots, k.timber[2])
    box(k, (0, 0.2, 0), (1.02, 0.02, 0.36), k.rattan, 0.004)
    for i, mat in enumerate((k.red[1], k.teal[1], k.cream)):
        box(k, (-0.24, 0.218 + i * 0.016, 0), (0.24, 0.014, 0.3), mat, 0.002, yaw=i * 0.16)


def pedestal_table(k):
    """1 by 1, top at 0.72: a tulip table with a marble top."""
    k.lathe((0, 0, 0), [(0, 0.28), (0.02, 0.27), (0.06, 0.1), (0.2, 0.045), (0.5, 0.045), (0.66, 0.14), (0.68, 0.16)], k.cream, 24)
    k.lathe((0, 0.68, 0), [(0, 0.43), (0.015, 0.45), (0.04, 0.44)], k.plaster[2], 32)


# ---------------------------------------------------------------------------
# Shelves.


def cube_shelf(k):
    """2 by 1, 1.62 tall: open cubes that show on both sides, to part a room with."""
    for x in (-0.93, -0.31, 0.31, 0.93):
        box(k, (x, 0.81, 0), (0.045, 1.6, 0.4), k.timber[0], 0.01)
    for y in (0.05, 0.57, 1.09, 1.6):
        box(k, (0, y, 0), (1.9, 0.045, 0.42), k.timber[0], 0.01)
    books(k, -0.89, -0.42, 0.075, 0, 0.36, 0.26)
    books(k, 0.35, 0.86, 0.595, 0, 0.36, 0.26)
    books(k, -0.27, 0.12, 1.115, 0, 0.34, 0.24)
    for x, y, mat in ((-0.0, 0.31, k.rattan), (0.62, 0.31, k.teal[1])):
        box(k, (x, y, 0), (0.54, 0.42, 0.36), mat, 0.02)
        for z in (-0.185, 0.185):
            box(k, (x, y + 0.08, z), (0.14, 0.03, 0.014), k.brown, 0.006)
    # Records, a globe-bright vase and plants fill the rest.
    for i in range(9):
        box(k, (-0.84 + i * 0.03, 0.77, 0), (0.02, 0.33, 0.32), (k.orange, k.teal[0], k.cream, k.mustard, k.red[1])[i % 5], 0.003)
    k.lathe((0.0, 0.595, 0), [(0, 0.06), (0.08, 0.12), (0.2, 0.1), (0.28, 0.04), (0.32, 0.055)], k.orange, 18)
    potted(k, -0.62, 1.115, 0.02, 0.09, k.cream)
    potted(k, 0.62, 1.115, 0.02, 0.1, k.clay, 30, (0.42, 0.7, 0.5))
    potted(k, -0.7, 1.625, 0, 0.1, k.teal[1], 30, (0.5, 0.86))
    for i, mat in enumerate((k.red[0], k.cream, k.teal[0])):
        box(k, (0.1, 1.643 + i * 0.04, 0), (0.3 - i * 0.03, 0.036, 0.22), mat, 0.005, yaw=i * 0.15)


def ladder_shelf(k):
    """1 by 1, 1.8 tall: steps leaning on nothing much."""
    for x in (-0.36, 0.36):
        k.rod((x, 0, 0.3), (x, 1.8, -0.3), 0.022, k.plank[0], 8)
        k.rod((x, 0, -0.32), (x, 1.62, -0.3), 0.018, k.plank[0], 8)
    for i, y in enumerate((0.24, 0.66, 1.08, 1.5)):
        front = 0.3 - 0.6 * y / 1.8
        deep = front + 0.36
        box(k, (0, y, front - deep / 2 + 0.03), (0.78, 0.03, deep), k.plank[1], 0.008)
    box(k, (-0.1, 0.36, 0.0), (0.42, 0.2, 0.3), k.rattan, 0.03)
    potted(k, 0.25, 0.255, 0.06, 0.07, k.teal[1], 22)
    books(k, -0.34, 0.1, 0.675, -0.12, 0.27, 0.2)
    k.lathe((0.24, 0.675, -0.06), [(0, 0.05), (0.1, 0.075), (0.18, 0.03), (0.22, 0.04)], k.red[1], 14)
    potted(k, -0.2, 1.095, -0.14, 0.085, k.cream, 28, (0.4, 0.62))
    books(k, 0.02, 0.33, 1.095, -0.16, 0.24, 0.18)
    potted(k, 0.16, 1.515, -0.24, 0.075, k.orange, 24, (0.34,))
    disc(k, (-0.18, 1.62, -0.24), 0.1, k.brass, 0.02, 20)
    disc(k, (-0.18, 1.62, -0.222), 0.08, k.teal[2], 0.006, 20)


def arched_bookcase(k):
    """1 by 1, 2.0 tall: a round-topped case, painted inside."""
    box(k, (0, 0.72, -0.17), (0.86, 1.4, 0.04), k.teal[0], 0.004)
    for x in (-0.43, 0.43):
        box(k, (x, 0.72, 0), (0.06, 1.44, 0.4), k.timber[0], 0.012)
    k.rod((0, 1.44, -0.19), (0, 1.44, -0.15), 0.43, k.teal[0], 32)
    for i in range(12):
        a0, a1 = math.pi * i / 12, math.pi * (i + 1) / 12
        mid = (a0 + a1) / 2
        box(k, (math.cos(mid) * 0.43, 1.44 + math.sin(mid) * 0.43, 0), (0.06, 0.125, 0.4), k.timber[0], 0.01, roll=mid)
    for y in (0.06, 0.5, 0.94, 1.38):
        box(k, (0, y, 0), (0.84, 0.04, 0.36), k.timber[0], 0.008)
    box(k, (0, 0.03, 0.02), (0.94, 0.06, 0.44), k.timber[1], 0.012)
    books(k, -0.38, 0.38, 0.08, 0, 0.34, 0.24)
    books(k, -0.38, 0.08, 0.52, 0, 0.33, 0.24)
    k.lathe((0.24, 0.52, 0.02), [(0, 0.05), (0.06, 0.09), (0.14, 0.085), (0.24, 0.03), (0.27, 0.04)], k.mustard, 16)
    books(k, -0.1, 0.38, 0.96, 0, 0.32, 0.24)
    potted(k, -0.24, 0.96, 0.03, 0.08, k.cream, 24, (0.3,))
    potted(k, 0.08, 1.4, 0.03, 0.09, k.orange, 30, (0.3, 0.48))
    books(k, -0.32, -0.08, 1.4, 0, 0.24, 0.2)


def low_bookcase(k):
    """2 by 1, top at 0.78: a long case for under a window."""
    for x in (-0.92, -0.3, 0.3, 0.92):
        box(k, (x, 0.38, 0), (0.05, 0.74, 0.42), k.plank[0], 0.01)
    for y in (0.05, 0.4, 0.755):
        box(k, (0, y, 0), (1.9, 0.045, 0.46), k.plank[2] if y > 0.7 else k.plank[0], 0.012)
    box(k, (0, 0.4, -0.2), (1.84, 0.7, 0.02), k.timber[1], 0.004)
    for x0, x1 in ((-0.88, -0.34), (-0.26, 0.26), (0.34, 0.88)):
        books(k, x0, x1, 0.075, 0, 0.27, 0.26)
        if x0 > -0.5:
            books(k, x0, x1 - 0.1, 0.425, 0, 0.27, 0.26)
    box(k, (-0.61, 0.55, 0), (0.5, 0.24, 0.32), k.rattan, 0.03)
    box(k, (-0.61, 0.6, 0.165), (0.14, 0.03, 0.014), k.brown, 0.006)


# ---------------------------------------------------------------------------
# Dividers.


def slat_divider(k):
    """2 by 1, 1.9 tall: upright slats over a planter."""
    box(k, (0, 0.17, 0), (1.88, 0.34, 0.36), k.timber[0], 0.02)
    box(k, (0, 0.335, 0), (1.76, 0.03, 0.26), k.brown, 0.006)
    box(k, (0, 1.87, 0), (1.88, 0.06, 0.1), k.timber[0], 0.012)
    for i in range(17):
        x = -0.88 + i * 0.11
        box(k, (x, 1.1, 0), (0.035, 1.5, 0.08), k.plank[i % 3], 0.008)
    for i in range(110):
        x = -0.84 + 1.68 * ((i * 0.618) % 1)
        side = 1 if i % 2 else -1
        k.leaf_at((x, 0.4 + (i % 7) * 0.03, side * (0.07 + (i % 4) * 0.02)), (math.sin(i * 2.4) * 0.8, 1.0, side), 0.1, k.leaf)
    for n, x in enumerate((-0.72, 0.5)):
        run = [(x + math.sin(i * 0.9 + n) * 0.09, 0.42 + i * 0.13, 0.06) for i in range(11)]
        k.creeper(run, (0, 0, 1), 0.07, None, 60, 0.08)


def rattan_divider(k):
    """2 by 1, 1.85 tall: three arched panels of cane."""
    for i, (x, yaw) in enumerate(((-0.6, 0.38), (0.0, -0.38), (0.6, 0.38))):
        def panel():
            for e in (-0.3, 0.3):
                k.rod((e, 0, 0), (e, 1.52, 0), 0.022, k.plank[0], 8)
            arch = [(math.cos(a) * 0.3, 1.52 + math.sin(a) * 0.3, 0) for a in (math.pi * n / 12 for n in range(13))]
            k.path(arch, [0.022] * 13, k.plank[0], 8)
            for y in (0.12, 0.7):
                k.rod((-0.3, y, 0), (0.3, y, 0), 0.016, k.plank[0], 6)
            box(k, (0, 1.11, 0), (0.57, 0.8, 0.012), k.rattan, 0.002)
            k.rod((0, 1.51, -0.004), (0, 1.51, 0.004), 0.285, k.rattan, 24)
            for n in range(-3, 4):
                box(k, (n * 0.08, 1.12, 0), (0.01, 0.8, 0.02), k.plank[2], 0.002)
            for n in range(10):
                box(k, (0, 0.76 + n * 0.08, 0), (0.56, 0.01, 0.02), k.plank[2], 0.002)
            box(k, (0, 0.41, 0), (0.56, 0.56, 0.02), (k.orange, k.cream, k.mustard)[i], 0.006)

        turned(k, (x, 0, 0.0), panel, yaw)


def bead_curtain(k):
    """2 by 1, 1.95 tall: strings of beads in a frame, a sunset across them."""
    for x in (-0.93, 0.93):
        box(k, (x, 0.97, 0), (0.07, 1.94, 0.09), k.timber[0], 0.015)
        box(k, (x, 0.04, 0), (0.12, 0.08, 0.46), k.timber[1], 0.02)
    box(k, (0, 1.9, 0), (1.92, 0.08, 0.1), k.timber[0], 0.015)
    for i in range(21):
        x = -0.84 + i * 0.084
        foot = 0.2 + 0.14 * abs(math.sin(i * 0.62))
        k.rod((x, 1.87, 0), (x, foot, 0), 0.004, k.rope, 3)
        count = 16
        for n in range(count):
            y = 1.82 - n * (1.82 - foot) / (count - 1)
            far = math.hypot(x, y - 0.95)
            mat = (k.mustard if far < 0.26 else k.orange if far < 0.44 else k.red[1] if far < 0.62
                   else k.brown if far < 0.78 else k.teal[1])
            k.lathe((x, y - 0.03, 0), [(0, 0.008), (0.03, 0.0295), (0.06, 0.008)], mat, 5)


# ---------------------------------------------------------------------------
# Lamps.


def paper_lamp(k):
    """1 by 1, 1.5 tall: a tall ribbed paper lantern on a wire foot."""
    for i in range(3):
        a = math.tau * i / 3
        k.rod((math.sin(a) * 0.2, 0, math.cos(a) * 0.2), (0, 0.22, 0), 0.01, k.iron, 6)
    rings = []
    for i in range(23):
        t = i / 22
        r = 0.1 + 0.13 * math.sin(math.pi * min(1, t * 1.1)) ** 0.7 + 0.03 * math.sin(t * 9)
        rings.append((t * 1.26, r + (0.006 if i % 2 else 0)))
    k.lathe((0, 0.2, 0), rings, [glow("Paper light", "FFD9A0", 1.15), glow("Paper rib", "F2BC78", 0.95)], 20)


def globe_lamp(k):
    """Small: a milk-glass ball on a brass stem."""
    k.lathe((0, 0, 0), [(0, 0.11), (0.02, 0.105), (0.035, 0.03), (0.16, 0.016), (0.18, 0.05)], k.brass, 18)
    k.blob((0, 0.31, 0), (0.15,) * 3, glow("Milk glass", "FFE3B4", 1.7), 3, 0)


def candle_trio(k):
    """Small: three candles on a slice of wood."""
    k.lathe((0, 0, 0), [(0, 0.2), (0.03, 0.21), (0.04, 0.19)], [k.timber[1], k.plank[2]], 18)
    for x, z, tall, mat in ((-0.08, -0.03, 0.24, k.cream), (0.07, -0.05, 0.16, k.mustard), (0.02, 0.09, 0.1, k.red[1])):
        k.lathe((x, 0.04, z), [(0, 0.045), (tall, 0.043), (tall + 0.006, 0.03)], mat, 14)
        k.rod((x, 0.04 + tall, z), (x, 0.07 + tall, z), 0.004, k.black, 4)
        k.blob((x, 0.09 + tall, z), (0.014, 0.032, 0.014), glow("Candle flame", "FFB347", 3.0), 2, 0)


def wall_sconce(k):
    """Hung: a brass arm with two fluted shades, about its middle."""
    disc(k, (0, 0, 0), 0.08, k.brass, 0.025, 20)
    for x in (-0.17, 0.17):
        k.path([(0, 0, 0.03), (x * 0.5, -0.07, 0.09), (x, -0.05, 0.13), (x, 0.0, 0.13)], [0.011] * 4, k.brass, 7)
        k.lathe((x, 0.0, 0.13), [(0, 0.035), (0.015, 0.05), (0.09, 0.075), (0.17, 0.1), (0.175, 0.07)], [k.brass, k.amber, k.warm, k.warm], 14)


# ---------------------------------------------------------------------------
# Decor.


def grandfather_clock(k):
    """1 by 1, 1.95 tall."""
    box(k, (0, 0.18, 0), (0.52, 0.36, 0.38), k.timber[0], 0.02)
    box(k, (0, 0.85, 0), (0.4, 1.0, 0.3), k.timber[1], 0.015)
    box(k, (0, 0.86, 0.15), (0.28, 0.82, 0.012), k.black, 0.004)
    box(k, (0, 1.56, 0), (0.52, 0.5, 0.36), k.timber[0], 0.02)
    for y, w in ((0.37, 0.56), (1.32, 0.54), (1.81, 0.58)):
        box(k, (0, y, 0), (w, 0.04, 0.42), k.plank[0], 0.012)
    k.rod((0, 1.82, -0.1), (0, 1.82, 0.12), 0.14, k.timber[0], 20)
    disc(k, (0, 1.57, 0.175), 0.2, k.brass, 0.014, 28)
    disc(k, (0, 1.57, 0.185), 0.175, k.cream, 0.01, 28)
    for i in range(12):
        a = math.tau * i / 12
        box(k, (math.cos(a) * 0.145, 1.57 + math.sin(a) * 0.145, 0.197), (0.01, 0.03, 0.004), k.brown, 0.001, roll=a - math.pi / 2)
    for a, long in ((2.4, 0.09), (0.7, 0.13)):
        k.rod((0, 1.57, 0.2), (math.cos(a) * long, 1.57 + math.sin(a) * long, 0.2), 0.005, k.black, 5)
    k.rod((0, 1.24, 0.17), (0.03, 0.72, 0.17), 0.007, k.brass, 6)
    disc(k, (0.03, 0.68, 0.162), 0.062, k.brass, 0.018, 20)
    for x, y in ((-0.08, 0.95), (0.1, 1.02)):
        k.rod((x, 1.24, 0.17), (x, y, 0.17), 0.003, k.brass, 4)
        k.rod((x, y, 0.17), (x, y - 0.13, 0.17), 0.018, k.brass, 8)


def guitar_stand(k):
    """1 by 1: an acoustic guitar on its stand."""
    for x in (-0.16, 0.16):
        k.rod((0, 0.42, -0.14), (x, 0, 0.12), 0.012, k.black, 6)
        k.rod((x * 0.7, 0.16, 0.06), (x * 0.7, 0.16, 0.18), 0.012, k.black, 6)
    k.rod((0, 0.42, -0.14), (0, 0, -0.26), 0.012, k.black, 6)

    def guitar():
        for y, r in ((0.2, 0.2), (0.44, 0.15)):
            k.rod((0, y, -0.05), (0, y, 0.045), r, k.timber[1], 24)
            k.rod((0, y, 0.045), (0, y, 0.052), r * 0.96, k.honey, 24)
        box(k, (0, 0.33, -0.0025), (0.24, 0.2, 0.094), k.timber[1], 0.01)
        box(k, (0, 0.33, 0.0485), (0.23, 0.2, 0.006), k.honey, 0.001)
        disc(k, (0, 0.36, 0.052), 0.062, k.brown, 0.003, 18)
        disc(k, (0, 0.36, 0.054), 0.05, k.black, 0.003, 18)
        box(k, (0, 0.17, 0.058), (0.13, 0.026, 0.014), k.brown, 0.004)
        box(k, (0, 0.72, 0.05), (0.046, 0.58, 0.026), k.brown, 0.006)
        for i in range(9):
            box(k, (0, 0.5 + i * 0.055, 0.064), (0.044, 0.004, 0.003), k.brass, 0.001)
        box(k, (0, 1.07, 0.04), (0.075, 0.15, 0.022), k.timber[0], 0.01)
        for side in (-1, 1):
            for i in range(3):
                k.blob((side * 0.052, 1.02 + i * 0.045, 0.04), (0.014, 0.01, 0.01), k.brass, 1, 0)
        for i in range(6):
            x = -0.0175 + i * 0.007
            k.rod((x, 0.17, 0.067), (x, 1.04, 0.067), 0.0012, k.chrome, 3)

    turned(k, (0, 0.14, 0.1), guitar, lean=0.22)


def floor_globe(k):
    """1 by 1: a globe in a turned wooden stand."""
    splayed(k, (-0.2, 0.2), (-0.2, 0.2), 0.42, k.timber[0], 0.05)
    box(k, (0, 0.2, 0), (0.4, 0.02, 0.4), k.timber[0], 0.006)
    ring = [(math.cos(a) * 0.33, 0.62, math.sin(a) * 0.33) for a in (math.tau * i / 28 for i in range(29))]
    k.path(ring, [0.024] * 29, k.timber[0], 6)
    for x in (-0.2, 0.2):
        for z in (-0.2, 0.2):
            k.rod((x, 0.42, z), (x * 1.16, 0.62, z * 1.16), 0.014, k.timber[0], 6)
    def land(i, j):
        """Three rough continents, and ice at both ends."""
        lift, turn_ = math.pi * (i + 0.5) / 18 - math.pi / 2, math.tau * (j + 0.5) / 36
        if abs(lift) > 1.25:
            return k.linen[2]
        for a, b, wide, tall in ((0.4, 0.45, 0.62, 0.42), (0.75, -0.35, 0.34, 0.5), (2.5, 0.5, 0.95, 0.45), (2.3, -0.2, 0.36, 0.42), (4.4, 0.35, 0.5, 0.5), (4.75, -0.45, 0.34, 0.45), (3.6, -0.5, 0.3, 0.2)):
            off = (turn_ - a + math.pi) % math.tau - math.pi
            if (off * math.cos(lift) / wide) ** 2 + ((lift - b) / tall) ** 2 < 1 + 0.35 * math.sin(i * 2.1 + j * 1.7):
                return k.mustard if abs(lift) < 0.35 else k.moss[2]
        return k.teal[0]

    k.cloth([[k.at(math.cos(a) * math.cos(b) * 0.28, 0.64 + math.sin(b) * 0.28, math.sin(a) * math.cos(b) * 0.28)
              for a in (-math.tau * n / 36 for n in range(37))] for b in (math.pi * n / 18 - math.pi / 2 for n in range(19))], land)
    arc = [(math.cos(a) * 0.305, 0.64 + math.sin(a) * 0.305, 0) for a in (math.tau * i / 28 for i in range(29))]
    k.path(arc, [0.008] * 29, k.brass, 5)


def typewriter(k):
    """Small: a teal portable with a page in it."""
    box(k, (0, 0.05, 0), (0.36, 0.09, 0.34), k.teal[1], 0.025)
    box(k, (0, 0.12, -0.07), (0.34, 0.08, 0.18), k.teal[1], 0.03)
    k.rod((-0.21, 0.18, -0.1), (0.21, 0.18, -0.1), 0.026, k.black, 12)
    for x in (-0.215, 0.215):
        k.rod((x - 0.012, 0.18, -0.1), (x + 0.012, 0.18, -0.1), 0.034, k.chrome, 12)
    box(k, (0, 0.27, -0.12), (0.22, 0.2, 0.004), k.cream, 0.001, pitch=-0.2)
    for i in range(3):
        box(k, (-0.02, 0.33 - i * 0.03, -0.128 + i * 0.006), (0.14 - i * 0.02, 0.006, 0.004), k.grey, 0.001, pitch=-0.2)
    for row in range(4):
        for col in range(9):
            k.lathe((-0.132 + col * 0.033 + row * 0.006, 0.1 - row * 0.004, 0.035 + row * 0.034), [(0, 0.012), (0.012, 0.011)], k.cream, 7)
    box(k, (0, 0.095, 0.158), (0.17, 0.012, 0.018), k.cream, 0.004)


def book_stack(k):
    """Small: a pile of novels with tea on top."""
    y = 0
    for i, (mat, tall) in enumerate(((k.teal[0], 0.05), (k.red[1], 0.04), (k.cream, 0.055), (k.mustard, 0.035), (k.brown, 0.045))):
        size = 0.34 - i * 0.022
        box(k, (0, y + tall / 2, 0), (size, tall, size * 0.72), mat, 0.006, yaw=(i * 1.7) % 0.7 - 0.3)
        box(k, (0, y + tall / 2, 0), (size * 0.985, tall * 0.7, size * 0.735), k.cream, 0.002, yaw=(i * 1.7) % 0.7 - 0.3)
        y += tall
    k.lathe((0.02, y, 0), [(0, 0.075), (0.008, 0.08)], k.orange, 18)
    k.lathe((0.02, y + 0.008, 0), [(0, 0.035), (0.06, 0.052), (0.062, 0.044)], [k.orange, k.brown], 16)
    k.path([(0.068, y + 0.055, 0), (0.1, y + 0.045, 0), (0.092, y + 0.02, 0), (0.062, y + 0.02, 0)], [0.007] * 4, k.orange, 6)


def instant_camera(k):
    """Small: a cream camera with a rainbow stripe and two pictures."""
    box(k, (0, 0.07, -0.02), (0.24, 0.14, 0.13), k.cream, 0.02)
    box(k, (0, 0.17, -0.04), (0.24, 0.08, 0.08), k.cream, 0.018)
    disc(k, (0, 0.09, 0.045), 0.05, k.black, 0.025, 18)
    disc(k, (0, 0.09, 0.068), 0.03, k.grey, 0.006, 14)
    box(k, (-0.075, 0.175, 0.002), (0.05, 0.036, 0.008), k.chrome, 0.004)
    box(k, (0.075, 0.175, 0.002), (0.036, 0.036, 0.008), k.black, 0.004)
    for i, mat in enumerate((k.red[1], k.orange, k.mustard, k.teal[1])):
        box(k, (-0.021 + i * 0.014, 0.035, 0.047), (0.014, 0.05, 0.004), mat, 0.001)
    for x, z, yaw, mat in ((0.18, 0.12, 0.4, k.teal[2]), (-0.14, 0.16, -0.3, k.orange)):
        box(k, (x, 0.004, z), (0.12, 0.006, 0.14), k.cream, 0.001, yaw=yaw)
        box(k, (x, 0.008, z - 0.012), (0.095, 0.003, 0.09), mat, 0.001, yaw=yaw)


def gallery_wall(k):
    """Hung: six small frames, about their middle."""
    frames = ((-0.27, 0.19, 0.3, 0.38, k.timber[0]), (0.04, 0.27, 0.24, 0.22, k.brass), (0.31, 0.2, 0.22, 0.34, k.black),
              (0.04, 0.0, 0.24, 0.24, k.timber[1]), (-0.27, -0.2, 0.3, 0.28, k.brass), (0.17, -0.27, 0.48, 0.2, k.timber[0]))
    for i, (x, y, w, h, edge) in enumerate(frames):
        box(k, (x, y, 0.012), (w, h, 0.024), edge, 0.006)
        box(k, (x, y, 0.022), (w - 0.035, h - 0.035, 0.008), k.cream, 0.002)
        iw, ih = w - 0.09, h - 0.09
        sky, land = ((k.orange, k.brown), (k.teal[2], k.leaf[0]), (k.mustard, k.red[1]), (k.plaster[0], k.teal[0]), (k.red[2], k.teal[1]), (k.teal[1], k.tile[0]))[i]
        box(k, (x, y, 0.026), (iw, ih, 0.004), sky, 0.001)
        box(k, (x, y - ih * 0.3, 0.028), (iw, ih * 0.4, 0.004), land, 0.001)
        disc(k, (x + iw * 0.16, y + ih * 0.14, 0.027), min(iw, ih) * 0.17, k.cream, 0.004, 16)


def round_mirror(k):
    """Hung: a mirror in a rope and teak ring, about its middle."""
    ring = [(math.cos(a) * 0.34, math.sin(a) * 0.34, 0.03) for a in (math.tau * i / 32 for i in range(33))]
    k.path(ring, [0.03] * 33, k.timber[2], 8)
    disc(k, (0, 0, 0.004), 0.33, k.silver, 0.014, 32)
    box(k, (-0.08, 0.05, 0.019), (0.05, 0.4, 0.002), k.cream, 0.001, roll=0.7)
    box(k, (0.0, 0.03, 0.019), (0.02, 0.36, 0.002), k.cream, 0.001, roll=0.7)
    k.path([(-0.2, 0.28, 0.03), (0, 0.48, 0.03), (0.2, 0.28, 0.03)], [0.012] * 3, k.rope, 6)
    k.blob((0, 0.49, 0.03), (0.026,) * 3, k.brass, 1, 0)


def yarn_hanging(k):
    """Hung: a woven panel of wool from a branch, about its middle."""
    k.path([(-0.44, 0.36, 0.05), (-0.1, 0.38, 0.055), (0.42, 0.35, 0.05)], [0.018, 0.02, 0.014], k.timber[2], 7)
    k.path([(-0.36, 0.37, 0.05), (0, 0.6, 0.02), (0.34, 0.36, 0.05)], [0.006] * 3, k.rope, 5)
    paints = (k.cream, k.orange, k.mustard, k.red[1], k.teal[1], k.cream)
    for i in range(23):
        x = -0.33 + i * 0.03
        far = abs(i - 11) / 11
        top, foot = 0.35, -0.42 + far * 0.34
        steps = 6
        for n in range(steps):
            a = top + (foot - top) * n / steps
            b = top + (foot - top) * (n + 1) / steps
            k.rod((x, a, 0.05), (x, b, 0.05 + (0.006 if n % 2 else 0)), 0.016, paints[n], 5)


def shag_rug(k):
    """3 by 2: a cream shag with a soft edge."""
    box(k, (0, 0.008, 0), (2.76, 0.016, 1.78), k.cream, 0.006)
    for i in range(620):
        x, z = 2.76 * ((i * 0.618034) % 1) - 1.38, 1.78 * ((i * 0.754877) % 1) - 0.89
        a = i * 2.4
        k.leaf_at((x, 0.03, z), (math.sin(a), 0.5, math.cos(a)), 0.085, k.wool)


def checker_rug(k):
    """2 by 2: soft squares, cream and olive."""
    box(k, (0, 0.006, 0), (1.88, 0.012, 1.88), k.brown, 0.004)
    for i in range(6):
        for j in range(6):
            box(k, (-0.75 + i * 0.3, 0.01, -0.75 + j * 0.3), (0.298, 0.014, 0.298), k.cream if (i + j) % 2 else k.tile[1], 0.006)


PIECES = (
    single_bed, arched_bed, canopy_bed, platform_bed, brass_bed, daybed, leather_couch, leather_armchair, ottoman,
    corduroy_sofa, velvet_loveseat, rocking_chair, coffee_table, pedestal_table, cube_shelf,
    ladder_shelf, arched_bookcase, low_bookcase, slat_divider, rattan_divider, bead_curtain,
    paper_lamp, globe_lamp, candle_trio, wall_sconce, grandfather_clock, guitar_stand, floor_globe,
    typewriter, book_stack, instant_camera, gallery_wall, round_mirror, yarn_hanging, shag_rug,
    checker_rug,
)


def paint(k):
    """Paints only these pieces use."""
    k.hide = [material("Leather " + c, c, 0.5) for c in ("A0563A", "7E4029", "B1674A")]
    k.gold = material("Corduroy", "D3A04A", 0.9)
    k.honey = material("Honey spruce", "DDA65A", 0.4)
    k.silver = material("Mirror", "B9CDD0", 0.12)
    k.wool = [material("Wool " + c, c, 0.95) for c in ("F1E6CC", "E6D8B8", "FBF2DE")]


def painted(build):
    def run(k):
        paint(k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 201)
