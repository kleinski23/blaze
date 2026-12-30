"""A retro kitchen and classic fireplaces for the farmhouse, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-kitchen.py -- [name ...]

Written to `assets/farm/home` with the paints and by the rules of `scripts/model-retro.py`.
Counters are a full tile wide and 0.95 m tall, so that a row of them joins into one worktop.
"""
import math
import runpy
from pathlib import Path

lounge = runpy.run_path(str(Path(__file__).with_name("model-lounge.py")))
box, turned, splayed, disc, trail, export, material, glow, books = (
    lounge[n] for n in ("box", "turned", "splayed", "disc", "trail", "export", "material", "glow", "books"))
TAU = math.tau
TOP = 0.95


def paint(k):
    """Paints only these pieces use."""
    k.enamel = material("Cream enamel", "F0E4CB", 0.35)
    k.cherry = material("Cherry enamel", "B4422F", 0.35)
    k.steel = material("Steel rim", "BFC4C4", 0.3)
    k.copper = material("Copper", "B8683C", 0.35)
    k.pane = material("Cupboard glass", "B9CFCC", 0.2)
    k.brick = [material(f"Hearth brick {i}", c, 0.9) for i, c in enumerate(("A3553C", "B46247", "8F4733", "BE7353", "9A4E3A"))]
    k.mortar = material("Mortar", "CBB89C", 0.95)
    k.marble = [material(f"Marble {i}", c, 0.5) for i, c in enumerate(("EEE8DC", "E0D8C9", "F6F2E9"))]
    k.soot = material("Soot", "2C2624", 0.95)
    k.flame = [glow("Flame", "FF9A3C", 2.6), glow("Flame heart", "FFD27A", 3.2)]
    k.ember = glow("Ember", "E8502A", 1.8)


def hoop(k, at, rx, ry, thick, mat, flat=False, sides=8, start=0.0, end=TAU, count=24):
    """A ring about `at`, facing +Z, or lying down if `flat`."""
    x, y, z = at
    k.path([(x + math.cos(a) * rx, y, z + math.sin(a) * ry) if flat else (x + math.cos(a) * rx, y + math.sin(a) * ry, z)
            for a in (start + (end - start) * i / count for i in range(count + 1))], [thick] * (count + 1), mat, sides)


def door(k, x, y, w, h, z, mat, trim, knob=0.0, metal=None):
    """A framed panel door facing +Z, with a cup knob at `knob` across it."""
    box(k, (x, y, z), (w, h, 0.03), mat, 0.012)
    for side in (-1, 1):
        box(k, (x + side * (w / 2 - 0.03), y, z + 0.016), (0.055, h - 0.008, 0.02), trim, 0.01)
        box(k, (x, y + side * (h / 2 - 0.03), z + 0.014), (w - 0.114, 0.055, 0.02), trim, 0.01)
    if knob:
        k.blob((x + knob, y + h * 0.18, z + 0.042), (0.02,) * 3, metal or k.brass, 2, 0)


def cup_pull(k, x, y, z, metal=None):
    k.path([(x - 0.05, y, z), (x - 0.035, y + 0.006, z + 0.024), (x + 0.035, y + 0.006, z + 0.024), (x + 0.05, y, z)], [0.01] * 4, metal or k.brass, 7)


def carcase(k, mat, wide=1.0):
    """The body of a base unit, its toe kick and its oak worktop."""
    box(k, (0, 0.05, -0.04), (wide - 0.02, 0.1, 0.6), k.timber[1], 0.006)
    box(k, (0, 0.49, -0.03), (wide - 0.006, 0.8, 0.66), mat, 0.014)
    box(k, (0, TOP - 0.03, 0), (wide, 0.06, 0.78), k.plank[2], 0.018)


# ---------------------------------------------------------------------------
# Along the wall.


def drawer_counter(k):
    """1 by 1, top at 0.95: three drawers and a door in teal."""
    carcase(k, k.teal[1])
    door(k, -0.24, 0.48, 0.44, 0.7, 0.312, k.teal[0], k.teal[2], 0.15)
    for i in range(3):
        y = 0.73 - i * 0.235
        box(k, (0.24, y, 0.312), (0.44, 0.21, 0.035), k.teal[0], 0.014)
        cup_pull(k, 0.24, y, 0.33)


def farm_sink(k):
    """1 by 1: a deep white sink in a teal cabinet, under a swan-necked tap."""
    box(k, (0, 0.05, -0.04), (0.98, 0.1, 0.6), k.timber[1], 0.006)
    box(k, (0, 0.33, -0.03), (0.994, 0.48, 0.66), k.teal[1], 0.014)
    for x in (-0.235, 0.235):
        door(k, x, 0.33, 0.44, 0.42, 0.312, k.teal[0], k.teal[2], 0.15 * math.copysign(1, -x))
    for x in (-0.46, 0.46):
        box(k, (x, 0.75, -0.03), (0.075, 0.4, 0.66), k.teal[1], 0.014)
        box(k, (x, TOP - 0.03, 0), (0.08, 0.06, 0.78), k.plank[2], 0.014)
    box(k, (0, 0.75, -0.33), (0.86, 0.4, 0.06), k.teal[1], 0.01)
    box(k, (0, TOP - 0.03, -0.31), (0.86, 0.06, 0.16), k.plank[2], 0.014)
    # The basin: four walls about its water.
    box(k, (0, 0.76, 0.37), (0.84, 0.36, 0.07), k.enamel, 0.03)
    box(k, (0, 0.76, -0.205), (0.84, 0.36, 0.06), k.enamel, 0.025)
    for x in (-0.39, 0.39):
        box(k, (x, 0.76, 0.08), (0.06, 0.36, 0.6), k.enamel, 0.025)
    box(k, (0, 0.62, 0.08), (0.76, 0.06, 0.54), k.linen[1], 0.01)
    box(k, (0, 0.8, 0.08), (0.74, 0.012, 0.53), k.pane, 0.002)
    k.lathe((0, TOP, -0.3), [(0, 0.045), (0.02, 0.04), (0.04, 0.02)], k.brass, 18)
    k.path([(0, 0.96, -0.3), (0, 1.16, -0.3), (0, 1.27, -0.25), (0, 1.28, -0.15), (0, 1.2, -0.09), (0, 1.14, -0.085)], [0.019, 0.018, 0.018, 0.018, 0.018, 0.021], k.brass, 12)
    for x in (-0.13, 0.13):
        k.lathe((x, TOP, -0.3), [(0, 0.032), (0.04, 0.02), (0.07, 0.022)], k.brass, 14)
        for turn_ in (0, math.pi / 2):
            k.rod((x - math.cos(turn_) * 0.04, 1.035, -0.3 - math.sin(turn_) * 0.04), (x + math.cos(turn_) * 0.04, 1.035, -0.3 + math.sin(turn_) * 0.04), 0.0105, k.brass, 8)
    # A cloth over the front, and a plate or two drying.
    k.cloth([[k.at(0.18 + j * 0.036, y, z + 0.004 * math.sin(j * 1.8)) for j in range(6)] for y, z in ((0.9, 0.325), (0.95, 0.345), (0.952, 0.385), (0.9, 0.413), (0.76, 0.416), (0.64, 0.418))],
            lambda i, j: k.red[0] if i == 4 else k.linen[2])
    k.lathe((-0.35, TOP, -0.3), [(0, 0.03), (0.09, 0.034), (0.12, 0.015), (0.16, 0.012)], k.moss[2], 16)


def enamel_stove(k):
    """1 by 1, 1.2 tall: a cream enamel range with its oven lit."""
    for x in (-0.38, 0.38):
        for z in (-0.28, 0.24):
            k.lathe((x, 0, z), [(0, 0.028), (0.03, 0.04), (0.11, 0.03)], k.steel, 12)
    box(k, (0, 0.5, -0.03), (0.92, 0.8, 0.68), k.enamel, 0.06)
    box(k, (0, 0.46, 0.315), (0.76, 0.5, 0.05), k.enamel, 0.035)
    box(k, (0, 0.45, 0.338), (0.54, 0.28, 0.02), k.black, 0.03)
    box(k, (0, 0.45, 0.346), (0.48, 0.22, 0.014), glow("Oven glow", "F09A45", 1.3), 0.02)
    for y in (0.41, 0.48):
        k.rod((-0.23, y, 0.357), (0.23, y, 0.357), 0.0055, k.black, 6)
    k.rod((-0.3, 0.67, 0.39), (0.3, 0.67, 0.39), 0.018, k.brass, 12)
    for x in (-0.26, 0.26):
        k.rod((x, 0.67, 0.34), (x, 0.67, 0.39), 0.012, k.brass, 8)
    box(k, (0, 0.145, 0.315), (0.76, 0.1, 0.04), k.enamel, 0.025)
    for i in range(5):
        x = -0.32 + i * 0.16
        k.rod((x, 0.81, 0.31), (x, 0.81, 0.36), 0.038 if i != 2 else 0.05, k.cherry if i != 2 else k.linen[2], 20)
        box(k, (x, 0.822, 0.362), (0.01, 0.045, 0.012), k.linen[2] if i != 2 else k.black, 0.003)
    box(k, (0, 0.91, -0.03), (0.94, 0.05, 0.7), k.steel, 0.02)
    for x in (-0.22, 0.22):
        for z in (-0.17, 0.14):
            k.lathe((x, 0.93, z), [(0, 0.11), (0.012, 0.115), (0.02, 0.09)], k.black, 24)
            hoop(k, (x, 0.958, z), 0.075, 0.075, 0.01, k.iron, flat=True, sides=6)
            for a in (0, math.pi / 2):
                k.rod((x - math.cos(a) * 0.115, 0.962, z - math.sin(a) * 0.115), (x + math.cos(a) * 0.115, 0.962, z + math.sin(a) * 0.115), 0.008, k.iron, 6)
    box(k, (0, 1.07, -0.34), (0.92, 0.3, 0.07), k.enamel, 0.03)
    disc(k, (0, 1.1, -0.31), 0.075, k.linen[2], 0.02, 28)
    hoop(k, (0, 1.1, -0.29), 0.075, 0.075, 0.009, k.steel)
    k.rod((0, 1.1, -0.286), (0, 1.145, -0.286), 0.005, k.black, 5)
    k.rod((0, 1.1, -0.286), (0.032, 1.085, -0.286), 0.005, k.black, 5)
    # A pot of soup, and the kettle.
    k.lathe((-0.22, 0.965, 0.14), [(0, 0.1), (0.02, 0.115), (0.12, 0.118), (0.125, 0.125), (0.135, 0.1), (0.155, 0.02)], k.cherry, 28)
    k.blob((-0.22, 1.135, 0.14), (0.022, 0.02, 0.022), k.brass, 2, 0)
    for x in (-0.355, -0.085):
        k.path([(x, 1.055, 0.1), (x + math.copysign(0.03, x + 0.22), 1.06, 0.14), (x, 1.055, 0.18)], [0.011] * 3, k.cherry, 7)
    kettle(k, (0.22, 0.965, -0.15), k.teal[2])


def kettle(k, at, mat):
    x, y, z = at
    k.lathe(at, [(0, 0.085), (0.02, 0.105), (0.07, 0.1), (0.12, 0.065), (0.13, 0.05), (0.145, 0.015)], mat, 26)
    k.blob((x, y + 0.155, z), (0.017,) * 3, k.timber[0], 2, 0)
    k.path([(x + 0.07, y + 0.06, z), (x + 0.13, y + 0.09, z), (x + 0.155, y + 0.13, z)], [0.024, 0.017, 0.012], mat, 10)
    k.path([(x - 0.08, y + 0.1, z), (x - 0.07, y + 0.19, z), (x, y + 0.225, z), (x + 0.07, y + 0.19, z), (x + 0.075, y + 0.1, z)], [0.008, 0.01, 0.014, 0.01, 0.008], k.timber[0], 8)


def range_hood(k):
    """Hung, 1 wide: a teal and copper hood over the range."""
    rings = ((-0.3, 0.48, 0.52), (-0.22, 0.48, 0.52), (-0.1, 0.36, 0.42), (0.08, 0.22, 0.31), (0.16, 0.19, 0.28))
    spots = []
    for y, wide, deep in rings:
        spots.append([k.at(*v) for v in ((-wide, y, 0.0), (-wide, y, deep - 0.05), (-wide + 0.05, y, deep), (wide - 0.05, y, deep), (wide, y, deep - 0.05), (wide, y, 0.0))])
    k.cloth(spots, k.teal[0])
    box(k, (0, -0.28, 0.27), (1.0, 0.06, 0.56), k.copper, 0.018)
    box(k, (0, 0.33, 0.14), (0.4, 0.36, 0.28), k.plank[0], 0.02)
    box(k, (0, 0.16, 0.15), (0.44, 0.035, 0.32), k.copper, 0.012)
    for i in range(9):
        k.blob((-0.4 + i * 0.1, -0.28, 0.553), (0.011,) * 3, k.brass, 1, 0)
    box(k, (0, -0.312, 0.26), (0.5, 0.008, 0.2), k.warm, 0.002)


def glass_cupboard(k):
    """Hung, 1 wide: a wall cupboard with glazed doors, stacked with crockery."""
    box(k, (0, 0, 0.012), (0.96, 0.62, 0.024), k.linen[1], 0.004)
    for x in (-0.47, 0.47):
        box(k, (x, 0, 0.14), (0.04, 0.64, 0.28), k.teal[0], 0.012)
    for y in (-0.31, 0.0, 0.31):
        box(k, (0, y, 0.135), (0.94, 0.03, 0.26), k.plank[0] if y == 0 else k.teal[0], 0.01)
    box(k, (0, 0.345, 0.15), (1.0, 0.05, 0.34), k.plank[2], 0.018)
    for x in (-0.235, 0.235):
        for side in (-1, 1):
            box(k, (x + side * 0.208, 0, 0.285), (0.045, 0.6, 0.025), k.teal[2], 0.01)
            box(k, (x, side * 0.28, 0.285), (0.44, 0.045, 0.025), k.teal[2], 0.01)
        box(k, (x, 0, 0.285), (0.37, 0.02, 0.016), k.teal[2], 0.006)
        k.blob((x - math.copysign(0.205, x), -0.06, 0.305), (0.016,) * 3, k.brass, 2, 0)
    for x, y, mat in ((-0.33, -0.295, k.enamel), (-0.14, -0.295, k.red[0]), (0.32, 0.015, k.enamel)):
        for n in range(4):
            k.lathe((x, y + n * 0.022, 0.15), [(0, 0.04), (0.018, 0.085), (0.022, 0.08)], mat if n % 2 else k.linen[2], 20)
    for x, y, mat in ((0.12, -0.295, k.mustard), (0.23, -0.295, k.teal[2]), (0.34, -0.295, k.red[0]), (-0.36, 0.015, k.mustard), (-0.25, 0.015, k.enamel)):
        k.lathe((x, y, 0.15), [(0, 0.03), (0.02, 0.04), (0.08, 0.042), (0.078, 0.034)], mat, 16)
    k.lathe((-0.1, 0.015, 0.15), [(0, 0.05), (0.03, 0.075), (0.09, 0.08), (0.13, 0.05), (0.15, 0.055)], k.teal[2], 20)
    for x, tall in ((0.12, 0.19), (0.2, 0.15)):
        k.lathe((x, 0.015, 0.15), [(0, 0.034), (tall * 0.7, 0.034), (tall * 0.8, 0.02), (tall, 0.022)], k.moss[2], 14)


def pan_rail(k):
    """Hung, 1 wide: copper and iron pans on a brass rail."""
    k.rod((-0.46, 0.2, 0.09), (0.46, 0.2, 0.09), 0.016, k.brass, 12)
    for x in (-0.46, 0.46):
        k.blob((x, 0.2, 0.09), (0.027,) * 3, k.brass, 2, 0)
    for x in (-0.38, 0.38):
        k.rod((x, 0.2, 0.0), (x, 0.2, 0.09), 0.012, k.brass, 8)
        disc(k, (x, 0.2, 0.0), 0.035, k.brass, 0.012, 18)
    for x, r, mat, inner in ((-0.31, 0.12, k.iron, k.soot), (-0.03, 0.105, k.copper, k.red[2]), (0.2, 0.082, k.copper, k.red[2])):
        hoop(k, (x, 0.165, 0.09), 0.017, 0.03, 0.005, k.brass, sides=5, count=14)
        box(k, (x, 0.03, 0.075), (0.028, 0.22, 0.014), mat, 0.006)
        y = -0.08 - r
        k.rod((x, y, 0.035), (x, y, 0.09), r, mat, 28)
        k.rod((x, y, 0.09), (x, y, 0.0935), r * 0.86, inner, 28)
        hoop(k, (x, y, 0.09), r * 0.96, r * 0.96, 0.009, mat, sides=6)
    for x, mat in ((0.33, k.timber[2]), (0.41, k.steel)):
        k.rod((x, 0.17, 0.09), (x, -0.12, 0.09), 0.0105, mat, 8)
        k.blob((x, -0.16, 0.09), (0.034, 0.05, 0.016), mat, 2, 0)


def spice_shelf(k):
    """Hung, 1 wide: two short shelves of jars and a string of garlic."""
    for y in (-0.16, 0.14):
        box(k, (0, y, 0.08), (0.84, 0.028, 0.16), k.plank[0], 0.012)
        k.rod((-0.4, y + 0.055, 0.15), (0.4, y + 0.055, 0.15), 0.007, k.brass, 6)
    for x in (-0.41, 0.41):
        box(k, (x, 0.02, 0.07), (0.028, 0.5, 0.14), k.timber[0], 0.012)
    fills = (k.red[0], k.mustard, k.moss[0], k.brown, k.orange, k.linen[1], k.moss[2])
    for row, y in enumerate((-0.146, 0.154)):
        for i in range(7):
            x = -0.33 + i * 0.11
            k.lathe((x, y, 0.085), [(0, 0.036), (0.01, 0.041), (0.09, 0.041), (0.105, 0.03)], fills[(i * 3 + row * 2) % 7], 16)
            k.lathe((x, y + 0.103, 0.085), [(0, 0.034), (0.03, 0.034), (0.034, 0.026)], k.plank[2] if row else k.brass, 14)
            box(k, (x, y + 0.05, 0.126), (0.04, 0.035, 0.004), k.linen[2], 0.001)
    k.rod((0.34, -0.17, 0.1), (0.34, -0.46, 0.1), 0.007, k.rope, 5)
    for i in range(9):
        a = i * 2.2
        k.blob((0.34 + math.sin(a) * 0.026, -0.25 - i * 0.025, 0.1 + math.cos(a) * 0.026), (0.03, 0.032, 0.03), k.linen[i % 3], 2, 0.05)


def plate_wall(k):
    """Hung, 1 wide: painted plates."""
    for x, y, r, ink in ((-0.27, 0.14, 0.16, k.teal[0]), (0.08, 0.19, 0.13, k.red[0]), (0.34, 0.06, 0.14, k.mustard), (-0.06, -0.12, 0.155, k.plum[0]), (-0.35, -0.18, 0.11, k.red[0]), (0.25, -0.22, 0.12, k.teal[0])):
        spots = [[k.at(x + math.cos(a) * r * s, y + math.sin(a) * r * s, z) for a in (TAU * i / 40 for i in range(41))]
                 for s, z in ((1.0, 0.045), (0.94, 0.045), (0.78, 0.034), (0.66, 0.024), (0.34, 0.024), (0.2, 0.024), (0.0, 0.024))]
        k.cloth(spots, lambda i, j, ink=ink: ink if i == 0 or (i == 2 and j % 5 < 2) or (i == 4 and j % 8 < 4) else k.linen[2])


# ---------------------------------------------------------------------------
# In the middle.


def kitchen_island(k):
    """2 by 1, top at 0.95: a butcher's block over open shelves."""
    for x in (-0.82, 0.82):
        for z in (-0.28, 0.28):
            k.lathe((x, 0, z), [(0, 0.035), (0.06, 0.05), (0.2, 0.036), (0.34, 0.05), (0.8, 0.05)], k.teal[0], 16)
    box(k, (0, 0.78, 0), (1.7, 0.18, 0.62), k.teal[0], 0.02)
    for x in (-0.42, 0.42):
        for z in (-0.316, 0.316):
            box(k, (x, 0.785, z), (0.72, 0.13, 0.02), k.teal[2], 0.01)
        cup_pull(k, x, 0.785, 0.325)
    for i in range(6):
        box(k, (0, 0.9, -0.3 + i * 0.12), (1.88, 0.1, 0.119), k.plank[i % 3], 0.014)
    for i in range(5):
        box(k, (0, 0.23, -0.24 + i * 0.12), (1.66, 0.03, 0.105), k.plank[(i + 1) % 3], 0.01)
    k.lathe((-0.48, 0.245, 0), [(0, 0.14), (0.04, 0.2), (0.16, 0.23), (0.18, 0.22)], k.rattan, 28)
    for i in range(8):
        a = i * 2.4
        k.blob((-0.48 + math.sin(a) * 0.12, 0.43, math.cos(a) * 0.12), (0.06, 0.055, 0.06), (k.red[1], k.moss[2], k.mustard)[i % 3], 2, 0.05)
    for n, r in enumerate((0.19, 0.17, 0.15)):
        k.lathe((0.14, 0.245 + n * 0.045, 0), [(0, r * 0.55), (0.06, r), (0.07, r * 0.95)], (k.enamel, k.teal[2], k.enamel)[n], 26)
    k.lathe((0.58, 0.245, 0), [(0, 0.15), (0.02, 0.165), (0.2, 0.17), (0.215, 0.175), (0.24, 0.12), (0.26, 0.02)], k.copper, 28)
    k.blob((0.58, 0.525, 0), (0.024,) * 3, k.brass, 2, 0)


def dinette_table(k):
    """2 by 1, top at 0.74: a fifties table with a ribbed steel edge."""
    for x in (-0.66, 0.66):
        for z in (-0.26, 0.26):
            k.path([(x * 1.12, 0, z * 1.15), (x * 1.06, 0.4, z * 1.05), (x, 0.68, z * 0.8)], [0.019, 0.021, 0.021], k.steel, 12)
            k.lathe((x * 1.12, 0, z * 1.15), [(0, 0.026), (0.03, 0.026)], k.black, 12)
    n = 48

    def ring(grow, y):
        """A rounded oblong."""
        spots = []
        for i in range(n + 1):
            a = -TAU * i / n
            c, s = math.cos(a), math.sin(a)
            spots.append(k.at(math.copysign(abs(c) ** 0.42, c) * (0.92 + grow), y, math.copysign(abs(s) ** 0.42, s) * (0.42 + grow)))
        return spots

    k.cloth([ring(-0.4, 0.672), ring(-0.005, 0.672), ring(0.008, 0.682), ring(0.0, 0.692), ring(0.008, 0.706), ring(0.0, 0.72), ring(0.006, 0.73), ring(-0.004, 0.74)], k.steel)
    k.cloth([ring(-0.004, 0.74), ring(-0.03, 0.742), ring(-0.12, 0.742), ring(-0.24, 0.742), ring(-0.41, 0.742)], lambda i, j: k.cherry if i != 1 else k.linen[2])
    box(k, (0, 0.7415, 0), (1.05, 0.002, 0.04), k.cherry, 0.0005)


def dinette_chair(k):
    """1 by 1: chrome tube with a red and cream vinyl seat."""
    for x in (-0.21, 0.21):
        k.path([(x * 1.08, 0, 0.23), (x, 0.42, 0.2), (x, 0.44, 0.0), (x, 0.44, -0.18), (x * 0.96, 0.6, -0.22), (x * 0.9, 0.9, -0.27)], [0.016] * 6, k.steel, 10)
        k.path([(x * 1.08, 0, -0.27), (x, 0.3, -0.18), (x, 0.43, -0.1)], [0.016] * 3, k.steel, 10)
        for z in (0.23, -0.27):
            k.lathe((x * 1.08, 0, z), [(0, 0.022), (0.03, 0.022)], k.black, 10)
    k.cushion((0, 0.485, 0.02), (0.48, 0.11, 0.46), k.cherry, 0.35, 0.6, k.linen[2])
    turned(k, (0, 0.77, -0.235), lambda: k.cushion((0, 0, 0), (0.44, 0.09, 0.27), k.cherry, 0.35, 0.6, k.linen[2]), lean=1.4)
    turned(k, (0, 0.77, -0.225), lambda: k.cushion((0, 0.012, 0), (0.12, 0.09, 0.262), k.linen[2], 0.2, 0.6), lean=1.4)


def diner_stool(k):
    """1 by 1, 0.78 tall: a swivel stool from a soda fountain."""
    k.lathe((0, 0, 0), [(0, 0.21), (0.015, 0.215), (0.04, 0.17), (0.07, 0.05), (0.1, 0.035), (0.62, 0.035), (0.64, 0.1)], k.steel, 28)
    hoop(k, (0, 0.24, 0), 0.17, 0.17, 0.014, k.steel, flat=True, count=28)
    for i in range(3):
        a = TAU * i / 3
        k.rod((0, 0.24, 0), (math.cos(a) * 0.17, 0.24, math.sin(a) * 0.17), 0.011, k.steel, 8)
    k.lathe((0, 0.64, 0), [(0, 0.19), (0.015, 0.215), (0.03, 0.208), (0.045, 0.217), (0.06, 0.21)], k.steel, 36)
    k.cushion((0, 0.72, 0), (0.42, 0.13, 0.42), k.teal[2], 1.0, 0.6)
    k.blob((0, 0.782, 0), (0.02, 0.008, 0.02), k.steel, 2, 0)


def plate_hutch(k):
    """2 by 1, 1.85 tall: a kitchen dresser with plates on show."""
    box(k, (0, 0.05, -0.08), (1.7, 0.1, 0.56), k.timber[1], 0.01)
    box(k, (0, 0.46, -0.08), (1.78, 0.76, 0.62), k.linen[0], 0.02)
    box(k, (0, 0.86, -0.06), (1.86, 0.05, 0.7), k.plank[0], 0.018)
    for x in (-0.58, 0, 0.58):
        box(k, (x, 0.72, 0.235), (0.54, 0.17, 0.03), k.linen[2], 0.012)
        cup_pull(k, x, 0.72, 0.25)
        door(k, x, 0.35, 0.54, 0.5, 0.235, k.linen[1], k.linen[2], 0.2)
    for x in (-0.86, 0.86):
        box(k, (x, 1.33, -0.23), (0.05, 0.92, 0.3), k.linen[0], 0.015)
    for i in range(9):
        box(k, (-0.748 + i * 0.187, 1.33, -0.37), (0.184, 0.9, 0.02), k.teal[2], 0.008)
    for y in (1.18, 1.47):
        box(k, (0, y, -0.24), (1.7, 0.028, 0.26), k.plank[0], 0.012)
        k.rod((-0.84, y + 0.06, -0.13), (0.84, y + 0.06, -0.13), 0.007, k.plank[1], 6)
    box(k, (0, 1.81, -0.2), (1.86, 0.07, 0.4), k.plank[2], 0.025)
    for y, inks in ((1.195, (k.red[0], k.teal[0], k.mustard)), (1.485, (k.teal[0], k.mustard, k.red[0]))):
        for i in range(6):
            x = -0.68 + i * 0.272

            def plate(ink=inks[i % 3]):
                k.cloth([[k.at(math.cos(a) * r, math.sin(a) * r, z) for a in (TAU * n / 28 for n in range(29))] for r, z in ((0.112, 0.02), (0.1, 0.02), (0.075, 0.008), (0.03, 0.008), (0.0, 0.008))],
                        lambda a, b: ink if a in (0, 3) else k.linen[2])

            turned(k, (x, y + 0.112, -0.315), plate, lean=-0.14)
    for x, mat in ((-0.7, k.red[0]), (-0.55, k.mustard), (-0.4, k.teal[0])):
        k.lathe((x, 0.885, -0.2), [(0, 0.045), (0.02, 0.052), (0.075, 0.056), (0.075, 0.046)], mat, 18)
        hoop(k, (x + 0.058, 0.925, -0.2), 0.026, 0.026, 0.008, mat, sides=6, count=14)
    k.lathe((0.0, 0.885, -0.18), [(0, 0.08), (0.03, 0.12), (0.1, 0.17), (0.115, 0.165)], k.enamel, 28)
    for i in range(6):
        a = i * 2.4
        k.blob((math.sin(a) * 0.08, 1.0, -0.18 + math.cos(a) * 0.08), (0.05,) * 3, (k.orange, k.mustard, k.moss[2])[i % 3], 2, 0.03)
    for i, r in enumerate((0.085, 0.07, 0.057)):
        x = 0.4 + i * 0.17
        k.lathe((x, 0.885, -0.18), [(0, r * 0.95), (0.01, r), (r * 1.8, r), (r * 1.85, r * 1.08), (r * 2.1, r * 0.95), (r * 2.25, r * 0.2)], k.linen[2], 22)
        hoop(k, (x, 0.885 + r * 0.9, -0.18), r * 1.01, r * 1.01, 0.007, k.teal[0], flat=True, sides=6)
        k.blob((x, 0.885 + r * 2.4, -0.18), (r * 0.24,) * 3, k.timber[0], 2, 0)


# ---------------------------------------------------------------------------
# On the worktop.


def toaster(k):
    """Small: a round-shouldered toaster with two slices up."""
    box(k, (0, 0.105, 0), (0.34, 0.17, 0.19), k.steel, 0.07)
    box(k, (0, 0.025, 0), (0.35, 0.04, 0.2), k.cherry, 0.016)
    for z in (-0.04, 0.04):
        box(k, (0, 0.187, z), (0.23, 0.012, 0.034), k.black, 0.005)
        box(k, (0, 0.215, z), (0.17, 0.1, 0.022), k.plank[2], 0.01)
        box(k, (0, 0.215, z), (0.145, 0.08, 0.025), k.linen[1], 0.01)
    for x in (-0.178, 0.178):
        box(k, (x, 0.12, 0), (0.025, 0.03, 0.08), k.cherry, 0.01)
    k.rod((0.09, 0.06, 0.094), (0.09, 0.06, 0.108), 0.016, k.cherry, 14)


def stand_mixer(k):
    """Small: a mixer in mint enamel over a steel bowl."""
    box(k, (0, 0.02, 0.02), (0.2, 0.04, 0.36), k.mint, 0.018)
    k.path([(0, 0.03, -0.11), (0, 0.16, -0.115), (0, 0.25, -0.1)], [0.062, 0.045, 0.05], k.mint, 18)
    k.path([(0, 0.3, -0.18), (0, 0.305, -0.15), (0, 0.31, -0.03), (0, 0.305, 0.1), (0, 0.3, 0.165), (0, 0.3, 0.18)], [0.035, 0.064, 0.074, 0.066, 0.048, 0.02], k.mint, 22)
    k.rod((0, 0.3, 0.165), (0, 0.3, 0.19), 0.028, k.steel, 18)
    k.path([(-0.066, 0.31, -0.13), (-0.071, 0.31, 0.02), (-0.06, 0.31, 0.12)], [0.006] * 3, k.steel, 6)
    k.rod((0, 0.26, 0.085), (0, 0.17, 0.085), 0.014, k.steel, 10)
    for i in range(4):
        a = math.pi * i / 4
        k.path([(math.cos(a) * r, y, 0.085 + math.sin(a) * r) for r, y in ((0.0, 0.18), (0.036, 0.13), (0.0, 0.08), (-0.036, 0.13), (0.0, 0.18))], [0.004] * 5, k.steel, 5)
    k.lathe((0, 0.04, 0.085), [(0, 0.05), (0.01, 0.055), (0.04, 0.09), (0.11, 0.105), (0.115, 0.11), (0.112, 0.1), (0.05, 0.08)], k.steel, 28)
    k.lathe((0, 0.09, 0.085), [(0, 0.085), (0.012, 0.086)], k.linen[0], 24)
    k.blob((0.07, 0.3, -0.06), (0.014,) * 3, k.cherry, 2, 0)


def bread_bin(k):
    """Small: a roll-top bread bin with a loaf beside it."""
    spots = []
    for i in range(15):
        a = math.pi * 0.5 * i / 14
        r = 0.19 + (0.006 if i % 2 else 0.0)
        spots.append([k.at(x, 0.03 + math.sin(a) * r, -0.07 + math.cos(a) * r * 1.05) for x in (-0.21, -0.1, 0.0, 0.1, 0.21)])
    k.cloth(spots, k.plank[2])
    box(k, (0, 0.125, -0.11), (0.42, 0.19, 0.08), k.plank[0], 0.01)
    for x in (-0.215, 0.215):
        box(k, (x, 0.09, -0.03), (0.024, 0.15, 0.22), k.plank[0], 0.012)
    box(k, (0, 0.016, 0), (0.47, 0.032, 0.32), k.timber[2], 0.012)
    k.blob((0, 0.075, 0.137), (0.018,) * 3, k.brass, 2, 0)


def percolator(k):
    """Small: a tin coffee pot and two cups."""
    k.lathe((-0.05, 0, -0.03), [(0, 0.075), (0.01, 0.08), (0.16, 0.058), (0.17, 0.063), (0.185, 0.05), (0.205, 0.02)], k.cherry, 26)
    k.lathe((-0.05, 0.2, -0.03), [(0, 0.014), (0.015, 0.02), (0.032, 0.014)], k.pane, 14)
    k.path([(-0.115, 0.09, -0.03), (-0.155, 0.13, -0.03), (-0.165, 0.165, -0.03)], [0.02, 0.013, 0.01], k.cherry, 10)
    k.path([(0.008, 0.155, -0.03), (0.06, 0.15, -0.03), (0.06, 0.08, -0.03), (0.022, 0.05, -0.03)], [0.01, 0.012, 0.012, 0.01], k.black, 8)
    for x, z, mat in ((0.12, 0.05, k.linen[2]), (-0.09, 0.12, k.teal[2])):
        k.lathe((x, 0, z), [(0, 0.05), (0.008, 0.058)], mat, 20)
        k.lathe((x, 0.006, z), [(0, 0.024), (0.012, 0.034), (0.05, 0.038), (0.05, 0.032), (0.04, 0.031)], mat, 18)
        k.lathe((x, 0.036, z), [(0, 0.031), (0.004, 0.03)], k.brown, 16)
        hoop(k, (x + 0.042, 0.034, z), 0.016, 0.016, 0.005, mat, sides=6, count=12)


def fruit_bowl(k):
    """Small: a striped bowl of oranges, apples and a pear."""
    k.lathe((0, 0, 0), [(0, 0.06), (0.015, 0.065), (0.03, 0.1), (0.075, 0.155), (0.105, 0.17), (0.105, 0.16)], k.linen[2], 32)
    hoop(k, (0, 0.082, 0), 0.161, 0.161, 0.008, k.teal[0], flat=True, sides=6, count=32)
    k.lathe((0, 0.075, 0), [(0, 0.15), (0.01, 0.15)], k.linen[1], 24)
    for x, z, y, r, mat in ((-0.07, 0.04, 0.115, 0.052, k.orange), (0.06, 0.06, 0.115, 0.052, k.cherry), (0.02, -0.07, 0.115, 0.052, k.orange), (-0.07, -0.05, 0.112, 0.045, k.cherry), (0.0, 0.01, 0.175, 0.05, k.orange), (0.1, -0.03, 0.112, 0.042, k.cherry)):
        k.blob((x, y, z), (r, r * 0.95, r), mat, 3, 0)
        k.rod((x, y + r * 0.85, z), (x + 0.008, y + r * 1.2, z), 0.004, k.brown, 5)
    k.path([(0.09, 0.13, 0.0), (0.1, 0.165, 0.0), (0.105, 0.21, 0.0), (0.107, 0.225, 0.0)], [0.035, 0.044, 0.025, 0.008], k.mustard, 14)
    for a in (0.6, 2.5, 4.2):
        k.leaf_at((math.cos(a) * 0.05, 0.2, math.sin(a) * 0.05), (math.cos(a), 1, math.sin(a)), 0.075, k.ivy)


def canisters(k):
    """Small: three enamel tins, tall to short."""
    for i, (x, r, mat) in enumerate(((-0.16, 0.085, k.enamel), (0.03, 0.072, k.enamel), (0.185, 0.058, k.enamel))):
        tall = r * 2.3
        k.lathe((x, 0, 0), [(0, r * 0.96), (0.01, r), (tall, r), (tall + 0.006, r * 0.97)], mat, 28)
        for y in (0.22, 0.3):
            hoop(k, (x, tall * y, 0), r * 1.005, r * 1.005, 0.006, k.cherry if y < 0.25 else k.mustard, flat=True, sides=6, count=28)
        k.lathe((x, tall, 0), [(0, r * 1.05), (0.02, r * 1.05), (0.032, r * 0.85), (0.036, r * 0.2)], k.cherry, 28)
        k.blob((x, tall + 0.05, 0), (r * 0.2,) * 3, k.brass, 2, 0)
        box(k, (x, tall * 0.64, r - 0.002), (r * 0.9, r * 0.5, 0.01), k.linen[2], 0.003)


# ---------------------------------------------------------------------------
# Fireplaces. The opening looks to the front, about the middle of the piece.


def fire(k, z=0.06, size=1.0, y=0.12):
    """Logs on iron dogs. The flames are the campfire's, lit by `src/farm/lamps.rs`."""
    for x in (-0.2, 0.2):
        k.rod((x * size, y, z - 0.14), (x * size, y + 0.04, z + 0.16 * size), 0.014, k.iron, 8)
        k.rod((x * size, y - 0.04, z + 0.16 * size), (x * size, y + 0.13 * size, z + 0.16 * size), 0.014, k.iron, 8)
        k.blob((x * size, y + 0.145 * size, z + 0.16 * size), (0.025,) * 3, k.brass, 2, 0)
    for a, b, r in (((-0.3, 0.07, -0.05), (0.29, 0.08, -0.04), 0.058), ((-0.27, 0.07, 0.07), (0.3, 0.065, 0.06), 0.055), ((-0.2, 0.165, 0.05), (0.23, 0.17, -0.05), 0.05)):
        ends = [(p[0] * size, y + p[1] * size, z + p[2] * size) for p in (a, b)]
        k.rod(ends[0], ends[1], r * size, k.timber[1], 12)
        for end, way in ((ends[0], -1), (ends[1], 1)):
            k.rod(end, (end[0] + way * 0.004, end[1], end[2]), r * size * 0.8, k.plank[2], 12)
    for i in range(9):
        k.blob(((-0.24 + i * 0.06) * size, y + 0.02, z + 0.03 * math.sin(i * 2.1)), (0.035 * size, 0.02, 0.035 * size), k.ember if i % 3 else k.soot, 1, 0.1)


def brickwork(k, x0, x1, y0, y1, z, deep, hole=None, high=0.078, long=0.205):
    """Courses of brick from `x0` to `x1`, their faces at `z`, but for where `hole(x, y)`."""
    rows = round((y1 - y0) / high)
    step = (y1 - y0) / rows
    for r in range(rows):
        y = y0 + (r + 0.5) * step
        x = x0 - (long / 2 if r % 2 else 0)
        while x < x1 - 0.01:
            a, b = max(x0, x), min(x1, x + long)
            x += long
            if b - a < 0.03:
                continue
            # Bricks beside an opening are cut to it.
            if hole:
                cuts = [a + (b - a) * n / 12 for n in range(13)]
                runs, run = [], None
                for p, q in zip(cuts, cuts[1:]):
                    if hole((p + q) / 2, y):
                        run = None
                    elif run:
                        run[1] = q
                    else:
                        run = [p, q]
                        runs.append(run)
            else:
                runs = [[a, b]]
            for p, q in runs:
                if q - p > 0.03:
                    box(k, ((p + q) / 2, y, z - deep / 2 + k.rng.uniform(-0.004, 0.004)), (q - p - 0.011, step - 0.011, deep), k.brick[k.rng.randrange(5)], 0.0115)


def arch_bricks(k, y, r, z, deep, count=13, high=0.15):
    """Bricks on end over a round opening of radius `r` that springs at `y`."""
    for i in range(count):
        a = math.pi * (i + 0.5) / count
        mid = r + high / 2
        box(k, (math.cos(a) * mid, y + math.sin(a) * mid, z), (math.pi * (r + high * 0.35) / count - 0.004, high, deep), k.brick[(i * 2) % 5], 0.0115, roll=a - math.pi / 2)


def firebox(k, half, tall, z0, z1, floor=0.1):
    """The sooty inside of a fireplace."""
    box(k, (0, floor + tall / 2, z0 + 0.02), (half * 2 + 0.06, tall, 0.04), k.soot, 0.004)
    for x in (-half - 0.02, half + 0.02):
        box(k, (x, floor + tall / 2, (z0 + z1) / 2), (0.04, tall, z1 - z0), k.soot, 0.004)
    box(k, (0, floor + tall, (z0 + z1) / 2), (half * 2 + 0.06, 0.04, z1 - z0), k.soot, 0.004)


def brick_arch(half, spring):
    def hole(x, y):
        return abs(x) < half + 0.005 if y < spring else x * x + (y - spring) ** 2 < (half + 0.15) ** 2

    return hole


def brick_fireplace(k):
    """2 by 1, mantel at 1.33: red brick with an arched mouth and a walnut shelf."""
    box(k, (0, 0.04, 0.02), (1.9, 0.08, 0.92), k.mortar, 0.01)
    for i in range(9):
        for z in (0.35, 0.12):
            box(k, (-0.84 + i * 0.21, 0.055, z), (0.2, 0.08, 0.22), k.brick[(i * 3 + int(z * 10)) % 5], 0.0115)
    half, spring = 0.4, 0.46
    # Mortar behind the brick, in pieces about the mouth.
    for x in (-0.63, 0.63):
        box(k, (x, 0.67, -0.11), (0.44, 1.16, 0.64), k.mortar, 0.006)
    box(k, (0, 1.12, -0.11), (0.9, 0.26, 0.64), k.mortar, 0.006)
    firebox(k, half, 0.9, -0.42, 0.2)
    brickwork(k, -0.86, 0.86, 0.09, 1.25, 0.235, 0.05, brick_arch(half, spring))
    arch_bricks(k, spring, half, 0.215, 0.09)
    for x in (-0.868, 0.868):
        rows = 15
        for r in range(rows):
            y = 0.09 + 1.16 * (r + 0.5) / rows
            for n in range(3):
                z = -0.33 + n * 0.215 + (0.05 if r % 2 else 0)
                box(k, (x, y, min(z, 0.12)), (0.04, 1.16 / rows - 0.011, 0.2), k.brick[(r * 2 + n) % 5], 0.0115)
    box(k, (0, 1.285, -0.05), (1.94, 0.09, 0.8), k.timber[0], 0.03)
    for x in (-0.66, 0.66):
        box(k, (x, 1.19, 0.28), (0.11, 0.13, 0.12), k.timber[1], 0.03)
    fire(k, -0.06)


def brick_chimney(k):
    """2 by 1, to the ceiling: a chimney breast of old brick, with a beam for a mantel."""
    box(k, (0, 0.05, 0.02), (1.96, 0.1, 0.94), k.stone[1], 0.03)
    half, spring = 0.44, 0.5
    for x in (-0.68, 0.68):
        box(k, (x, 0.62, -0.12), (0.46, 1.06, 0.62), k.mortar, 0.006)
    box(k, (0, 1.12, -0.12), (0.96, 0.16, 0.62), k.mortar, 0.006)
    box(k, (0, 1.63, -0.2), (1.36, 0.74, 0.44), k.mortar, 0.006)
    firebox(k, half, 0.96, -0.42, 0.18)
    brickwork(k, -0.92, 0.92, 0.1, 1.18, 0.23, 0.05, brick_arch(half, spring))
    arch_bricks(k, spring, half, 0.21, 0.1, 15)
    brickwork(k, -0.7, 0.7, 1.3, 1.99, 0.05, 0.05)
    for x, z1, low, high, rows in ((0.925, 0.13, 0.1, 1.18, 14), (0.705, -0.06, 1.3, 1.99, 9)):
        for side in (-1, 1):
            for r in range(rows):
                y = low + (high - low) * (r + 0.5) / rows
                for n in range(3 if z1 > 0 else 2):
                    z = -0.33 + n * 0.215 + (0.05 if r % 2 else 0)
                    box(k, (side * x, y, min(z, z1)), (0.04, (high - low) / rows - 0.011, 0.2), k.brick[(r * 2 + n) % 5], 0.0115)
    box(k, (0, 1.24, -0.03), (1.98, 0.13, 0.76), k.timber[1], 0.035)
    fire(k, -0.05, 1.1, 0.13)
    # A clock, candlesticks and a jug on the beam, a wreath of ivy over them.
    k.lathe((0, 1.305, 0.2), [(0, 0.1), (0.02, 0.1)], k.timber[2], 20)
    k.rod((0, 1.41, 0.15), (0, 1.41, 0.23), 0.095, k.timber[2], 28)
    k.rod((0, 1.41, 0.23), (0, 1.41, 0.234), 0.075, k.linen[2], 28)
    hoop(k, (0, 1.41, 0.232), 0.08, 0.08, 0.009, k.brass)
    k.rod((0, 1.41, 0.24), (0, 1.455, 0.24), 0.005, k.black, 5)
    k.rod((0, 1.41, 0.24), (0.03, 1.4, 0.24), 0.005, k.black, 5)
    for x in (-0.52, -0.4, 0.62):
        k.lathe((x, 1.305, 0.18), [(0, 0.04), (0.015, 0.035), (0.03, 0.012), (0.1, 0.012), (0.11, 0.024)], k.brass, 16)
        k.rod((x, 1.41, 0.18), (x, 1.53, 0.18), 0.013, k.linen[2], 10)
        k.lathe((x, 1.53, 0.18), [(0, 0.006), (0.014, 0.013), (0.045, 0.001)], k.flame[1], 8)
    k.lathe((0.44, 1.305, 0.18), [(0, 0.05), (0.03, 0.075), (0.09, 0.07), (0.14, 0.04), (0.17, 0.05)], k.teal[0], 22)
    for i in range(12):
        a = i * 2.4
        k.leaf_at((0.44 + math.sin(a) * 0.05, 1.48 + (i % 4) * 0.03, 0.18 + math.cos(a) * 0.05), (math.sin(a), 0.8, math.cos(a) + 0.2), 0.1, k.ivy)
    for i in range(30):
        a = TAU * i / 30
        k.leaf_at((math.cos(a) * 0.19, 1.73 + math.sin(a) * 0.19, 0.075), (math.cos(a) * 0.5, math.sin(a) * 0.5 + 0.2, 1), 0.1, k.ivy)


def marble_fireplace(k):
    """2 by 1, mantel at 1.25: a carved surround in cream marble with a tiled hearth."""
    box(k, (0, 0.045, 0.02), (1.9, 0.09, 0.92), k.marble[1], 0.02)
    for i in range(7):
        for j in range(2):
            box(k, (-0.6 + i * 0.2, 0.086, 0.37 - j * 0.19), (0.185, 0.02, 0.175), k.teal[0] if (i + j) % 2 else k.linen[0], 0.005)
    for x in (-0.62, 0.62):
        box(k, (x, 0.62, -0.12), (0.42, 1.06, 0.62), k.marble[0], 0.012)
        box(k, (x, 0.14, 0.2), (0.4, 0.14, 0.14), k.marble[2], 0.02)
        box(k, (x, 0.98, 0.2), (0.4, 0.09, 0.14), k.marble[2], 0.02)
        for n in range(4):
            k.rod((x - 0.105 + n * 0.07, 0.21, 0.2), (x - 0.105 + n * 0.07, 0.94, 0.2), 0.028, k.marble[2], 12)
        hoop(k, (x, 1.09, 0.2), 0.045, 0.045, 0.012, k.marble[2])
        k.blob((x, 1.09, 0.2), (0.024, 0.024, 0.016), k.marble[2], 2, 0)
    box(k, (0, 1.04, -0.12), (0.86, 0.22, 0.62), k.marble[0], 0.01)
    firebox(k, 0.4, 0.84, -0.42, 0.18)
    # A brass lip about the mouth, and a swag over it.
    k.path([(-0.4, 0.1, 0.2), (-0.4, 0.9, 0.2), (0.4, 0.9, 0.2), (0.4, 0.1, 0.2)], [0.018] * 4, k.brass, 10)
    for i in range(17):
        t = i / 8 - 1
        k.blob((t * 0.3, 1.09 - 0.06 * (1 - t * t), 0.2), (0.026 + 0.008 * (1 - abs(t)),) * 3, k.marble[2], 2, 0.06)
    box(k, (0, 1.17, -0.06), (1.78, 0.05, 0.78), k.marble[1], 0.02)
    box(k, (0, 1.22, -0.05), (1.94, 0.06, 0.86), k.marble[2], 0.025)
    fire(k, -0.05)


def potbelly_stove(k):
    """1 by 1, to the ceiling: a cast iron stove on a brick pad, its door aglow."""
    for i in range(4):
        for j in range(4):
            box(k, (-0.34 + i * 0.227, 0.03, -0.34 + j * 0.227), (0.216, 0.06, 0.216), k.brick[(i * 2 + j * 3) % 5], 0.0115)
    for i in range(4):
        a = TAU * (i + 0.5) / 4
        k.path([(math.cos(a) * 0.3, 0.06, math.sin(a) * 0.3), (math.cos(a) * 0.27, 0.13, math.sin(a) * 0.27), (math.cos(a) * 0.2, 0.22, math.sin(a) * 0.2)], [0.026, 0.02, 0.03], k.iron, 10)
    k.lathe((0, 0.2, 0), [(0, 0.24), (0.03, 0.26), (0.05, 0.21), (0.12, 0.2), (0.22, 0.27), (0.34, 0.3), (0.46, 0.27), (0.56, 0.2), (0.6, 0.2), (0.62, 0.27), (0.65, 0.28), (0.67, 0.25)], k.iron, 36)
    for y, r in ((0.42, 0.272), (0.66, 0.272)):
        hoop(k, (0, y, 0), r, r, 0.012, k.brass, flat=True, count=32)
    box(k, (0, 0.54, 0.29), (0.27, 0.24, 0.05), k.iron, 0.03)
    box(k, (0, 0.54, 0.315), (0.19, 0.16, 0.014), k.flame[0], 0.02)
    for x in (-0.05, 0.0, 0.05):
        k.rod((x, 0.46, 0.327), (x, 0.62, 0.327), 0.008, k.iron, 6)
    k.blob((0.115, 0.54, 0.335), (0.018,) * 3, k.brass, 2, 0)
    box(k, (0, 0.3, 0.205), (0.2, 0.07, 0.04), k.iron, 0.015)
    k.rod((0, 0.86, -0.08), (0, 1.99, -0.08), 0.085, k.iron, 22)
    for y in (0.92, 1.45, 1.93):
        hoop(k, (0, y, -0.08), 0.088, 0.088, 0.012, k.iron, flat=True)
    kettle(k, (0.08, 0.872, 0.13), k.copper)


PIECES = (
    drawer_counter, farm_sink, enamel_stove, range_hood, glass_cupboard, pan_rail, spice_shelf,
    plate_wall, kitchen_island, dinette_table, dinette_chair, diner_stool, plate_hutch,
    toaster, stand_mixer, bread_bin, percolator, fruit_bowl, canisters,
    brick_fireplace, brick_chimney, marble_fireplace, potbelly_stove,
)


def painted(build):
    def run(k):
        paint(k)
        build(k)

    run.__name__ = build.__name__
    return run


if __name__ == "__main__":
    export([painted(build) for build in PIECES], 401)
