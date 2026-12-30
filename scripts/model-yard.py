"""Outdoor decorations for the farm grounds, at game scale.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-yard.py

Positions are the game's own: x right, y up, z toward the front. Every piece is built
about the middle of its footprint, facing +Z. `src/farm/yard.rs` places them.
"""
import math
import runpy
import sys
from pathlib import Path

import bpy

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
Kit, material, assets = base["Kit"], base["material"], base["assets"]
buildings_glow = base["glow"]
Kit = runpy.run_path(str(here.with_name("craft.py")))["kit"](base)


def box(k, at, size, mats, bevel=0.02, yaw=0.0, roll=0.0):
    k.block(at, size, mats, bevel, yaw=yaw, roll=roll)


def ring(k, y, radius, mats, sides=12, height=0.12, width=0.18):
    """A ring of stones or bricks."""
    for i in range(sides):
        a = math.tau * i / sides
        box(
            k,
            (math.sin(a) * radius, y, math.cos(a) * radius),
            (width, height, width),
            mats,
            0.03,
            yaw=a,
        )


def flowers(k, at, spread, height, count=9, mats=None):
    colors = mats or k.bloom
    for i in range(count):
        a = k.rng.uniform(0, math.tau)
        far = k.rng.uniform(0, spread)
        x = at[0] + math.sin(a) * far
        z = at[2] + math.cos(a) * far
        top = at[1] + height * k.rng.uniform(0.6, 1.0)
        k.rod((x, at[1], z), (x, top, z), 0.012, k.leaf)
        k.blob((x, top + 0.03, z), (0.06, 0.04, 0.06), colors, 1, 0.25)


def picket(k, x, height=0.86):
    k.block((x, height / 2, 0.03), (0.095, height, 0.034), k.cream, 0.012)
    k.lathe((x, height - 0.012, 0.03), [(0, 0.065), (0.09, 0.004)], k.cream, 4, math.pi / 4)


def picket_rails(k, length):
    for y in (0.26, 0.64):
        k.block((length / 2, y, -0.012), (length, 0.065, 0.04), k.linen[1], 0.012)


def fence_post(k, height, size, mat, cap):
    k.block((0, height / 2, 0), (size, height, size), mat, 0.02)
    k.block((0, height + 0.015, 0), (size * 1.35, 0.035, size * 1.35), cap, 0.012)
    k.lathe((0, height + 0.03, 0), [(0, size * 0.35), (0.03, size * 0.28), (0.05, size * 0.42), (0.1, size * 0.44),
                                    (0.14, size * 0.2), (0.15, 0.004)], cap)


def tray(k, at, width, depth, across, down, tall):
    """A seedling tray: a clay box of cells, a sprout in each."""
    x, y, z = at
    k.block((x, y + 0.02, z), (width, 0.04, depth), k.clay, 0.01)
    for s in (-1, 1):
        k.block((x + s * width / 2, y + 0.055, z), (0.025, 0.11, depth + 0.02), k.clay, 0.01)
        k.block((x, y + 0.055, z + s * depth / 2), (width + 0.02, 0.11, 0.025), k.clay, 0.01)
    soil = soil_mat()
    for i in range(across):
        for j in range(down):
            px = x + (i - (across - 1) / 2) * (width - 0.06) / across
            pz = z + (j - (down - 1) / 2) * (depth - 0.06) / down
            k.blob((px, y + 0.065, pz), (width / across * 0.46, 0.03, depth / down * 0.46), soil, 1, 0.1)
            sprout(k, (px, y + 0.08, pz), tall * k.rng.uniform(0.8, 1.2))


def watering_can(k, at, size=1.0, mat=None):
    x, y, z = at
    mat = mat or k.teal[0]
    s = size
    k.lathe(at, [(h * s, r * s) for h, r in ((0, 0.10), (0.01, 0.108), (0.17, 0.098), (0.19, 0.085), (0.195, 0.05))], mat)
    k.path([(x + 0.09 * s, y + 0.05 * s, z), (x + 0.18 * s, y + 0.12 * s, z), (x + 0.27 * s, y + 0.22 * s, z)],
           [0.024 * s, 0.016 * s, 0.013 * s], mat)
    k.rod((x + 0.262 * s, y + 0.21 * s, z), (x + 0.295 * s, y + 0.25 * s, z), 0.018 * s, k.brass, end=0.036 * s)
    k.path([(x - 0.08 * s, y + 0.16 * s, z), (x - 0.17 * s, y + 0.17 * s, z), (x - 0.17 * s, y + 0.06 * s, z), (x - 0.10 * s, y + 0.04 * s, z)],
           [0.011 * s] * 4, k.brass)
    k.path([(x - 0.06 * s, y + 0.19 * s, z), (x, y + 0.27 * s, z), (x + 0.06 * s, y + 0.19 * s, z)], [0.011 * s] * 3, k.brass)


def garden_arch(k):
    """A lattice arch grown over with roses, its two posts a walk apart."""
    for side in (-1, 1):
        x = side * 0.82
        for z in (-0.2, 0.2):
            k.block((x, 0.92, z), (0.075, 1.84, 0.075), k.cream, 0.014)
            k.block((x, 0.05, z), (0.13, 0.1, 0.13), k.stone, 0.025)
        for i in range(6):
            k.block((x, 0.3 + i * 0.28, 0), (0.035, 0.035, 0.4), k.cream, 0.008)
        k.block((x, 1.0, 0), (0.03, 1.5, 0.03), k.cream, 0.006)
    bow = [(math.cos(a) * 0.82, 1.84 + math.sin(a) * 0.6) for a in (math.pi * i / 14 for i in range(15))]
    for z in (-0.2, 0.2):
        k.path([(x, y, z) for x, y in bow], [0.036] * 15, k.cream)
    for x, y in bow[1:-1]:
        k.rod((x, y, -0.25), (x, y, 0.25), 0.02, k.cream)
    for side in (-1, 1):
        climb = [(side * 0.86, 0.05, 0.18), (side * 0.8, 0.6, 0.24), (side * 0.87, 1.2, 0.17), (side * 0.82, 1.8, 0.23)]
        over = [(side * x * 1.02, y + 0.03, 0.12) for x, y in bow[:8]]
        k.creeper(climb, (side * 0.4, 0.2, 1), 0.10, 0, 60, 0.075)
        k.creeper(over, (side * 0.2, 1, 0.5), 0.13, 0, 70, 0.075)
    for i in range(16):
        t = math.pi * (i + 0.5) / 16
        x, y = math.cos(t) * 0.84, 1.88 + math.sin(t) * 0.62
        k.flower((x, y, 0.2 + 0.05 * (i % 2)), 0.075, k.bloom[0] if i % 3 else k.linen[2], petals=8)


def town_gate(k):
    """3 by 1, a welcome arch across the road: stone piers, a curved board, lanterns.

    The lettered plate faces +Z; its text comes from `src/farm/signs.json`.
    """
    span, rise, base, band = 1.72, 0.24, 2.78, 0.82

    def crown(x):
        return base + rise * (1 - (x / span) ** 2)

    def slope(x):
        return math.atan(-2 * rise * x / span**2)

    for side in (-1, 1):
        x = side * 1.45
        box(k, (x, 0.2, 0), (0.72, 0.4, 0.72), k.stone[2], 0.04)
        box(k, (x, 0.62, 0), (0.58, 0.46, 0.58), k.stone, 0.03)
        box(k, (x, 0.9, 0), (0.7, 0.1, 0.7), k.stone[3], 0.03)
        box(k, (x, 1.82, 0), (0.34, 1.86, 0.34), k.timber, 0.03)
        for y in (1.1, 1.22, 2.5):
            box(k, (x, y, 0), (0.42, 0.055, 0.42), k.cream, 0.02)
        box(k, (x, 2.98, 0), (0.5, 0.1, 0.5), k.timber[1], 0.03)
        for tilt in (-1, 1):
            box(k, (x + tilt * 0.12, 3.12, 0), (0.42, 0.06, 0.62), k.red, 0.02, roll=-tilt * 0.55)
        k.blob((x, 3.3, 0), (0.07, 0.07, 0.07), k.brass, 1)
        # A planter of blooms at the foot, facing the road.
        box(k, (x, 0.12, 0.5), (0.6, 0.24, 0.24), k.timber[1], 0.02)
        for i in range(5):
            bx = x + (i - 2) * 0.12
            k.blob((bx, 0.3 + 0.04 * (i % 2), 0.5), (0.09, 0.09, 0.08), k.bloom, 1, 0.25)
            k.blob((bx, 0.27, 0.52), (0.1, 0.07, 0.08), k.leaf, 1, 0.3)
        # A brace from the post up under the board, and its bolts.
        k.rod((x - side * 0.17, 2.0, 0.04), (x - side * 0.62, 2.46, 0.04), 0.045, k.timber[2])
        k.blob((x - side * 0.62, 2.46, 0.06), (0.05, 0.05, 0.05), k.brass, 1)
        # A lantern on a chain, inside the arch, lit after dark.
        lx = side * 1.02
        ly = crown(lx) - band / 2
        k.rod((lx, ly, 0.0), (lx, ly - 0.26, 0.0), 0.012, k.iron)
        box(k, (lx, ly - 0.32, 0), (0.28, 0.05, 0.28), k.iron, 0.01)
        box(k, (lx, ly - 0.52, 0), (0.2, 0.34, 0.2), k.glass, 0.02)
        for dx, dz in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
            box(k, (lx + dx * 0.1, ly - 0.52, dz * 0.1), (0.028, 0.36, 0.028), k.iron, 0.005)
        box(k, (lx, ly - 0.72, 0), (0.24, 0.045, 0.24), k.iron, 0.01)
    # The curved board, a run of planks that follow the arc.
    count = 17
    step = 2 * (span + 0.05) / count
    for i in range(count):
        x = -span - 0.05 + step * (i + 0.5)
        roll = slope(x)
        box(k, (x, crown(x), 0), (step * 1.18, band, 0.2), k.timber[i % 3], 0.012, roll=roll)
        for edge, mat in ((band / 2 + 0.04, k.brass), (-band / 2 - 0.04, k.brass)):
            nx, ny = -math.sin(roll) * edge, math.cos(roll) * edge
            box(k, (x + nx, crown(x) + ny, 0.02), (step * 1.18, 0.07, 0.26), mat, 0.012, roll=roll)
    # Front and back plates, cream lettering on teal, both read as a welcome.
    for z in (0.12, -0.12):
        box(k, (0, 3.0, z), (2.5, 0.56, 0.05), k.brass, 0.015)
        box(k, (0, 3.0, z * 1.08), (2.4, 0.47, 0.05), k.teal[1], 0.01)
    for side in (-1, 1):
        for z in (0.17, -0.17):
            k.blob((side * 1.12, 3.0, z), (0.05, 0.05, 0.03), k.brass, 1)
    # A crest over the middle.
    box(k, (0, crown(0) + band / 2 + 0.1, 0), (0.5, 0.1, 0.28), k.brass, 0.02)
    emblem(k, crown(0) + band / 2 + 0.12, 0.0, 0.46, k.leaf[1])
    # Bunting along the lower edge.
    flags = (k.red[0], k.cream, k.teal[0], k.brass)
    for i in range(13):
        x = -1.2 + i * 0.2
        y = crown(x) - band / 2 - 0.05 - 0.08 * math.sin(math.pi * (i + 0.5) / 13)
        box(k, (x, y - 0.07, 0.13), (0.15, 0.15, 0.015), flags[i % 4], 0.004, roll=math.pi / 4)


def picket_fence(k):
    """A post and half a run toward +X."""
    fence_post(k, 0.94, 0.11, k.cream, k.cream)
    picket_rails(k, 0.48)
    for x in (0.12, 0.25, 0.38):
        picket(k, x)
    for i, x in enumerate((0.18, 0.31)):
        k.rod((x, 0, 0.1), (x + 0.01, 0.24 + 0.06 * i, 0.12), 0.007, k.leaf)
        k.flower((x + 0.01, 0.25 + 0.06 * i, 0.12), 0.06, k.bloom[i * 3])
        for s in (-1, 1):
            k.broad((x, 0.03, 0.1), (x + s * 0.09, 0.12, 0.14), 0.018, k.leaf, 0.03)


def picket_span(k):
    """The longer run a fence makes to one two hexes off, halfway of it."""
    half = 0.46 * math.sqrt(3)
    picket_rails(k, half)
    for i in range(1, 7):
        picket(k, half * i / 6 - 0.012)


def iron_fence(k):
    fence_post(k, 0.98, 0.1, k.iron, k.brass)
    for y in (0.16, 0.74):
        k.block((0.24, y, 0), (0.48, 0.035, 0.028), k.iron, 0.007)
    for i, x in enumerate((0.13, 0.26, 0.39)):
        k.rod((x, 0.05, 0), (x, 0.88, 0), 0.014, k.iron)
        k.lathe((x, 0.88, 0), [(0, 0.016), (0.02, 0.03), (0.05, 0.026), (0.13, 0.002)], k.brass)
        # A scroll between each pair of bars.
        cx = x - 0.065
        k.path([(cx + math.cos(a) * (0.05 - 0.005 * n), 0.45 + math.sin(a) * (0.075 - 0.007 * n), 0)
                for n, a in enumerate(i * 0.8 for i in range(9))], [0.008] * 9, k.iron)


def ranch_fence(k):
    k.block((0, 0.5, 0), (0.13, 1.0, 0.13), k.timber[0], 0.025)
    k.lathe((0, 0.99, 0), [(0, 0.11), (0.07, 0.01)], k.timber[2], 4, math.pi / 4)
    for y in (0.24, 0.52, 0.80):
        k.block((0.24, y, 0.045), (0.5, 0.11, 0.035), k.linen[(round(y * 10)) % 3], 0.014)
        for dy in (-0.025, 0.025):
            k.blob((0.02, y + dy, 0.066), (0.01, 0.01, 0.006), k.iron, 1, 0)


def park_bench(k):
    for x in (-0.64, 0.64):
        for z in (-0.23, 0.23):
            k.rod((x, 0, z), (x, 0.68, z), 0.045, k.iron)
        box(k, (x, 0.68, 0), (0.09, 0.065, 0.6), k.brass)
        k.rod((x, 0.43, -0.23), (x, 1, -0.34), 0.045, k.iron)
    for i in range(4):
        box(k, (0, 0.44, i * 0.14 - 0.21), (1.55, 0.08, 0.13), k.teal)
    for i in range(3):
        box(k, (0, 0.61 + i * 0.16, -0.23 - i * 0.03), (1.55, 0.14, 0.07), k.teal)


def emblem(k, y, z, size, mat):
    k.rod((0, y - size * 0.32, z), (0, y, z), size * 0.04, mat)
    for i in range(-3, 4):
        angle = i * 0.54
        def point(t):
            length = size * (1 - abs(i) * 0.17) * t
            return (math.sin(angle) * length, y + math.cos(angle) * length, z)
        k.path([point(0), point(0.52), point(1)], [0.009, size * 0.105, 0.003], mat, 5)


def leaf_sign(k):
    for x in (-0.31, 0.31):
        for z in (-0.27, 0.27):
            k.rod((x, 0, z), (x, 1.15, 0), 0.047, k.timber)
    box(k, (0, 0.69, 0.16), (0.8, 0.89, 0.075), k.brass)
    box(k, (0, 0.69, 0.2), (0.72, 0.81, 0.04), k.iron)
    emblem(k, 0.57, 0.26, 0.42, k.leaf[2])
    box(k, (0, 0.37, 0.24), (0.46, 0.028, 0.025), k.cream)


def bud_counter(k):
    box(k, (0, 0.42, 0), (1.52, 0.84, 0.66), k.teal)
    for y in (0.09, 0.86):
        box(k, (0, y, 0), (1.66, 0.1, 0.74), k.timber)
    emblem(k, 0.36, 0.36, 0.37, k.brass)
    for i in range(5):
        x = (i - 2) * 0.31
        k.lathe((x, 0.91, 0), [(0, 0.11), (0.22, 0.13), (0.27, 0.09)], k.leaf[i % 3])
        box(k, (x, 1.04, 0.115), (0.14, 0.09, 0.03), k.cream)
        k.rod((x, 1.18, 0), (x, 1.24, 0), 0.114, k.brass, 12)


def kush_planter(k):
    """A leafy plant in a tall glazed pot, its fan leaves in tiers under a flowering top."""
    k.vessel((0, 0, 0), [(0, 0.17), (0.02, 0.19), (0.3, 0.27), (0.46, 0.29)], k.clay)
    k.lathe((0, 0.27, 0), [(0, 0.262), (0.02, 0.275), (0.04, 0.272)], k.linen[1])
    k.path([(0, 0.42, 0), (0.015, 0.9, 0.01), (0, 1.42, 0)], [0.026, 0.02, 0.01], k.leaf[0])
    for tier in range(7):
        h = 0.56 + tier * 0.115
        reach = 0.36 - tier * 0.034
        for n in range(4):
            a = n * math.tau / 4 + tier * 0.8
            c, s = math.cos(a), math.sin(a)
            hand = (c * reach * 0.42, h + 0.07, s * reach * 0.42)
            k.rod((0, h, 0), hand, 0.008, k.leaf)
            # Seven fingers to a leaf, the middle one longest.
            for f in range(-3, 4):
                b = a + f * 0.42
                far = reach * (0.66 - abs(f) * 0.13)
                k.broad(hand, (hand[0] + math.cos(b) * far, hand[1] - 0.02 - 0.05 * far, hand[2] + math.sin(b) * far),
                        0.02 + 0.03 * reach, k.ivy if (n + tier) % 3 else k.leaf, 0.035)
        if tier > 3:
            for n in range(3):
                a = n * math.tau / 3 + tier
                k.blob((math.cos(a) * 0.08, h + 0.09, math.sin(a) * 0.08), (0.05, 0.085, 0.05), k.leaf, 1)
    k.blob((0, 1.44, 0), (0.07, 0.15, 0.07), k.leaf, 2)


def leaf_lantern(k):
    """A teal street lantern with a leaf cut in brass on each face."""
    k.block((0, 0.05, 0), (0.42, 0.1, 0.42), k.stone, 0.03)
    k.lathe((0, 0.1, 0), [(0, 0.15), (0.05, 0.15), (0.09, 0.09), (0.2, 0.07), (0.24, 0.085), (0.28, 0.05), (0.8, 0.04),
                          (0.84, 0.06), (0.88, 0.04), (1.0, 0.045), (1.05, 0.09)], k.teal[1])
    k.block((0, 1.18, 0), (0.36, 0.05, 0.36), k.teal[1], 0.014)
    k.block((0, 1.43, 0), (0.3, 0.44, 0.3), k.glass, 0.02)
    for x in (-0.16, 0.16):
        for z in (-0.16, 0.16):
            k.block((x, 1.43, z), (0.035, 0.46, 0.035), k.teal[0], 0.008)
    k.block((0, 1.67, 0), (0.42, 0.045, 0.42), k.teal[1], 0.014)
    k.lathe((0, 1.69, 0), [(0, 0.29), (0.05, 0.2), (0.12, 0.13), (0.16, 0.05)], k.teal[0], 4, math.pi / 4)
    k.lathe((0, 1.84, 0), [(0, 0.05), (0.02, 0.055), (0.05, 0.025), (0.08, 0.035), (0.11, 0.004)], k.brass)
    for z in (-0.165, 0.165):
        emblem(k, 1.36, z, 0.3, k.teal[1])


def stone_column(k):
    """A museum column."""
    k.block((0, 0.07, 0), (0.56, 0.14, 0.56), k.stone, 0.04)
    k.lathe((0, 0.14, 0), [(0, 0.23), (0.14, 0.23), (0.22, 0.17), (1.86, 0.14), (1.94, 0.22),
                           (2.06, 0.22)], k.cream)
    k.block((0, 2.27, 0), (0.54, 0.14, 0.54), k.cream, 0.04)


def balustrade(k):
    """2 by 1, the mayor's terrace rail."""
    k.block((0, 0.06, 0), (1.84, 0.12, 0.28), k.stone, 0.03)
    k.block((0, 0.72, 0), (1.84, 0.12, 0.24), k.cream, 0.03)
    for i in range(9):
        k.lathe(((i - 4) * 0.19, 0.12, 0), [(0, 0.05), (0.1, 0.075), (0.3, 0.04), (0.54, 0.06)],
                k.cream, 8)
    for x in (-0.92, 0.92):
        k.block((x, 0.43, 0), (0.18, 0.86, 0.26), k.stone, 0.05)
        k.blob((x, 0.94, 0), (0.1, 0.1, 0.1), k.brass)


def clock_post(k):
    """The police station's clock, on a fluted post."""
    k.block((0, 0.06, 0), (0.46, 0.12, 0.46), k.stone, 0.04)
    k.lathe((0, 0.12, 0), [(0, 0.17), (0.06, 0.17), (0.12, 0.11), (0.3, 0.09), (0.34, 0.11), (0.38, 0.065), (1.35, 0.05),
                           (1.39, 0.08), (1.43, 0.05), (1.5, 0.06), (1.56, 0.13)], k.iron)
    for a in range(8):
        c, s = math.cos(a * math.pi / 4), math.sin(a * math.pi / 4)
        k.rod((c * 0.062, 0.52, s * 0.062), (c * 0.05, 1.44, s * 0.05), 0.011, k.iron)
    for side in (-1, 1):
        k.path([(side * 0.05, 1.4, 0), (side * 0.2, 1.45, 0), (side * 0.24, 1.58, 0), (side * 0.16, 1.7, 0)], [0.016] * 4, k.brass)
    k.rod((0, 2.02, -0.11), (0, 2.02, 0.11), 0.33, k.teal[1], 32)
    for side in (-1, 1):
        k.rod((0, 2.02, side * 0.1), (0, 2.02, side * 0.13), 0.30, k.brass, 32)
        k.rod((0, 2.02, side * 0.125), (0, 2.02, side * 0.138), 0.262, k.cream, 32)
        for hour in range(12):
            a = hour * math.pi / 6
            k.block((math.sin(a) * 0.222, 2.02 + math.cos(a) * 0.222, side * 0.141),
                    (0.018, 0.05 if hour % 3 == 0 else 0.028, 0.006), k.iron, 0.002, roll=a)
        k.rod((0, 2.02, side * 0.147), (0.01, 2.2, side * 0.147), 0.011, k.iron)
        k.rod((0, 2.02, side * 0.147), (side * 0.12, 1.98, side * 0.147), 0.014, k.iron)
        k.blob((0, 2.02, side * 0.15), (0.022, 0.022, 0.008), k.brass, 1, 0)
    k.lathe((0, 2.33, 0), [(0, 0.17), (0.03, 0.2), (0.06, 0.12), (0.14, 0.07), (0.2, 0.02)], k.teal[0])
    k.lathe((0, 2.52, 0), [(0, 0.02), (0.03, 0.045), (0.07, 0.045), (0.16, 0.003)], k.brass)


def police_lamp(k):
    """The blue lamp that stands outside the police station."""
    blue = buildings_glow("Blue lamp", "6FA8FF", 1.4)
    k.block((0, 0.06, 0), (0.38, 0.12, 0.38), k.stone, 0.04)
    k.lathe((0, 0.12, 0), [(0, 0.14), (0.05, 0.14), (0.1, 0.08), (0.25, 0.065), (0.29, 0.085), (0.33, 0.045), (1.2, 0.036),
                           (1.24, 0.06), (1.28, 0.035), (1.36, 0.11), (1.39, 0.13)], k.iron)
    k.lathe((0, 1.51, 0), [(0, 0.10), (0.36, 0.155)], blue, 6)
    for i in range(6):
        a = i * math.tau / 6
        k.rod((math.cos(a) * 0.105, 1.5, math.sin(a) * 0.105), (math.cos(a) * 0.162, 1.88, math.sin(a) * 0.162), 0.012, k.iron)
    k.lathe((0, 1.87, 0), [(0, 0.19), (0.03, 0.2), (0.14, 0.09), (0.18, 0.06)], k.iron, 6)
    k.lathe((0, 2.05, 0), [(0, 0.055), (0.03, 0.06), (0.05, 0.02), (0.08, 0.035), (0.13, 0.003)], k.brass)


def flower_pots(k):
    """The cluster of pots by the town's doorsteps, each planted differently."""
    k.pot(-0.2, -0.08, 1.35)
    k.vessel((0.2, 0, -0.14), [(0, 0.1), (0.015, 0.115), (0.24, 0.16)], k.teal[2])
    for i in range(11):
        a, r = i * 2.4, 0.02 + 0.011 * i
        tip = (0.2 + math.cos(a) * r * 1.9, 0.5 - 0.012 * i, -0.14 + math.sin(a) * r * 1.9)
        k.rod((0.2 + math.cos(a) * r, 0.22, -0.14 + math.sin(a) * r), tip, 0.007, k.leaf)
        k.lathe((tip[0], tip[1] - 0.01, tip[2]), [(0, 0.012), (0.025, 0.024), (0.07, 0.018), (0.1, 0.004)], k.bloom[2], 8)
    k.vessel((0.08, 0, 0.2), [(0, 0.085), (0.012, 0.095), (0.14, 0.14)], k.linen[1])
    for i in range(12):
        a = i * 2.4
        k.broad((0.08, 0.12, 0.2), (0.08 + math.cos(a) * 0.15, 0.2 + 0.05 * (i % 3), 0.2 + math.sin(a) * 0.15), 0.035, k.leaf, 0.05)
    for i in range(6):
        a = i * 1.05
        k.flower((0.08 + math.cos(a) * 0.08, 0.26, 0.2 + math.sin(a) * 0.08), 0.055, k.bloom[3])


def grow_bench(k):
    """2 by 1, a raised bench of seedling trays, for a glass room."""
    for x in (-0.82, 0.82):
        for z in (-0.28, 0.28):
            k.block((x, 0.3, z), (0.075, 0.6, 0.075), k.teal[0], 0.014)
        k.path([(x, 0.1, -0.24), (x, 0.52, 0.24)], [0.016, 0.016], k.teal[1])
    k.boards((0, 0.2, 0), (1.66, 0.03, 0.56), k.plank, 5, gap=0.03)
    k.block((0, 0.57, 0.32), (1.8, 0.07, 0.035), k.timber[2], 0.01)
    k.block((0, 0.57, -0.32), (1.8, 0.07, 0.035), k.timber[2], 0.01)
    k.boards((0, 0.62, 0), (1.86, 0.035, 0.74), k.plank, 6, gap=0.018)
    for i in range(3):
        x = (i - 1) * 0.6
        tray(k, (x, 0.64, 0), 0.52, 0.6, 3, 3, 0.1 + 0.05 * i)
    for i, x in enumerate((-0.55, -0.3, 0.45)):
        k.vessel((x, 0.215, 0.02), [(0, 0.07), (0.01, 0.08), (0.15, 0.11)], k.clay, soil=False)
        if i == 0:
            k.vessel((x, 0.26, 0.02), [(0, 0.07), (0.01, 0.08), (0.15, 0.11)], k.clay, soil=False)
    watering_can(k, (0.08, 0.215, 0.05), 0.8)


def grow_lamp(k):
    """2 by 1, two hooded lamps on a bar, to stand over a bench."""
    for x in (-0.9, 0.9):
        for z in (-1, 1):
            k.path([(x, 0.02, z * 0.26), (x, 0.06, z * 0.12), (x, 0.14, 0)], [0.022, 0.022, 0.03], k.iron)
        k.lathe((x, 0.08, 0), [(0, 0.045), (0.05, 0.05), (0.09, 0.028), (1.5, 0.024), (1.55, 0.042), (1.6, 0.03)], k.iron)
        k.path([(x, 1.36, 0), (x * 0.92, 1.46, 0), (x * 0.78, 1.62, 0)], [0.012] * 3, k.brass)
    k.rod((-0.94, 1.63, 0), (0.94, 1.63, 0), 0.024, k.iron)
    light = buildings_glow("Grow light", "E9A8FF", 1.6)
    for x in (-0.44, 0.44):
        for dx in (-0.2, 0.2):
            k.rod((x + dx, 1.62, 0), (x + dx, 1.55, 0), 0.008, k.brass)
        # A half-round hood, open below, over a glowing tube.
        k.path([(x - 0.3, 1.49, 0), (x - 0.27, 1.5, 0), (x + 0.27, 1.5, 0), (x + 0.3, 1.49, 0)], [0.06, 0.085, 0.085, 0.06], k.teal[0], 20)
        k.block((x, 1.46, 0), (0.58, 0.05, 0.22), k.teal[1], 0.016)
        k.block((x, 1.435, 0), (0.52, 0.03, 0.17), light, 0.01)


def soil_mat():
    return material("Potting soil", "3B2A1E")


def sprout(k, at, height, mats=None):
    """A seedling: a stem with a pair of seed leaves and the first true ones."""
    x, y, z = at
    turn = k.rng.uniform(0, math.pi)
    k.rod((x, y - 0.01, z), (x, y + height, z), 0.007, k.leaf)
    for level, (up, reach, wide) in enumerate(((0.55, 0.055, 0.02), (1.0, 0.07, 0.024))):
        for side in (0, math.pi):
            a = turn + side + level * math.pi / 2
            k.broad((x, y + height * up, z), (x + math.cos(a) * reach, y + height * up + 0.03, z + math.sin(a) * reach),
                    wide, mats or k.leaf, 0.015)


def nursery_table(k):
    """2 by 1, a soil trough on legs for seedlings, with pots on the shelf below."""
    soil = soil_mat()
    for x in (-0.84, 0.84):
        for z in (-0.3, 0.3):
            k.turned((x, 0, z), 0.8, 0.05, k.timber)
    k.boards((0, 0.24, 0), (1.72, 0.03, 0.56), k.plank, 4)
    k.block((0, 0.78, 0), (1.84, 0.05, 0.74), k.timber[0], 0.015)
    for z in (-0.37, 0.37):
        for i in range(2):
            k.block((0, 0.855 + i * 0.095, z), (1.88, 0.09, 0.04), k.plank[(i + (z > 0)) % 3], 0.012)
    for x in (-0.92, 0.92):
        for i in range(2):
            k.block((x, 0.855 + i * 0.095, 0), (0.04, 0.09, 0.72), k.plank[(i + 1) % 3], 0.012)
        for z in (-0.37, 0.37):
            k.block((x, 0.9, z), (0.065, 0.21, 0.065), k.timber[2], 0.014)
    k.block((0, 0.935, 0), (1.78, 0.03, 0.68), soil, 0.01)
    for z in (-0.18, 0.18):
        # Drilled rows, each heaped a little.
        k.path([(-0.84, 0.94, z), (-0.3, 0.945, z + 0.01), (0.3, 0.945, z - 0.01), (0.84, 0.94, z)], [0.05] * 4, soil, 10)
        for i in range(7):
            sprout(k, ((i - 3) * 0.25, 0.985, z), 0.07 + 0.06 * k.rng.random())
    for i, x in enumerate((-0.62, -0.3)):
        k.pot(x, 0.0, 0.8, 0.255)
    for i in range(3):
        k.vessel((0.12, 0.255 + i * 0.045, 0), [(0, 0.07), (0.01, 0.08), (0.15, 0.112)], k.clay, soil=False)
    watering_can(k, (0.52, 0.255, 0), 0.95)


def floor_planter(k):
    """1 by 1, a boarded planter of delphiniums."""
    soil = soil_mat()
    blues = [material(f"Delphinium {i}", c) for i, c in enumerate(("4C6FD0", "6F8FE0", "7C6CC8"))]
    for i in range(3):
        for z in (-0.24, 0.24):
            k.block((0, 0.1 + i * 0.105, z), (0.76, 0.1, 0.035), k.plank[(i + (z > 0)) % 3], 0.012)
        for x in (-0.38, 0.38):
            k.block((x, 0.1 + i * 0.105, 0), (0.035, 0.1, 0.48), k.plank[(i + 1) % 3], 0.012)
    for x in (-0.38, 0.38):
        for z in (-0.24, 0.24):
            k.block((x, 0.19, z), (0.065, 0.38, 0.065), k.timber[0], 0.014)
            k.blob((x, 0.39, z), (0.035, 0.03, 0.035), k.timber[2], 1, 0)
    k.block((0, 0.32, 0), (0.72, 0.03, 0.44), soil, 0.008)
    for i in range(7):
        x, z = (i - 3) * 0.1, 0.08 if i % 2 else -0.08
        top = 0.86 + 0.2 * k.rng.random()
        lean = k.rng.uniform(-0.03, 0.03)
        k.path([(x, 0.32, z), (x + lean, top, z)], [0.01, 0.005], k.leaf)
        for n in range(6):
            a = n * math.tau / 6 + i
            k.broad((x, 0.34, z), (x + math.cos(a) * 0.12, 0.42 + 0.03 * (n % 2), z + math.sin(a) * 0.12), 0.03, k.ivy, 0.04)
        # Florets spiralling up the spike, smaller toward the tip.
        for n in range(17):
            t = n / 16
            a, h = n * 2.4, 0.52 + (top - 0.52) * t
            r = 0.048 * (1 - 0.75 * t)
            k.blob((x + lean * t + math.cos(a) * r, h, z + math.sin(a) * r), (0.03 - 0.018 * t,) * 3, blues[(i + n // 6) % 3], 1, 0)


def seed_shelf(k):
    """2 by 1, a tall open shelf of jars, pots and seed packets."""
    rows = (0.1, 0.5, 0.9, 1.28)
    for x in (-0.86, 0.86):
        k.block((x, 0.79, 0), (0.05, 1.56, 0.36), k.timber[2], 0.012)
    k.boards((0, 0.8, -0.17), (1.68, 1.48, 0.02), k.plank, 9, "y", 0.004, 0.004)
    for y in rows:
        k.block((0, y, 0), (1.68, 0.035, 0.35), k.plank[0], 0.008)
        k.block((0, y, 0.175), (1.66, 0.05, 0.02), k.plank[2], 0.008)
    k.block((0, 1.575, 0), (1.84, 0.045, 0.42), k.timber[0], 0.014)
    k.block((0, 0.04, 0), (1.74, 0.08, 0.36), k.timber[1], 0.012)
    glazes = (k.clay, k.linen[1], k.teal[2], k.clay, k.linen[2], k.tile[1])
    for i in range(6):
        k.jar(((i - 2.5) * 0.265, 0.518, 0), 0.26 if i % 2 else 0.3, glazes[i])
    # Stacked clay pots, a can and a sack of soil at the foot.
    for i, x in enumerate((-0.66, -0.4)):
        for n in range(3 - i):
            k.vessel((x, 0.118 + n * 0.05, 0), [(0, 0.075), (0.01, 0.085), (0.15, 0.115)], k.clay, soil=False)
    watering_can(k, (-0.02, 0.118, 0.02), 1.0)
    k.cushion((0.52, 0.24, 0), (0.4, 0.24, 0.26), k.linen[1], 0.4, sag=0.12)
    # Seedlings, then packets of seed standing in their boxes.
    for i in range(5):
        x = (i - 2) * 0.32
        k.vessel((x, 0.918, 0), [(0, 0.06), (0.01, 0.07), (0.11, 0.095)], glazes[(i + 1) % 6])
        sprout(k, (x, 1.02, 0), 0.09 + 0.03 * (i % 2))
    for i in range(4):
        x = (i - 1.5) * 0.4
        k.block((x, 1.33, 0.09), (0.32, 0.07, 0.02), k.timber[2], 0.006)
        k.block((x, 1.305, 0), (0.32, 0.015, 0.2), k.timber[2], 0.004)
        for n in range(4):
            k.block((x - 0.11 + n * 0.073, 1.38, 0.05 - 0.02 * (n % 2)), (0.066, 0.13, 0.008), k.linen[(n + i) % 3], 0.003, pitch=-0.12)
            k.blob((x - 0.11 + n * 0.073, 1.395, 0.066 - 0.02 * (n % 2)), (0.017, 0.017, 0.004),
                   (k.bloom[0], k.bloom[3], k.red[0], k.leaf[1])[(n + i) % 4], 1, 0)


def potting_bench(k):
    """2 by 1, a work bench with a tool rail, soil and pots. Its top stays mostly clear."""
    soil = soil_mat()
    for x in (-0.84, 0.84):
        for z in (-0.27, 0.27):
            k.block((x, 0.44, z), (0.08, 0.88, 0.08), k.timber[0], 0.016)
        k.block((x, 0.2, 0), (0.05, 0.07, 0.5), k.timber[2], 0.012)
    k.block((0, 0.8, 0.29), (1.6, 0.09, 0.035), k.timber[2], 0.012)
    k.boards((0, 0.895, 0), (1.9, 0.05, 0.7), k.plank, 5, bevel=0.014)
    k.boards((0, 0.25, 0), (1.72, 0.03, 0.5), k.plank, 4)
    k.block((0, 1.0, -0.33), (1.9, 0.16, 0.03), k.timber[2], 0.012)
    for x in (-0.94, 0.94):
        k.block((x, 0.98, -0.2), (0.03, 0.12, 0.28), k.timber[2], 0.012)
    # Hand tools hung on the back board.
    for i, x in enumerate((-0.2, 0.0, 0.2)):
        k.lathe((x, 0.98, -0.3), [(0, 0.012), (0.03, 0.017), (0.09, 0.014), (0.1, 0.006)], k.red[0] if i % 2 else k.timber[0])
        k.block((x, 0.94, -0.3), (0.045 if i % 2 else 0.03, 0.09, 0.01), k.iron, 0.004)
    # A crate of soil and a scoop at one end, pots at the other.
    for z in (-0.13, 0.17):
        k.block((-0.68, 0.98, z), (0.38, 0.12, 0.02), k.plank[2], 0.008)
    for x in (-0.87, -0.49):
        k.block((x, 0.98, 0.02), (0.02, 0.12, 0.3), k.plank[2], 0.008)
    k.blob((-0.68, 1.0, 0.02), (0.18, 0.06, 0.14), soil, 2, 0.16)
    k.path([(-0.62, 1.05, 0.08), (-0.55, 1.12, 0.14), (-0.5, 1.16, 0.18)], [0.03, 0.012, 0.016], k.iron)
    for n in range(3):
        k.vessel((0.72, 0.92 + n * 0.045, -0.1), [(0, 0.075), (0.01, 0.085), (0.15, 0.115)], k.clay, soil=False)
    k.pot(0.72, 0.17, 0.75, 0.92)
    k.cushion((-0.5, 0.37, 0), (0.5, 0.22, 0.34), k.linen[1], 0.42, sag=0.1)
    k.cushion((-0.5, 0.54, 0), (0.44, 0.18, 0.3), k.linen[0], 0.42, sag=0.12)
    for i, x in enumerate((0.1, 0.38, 0.64)):
        k.vessel((x, 0.265, 0), [(0, 0.085), (0.01, 0.095), (0.17, 0.13)], (k.clay, k.teal[2], k.clay)[i], soil=i == 1)


def herb_cauldron(k):
    """1 by 1, an iron cauldron on three feet, planted with herbs."""
    for i in range(3):
        a = i * math.tau / 3 + 0.5
        k.path([(math.sin(a) * 0.3, 0, math.cos(a) * 0.3), (math.sin(a) * 0.24, 0.1, math.cos(a) * 0.24)], [0.03, 0.05], k.iron)
    k.vessel((0, 0.05, 0), [(0, 0.08), (0.03, 0.2), (0.1, 0.33), (0.2, 0.4), (0.3, 0.39), (0.38, 0.32), (0.44, 0.35)], k.iron)
    for h in (0.2, 0.26):
        k.lathe((0, h, 0), [(0, 0.398), (0.008, 0.41), (0.016, 0.398)], k.iron)
    for s in (-1, 1):
        k.path([(s * 0.39, 0.36, -0.07), (s * 0.47, 0.34, -0.05), (s * 0.47, 0.34, 0.05), (s * 0.39, 0.36, 0.07)], [0.016] * 4, k.brass)
    top = 0.47
    for x, z, size in ((-0.15, 0.05, 0.12), (0.03, 0.18, 0.1)):
        k.blob((x, top + size * 0.8, z), (size, size * 0.9, size), k.leaf, 2)
    for n in range(8):
        a, r = n * 2.4, 0.012 * n
        foot = (0.14 + math.cos(a) * r, top - 0.02, -0.06 + math.sin(a) * r)
        k.frond(foot, (foot[0] + math.cos(a) * 0.07, top + 0.33 - 0.015 * n, foot[2] + math.sin(a) * 0.07), 0.045, k.ivy, 0, 9)
    for n in range(8):
        a, r = n * 2.4, 0.012 * n
        foot = (-0.06 + math.cos(a) * r, top - 0.02, -0.17 + math.sin(a) * r)
        tip = (foot[0] + math.cos(a) * 0.05, top + 0.26 - 0.01 * n, foot[2] + math.sin(a) * 0.05)
        k.rod(foot, tip, 0.006, k.leaf)
        k.lathe((tip[0], tip[1] - 0.01, tip[2]), [(0, 0.012), (0.025, 0.022), (0.06, 0.017), (0.09, 0.004)], k.bloom[2], 8)
    for i in range(3):
        k.rod((0.16 + i * 0.04, top - 0.02, 0.16 - i * 0.04), (0.2 + i * 0.05, top + 0.13, 0.2 - i * 0.06), 0.006, k.leaf)
        k.flower((0.2 + i * 0.05, top + 0.14, 0.2 - i * 0.06), 0.06, k.bloom[3])


def bulb_lamp(k):
    """1 by 1, a woven lantern hung from a crook."""
    k.lathe((0, 0, 0), [(0, 0.2), (0.03, 0.21), (0.06, 0.16), (0.1, 0.07), (0.16, 0.05), (0.2, 0.065), (0.24, 0.035), (1.8, 0.028)], k.timber[0])
    crook = [(0, 1.78, 0), (0.0, 2.0, 0), (0.06, 2.16, 0), (0.2, 2.21, 0), (0.32, 2.15, 0), (0.34, 2.06, 0)]
    k.path(crook, [0.028, 0.028, 0.026, 0.023, 0.02, 0.022], k.timber[0])
    for y in (0.9, 1.7):
        k.lathe((0, y, 0), [(0, 0.032), (0.01, 0.042), (0.05, 0.042), (0.06, 0.032)], k.brass)
    k.rod((0.34, 2.06, 0), (0.34, 1.98, 0), 0.007, k.iron)
    amber = buildings_glow("Bulb lamp", "FFC24A", 2.4)
    k.lathe((0.34, 1.6, 0), [(0, 0.05), (0.06, 0.11), (0.16, 0.135), (0.27, 0.11), (0.34, 0.05)], amber)
    # Split cane over the light: hoops round it and ribs down it.
    cage = ((0, 0.06), (0.06, 0.122), (0.16, 0.148), (0.27, 0.122), (0.35, 0.055))
    for h, r in cage:
        k.path([(0.34 + math.cos(a) * r, 1.6 + h, math.sin(a) * r) for a in (i * math.tau / 20 for i in range(21))],
               [0.008] * 21, k.plank[2])
    for i in range(10):
        a = math.tau * i / 10
        k.path([(0.34 + math.cos(a) * r, 1.6 + h, math.sin(a) * r) for h, r in cage], [0.007] * 5, k.plank[0])
    k.lathe((0.34, 1.93, 0), [(0, 0.08), (0.012, 0.085), (0.05, 0.03), (0.06, 0.012)], k.timber[2])
    k.path([(0.34, 1.6, 0), (0.34, 1.52, 0), (0.34, 1.44, 0)], [0.006, 0.016, 0.004], k.red[1])


def vine_trellis(k):
    """1 by 1, a fan trellis in a planter, climbed by ivy and roses."""
    soil = soil_mat()
    for z in (-0.13, 0.13):
        k.boards((0, 0.13, z), (0.92, 0.24, 0.03), k.plank, 1)
        k.block((0, 0.26, z), (0.98, 0.035, 0.05), k.timber[2], 0.01)
    for x in (-0.46, 0.46):
        k.block((x, 0.14, 0), (0.04, 0.28, 0.3), k.timber[2], 0.012)
    k.block((0, 0.225, 0), (0.9, 0.02, 0.24), soil, 0.006)
    for i in range(5):
        x = (i - 2) * 0.1
        k.path([(x, 0.2, 0), (x * 1.5, 1.0, 0), (x * 2.05, 1.84 - abs(i - 2) * 0.06, 0)], [0.017, 0.016, 0.014], k.timber[i % 3])
        k.blob((x * 2.05, 1.86 - abs(i - 2) * 0.06, 0), (0.022, 0.026, 0.022), k.timber[2], 1, 0)
    for y, w in ((0.55, 0.27), (0.9, 0.33), (1.25, 0.38), (1.6, 0.43)):
        k.path([(-w, y - 0.02, 0.015), (0, y + 0.02, 0.015), (w, y - 0.02, 0.015)], [0.013] * 3, k.plank[1])
    k.creeper([(-0.2, 0.22, 0.04), (-0.3, 0.7, 0.04), (-0.18, 1.2, 0.04), (-0.32, 1.7, 0.04)], (0, 0.2, 1), 0.11, None, 75, 0.075)
    k.creeper([(0.2, 0.22, 0.04), (0.12, 0.7, 0.04), (0.3, 1.1, 0.04), (0.16, 1.6, 0.04)], (0, 0.2, 1), 0.11, None, 75, 0.075)
    rose = material("Climbing rose", "D8567F")
    for i in range(15):
        x = (-0.25 if i % 2 else 0.2) + k.rng.uniform(-0.12, 0.12)
        k.flower((x, 0.42 + i * 0.09, 0.11), 0.07, rose if i % 3 else k.linen[2], petals=8)


def glazed_urn(k):
    """1 by 1, a tall two-handled jar, its glaze run over bare clay."""
    glaze = material("Urn glaze", "3E6F78", 0.35)
    k.lathe((0, 0, 0), [(0, 0.13), (0.02, 0.145), (0.05, 0.13), (0.16, 0.2), (0.32, 0.265)], k.clay)
    k.lathe((0, 0.30, 0), [(0, 0.262), (0.02, 0.278), (0.14, 0.292), (0.28, 0.26), (0.4, 0.175), (0.48, 0.13), (0.55, 0.125),
                           (0.6, 0.165), (0.625, 0.18), (0.64, 0.165), (0.62, 0.135), (0.5, 0.11)], glaze)
    # Where the glaze ran.
    for i in range(11):
        a = i * math.tau / 11 + 0.2 * math.sin(i * 5)
        long = 0.05 + 0.06 * abs(math.sin(i * 2.3))
        c, s = math.cos(a), math.sin(a)
        k.path([(c * 0.262, 0.335, s * 0.262), (c * 0.25, 0.30 - long * 0.4, s * 0.25), (c * (0.255 - long * 0.5), 0.30 - long, s * (0.255 - long * 0.5))],
               [0.032, 0.024, 0.016], glaze, 10)
    for y, r in ((0.44, 0.293), (0.5, 0.288)):
        k.lathe((0, y, 0), [(0, r - 0.004), (0.006, r + 0.006), (0.012, r - 0.004)], k.linen[1])
    for i in range(14):
        a = i * math.tau / 14
        k.blob((math.cos(a) * 0.291, 0.477, math.sin(a) * 0.291), (0.014,) * 3, k.linen[2], 1, 0)
    for side in (-1, 1):
        k.path([(side * 0.13, 0.86, 0), (side * 0.24, 0.88, 0), (side * 0.28, 0.78, 0), (side * 0.23, 0.63, 0)], [0.02, 0.022, 0.022, 0.026], glaze)


# The rest are made in model-garden.py.
PIECES = (
    garden_arch,
    picket_fence,
    picket_span,
    iron_fence, ranch_fence, park_bench,
    leaf_sign, bud_counter, kush_planter, leaf_lantern,
    town_gate,
    stone_column, balustrade, clock_post, police_lamp, flower_pots,
    grow_bench, grow_lamp,
    nursery_table, floor_planter, seed_shelf, potting_bench,
    herb_cauldron, bulb_lamp, vine_trellis, glazed_urn,
)

(assets / "yard").mkdir(exist_ok=True)
# Names after `--` rebuild only those pieces.
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
for seed, build in enumerate(PIECES):
    if wanted and build.__name__.replace("_", "-") not in wanted:
        continue
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(seed + 41)
    # The farm kit names its woods differently from the shop kit the decor uses.
    kit.pine = kit.timber[1]
    kit.walnut = kit.timber[0]
    kit.ink = kit.iron
    kit.honey = kit.brass
    build(kit)
    name = build.__name__.replace("_", "-")
    kit.c.build(name)
    piece = bpy.data.objects[name]
    bpy.context.view_layer.objects.active = piece
    piece.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(assets / "yard" / (name + ".glb")), export_format="GLB"
    )
    piece.data.calc_loop_triangles()
    print("triangles", name, len(piece.data.loop_triangles))
