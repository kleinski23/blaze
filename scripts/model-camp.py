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
    """A ridge tent, open at the front (+Z), with a porch flag line and a bed inside."""
    wide, tall, front, back = 0.95, 1.45, 0.72, -0.78
    for side, cloth, hem in ((-1, TEAL, AQUA), (1, TEAL, AQUA)):
        x = side * wide
        quad(k, (x, 0.02, front), (x, 0.02, back), (0, tall, back), (0, tall, front), cloth)
        # A pale band low on each side.
        lift = 0.012 * side
        quad(
            k,
            (x * 0.86 + lift, 0.15, front + 0.005),
            (x * 0.86 + lift, 0.15, back - 0.005),
            (x * 0.7 + lift, 0.4, back - 0.005),
            (x * 0.7 + lift, 0.4, front + 0.005),
            hem,
        )
    tri(k, (-wide, 0.02, back), (0, tall, back), (wide, 0.02, back), BLUE)
    # The door flaps, drawn back to either post.
    for side in (-1, 1):
        tri(k, (side * wide, 0.02, front), (0, tall, front), (side * 0.52, 0.02, front + 0.1), CREAM)
        rod(k, (side * 0.6, 0.4, front + 0.1), (side * 0.7, 0.4, front + 0.06), 0.035, CORAL)
    rod(k, (0, tall, back - 0.1), (0, tall, front + 0.12), 0.035, BARK)
    for z in (back - 0.02, front + 0.03):
        rod(k, (0, 0, z), (0, tall + 0.08, z), 0.032, BARK)
        blob(k, (0, tall + 0.11, z), (0.05, 0.05, 0.05), APRICOT, 0)
    # Guy lines and pegs.
    for z, out in ((back, -0.42), (front, 0.42)):
        rod(k, (0, tall, z), (0, 0.04, z + out), 0.007, CREAM, 5)
        rod(k, (0, 0.0, z + out + 0.03), (0, 0.13, z + out - 0.02), 0.022, WOOD, 6)
    # A groundsheet, a quilt and a pillow.
    box(k, (0, 0.035, -0.04), (1.5, 0.05, 1.42), CLAY)
    box(k, (-0.22, 0.11, -0.1), (0.5, 0.1, 1.05), CORAL, 0.045)
    box(k, (-0.22, 0.17, 0.12), (0.52, 0.03, 0.5), APRICOT, 0.015)
    box(k, (-0.22, 0.19, -0.5), (0.36, 0.11, 0.24), CREAM, 0.05)
    # A doormat.
    box(k, (0, 0.025, front + 0.28), (0.6, 0.035, 0.3), SAGE, 0.012)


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
    """A picnic spread, walked over."""
    box(k, (0, 0.018, 0), (1.3, 0.025, 1.05), CREAM, 0.008)
    for x in (-0.42, 0.0, 0.42):
        box(k, (x, 0.022, 0), (0.14, 0.026, 1.06), CORAL, 0.006)
    for z in (-0.32, 0.32):
        box(k, (0, 0.026, z), (1.31, 0.022, 0.1), APRICOT, 0.006)
    for x, z, mat, yaw in ((-0.36, -0.2, SAGE, 0.5), (-0.16, 0.26, PLUM, -0.3)):
        box(k, (x, 0.09, z), (0.34, 0.12, 0.3), mat, 0.055, yaw=yaw)
    rod(k, (0.3, 0.02, -0.1), (0.3, 0.17, -0.1), 0.17, WOOD, 12, 0.2)
    for x, z in ((0.23, -0.13), (0.34, -0.06), (0.36, -0.17)):
        blob(k, (x, 0.19, z), (0.09, 0.055, 0.065), APRICOT, 0.1)
    rod(k, (0.12, 0.02, 0.22), (0.12, 0.17, 0.22), 0.055, TEAL, 10)
    for x, z in ((0.3, 0.3), (0.42, 0.22)):
        rod(k, (x, 0.02, z), (x, 0.1, z), 0.045, CLAY, 10)


def bedroll(k):
    """A rolled quilt and a pack leaning on it."""
    rod(k, (-0.38, 0.15, 0.1), (0.3, 0.15, 0.1), 0.15, SAGE, 14)
    for x in (-0.24, 0.16):
        rod(k, (x - 0.03, 0.15, 0.1), (x + 0.03, 0.15, 0.1), 0.158, BARK, 14)
    box(k, (0.02, 0.26, -0.18), (0.4, 0.5, 0.24), CORAL, 0.09)
    box(k, (0.02, 0.48, -0.17), (0.42, 0.14, 0.27), PLUM, 0.06)
    box(k, (0.02, 0.2, -0.03), (0.26, 0.18, 0.08), PLUM, 0.035)
    for x in (-0.11, 0.15):
        box(k, (x, 0.34, -0.045), (0.04, 0.3, 0.025), CREAM, 0.006)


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


PIECES = (
    tent, bench, blanket, bedroll, woodpile, chopping_block, camp_table, stump_table,
    ground_lantern, pole_rope, pole_birch, pole_hook, pole_paper, pole_bunting,
    pole_festoon, pole_star, pole_blossom,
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
