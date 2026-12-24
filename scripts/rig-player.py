"""Build the game's player: the textured Tripo character on its Tripo rig.

The other heads are separate Tripo generations (see reduce-tripo.py). The Library's clothing
options come from supplier-field.glb and borrow the Tripo weights. Every clip is Mixamo motion
capture (see mixamo.py), and the tools are fitted to the captured hands.
"""
from math import cos, pi, radians, sin, tau
from pathlib import Path

import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector, bvhtree, kdtree

sys.path.append(str(Path(__file__).parent))
import leisure
from align_climb import align_climb
from clean_texture import clean
from mixamo import retarget

root = Path(__file__).resolve().parents[1]
assets = root / "assets/farm"
supplier = root / "doc/art-reference/supplier"
HEIGHT = 1.85  # Tripo exports about 1 m tall.
TRIPO = ("Cargos", "Head_Male_Swept", "Jacket", "Sneaker_R", "Sneaker_L", "Satchel", "Sleeve_R",
         "Sleeve_L", "Hand_R", "Hand_L", "Tee", "Forearm_R", "Neck", "Forearm_L")
# Heights measured on the textured character, in its 1 m space.
EYE_HEIGHT = 0.859
# name -> (file, scale that matches its eyes and chin, eye height in the file)
HEADS = {
    "Head_Male_Tousled": ("male-tousled", 0.218, 0.437),
    "Head_Male_Ponytail": ("male-ponytail", 0.217, 0.426),
    "Head_Female_Swept": ("female-swept", 0.213, 0.423),
    "Head_Female_Tousled": ("female-tousled", 0.202, 0.470),
    "Head_Female_Ponytail": ("female-ponytail", 0.242, 0.453),
}
# Brings the new heads' warmer skin and hair to the textured character's tones.
HEAD_TINT = (0.98, 1.065, 1.19)
FACE = ("Head_", "Hair_", "Eyes_", "Brows_", "FacialHair_", "Nose", "Smile")
SOURCES = {
    "arms": (("Arm_", "TeeSleeve_"), ("Sleeve_", "Forearm_", "Hand_")),
    "legs": (("Leg_", "Shorts", "Sock_", "Foot_", "Waist"), ("Cargos", "Sneaker_")),
    "torso": (("",), ("Jacket", "Tee", "Neck")),
}
SLOTS = {"Slot_Headgear": "Head", "Slot_Wings": "Spine2",
         "Slot_Hand_L": "LeftHand", "Slot_Hand_R": "RightHand"}


def load(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(path))
    return [obj for obj in bpy.data.objects if obj not in before]


bpy.ops.wm.read_factory_settings(use_empty=True)
rigged = load(supplier / "orchard-male-animated.glb")
rig = next(obj for obj in rigged if obj.type == "ARMATURE")
weights = {}  # part name -> [(position, {bone: weight})] in rig space
for obj in rigged:
    if not obj.name.startswith("tripo_part_"):
        continue
    name = TRIPO[int(obj.name.rsplit("_", 1)[1])]
    to_rig = rig.matrix_world.inverted() @ obj.matrix_world
    weights[name] = [
        (to_rig @ v.co, {obj.vertex_groups[g.group].name: g.weight for g in v.groups})
        for v in obj.data.vertices
    ]
for obj in rigged:
    if obj.type == "MESH":
        bpy.data.objects.remove(obj, do_unlink=True)


def eased(f):
    f = min(max(f, 0.0), 1.0)
    return f * f * (3 - 2 * f)


def repair_weights():
    """Fix what Tripo's auto-rig gets wrong, which shows as soon as the legs bend or part.

    It gives the trousers no hip weight (and some finger weight), so the crotch stretches into
    a sheet; the jacket hem follows the thighs into spikes; and parts that meet move apart.
    """
    def joint(name):
        return rig.matrix_world @ rig.data.bones["mixamorig:" + name].head_local

    hip, knee, width = joint("LeftUpLeg").z, joint("LeftLeg").z, abs(joint("LeftUpLeg").x)
    trousers = []
    for position, _ in weights["Cargos"]:
        at = rig.matrix_world @ position
        leg = eased((hip + 0.02 - at.z) / 0.13)
        # The crotch stays with the pelvis, and the two legs share it across the middle.
        middle = 1 - eased(abs(at.x) / (width * 0.9))
        leg *= 1 - 0.8 * middle * eased((at.z - hip + 0.22) / 0.12)
        left = eased(0.5 + at.x / 0.07)
        shin = eased((knee + 0.055 - at.z) / 0.11)
        blend = {"mixamorig:Hips": 1 - leg}
        for side, share in (("Left", leg * left), ("Right", leg * (1 - left))):
            blend[f"mixamorig:{side}UpLeg"] = share * (1 - shin)
            blend[f"mixamorig:{side}Leg"] = share * shin
        trousers.append((position, {bone: w for bone, w in blend.items() if w > 0.001}))
    weights["Cargos"] = trousers

    for part in ("Jacket", "Tee", "Satchel", "Neck"):
        for _, blend in weights[part]:
            legs = [bone for bone in blend if "Leg" in bone or "Foot" in bone]
            moved = sum(blend.pop(bone) for bone in legs)
            if moved:
                blend["mixamorig:Hips"] = blend.get("mixamorig:Hips", 0) + moved

    # Where two parts meet, both edges take the same weights so no gap can open.
    seams = [("Hand_L", "Forearm_L"), ("Hand_R", "Forearm_R"), ("Forearm_L", "Sleeve_L"),
             ("Forearm_R", "Sleeve_R"), ("Sleeve_L", "Jacket"), ("Sleeve_R", "Jacket")]
    # Sleeve and jacket also touch down the sides in the bind pose; join only at the shoulder.
    shoulder = {name: rig.data.bones[f"mixamorig:{side}Arm"].head_local
                for name, side in (("Sleeve_L", "Left"), ("Sleeve_R", "Right"))}
    for first, second in seams:
        near = kdtree.KDTree(len(weights[second]))
        for index, (position, _) in enumerate(weights[second]):
            near.insert(position, index)
        near.balance()
        for position, blend in weights[first]:
            found, index, distance = near.find(position)
            at = shoulder.get(first)
            reach = at is None or (rig.matrix_world @ position
                                   - rig.matrix_world @ at).length < 0.085
            if distance < 0.008 and reach:
                other = weights[second][index][1]
                shared = {bone: (blend.get(bone, 0) + other.get(bone, 0)) / 2
                          for bone in {*blend, *other}}
                blend.clear(), blend.update(shared)
                other.clear(), other.update(shared)

    # The auto-rig ties patches of the body of the jacket to the forearms, which pulls shards
    # out of its sides. Only the shoulders may follow the upper arm.
    for side in ("Left", "Right"):
        top = joint(side + "Arm")
        for position, blend in weights["Jacket"] + weights["Tee"]:
            near = eased((0.13 - (rig.matrix_world @ position - top).length) / 0.06)
            for bone in [b for b in blend if side in b and ("Arm" in b or "Hand" in b)]:
                keep = near if bone == f"mixamorig:{side}Arm" else 0.0
                moved = blend[bone] * (1 - keep)
                blend[bone] -= moved
                blend["mixamorig:Spine2"] = blend.get("mixamorig:Spine2", 0) + moved

    # The shirt and bag ride on the jacket, so neither can push through or swing away from it.
    follow(weights["Tee"], weights["Jacket"])
    follow(weights["Satchel"], weights["Jacket"])
    join([("Jacket", "Neck"), ("Tee", "Neck"), ("Tee", "Cargos"),
          ("Cargos", "Sneaker_L"), ("Cargos", "Sneaker_R"), ("Neck", "Head_Male_Swept")])


def lookup(entries):
    tree_ = kdtree.KDTree(len(entries))
    for index, (position, _) in enumerate(entries):
        tree_.insert(position, index)
    tree_.balance()
    return tree_


def follow(worn, under):
    """Give every vertex of `worn` the weights of the surface it lies on."""
    near = lookup(under)
    for position, blend in worn:
        other = under[near.find(position)[1]][1]
        blend.clear(), blend.update(other)


def mixed(blends, shares):
    return {bone: sum(b.get(bone, 0) * s for b, s in zip(blends, shares)) / sum(shares)
            for bone in {bone for b in blends for bone in b}}


def join(seams, touch=0.01, fade=0.05):
    """Where two parts meet, give both the same weights, easing back to their own over `fade`."""
    for first, second in seams:
        a, b = weights[first], weights[second]
        near_b = lookup(b)
        meeting = []
        for position, blend in a:
            _, index, distance = near_b.find(position)
            if distance < touch:
                meeting.append((position, mixed([blend, b[index][1]], (1, 1))))
        if not meeting:
            continue
        seam = lookup(meeting)
        for position, blend in a + b:
            _, index, distance = seam.find(position)
            if distance < fade:
                share = eased(1 - max(distance - touch, 0) / (fade - touch))
                new = mixed([meeting[index][1], blend], (share, 1 - share))
                blend.clear(), blend.update(new)


repair_weights()


def bone(name):
    return rig.pose.bones["mixamorig:" + name]


def rest(name):
    return rig.matrix_world @ rig.data.bones["mixamorig:" + name].matrix_local


def palm(side):
    """The bind pose's wrist, finger direction, thumb-side direction, palm normal and grip."""
    wrist = rest(side + "Hand").translation
    along = (rest(side + "HandMiddle1").translation - wrist).normalized()
    across = rest(side + "HandIndex1").translation - rest(side + "HandPinky1").translation
    across = (across - along * across.dot(along)).normalized()
    normal = along.cross(across).normalized()
    if normal.dot(rest(side + "HandThumb4").translation - wrist) < 0:
        normal.negate()
    knuckle = (rest(side + "HandMiddle1").translation - wrist).length
    grip = wrist + along * knuckle * 0.85 + normal * 0.022
    return wrist, along, across, normal, grip


def trowel_axis():
    _, along, across, *_ = palm("Right")
    return (along * 0.45 - across).normalized()  # blade out past the little finger


TROWEL_LENGTH, SPOUT = 0.15, Vector((0, -0.165, -0.035))  # spout from grip, can held level
MOCAP_DIR = root / "doc/art-reference/mixamo/clips"
DIG_STRIKE = 0.4  # how far through "digging" the spade goes in
# Game clip -> Mixamo download.
MOCAP = {"idle": "breathing idle", "walk": "walking", "run": "jogging", "sit": "sitting pose",
         "swim": "swimming", "till": "digging", "pull": "pull plant",
         "plant": "dig and plant seeds", "water": "watering", "harvest": "pick fruit (3)",
         "crawl": "crawling", "climb": "climbing ladder", "cast": "fishing cast",
         "fish": "fishing idle", "chop": "chopping"}
# The captured swim rides higher than the depth diving was tuned for.
LIFT = {"swim": -0.39}


def pose_grips(clip, share, hand="Right"):
    """Pose `share` of the way through `clip`: how to carry a tool back to the bind pose, and
    where each grip is."""
    data = rig.animation_data
    was, rig.data.pose_position = rig.data.pose_position, "POSE"
    action = bpy.data.actions[clip]
    data.action, data.action_slot = action, action.slots[0]
    bpy.context.scene.frame_set(round(action.frame_range[1] * share))
    world, grips = rig.matrix_world, {}
    for side in ("Right", "Left"):
        moved = world @ bone(side + "Hand").matrix
        grips[side] = moved @ rest(side + "Hand").inverted() @ palm(side)[4]
    back = rest(hand + "Hand").to_quaternion() @ (
        world @ bone(hand + "Hand").matrix).to_quaternion().inverted()
    data.action = None
    for b in rig.pose.bones:
        b.location, b.rotation_quaternion = (0, 0, 0), (1, 0, 0, 0)
    rig.data.pose_position = was
    bpy.context.view_layer.update()
    return back.to_matrix(), grips


def breathe(clip, seconds=4.0, depth=0.032):
    """Turn a one-pose clip into a slow breath: the chest rises and the neck keeps the head up."""
    data = rig.animation_data
    still = bpy.data.actions[clip]
    data.action, data.action_slot = still, still.slots[0]
    bpy.context.scene.frame_set(0)
    pose = {b.name: (b.location.copy(), b.rotation_quaternion.copy()) for b in rig.pose.bones}
    data.action = None
    data.nla_tracks.remove(data.nla_tracks[clip])
    bpy.data.actions.remove(still)

    action, world = bpy.data.actions.new(clip), rig.matrix_world
    data.action = action
    length = round(seconds * bpy.context.scene.render.fps)
    for frame in range(length + 1):
        for b in rig.pose.bones:
            b.location, b.rotation_quaternion = pose[b.name]
        for part, share in (("Spine1", 1), ("Neck", -1)):
            bpy.context.view_layer.update()
            pivot = world @ bone(part).head
            swell = Matrix.Rotation(share * depth * sin(tau * frame / length), 4, "X")
            bone(part).matrix = world.inverted() @ (
                Matrix.Translation(pivot) @ swell @ Matrix.Translation(-pivot)
                @ world @ bone(part).matrix)
        for b in rig.pose.bones:
            b.keyframe_insert("location", frame=frame)
            b.keyframe_insert("rotation_quaternion", frame=frame)
    slot = data.action_slot
    data.action = None
    track = data.nla_tracks.new()
    track.name = clip
    track.strips.new(clip, 0, action).action_slot = slot
    track.mute = True


def nose(points, eye_height, size):
    """The tip of the nose, `size` being the head's scale."""
    band = [p for p in points if eye_height - 0.09 * size < p.z < eye_height - 0.02 * size
            and abs(p.x) < 0.1 * size]
    return min(band, key=lambda p: p.y)


def lips():
    """Where the mouth is on the textured head, in the bind pose."""
    face = [rig.matrix_world @ position for position, _ in weights["Head_Male_Swept"]]
    tip = nose(face, EYE_HEIGHT, 0.218)
    return (0.0, tip.y + 0.014, tip.z - 0.03)


def leisure_pose(clip, seconds):
    """Hold `clip` at `seconds`, for fitting a prop to it."""
    data = rig.animation_data
    action = bpy.data.actions[clip]
    rig.data.pose_position = "POSE"
    data.action, data.action_slot = action, action.slots[0]
    bpy.context.scene.frame_set(round(seconds * leisure.FPS))
    return leisure.Body(rig, lips())


def capture():
    """Replace Tripo's preset clips, which slid about, with the captured ones."""
    data = rig.animation_data
    for track_ in list(data.nla_tracks):
        data.nla_tracks.remove(track_)
    for action in list(bpy.data.actions):
        bpy.data.actions.remove(action)
    for name, file in MOCAP.items():
        _, travel = retarget(rig, MOCAP_DIR / (file + ".fbx"), name, name == "climb",
                             LIFT.get(name, 0.0) / HEIGHT)
        seconds = bpy.data.actions[name].frame_range[1] / bpy.context.scene.render.fps
        print("TRAVEL", name, [round(v * HEIGHT, 3) for v in travel], round(seconds, 3))
    breathe("sit")
    leisure.clips(rig, lips(), retarget, MOCAP_DIR)
    for track_ in data.nla_tracks:
        track_.mute = False
    for b in rig.pose.bones:
        b.location, b.rotation_quaternion = (0, 0, 0), (1, 0, 0, 0)


def solid(name, color, rough=0.7, metal=0.0):
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    shader = material.node_tree.nodes["Principled BSDF"]
    linear = [v ** 2.2 for v in color]
    shader.inputs["Base Color"].default_value = (*linear, 1)
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = metal
    return material


def lump(kind, material, center, size, rotation=Matrix.Identity(3)):
    if kind == "box":
        bpy.ops.mesh.primitive_cube_add(size=1)
    elif kind == "ball":
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=0.5)
    else:
        bpy.ops.mesh.primitive_cylinder_add(vertices=14, radius=0.5, depth=1)
    obj = bpy.context.object
    obj.data.transform(Matrix.LocRotScale(center, rotation.to_quaternion(), Vector(size)))
    if kind != "ball":
        obj.modifiers.new("Soft", "BEVEL").width = 0.004
        bpy.ops.object.modifier_apply(modifier="Soft")
    obj.data.materials.append(material)
    return obj


def shape(material, verts, faces, soft=0.0, smooth=True):
    mesh = bpy.data.meshes.new("Shape")
    mesh.from_pydata([tuple(v) for v in verts], [], faces)
    mesh.update()
    for face in mesh.polygons:
        face.use_smooth = smooth
    obj = bpy.data.objects.new("Shape", mesh)
    bpy.context.collection.objects.link(obj)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    if soft:
        obj.modifiers.new("Soft", "BEVEL").width = soft
        bpy.ops.object.modifier_apply(modifier="Soft")
    obj.data.materials.append(material)
    return obj


def strips(rings, sides):
    return [(i * sides + k, i * sides + (k + 1) % sides,
             (i + 1) * sides + (k + 1) % sides, (i + 1) * sides + k)
            for i in range(rings - 1) for k in range(sides)]


def rod(material, points, radii, sides=10):
    """A round bar through `points`, as thick at each as `radii` says."""
    points = [Vector(p) for p in points]
    verts = []
    for i, (point, radius) in enumerate(zip(points, radii)):
        along = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
        side = along.orthogonal().normalized()
        # Held steady from ring to ring so the bar does not twist.
        if i:
            side = (last - along * last.dot(along)).normalized()
        last = side
        other = along.cross(side)
        verts += [point + (side * cos(k / sides * tau) + other * sin(k / sides * tau)) * radius
                  for k in range(sides)]
    faces = strips(len(points), sides)
    faces.append(tuple(range(sides))[::-1])
    faces.append(tuple(range(len(verts) - sides, len(verts))))
    return shape(material, verts, faces)


def turned(material, profile, center, rotation=Matrix.Identity(3), sides=20):
    """(radius, height) pairs spun about the local z."""
    verts = [center + rotation @ Vector((r * cos(k / sides * tau), r * sin(k / sides * tau), z))
             for r, z in profile for k in range(sides)]
    return shape(material, verts, strips(len(profile), sides))


def blade(material, outline, thickness, center, rotation, cup=0.0):
    """A flat (x, z) outline given thickness along the local y, curled across x by `cup`."""
    count = len(outline)
    verts = [center + rotation @ Vector((x, y + cup * x * x, z))
             for y in (-thickness / 2, thickness / 2) for x, z in outline]
    faces = [tuple(range(count)), tuple(range(count, count * 2))[::-1]]
    faces += [(i, i + count, (i + 1) % count + count, (i + 1) % count) for i in range(count)]
    return shape(material, verts, faces, soft=0.0015, smooth=False)


def tool(name, pieces, hand=None):
    """Join `pieces` (bind-pose space) into one object that rides `hand`."""
    bpy.ops.object.select_all(action="DESELECT")
    for piece in pieces:
        piece.select_set(True)
    bpy.context.view_layer.objects.active = pieces[0]
    bpy.ops.object.join()
    obj = pieces[0]
    obj.name = name
    if hand:
        world = obj.matrix_world.copy()
        obj.parent, obj.parent_type, obj.parent_bone = rig, "BONE", "mixamorig:" + hand
        bpy.context.view_layer.update()
        obj.matrix_world = world
    return obj


def marker(name, parent, position):
    empty = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(empty)
    bpy.context.view_layer.update()
    empty.parent = parent
    empty.matrix_world = Matrix.Translation(position)


def make_tools():
    """Held tools, fitted to the bind pose so they sit in the closed fist."""
    wood, steel = solid("Wood", (0.5, 0.32, 0.18)), solid("Steel", (0.55, 0.58, 0.6), 0.4, 0.6)
    tin = solid("Tin", (0.36, 0.55, 0.49), 0.5, 0.2)
    weave, rim = solid("Weave", (0.66, 0.5, 0.3)), solid("Rim", (0.5, 0.36, 0.2))
    leaf = solid("Leaf", (0.38, 0.6, 0.24))

    *_, grip = palm("Right")
    axis = trowel_axis()
    aim = axis.to_track_quat("Z", "Y").to_matrix()
    trowel = tool("Tool_Trowel", [
        turned(wood, [(0.001, -0.048), (0.014, -0.045), (0.019, -0.03), (0.014, 0.01),
                      (0.017, 0.038), (0.001, 0.04)], grip, aim),
        turned(steel, [(0.001, 0.036), (0.0175, 0.037), (0.0165, 0.05), (0.001, 0.051)], grip, aim),
        rod(steel, [grip + aim @ Vector(p) for p in ((0, 0, 0.048), (0, 0.012, 0.062), (0, 0.004, 0.078))],
            [0.007, 0.006, 0.006]),
        blade(steel, [(-0.017, 0.072), (0.017, 0.072), (0.032, 0.095), (0.028, 0.132),
                      (0, 0.166), (-0.028, 0.132), (-0.032, 0.095)], 0.004, grip, aim, cup=9.0),
    ], "RightHand")
    marker("Tip_Trowel", trowel, grip + axis * TROWEL_LENGTH)

    # The can is authored as it pours, spout down, then carried back into the bind pose.
    pouring, _ = pose_grips("water", 0.5)
    back = pouring @ Matrix.Rotation(0.6, 3, "X")

    def held(offset):
        return grip + back @ Vector(offset)

    def level(rotation=Matrix.Identity(3)):
        return back @ rotation

    spout = Vector((0, -0.125, -0.06)) - SPOUT
    base = held((0, -0.052, -0.122))
    nose = (held(SPOUT) - base).normalized()
    body = held((0, 0, -0.095))
    can = tool("Tool_Can", [
        turned(tin, [(0.001, -0.05), (0.054, -0.05), (0.063, -0.043), (0.059, -0.02), (0.056, 0.044),
                     (0.061, 0.052), (0.054, 0.053), (0.05, 0.036), (0.001, 0.034)], body, level()),
        turned(steel, [(0.0605, -0.026), (0.062, -0.02), (0.0595, -0.014)], body, level()),
        rod(tin, [held(p) for p in ((0, 0.052, -0.05), (0, 0.053, -0.016), (0, 0.036, 0), (0, -0.036, 0),
                                    (0, -0.052, -0.018), (0, -0.05, -0.05))], [0.0075] * 6),
        rod(wood, [held((0, 0.03, 0)), held((0, -0.03, 0))], [0.012, 0.012]),
        rod(tin, [base, base.lerp(held(SPOUT), 0.5), held(SPOUT)], [0.017, 0.012, 0.009]),
        turned(steel, [(0.009, -0.014), (0.026, 0.006), (0.027, 0.012), (0.001, 0.015)],
               held(SPOUT), nose.to_track_quat("Z", "Y").to_matrix()),
    ], "RightHand")
    marker("Tip_Can", can, held(SPOUT))

    # The spade is laid along the line between the two hands as they drive it in.
    back, hands = pose_grips("till", DIG_STRIKE)
    low, high = sorted(hands.values(), key=lambda at: at.z)
    axis = (low - high).normalized()
    across = axis.orthogonal().normalized()

    def along(distance, sideways=0.0):
        return grip + back @ (high - hands["Right"] + axis * distance + across * sideways)

    span = (low - high).length
    lie = back @ axis.to_track_quat("Z", "Y").to_matrix()
    handle = span + 0.24
    tool("Tool_Hoe", [
        rod(wood, [along(-0.07), along(handle * 0.4), along(handle - 0.085)], [0.0115, 0.0125, 0.014]),
        rod(wood, [along(-0.07, side) for side in (-0.046, -0.03, 0.03, 0.046)],
            [0.008, 0.012, 0.012, 0.008]),
        rod(steel, [along(span + 0.13), along(span + 0.175)], [0.018, 0.016]),
        rod(steel, [along(span + 0.17), along(span + 0.2, 0.018), along(span + 0.205)],
            [0.009, 0.008, 0.008]),
        blade(steel, [(-0.018, -0.045), (0.018, -0.045), (0.052, 0.035), (0.048, 0.064),
                      (0, 0.07), (-0.048, 0.064), (-0.052, 0.035)], 0.007, along(span + 0.235), lie, cup=2.5),
    ], "RightHand")

    nest = grip + palm("Right")[3] * 0.012
    # A cut flower head in each strain's colours, named after the slot it is saved as.
    for name, color in (("Radish", (0.66, 0.74, 0.56)), ("Bean", (0.86, 0.52, 0.1)),
                        ("Tomato", (0.44, 0.24, 0.56)), ("Citrus", (0.82, 0.86, 0.18)),
                        ("Berry", (0.36, 0.08, 0.34)), ("Pine", (0.24, 0.5, 0.46))):
        bud = solid(name, color, 0.8)
        tool("Tool_" + name, [
            lump("ball", bud, nest, (0.06, 0.06, 0.085), aim),
            lump("ball", bud, nest + axis * 0.05, (0.042, 0.042, 0.06), aim),
            lump("ball", leaf, nest + axis * -0.055, (0.03, 0.03, 0.08), aim),
            lump("ball", leaf, nest + axis * -0.02 + Vector((0.035, 0, 0)), (0.07, 0.014, 0.028)),
            lump("ball", leaf, nest + axis * -0.02 - Vector((0.035, 0, 0)), (0.07, 0.014, 0.028)),
        ], "RightHand")

    # The picking clip holds its left hand out as if carrying, so the basket hangs from it.
    back, _ = pose_grips("harvest", 0.4, "Left")
    *_, carry = palm("Left")

    def hung(offset):
        return carry + back @ Vector(offset)

    foot = hung((0, 0, -0.127))

    def hoop(material, radius, height, thick):
        points = [foot + back @ Vector((cos(a) * radius, sin(a) * radius, height))
                  for a in (i * tau / 24 for i in range(25))]
        return rod(material, points, [thick] * 25, 6)

    wall = ((0.064, 0.004), (0.077, 0.018), (0.087, 0.045), (0.092, 0.08))
    pieces = [turned(weave, [(0.001, 0), (0.063, 0), (0.075, 0.014), (0.086, 0.045), (0.091, 0.08),
                             (0.083, 0.08), (0.078, 0.045), (0.064, 0.014), (0.001, 0.012)], foot, back)]
    pieces += [hoop(rim if i % 2 else weave, radius, height, 0.0045)
               for i, (radius, height) in enumerate(((0.072, 0.012), (0.081, 0.028), (0.086, 0.044), (0.089, 0.06)))]
    pieces += [hoop(rim, 0.092, 0.082, 0.0085), hoop(rim, 0.064, 0.004, 0.006)]
    pieces += [rod(rim, [foot + back @ Vector((cos(a) * r, sin(a) * r, z)) for r, z in wall],
                   [0.0038] * len(wall), 6)
               for a in (i * tau / 14 for i in range(14))]
    pieces.append(rod(rim, [foot + back @ Vector((0.092 * cos(a), 0, 0.08 + 0.05 * sin(a)))
                            for a in (i * pi / 12 for i in range(13))], [0.0075] * 13, 8))
    tool("Tool_Basket", pieces, "LeftHand")

    # The hatchet's haft runs out past the thumb, its bit facing the way the knuckles swing.
    _, along, across, *_ = palm("Right")
    haft = (across + along * 0.25).normalized()
    lie = haft.to_track_quat("Z", "Y").to_matrix()
    bit = (along - haft * along.dot(haft)).normalized()
    face = Matrix((bit, haft.cross(bit), haft)).transposed()
    head = grip + haft * 0.21
    tool("Tool_Axe", [
        rod(wood, [grip - haft * 0.05, grip - haft * 0.035, grip + haft * 0.08 - bit * 0.006,
                   grip + haft * 0.232], [0.018, 0.0135, 0.0105, 0.012]),
        blade(solid("Iron", (0.3, 0.32, 0.34), 0.45, 0.6), [(-0.034, -0.018), (-0.034, 0.018), (0.012, 0.018), (0.064, 0.046),
                    (0.07, -0.05), (0.012, -0.018)], 0.019, head, face),
        blade(steel, [(0.06, 0.043), (0.066, 0.047), (0.08, 0.022), (0.083, -0.01),
                      (0.073, -0.051), (0.066, -0.047)], 0.008, head, face),
    ], "RightHand")

    # The rod is aimed up and ahead as it rests in the waiting pose, then carried back.
    back, _ = pose_grips("fish", 0.0)
    pole = back @ Vector((0, -0.8, 0.6))
    lie = pole.to_track_quat("Z", "Y").to_matrix()
    spool = lie @ Matrix.Rotation(radians(90), 3, "Y")
    seat = grip + pole * 0.04 - Vector((0, 0, 0.028))
    pieces = [
        turned(rim, [(0.001, -0.07), (0.016, -0.066), (0.013, -0.04), (0.015, 0.02),
                     (0.012, 0.075), (0.001, 0.078)], grip, lie),
        rod(wood, [grip + pole * t for t in (0.07, 0.35, 0.62, 0.82)], [0.0095, 0.0075, 0.005, 0.0028], 8),
        turned(steel, [(0.001, -0.016), (0.024, -0.014), (0.024, -0.008), (0.008, -0.006),
                       (0.008, 0.006), (0.024, 0.008), (0.024, 0.014), (0.001, 0.016)], seat, spool),
        rod(steel, [seat, grip + pole * 0.04], [0.004, 0.004], 6),
    ]
    for t, ring in ((0.27, 0.014), (0.46, 0.012), (0.64, 0.01), (0.815, 0.007)):
        at = grip + pole * t - Vector((0, 0, ring))
        pieces.append(rod(steel, [at + lie @ Vector((cos(a) * ring, sin(a) * ring, 0))
                                  for a in (i * tau / 12 for i in range(13))], [0.0018] * 13, 5))
    pole_tool = tool("Tool_Rod", pieces, "RightHand")
    marker("Tip_Rod", pole_tool, grip + pole * 0.82)


capture()


def tree(names):
    points = [point for name in names for point in weights[name]]
    lookup = kdtree.KDTree(len(points))
    for index, (position, _) in enumerate(points):
        lookup.insert(position, index)
    lookup.balance()
    return lambda position: points[lookup.find(position)[1]][1]


def skin(obj, name, nearest):
    """Rest `obj` in rig space and weight it from `nearest`."""
    obj.data.transform(rig.matrix_world.inverted() @ obj.matrix_world)
    obj.parent = rig
    obj.matrix_parent_inverse.identity()
    obj.matrix_basis.identity()
    obj.name = name
    groups = {}
    for vertex in obj.data.vertices:
        for bone, weight in nearest(vertex.co).items():
            group = groups.get(bone) or groups.setdefault(bone, obj.vertex_groups.new(name=bone))
            group.add([vertex.index], weight, "REPLACE")
    obj.modifiers.new("Player rig", "ARMATURE").object = rig


def surface(obj):
    world = obj.matrix_world
    return bvhtree.BVHTree.FromPolygons([world @ v.co for v in obj.data.vertices],
                                        [p.vertices for p in obj.data.polygons])


def lining(mesh, jacket, shirt):
    """Fill `mesh` with a denim tube just inside the jacket's back and sides.

    Tripo cuts the bag strap and the places the arms touched out of the jacket, so without
    this those holes show the shirt or the ground.
    """
    outer, inner = surface(jacket), surface(shirt)
    points = [jacket.matrix_world @ v.co for v in jacket.data.vertices]
    low, high = min(p.z for p in points), max(p.z for p in points)
    bottom, top = low + (high - low) * 0.04, low + (high - low) * 0.72
    rows, around = 14, 40
    # The front, facing -y, stays open over the shirt.
    angles = [radians(-28) + radians(236) * i / around for i in range(around + 1)]
    vertices = []
    for row in range(rows + 1):
        z = bottom + (top - bottom) * row / rows
        band = [p for p in points if abs(p.z - z) < (high - low) * 0.06]
        axis = Vector(((min(p.x for p in band) + max(p.x for p in band)) / 2,
                       (min(p.y for p in band) + max(p.y for p in band)) / 2, z))
        reach = max((Vector((p.x, p.y, z)) - axis).length for p in band) + 0.05
        radii, under = [], []
        for angle in angles:
            out = Vector((cos(angle), sin(angle), 0))
            found = []
            for tree_ in (outer, inner):
                distance = tree_.ray_cast(axis + out * reach, -out, reach)[3]
                found.append(None if distance is None else reach - distance)
            radii.append(found[0])
            under.append(found[1] or 0.0)
        # Where the ray met a hole, carry the surface across from either side of it.
        known = [i for i, r in enumerate(radii) if r is not None]
        for i, radius in enumerate(radii):
            if radius is None:
                before = max((k for k in known if k < i), default=known[0])
                after = min((k for k in known if k > i), default=known[-1])
                f = (i - before) / (after - before) if after != before else 0.0
                radii[i] = radii[before] * (1 - f) + radii[after] * f
        for angle, radius, shirt_radius in zip(angles, radii, under):
            radius = max(radius - 0.006, shirt_radius + 0.004)
            vertices.append(axis + Vector((cos(angle), sin(angle), 0)) * radius)
    faces = [(row * (around + 1) + i, row * (around + 1) + i + 1,
              (row + 1) * (around + 1) + i + 1, (row + 1) * (around + 1) + i)
             for row in range(rows) for i in range(around)]
    mesh.clear_geometry()
    mesh.from_pydata(vertices, [], faces)
    mesh.update()
    # The denim's average colour, a shade darker as an inside.
    image = next(n.image for n in jacket.data.materials[0].node_tree.nodes
                 if n.type == "TEX_IMAGE" and any(link.to_socket.name == "Base Color"
                                                  for link in n.outputs["Color"].links))
    pixels = np.empty(len(image.pixels), dtype=np.float32)
    image.pixels.foreach_get(pixels)
    colour = np.median(pixels.reshape(-1, 4)[:, :3], axis=0) * 0.92
    material = bpy.data.materials.new("Lining")
    material.use_nodes = True
    shader = material.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (*(float(c) ** 2.2 for c in colour), 1.0)
    shader.inputs["Roughness"].default_value = 0.9
    mesh.materials.clear()
    mesh.materials.append(material)


textured = load(supplier / "orchard-male-textured.glb")
for obj in textured:
    if obj.type != "MESH":
        continue
    name = TRIPO[int(obj.name.split(".")[0].rsplit("_", 1)[1])]
    # The denim carries a printed hatching that reads as broken pixels.
    clean(obj, 2 if name == "Jacket" or name.startswith("Sleeve") else 0)
    # Small on screen: keeps the web build's download and texture memory modest.
    size = 1024 if name == "Head_Male_Swept" else 512
    for node in obj.data.materials[0].node_tree.nodes:
        if node.type == "TEX_IMAGE" and node.image.size[0] > size:
            node.image.scale(size, size)
            node.image.pack()
    skin(obj, name, tree([name]))
    obj["worn"] = True
for obj in textured:
    if obj.type != "MESH":
        bpy.data.objects.remove(obj, do_unlink=True)



original = bpy.data.objects["Head_Male_Swept"]
tip = nose([rig.matrix_world @ v.co for v in original.data.vertices], EYE_HEIGHT, 0.218)
for name, (file, scale, eyes) in HEADS.items():
    head = next(obj for obj in load(supplier / "heads" / (file + ".glb")) if obj.type == "MESH")
    for node in head.data.materials[0].node_tree.nodes:
        if node.type == "TEX_IMAGE" and any(link.to_socket.name == "Base Color"
                                            for link in node.outputs["Color"].links):
            pixels = np.empty(len(node.image.pixels), dtype=np.float32)
            node.image.pixels.foreach_get(pixels)
            pixels.reshape(-1, 4)[:, :3] *= HEAD_TINT
            node.image.pixels.foreach_set(pixels.clip(0, 1))
            node.image.scale(512, 512)
            node.image.pack()
    clean(head)
    face = nose([v.co for v in head.data.vertices], eyes, 1.0)
    place = Matrix.Translation((tip.x - face.x * scale, tip.y - face.y * scale,
                                EYE_HEIGHT - eyes * scale)) @ Matrix.Scale(scale, 4)
    print("HEAD", name, round(face.x, 3), round(face.y, 3), "tip", round(tip.x, 3), round(tip.y, 3))
    head.data.transform(rig.matrix_world.inverted() @ place)
    head.parent = rig
    head.matrix_parent_inverse.identity()
    head.matrix_basis.identity()
    head.name = name
    group = head.vertex_groups.new(name="mixamorig:Head")
    group.add(range(len(head.data.vertices)), 1.0, "REPLACE")
    head.modifiers.new("Player rig", "ARMATURE").object = rig
    head["worn"] = False

# The skinned parts now sit in rig space; measure them there.
rig.data.pose_position = "REST"
bpy.context.view_layer.update()
jacket, shirt = bpy.data.objects["Jacket"], bpy.data.objects["Tee"]

# Extras are authored at game height; bring them down into rig space.
field = load(assets / "supplier-field.glb")
# Slots and extras are fitted to the bind pose, not to whichever clip frame is current.
rig.data.pose_position = "REST"
bpy.context.view_layer.update()
world = {obj: obj.matrix_world.copy() for obj in field}
for obj in field:
    name = obj.name.split(".")[0]
    if name in TRIPO or name.startswith(FACE):
        bpy.data.objects.remove(obj, do_unlink=True)
        continue
    matrix = world[obj]
    matrix.translation /= HEIGHT
    if obj.type == "EMPTY":
        obj.parent = rig
        obj.parent_type = "BONE"
        obj.parent_bone = "mixamorig:" + SLOTS[name]
        bpy.context.view_layer.update()
        if name.startswith("Slot_Hand"):
            # Held tools must sit in the palm, just past the wrist.
            hand = rig.pose.bones[obj.parent_bone]
            matrix.translation = palm("Right" if name.endswith("_R") else "Left")[4]
        obj.matrix_world = matrix
        continue
    location, rotation, scale = matrix.decompose()
    hidden = scale.length <= 0.001
    worn = not hidden
    scale = Vector((1, 1, 1)) if hidden else scale
    obj.data.transform(Matrix.LocRotScale(location, rotation, scale / HEIGHT))
    obj.parent = None
    obj.matrix_world.identity()
    # Under-layers made for the old untextured body poke through the Tripo clothes as soon as
    # he bends. The nodes stay, because saved outfits name them.
    if name.startswith(("Waist", "Sock_")):
        obj.data.clear_geometry()
    if name == "JacketLining":
        lining(obj.data, jacket, shirt)
        worn = True
    parts = next(parts for prefixes, parts in SOURCES.values() if name.startswith(prefixes))
    side = name[-2:] if name[-2:] in ("_L", "_R") else ""
    if name == "JacketLining":
        parts = ("Jacket",)
    nearest = tree([p for p in TRIPO if p.startswith(parts) and
                    (not side or p[-2:] == side or p[-2:] not in ("_L", "_R"))])
    skin(obj, name, nearest)
    # The bare torso pokes through the Tripo jacket, so it only shows under the T-shirt.
    obj["worn"] = worn and name != "Body"

make_tools()
leisure.props(rig, lump, tool, solid, marker, leisure_pose)
rig.animation_data.action = None
for b in rig.pose.bones:
    b.location, b.rotation_quaternion = (0, 0, 0), (1, 0, 0, 0)
rig.data.pose_position = "POSE"
scaled = bpy.data.objects.new("Orchard", None)
bpy.context.collection.objects.link(scaled)
scaled.scale = (HEIGHT,) * 3
for obj in list(bpy.context.scene.objects):
    if obj.parent is None and obj is not scaled:
        obj.parent = scaled

# The game keeps its old model until the new one is exported, corrected and checked.
baked = assets / "supplier-rig.new.glb"
try:
    bpy.ops.export_scene.gltf(filepath=str(baked), export_format="GLB",
                              export_extras=True, export_yup=True, export_animations=True,
                              export_animation_mode="ACTIONS")
    align_climb(baked)
    baked.replace(assets / "supplier-rig.glb")
finally:
    baked.unlink(missing_ok=True)
