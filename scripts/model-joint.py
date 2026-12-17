"""The farmer's joints: four rolls, each in parts the game can burn down.

    blender -b -P scripts/model-joint.py [-- preview.png]

Writes assets/farm/joints.glb. Each roll is built from the lips along +Z (+Y in the game):
`Tip_n` stays put, `Paper_n` shortens from its own base and `Burn_n` rides its far end.
src/farm/smoke.rs holds the same lengths.
"""
import sys
from math import cos, pi, sin
from pathlib import Path
from random import Random

import bpy
from mathutils import Vector

MOUTH, PAPER = 0.028, 0.094  # crutch or twist, then unburnt paper
SIDES = 16
# (filter, sloppy) for each roll.
ROLLS = [(True, False), (False, False), (True, True), (False, True)]

bpy.ops.wm.read_factory_settings(use_empty=True)


def solid(name, color, rough=0.85, glow=None, strength=0.0):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (*color, 1)
    shader.inputs["Roughness"].default_value = rough
    if glow:
        shader.inputs["Emission Color"].default_value = (*glow, 1)
        shader.inputs["Emission Strength"].default_value = strength
    material.diffuse_color = (*color, 1)
    return material


paper = solid("Paper", (0.23, 0.105, 0.035))
shade = solid("PaperSeam", (0.12, 0.05, 0.018))
light = solid("PaperFold", (0.34, 0.17, 0.065))
card = solid("Crutch", (0.62, 0.45, 0.24))
core = solid("CrutchCore", (0.2, 0.11, 0.05))
herb = solid("Herb", (0.09, 0.13, 0.03), 0.95)
char = solid("Char", (0.012, 0.008, 0.006), 0.95)
ash = solid("Ash", (0.36, 0.34, 0.32), 0.95)
pale = solid("AshPale", (0.6, 0.58, 0.55), 0.95)
ember = solid("Ember", (1.0, 0.24, 0.02), 0.6, (1.0, 0.16, 0.005), 5.0)


def mesh(name, parent, z, vertices, faces, materials):
    data = bpy.data.meshes.new(name)
    data.from_pydata(vertices, [], [face for face, _ in faces])
    slots = []
    for polygon, (_, material) in zip(data.polygons, faces):
        if material not in slots:
            slots.append(material)
            data.materials.append(material)
        polygon.material_index = slots.index(material)
    part = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(part)
    part.parent, part.location = parent, (0, 0, z)
    return part


def tube(rings, skin, cap=None):
    """`rings` are (height, radius, centre x, centre y, lumpiness); `skin(ring, side)` picks
    each face's material and `cap` closes both ends."""
    vertices, faces = [], []
    for height, radius, x, y, lumps in rings:
        for i in range(SIDES):
            turn = 2 * pi * i / SIDES
            out = radius * (1 + (lumps[i] if lumps else 0))
            vertices.append((x + out * cos(turn), y + out * sin(turn), height))
    for ring in range(len(rings) - 1):
        for i in range(SIDES):
            a, b = ring * SIDES + i, ring * SIDES + (i + 1) % SIDES
            faces.append(((a, b, b + SIDES, a + SIDES), skin(ring, i)))
    if cap:
        last = (len(rings) - 1) * SIDES
        faces.append((tuple(range(SIDES))[::-1], cap))
        faces.append((tuple(range(last, last + SIDES)), cap))
    return vertices, faces


for n, (filtered, sloppy) in enumerate(ROLLS):
    random = Random(11 + n)
    root = bpy.data.objects.new(f"Roll_{n}", None)
    bpy.context.collection.objects.link(root)
    root.location.x = n * 0.045  # apart in the preview; put back before export

    def lumps(amount):
        return [random.uniform(-amount, amount) for _ in range(SIDES)]

    # Paper: a gentle cone, or a lumpy one that wanders, with a seam winding up it.
    rings, count = [], 14
    for k in range(count + 1):
        along = k / count
        radius = 0.0052 + 0.0033 * along
        drift = (0.0, 0.0)
        if sloppy and 0 < k < count:
            radius *= 1 + 0.24 * sin(along * 11 + n) + random.uniform(-0.08, 0.08)
            drift = (0.0032 * sin(along * pi) + random.uniform(-4e-4, 4e-4), 0.0012 * sin(along * 9))
        rings.append((PAPER * along, radius, *drift, lumps(0.14 if sloppy else 0.015)))

    def skin(ring, side):
        seam = (2 + ring // (2 if sloppy else 4)) % SIDES
        if side == seam:
            return shade
        if side == (seam + 1) % SIDES or (sloppy and random.random() < 0.07):
            return light
        return paper

    vertices, faces = tube(rings, skin)
    if sloppy:  # a corner of the paper that never got stuck down
        base = len(vertices)
        z = PAPER * (0.45 if filtered else 0.62)
        vertices += [(0.0075, 0.001, z - 0.012), (0.0072, -0.001, z + 0.016), (0.0135, 0.002, z + 0.01)]
        faces += [((base, base + 1, base + 2), light), ((base + 2, base + 1, base), shade)]
    mesh(f"Paper_{n}", root, MOUTH, vertices, faces, None)

    if filtered:
        rings = [(0.0, 0.0054, 0, 0, None), (MOUTH - 0.004, 0.0053, 0, 0, None),
                 (MOUTH - 0.004, 0.0057, 0, 0, None), (MOUTH, 0.0057, 0, 0, None)]
        vertices, faces = tube(rings, lambda ring, _: card if ring == 0 else shade)
        # The rolled card seen end on: a ring with a dark fold in the middle.
        base = len(vertices)
        inner = [(0.0036 * cos(2 * pi * i / SIDES), 0.0036 * sin(2 * pi * i / SIDES), -0.0001)
                 for i in range(SIDES)]
        vertices += inner + [(-0.0034, -0.0007, -0.0003), (0.0034, -0.0007, -0.0003),
                             (0.0034, 0.0007, -0.0003), (-0.0034, 0.0007, -0.0003)]
        faces += [((i, base + i, base + (i + 1) % SIDES, (i + 1) % SIDES), card) for i in range(SIDES)]
        faces.append((tuple(range(base, base + SIDES))[::-1], core))
        fold = base + SIDES
        faces.append(((fold + 3, fold + 2, fold + 1, fold), card))
    else:  # no crutch: the end of the paper pinched and twisted shut
        rings = [(MOUTH * a, r, x, 0, lumps(0.3 if sloppy else 0.12)) for a, r, x in
                 ((0.0, 0.0012, 0.004 if sloppy else 0.0), (0.22, 0.0034, 0.002 if sloppy else 0.0),
                  (0.4, 0.0019, 0), (0.65, 0.0042, 0), (1.0, 0.0052, 0))]
        vertices, faces = tube(rings, lambda ring, side: shade if (side + ring * 3) % 4 == 0 else paper, paper)
    mesh(f"Tip_{n}", root, 0.0, vertices, faces, None)

    # The lit end: scorched paper, a glowing collar, then crumbly ash.
    rings = [(0.0, 0.0086, 0, 0, None), (0.0035, 0.0087, 0, 0, lumps(0.06)),
             (0.0095, 0.0083, 0, 0, lumps(0.14)), (0.012, 0.0079, 0, 0, lumps(0.2)),
             (0.0165, 0.0058, 4e-4, 0, lumps(0.28)), (0.0185, 0.002, 6e-4, 0, lumps(0.3))]

    def burnt(ring, side):
        if ring == 0:
            return char
        if ring == 1:
            return ember if random.random() < 0.82 else char
        if ring == 2:
            return ember if random.random() < 0.3 else ash
        return pale if random.random() < 0.4 else ash

    vertices, faces = tube(rings, burnt, ash)
    faces[-1] = (faces[-1][0], ember)  # the coal showing at the very end
    mesh(f"Burn_{n}", root, MOUTH + PAPER, vertices, faces, None)

preview = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
if preview:
    scene = bpy.context.scene
    camera = bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera"))
    camera.data.type, camera.data.ortho_scale = "ORTHO", 0.2
    camera.location = (0.068, -0.6, 0.2)
    camera.rotation_euler = (Vector((0.068, 0, 0.07)) - camera.location).to_track_quat("-Z", "Y").to_euler()
    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    sun.data.energy, sun.rotation_euler = 3.0, (0.8, 0.3, 0.4)
    for thing in (camera, sun):
        scene.collection.objects.link(thing)
    world = bpy.data.worlds.new("World")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.05, 0.11, 0.16, 1)
    scene.world, scene.camera = world, camera
    scene.render.resolution_x, scene.render.resolution_y = 1000, 850
    scene.render.filepath = preview[0]
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(camera)
    bpy.data.objects.remove(sun)

for n in range(len(ROLLS)):
    bpy.data.objects[f"Roll_{n}"].location.x = 0
out = Path(__file__).resolve().parent.parent / "assets" / "farm" / "joints.glb"
bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_yup=True)
