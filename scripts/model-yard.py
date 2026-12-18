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


def garden_arch(k):
    """2 by 1, the walkway runs through along Z."""
    for x in (-0.82, 0.82):
        box(k, (x, 1.0, 0), (0.14, 2.0, 0.14), k.pine, 0.02)
        box(k, (x, 0.04, 0), (0.32, 0.08, 0.5), k.walnut, 0.015)
    for j in range(11):
        a = math.pi * j / 10
        x, y = 0.82 * math.cos(a), 1.98 + 0.5 * math.sin(a)
        box(k, (x, y, 0), (0.2, 0.12, 0.13), k.pine, 0.02, roll=a)
        if j % 2:
            k.blob((x, y + 0.06, 0.08), (0.09, 0.07, 0.09), k.bloom, 1, 0.3)
    for x in (-0.74, 0.74):
        for y in (0.5, 1.1, 1.7):
            k.blob((x, y, 0.1), (0.11, 0.09, 0.08), k.leaf, 1, 0.3)
    flowers(k, (0, 0.05, 0), 0.7, 0.5, 13)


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
    """Half a run, from a hex's middle out to its +X side; `yard.rs` turns one to each
    neighbour. The post is six sided so that arms sharing it lie exactly over it."""
    k.rod((0, 0, 0), (0, 0.9, 0), 0.065, k.timber[1], 6)
    k.lathe((0, 0.9, 0), [(0, 0.08), (0.06, 0.02)], k.timber[1], 6)
    for y in (0.28, 0.66):
        box(k, (0.23, y, 0), (0.46, 0.09, 0.06), k.pine, 0.012)
    for x in (0.153, 0.307, 0.46):
        box(k, (x, 0.42, 0), (0.1, 0.8, 0.05), k.cream, 0.01)
        k.lathe((x, 0.82, 0), [(0, 0.06), (0.05, 0.01)], k.cream, 4, yaw=math.pi / 4)
    flowers(k, (0.27, 0.02, 0.13), 0.1, 0.28, 3)


def picket_span(k):
    """The longer run a fence makes to one two hexes off, halfway of it."""
    half = 0.46 * math.sqrt(3)
    for y in (0.28, 0.66):
        box(k, (half / 2, y, 0), (half, 0.09, 0.06), k.pine, 0.012)
    for i in range(1, 6):
        x = half * i / 5
        box(k, (x, 0.42, 0), (0.1, 0.8, 0.05), k.cream, 0.01)
        k.lathe((x, 0.82, 0), [(0, 0.06), (0.05, 0.01)], k.cream, 4, yaw=math.pi / 4)
    flowers(k, (0.45, 0.02, -0.13), 0.12, 0.26, 4)


def iron_fence(k):
    k.rod((0, 0, 0), (0, 0.92, 0), 0.055, k.iron, 8)
    k.blob((0, 0.94, 0), (0.075, 0.075, 0.075), k.brass, 1)
    for y in (0.18, 0.72):
        box(k, (0.23, y, 0), (0.46, 0.055, 0.05), k.iron)
    for x in (0.15, 0.31):
        k.rod((x, 0.08, 0), (x, 0.81, 0), 0.022, k.iron)
        k.lathe((x, 0.8, 0), [(0, 0.02), (0.04, 0.052), (0.13, 0.003)], k.brass, 4)


def ranch_fence(k):
    box(k, (0, 0.43, 0), (0.12, 0.86, 0.12), k.walnut)
    box(k, (0, 0.87, 0), (0.15, 0.06, 0.15), k.cream)
    for y in (0.24, 0.68):
        box(k, (0.23, y, 0), (0.46, 0.12, 0.065), k.cream)
    for y, slope in ((0.35, 0.45), (0.57, -0.45)):
        box(k, (0.23, y, 0), (0.51, 0.065, 0.045), k.teal, roll=slope)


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
    k.lathe((0, 0, 0), [(0, 0.2), (0.39, 0.31), (0.41, 0.33), (0.46, 0.33)], k.red[0])
    k.rod((0, 0.45, 0), (0, 1.38, 0), 0.035, k.leaf)
    for i in range(9):
        a = i * 2.4
        h = 0.56 + i * 0.09
        r = 0.39 - i * 0.034
        tip = (math.sin(a) * r, h + 0.2, math.cos(a) * r)
        k.rod((0, h, 0), tip, 0.021, k.leaf)
        k.blob(tip, (0.075, 0.13, 0.075), k.leaf, 1, 0.38)
    for i in range(3):
        emblem(k, 0.62 + i * 0.28, 0.24 - i * 0.06, 0.48 - i * 0.09, k.leaf[i])


def leaf_lantern(k):
    k.lathe((0, 0, 0), [(0, 0.26), (0.13, 0.23), (0.23, 0.07), (1.15, 0.065)], k.iron)
    box(k, (0, 1.45, 0), (0.6, 0.63, 0.28), k.glass)
    for y in (1.13, 1.78):
        box(k, (0, y, 0), (0.7, 0.08, 0.36), k.teal)
    for z in (-0.17, 0.17):
        emblem(k, 1.36, z, 0.35, k.teal[1])
    k.blob((0, 1.88, 0), (0.09, 0.1, 0.09), k.brass, 1)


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
    """The police station's clock, on a post."""
    k.block((0, 0.12, 0), (0.42, 0.24, 0.42), k.stone, 0.06)
    k.rod((0, 0.2, 0), (0, 1.72, 0), 0.06, k.iron, 8)
    k.block((0, 2.04, 0), (0.6, 0.66, 0.2), k.teal, 0.05)
    for side in (-1, 1):
        k.rod((0, 2.04, side * 0.09), (0, 2.04, side * 0.125), 0.25, k.brass, 24)
        k.rod((0, 2.04, side * 0.12), (0, 2.04, side * 0.14), 0.215, k.cream, 24)
        k.rod((0, 2.04, side * 0.145), (0, 2.19, side * 0.145), 0.018, k.iron)
        k.rod((0, 2.04, side * 0.145), (side * 0.11, 2.04, side * 0.145), 0.022, k.iron)
    k.lathe((0, 2.37, 0), [(0, 0.4), (0.06, 0.4), (0.3, 0.02)], k.tile, 4, math.pi / 4)
    k.blob((0, 2.72, 0), (0.06, 0.06, 0.06), k.brass)


def police_lamp(k):
    """The blue lamp that stands outside the police station."""
    blue = buildings_glow("Blue lamp", "6FA8FF", 1.4)
    k.block((0, 0.1, 0), (0.34, 0.2, 0.34), k.stone, 0.05)
    k.rod((0, 0.18, 0), (0, 1.5, 0), 0.055, k.iron, 8)
    k.block((0, 1.7, 0), (0.28, 0.36, 0.28), blue, 0.05)
    for y in (1.5, 1.9):
        k.block((0, y, 0), (0.36, 0.06, 0.36), k.iron, 0.015)
    k.lathe((0, 1.93, 0), [(0, 0.2), (0.18, 0.03)], k.iron, 4, math.pi / 4)
    k.blob((0, 2.15, 0), (0.05, 0.05, 0.05), k.brass)


def flower_pots(k):
    """The cluster of pots by the town's doorsteps."""
    k.pot(-0.2, -0.06, 1.25)
    k.pot(0.2, -0.14, 0.95)
    k.pot(0.08, 0.2, 0.78)


def grow_bench(k):
    """2 by 1, a raised bench of seedling trays, for a glass room."""
    for x in (-0.8, 0.8):
        for z in (-0.26, 0.26):
            k.block((x, 0.3, z), (0.09, 0.6, 0.09), k.teal, 0.02)
    k.block((0, 0.2, 0), (1.7, 0.05, 0.6), k.plank, 0.012)
    k.block((0, 0.62, 0), (1.84, 0.08, 0.72), k.plank, 0.02)
    for i in range(3):
        x = (i - 1) * 0.58
        k.block((x, 0.73, 0), (0.52, 0.15, 0.62), k.clay, 0.025)
        k.block((x, 0.81, 0), (0.44, 0.04, 0.54), k.timber[1], 0.008)
        for u in (-0.11, 0.11):
            for w in (-0.15, 0.15):
                high = 0.82 + 0.11 + k.rng.uniform(0, 0.09)
                k.rod((x + u, 0.82, w), (x + u, high, w), 0.012, k.leaf)
                for turn in range(5):
                    a = turn * math.tau / 5 + i
                    k.leaf_at((x + u, high, w), (math.cos(a), 0.7, math.sin(a)), 0.07, k.ivy)


def grow_lamp(k):
    """2 by 1, a lamp bar on two posts, to stand over a bench."""
    for x in (-0.9, 0.9):
        k.block((x, 0.05, 0), (0.18, 0.1, 0.5), k.iron, 0.02)
        k.rod((x, 0.08, 0), (x, 1.62, 0), 0.028, k.iron, 8)
    k.rod((-0.9, 1.62, 0), (0.9, 1.62, 0), 0.028, k.iron, 8)
    for x in (-0.45, 0.45):
        k.block((x, 1.53, 0), (0.6, 0.09, 0.3), k.cream, 0.025)
        k.block((x, 1.47, 0), (0.52, 0.04, 0.24), buildings_glow("Grow light", "E9A8FF", 1.6), 0.01)


def soil_mat():
    return material("Potting soil", "3B2A1E")


def sprout(k, at, height, mats=None):
    """A seedling: a stem with a pair of leaves."""
    x, y, z = at
    k.rod((x, y, z), (x, y + height, z), 0.011, k.leaf)
    for side in (-1, 1):
        k.leaf_at((x, y + height, z), (side, 0.5, 0.2 * side), 0.06, mats or k.ivy)


def nursery_table(k):
    """2 by 1, a soil trough on legs for seedlings, with pots on the shelf below."""
    soil = soil_mat()
    for x in (-0.82, 0.82):
        for z in (-0.28, 0.28):
            box(k, (x, 0.42, z), (0.09, 0.84, 0.09), k.timber[1], 0.02)
    box(k, (0, 0.24, 0), (1.74, 0.04, 0.5), k.plank, 0.01)
    # The trough: a floor, four boards and the soil in it.
    box(k, (0, 0.78, 0), (1.84, 0.05, 0.74), k.timber[0], 0.015)
    for z in (-0.37, 0.37):
        box(k, (0, 0.9, z), (1.88, 0.2, 0.05), k.timber[1], 0.015)
    for x in (-0.92, 0.92):
        box(k, (x, 0.9, 0), (0.05, 0.2, 0.74), k.timber[1], 0.015)
    box(k, (0, 0.95, 0), (1.76, 0.04, 0.66), soil, 0.01)
    for row, z in enumerate((-0.17, 0.17)):
        for i in range(6):
            sprout(k, ((i - 2.5) * 0.28, 0.97, z), 0.14 + 0.1 * k.rng.random())
    box(k, (0.55, 1.0, 0.28), (0.04, 0.05, 0.22), k.iron, 0.01, yaw=0.6)
    for i, x in enumerate((-0.6, -0.2, 0.3, 0.65)):
        k.pot(x, 0.0, 0.8, 0.0 + 0.26)


def floor_planter(k):
    """1 by 1, a planter box with tall blue flowers."""
    soil = soil_mat()
    blue = material("Delphinium", "4C6FE0")
    box(k, (0, 0.17, 0), (0.78, 0.34, 0.5), k.timber[1], 0.02)
    box(k, (0, 0.34, 0), (0.7, 0.03, 0.42), soil, 0.008)
    for i in range(5):
        x = (i - 2) * 0.15
        top = 0.8 + 0.2 * k.rng.random()
        k.rod((x, 0.34, 0.02), (x, top, 0.02), 0.014, k.leaf)
        for j in range(5):
            k.blob((x, 0.45 + (top - 0.45) * j / 4, 0.02), (0.045, 0.05, 0.045), blue, 1, 0.3)
        for turn in range(4):
            a = turn * math.tau / 4 + i
            k.leaf_at((x, 0.42, 0.02), (math.cos(a), 0.4, math.sin(a)), 0.09, k.ivy)


def seed_shelf(k):
    """2 by 1, a tall open shelf of jars, pots and seed tins."""
    for x in (-0.85, 0.85):
        box(k, (x, 0.78, 0), (0.07, 1.56, 0.34), k.timber[1], 0.015)
    for y in (0.1, 0.5, 0.9, 1.3, 1.55):
        box(k, (0, y, 0), (1.78, 0.05, 0.36), k.plank, 0.01)
    box(k, (0, 0.8, -0.16), (1.7, 1.5, 0.03), k.timber[0], 0.01)
    jar = material("Seed jar", "D7E4D0", 0.15)
    for shelf, y in enumerate((0.125, 0.525, 0.925)):
        for i in range(5):
            x = (i - 2) * 0.34 + 0.05 * (shelf % 2)
            k.lathe((x, y, 0.0), [(0, 0.07), (0.16, 0.08), (0.2, 0.05)],
                    [k.clay if (i + shelf) % 2 else jar], 10)
            box(k, (x, y + 0.2, 0), (0.09, 0.03, 0.09), k.brass, 0.008)
    for i in range(4):
        x = (i - 1.5) * 0.4
        box(k, (x, 1.36, 0.02), (0.24, 0.12, 0.2), k.cream, 0.015)
        box(k, (x, 1.37, 0.125), (0.16, 0.06, 0.01), k.bloom[i % 4], 0.004)


def potting_bench(k):
    """2 by 1, a work bench with stacked pots, a bag of soil and a trowel."""
    soil = soil_mat()
    for x in (-0.82, 0.82):
        for z in (-0.25, 0.25):
            box(k, (x, 0.43, z), (0.09, 0.86, 0.09), k.timber[1], 0.02)
    box(k, (0, 0.88, 0), (1.9, 0.07, 0.68), k.plank, 0.02)
    box(k, (0, 0.28, 0), (1.74, 0.05, 0.5), k.plank, 0.01)
    box(k, (-0.66, 0.4, 0), (0.46, 0.2, 0.34), soil, 0.04)
    for i in range(3):
        k.pot(-0.25 + i * 0.01, 0.0, 0.85 - 0.1 * i, 0.92 + 0.14 * i)
    for i, x in enumerate((0.25, 0.5, 0.75)):
        k.pot(x, 0.1 - 0.1 * (i % 2), 0.7, 0.92)
    box(k, (-0.62, 1.0, 0.05), (0.42, 0.2, 0.28), material("Soil sack", "B79B6B"), 0.05)
    box(k, (0.1, 0.93, -0.22), (0.04, 0.02, 0.2), k.iron, 0.005, yaw=0.5)
    for i in range(3):
        box(k, (-0.4 + i * 0.4, 0.4, 0.04), (0.1, 0.12, 0.1), k.clay, 0.015)


def herb_cauldron(k):
    """1 by 1, an iron cauldron planted with herbs."""
    soil = soil_mat()
    k.lathe((0, 0.0, 0), [(0, 0.1), (0.07, 0.3), (0.22, 0.42), (0.4, 0.4), (0.46, 0.34)], k.iron, 16)
    for x in (-0.36, 0.36):
        box(k, (x, 0.34, 0), (0.06, 0.06, 0.1), k.iron, 0.01)
    k.lathe((0, 0.44, 0), [(0, 0.34), (0.02, 0.33)], soil, 14)
    for i in range(7):
        a = i * 2.4
        r = 0.05 + 0.04 * i
        base = (math.sin(a) * r, 0.46, math.cos(a) * r)
        k.rod(base, (base[0], 0.46 + 0.28 + 0.06 * (i % 3), base[2]), 0.014, k.leaf)
        k.blob((base[0], 0.8 + 0.04 * (i % 3), base[2]), (0.09, 0.07, 0.09), k.leaf, 1, 0.3)
    for i in range(3):
        k.blob((math.sin(i * 2.1) * 0.15, 0.9, math.cos(i * 2.1) * 0.15), (0.045,) * 3, k.bloom, 1)


def bulb_lamp(k):
    """1 by 1, a pole with a woven bulb lantern hung from a hook."""
    k.lathe((0, 0, 0), [(0, 0.2), (0.07, 0.16), (0.14, 0.05), (1.9, 0.045)], k.iron, 10)
    k.path([(0, 1.9, 0), (0, 2.1, 0), (0.22, 2.2, 0), (0.3, 2.08, 0)], [0.03, 0.03, 0.03, 0.025], k.iron)
    amber = buildings_glow("Bulb lamp", "FFC24A", 2.4)
    k.lathe((0.3, 1.58, 0), [(0, 0.03), (0.1, 0.12), (0.26, 0.16), (0.4, 0.1), (0.5, 0.03)], amber, 12)
    for i in range(8):
        a = math.tau * i / 8
        k.rod((0.3 + math.cos(a) * 0.03, 2.08, math.sin(a) * 0.03),
              (0.3 + math.cos(a) * 0.14, 1.78, math.sin(a) * 0.14), 0.01, k.iron)
    k.rod((0.3, 2.08, 0), (0.3, 2.02, 0), 0.02, k.brass)


def vine_trellis(k):
    """1 by 1, a wooden lattice with ivy and pink blooms."""
    for x in (-0.42, 0.42):
        box(k, (x, 0.95, 0), (0.07, 1.9, 0.07), k.timber[1], 0.015)
    for y in (0.15, 0.7, 1.25, 1.85):
        box(k, (0, y, 0), (0.9, 0.05, 0.05), k.timber[1], 0.01)
    for i in range(4):
        box(k, (-0.3 + i * 0.2, 1.0, 0), (0.03, 1.7, 0.03), k.plank, 0.005, roll=0.0)
    box(k, (0, 0.04, 0), (1.0, 0.08, 0.34), k.stone[0], 0.02)
    pink = material("Climbing rose", "D8567F")
    for i in range(14):
        x = k.rng.uniform(-0.4, 0.4)
        y = 0.3 + 1.5 * i / 13
        k.blob((x, y, 0.04), (0.12, 0.09, 0.07), k.ivy, 1, 0.3)
        if i % 2:
            k.blob((x + 0.08, y + 0.05, 0.08), (0.05, 0.05, 0.04), pink, 1, 0.2)


def glazed_urn(k):
    """1 by 1, a tall glazed urn with a woven brass band."""
    glaze = material("Urn glaze", "8E5A3A", 0.4)
    k.lathe((0, 0, 0), [(0, 0.14), (0.12, 0.22), (0.4, 0.3), (0.62, 0.26), (0.78, 0.14),
                        (0.88, 0.17), (0.92, 0.2)], glaze, 16)
    k.lathe((0, 0.36, 0), [(0, 0.302), (0.05, 0.304), (0.1, 0.3)], k.brass, 16)
    for i in range(16):
        a = math.tau * i / 16
        box(k, (math.sin(a) * 0.3, 0.4, math.cos(a) * 0.3), (0.04, 0.04, 0.02), k.brass, 0.004, yaw=a)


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
