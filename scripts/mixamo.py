"""Bake a Mixamo FBX clip onto the farmer's rig.

Download clips from mixamo.com as "FBX Binary, Without Skin, 30 fps" into
doc/art-reference/mixamo/clips. Only the motion is read. Never commit the raw files: Mixamo lets
the motion ship inside a game, but the files themselves may not be passed on. Git ignores the
folder, so keep a copy outside the repository and put it back there to bake.
"""
import bpy
from math import pi
from pathlib import Path

from mathutils import Matrix, Vector

# The bone each one points at, where it has more than one child.
AIMS = {"Hips": "Spine", "Spine2": "Neck", "LeftHand": "LeftHandMiddle1",
        "RightHand": "RightHandMiddle1"}


def short(name):
    return name.split(":")[-1]


def heading(bones, name):
    """Which way a bone runs at rest, or None for a tip."""
    bone = bones[name]
    wanted = AIMS.get(short(name))
    children = [c for c in bone.children if wanted is None or short(c.name) == wanted]
    if not children:
        return None
    return (children[0].head_local - bone.head_local).normalized()


def retarget(rig, path, name, climbing=False, lift=0.0):
    """Add `path` to `rig` as a muted NLA track called `name`; return the action and its travel.

    The hips keep their sway but lose their travel over the ground (and up, when `climbing`):
    the game moves the farmer itself. `lift` raises the hips, and like the travel returned is in
    the rig's world units.
    """
    if not Path(path).is_file():
        raise FileNotFoundError(
            f"No clip at {path}. Raw Mixamo files are not in git: put your own copy back there, "
            'or download the clip from mixamo.com as "FBX Binary, Without Skin, 30 fps".')
    fps = bpy.context.scene.render.fps
    before = set(bpy.data.objects)
    had = set(bpy.data.actions)
    bpy.ops.import_scene.fbx(filepath=str(path), automatic_bone_orientation=False)
    # The importer switches the scene to the file's frame rate.
    pace = fps / bpy.context.scene.render.fps
    imported = [o for o in bpy.data.objects if o not in before]
    source = next(o for o in imported if o.type == "ARMATURE")
    clip = source.animation_data.action
    theirs = {short(b.name): b.name for b in source.data.bones}

    # The ladder clips climb with their backs to where every other clip faces.
    if climbing:
        source.matrix_world = Matrix.Rotation(pi, 4, "Z") @ source.matrix_world
        bpy.context.view_layer.update()
    world, other = rig.matrix_world, source.matrix_world
    turn, their_turn = world.to_quaternion(), other.to_quaternion()
    order = list(rig.data.bones)  # parents come before children
    rest_of, their_rest, lean = {}, {}, {}
    for bone in order:
        mine, match = bone.name, theirs.get(short(bone.name))
        rest_of[mine] = turn @ bone.matrix_local.to_quaternion()
        if not match:
            continue
        their_rest[mine] = their_turn @ source.data.bones[match].matrix_local.to_quaternion()
        # Swing this rig's rest limb onto theirs, so an A-pose and a T-pose agree.
        a, b = heading(rig.data.bones, mine), heading(source.data.bones, match)
        lean[mine] = (turn @ a).rotation_difference(their_turn @ b) if a and b else None
    for bone in order:
        if bone.name in lean and lean[bone.name] is None and bone.parent:
            lean[bone.name] = lean.get(bone.parent.name)

    hips = next(b for b in order if short(b.name) == "Hips")
    my_hips = world @ hips.head_local
    their_hips = other @ source.data.bones[theirs["Hips"]].head_local
    scale = my_hips.z / their_hips.z

    data = rig.animation_data or rig.animation_data_create()
    start, end = (int(round(v)) for v in clip.frame_range)
    bpy.context.scene.frame_set(start)
    first = (other @ source.pose.bones[theirs["Hips"]].head).copy()
    bpy.context.scene.frame_set(end)
    over = other @ source.pose.bones[theirs["Hips"]].head - first
    travel = over * scale
    frames = []
    for frame in range(start, end + 1):
        bpy.context.scene.frame_set(frame)
        pose = {}  # bone -> armature-space matrix
        keys = {}
        for bone in order:
            mine = bone.name
            parent = bone.parent
            offset = (parent.matrix_local.inverted() @ bone.matrix_local
                      if parent else bone.matrix_local)
            carried = (pose[parent.name] @ offset) if parent else offset
            basis = Matrix.Identity(4)
            if mine in their_rest:
                moving = source.pose.bones[theirs[short(mine)]]
                now = their_turn @ moving.matrix.to_quaternion()
                wanted = (now @ their_rest[mine].inverted()
                          @ (lean[mine] or Vector((0, 0, 1)).rotation_difference((0, 0, 1)))
                          @ rest_of[mine])
                spot = carried.translation
                if bone == hips:
                    moved = (other @ moving.head - their_hips) * scale
                    # Sway about where the clip starts, or the planted feet would slide.
                    sway = (other @ moving.head - first
                            - over * ((frame - start) / max(end - start, 1))) * scale
                    moved.x, moved.y = sway.x, sway.y
                    if climbing:
                        moved.z = 0.0
                    moved.z += lift
                    spot = world.inverted() @ (my_hips + moved)
                desired = Matrix.LocRotScale(spot, turn.inverted() @ wanted, carried.to_scale())
                basis = carried.inverted() @ desired
            pose[mine] = carried @ basis
            keys[mine] = basis.decompose()[:2]
        frames.append(keys)

    # Land the last pose on a whole frame: the export drops a fraction, and the loop hitches.
    if len(frames) > 1:
        pace = round((len(frames) - 1) * pace) / (len(frames) - 1)

    action = bpy.data.actions.new(name)
    data.action = action
    for index, keys in enumerate(frames):
        for bone in order:
            moving = rig.pose.bones[bone.name]
            moving.rotation_mode = "QUATERNION"
            moving.location, moving.rotation_quaternion = keys[bone.name]
            moving.keyframe_insert("location", frame=index * pace)
            moving.keyframe_insert("rotation_quaternion", frame=index * pace)
    slot = data.action_slot
    data.action = None
    strip = data.nla_tracks.new()
    strip.name = name
    strip.strips.new(name, 0, action).action_slot = slot
    strip.mute = True

    bpy.context.scene.render.fps = fps
    for obj in imported:
        bpy.data.objects.remove(obj, do_unlink=True)
    for extra in set(bpy.data.actions) - had - {action}:
        bpy.data.actions.remove(extra)
    return action, travel
