"""Build the fish that can be caught, one whole mesh each.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-catch.py

Painted portraits are built separately by cut-catch-art.py.
"""
import importlib.util
import math
from pathlib import Path

import bpy
from mathutils import Vector

spec = importlib.util.spec_from_file_location("reef", Path(__file__).with_name("model-reef.py"))
reef = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reef)
rgb, mix, smooth, fbm, cells = reef.rgb, reef.mix, reef.smooth, reef.fbm, reef.cells
reef.out = reef.root / "assets/farm/catch"


def counter(top, side, belly, stripes=0.0, spots=0.0, stripe_color="141c1c"):
    """Dark back, pale belly, with upright bars or freckles."""
    top, side, belly, mark = rgb(top), rgb(side), rgb(belly), rgb(stripe_color)

    def paint(u, up, p):
        c = mix(side, top, smooth(0.0, 0.7, up))
        c = mix(c, belly, smooth(-0.15, -0.8, up))
        c = mix(c, c * 0.85, fbm(p, 14.0))
        if stripes:
            bar = smooth(0.55, 0.95, math.sin(u * stripes)) * smooth(-0.4, 0.3, up) * smooth(0.2, 0.3, u)
            c = mix(c, mark, bar * 0.8)
        if spots:
            near, _ = cells(p, spots)
            c = mix(c, mark, smooth(0.28, 0.1, near) * smooth(-0.5, 0.2, up))
        return c

    return paint


def plain(model):
    pass


def whiskers(model):
    for side in (-1, 1):
        for drop, length in ((-0.02, 0.16), (-0.05, 0.09)):
            path = reef.curve(
                Vector((side * 0.022, -0.21, drop)),
                Vector((side * 0.10, -0.24, drop)),
                Vector((side * 0.11, -0.20 + length, drop - 0.05)),
                8,
            )
            model.tube(path, lambda t: 0.006 * (1 - t) + 0.0015, lambda t, v, p: rgb("2a2418"), sides=6)


def bill(model):
    model.tube(
        [Vector((0, -0.215, 0.012)), Vector((0, -0.31, 0.012)), Vector((0, -0.42, 0.014))],
        lambda t: 0.016 * (1 - t) + 0.002,
        lambda t, v, p: rgb("1a2438"),
        sides=8,
    )


def koi(u, up, p):
    gold, pale, red = rgb("f2a81d"), rgb("fbe6a2"), rgb("e2501a")
    c = mix(gold, pale, smooth(0.35, 0.8, fbm(p, 11.0) + 0.4))
    return mix(c, red, smooth(0.18, 0.28, fbm(p + Vector((3, 1, 2)), 8.0)) * smooth(-0.3, 0.3, up))


# model, height, width, paint, fin, fin edge, dorsal, long fins, extra
FISH = [
    ("perch", 0.115, 0.050, counter("3c4a18", "9a9a34", "e8ddb0", stripes=34), "a8601c", "e07820", 1.1, False, plain),
    ("mackerel", 0.072, 0.040, counter("0f4a52", "8fb4b8", "eef0ec", stripes=62), "2a5258", "9ab0b0", 0.6, False, plain),
    ("snapper", 0.130, 0.058, counter("a8301c", "e0684c", "f4cdb8"), "b83820", "f08858", 1.0, False, plain),
    ("sardine", 0.056, 0.030, counter("23527a", "b4cbd4", "f6f8f6", spots=20), "5a7c90", "c0d4dc", 0.6, False, plain),
    ("tilapia", 0.128, 0.050, counter("47525a", "8c969a", "d8d4c8", stripes=30), "5c5a60", "b86a58", 1.0, False, plain),
    ("catfish", 0.078, 0.072, counter("2c2618", "6a5a38", "d8cca4", spots=13), "3c3220", "7a6840", 0.5, False, whiskers),
    ("barracuda", 0.052, 0.034, counter("2c4440", "a4b4b0", "eef0ea", stripes=48), "2c3830", "8a9a90", 0.6, False, plain),
    ("grouper", 0.142, 0.078, counter("3a2c20", "8a6a44", "d4bc90", spots=15, stripe_color="2a1c10"), "4a3420", "9a7448", 0.8, False, plain),
    ("mahi", 0.122, 0.040, counter("0c6a5c", "98b820", "f4d430", spots=17, stripe_color="0c4a8a"), "0c5a78", "20b098", 1.7, False, plain),
    ("tuna", 0.122, 0.074, counter("0e1c3c", "5a7088", "dfe4e4"), "e8b818", "fbd838", 0.8, False, plain),
    ("koi", 0.108, 0.058, koi, "f0a020", "fff0c0", 1.0, True, plain),
    ("marlin", 0.094, 0.052, counter("0a1a4a", "2a5a9a", "e4eaf0", stripes=44, stripe_color="50a8e0"), "0c2060", "2858b0", 1.9, False, bill),
]


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    reef.out.mkdir(parents=True, exist_ok=True)
    for name, height, width, paint, fin, edge, dorsal, long_fins, extra in FISH:
        reef.fish(name, height, width, paint, rgb(fin), rgb(edge), dorsal, long_fins, extra)


main()
