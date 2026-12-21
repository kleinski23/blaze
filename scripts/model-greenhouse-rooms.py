"""The rooms inside the greenhouses, one for each size.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-greenhouse-rooms.py

Writes assets/farm/home/greenhouse-WxD.glb. Like the farmhouse room, each stands on square
metre tiles with its north and west walls tall and its south and east walls low, and a
doorway of two tiles in the middle of the south wall. The sizes match GREENHOUSES in
`src/farm/house.rs`. Furniture comes from `src/farm/catalogue.rs`.
"""
import runpy
from pathlib import Path

import bpy

here = Path(__file__)
base = runpy.run_path(str(here.with_name("model-buildings.py")))
Kit, P, material, assets = base["Kit"], base["P"], base["material"], base["assets"]

SIZES = ((4, 4), (8, 4), (8, 6), (10, 6))
TALL, LOW = 2.1, 0.55


def pane(k):
    """Glass clear enough to see the garden through."""
    mat = material("Greenhouse glass", "BFE6DC", 0.15)
    mat.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.16
    mat.surface_render_method = "BLENDED"
    return mat


def box(k, at, size, mats, bevel=0.015):
    k.block(at, size, mats, bevel)


def room(k, columns, rows):
    glass = pane(k)
    box(k, (columns / 2, -0.075, rows / 2), (columns, 0.05, rows), k.plank, 0.01)
    # Walkways of flagstone run the length of the floor, so the plants sit between.
    box(k, (columns / 2, -0.045, rows / 2), (columns - 0.1, 0.01, 0.9), k.stone, 0.005)

    # North wall, tall: a sill, posts at every tile, glass between, and a top rail.
    for q in range(columns):
        x = q + 0.5
        box(k, (x, 0.2, 0.0), (1.0, 0.4, 0.14), k.stone, 0.02)
        box(k, (x, TALL - 0.03, 0.0), (1.0, 0.06, 0.1), k.teal, 0.01)
        k.c.face([P(q, 0.4, 0.0), P(q + 1, 0.4, 0.0), P(q + 1, TALL - 0.06, 0.0), P(q, TALL - 0.06, 0.0)], glass)
    for q in range(columns + 1):
        box(k, (q, TALL / 2, 0.0), (0.07, TALL, 0.1), k.teal, 0.01)
    # West wall, tall.
    for r in range(rows):
        z = r + 0.5
        box(k, (0.0, 0.2, z), (0.14, 0.4, 1.0), k.stone, 0.02)
        box(k, (0.0, TALL - 0.03, z), (0.1, 0.06, 1.0), k.teal, 0.01)
        k.c.face([P(0.0, 0.4, r + 1), P(0.0, 0.4, r), P(0.0, TALL - 0.06, r), P(0.0, TALL - 0.06, r + 1)], glass)
    for r in range(rows + 1):
        box(k, (0.0, TALL / 2, r), (0.1, TALL, 0.07), k.teal, 0.01)

    # South and east walls, low: a sill and a thin frame, so the room opens to the camera.
    door = columns // 2 - 1
    for q in range(columns):
        if door <= q <= door + 1:
            continue
        box(k, (q + 0.5, LOW / 2, rows), (1.0, LOW, 0.14), k.stone, 0.02)
        box(k, (q + 0.5, LOW + 0.02, rows), (1.0, 0.04, 0.1), k.teal, 0.01)
    for r in range(rows):
        box(k, (columns, LOW / 2, r + 0.5), (0.14, LOW, 1.0), k.stone, 0.02)
        box(k, (columns, LOW + 0.02, r + 0.5), (0.1, 0.04, 1.0), k.teal, 0.01)
    for x in (door, door + 2):
        box(k, (x, 0.9, rows), (0.1, 1.8, 0.1), k.teal, 0.01)
    box(k, (door + 1, 1.8, rows), (2.1, 0.08, 0.1), k.teal, 0.01)


for seed, (columns, rows) in enumerate(SIZES):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    kit = Kit(seed + 71)
    room(kit, columns, rows)
    name = f"greenhouse-{columns}x{rows}"
    kit.c.build(name)
    piece = bpy.data.objects[name]
    bpy.context.view_layer.objects.active = piece
    piece.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(assets / "home" / (name + ".glb")), export_format="GLB")
    piece.data.calc_loop_triangles()
    print("triangles", name, len(piece.data.loop_triangles))
