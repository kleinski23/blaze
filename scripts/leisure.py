"""The farmer's time off: music, lounging, and tasting the harvest.

There is no motion capture for these, so each clip is posed here: a captured sit or kneel
carries the body, and two-bone IK puts the hands on the props. Everything is in the rig's
1 m space, facing -y. Used by rig-player.py.
"""
from math import atan2, radians

import bpy
from mathutils import Matrix, Vector

FPS = 24  # set from the scene before posing
UP = Vector((0, 0, 1))
WRIST_BEND = radians(32)


def eased(f):
    f = min(max(f, 0.0), 1.0)
    return f * f * (3 - 2 * f)


class Body:
    """Poses one rig: lean the spine, tip the head, then place each hand."""

    def __init__(self, rig, mouth):
        self.rig, self.world = rig, rig.matrix_world.copy()
        head = self.rest("Head")
        self.mouth_local = head.inverted() @ Vector(mouth)
        self.sign, self.knuckle = {}, {}
        for side in ("Right", "Left"):
            wrist = self.rest(side + "Hand").translation
            along, across = self.frame(side, lambda n: self.rest(n).translation)
            normal = along.cross(across)
            thumb = self.rest(side + "HandThumb4").translation - wrist
            self.sign[side] = 1 if normal.dot(thumb) > 0 else -1
            self.knuckle[side] = (self.rest(side + "HandMiddle1").translation - wrist).length

    def bone(self, name):
        return self.rig.pose.bones["mixamorig:" + name]

    def rest(self, name):
        return self.world @ self.rig.data.bones["mixamorig:" + name].matrix_local

    def head_of(self, name):
        return self.world @ self.bone(name).head

    def mouth(self):
        return self.world @ self.bone("Head").matrix @ self.mouth_local

    def frame(self, side, at):
        """The finger direction and the little-finger-to-index direction of a hand."""
        along = (at(side + "HandMiddle1") - at(side + "Hand")).normalized()
        across = at(side + "HandIndex1") - at(side + "HandPinky1")
        return along, (across - along * across.dot(along)).normalized()

    def turn(self, name, rotation, pivot=None):
        """Rotate a bone, and all it carries, about its own head in world space."""
        pivot = self.head_of(name) if pivot is None else pivot
        move = Matrix.Translation(pivot) @ rotation.to_matrix().to_4x4() @ Matrix.Translation(-pivot)
        self.bone(name).matrix = self.world.inverted() @ move @ self.world @ self.bone(name).matrix
        bpy.context.view_layer.update()

    def bend(self, name, degrees):
        """Positive tips forward."""
        self.turn(name, Matrix.Rotation(radians(degrees), 3, "X").to_quaternion())

    def reach(self, side, grip, along, normal, elbow, curl):
        """Put the palm of `side` on `grip`, fingers running `along`, palm facing `normal`."""
        along = Vector(along).normalized()
        palm = Vector(normal)
        upper, fore, hand = side + "Arm", side + "ForeArm", side + "Hand"
        shoulder = self.head_of(upper)
        a = (self.head_of(fore) - shoulder).length
        b = (self.head_of(hand) - self.head_of(fore)).length
        pole = Vector(elbow)
        # A wrist only bends so far: where the fingers would break from the forearm, they give
        # way and the arm is solved again so the palm still lands on the grip.
        for _ in range(6):
            normal = (palm - along * palm.dot(along)).normalized()
            wrist = Vector(grip) - along * self.knuckle[side] * 0.85 - normal * 0.022
            span = wrist - shoulder
            length = min(max(span.length, abs(a - b) + 0.002), a + b - 0.002)
            toward = span.normalized()
            aside = (pole - toward * pole.dot(toward)).normalized()
            out = (a * a - b * b + length * length) / (2 * length)
            joint = shoulder + toward * out + aside * max(a * a - out * out, 0) ** 0.5
            end = shoulder + toward * length
            forearm = (end - joint).normalized()
            bend = forearm.angle(along)
            if bend <= WRIST_BEND:
                break
            axis = forearm.cross(along).normalized()
            along = Matrix.Rotation(WRIST_BEND, 3, axis) @ forearm
        self.turn(upper, (self.head_of(fore) - shoulder).rotation_difference(joint - shoulder))
        self.turn(fore, (self.head_of(hand) - self.head_of(fore))
                  .rotation_difference(end - self.head_of(fore)))
        # Turning the palm is the forearm's work; left to the hand it wrings the wrist.
        now_along, now_across = self.frame(side, self.head_of)
        have = now_along.cross(now_across) * self.sign[side]
        have -= forearm * have.dot(forearm)
        want = normal - forearm * normal.dot(forearm)
        if have.length > 0.1 and want.length > 0.1:
            twist = atan2(forearm.dot(have.cross(want)), have.dot(want))
            self.turn(fore, Matrix.Rotation(twist * 0.8, 3, forearm).to_quaternion())
        now_along, now_across = self.frame(side, self.head_of)
        now_normal = now_along.cross(now_across) * self.sign[side]
        have = Matrix((now_along, now_normal, now_along.cross(now_normal))).transposed()
        want = Matrix((along, normal, along.cross(normal))).transposed()
        self.turn(hand, (want @ have.transposed()).to_quaternion())
        axis = along.cross(normal).normalized()
        # One curl for the hand, or (first two fingers, the other two).
        first, last = (curl, curl) if isinstance(curl, (int, float)) else curl
        for finger in ("Index", "Middle", "Ring", "Pinky"):
            for segment in (1, 2, 3):
                name = f"{side}Hand{finger}{segment}"
                if "mixamorig:" + name in self.rig.pose.bones:
                    self.turn(name, Matrix.Rotation(radians(first if finger in ("Index", "Middle") else last), 3, axis).to_quaternion())

    def apply(self, base):
        for b in self.rig.pose.bones:
            b.location, b.rotation_quaternion = base[b.name]
            b.scale = (1, 1, 1)
        bpy.context.view_layer.update()


def pose_of(rig, clip):
    data = rig.animation_data
    action = bpy.data.actions[clip]
    data.action, data.action_slot = action, action.slots[0]
    bpy.context.scene.frame_set(0)
    pose = {b.name: (b.location.copy(), b.rotation_quaternion.copy()) for b in rig.pose.bones}
    data.action = None
    return pose


def lerp(a, b, f):
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a + (b - a) * f
    # One curl for the whole hand, met by one for each pair of fingers.
    if isinstance(a, (int, float)):
        a = (a, a)
    if isinstance(b, (int, float)):
        b = (b, b)
    return Vector(a).lerp(Vector(b), f)


def evaluate(body, base, keys, time):
    """Pose the body at `time` between the two keys around it."""
    later = next((i for i, k in enumerate(keys) if k[0] >= time), len(keys) - 1)
    (t0, a), (t1, b) = keys[max(later - 1, 0)], keys[later]
    f = eased((time - t0) / (t1 - t0)) if t1 > t0 else 1.0
    body.apply(base)
    body.bend("Spine", lerp(a["lean"], b["lean"], f))
    body.bend("Neck", lerp(a["nod"], b["nod"], f))
    mouth = body.mouth()
    for side, key in (("Right", "right"), ("Left", "left")):
        x, y = a[key](mouth), b[key](mouth)
        body.reach(side, *(lerp(p, q, f) for p, q in zip(x, y)))
    return body


def bake(body, base, name, keys):
    rig = body.rig
    data = rig.animation_data
    frames = round(keys[-1][0] * FPS)
    poses = []
    for frame in range(frames + 1):
        evaluate(body, base, keys, frame / FPS)
        # Read back through the matrices, which are what the solver wrote.
        poses.append({b.name: (b.location.copy(), b.matrix_basis.to_quaternion())
                      for b in rig.pose.bones})
    action = bpy.data.actions.new(name)
    data.action = action
    before = {}
    for frame, pose in enumerate(poses):
        for b in rig.pose.bones:
            location, rotation = pose[b.name]
            # Keep neighbouring quaternions on the same side, or the blend spins.
            if b.name in before:
                rotation.make_compatible(before[b.name])
            before[b.name] = rotation
            b.location, b.rotation_quaternion = location, rotation
            b.keyframe_insert("location", frame=frame)
            b.keyframe_insert("rotation_quaternion", frame=frame)
    slot = data.action_slot
    data.action = None
    track = data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, action).action_slot = slot
    track.mute = True


def hand(grip, along, normal, elbow, curl=20):
    """A hand placement; `grip` may be a point, or follow the mouth."""
    return lambda mouth: (grip(mouth) if callable(grip) else grip, along, normal, elbow, curl)


def near(x, y, z):
    return lambda mouth: mouth + Vector((x, y, z))


# Seated, hands resting on the thighs.
LAP_R = hand((-0.11, -0.09, 0.17), (0.25, -1, -0.15), (0, 0, -1), (-0.5, 1, -0.4))
LAP_L = hand((0.13, -0.09, 0.17), (-0.25, -1, -0.15), (0, 0, -1), (0.5, 1, -0.4))


def key(time, right=LAP_R, left=LAP_L, lean=4, nod=0):
    return time, {"right": right, "left": left, "lean": lean, "nod": nod}


def music():
    """Leaning back with the headphones on, nodding to the beat and tapping it on a thigh."""
    ear = hand(near(-0.115, 0.065, 0.02), (0.3, 0.1, 1), (1, -0.1, -0.2), (-1, -0.3, -0.7), 30)
    up = hand((0.13, -0.11, 0.2), (-0.25, -1, 0.15), (0, 0, -1), (1, 0.6, 0), 8)
    down = hand((0.13, -0.11, 0.165), (-0.25, -1, -0.2), (0, 0, -1), (1, 0.6, 0), 25)
    # Eighteen half beats make nine nods, so the loop closes on itself.
    return [key(i / 3, ear, down if i % 2 else up, -7, 13 if i % 2 else -3) for i in range(19)]


def relaxing():
    """Leaning back with the hands laced behind the head."""
    def behind(x):
        return hand(near(x, 0.135, 0.04), (-x * 20, 0.2, 0.3), (0, -1, 0), (x * 30, -0.2, -0.1), 25)
    r, l = behind(-0.05), behind(0.05)
    return [key(0, r, l, -12, -4), key(2.8, r, l, -15, -9), key(6.0, r, l, -12, -4)]


# The joint leaves the lips forward and to the side, held between the first two fingers.
JOINT_AIM = Vector((-0.55, -0.82, -0.1)).normalized()
JOINT_LENGTH, JOINT_HOLD = 0.125, 0.055
SMOKE_UP = Vector((0.05, -0.2, 1)).normalized()
SMOKE_AT = hand(lambda m: m + JOINT_AIM * JOINT_HOLD - SMOKE_UP * 0.03 + Vector((0.013, 0.018, 0)),
                SMOKE_UP, (0.6, 0.8, 0), (-1, 0.1, -0.9), (0, 65))
SMOKE_DOWN = hand((-0.15, -0.13, 0.23), (0.15, -0.85, 0.5), (1, 0.15, 0), (-0.5, 0.7, -0.8), (0, 65))


def joint():
    """Two slow draws, each held, then breathed out at the sky."""
    keys = [key(0, SMOKE_DOWN)]
    for start in (0.4, 5.0):
        keys += [key(start + 0.9, SMOKE_AT, nod=2), key(start + 2.0, SMOKE_AT, nod=-2),
                 key(start + 2.8, SMOKE_DOWN, lean=-2), key(start + 3.4, SMOKE_DOWN, lean=-6, nod=-22),
                 key(start + 4.4, SMOKE_DOWN)]
    return keys + [key(10.0, SMOKE_DOWN)]


# The bong's mouthpiece relative to the left grip, and its bowl relative to the mouthpiece.
BONG_TOP = Vector((-0.02, 0.0, 0.115))
BONG_AXIS = Vector((0.12, 0.3, 1)).normalized()
BONG_BOWL = Vector((-0.075, -0.035, -0.1))


def bong_at(tip):
    """The left hand holding the glass so that its mouthpiece is at `tip(mouth)`."""
    return hand(lambda m: tip(m) - BONG_AXIS * 0.115 + Vector((0.022, 0, 0)),
                (-0.3, -0.95, 0), (-1, 0.3, 0), (1, 0.4, -0.7), 45)


def bong(rest=LAP_R, held=lambda m: Vector((0.03, -0.15, 0.36)),
         pulled=hand((-0.17, -0.19, 0.33), (0.9, -0.3, 0.3), (0.2, 1, 0), (-1, 0.3, -0.5), 55)):
    """Light the bowl, draw through the glass, lift the bowl, clear it, breathe out."""
    low = bong_at(held)
    up = bong_at(lambda m: m + Vector((0, -0.012, -0.004)))

    def lighter(tip):
        return hand(lambda m: tip(m) + BONG_BOWL + Vector((-0.045, 0.01, 0.01)),
                    (0.9, -0.3, 0.3), (0.2, 1, 0), (-1, 0.3, -0.5), 55)

    at_mouth = lambda m: m + Vector((0, -0.012, -0.004))
    return [
        key(0, rest, low, 6), key(1.0, lighter(at_mouth), up, 14, 6),
        key(3.4, lighter(at_mouth), up, 12, 4), key(4.0, pulled, up, 6, -2),
        key(5.0, pulled, up, 0, -8), key(5.8, pulled, low, -6, -4),
        key(6.8, pulled, low, -10, -26), key(8.2, pulled, low, -6, -14),
        key(9.0, rest, low, 4),
    ]


# Gravity bong: where the bucket stands, and how the bottle is held.
BUCKET = Vector((0.0, -0.2, 0.0))
BUCKET_HEIGHT, BUCKET_RADIUS = 0.16, 0.108
BOTTLE_HEIGHT = 0.27
SUNK, RAISED = 0.08, 0.2  # height of the bottle's base
GB_KNEEL_LEAN = 34


def bottle_grip(base_at):
    """The left hand wrapped round the label of a bottle standing at `base_at(mouth)`."""
    return hand(lambda m: base_at(m) + Vector((0.052, 0.0, 0.085)),
                (-0.35, -0.94, 0), (-1, 0.35, 0), (1, 0.2, -0.6), 50)


def cap_grip(top_at):
    """The right hand on the cap, above the bottle whose neck is at `top_at(mouth)`."""
    return hand(lambda m: top_at(m) + Vector((-0.032, 0.008, 0.012)),
                (0.95, -0.3, -0.1), (0, 0.1, -1), (-1, 0.3, -0.4), 40)


def gravity():
    """Kneel at the bucket: light the bowl while the bottle rises and fills, unscrew, and drink
    the smoke down as the bottle sinks."""
    def standing(height):
        return lambda m: BUCKET + Vector((0, 0, height))

    def top_of(base_at):
        return lambda m: base_at(m) + Vector((0, 0, BOTTLE_HEIGHT))

    sunk, raised = standing(SUNK), standing(RAISED)
    at_mouth = lambda m: m + Vector((0, -0.01, -BOTTLE_HEIGHT - 0.008))
    drunk = lambda m: m + Vector((0, -0.01, -BOTTLE_HEIGHT - 0.008))
    aside = hand((-0.19, -0.13, 0.27), (0.95, -0.3, -0.1), (0, 0.1, -1), (-1, 0.3, -0.4), 40)
    rest_r = hand((-0.13, -0.12, 0.22), (0.2, -1, -0.3), (0, 0, -1), (-1, 0.5, 0))
    return [
        key(0, cap_grip(top_of(sunk)), bottle_grip(sunk), GB_KNEEL_LEAN, 16),
        key(1.0, cap_grip(top_of(sunk)), bottle_grip(sunk), GB_KNEEL_LEAN, 16),
        key(3.8, cap_grip(top_of(raised)), bottle_grip(raised), 10, 14),
        key(4.6, cap_grip(top_of(raised)), bottle_grip(raised), 12, 14),
        key(5.4, aside, bottle_grip(raised), 24, 6),
        key(6.2, aside, bottle_grip(at_mouth), 38, -6),
        key(8.0, aside, bottle_grip(drunk), 46, -10),
        key(8.8, aside, bottle_grip(sunk), 6, -8),
        key(9.8, rest_r, bottle_grip(sunk), -8, -28),
        key(11.2, rest_r, bottle_grip(sunk), 0, -10),
        key(12.0, rest_r, bottle_grip(sunk), 6, 0),
    ]


# Standing, arms hanging with the palms to the thighs; the other hand's work is placed from the lips.
HANG_R = hand((-0.17, -0.01, 0.40), (0, -0.1, -1), (1, 0, 0), (-1, 0.4, -0.2), 12)
HANG_L = hand((0.17, -0.01, 0.40), (0, -0.1, -1), (-1, 0, 0), (1, 0.4, -0.2), 12)
# The right hand low at the chest, holding the joint between draws.
CHEST_R = hand(lambda m: m + Vector((-0.14, -0.12, -0.27)), (0.15, -0.85, 0.5), (1, 0.15, 0),
               (-1, 0.5, -0.5), (0, 65))


def standing_music():
    """Headphones on, rocking on the spot to the beat with a free hand swinging."""
    ear = hand(near(-0.115, 0.065, 0.02), (0.3, 0.1, 1), (1, -0.1, -0.2), (-1, -0.3, -0.7), 30)
    out = hand((0.2, -0.06, 0.45), (0.1, -0.2, -1), (-1, 0, 0), (1, 0.4, -0.2), 14)
    swing = hand((0.17, -0.1, 0.48), (0.1, -0.4, -1), (-1, 0, 0), (1, 0.4, -0.2), 24)
    return [key(i / 3, ear, swing if i % 2 else out, -4 if i % 2 else 3, 10 if i % 2 else -4)
            for i in range(19)]


# The right arm hanging easy at the hip, the joint loose between two fingers.
REST_R = hand((-0.2, -0.07, 0.43), (0.1, -0.5, -0.85), (1, 0.2, 0), (-1, 0.6, -0.2), (10, 55))


def rolling():
    """Both hands at the chest work the paper, it is lifted to the lips to seal, and the
    finished roll stays in the right hand."""
    def working(side, lift):
        return hand(lambda m: m + Vector((side * 0.05, -0.13, -0.16 + lift)),
                    (-side * 0.85, -0.45, 0.25), (side * 0.25, 0.3, 0.9), (side, 0.4, -0.7), (30, 50))

    def licking(side, across):
        return hand(lambda m: m + Vector((side * 0.045 + across, -0.075, -0.045)),
                    (-side * 0.9, -0.2, 0.35), (0, 0.8, 0.6), (side, 0.2, -0.9), (30, 50))

    rest_l = hand((0.19, -0.05, 0.42), (0.1, -0.4, -1), (-1, 0.1, 0), (1, 0.6, -0.2), 18)
    keys = [key(0, REST_R, rest_l)]
    for i in range(8):
        flick = 0.011 if i % 2 else -0.011
        keys.append(key(0.7 + i * 0.25, working(-1, flick), working(1, -flick), 6, 20))
    return keys + [
        key(3.0, licking(-1, -0.02), licking(1, -0.02), 6, 14),
        key(3.6, licking(-1, 0.025), licking(1, 0.025), 6, 14),
        key(4.1, working(-1, 0), working(1, 0), 4, 16),
        key(4.6, CHEST_R, rest_l, 0, 6),
        key(5.0, REST_R, rest_l),
    ]


def standing_joint():
    """Two long draws, held, then blown out upwards with the head tipped back."""
    keys = [key(0, REST_R, HANG_L)]
    for start in (0.4, 5.0):
        keys += [key(start + 0.9, SMOKE_AT, HANG_L, nod=3), key(start + 2.0, SMOKE_AT, HANG_L, -3, nod=-2),
                 key(start + 2.8, REST_R, HANG_L, -5), key(start + 3.4, REST_R, HANG_L, -9, -24),
                 key(start + 4.4, REST_R, HANG_L)]
    return keys + [key(10.0, REST_R, HANG_L)]


def clips(rig, mouth, retarget, mocap):
    """Add the leisure clips to `rig`; `mouth` is where the lips are in the bind pose."""
    global FPS
    retarget(rig, mocap / "kneeling idle.fbx", "kneeling")
    FPS = bpy.context.scene.render.fps
    body = Body(rig, mouth)
    sit, kneel = pose_of(rig, "sit"), pose_of(rig, "kneeling")
    stand = pose_of(rig, "idle")
    track = rig.animation_data.nla_tracks["kneeling"]
    rig.animation_data.nla_tracks.remove(track)
    bpy.data.actions.remove(bpy.data.actions["kneeling"])
    for name, base, keys in (("music", sit, music()), ("relax", sit, relaxing()),
                             ("joint", sit, joint()), ("bong", sit, bong()),
                             ("gravity", kneel, gravity()),
                             ("roll", sit, rolling()), ("roll_stand", stand, rolling()),
                             ("music_stand", stand, standing_music()),
                             ("joint_stand", stand, standing_joint()),
                             ("bong_stand", stand, bong(
                                 HANG_R, lambda m: m + Vector((0.03, -0.15, -0.27)),
                                 hand(lambda m: m + Vector((-0.17, -0.19, -0.27)), (0.9, -0.3, 0.3),
                                      (0.2, 1, 0), (-1, 0.3, -0.5), 55)))):
        bake(body, base, name, keys)
    return body


def props(rig, lump, tool, solid, marker, pose_at):
    """The things those clips hold, each fitted at one moment of its clip."""
    paper, ember = solid("Paper", (0.58, 0.39, 0.21), 0.85), solid("Ember", (1.0, 0.45, 0.08), 0.6)
    ash = solid("Ash", (0.45, 0.43, 0.4), 0.9)
    glow = ember.node_tree.nodes["Principled BSDF"]
    glow.inputs["Emission Color"].default_value = (1.0, 0.18, 0.01, 1.0)
    glow.inputs["Emission Strength"].default_value = 2.5
    card = solid("Filter", (0.8, 0.66, 0.46))
    shell, pad = solid("Shell", (0.82, 0.42, 0.2), 0.45), solid("Pad", (0.14, 0.12, 0.11), 0.85)
    glass = solid("Glass", (0.72, 0.9, 0.88), 0.05)
    thick = solid("GlassLip", (0.86, 0.96, 0.95), 0.05)
    amber = solid("GlassAmber", (0.9, 0.56, 0.16), 0.08)
    glint = solid("Glint", (1.0, 1.0, 1.0), 0.1)
    water = solid("BongWater", (0.3, 0.62, 0.72), 0.08)
    steel = solid("BowlSteel", (0.62, 0.64, 0.66), 0.25, 0.8)
    herb, char = solid("Herb", (0.34, 0.44, 0.18), 0.95), solid("Char", (0.14, 0.1, 0.07), 0.95)
    flame = solid("Lighter", (0.9, 0.62, 0.16), 0.4)
    blaze = solid("Flame", (1.0, 0.75, 0.2), 0.6)
    towel = solid("Towel", (0.5, 0.45, 0.4), 1.0)
    pet = solid("Plastic", (0.84, 0.92, 0.9), 0.08)
    # The game fades these two in and out as the chambers fill and clear.
    milk = solid("BottleSmoke", (0.95, 0.94, 0.88), 0.9)
    haze = solid("BongSmoke", (0.95, 0.94, 0.88), 0.9)
    red, cream = solid("RedLabel", (0.74, 0.14, 0.12), 0.4), solid("LabelBand", (0.95, 0.91, 0.8), 0.45)

    def clear(material, alpha):
        material.blend_method = "BLEND"
        material.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = alpha

    for material, alpha in ((glass, 0.26), (thick, 0.6), (amber, 0.8), (glint, 0.55),
                            (water, 0.42), (pet, 0.22), (milk, 0.75), (haze, 0.75)):
        clear(material, alpha)
    lit_blaze = blaze.node_tree.nodes["Principled BSDF"]
    lit_blaze.inputs["Emission Color"].default_value = (1.0, 0.45, 0.02, 1.0)
    lit_blaze.inputs["Emission Strength"].default_value = 3.0

    def lathe(material, base, axis, profile, sides=36, ribs=0):
        """A smooth solid of revolution: `profile` is (height along `axis`, radius) pairs.
        `ribs` flutes it that many times round."""
        from math import cos, pi, sin
        axis = Vector(axis).normalized()
        frame = axis.to_track_quat("Z", "Y").to_matrix()
        vertices = []
        for height, radius in profile:
            for i in range(sides):
                turn = 2 * pi * i / sides
                out = radius * (1 + 0.07 * abs(sin(turn * ribs / 2)) if ribs else 1)
                vertices.append(Vector(base) + frame @ Vector((out * cos(turn), out * sin(turn), height)))
        faces = [(ring * sides + i, ring * sides + (i + 1) % sides,
                  (ring + 1) * sides + (i + 1) % sides, (ring + 1) * sides + i)
                 for ring in range(len(profile) - 1) for i in range(sides)]
        mesh = bpy.data.meshes.new(material.name)
        mesh.from_pydata(vertices, [], faces)
        mesh.materials.append(material)
        for face in mesh.polygons:
            face.use_smooth = not ribs
        piece = bpy.data.objects.new(material.name, mesh)
        bpy.context.collection.objects.link(piece)
        return piece

    def ring(material, base, axis, height, radius, width=0.004):
        """A bead of thick glass or metal round an opening."""
        return lathe(material, base, axis, [(height - width, radius), (height - width / 2, radius + width / 2),
                                            (height + width / 2, radius + width / 2), (height + width, radius),
                                            (height, radius - width / 3), (height - width, radius)])

    def funnel(base, axis):
        """A glass slide bowl with its knob and a packed, glowing top."""
        axis = Vector(axis).normalized()
        side = axis.orthogonal().normalized()
        at = lambda h: Vector(base) + axis * h
        return [
            lathe(glass, base, axis, [(0.0, 0.006), (0.012, 0.0065), (0.02, 0.01), (0.04, 0.019)]),
            ring(amber, base, axis, 0.012, 0.0075, 0.005),
            ring(thick, base, axis, 0.04, 0.019),
            lump("ball", amber, at(0.022) + side * 0.017, (0.012, 0.012, 0.012)),
            lathe(herb, base, axis, [(0.016, 0.004), (0.028, 0.012), (0.036, 0.0155), (0.039, 0.011), (0.041, 0.0)]),
            lump("ball", ember, at(0.04) + side * 0.004, (0.009, 0.009, 0.005)),
            lump("ball", char, at(0.0395) - side * 0.005, (0.011, 0.011, 0.005)),
        ]

    def rod(material, a, b, width):
        a, b = Vector(a), Vector(b)
        return lump("rod", material, (a + b) / 2, (width, width, (b - a).length),
                    (b - a).to_track_quat("Z", "Y").to_matrix())

    def held(name, side, pieces):
        """Carry pieces built around the posed hand back to the bind pose, riding that hand."""
        bone = "mixamorig:" + side
        rig.data.pose_position = "POSE"  # bound() left it in the bind pose
        bpy.context.view_layer.update()
        posed = rig.matrix_world @ rig.pose.bones[bone].matrix
        back = rig.matrix_world @ rig.data.bones[bone].matrix_local @ posed.inverted()
        for piece in pieces:
            piece.data.transform(back)
        return bound(name, pieces, side), back

    def bound(name, pieces, bone):
        """Parenting to a bone only holds if the rig is in its bind pose."""
        rig.data.pose_position = "REST"
        bpy.context.view_layer.update()
        return tool(name, pieces, bone)

    # The lips at each reference moment come from the posed head.
    body = pose_at("joint", 1.3)
    lips = body.mouth()
    at = lambda along: lips + JOINT_AIM * JOINT_LENGTH * along
    # A cone, thin at the lips, with the lit end well clear of the fingers.
    pieces = [rod(card, at(0), at(0.2), 0.0095)]
    pieces += [rod(paper, at(a), at(b), width) for a, b, width in
               ((0.2, 0.45, 0.0115), (0.45, 0.68, 0.014), (0.68, 0.88, 0.0165))]
    pieces += [rod(ash, at(0.88), at(0.93), 0.016), rod(ember, at(0.93), at(1.0), 0.015)]
    lit, back = held("Tool_Joint", "RightHand", pieces)
    marker("Tip_Joint", lit, back @ at(1.04))

    # The paper being rolled, stretched between the two hands.
    body = pose_at("roll", 1.2)
    middle = body.mouth() + Vector((0, -0.145, -0.145))
    across = Vector((0.045, 0, 0))
    held("Tool_Paper", "LeftHand", [
        rod(card, middle - across, middle + across, 0.014),
        rod(herb, middle - across * 0.8 + Vector((0, 0, 0.006)),
            middle + across * 0.8 + Vector((0, 0, 0.006)), 0.008),
    ])

    # Headphones are built on the bind pose's head: two cups and a band over the hair.
    from math import cos, pi, sin
    ear, over = Vector((0.0, 0.016, 0.866)), 0.114
    cups = []
    for side in (-1, 1):
        out = ear + Vector((side * 0.083, 0, 0))
        cups += [rod(shell, out, out + Vector((side * 0.024, 0, 0)), 0.058),
                 rod(pad, out - Vector((side * 0.014, 0, 0)), out, 0.05)]
    arc = [ear + Vector((0.098 * cos(a), 0, over * sin(a))) for a in (i * pi / 14 for i in range(15))]
    cups += [rod(shell, a, b + (b - a) * 0.2, 0.014) for a, b in zip(arc, arc[1:])]
    bound("Tool_Headphones", cups, "Head")

    body = pose_at("bong", 2.0)
    top = body.mouth() + Vector((0, -0.012, -0.004))
    axis = BONG_AXIS
    foot = top - axis * 0.2
    bowl = top + BONG_BOWL
    # A beaker bong: wide foot, long neck, flared lip.
    beaker = [(0.004, 0.0), (0.004, 0.046), (0.012, 0.05), (0.03, 0.045), (0.055, 0.03),
              (0.075, 0.021), (0.12, 0.02), (0.188, 0.02), (0.2, 0.027)]
    stem = bowl - (foot + axis * 0.022)
    piece, _ = held("Tool_Bong", "LeftHand", [
        lathe(glass, foot, axis, beaker),
        lathe(thick, foot, axis, [(-0.002, 0.0), (-0.002, 0.044), (0.004, 0.048), (0.006, 0.0)]),
        lathe(water, foot, axis, [(0.007, 0.0), (0.008, 0.043), (0.014, 0.047), (0.03, 0.042),
                                  (0.038, 0.038), (0.038, 0.0)]),
        ring(thick, foot, axis, 0.2, 0.027),
        ring(amber, foot, axis, 0.078, 0.022, 0.006),
        ring(amber, foot, axis, 0.182, 0.021),
        lathe(thick, foot + axis * 0.022, stem, [(0.0, 0.005), (stem.length, 0.0065)], 12),
        rod(glint, foot + axis * 0.085 + Vector((-0.012, -0.017, 0)),
            foot + axis * 0.17 + Vector((-0.012, -0.017, 0)), 0.0035),
        rod(glint, foot + axis * 0.015 + Vector((-0.028, -0.039, 0)),
            foot + axis * 0.04 + Vector((-0.021, -0.031, 0)), 0.005),
        *funnel(bowl - axis * 0.012, axis),
    ])
    _, back = held("Tool_BongSmoke", "LeftHand", [
        lathe(haze, foot, axis, [(0.04, 0.0), (0.04, 0.036), (0.055, 0.0275), (0.075, 0.018),
                                 (0.12, 0.017), (0.19, 0.017), (0.19, 0.0)]),
    ])
    marker("Tip_Bowl", piece, back @ (bowl + axis * 0.036))

    spot = bowl + Vector((-0.045, 0.01, 0.01))
    flicker = spot + Vector((0.028, 0, 0.036))
    held("Tool_Lighter", "RightHand", [
        lump("box", flame, spot, (0.024, 0.016, 0.045)),
        lump("box", steel, spot + Vector((0, 0, 0.028)), (0.022, 0.014, 0.012)),
        lathe(blaze, flicker - Vector((0, 0, 0.012)), (0.35, 0, 1),
              [(0.0, 0.0), (0.006, 0.007), (0.014, 0.006), (0.03, 0.0)], 12),
    ])

    # The water jar: a ribbed glass drinks dispenser with a steel tap, on a tea towel.
    r, h = BUCKET_RADIUS, BUCKET_HEIGHT
    up = (0, 0, 1)
    tap = BUCKET + Vector((r * 0.93, -r * 0.45, 0.03))
    out = Vector((0.9, -0.44, 0)).normalized()
    wall = [
        lump("box", towel, BUCKET + Vector((0, 0, 0.003)), (r * 2.7, r * 2.5, 0.006),
             Matrix.Rotation(0.18, 3, "Z")),
        lathe(glass, BUCKET, up, [(0.008, r * 0.9), (0.02, r), (h * 0.66, r)], 72, ribs=36),
        lathe(glass, BUCKET, up, [(h * 0.66, r), (h * 0.9, r), (h, r * 0.96)], 48),
        lathe(thick, BUCKET, up, [(0.006, 0.0), (0.006, r * 0.9), (0.016, r * 0.95), (0.018, 0.0)]),
        ring(steel, BUCKET, up, h, r * 0.965, 0.008),
        lathe(water, BUCKET, up, [(0.019, 0.0), (0.02, r * 0.93), (h - 0.04, r * 0.96), (h - 0.035, 0.0)]),
        ring(thick, BUCKET, up, h - 0.04, r * 0.955, 0.0025),
        rod(steel, tap, tap + out * 0.035, 0.018),
        rod(steel, tap + out * 0.03, tap + out * 0.045 - Vector((0, 0, 0.02)), 0.012),
        rod(steel, tap + out * 0.028, tap + out * 0.028 + Vector((0, 0, 0.024)), 0.007),
        lump("ball", steel, tap + out * 0.028 + Vector((0, 0, 0.028)), (0.016, 0.016, 0.009)),
        rod(glint, BUCKET + Vector((-r * 0.5, -r * 0.9, h * 0.2)),
            BUCKET + Vector((-r * 0.5, -r * 0.9, h * 0.88)), 0.006),
    ]
    tool("Tool_Bucket", wall, None)

    pose_at("gravity", 0.5)
    base = BUCKET + Vector((0, 0, SUNK))
    neck = base + Vector((0, 0, BOTTLE_HEIGHT))
    # A two-litre bottle, curved at foot and shoulder, with a plain red label.
    held("Tool_Bottle", "LeftHand", [
        lathe(pet, base, up, [(0.006, 0.0), (0.0, 0.026), (0.012, 0.041), (0.05, 0.039), (0.135, 0.039),
                              (0.165, 0.042), (0.19, 0.038), (0.215, 0.026), (0.235, 0.0155),
                              (0.262, 0.014)]),
        lathe(red, base, up, [(0.058, 0.0405), (0.132, 0.0405)]),
        lathe(cream, base, up, [(0.074, 0.0412), (0.08, 0.0412)]),
        lathe(cream, base, up, [(0.112, 0.0412), (0.115, 0.0412)]),
        ring(thick, base, up, 0.248, 0.0155, 0.003),
        ring(thick, base, up, 0.135, 0.039, 0.002),
        rod(glint, base + Vector((-0.02, -0.038, 0.14)), base + Vector((-0.02, -0.038, 0.19)), 0.0045),
        rod(glint, base + Vector((-0.02, -0.036, 0.016)), base + Vector((-0.02, -0.036, 0.052)), 0.0045),
    ])
    held("Tool_BottleSmoke", "LeftHand", [
        lathe(milk, base, up, [(0.012, 0.0), (0.014, 0.036), (0.05, 0.036), (0.135, 0.036), (0.165, 0.039),
                               (0.19, 0.035), (0.215, 0.023), (0.235, 0.012), (0.262, 0.0115),
                               (0.262, 0.0)]),
    ])

    # On the bottle until it is unscrewed, then in the right hand.
    cap, back = held("Tool_Cap", "RightHand", [
        lathe(red, neck, up, [(-0.01, 0.0185), (0.014, 0.0185), (0.017, 0.015), (0.018, 0.0)], 48, ribs=24),
        ring(red, neck, up, -0.01, 0.018, 0.003),
        lathe(steel, neck, up, [(0.016, 0.009), (0.022, 0.009)]),
        *funnel(neck + Vector((0, 0, 0.022)), up),
    ])
    marker("Tip_Cap", cap, back @ (neck + Vector((0, 0, 0.06))))
