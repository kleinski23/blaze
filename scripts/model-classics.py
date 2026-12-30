"""The farmhouse's first furniture, at game scale: the beds, seats, tables and storage it began with.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-classics.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`. Saved
rooms hold these, so footprints and the heights of tops stay as they are.
"""
import math
import runpy
from pathlib import Path

here = Path(__file__)
den = runpy.run_path(str(here.with_name("model-den.py")))
kitchen = runpy.run_path(str(here.with_name("model-kitchen.py")))
lounge = den["lounge"]
box, turned, splayed, disc, export, material = (
    lounge["retro"][n] for n in ("box", "turned", "splayed", "disc", "export", "material"))
pillow, spread, mattress, fold, post, books, potted, throw, feet = (
    lounge[n] for n in ("pillow", "spread", "mattress", "fold", "post", "books", "potted", "throw", "feet"))
planks, slab, hoop, turned_leg = (den[n] for n in ("planks", "slab", "hoop", "turned_leg"))
TAU = math.tau


def knob(k, x, y, z, r=0.02):
    k.blob((x, y, z), (r,) * 3, k.brass, 2, 0)


def panel(k, x, y, z, w, h, frame, inner, rail=0.06):
    """A framed door or drawer front facing +Z, its middle sunk."""
    box(k, (x, y, z), (w - rail, h - rail, 0.016), inner, 0.006)
    for s in (-1, 1):
        box(k, (x + s * (w - rail) / 2, y, z + 0.006), (rail, h, 0.03), frame, 0.012)
        box(k, (x, y + s * (h - rail) / 2, z + 0.006), (w - rail * 1.6, rail, 0.03), frame, 0.012)


def jar(k, x, y, z, r, tall, mat, lid=None):
    k.lathe((x, y, z), [(0, r * 0.82), (0.012, r), (tall * 0.7, r), (tall * 0.86, r * 0.72), (tall, r * 0.76)], mat, 20)
    if lid:
        k.lathe((x, y + tall, z), [(0, r * 0.8), (0.018, r * 0.8), (0.024, r * 0.3)], lid, 18)


# ---------------------------------------------------------------------------
# Beds.


def double_bed(k, quilt, trim, tall=1.1):
    for x in (-0.8, 0.8):
        post(k, x, -0.92, tall, k.timber[0], 0.05)
        post(k, x, 0.92, 0.56, k.timber[0], 0.05)
        box(k, (x, 0.27, 0), (0.07, 0.2, 1.78), k.timber[1], 0.02)
    box(k, (0, 0.66, -0.92), (1.54, 0.68, 0.06), k.timber[2], 0.025)
    for i in range(4):
        box(k, (-0.57 + i * 0.38, 0.72, -0.884), (0.32, 0.46, 0.03), k.plank[i % 3], 0.014)
    box(k, (0, tall - 0.06, -0.92), (1.56, 0.08, 0.1), k.timber[0], 0.035)
    box(k, (0, 0.36, 0.92), (1.54, 0.34, 0.06), k.timber[2], 0.025)
    box(k, (0, 0.55, 0.92), (1.56, 0.06, 0.09), k.timber[0], 0.025)
    mattress(k, 0.47, 0.76, -0.88, 0.88)
    spread(k, 0.76, -0.26, 0.86, 0.5, 0.2, quilt, (6, 5), foot=False)
    fold(k, 0.76, -0.31, 0.5, k.linen[2])
    for x in (-0.38, 0.38):
        pillow(k, (x, 0.6, -0.66), (0.7, 0.42, 0.2), k.linen[2], lean=1.0, yaw=-x * 0.12)
        pillow(k, (x * 0.8, 0.68, -0.48), (0.38, 0.35, 0.17), trim[0], lean=0.8, yaw=-x * 0.3, trim=trim[1])


def bed(k):
    """2 by 2: a walnut double under a teal quilt."""
    double_bed(k, lambda i, j: k.teal[(i + j) % 2 * 2], (k.red[0], k.red[1]))


def lodge_bed(k):
    """2 by 2: the double in lodge red, a woven blanket over its foot."""
    double_bed(k, lambda i, j: (k.red[1], k.linen[1], k.moss[1])[(i + j) % 3], (k.moss[0], k.linen[0]), 1.28)
    for z, mat in ((0.36, k.mustard), (0.46, k.red[0]), (0.56, k.linen[0]), (0.66, k.red[0]), (0.76, k.mustard)):
        box(k, (0, 0.53, z), (1.6, 0.03, 0.105), mat, 0.012)
        for x in (-0.8, 0.8):
            box(k, (x, 0.43, z), (0.03, 0.2, 0.105), mat, 0.01)


# ---------------------------------------------------------------------------
# Seats.


def sofa(k):
    """2 by 1: a deep teal two-seater on turned feet."""
    main, dark, light = k.teal
    feet(k, (-0.78, 0.78), (-0.3, 0.32))
    box(k, (0, 0.23, 0.01), (1.72, 0.24, 0.8), dark, 0.06)
    for x in (-0.38, 0.38):
        k.cushion((x, 0.62, -0.25), (0.8, 0.5, 0.3), main, 0.34, 0.5, dark)
        k.cushion((x, 0.42, 0.08), (0.76, 0.2, 0.68), light, 0.22, 0.5, dark)
    box(k, (0, 0.52, -0.36), (1.72, 0.56, 0.12), dark, 0.058)
    for x in (-0.86, 0.86):
        box(k, (x, 0.4, 0.02), (0.18, 0.46, 0.8), main, 0.085)
        k.path([(x, 0.6, -0.36), (x, 0.61, -0.33), (x, 0.61, 0.38), (x, 0.6, 0.42)], [0.08, 0.1, 0.1, 0.08], main, 20)
    pillow(k, (-0.56, 0.68, -0.04), (0.38, 0.36, 0.18), k.red[0], lean=0.35, yaw=0.25, trim=k.red[1])
    pillow(k, (0.55, 0.67, -0.04), (0.36, 0.34, 0.18), k.linen[0], lean=0.35, yaw=-0.25, trim=k.linen[1])


def armchair(k):
    """1 by 1: a round-backed terracotta tub chair."""
    main, dark, light = k.red
    feet(k, (-0.28, 0.28), (-0.26, 0.28))
    box(k, (0, 0.23, 0.02), (0.66, 0.24, 0.66), dark, 0.09)
    # One soft roll goes round from arm to arm, higher at the back.
    for low, high, r in ((0.3, 0.42, 0.1), (0.42, 0.6, 0.105), (0.52, 0.78, 0.1)):
        run = []
        for i in range(17):
            a = math.pi * (1.0 + i / 16)
            run.append((math.cos(a) * 0.34, low + (high - low) * math.sin(math.pi * i / 16), 0.02 + math.sin(a) * 0.34))
        front = [(-0.34, low, z) for z in (0.36, 0.33, 0.16)], [(0.34, low, z) for z in (0.16, 0.33, 0.36)]
        run = [(-0.34, low, 0.385)] + front[0] + run + front[1] + [(0.34, low, 0.385)]
        k.path(run, [0.0, r * 0.82] + [r] * (len(run) - 4) + [r * 0.82, 0.0], main if r > 0.1 else light if low > 0.5 else main, 18)
    k.cushion((0, 0.42, 0.07), (0.56, 0.22, 0.6), light, 0.3, 0.52, dark)
    pillow(k, (0, 0.66, -0.12), (0.36, 0.33, 0.17), k.linen[0], lean=0.3, trim=k.linen[1])


def rose_seat(k):
    """2 by 1: a painted settle with rose cushions."""
    wood = k.linen
    for x in (-0.84, 0.84):
        for z, tall in ((-0.34, 1.0), (0.34, 0.68)):
            post(k, x, z, tall - 0.06, wood[2], 0.034)
        box(k, (x, 0.66, 0), (0.09, 0.05, 0.76), wood[0], 0.02)
        for z in (-0.17, 0, 0.17):
            k.rod((x, 0.4, z), (x, 0.65, z), 0.014, wood[2], 10)
    box(k, (0, 0.37, 0), (1.72, 0.08, 0.76), wood[0], 0.025)
    box(k, (0, 0.99, -0.34), (1.7, 0.09, 0.06), wood[0], 0.028)
    box(k, (0, 0.52, -0.34), (1.68, 0.05, 0.05), wood[2], 0.016)
    for i in range(13):
        x = -0.75 + i * 0.125
        k.path([(x, 0.53, -0.34), (x, 0.7, -0.34), (x, 0.76, -0.34), (x, 0.82, -0.34), (x, 0.96, -0.34)], [0.011, 0.012, 0.02, 0.012, 0.011], wood[2], 10)
    for x in (-0.42, 0.42):
        k.cushion((x, 0.47, 0.03), (0.82, 0.17, 0.7), k.plum[2], 0.22, 0.5, k.plum[0])
        pillow(k, (x * 1.3, 0.72, -0.17), (0.4, 0.38, 0.19), k.red[2], lean=0.3, yaw=-x * 0.4, trim=k.linen[0])
        # A rose, wound outward from its heart.
        turned(k, (x * 1.3, 0.73, -0.055), lambda: k.path([(math.cos(i * 0.6) * i * 0.0036, math.sin(i * 0.6) * i * 0.0036, 0.012 - i * 0.0004) for i in range(26)], [0.012] * 26, k.plum[1], 6), -x * 0.4, 0.3)


def chair(k):
    """1 by 1: a ladder-back with a woven seat."""
    for x in (-0.22, 0.22):
        k.path([(x, 0, -0.27), (x, 0.42, -0.24), (x, 0.7, -0.26), (x, 0.98, -0.32)], [0.022, 0.027, 0.024, 0.018], k.timber[0], 14)
        k.blob((x, 1.0, -0.325), (0.027,) * 3, k.timber[0], 2, 0)
        turned_leg(k, x * 1.1, 0.24, 0.45, k.timber[0], 0.026)
        for y in (0.15, 0.28):
            k.rod((x, y, -0.25), (x * 1.1, y, 0.24), 0.012, k.timber[2], 10)
    for y in (0.14, 0.3):
        k.rod((-0.24, y, 0.24), (0.24, y, 0.24), 0.013, k.timber[2], 10)
    for i, y in enumerate((0.58, 0.73, 0.88)):
        z = -0.25 - i * 0.022
        k.path([(-0.22, y, z), (-0.11, y + 0.012, z - 0.022), (0, y + 0.016, z - 0.03), (0.11, y + 0.012, z - 0.022), (0.22, y, z)], [0.02, 0.03, 0.034, 0.03, 0.02], k.timber[2], 12)
    # Rush, wound to the middle from all four sides.
    for n in range(9):
        t = 1 - n / 9
        w, d, y = 0.25 * t, 0.26 * t, 0.435 + 0.018 * (1 - t)
        k.path([(-w, y, -d), (w, y, -d), (w, y, d), (-w, y, d), (-w, y, -d)], [0.017] * 5, k.rattan if n % 3 else k.linen[1], 7)


def stool(k):
    """1 by 1: a turned stool with a round red cushion."""
    for i in range(3):
        a = TAU * i / 3
        foot, head = (math.sin(a) * 0.25, 0, math.cos(a) * 0.25), (math.sin(a) * 0.14, 0.37, math.cos(a) * 0.14)
        k.path([tuple(foot[n] + (head[n] - foot[n]) * t for n in range(3)) for t in (0, 0.3, 0.42, 0.5, 1)], [0.018, 0.029, 0.02, 0.029, 0.026], k.timber[0], 14)
    hoop(k, (0, 0.16, 0), 0.2, 0.2, 0.011, k.timber[2], flat=True)
    k.lathe((0, 0.36, 0), [(0, 0.2), (0.015, 0.24), (0.035, 0.24), (0.045, 0.22)], k.plank[0], 36)
    k.cushion((0, 0.42, 0), (0.44, 0.13, 0.44), k.red[0], 1.0, 0.6, k.red[1])
    k.blob((0, 0.482, 0), (0.018, 0.01, 0.018), k.brass, 2, 0)


def bench(k):
    """2 by 1: an oak bench with a low spindled back and a long pad."""
    for x in (-0.76, 0.76):
        for z in (-0.18, 0.2):
            turned_leg(k, x, z, 0.44, k.timber[0], 0.034)
        k.rod((x, 0.15, -0.18), (x, 0.15, 0.2), 0.015, k.timber[2], 10)
        k.rod((x, 0.46, -0.2), (x, 0.76, -0.25), 0.024, k.timber[0], 12)
    k.rod((-0.76, 0.15, 0.01), (0.76, 0.15, 0.01), 0.016, k.timber[2], 10)
    planks(k, 1.82, 0.5, 0.48, 0.055, k.plank, 3)
    for i in range(12):
        x = -0.64 + i * 0.1164
        k.rod((x, 0.47, -0.2), (x, 0.74, -0.245), 0.011, k.plank[2], 8)
    box(k, (0, 0.77, -0.25), (1.66, 0.07, 0.045), k.timber[0], 0.02)
    k.cushion((0, 0.51, 0.03), (1.62, 0.1, 0.4), k.moss[0], 0.16, 0.45, k.moss[1])


# ---------------------------------------------------------------------------
# Tables. Their tops are left clear to set things on.


def table(k):
    """2 by 1, top at 0.76: a farmhouse table on turned legs."""
    for x in (-0.72, 0.72):
        for z in (-0.31, 0.31):
            turned_leg(k, x, z, 0.7, k.timber[0], 0.042)
        box(k, (x, 0.64, 0), (0.035, 0.11, 0.6), k.timber[1], 0.012)
    for z in (-0.31, 0.31):
        box(k, (0, 0.64, z), (1.42, 0.11, 0.035), k.timber[1], 0.012)
    planks(k, 1.8, 0.84, 0.76, 0.055, k.plank, 5)
    for x in (-0.88, 0.88):
        box(k, (x, 0.7325, 0), (0.07, 0.058, 0.86), k.plank[1], 0.014)


def side_table(k):
    """1 by 1, top at 0.58: a round table on a tripod foot."""
    for i in range(3):
        a = TAU * i / 3 + 0.4
        s, c = math.sin(a), math.cos(a)
        k.path([(s * 0.04, 0.24, c * 0.04), (s * 0.14, 0.17, c * 0.14), (s * 0.23, 0.05, c * 0.23), (s * 0.29, 0.022, c * 0.29)], [0.026, 0.026, 0.02, 0.024], k.timber[0], 12)
    k.lathe((0, 0.14, 0), [(0, 0.02), (0.03, 0.04), (0.08, 0.045), (0.12, 0.028), (0.18, 0.05), (0.24, 0.028), (0.36, 0.024), (0.39, 0.07)], k.timber[0], 22)
    slab(k, 0.37, 0.37, 0.58, 0.045, k.plank[0], edge=0.014)
    hoop(k, (0, 0.578, 0), 0.31, 0.31, 0.005, k.timber[2], flat=True, count=44)


def writing_desk(k):
    """2 by 1, top at 0.79: a leather-topped desk with drawers either side of the knees."""
    for side in (-1, 1):
        x = side * 0.6
        for fx in (x - 0.21, x + 0.21):
            for z in (-0.3, 0.3):
                k.lathe((fx, 0, z), [(0, 0.024), (0.05, 0.036), (0.09, 0.028)], k.timber[1], 14)
        box(k, (x, 0.4, 0), (0.52, 0.64, 0.74), k.timber[0], 0.022)
        for n, (y, h) in enumerate(((0.61, 0.15), (0.43, 0.18), (0.21, 0.23))):
            panel(k, x, y, 0.378, 0.45, h, k.timber[2], k.plank[1], 0.034)
            hoop(k, (x, y - 0.012, 0.405), 0.034, 0.02, 0.006, k.brass, count=18)
    box(k, (0, 0.64, -0.02), (0.72, 0.13, 0.66), k.timber[0], 0.014)
    panel(k, 0, 0.64, 0.33, 0.64, 0.12, k.timber[2], k.plank[1], 0.03)
    knob(k, 0, 0.64, 0.365)
    box(k, (0, 0.755, 0), (1.84, 0.07, 0.84), k.timber[2], 0.028)
    box(k, (0, 0.79, 0.02), (1.56, 0.006, 0.62), k.moss[1], 0.002)
    for z in (-0.3, 0.34):
        box(k, (0, 0.793, z), (1.52, 0.004, 0.008), k.brass, 0.001)
    for x in (-0.76, 0.76):
        box(k, (x, 0.793, 0.02), (0.008, 0.004, 0.64), k.brass, 0.001)


def craft_table(k):
    """2 by 1: the workbench, with its tools on a board."""
    for x in (-0.8, 0.8):
        for z in (-0.34, 0.34):
            box(k, (x, 0.41, z), (0.11, 0.82, 0.11), k.timber[0], 0.025)
        box(k, (x, 0.3, 0), (0.07, 0.09, 0.6), k.timber[1], 0.02)
        box(k, (x * 1.06, 1.2, -0.37), (0.07, 0.98, 0.07), k.timber[0], 0.022)
    planks(k, 1.9, 0.9, 0.905, 0.085, k.plank, 4, 0.018)
    planks(k, 1.66, 0.6, 0.28, 0.04, k.plank, 4)
    panel(k, -0.36, 0.72, 0.4, 0.62, 0.17, k.timber[2], k.plank[1], 0.034)
    panel(k, 0.36, 0.72, 0.4, 0.62, 0.17, k.timber[2], k.plank[1], 0.034)
    for x in (-0.36, 0.36):
        knob(k, x, 0.72, 0.435)
    box(k, (0, 1.38, -0.375), (1.66, 0.6, 0.03), k.plank[1], 0.01)
    for y in (1.07, 1.69):
        box(k, (0, y, -0.365), (1.72, 0.06, 0.06), k.timber[0], 0.02)
    # Hammer, saw, spanners and a mallet, on pegs.
    z = -0.335
    k.rod((-0.66, 1.16, z), (-0.66, 1.5, z), 0.017, k.plank[2], 10)
    k.path([(-0.74, 1.53, z), (-0.69, 1.53, z), (-0.63, 1.53, z), (-0.57, 1.51, z)], [0.024, 0.024, 0.02, 0.008], k.iron, 12)
    k.cloth([[k.at(x, y + (0.0 if n else x * 0.05), z) for x in (-0.44, -0.3, -0.12, 0.02)] for n, y in enumerate((1.36, 1.52))], k.chrome)
    k.path([(-0.46, 1.5, z), (-0.54, 1.49, z), (-0.54, 1.38, z), (-0.46, 1.35, z)], [0.022] * 4, k.timber[2], 10)
    for n, tall in enumerate((0.34, 0.28, 0.22)):
        x = 0.16 + n * 0.09
        k.rod((x, 1.54 - tall, z), (x, 1.54, z), 0.011, k.chrome, 10)
        for y in (1.54, 1.54 - tall):
            hoop(k, (x, y, z), 0.02, 0.02, 0.009, k.chrome, count=14)
    k.rod((0.62, 1.14, z), (0.62, 1.44, z), 0.018, k.plank[2], 10)
    k.rod((0.53, 1.48, z), (0.71, 1.48, z), 0.05, k.timber[0], 20)
    # On the bench: a vice, a plane with its curls, and jars under it.
    box(k, (0.7, 0.935, 0.3), (0.16, 0.06, 0.18), k.iron, 0.02)
    for dz in (-0.05, 0.05):
        box(k, (0.7, 1.0, 0.3 + dz), (0.2, 0.12, 0.05), k.iron, 0.018)
    k.rod((0.7, 0.97, 0.35), (0.7, 0.97, 0.47), 0.014, k.chrome, 10)
    k.rod((0.63, 0.97, 0.46), (0.77, 0.97, 0.46), 0.008, k.chrome, 8)
    box(k, (-0.5, 0.935, 0.12), (0.3, 0.06, 0.09), k.timber[2], 0.02, yaw=0.2)
    k.path([(-0.6, 0.96, 0.14), (-0.6, 1.02, 0.14), (-0.57, 1.04, 0.13)], [0.018, 0.016, 0.018], k.timber[0], 10)
    for n in range(4):
        x, z0 = -0.28 + n * 0.07, 0.2 + (n % 2) * 0.09
        k.path([(x + math.cos(i * 0.9) * 0.018, 0.925 + math.sin(i * 0.9) * 0.016, z0 + i * 0.005) for i in range(9)], [0.005] * 9, k.plank[2], 5)
    for n, mat in enumerate((k.red[0], k.teal[0], k.mustard, k.linen[0])):
        jar(k, -0.6 + n * 0.17, 0.28, 0.08, 0.06, 0.17, mat, k.timber[2])
    box(k, (0.42, 0.37, 0.02), (0.5, 0.17, 0.4), k.timber[2], 0.02)


def kitchen_counter(k):
    """2 by 1, top at 0.95: a painted counter with a butler sink let into it."""
    box(k, (0, 0.05, -0.03), (1.82, 0.1, 0.74), k.timber[1], 0.012)
    box(k, (0, 0.38, -0.03), (1.9, 0.56, 0.78), k.moss[0], 0.02)
    box(k, (-0.44, 0.77, -0.03), (1.02, 0.24, 0.78), k.moss[0], 0.02)
    for x in (-0.71, -0.24):
        panel(k, x, 0.42, 0.365, 0.44, 0.58, k.moss[2], k.moss[0], 0.07)
        knob(k, x + (0.15 if x < -0.5 else -0.15), 0.56, 0.4)
        panel(k, x, 0.79, 0.365, 0.44, 0.13, k.moss[2], k.moss[0], 0.036)
        knob(k, x, 0.79, 0.395)
    panel(k, 0.48, 0.33, 0.365, 0.82, 0.42, k.moss[2], k.moss[0], 0.07)
    knob(k, 0.48, 0.46, 0.4)
    # The top goes round the sink.
    box(k, (-0.44, 0.915, -0.02), (1.08, 0.07, 0.88), k.plank[0], 0.02)
    box(k, (0.94, 0.915, -0.02), (0.08, 0.07, 0.88), k.plank[0], 0.02)
    box(k, (0.5, 0.915, -0.4), (0.84, 0.07, 0.12), k.plank[0], 0.02)
    white = k.linen[2]
    for x in (0.13, 0.87):
        box(k, (x, 0.81, 0.04), (0.06, 0.27, 0.78), white, 0.025)
    for z in (-0.32, 0.4):
        box(k, (0.5, 0.81, z), (0.8, 0.27, 0.06), white, 0.025)
    box(k, (0.5, 0.72, 0.04), (0.74, 0.03, 0.7), white, 0.01)
    k.lathe((0.5, 0.735, 0.04), [(0, 0.035), (0.004, 0.03)], k.chrome, 18)
    k.path([(0.5, 0.95, -0.4), (0.5, 1.2, -0.4), (0.5, 1.26, -0.36), (0.5, 1.27, -0.28), (0.5, 1.24, -0.2), (0.5, 1.18, -0.19)], [0.018, 0.016, 0.016, 0.016, 0.016, 0.019], k.brass, 14)
    for x in (0.38, 0.62):
        k.rod((x, 0.95, -0.4), (x, 1.01, -0.4), 0.014, k.brass, 12)
        for a in (0, math.pi / 2):
            k.rod((x - 0.035 * math.cos(a), 1.015, -0.4 - 0.035 * math.sin(a)), (x + 0.035 * math.cos(a), 1.015, -0.4 + 0.035 * math.sin(a)), 0.008, k.linen[2], 8)


# ---------------------------------------------------------------------------
# Storage.


def shelf(k):
    """1 by 1, 1.8 tall: an open pine shelf of jars, books and a fern."""
    for x in (-0.42, 0.42):
        for z in (-0.2, 0.14):
            box(k, (x, 0.9, z), (0.05, 1.8, 0.05), k.timber[0], 0.018)
        for y in (0.4, 1.0, 1.55):
            k.rod((x, y, -0.19), (x, y, 0.13), 0.011, k.timber[2], 8)
    k.rod((-0.42, 0.14, -0.215), (0.42, 1.78, -0.215), 0.01, k.iron, 8)
    k.rod((0.42, 0.14, -0.215), (-0.42, 1.78, -0.215), 0.01, k.iron, 8)
    levels = (0.14, 0.55, 0.96, 1.37, 1.76)
    for y in levels:
        for n in range(3):
            box(k, (0, y, -0.15 + n * 0.12), (0.88, 0.035, 0.116), k.plank[n], 0.01)
    box(k, (-0.18, 0.27, -0.03), (0.4, 0.22, 0.28), k.rattan, 0.03)
    k.path([(-0.3, 0.38, 0.11), (-0.18, 0.33, 0.125), (-0.06, 0.38, 0.11)], [0.01] * 3, k.timber[2], 8)
    jar(k, 0.22, 0.157, -0.02, 0.1, 0.27, k.red[0])
    books(k, -0.38, 0.18, 0.568, -0.05, 0.27)
    jar(k, 0.29, 0.568, -0.02, 0.07, 0.17, k.teal[0], k.timber[2])
    for x, mat in ((-0.28, k.linen[0]), (-0.08, k.mustard), (0.12, k.linen[0]), (0.31, k.red[2])):
        jar(k, x, 0.978, -0.02, 0.075, 0.2, mat, k.timber[2])
    books(k, 0.0, 0.38, 1.388, -0.05, 0.26)
    k.lathe((-0.22, 1.388, -0.02), [(0, 0.05), (0.03, 0.1), (0.1, 0.12), (0.16, 0.07), (0.24, 0.035), (0.27, 0.05)], k.teal[2], 26)
    potted(k, 0.18, 1.778, -0.02, 0.09, k.red[0], 24, (0.3, 0.45))


def dresser(k):
    """1 by 1, top at 0.9: a bow-fronted chest of drawers."""
    for x in (-0.38, 0.38):
        for z in (-0.24, 0.18):
            k.lathe((x, 0, z), [(0, 0.026), (0.04, 0.045), (0.08, 0.036), (0.11, 0.04)], k.timber[1], 16)
    box(k, (0, 0.48, -0.04), (0.92, 0.76, 0.5), k.timber[0], 0.022)
    for y, h in ((0.24, 0.23), (0.475, 0.2), (0.69, 0.17)):
        for n in range(8):
            x = -0.385 + n * 0.11
            box(k, (x, y, 0.2 + 0.055 * math.cos(x * 2.6)), (0.112, h, 0.05), k.plank[0], 0.004, yaw=0)
        for x in (-0.22, 0.22):
            z = 0.235 + 0.055 * math.cos(x * 2.6)
            k.path([(x - 0.05, y + 0.012, z - 0.01), (x - 0.045, y - 0.012, z + 0.012), (x + 0.045, y - 0.012, z + 0.012), (x + 0.05, y + 0.012, z - 0.01)], [0.008] * 4, k.brass, 8)
    slab(k, 0.49, 0.34, 0.9, 0.045, k.timber[2], 0.35, 0.014)


def wardrobe(k):
    """2 by 1, 2.05 tall: a panelled wardrobe with a drawer under two doors."""
    for x in (-0.82, 0.82):
        for z in (-0.26, 0.24):
            k.lathe((x, 0, z), [(0, 0.035), (0.05, 0.055), (0.1, 0.042), (0.12, 0.05)], k.timber[1], 18)
    box(k, (0, 1.02, -0.03), (1.82, 1.84, 0.6), k.timber[0], 0.026)
    box(k, (0, 0.17, -0.02), (1.9, 0.1, 0.66), k.timber[1], 0.03)
    box(k, (0, 1.97, -0.02), (1.92, 0.09, 0.68), k.timber[2], 0.036)
    box(k, (0, 2.03, -0.03), (1.8, 0.05, 0.6), k.timber[1], 0.02)
    for x in (-0.44, 0.44):
        panel(k, x, 0.37, 0.28, 0.84, 0.25, k.timber[2], k.plank[1], 0.045)
        for dx in (-0.2, 0.2):
            hoop(k, (x + dx, 0.36, 0.31), 0.032, 0.02, 0.006, k.brass, count=16)
        side = math.copysign(1, x)
        box(k, (x, 1.21, 0.275), (0.84, 1.38, 0.03), k.timber[2], 0.012)
        box(k, (x, 0.79, 0.294), (0.64, 0.4, 0.016), k.plank[0], 0.007)
        # A round head to the taller panel.
        box(k, (x, 1.36, 0.294), (0.64, 0.56, 0.016), k.plank[0], 0.007)
        k.path([(x + math.cos(a) * 0.32, 1.6 + math.sin(a) * 0.2, 0.3) for a in (math.pi * n / 18 for n in range(19))], [0.013] * 19, k.timber[1], 8)
        for dx in (-0.32, 0.32):
            k.rod((x + dx, 1.08, 0.3), (x + dx, 1.6, 0.3), 0.013, k.timber[1], 8)
        k.rod((x - 0.32, 1.08, 0.3), (x + 0.32, 1.08, 0.3), 0.013, k.timber[1], 8)
        k.path([(x - side * 0.37, 1.16, 0.29), (x - side * 0.37, 1.18, 0.325), (x - side * 0.37, 1.28, 0.325), (x - side * 0.37, 1.3, 0.29)], [0.009] * 4, k.brass, 8)
    box(k, (0.35, 2.13, -0.04), (0.6, 0.15, 0.38), k.red[1], 0.035)
    for x in (0.2, 0.5):
        box(k, (x, 2.13, -0.04), (0.045, 0.158, 0.39), k.hide[1], 0.01)


def bookshelf(k):
    """2 by 1, 2.0 tall: a full bookcase with a carved head."""
    box(k, (0, 0.06, -0.03), (1.86, 0.12, 0.42), k.timber[1], 0.02)
    for x in (-0.92, 0, 0.92):
        box(k, (x, 1.0, -0.03), (0.055, 1.86, 0.38), k.timber[0], 0.016)
    box(k, (0, 1.0, -0.205), (1.84, 1.84, 0.025), k.timber[1], 0.006)
    box(k, (0, 1.95, -0.02), (1.96, 0.075, 0.46), k.timber[2], 0.032)
    levels = (0.13, 0.58, 1.02, 1.44)
    for y in levels:
        box(k, (0, y, -0.03), (1.82, 0.04, 0.37), k.plank[0], 0.012)
    for row, y in enumerate(levels):
        y += 0.02
        for side in (-1, 1):
            x0, x1 = (-0.88, -0.04) if side < 0 else (0.04, 0.88)
            what = (row * 2 + (side > 0)) % 8
            if what == 3:
                books(k, x0, x0 + 0.46, y, -0.04, 0.32)
                potted(k, x0 + 0.66, y, 0.0, 0.085, k.teal[0], 22, (0.24,))
            elif what == 4:
                k.lathe((x0 + 0.17, y, -0.02), [(0, 0.05), (0.04, 0.1), (0.13, 0.12), (0.2, 0.07), (0.28, 0.045), (0.31, 0.06)], k.red[2], 26)
                books(k, x0 + 0.34, x1, y, -0.04, 0.32)
            elif what == 7:
                books(k, x0, x0 + 0.38, y, -0.04, 0.3)
                for n, mat in enumerate((k.brown, k.mustard, k.teal[1])):
                    box(k, (x0 + 0.6, y + 0.025 + n * 0.048, -0.02), (0.28 - n * 0.02, 0.042, 0.21), mat, 0.008, yaw=n * 0.12)
                k.blob((x0 + 0.6, y + 0.21, -0.02), (0.055,) * 3, k.brass, 3, 0)
            else:
                books(k, x0, x1, y, -0.04, 0.33)


def cabinet(k):
    """1 by 1, top at 1.0: a cupboard with cane in its doors."""
    for x in (-0.38, 0.38):
        for z in (-0.24, 0.2):
            k.rod((x * 1.06, 0, z * 1.1), (x, 0.17, z), 0.02, k.timber[1], 12, 0.034)
    box(k, (0, 0.56, -0.03), (0.92, 0.8, 0.54), k.timber[0], 0.026)
    for x in (-0.215, 0.215):
        panel(k, x, 0.56, 0.245, 0.42, 0.72, k.timber[2], k.rattan, 0.055)
        for n in range(5):
            box(k, (x - 0.12 + n * 0.06, 0.56, 0.258), (0.008, 0.6, 0.006), k.linen[1], 0.001)
        for n in range(9):
            box(k, (x, 0.31 + n * 0.0625, 0.259), (0.3, 0.008, 0.006), k.linen[1], 0.001)
        knob(k, x - math.copysign(0.155, x), 0.6, 0.285, 0.018)
    box(k, (0, 0.98, -0.02), (0.98, 0.045, 0.6), k.timber[2], 0.018)


def chest(k):
    """1 by 1, top at 0.6: a blanket chest, bound in brass."""
    box(k, (0, 0.05, 0), (0.94, 0.1, 0.62), k.timber[1], 0.026)
    for n in range(4):
        box(k, (0, 0.15 + n * 0.095, 0), (0.88, 0.093, 0.56), k.plank[n % 3], 0.014)
    box(k, (0, 0.55, 0), (0.94, 0.1, 0.62), k.timber[0], 0.032)
    for x in (-0.33, 0.33):
        box(k, (x, 0.3, 0), (0.055, 0.42, 0.575), k.timber[1], 0.012)
        box(k, (x, 0.55, 0), (0.06, 0.108, 0.632), k.brass, 0.012)
        for y in (0.16, 0.3, 0.44):
            knob(k, x, y, 0.29, 0.012)
    box(k, (0, 0.48, 0.3), (0.13, 0.13, 0.025), k.brass, 0.012)
    k.rod((0, 0.47, 0.31), (0, 0.47, 0.318), 0.014, k.black, 12)
    for x in (-0.46, 0.46):
        k.path([(x, 0.34, -0.08), (x * 1.06, 0.31, -0.06), (x * 1.06, 0.31, 0.06), (x, 0.34, 0.08)], [0.012] * 4, k.brass, 8)


def tide_chest(k):
    """1 by 1, top at 0.6: a sea chest of drawers in teal and white."""
    feet(k, (-0.34, 0.34), (-0.22, 0.22), 0.11)
    box(k, (0, 0.32, 0), (0.88, 0.44, 0.58), k.teal[0], 0.026)
    for y in (0.215, 0.425):
        panel(k, 0, y, 0.29, 0.8, 0.19, k.linen[2], k.linen[0], 0.034)
        for x in (-0.22, 0.22):
            # Handles of knotted rope.
            k.path([(x - 0.06, y + 0.012, 0.31), (x - 0.05, y - 0.02, 0.34), (x, y - 0.03, 0.347), (x + 0.05, y - 0.02, 0.34), (x + 0.06, y + 0.012, 0.31)], [0.012] * 5, k.rope, 8)
            for dx in (-0.06, 0.06):
                k.blob((x + dx, y + 0.012, 0.316), (0.018,) * 3, k.rope, 2, 0)
    planks(k, 0.94, 0.66, 0.6, 0.05, k.plank, 3)


def coat_rack(k):
    """1 by 1, 1.85 tall: a bentwood stand with a coat, a scarf and a hat."""
    k.path([(0, 0.05, 0), (0, 0.9, 0), (0, 1.8, 0)], [0.032, 0.028, 0.024], k.timber[0], 16)
    k.blob((0, 1.83, 0), (0.04,) * 3, k.timber[0], 3, 0)
    for i in range(4):
        a = TAU * i / 4 + 0.4
        s, c = math.sin(a), math.cos(a)
        k.path([(s * 0.02, 0.42, c * 0.02), (s * 0.08, 0.3, c * 0.08), (s * 0.2, 0.14, c * 0.2), (s * 0.31, 0.02, c * 0.31)], [0.018, 0.018, 0.018, 0.022], k.timber[2], 12)
        k.path([(s * 0.02, 1.5, c * 0.02), (s * 0.1, 1.5, c * 0.1), (s * 0.19, 1.58, c * 0.19), (s * 0.2, 1.7, c * 0.2), (s * 0.27, 1.76, c * 0.27)], [0.016] * 4 + [0.02], k.timber[2], 12)
    hoop(k, (0, 0.24, 0), 0.13, 0.13, 0.012, k.timber[0], flat=True)
    # A coat in soft folds from one hook.
    rows = []
    for y, wide, deep in ((1.6, 0.03, 0.03), (1.54, 0.13, 0.055), (1.4, 0.17, 0.08), (1.1, 0.165, 0.09), (0.75, 0.2, 0.11), (0.62, 0.21, 0.115)):
        rows.append([k.at(0.15 + math.cos(t) * wide * (1 + 0.08 * math.cos(t * 7)), y, 0.17 + math.sin(t) * deep * (1 + 0.16 * math.cos(t * 7))) for t in (-TAU * n / 40 for n in range(41))])
    k.cloth(rows[::-1], k.mustard)
    for x in (0.0, 0.3):
        k.path([(0.15 + (x - 0.15) * 0.6, 1.5, 0.17), (x, 1.34, 0.19), (x + (x - 0.15) * 0.1, 1.0, 0.2)], [0.045, 0.05, 0.045], k.mustard, 14)
    for y in (1.36, 1.18, 1.0):
        k.blob((0.15, y, 0.265), (0.015, 0.015, 0.008), k.brown, 2, 0)
    # A scarf over another, and a hat on the third.
    for dz, foot in ((0.0, 0.86), (0.07, 1.0)):
        k.path([(-0.17, 1.62, -0.03 + dz), (-0.2, 1.4, -0.03 + dz), (-0.19, foot, -0.03 + dz)], [0.028, 0.034, 0.036], k.red[0], 10)
        for y in (foot + 0.06, foot + 0.14):
            k.path([(-0.19, y, -0.03 + dz), (-0.19, y + 0.03, -0.03 + dz)], [0.038, 0.038], k.linen[0], 10)
    k.lathe((0.02, 1.8, -0.0), [(0, 0.19), (0.012, 0.2), (0.02, 0.12), (0.1, 0.105), (0.13, 0.08), (0.12, 0.0)], k.timber[2], 30)
    k.lathe((0.02, 1.82, 0), [(0, 0.124), (0.035, 0.118)], k.red[1], 30)


def log_rack(k):
    """1 by 1: split logs in an iron cradle."""
    for z in (-0.22, 0.22):
        k.path([(-0.44, 0.76, z), (-0.43, 0.3, z), (-0.36, 0.1, z), (0, 0.07, z), (0.36, 0.1, z), (0.43, 0.3, z), (0.44, 0.76, z)], [0.017] * 7, k.iron, 12)
        for x in (-0.44, 0.44):
            k.blob((x, 0.79, z), (0.03,) * 3, k.brass, 2, 0)
        for x in (-0.28, 0.28):
            k.rod((x, 0, z), (x, 0.09, z), 0.017, k.iron, 10)
    for x in (-0.36, 0.36):
        k.rod((x, 0.1, -0.22), (x, 0.1, 0.22), 0.014, k.iron, 10)
    for row, y in enumerate((0.19, 0.345, 0.5, 0.65)):
        count = 4 if row % 2 else 5
        for i in range(count):
            r = 0.075 + ((i * 3 + row) % 3) * 0.006
            x = (i - (count - 1) / 2) * 0.165
            k.rod((x, y, -0.32), (x, y, 0.32), r, k.timber[(i + row) % 3], 14)
            for end, way in ((0.32, 1), (-0.32, -1)):
                k.rod((x, y, end), (x, y, end + way * 0.006), r * 0.84, k.plank[2], 14)
                k.rod((x, y, end + way * 0.006), (x, y, end + way * 0.009), r * 0.45, k.plank[1], 12)


def wall_shelf(k):
    """Hung: two boards on iron brackets, with jars and a trailing pot."""
    for y in (0.0, 0.46):
        box(k, (0, y, 0.15), (0.96, 0.04, 0.28), k.plank[0], 0.014)
        for x in (-0.36, 0.36):
            k.path([(x, y - 0.15, 0.03), (x, y - 0.13, 0.12), (x, y - 0.03, 0.24)], [0.011] * 3, k.iron, 8)
            box(k, (x, y - 0.09, 0.02), (0.035, 0.17, 0.014), k.iron, 0.005)
    for x, mat in ((-0.33, k.red[0]), (-0.13, k.linen[0]), (0.07, k.mustard)):
        jar(k, x, 0.02, 0.15, 0.075, 0.2, mat, k.timber[2])
    k.lathe((0.32, 0.02, 0.15), [(0, 0.05), (0.03, 0.09), (0.09, 0.1), (0.15, 0.055), (0.21, 0.035), (0.23, 0.045)], k.teal[0], 24)
    books(k, -0.42, 0.06, 0.48, 0.14, 0.26, 0.18)
    potted(k, 0.27, 0.48, 0.15, 0.08, k.red[2], 24, (0.34, 0.5))


# ---------------------------------------------------------------------------
# Stoves and the hearth.


def stove(k):
    """1 by 1, to the ceiling: a small black range with a red kettle."""
    for x in (-0.3, 0.3):
        for z in (-0.22, 0.22):
            k.path([(x * 1.1, 0, z * 1.1), (x * 1.05, 0.06, z * 1.05), (x, 0.14, z)], [0.03, 0.02, 0.03], k.iron, 12)
    box(k, (0, 0.45, 0), (0.78, 0.64, 0.58), k.iron, 0.045)
    box(k, (0, 0.785, 0), (0.86, 0.05, 0.66), k.black, 0.02)
    k.path([(-0.43, 0.76, 0.35), (0.43, 0.76, 0.35)], [0.012, 0.012], k.brass, 8)
    for x in (-0.18, 0.18):
        hoop(k, (x, 0.812, 0.08), 0.12, 0.12, 0.007, k.iron, flat=True)
    box(k, (-0.14, 0.44, 0.3), (0.42, 0.34, 0.03), k.black, 0.02)
    box(k, (-0.14, 0.45, 0.318), (0.3, 0.2, 0.012), k.glass, 0.005)
    for n in range(4):
        k.rod((-0.24 + n * 0.066, 0.35, 0.328), (-0.24 + n * 0.066, 0.55, 0.328), 0.007, k.iron, 6)
    hoop(k, (0.03, 0.45, 0.33), 0.016, 0.03, 0.007, k.brass, count=16)
    for y in (0.6, 0.33):
        box(k, (0.24, y, 0.3), (0.22, 0.22, 0.03), k.black, 0.02)
        knob(k, 0.24, y, 0.33)
    k.rod((-0.2, 0.8, -0.18), (-0.2, 1.99, -0.18), 0.075, k.iron, 20)
    for y in (0.83, 1.4, 1.95):
        hoop(k, (-0.2, y, -0.18), 0.078, 0.078, 0.011, k.black, flat=True)
    kitchen["kettle"](k, (0.18, 0.81, 0.08), k.red[0])


def hearth(k):
    """2 by 1, mantel at 1.42: a fieldstone fireplace with an oak beam."""
    rng = k.rng
    box(k, (0, 0.05, 0.02), (1.9, 0.1, 0.92), k.stone[1], 0.03)
    for i in range(6):
        box(k, (-0.76 + i * 0.304, 0.11, 0.36), (0.29, 0.06, 0.2), k.stone[i % 3], 0.025)
    half = 0.42
    for x in (-0.66, 0.66):
        box(k, (x, 0.68, -0.12), (0.42, 1.14, 0.62), k.mortar, 0.01)
    box(k, (0, 1.12, -0.12), (0.96, 0.26, 0.62), k.mortar, 0.01)
    kitchen["firebox"](k, half, 0.88, -0.42, 0.18)
    # Rounded fieldstones, no two alike, up either side and round the ends.
    for side in (-1, 1):
        y = 0.13
        for row in range(6):
            tall = (0.19, 0.17, 0.2, 0.16, 0.19, 0.17)[row]
            split = (0.45, 0.6, 0.38, 0.55, 0.5, 0.42)[row]
            x0 = 0
            for w in (split, 1 - split):
                x = side * (half + 0.02 + (x0 + w / 2) * 0.44)
                box(k, (x, y + tall / 2, 0.17), (w * 0.44 - 0.014, tall - 0.014, 0.13 + rng.uniform(0, 0.03)), k.stone[rng.randrange(3)], 0.05)
                x0 += w
            for n, (z, d) in enumerate(((-0.29, 0.26), (-0.02, 0.25))):
                box(k, (side * 0.87, y + tall / 2, z + (0.03 if row % 2 else 0)), (0.08, tall - 0.014, d), k.stone[(row + n) % 3], 0.036)
            y += tall + 0.003
    # A flat arch, its keystone proud.
    for i in range(7):
        t = i - 3
        box(k, (t * 0.135, 1.1 - abs(t) * 0.008, 0.19), (0.128, 0.25 if t else 0.3, 0.14 if t else 0.17), k.stone[(i * 2) % 3], 0.036, roll=t * 0.07)
    box(k, (0, 1.33, -0.02), (1.96, 0.17, 0.8), k.timber[0], 0.05)
    for x in (-0.6, -0.1, 0.5):
        k.path([(x - 0.2, 1.33, 0.384), (x, 1.336, 0.386), (x + 0.2, 1.328, 0.384)], [0.003, 0.005, 0.003], k.timber[1], 6)
    kitchen["fire"](k, -0.05, 1.05, 0.13)


# ---------------------------------------------------------------------------
# Screens, mirrors and lamps.


def screen(k):
    """2 by 1, 1.8 tall: three folding panels painted with reeds and a low sun."""
    cloths = (k.teal[1], k.orange, k.teal[1])

    def leaf(i):
        for e in (-0.3, 0.3):
            box(k, (e, 0.91, 0), (0.05, 1.8, 0.05), k.timber[0], 0.02)
        for y in (0.12, 0.6, 1.77):
            box(k, (0, y, 0), (0.56, 0.055, 0.042), k.timber[0], 0.016)
        box(k, (0, 0.36, 0), (0.55, 0.44, 0.02), k.plank[0], 0.006)
        box(k, (0, 1.185, 0), (0.55, 1.12, 0.016), k.linen[0], 0.004)
        for face in (-1, 1):
            z = face * 0.01
            for n in range(5):
                x = -0.21 + n * 0.105
                tall = 0.36 + ((n * 3 + i) % 4) * 0.12
                k.path([(x, 0.63, z), (x + 0.02, 0.63 + tall * 0.6, z), (x + 0.05, 0.63 + tall, z)], [0.007, 0.006, 0.003], k.moss[n % 3], 6)
                k.blob((x + 0.05, 0.65 + tall, z), (0.012, 0.045, 0.006), k.brown, 2, 0)
            if i == 1:
                k.rod((0.06, 1.46, z), (0.06, 1.46, z + face * 0.006), 0.13, cloths[1], 30)
            else:
                for n in range(3):
                    k.path([(-0.24, 1.36 + n * 0.09, z), (-0.08, 1.39 + n * 0.09, z), (0.08, 1.36 + n * 0.09, z), (0.24, 1.39 + n * 0.09, z)], [0.008] * 4, cloths[i], 6)

    for i, (x, yaw) in enumerate(((-0.6, 0.38), (0.0, -0.38), (0.6, 0.38))):
        turned(k, (x, 0, 0), lambda i=i: leaf(i), yaw)


def mirror(k):
    """1 by 1, 1.65 tall: an oval glass that tilts between two posts."""
    for x in (-0.36, 0.36):
        k.lathe((x, 0.05, 0), [(0, 0.03), (0.2, 0.028), (0.26, 0.042), (0.32, 0.026), (0.86, 0.022), (0.92, 0.034), (0.98, 0.022), (1.2, 0.02)], k.timber[0], 18)
        k.blob((x, 1.28, 0), (0.034,) * 3, k.timber[0], 3, 0)
        k.path([(x, 0.08, -0.24), (x, 0.045, -0.2), (x, 0.09, 0), (x, 0.045, 0.2), (x, 0.08, 0.24)], [0.024, 0.026, 0.034, 0.026, 0.024], k.timber[2], 14)
        k.rod((x, 0.98, 0), (x * 0.86, 0.98, 0), 0.014, k.brass, 10)
        k.blob((x * 1.09, 0.98, 0), (0.022,) * 3, k.brass, 2, 0)
    k.path([(-0.36, 0.26, 0), (0, 0.24, 0), (0.36, 0.26, 0)], [0.022, 0.026, 0.022], k.timber[2], 12)
    glass = material("Mirror glass", "BFD6D6", 0.12)

    def oval():
        spots = [[k.at(math.cos(a) * 0.29 * r, math.sin(a) * 0.62 * r, z) for a in (TAU * n / 44 for n in range(45))] for r, z in ((0.0, 0.016), (0.6, 0.016), (1.0, 0.014))]
        k.cloth(spots[::-1], glass)
        back = [[k.at(math.cos(a) * 0.3 * r, math.sin(a) * 0.63 * r, -0.016) for a in (TAU * n / 44 for n in range(45))] for r in (0.0, 1.0)]
        k.cloth(back, k.timber[1])
        hoop(k, (0, 0, 0), 0.3, 0.63, 0.032, k.timber[0], sides=12, count=44)

    turned(k, (0, 0.98, 0), oval, 0.0, 0.07)


def lamp(k):
    """1 by 1, 1.5 tall: a brass standard lamp with a pleated shade."""
    k.lathe((0, 0, 0), [(0, 0.19), (0.015, 0.2), (0.03, 0.17), (0.05, 0.05), (0.09, 0.03)], k.brass, 36)
    k.path([(0, 0.06, 0), (0, 0.5, 0), (0, 0.53, 0), (0, 0.56, 0), (0, 1.32, 0)], [0.015, 0.014, 0.028, 0.014, 0.013], k.brass, 14)
    pleats = []
    for y, r in ((1.12, 0.27), (1.2, 0.24), (1.32, 0.19), (1.42, 0.15)):
        pleats.append([k.at(math.cos(a) * r * (1 + (0.035 if n % 2 else 0)), y, math.sin(a) * r * (1 + (0.035 if n % 2 else 0))) for n, a in ((n, -TAU * n / 48) for n in range(49))])
    k.cloth(pleats, k.glass)
    k.cloth([row[::-1] for row in pleats], k.glass)
    hoop(k, (0, 1.12, 0), 0.275, 0.275, 0.012, k.red[0], flat=True, count=40)
    hoop(k, (0, 1.42, 0), 0.155, 0.155, 0.01, k.red[0], flat=True)
    for n in range(24):
        a = TAU * n / 24
        k.rod((math.cos(a) * 0.275, 1.115, math.sin(a) * 0.275), (math.cos(a) * 0.275, 1.06, math.sin(a) * 0.275), 0.007, k.red[1], 6)
    k.rod((0, 1.4, 0), (0, 1.47, 0), 0.008, k.brass, 8)
    k.blob((0, 1.48, 0), (0.02,) * 3, k.brass, 2, 0)
    k.rod((0.09, 1.16, 0.06), (0.09, 0.98, 0.06), 0.003, k.brass, 5)
    k.blob((0.09, 0.97, 0.06), (0.012,) * 3, k.brass, 2, 0)


def table_lamp(k):
    """A glazed gourd with a linen shade."""
    k.lathe((0, 0, 0), [(0, 0.075), (0.015, 0.085), (0.03, 0.06), (0.06, 0.1), (0.11, 0.12), (0.16, 0.1), (0.2, 0.05), (0.23, 0.045), (0.26, 0.022)], k.teal[0], 32)
    k.lathe((0, 0, 0), [(0, 0.09), (0.014, 0.09), (0.018, 0.07)], k.brass, 28)
    k.rod((0, 0.25, 0), (0, 0.32, 0), 0.01, k.brass, 10)
    shade = [[k.at(math.cos(a) * r, y, math.sin(a) * r) for a in (-TAU * n / 36 for n in range(37))] for y, r in ((0.27, 0.19), (0.38, 0.155), (0.48, 0.125))]
    k.cloth(shade, k.glass)
    k.cloth([row[::-1] for row in shade], k.glass)
    for y, r in ((0.27, 0.19), (0.48, 0.125)):
        hoop(k, (0, y, 0), r, r, 0.007, k.linen[1], flat=True, count=36)


def lantern(k):
    """A storm lantern with its bail up."""
    k.lathe((0, 0, 0), [(0, 0.12), (0.015, 0.13), (0.06, 0.13), (0.085, 0.08), (0.1, 0.075)], k.red[1], 30)
    k.lathe((0, 0.1, 0), [(0, 0.06), (0.05, 0.09), (0.11, 0.095), (0.17, 0.07), (0.21, 0.055)], k.glass, 28)
    k.lathe((0, 0.31, 0), [(0, 0.07), (0.02, 0.1), (0.035, 0.1), (0.07, 0.05), (0.1, 0.045), (0.11, 0.06), (0.125, 0.03)], k.red[1], 28)
    for x in (-0.115, 0.115):
        k.path([(x, 0.05, 0), (x * 1.12, 0.18, 0), (x, 0.33, 0)], [0.009] * 3, k.iron, 8)
    for y in (0.17, 0.25):
        hoop(k, (0, y, 0), 0.1, 0.1, 0.005, k.iron, flat=True)
    k.path([(math.cos(a) * 0.12, 0.34 + math.sin(a) * 0.2, 0) for a in (math.pi * n / 14 for n in range(15))], [0.006] * 15, k.iron, 6)
    k.blob((0.09, 0.075, 0.1), (0.016,) * 3, k.brass, 2, 0)


# ---------------------------------------------------------------------------
# Plants.


def plant(k):
    """1 by 1: a rubber plant in a terracotta pot."""
    k.lathe((0, 0, 0), [(0, 0.17), (0.02, 0.18), (0.28, 0.25), (0.29, 0.28), (0.36, 0.285), (0.37, 0.26)], k.red[0], 34)
    k.lathe((0, 0.31, 0), [(0, 0.25), (0.02, 0.0)], k.brown, 24)
    for n in range(5):
        a = n * 2.4
        far = 0.05 + n * 0.022
        top = 1.18 - n * 0.09
        run = [(math.sin(a) * far * t * 1.6, 0.31 + (top - 0.31) * t, math.cos(a) * far * t * 1.6) for t in (0, 0.35, 0.7, 1)]
        k.path(run, [0.016, 0.013, 0.01, 0.006], k.timber[1], 8)
        for i in range(8):
            t = 0.22 + i * 0.1
            b = a + i * 2.4
            x, y, z = (run[0][d] + (run[3][d] - run[0][d]) * t for d in range(3))
            k.leaf_at((x + math.sin(b) * 0.04, y, z + math.cos(b) * 0.04), (math.sin(b), 0.75, math.cos(b)), 0.2, k.ivy)


def frond(k, base, way, long, rise, droop, wide, mat, leaflets=9):
    """An arching stem with leaflets either side of it."""
    s, c = math.sin(way), math.cos(way)
    run = []
    for i in range(leaflets + 1):
        t = i / leaflets
        run.append((base[0] + s * long * t, base[1] + rise * math.sin(t * 2.1) - droop * t * t, base[2] + c * long * t))
    k.path(run, [0.008 * (1.25 - i / leaflets) for i in range(leaflets + 1)], k.ivy[2], 5)
    for i in range(1, leaflets + 1):
        t = i / leaflets
        x, y, z = run[i]
        size = wide * math.sin(math.pi * (0.16 + t * 0.78))
        for side in (-1, 1):
            tip = (x + (c * side + s * 0.55) * size, y - size * 0.35, z + (-s * side + c * 0.55) * size)
            half = long / leaflets * 0.42
            a, b = (x - s * half, y + 0.004, z - c * half), (x + s * half, y + 0.004, z + c * half)
            face = [k.at(*a), k.at(*tip), k.at(*b)]
            k.c.face(face if side > 0 else face[::-1], mat)


def fern(k):
    """A maidenhair in a glazed bowl."""
    k.lathe((0, 0, 0), [(0, 0.09), (0.015, 0.1), (0.08, 0.15), (0.15, 0.165), (0.17, 0.155)], k.teal[2], 30)
    k.lathe((0, 0.14, 0), [(0, 0.15), (0.015, 0.0)], k.brown, 22)
    for i in range(26):
        ring = i % 3
        frond(k, (0, 0.15, 0), i * 2.4, 0.24 + ring * 0.05, 0.24 - ring * 0.06, 0.12 + ring * 0.05, 0.075, k.ivy[i % 3], 9)


def palm(k):
    """1 by 1, 1.7 tall: a parlour palm in a ribbed pot."""
    pot = [[k.at(math.cos(a) * r * (1 + (0.03 if n % 2 else 0)), y, math.sin(a) * r * (1 + (0.03 if n % 2 else 0))) for n, a in ((n, -TAU * n / 40) for n in range(41))] for y, r in ((0, 0.18), (0.04, 0.2), (0.34, 0.25), (0.38, 0.27), (0.42, 0.27), (0.42, 0.24))]
    k.cloth(pot, k.teal[0])
    k.lathe((0, 0.37, 0), [(0, 0.24), (0.02, 0.0)], k.brown, 24)
    for n, (x, z, top) in enumerate(((0, 0, 1.36), (0.07, 0.05, 1.08), (-0.06, 0.06, 0.92))):
        k.path([(x * 0.5, 0.38, z * 0.5), (x, 0.38 + (top - 0.38) * 0.5, z), (x * 1.3, top, z * 1.3)], [0.034, 0.026, 0.02], k.timber[2], 12)
        for i in range(8 if n == 0 else 6):
            frond(k, (x * 1.3, top, z * 1.3), i * 2.4 + n, 0.4 + (i % 3) * 0.05, 0.3 - (i % 3) * 0.08, 0.26, 0.15, k.ivy[(i + n) % 3], 11)


def herb_steps(k):
    """1 by 1: herbs in clay on two stepped shelves."""
    for x in (-0.42, 0.42):
        box(k, (x, 0.13, 0.21), (0.045, 0.26, 0.36), k.timber[0], 0.018)
        box(k, (x, 0.345, -0.2), (0.045, 0.69, 0.36), k.timber[0], 0.018)
    for z, h in ((0.21, 0.26), (-0.2, 0.69)):
        for n in range(3):
            box(k, (0, h, z - 0.13 + n * 0.13), (0.93, 0.04, 0.125), k.plank[n], 0.012)
        for i, x in enumerate((-0.3, 0.0, 0.3)):
            k.lathe((x, h + 0.02, z), [(0, 0.075), (0.13, 0.105), (0.135, 0.12), (0.17, 0.12), (0.175, 0.1)], k.red[(i + (h > 0.5)) % 3], 24)
            kind = (i + (3 if h > 0.5 else 0)) % 3
            for n in range(24):
                a, r = n * 2.4, 0.02 + (n % 6) * 0.017
                tall = 0.1 + (5 - n % 6) * 0.028
                at = (x + math.sin(a) * r, h + 0.18 + tall, z + math.cos(a) * r)
                if kind == 1:
                    k.rod((x + math.sin(a) * r * 0.5, h + 0.18, z + math.cos(a) * r * 0.5), (x + math.sin(a) * r * 1.5, h + 0.26 + tall, z + math.cos(a) * r * 1.5), 0.006, k.moss[n % 3], 5)
                    if n % 4 == 0:
                        k.blob((x + math.sin(a) * r * 1.5, h + 0.28 + tall, z + math.cos(a) * r * 1.5), (0.016, 0.024, 0.016), k.plum[2], 1, 0.1)
                else:
                    k.leaf_at(at, (math.sin(a), 0.9, math.cos(a)), 0.075 if kind else 0.1, k.ivy if kind else k.moss)


def bell_jar(k):
    """Dried roses under glass."""
    k.lathe((0, 0, 0), [(0, 0.18), (0.015, 0.19), (0.04, 0.19), (0.05, 0.17)], k.timber[0], 34)
    glass = material("Bell glass", "CFE3DE", 0.08)
    glass.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.2
    glass.surface_render_method = "BLENDED"
    k.lathe((0, 0.05, 0), [(0, 0.155), (0.02, 0.15), (0.26, 0.15), (0.35, 0.12), (0.4, 0.06), (0.415, 0.0)], glass, 34)
    k.blob((0, 0.485, 0), (0.026,) * 3, k.brass, 2, 0)
    for n, (x, z, tall, mat) in enumerate(((0, 0, 0.36, k.red[0]), (0.06, 0.03, 0.27, k.plum[2]), (-0.05, 0.05, 0.29, k.red[2]), (-0.02, -0.06, 0.24, k.plum[0]))):
        k.path([(x * 0.3, 0.05, z * 0.3), (x * 0.8, tall * 0.6, z * 0.8), (x, tall, z)], [0.006] * 3, k.moss[1], 6)
        for i in range(3):
            k.leaf_at((x * 0.7, tall * (0.4 + i * 0.16), z * 0.7), (math.sin(i * 2.4 + n), 0.7, math.cos(i * 2.4 + n)), 0.05, k.ivy)
        for i in range(9):
            a, r = i * 2.4, 0.006 + i * 0.0026
            k.blob((x + math.sin(a) * r, tall + 0.028 - i * 0.002, z + math.cos(a) * r), (0.017, 0.024, 0.017), mat, 1, 0.05)


# ---------------------------------------------------------------------------
# Rugs and things for the wall.


def tassels(k, x0, x1, z, way, mat, count, along_x=True, long=0.07):
    for i in range(count):
        u = x0 + (x1 - x0) * (i + 0.5) / count
        a, b = ((u, 0.008, z), (u, 0.005, z + way * long)) if along_x else ((z, 0.008, u), (z + way * long, 0.005, u))
        k.rod(a, b, 0.007, mat, 5, 0.012)


def woven(k, wide, deep, cell, paint_at, thick=0.014):
    """A flat rug of square stitches, joined where neighbours match."""
    cols, rows = round(wide / cell), round(deep / cell)
    box(k, (0, thick / 2, 0), (wide + 0.03, thick, deep + 0.03), k.linen[1], 0.005)
    y = thick + 0.002
    for r in range(rows):
        z0, z1, start = -deep / 2 + r * cell, -deep / 2 + (r + 1) * cell, 0
        while start < cols:
            mat, end = paint_at(start, r, cols, rows), start
            while end < cols and paint_at(end, r, cols, rows) is mat:
                end += 1
            x0, x1 = -wide / 2 + start * cell, -wide / 2 + end * cell
            k.c.face([k.at(x0, y, z1), k.at(x1, y, z1), k.at(x1, y, z0), k.at(x0, y, z0)], mat)
            start = end


def rug(k):
    """2 by 2: stepped diamonds in teal and terracotta."""
    rings = (k.red[0], k.linen[0], k.red[1], k.mustard, k.linen[0], k.teal[0], k.teal[0], k.linen[0], k.teal[1], k.teal[1])

    def at(c, r, cols, rows):
        edge = min(c, r, cols - 1 - c, rows - 1 - r)
        if edge < 2:
            return k.teal[1] if edge == 0 else k.linen[0]
        far = int(abs(c - (cols - 1) / 2) + abs(r - (rows - 1) / 2)) // 3
        return rings[far % len(rings)]

    woven(k, 1.82, 1.74, 0.0455, at)
    for way in (-1, 1):
        tassels(k, -0.9, 0.9, way * 0.88, way, k.linen[0], 40)


def runner(k):
    """3 by 1: a hall runner of linked lozenges."""
    def at(c, r, cols, rows):
        edge = min(c, r, cols - 1 - c, rows - 1 - r)
        if edge < 2:
            return k.red[1] if edge == 0 else k.linen[0]
        far = abs((c - 2) % 14 - 6.5) + abs(r - (rows - 1) / 2)
        return k.linen[0] if far < 2 else k.teal[0] if far < 4.6 else k.mustard if far < 5.6 else k.red[0]

    woven(k, 2.76, 0.8, 0.046, at)
    for way in (-1, 1):
        tassels(k, -0.4, 0.4, way * 1.39, way, k.linen[0], 18, False)


def round_rug(k):
    """2 by 2: a braided round rug, wound from the middle."""
    colors = (k.red[0], k.linen[0], k.teal[0], k.mustard, k.linen[1], k.teal[1], k.red[2], k.linen[0], k.brown, k.teal[2])
    rings = 21
    for n in range(rings):
        r = 0.024 + n * 0.0425
        count = max(10, int(r * 60))
        k.path([(math.cos(a) * r, 0.011 + 0.004 * math.sin(i * 2.2), math.sin(a) * r) for i, a in ((i, TAU * i / count) for i in range(count + 1))], [0.0225] * (count + 1), colors[(n // 2) % len(colors)], 7)
    k.lathe((0, 0, 0), [(0, 0.88), (0.006, 0.88), (0.007, 0.0)], k.linen[1], 40)


def shore_rug(k):
    """2 by 1: wavy bands, sand to deep water."""
    bands = (k.linen[0], k.linen[1], k.linen[0], k.teal[2], k.linen[0], k.teal[2], k.teal[0], k.linen[0], k.teal[0], k.teal[1], k.teal[1])

    def at(c, r, cols, rows):
        return bands[min(len(bands) - 1, max(0, int((r + 1.6 * math.sin(c * 0.42)) / rows * len(bands))))]

    woven(k, 1.8, 0.84, 0.0382, at)
    for way in (-1, 1):
        tassels(k, -0.42, 0.42, way * 0.91, way, k.linen[0], 20, False)


def pine_weave(k):
    """Hung: a weave of pines under a moon, on a brass rod."""
    art = (
        "aaaaaaaaaaaaaaaaaaaa", "aaaaaaaaaaaaammmaaaa", "aaaaagaaaaaammmmmaaa", "aaaagggaaaaammmmmaaa",
        "aaaagggaaaaaammmaaaa", "aaagggggaaaaaagaaaaa", "aaaagggaaaaaagggaaaa", "aaagggggaaaaagggaaaa",
        "aagggggggaaagggggaaa", "aaagggggaaaaagggaaaa", "aagggggggaaagggggaaa", "agggggggggagggggggaa",
        "aaaagtgaaaagggggggga", "rrrrrtrrrrrrrrtrrrrr", "rrrrrtrrrrrrrrtrrrrr", "cccccccccccccccccccc",
        "rcrcrcrcrcrcrcrcrcrc", "cccccccccccccccccccc", "rrrrrrrrrrrrrrrrrrrr", "oooooooooooooooooooo",
    )
    paints = {"a": k.linen[0], "m": k.mustard, "g": k.moss[1], "t": k.timber[0], "r": k.red[0], "c": k.linen[2], "o": k.orange}
    k.rod((-0.42, 0.5, 0.05), (0.42, 0.5, 0.05), 0.016, k.brass, 14)
    for x in (-0.43, 0.43):
        k.blob((x, 0.5, 0.05), (0.03,) * 3, k.brass, 2, 0)
    box(k, (0, 0.05, 0.04), (0.74, 0.88, 0.018), k.linen[1], 0.006)
    lounge["retro"]["picture"](k, (0, 0.11, 0.0505), 0.72, art, paints)
    for i in range(24):
        x = -0.345 + i * 0.03
        k.path([(x, -0.38, 0.045), (x, -0.44, 0.045), (x, -0.5 - 0.03 * (i % 2), 0.045)], [0.009, 0.007, 0.011], k.linen[0], 6)


def ships_wheel(k):
    """Hung: an old wheel in walnut and brass."""
    hoop(k, (0, 0, 0.07), 0.28, 0.28, 0.036, k.timber[0], sides=14, count=44)
    for r in (0.25, 0.31):
        hoop(k, (0, 0, 0.1), r, r, 0.006, k.brass, count=44)
    for i in range(8):
        a = TAU * i / 8
        c, s = math.cos(a), math.sin(a)
        run = [(c * r, s * r, 0.07) for r in (0.05, 0.1, 0.13, 0.16, 0.24, 0.31, 0.35, 0.39, 0.43, 0.45)]
        k.path(run, [0.016, 0.022, 0.014, 0.022, 0.015, 0.02, 0.014, 0.022, 0.016, 0.008], k.plank[1], 12)
    k.rod((0, 0, 0.02), (0, 0, 0.11), 0.075, k.timber[2], 30)
    k.rod((0, 0, 0.11), (0, 0, 0.12), 0.055, k.brass, 28)
    k.blob((0, 0, 0.125), (0.025, 0.025, 0.016), k.brass, 2, 0)


def wreath(k):
    """Hung: eucalyptus and berries wound on a ring."""
    hoop(k, (0, 0, 0.05), 0.27, 0.27, 0.025, k.timber[2], count=36)
    for i in range(120):
        a = TAU * i / 120
        ring = (-0.055, 0.0, 0.055)[i % 3]
        r = 0.27 + ring
        k.leaf_at((math.cos(a) * r, math.sin(a) * r, 0.07 + 0.02 * (ring == 0)), (math.cos(a) * ring * 12, math.sin(a) * ring * 12 + 0.15, 1), 0.1, k.moss if i % 4 == 0 else k.ivy)
    for i in range(15):
        a = i * 2.4 * 7
        r = 0.27 + 0.03 * math.sin(i * 2)
        for n in range(3):
            k.blob((math.cos(a) * r + math.cos(n * 2.1) * 0.017, math.sin(a) * r + math.sin(n * 2.1) * 0.017, 0.115), (0.016,) * 3, k.red[1], 2, 0)
    for way in (-1, 1):
        k.path([(0, -0.27, 0.12), (way * 0.07, -0.21, 0.13), (way * 0.12, -0.25, 0.125), (way * 0.07, -0.29, 0.125), (0, -0.27, 0.12)], [0.012, 0.02, 0.02, 0.02, 0.012], k.red[0], 8)
        k.path([(0, -0.27, 0.12), (way * 0.04, -0.36, 0.115), (way * 0.07, -0.45, 0.1)], [0.014, 0.02, 0.022], k.red[0], 8)
    k.blob((0, -0.27, 0.135), (0.026,) * 3, k.red[1], 2, 0)


def model_boat(k):
    """A small sloop on a stand."""
    for x in (-0.13, 0.13):
        box(k, (x, 0.03, 0), (0.03, 0.06, 0.13), k.timber[1], 0.01)
    k.rod((-0.13, 0.02, 0), (0.13, 0.02, 0), 0.01, k.timber[1], 8)
    rows = []
    for y, grow in ((0.055, 0.12), (0.075, 0.55), (0.1, 0.84), (0.135, 1.0), (0.15, 1.03)):
        row = []
        for n in range(33):
            a = -TAU * n / 32
            c, s = math.cos(a), math.sin(a)
            row.append(k.at(c * 0.3 * (0.6 + 0.4 * grow), y + 0.025 * c * c * (c > 0), math.copysign(abs(s) ** 1.3, s) * 0.095 * grow))
        rows.append(row)
    k.cloth(rows[:4], k.teal[0])
    k.cloth(rows[3:], k.linen[2])
    k.cloth([rows[4], [k.at(0, 0.145, 0)] * 33], k.plank[0])
    box(k, (-0.09, 0.165, 0), (0.12, 0.045, 0.075), k.timber[2], 0.016)
    k.rod((0.02, 0.14, 0), (0.02, 0.66, 0), 0.008, k.timber[0], 10)
    k.rod((0.02, 0.22, 0), (-0.25, 0.2, 0.0), 0.006, k.timber[0], 8)
    k.rod((0.28, 0.17, 0), (0.36, 0.19, 0), 0.007, k.timber[0], 8)

    def sail(a, b, c, belly, mat):
        n = 7
        for face in (1, -1):
            grid = []
            for i in range(n + 1):
                t = i / n
                p, q = [a[d] + (c[d] - a[d]) * t for d in range(3)], [b[d] + (c[d] - b[d]) * t for d in range(3)]
                line = [k.at(*(p[d] + (q[d] - p[d]) * j / n + (belly * math.sin(math.pi * j / n) * math.sin(math.pi * min(1, t + 0.12)) if d == 2 else 0) for d in range(3))) for j in range(n + 1)]
                grid.append(line if face > 0 else line[::-1])
            k.cloth(grid, mat)

    sail((-0.24, 0.215, 0), (0.01, 0.23, 0), (0.012, 0.64, 0), 0.045, k.linen[2])
    sail((0.04, 0.2, 0), (0.34, 0.195, 0), (0.03, 0.56, 0), 0.04, k.red[0])
    k.path([(0.02, 0.655, 0), (-0.03, 0.665, 0.01), (-0.08, 0.65, 0)], [0.008, 0.012, 0.004], k.red[0], 6)


PIECES = (
    bed, lodge_bed, sofa, armchair, rose_seat, chair, stool, bench,
    table, side_table, writing_desk, craft_table, kitchen_counter,
    shelf, dresser, wardrobe, bookshelf, cabinet, chest, tide_chest, coat_rack, log_rack, wall_shelf,
    stove, hearth, screen, mirror, lamp, table_lamp, lantern,
    plant, fern, palm, herb_steps, bell_jar,
    rug, runner, round_rug, shore_rug, pine_weave, ships_wheel, wreath, model_boat,
)


def painted(build):
    def run(k):
        lounge["paint"](k)
        kitchen["paint"](k)
        den["paint"](k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 601)
