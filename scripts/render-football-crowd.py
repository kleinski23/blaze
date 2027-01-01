"""Takes the pictures of everybody who watches the football: at rest, cheering, aghast and clapping.

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-football-crowd.py -- [id ...]

It writes assets/farm/football/crowd.png, a sheet of `ACROSS` pictures by `DOWN`; with names, only
theirs are taken again. Each of the first `FACES` villagers of cast.json has five next to one another: at rest, cheering, hands to their cheeks, and clapping
with the hands apart and together. The first `SEATED` sit when at rest and when they clap. One in
three is for the visitors, and every other one wears a scarf. The visitors' are in `DYED`, which the
game turns into the colour of their club. `src/football/crowd.rs` has the same numbers.
"""
import sys
from math import cos, pi, sin
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE))
# The wardrobe and the rig are that script's, which builds everything when it is run by itself.
WARDROBE = HERE / "model-people.py"
source = WARDROBE.read_text(encoding="utf8").removesuffix("\n").removesuffix("main()")
people = {"__file__": str(WARDROBE), "__name__": "people"}
exec(compile(source, str(WARDROBE), "exec"), people)

ACROSS, DOWN = 15, 11
CELL = (160, 208)
FACES = 32
SEATED = 22
# How many metres of a figure a picture is high. The game draws them at 0.78 of that.
TALL = 2.36
OUT = HERE.parent / "assets/farm/football/crowd.png"
TMP = Path(bpy.app.tempdir)
# How high they sit, in the same metres.
SEAT = 0.32
CHEERS = (0.35, 0.6, 0.8, 0.45)
# Too wide or too odd to sit with, or not something to bring along.
LEFT_AT_HOME = ("extra.lantern", "extra.planter", "extra.can", "extra.guitar", "extra.basket", "hat.kasa", "extra.budjar", "extra.drum")


# Which way the left upper arm and forearm point: +x is to their left and -y ahead of them.
ARMS = {
    "gasp": ((0.72, -0.72, -0.42), (-0.52, -0.40, 0.85)),
    "up": ((0.80, 0.0, 0.62), (0.12, 0.05, 1.0)),
    "apart": ((0.50, -0.45, -0.80), (0.10, -0.80, 0.50)),
    "together": ((0.42, -0.50, -0.80), (-0.62, -0.62, 0.42)),
}
# A green nobody wears, so that `crowd.wesl` finds it.
DYED = "#00ff00"
# Blaze and the visitors, each with the stripes of its scarf.
TEAMS = (("#e2622b", "#fff3dc"), (DYED, "#fff3dc"))


def point(rig, name, way):
    """Turns a bone about its head until it points this way in the world."""
    bpy.context.view_layer.update()
    bone = rig.pose.bones[f"mixamorig:{name}"]
    now = (rig.matrix_world.to_3x3() @ (bone.tail - bone.head)).normalized()
    turn = now.rotation_difference(Vector(way).normalized()).to_matrix().to_4x4()
    head = Matrix.Translation(bone.head)
    bone.matrix = head @ turn @ head.inverted() @ bone.matrix


def strip(name, path, high, colors):
    """A knitted band along `path`, in stripes of two colours."""
    verts = [at + Vector((0, 0, up * high / 2)) for at in path for up in (-1, 1)]
    faces = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(path) - 1)]
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    for color in colors:
        made = bpy.data.materials.new(name)
        made.use_nodes = True
        nodes, links = made.node_tree.nodes, made.node_tree.links
        nodes.clear()
        out, glow = nodes.new("ShaderNodeOutputMaterial"), nodes.new("ShaderNodeEmission")
        glow.inputs["Color"].default_value = (*[people["linear"](c) * 0.8 for c in people["rgb"](color)], 1)
        links.new(glow.outputs[0], out.inputs[0])
        mesh.materials.append(made)
    for i, face in enumerate(mesh.polygons):
        face.material_index = i // 2 % 2
    thing = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(thing)
    return thing


def scarf(rig, cheers, colors):
    """Round the neck, or held up behind the head between both hands."""
    def at(bone, end="head"):
        return rig.matrix_world @ getattr(rig.pose.bones[f"mixamorig:{bone}"], end)
    if cheers:
        left, right = at("LeftHand", "tail"), at("RightHand", "tail")
        reach = (left - right) * 0.50
        ends = right - reach, left + reach
        path = [ends[0].lerp(ends[1], i / 14) + Vector((0, 0.10, 0.03 - 0.05 * sin(i / 14 * pi))) for i in range(15)]
        return [strip("scarf", path, 0.19, colors)]
    neck = at("Neck")
    ring = [neck + Vector((0.175 * sin(i / 16 * 2 * pi), -0.165 * cos(i / 16 * 2 * pi), -0.02)) for i in range(17)]
    tail = strip("tail", [Vector((0.0, 0.0, 0.04 * i)) for i in range(9)], 0.0, colors)
    for i, vert in enumerate(tail.data.vertices):
        vert.co = neck + Vector((0.075 + (0.055 if i % 2 else -0.055), -0.20, -0.03 - 0.04 * (i // 2)))
    return [strip("scarf", ring, 0.085, colors), tail]


def posed(rig, look, clip, share, seated, arms=None):
    """Holds one moment of a clip, in the figure's own build, on a bench if they sit."""
    action = bpy.data.actions[clip]
    first, last = action.frame_range
    people["pose"](rig, clip, round(first + (last - first) * share))
    held = {bone.name: bone.matrix_basis.copy() for bone in rig.pose.bones}
    rig.animation_data.action = None
    for bone in rig.pose.bones:
        bone.matrix_basis = held[bone.name]
    people["stances"].grow(rig, people["CAST"]["builds"][look["build"]])
    if seated:
        # The clip sits on the ground with straight legs. On a bench they hang from the knee.
        for name in ("LeftLeg", "RightLeg"):
            point(rig, name, (0.0, -0.18, -1.0))
        for name in ("LeftFoot", "RightFoot"):
            point(rig, name, (0.0, -1.0, -0.45))
    if arms:
        upper, fore = ARMS[arms]
        for side, sign in (("Left", 1), ("Right", -1)):
            point(rig, f"{side}Arm", (upper[0] * sign, *upper[1:]))
            point(rig, f"{side}ForeArm", (fore[0] * sign, *fore[1:]))
            point(rig, f"{side}Hand", (fore[0] * sign, *fore[1:]))
    bpy.context.view_layer.update()


crew = [look for look in people["CAST"]["villagers"] if not look.get("captain")][:FACES]
only = [a for a in sys.argv[sys.argv.index("--") + 1:]] if "--" in sys.argv else []
if only:
    before = bpy.data.images.load(str(OUT))
    before.colorspace_settings.name = "Non-Color"
    before.alpha_mode = "STRAIGHT"
    sheet = np.array(before.pixels[:], np.float32).reshape(DOWN * CELL[1], ACROSS * CELL[0], 4)
else:
    sheet = np.zeros((DOWN * CELL[1], ACROSS * CELL[0], 4), np.float32)
for index, look in enumerate(crew):
    if only and look["id"] not in only:
        continue
    look = {**look, "parts": [part for part in look["parts"] if part not in LEFT_AT_HOME]}
    rig = people["dressed"](look)
    people["football"].moves(rig)
    people["stances"].make(rig)
    people["stage"](CELL, None)
    scene = bpy.context.scene
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    size, height = rig.scale.copy(), rig.location.z
    seated = index < SEATED
    up = (look["stance"], 0.3)
    rest = ("sit", 0.5) if seated else up
    wears = index % 2 == 0
    cheer = ("cheer", CHEERS[index % len(CHEERS)], *(["up"] if wears else []))
    poses = (rest, cheer, (*up, "gasp"), (*rest, "apart"), (*rest, "together"))
    for turn, (clip, share, *arms) in enumerate(poses):
        sits = clip == "sit"
        rig.scale = size
        posed(rig, look, clip, share, sits, *arms)
        rig.location.z = height + (SEAT if sits else 0.0)
        bpy.context.view_layer.update()
        worn = scarf(rig, clip == "cheer", TEAMS[index % 3 == 1]) if wears else []
        path = TMP / f"{index}-{turn}.png"
        # Straight on, from a little above, with their feet near the foot of the picture.
        people["shoot"](path, 0, TALL / 2 - 0.1, TALL, 9.0)
        for thing in worn:
            bpy.data.objects.remove(thing)
        taken = bpy.data.images.load(str(path))
        taken.colorspace_settings.name = "Non-Color"
        pixels = np.array(taken.pixels[:], np.float32).reshape(CELL[1], CELL[0], 4)
        cell = index * len(poses) + turn
        # Blender counts rows from the bottom.
        top = (DOWN - 1 - cell // ACROSS) * CELL[1]
        left = cell % ACROSS * CELL[0]
        sheet[top:top + CELL[1], left:left + CELL[0]] = pixels


def bled(pixels):
    """Colour carried out past every edge, so that none turns dark where it is drawn smaller."""
    color, there = pixels[..., :3] * (pixels[..., 3:] > 0), (pixels[..., 3] > 0).astype(np.float32)
    for _ in range(6):
        total, count = np.zeros_like(color), np.zeros_like(there)
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            total += np.roll(color * there[..., None], step, axis)
            count += np.roll(there, step, axis)
        new = (there == 0) & (count > 0)
        color[new] = total[new] / count[new][:, None]
        there[new] = 1
    return np.concatenate((color, pixels[..., 3:]), -1)


made = bpy.data.images.new("crowd", ACROSS * CELL[0], DOWN * CELL[1], alpha=True)
made.alpha_mode = "STRAIGHT"
made.colorspace_settings.name = "Non-Color"
made.pixels = bled(sheet).ravel()
made.file_format = "PNG"
OUT.parent.mkdir(exist_ok=True)
made.filepath_raw = str(OUT)
made.save()
print("wrote", OUT)
