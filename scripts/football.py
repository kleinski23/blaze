"""The moves of a football match: running with the ball, kicks, and a keeper's saves.

There is no motion capture for these yet, so each one is posed here from a few key moments, drawn
through smoothly and baked. A captured clip can take the place of any of them later, by its name.

Everything is in metres around a figure 1.94 m tall, who stands on zero facing -y, with +x on
their left. The game draws them at 0.78 of that. Used by model-people.py.

The game counts on these moments (see squad.rs):
    pass       the foot meets the ball at 0.20 s
    shoot      ... at 0.30 s
    volley     the foot meets the ball at 0.24 s, 0.72 m up
    header     the forehead at 0.30 s, 1.55 m up
    bicycle    the foot at 0.44 s, 1.62 m up, with the goal behind them
    throw      the ball leaves the hand at 0.45 s
    dive_*     full stretch at 0.42 s, on the ground at 0.62 s, up again at 1.17 s
    place, punt      the foot meets the ball at 0.50 s, on the ground and 0.46 m up; as long as PLACE_TIME and PUNT_TIME
    run, walk, fly   one stride each, the right foot reaching for the ball as they begin
    shuffle    the feet open and close once
    scissors, feint_*, cut   as long as SCISSORS_TIME, FEINT_TIME and CUT_TIME in play.rs; fooled as FOOLED_TIME
    knees to pound   played over and over for as long as it lasts, ending as they begin
"""
from math import acos, cos, degrees, pi, radians, sin

import bpy
from mathutils import Matrix, Quaternion, Vector

FPS = 30
SIDES = (("Left", 1), ("Right", -1))
SPINE = ("Spine", "Spine1", "Spine2")
FINGERS = ("Index", "Middle", "Ring", "Pinky")
# Ball sizes and places are the game's, in the figure's own metres.
SCALE = 0.78
BALL = 0.135 / SCALE
# How far in front of them a keeper hugs it.
HUGGED = 0.25


def eased(f):
    f = min(max(f, 0.0), 1.0)
    return f * f * (3 - 2 * f)


def turned(pitch=0.0, roll=0.0, yaw=0.0):
    """Leaning forward by `pitch` and to their left by `roll`, after turning to their left by `yaw`."""
    return (Quaternion((0, 1, 0), radians(roll)) @ Quaternion((1, 0, 0), radians(pitch))
            @ Quaternion((0, 0, 1), radians(yaw)))


def frame(along, aside):
    """A turn whose axes are `along`, then `aside` squared off to it."""
    x = Vector(along).normalized()
    y = Vector(aside)
    y = (y - x * y.dot(x)).normalized()
    return Matrix((x, y, x.cross(y))).transposed()


def between(one, other):
    """The turn that takes the first frame to the second."""
    return (other @ one.transposed()).to_quaternion()


def plain(**given):
    """Standing easy. A pose is this with some of it changed."""
    pose = {
        # The hips: moved from where they are at rest, and turned.
        "hips": (0, 0, 0), "turn": (0, 0, 0),
        # The back: bent forward, to the left and round to the left. The head is turned in the world.
        "back": (0, 0, 0), "head": (0, 0, 0),
        # An ankle, the way its toes point (down, out to the left, tipped), and where the knee goes.
        "left_foot": ("world", (0.145, 0.053, 0.145)), "right_foot": ("world", (-0.138, 0.053, 0.145)),
        "left_toes": (0, 0, 0), "right_toes": (0, 0, 0),
        "left_knee": (0.12, -1, 0), "right_knee": (-0.12, -1, 0),
        # A wrist, where the elbow goes, the way the palm faces, and how far the fingers curl.
        "left_hand": ("chest", (0.285, -0.02, 0.915)), "right_hand": ("chest", (-0.285, -0.02, 0.915)),
        "left_elbow": (0.5, 1, 0), "right_elbow": (-0.5, 1, 0),
        "left_palm": (-1, 0, 0), "right_palm": (1, 0, 0),
        "left_curl": 18, "right_curl": 18,
        # How far the hand gives way at the wrist, toward the back of it.
        "left_wrist": 0, "right_wrist": 0,
    }
    pose.update(given)
    return pose


def mirrored(pose):
    """The same to the other side."""
    swap = lambda name: name.replace("left_", "#").replace("right_", "left_").replace("#", "right_")
    out = {}
    for name, value in pose.items():
        if isinstance(value, tuple) and isinstance(value[0], str):
            value = (value[0], (-value[1][0], *value[1][1:]))
        elif name in ("turn", "back", "head") or name.endswith("_toes"):
            value = (value[0], -value[1], -value[2])
        elif isinstance(value, tuple):
            value = (-value[0], *value[1:])
        out[swap(name)] = value
    return out


class Figure:
    """Works out every bone from a pose, starting from how the rig rests."""

    def __init__(self, rig):
        self.rig = rig
        self.scale = rig.matrix_world.to_scale().x
        self.spot, self.rest, self.parent = {}, {}, {}
        for bone in rig.data.bones:
            name = bone.name.removeprefix("mixamorig:")
            whole = rig.matrix_world @ bone.matrix_local
            self.spot[name], self.rest[name] = whole.translation.copy(), whole.to_quaternion()
            self.parent[name] = bone.parent.name.removeprefix("mixamorig:") if bone.parent else None
        self.order = [bone.name.removeprefix("mixamorig:") for bone in rig.data.bones]

    def way(self, one, other):
        return self.spot[other] - self.spot[one]

    def solve(self, pose):
        """Turns a pose, every limb already placed in the world, into a turn for each bone."""
        turns, place = {}, {}

        def join(name):
            """Where a joint has got to: it goes with the bone it hangs from."""
            up = self.parent[name]
            if up is None:
                return self.spot[name] + Vector(pose["hips"])
            return place[up] + turns[up] @ self.way(up, name)
        turns["Hips"], place["Hips"] = turned(*pose["turn"]), join("Hips")
        bend, lean, twist = pose["back"]
        for name in SPINE:
            place[name] = join(name)
            turns[name] = turns[self.parent[name]] @ turned(bend / 3, lean / 3, twist / 3)
        head = turned(*pose["head"])
        place["Neck"] = join("Neck")
        turns["Neck"] = turns["Spine2"].slerp(head, 0.45)
        place["Head"], turns["Head"] = join("Head"), head
        for side, sign in SIDES:
            low = side.lower()
            self.leg(turns, place, join, side, pose[low + "_foot"], pose[low + "_toes"], pose[low + "_knee"])
            self.arm(turns, place, join, side, sign, pose[low + "_hand"], pose[low + "_elbow"], pose[low + "_palm"],
                     pose[low + "_curl"], pose[low + "_wrist"])
        for name in self.order:
            turns.setdefault(name, turns.get(self.parent[name]))
            if name not in place:
                place[name] = join(name)
        return turns, place

    def limb(self, turns, place, join, names, target, pole, fore):
        """Bends a limb of two bones so its end reaches `target`, its joint going toward `pole`.
        `fore` says which way that joint points at rest."""
        upper, lower, end = names
        root = place[upper] = join(upper)
        a, b = self.way(upper, lower), self.way(lower, end)
        span = Vector(target) - root
        far = min(max(span.length, abs(a.length - b.length) + 0.01), (a.length + b.length) * 0.998)
        toward = span.normalized()
        pole = Vector(pole)
        aside = pole - toward * pole.dot(toward)
        aside = aside.normalized() if aside.length > 1e-4 else toward.orthogonal().normalized()
        out = (a.length ** 2 - b.length ** 2 + far * far) / (2 * far)
        joint = root + toward * out + aside * max(a.length ** 2 - out * out, 0) ** 0.5
        hinge, rested = aside.cross(toward), Vector(fore).cross((a + b).normalized())
        turns[upper] = between(frame(a, rested), frame(joint - root, hinge))
        place[lower] = joint
        turns[lower] = between(frame(b, rested), frame(root + toward * far - joint, hinge))
        place[end] = root + toward * far

    def leg(self, turns, place, join, side, ankle, toes, knee):
        self.limb(turns, place, join, (side + "UpLeg", side + "Leg", side + "Foot"), ankle, knee, (0, -1, 0))
        # The toes stay flat on the ground while the heel comes up off it.
        foot = toes if isinstance(toes, Quaternion) else turned(*toes)
        turns[side + "Foot"] = foot
        place[side + "ToeBase"] = join(side + "ToeBase")
        down = max(0.0, min((foot @ Vector((0, -1, 0))).dot(Vector((0, 0, -1))), 0.8))
        flat = eased((0.24 - place[side + "Foot"].z) / 0.07) if down > 0 else 0
        axis = (foot @ Vector((1, 0, 0))).normalized()
        turns[side + "ToeBase"] = Quaternion(axis, -acos(max(min(1 - down * down, 1), -1)) * 0.75 * flat) @ foot

    def arm(self, turns, place, join, side, sign, wrist, elbow, palm, curl, give):
        chest = turns["Spine2"]
        shoulder = side + "Shoulder"
        place[shoulder] = join(shoulder)
        turns[shoulder] = chest
        # Reaching up lifts the shoulder too.
        up = (chest.inverted() @ (Vector(wrist) - join(side + "Arm"))).normalized().z
        turns[shoulder] = chest @ Quaternion((0, 1, 0), radians(-sign * 32 * eased((up + 0.25) / 1.2)))
        upper, fore, hand = side + "Arm", side + "ForeArm", side + "Hand"
        self.limb(turns, place, join, (upper, fore, hand), wrist, elbow, (0, 1, 0))
        # The palm: most of the way round is the forearm's work.
        along = self.way(hand, side + "HandMiddle1").normalized()
        inner = Vector((-sign, 0, 0))
        inner = (inner - along * inner.dot(along)).normalized()
        now = turns[fore]
        way = (now @ self.way(fore, hand)).normalized()
        have, want = now @ inner, Vector(palm)
        have, want = have - way * have.dot(way), want - way * want.dot(way)
        twist = 0.0
        if have.length > 0.05 and want.length > 0.05:
            twist = have.angle(want)
            twist = twist if have.cross(want).dot(way) > 0 else -twist
        turns[fore] = Quaternion(way, twist * 0.6) @ now
        held = Quaternion(way, twist) @ now
        axis = held @ along.cross(inner)
        turns[hand] = Quaternion(axis, radians(-give)) @ held
        for finger in FINGERS + ("Thumb",):
            share = 0.45 if finger == "Thumb" else 1.0
            for n in (1, 2, 3):
                name = f"{side}Hand{finger}{n}"
                if name in self.spot:
                    up = turns[self.parent[name]]
                    axis = along.cross(inner)
                    turns[name] = up @ Quaternion(axis, radians(curl * share * (0.8 if n == 1 else 1.0)))

    def basis(self, turns, name):
        """A bone's own turn, the way a clip keeps it."""
        up = self.parent[name]
        rest = self.rest[name]
        own = turns[name] if up is None else turns[up].inverted() @ turns[name]
        return rest.inverted() @ own @ rest

    def shift(self, place):
        """How far the hips have moved, the way a clip keeps it."""
        return self.rest["Hips"].inverted() @ (place["Hips"] - self.spot["Hips"]) / self.scale

    def place_limbs(self, turns_place, spot):
        """A foot or hand given against the hips or the chest, in the world."""
        turns, place = turns_place
        where, at = spot
        if where == "world":
            return Vector(at)
        bone = {"hips": "Hips", "chest": "Spine2"}[where]
        return place[bone] + turns[bone] @ (Vector(at) - self.spot[bone])


def through(times, values, t, loop):
    """A smooth line through `values` at `times`, never stopping at one on the way."""
    n = len(times)
    if n == 1:
        return values[0]
    if t <= times[0] and not loop:
        return values[0]
    if t >= times[-1] and not loop:
        return values[-1]
    k = max(i for i in range(n - 1) if times[i] <= t + 1e-9)
    span = times[k + 1] - times[k]
    f = (t - times[k]) / span

    def slope(i):
        if loop and i in (0, n - 1):
            before, after = times[n - 1] - times[n - 2], times[1] - times[0]
            a, b = values[n - 2], values[1]
            return (b - a) / (before + after)
        if i in (0, n - 1):
            return values[0] * 0
        a, b = (values[i] - values[i - 1]) / (times[i] - times[i - 1]), (values[i + 1] - values[i]) / (times[i + 1] - times[i])
        # The two sides weigh in by how near they are, and a turning point is not overshot.
        out = (a * (times[i + 1] - times[i]) + b * (times[i] - times[i - 1])) / (times[i + 1] - times[i - 1])
        return Vector([0.0 if p * q <= 0 else max(min(o, 3 * abs(p), 3 * abs(q)), -3 * abs(p), -3 * abs(q)) for o, p, q in zip(out, a, b)])
    f2, f3 = f * f, f * f * f
    return (values[k] * (2 * f3 - 3 * f2 + 1) + slope(k) * (span * (f3 - 2 * f2 + f))
            + values[k + 1] * (3 * f2 - 2 * f3) + slope(k + 1) * (span * (f3 - f2)))


def pose_at(figure, keys, t, loop=False):
    """The pose at `t`, its feet and hands placed in the world."""
    times = [time for time, _ in keys]
    poses = [pose for _, pose in keys]
    now = {}
    for name in poses[0]:
        first = poses[0][name]
        if isinstance(first, (int, float)):
            now[name] = through(times, [Vector((pose[name], 0)) for pose in poses], t, loop)[0]
        elif not isinstance(first[0], str):
            now[name] = through(times, [Vector(pose[name]) for pose in poses], t, loop)
    # The body first, for what is held against it.
    body = {**plain(), **now}
    for side in ("left", "right"):
        body[side + "_foot"], body[side + "_hand"] = (Vector(plain()[side + part][1]) for part in ("_foot", "_hand"))
    stood = figure.solve(body)
    for side in ("left", "right"):
        for part in ("_foot", "_hand"):
            spots = [figure.place_limbs(stood, pose[side + part]) for pose in poses]
            now[side + part] = through(times, spots, t, loop)
    return now


def bake(figure, name, length, pose, loop=False):
    """Writes a clip of `length` seconds from `pose(t)`, given as turns and places."""
    rig, data = figure.rig, figure.rig.animation_data
    frames = max(round(length * FPS), 1)
    action = bpy.data.actions.new(name)
    data.action = action
    tracks = {}
    before = {}
    for frame in range(frames + 1):
        turns, shift = pose(0.0 if loop and frame == frames else frame / frames * length)
        for bone in figure.order:
            turn = turns[bone].copy()
            if bone in before:
                turn.make_compatible(before[bone])
            before[bone] = turn
            tracks.setdefault(bone, []).append(turn)
        tracks.setdefault("shift", []).append(shift)
    slot = action.slots.new(id_type="OBJECT", name=rig.name) if not action.slots else action.slots[0]
    data.action_slot = slot
    curves = action.layers.new(name).strips.new(type="KEYFRAME").channelbag(slot, ensure=True).fcurves
    fps = bpy.context.scene.render.fps
    at = [frame / FPS * fps for frame in range(frames + 1)]
    for bone in figure.order:
        path = f'pose.bones["mixamorig:{bone}"].'
        lines = [("rotation_quaternion", i, [turn[i] for turn in tracks[bone]]) for i in range(4)]
        if bone == "Hips":
            lines += [("location", i, [shift[i] for shift in tracks["shift"]]) for i in range(3)]
        for what, i, values in lines:
            curve = curves.new(path + what, index=i, group_name=bone)
            curve.keyframe_points.add(len(at))
            curve.keyframe_points.foreach_set("co", [n for pair in zip(at, values) for n in pair])
            for point in curve.keyframe_points:
                point.interpolation = "LINEAR"
            curve.update()
    data.action = None
    track = data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 0, action).action_slot = slot
    track.mute = True


def posed(figure, keys, loop=False):
    def at(t):
        turns, place = figure.solve(pose_at(figure, keys, t, loop))
        return {bone: figure.basis(turns, bone) for bone in figure.order}, figure.shift(place)
    return at


# --- running ----------------------------------------------------------------------------------

# One foot through a stride, from meeting the ground: how far through, then its ankle (forward is
# negative), and how far its toes point down.
PATH = ((0.000, -0.36, 0.150, -12), (0.040, -0.27, 0.145, 0), (0.140, 0.02, 0.145, 0), (0.220, 0.27, 0.165, 14),
        (0.300, 0.47, 0.265, 48), (0.400, 0.56, 0.480, 84), (0.500, 0.40, 0.610, 92), (0.600, 0.08, 0.590, 66),
        (0.700, -0.24, 0.470, 28), (0.800, -0.47, 0.330, 0), (0.900, -0.50, 0.215, -14), (1.000, -0.36, 0.150, -12))
# When the right foot meets the ground: it is still reaching for the ball as a stride begins.
MEETS = 0.07


def stepping(phase):
    times = [row[0] for row in PATH]
    y, z, down = through(times, [Vector(row[1:]) for row in PATH], phase % 1.0, True)
    return y, z, down


def stride(phase):
    """Running, `phase` of the way through a stride."""
    pose = plain()
    turn = 2 * pi * phase
    for side, sign, late in (("right", -1, MEETS), ("left", 1, MEETS + 0.5)):
        y, z, down = stepping(phase - late)
        pose[side + "_foot"] = ("world", (sign * 0.095, y, z))
        pose[side + "_toes"] = (down, 0, sign * 5)
        pose[side + "_knee"] = (sign * 0.10, -1, 0.1)
    # Highest between steps, with the hip of the leading leg forward and the shoulders against it.
    high = cos(2 * (turn - 2 * pi * (MEETS + 0.39)))
    pose["hips"] = (0.012 * cos(turn - 2 * pi * (MEETS + 0.62)), -0.02, -0.070 + 0.034 * high)
    pose["turn"] = (9, -2.5 * sin(turn), 10 * cos(turn))
    pose["back"] = (9, 3 * sin(turn), -22 * cos(turn))
    pose["head"] = (4, 0, 0)
    for side, sign, swing in (("right", -1, -cos(turn)), ("left", 1, cos(turn))):
        # Forward and up across the chest, then back past the hip.
        f = 0.5 + 0.5 * swing
        pose[side + "_hand"] = ("chest", (sign * (0.300 - 0.150 * f), 0.225 - 0.545 * f, 1.060 + 0.200 * f))
        pose[side + "_elbow"] = (sign * 0.55, 1.0 - 0.35 * f, -0.25 - 0.5 * f)
        pose[side + "_palm"] = (-sign, 0, 0)
        pose[side + "_curl"] = 48
    return pose


def flying(phase):
    """The same with the arms out like wings, banking from side to side."""
    pose = stride(phase)
    turn = 2 * pi * phase
    bank = 9 * sin(turn)
    pose["back"] = (-2, bank, -8 * cos(turn))
    pose["head"] = (-12, bank * 0.4, 0)
    for side, sign in (("right", -1), ("left", 1)):
        pose[side + "_hand"] = ("chest", (sign * 0.625, 0.05, 1.475))
        pose[side + "_elbow"] = (sign * 0.1, 0.8, -0.6)
        pose[side + "_palm"] = (0, -0.25, -1)
        pose[side + "_curl"] = 2
        pose[side + "_wrist"] = 8
    return pose


# --- kicks ------------------------------------------------------------------------------------

def passing():
    """Pushed along the ground with the inside of the right foot."""
    return [
        (0.00, plain(hips=(0, -0.02, -0.06), turn=(8, 0, -4), back=(8, 0, 8), right_foot=("world", (-0.10, 0.30, 0.26)), right_toes=(40, 0, -6),
                     left_foot=("world", (0.12, -0.18, 0.20)), left_hand=("chest", (0.30, -0.20, 1.10)), right_hand=("chest", (-0.32, 0.10, 1.05)))),
        (0.11, plain(hips=(0.02, -0.12, -0.075), turn=(4, 3, -20), back=(8, -4, 26), right_foot=("world", (-0.15, 0.40, 0.42)), right_toes=(48, 0, -34),
                     right_knee=(-0.5, -1, 0), left_foot=("world", (0.115, -0.26, 0.145)), left_toes=(0, 0, 2), head=(16, 0, -4),
                     left_hand=("chest", (0.48, -0.16, 1.22)), left_elbow=(0.5, 0.8, -0.6), right_hand=("chest", (-0.42, 0.20, 1.10)), left_palm=(-0.4, -0.2, -1), right_palm=(0.6, 0.2, -1))),
        (0.20, plain(hips=(0.03, -0.20, -0.085), turn=(2, 6, -2), back=(12, -8, 6), right_foot=("world", (-0.115, -0.50, 0.185)), right_toes=(-6, 0, -66),
                     right_knee=(-0.9, -1, 0), left_foot=("world", (0.115, -0.26, 0.145)), left_toes=(0, 0, 2), head=(20, 0, 0),
                     left_hand=("chest", (0.52, -0.06, 1.24)), left_elbow=(0.5, 0.8, -0.6), right_hand=("chest", (-0.46, 0.02, 1.12)), left_palm=(-0.4, -0.2, -1), right_palm=(0.6, 0.2, -1))),
        (0.30, plain(hips=(0.03, -0.22, -0.065), turn=(-4, 7, 16), back=(6, -8, -14), right_foot=("world", (-0.04, -0.74, 0.40)), right_toes=(-22, 0, -48),
                     right_knee=(-0.6, -1, 0.2), left_foot=("world", (0.115, -0.26, 0.160)), left_toes=(8, 0, 2), head=(10, 0, 0),
                     left_hand=("chest", (0.46, 0.06, 1.16)), left_elbow=(0.5, 0.8, -0.6), right_hand=("chest", (-0.42, -0.20, 1.16)), left_palm=(-0.6, 0, -1), right_palm=(0.6, 0, -1))),
        (0.42, plain(hips=(0.01, -0.12, -0.065), turn=(6, 2, 10), back=(9, 0, -14), right_foot=("world", (-0.10, -0.44, 0.23)), right_toes=(-10, 0, -14),
                     left_foot=("world", (0.105, 0.16, 0.20)), left_toes=(30, 0, 4), head=(6, 0, 0),
                     left_hand=("chest", (0.36, 0.14, 1.08)), right_hand=("chest", (-0.26, -0.22, 1.16)))),
        (0.55, plain(hips=(0, -0.04, -0.06), turn=(8, 0, 0), back=(8, 0, 0), right_foot=("world", (-0.10, -0.10, 0.145)),
                     left_foot=("world", (0.10, 0.42, 0.40)), left_toes=(70, 0, 4), head=(4, 0, 0))),
    ]


def shooting():
    """The laces through the ball, off a long backswing, falling away to the left."""
    planted = dict(left_foot=("world", (0.135, -0.20, 0.145)), left_toes=(0, 0, 4))
    return [
        (0.00, plain(hips=(0, -0.02, -0.06), turn=(8, 0, -4), back=(8, 0, 6), right_foot=("world", (-0.10, 0.10, 0.17)), right_toes=(10, 0, -6),
                     left_foot=("world", (0.12, -0.10, 0.24)), left_hand=("chest", (0.34, -0.20, 1.12)), right_hand=("chest", (-0.32, 0.10, 1.05)))),
        (0.12, plain(hips=(0.02, -0.06, -0.075), turn=(0, 4, -22), back=(-2, -4, 32), right_foot=("world", (-0.14, 0.42, 0.42)), right_toes=(56, 0, -12),
                     **planted, head=(16, 0, 0), left_hand=("chest", (0.56, -0.10, 1.34)), left_elbow=(0.3, 0.8, -0.6), right_hand=("chest", (-0.42, 0.22, 1.12)),
                     left_palm=(0, -0.4, -1), right_palm=(0.5, 0, -1))),
        (0.20, plain(hips=(0.035, -0.12, -0.085), turn=(-8, 9, -34), back=(-12, -8, 48), right_foot=("world", (-0.17, 0.53, 0.72)), right_toes=(98, 0, -14),
                     right_knee=(-0.3, -1, -0.4), **planted, head=(20, 0, 2), left_hand=("chest", (0.60, 0.02, 1.46)), left_elbow=(0.3, 0.8, -0.6),
                     right_hand=("chest", (-0.46, 0.24, 1.10)), left_palm=(0, -0.4, -1), right_palm=(0.5, 0, -1), left_curl=8, right_curl=26)),
        (0.30, plain(hips=(0.05, -0.17, -0.080), turn=(-4, 13, 2), back=(16, -12, 4), right_foot=("world", (-0.115, -0.38, 0.235)), right_toes=(46, 0, -10),
                     right_knee=(-0.25, -1, 0.2), **planted, head=(24, 0, 0), left_hand=("chest", (0.58, -0.12, 1.36)), left_elbow=(0.4, 0.8, -0.6),
                     right_hand=("chest", (-0.50, 0.12, 1.16)), left_palm=(0, -0.2, -1), right_palm=(0.5, 0, -1), left_curl=8, right_curl=26)),
        (0.36, plain(hips=(0.055, -0.21, -0.045), turn=(-10, 13, 22), back=(12, -10, -20), right_foot=("world", (-0.05, -0.86, 0.50)), right_toes=(12, 0, -4),
                     right_knee=(-0.1, -1, 0.5), left_foot=("world", (0.135, -0.20, 0.170)), left_toes=(12, 0, 4), head=(14, 0, 0),
                     left_hand=("chest", (0.44, -0.28, 1.30)), left_elbow=(0.6, 0.6, -0.6), right_hand=("chest", (-0.52, 0.12, 1.24)), left_palm=(-0.4, 0.2, -1), right_palm=(0.4, 0, -1))),
        (0.44, plain(hips=(0.055, -0.22, -0.010), turn=(-18, 11, 36), back=(16, -8, -38), right_foot=("world", (0.06, -0.99, 1.00)), right_toes=(-34, 0, 8),
                     right_knee=(0, -1, 0.9), left_foot=("world", (0.135, -0.20, 0.215)), left_toes=(30, 0, 4), head=(6, 0, 0),
                     left_hand=("chest", (0.26, -0.40, 1.22)), left_elbow=(0.9, 0.4, -0.5), right_hand=("chest", (-0.52, 0.18, 1.26)), left_palm=(-0.6, 0.4, -1), right_palm=(0.4, 0, -1))),
        (0.56, plain(hips=(0.03, -0.16, -0.050), turn=(-4, 5, 24), back=(12, -4, -30), right_foot=("world", (0.00, -0.72, 0.50)), right_toes=(-26, 0, 2),
                     left_foot=("world", (0.13, -0.08, 0.20)), left_toes=(24, 0, 4), head=(4, 0, 0),
                     left_hand=("chest", (0.26, -0.28, 1.12)), right_hand=("chest", (-0.44, 0.14, 1.14)), right_palm=(0.5, 0, -1))),
        (0.68, plain(hips=(0.01, -0.09, -0.085), turn=(8, 0, 10), back=(10, 0, -14), right_foot=("world", (-0.08, -0.38, 0.150)), right_toes=(-10, 0, -4),
                     left_foot=("world", (0.11, 0.24, 0.24)), left_toes=(40, 0, 4), head=(4, 0, 0),
                     left_hand=("chest", (0.30, -0.10, 1.05)), right_hand=("chest", (-0.32, 0.06, 1.05)))),
        (0.80, plain(hips=(0, -0.03, -0.06), turn=(8, 0, 0), back=(8, 0, 0), right_foot=("world", (-0.10, -0.05, 0.145)),
                     left_foot=("world", (0.10, 0.44, 0.42)), left_toes=(70, 0, 4), head=(4, 0, 0))),
    ]


def arms_out(up=1.40, wide=0.58, ahead=0.0):
    """Both arms thrown wide, for balance."""
    return dict(left_hand=("chest", (wide, ahead, up)), right_hand=("chest", (-wide, ahead, up)), left_elbow=(0.4, 0.8, -0.6), right_elbow=(-0.4, 0.8, -0.6),
                left_palm=(0, -0.3, -1), right_palm=(0, -0.3, -1), left_curl=8, right_curl=8)


def standing_again():
    return plain(hips=(0, -0.02, -0.06), turn=(8, 0, 0), back=(8, 0, 0), head=(4, 0, 0), left_foot=("world", (0.12, 0.02, 0.145)), right_foot=("world", (-0.12, 0.06, 0.145)))


def volleying():
    """Struck out of the air at the height of the hip, leaning away from it."""
    planted = dict(left_foot=("world", (0.12, -0.06, 0.145)), left_toes=(0, 0, 10))
    return [
        (0.00, plain(hips=(0, 0, -0.08), turn=(4, 2, -10), back=(4, 0, 10), right_foot=("world", (-0.14, 0.22, 0.24)), right_toes=(36, 0, -10), **planted, **arms_out(1.20, 0.44))),
        (0.12, plain(hips=(0.05, 0.02, -0.07), turn=(-8, 16, -34), back=(-6, 6, 30), head=(14, 6, 0), right_foot=("world", (-0.46, 0.46, 0.72)), right_toes=(80, -20, -30),
                     right_knee=(-1, -0.6, 0.3), **planted, **arms_out(1.42))),
        (0.24, plain(hips=(0.09, -0.02, -0.05), turn=(-16, 22, 8), back=(12, -4, -4), head=(20, 8, 0), right_foot=("world", (-0.10, -0.74, 0.86)), right_toes=(36, -20, -4),
                     right_knee=(-0.5, -1, 0.5), **planted, **arms_out(1.40, 0.60, -0.04))),
        (0.34, plain(hips=(0.08, -0.05, -0.03), turn=(-20, 16, 36), back=(16, -6, -34), head=(8, 4, 6), right_foot=("world", (0.18, -0.80, 1.06)), right_toes=(-10, 0, 24),
                     right_knee=(0, -1, 0.8), left_foot=("world", (0.12, -0.06, 0.175)), left_toes=(16, 0, 14), **arms_out(1.32, 0.52, -0.10))),
        (0.46, plain(hips=(0.03, -0.06, -0.06), turn=(2, 5, 18), back=(10, 0, -18), head=(4, 0, 0), right_foot=("world", (-0.04, -0.46, 0.38)), right_toes=(-8, 0, 6),
                     **planted, **arms_out(1.16, 0.42))),
        (0.58, standing_again()),
    ]


def heading():
    """Up off both feet, the back arched and then thrown at the ball."""
    return [
        (0.00, plain(hips=(0, 0.04, -0.24), turn=(24, 0, 0), back=(14, 0, 0), head=(-6, 0, 0), left_foot=("world", (0.13, 0.02, 0.150)), right_foot=("world", (-0.13, 0.08, 0.160)),
                     right_toes=(10, 0, 0), left_hand=("chest", (0.36, 0.30, 1.02)), right_hand=("chest", (-0.36, 0.30, 1.02)))),
        (0.12, plain(hips=(0, 0.04, 0.02), turn=(0, 0, 0), back=(-8, 0, 0), head=(-14, 0, 0), left_foot=("world", (0.12, 0.10, 0.24)), right_foot=("world", (-0.12, 0.14, 0.24)),
                     left_toes=(58, 0, 0), right_toes=(58, 0, 0), **arms_out(1.52, 0.50, -0.16))),
        (0.22, plain(hips=(0, 0.02, 0.24), turn=(-10, 0, 0), back=(-26, 0, 0), head=(-26, 0, 0), left_foot=("world", (0.13, 0.42, 0.60)), right_foot=("world", (-0.13, 0.48, 0.66)),
                     left_toes=(84, 0, 0), right_toes=(88, 0, 0), **arms_out(1.52, 0.54, -0.20))),
        (0.30, plain(hips=(0, 0.06, 0.25), turn=(10, 0, 0), back=(26, 0, 0), head=(26, 0, 0), left_foot=("world", (0.13, 0.12, 0.40)), right_foot=("world", (-0.13, 0.18, 0.44)),
                     left_toes=(50, 0, 0), right_toes=(54, 0, 0), **arms_out(1.20, 0.46, 0.20))),
        (0.42, plain(hips=(0, 0.02, 0.10), turn=(14, 0, 0), back=(20, 0, 0), head=(14, 0, 0), left_foot=("world", (0.14, -0.08, 0.26)), right_foot=("world", (-0.14, 0.06, 0.28)),
                     left_toes=(24, 0, 0), right_toes=(30, 0, 0), **arms_out(1.16, 0.46, 0.10))),
        (0.52, plain(hips=(0, 0.04, -0.20), turn=(22, 0, 0), back=(14, 0, 0), head=(4, 0, 0), left_foot=("world", (0.15, -0.04, 0.145)), right_foot=("world", (-0.15, 0.08, 0.145)), **arms_out(1.10, 0.42))),
        (0.66, standing_again()),
    ]


def overhead():
    """A bicycle kick: up backward off the left foot, the legs cross in the air, and down on the back."""
    return [
        (0.00, plain(hips=(0, 0.04, -0.22), turn=(12, 0, 0), back=(10, 0, 0), head=(-20, 0, 0), left_foot=("world", (0.12, 0.0, 0.145)), right_foot=("world", (-0.13, 0.10, 0.160)),
                     right_toes=(12, 0, 0), left_hand=("chest", (0.38, 0.22, 1.04)), right_hand=("chest", (-0.38, 0.22, 1.04)))),
        (0.14, plain(hips=(0, 0.10, 0.02), turn=(-24, 0, 0), back=(-6, 0, 0), head=(-34, 0, 0), left_foot=("world", (0.12, -0.46, 0.72)), left_toes=(20, 0, 0),
                     right_foot=("world", (-0.12, 0.0, 0.210)), right_toes=(46, 0, 0), **arms_out(1.48, 0.52, -0.10))),
        (0.28, plain(hips=(0, 0.20, 0.20), turn=(-62, 0, 0), back=(4, 0, 0), head=(-66, 0, 0), left_foot=("world", (0.13, -0.46, 1.62)), left_toes=(-50, 0, 0),
                     right_foot=("world", (-0.13, -0.50, 0.86)), right_toes=(20, 0, 0), right_knee=(-0.2, -0.6, 1), **arms_out(1.40, 0.62, 0.08))),
        (0.38, plain(hips=(0, 0.26, 0.24), turn=(-88, 0, 0), back=(10, 0, 0), head=(-84, 0, 0), left_foot=("world", (0.14, -0.44, 1.64)), left_toes=(-50, 0, 0), left_knee=(0.2, -0.6, 1),
                     right_foot=("world", (-0.10, -0.42, 1.72)), right_toes=(-58, 0, 0), right_knee=(-0.1, -1, 0.6), **arms_out(1.36, 0.64, 0.12))),
        (0.44, plain(hips=(0, 0.27, 0.22), turn=(-96, 0, 0), back=(14, 0, 0), head=(-88, 0, 0), left_foot=("world", (0.15, -0.52, 1.26)), left_toes=(-30, 0, 0), left_knee=(0.2, -0.4, 1),
                     right_foot=("world", (-0.08, -0.02, 1.98)), right_toes=(-104, 0, 0), right_knee=(-0.1, -1, 0.6), **arms_out(1.36, 0.64, 0.14))),
        (0.54, plain(hips=(0, 0.29, 0.04), turn=(-106, 0, 0), back=(18, 0, 0), head=(-84, 0, 0), left_foot=("world", (0.15, -0.56, 0.94)), left_toes=(-20, 0, 0), left_knee=(0.2, -0.2, 1),
                     right_foot=("world", (-0.08, 0.24, 1.84)), right_toes=(-136, 0, 0), right_knee=(-0.1, -0.8, 1), **arms_out(1.30, 0.62, 0.24))),
        (0.72, plain(hips=(0, 0.30, -0.84), turn=(-88, 0, 0), back=(10, 0, 0), head=(-62, 0, 0), left_foot=("world", (0.16, -0.48, 0.34)), left_toes=(-20, 0, 6), left_knee=(0.2, -0.2, 1),
                     right_foot=("world", (-0.14, -0.34, 0.62)), right_toes=(-40, 0, -6), right_knee=(-0.2, -0.4, 1), **arms_out(1.20, 0.60, 0.10))),
        (0.92, plain(hips=(0, 0.20, -0.80), turn=(-34, 0, 0), back=(26, 0, 0), head=(6, 0, 0), left_foot=("world", (0.17, -0.46, 0.145)), right_foot=("world", (-0.17, -0.34, 0.145)),
                     left_knee=(0.3, -0.6, 1), right_knee=(-0.3, -0.6, 1), left_hand=("world", (0.40, 0.44, 0.12)), right_hand=("world", (-0.40, 0.44, 0.12)), left_palm=(0, 0, -1), right_palm=(0, 0, -1), left_curl=4, right_curl=4)),
        (1.09, plain(hips=(0, -0.02, -0.46), turn=(34, 0, 0), back=(26, 0, 0), head=(6, 0, 0), left_foot=("world", (0.16, -0.20, 0.145)), right_foot=("world", (-0.16, 0.06, 0.170)),
                     right_toes=(20, 0, 0), left_hand=("chest", (0.36, -0.20, 1.02)), right_hand=("chest", (-0.36, -0.20, 1.02)))),
        (1.27, standing_again()),
    ]


def sliding():
    """Down on the left hip, the right leg out after the ball, and up again."""
    down = dict(left_foot=("world", (0.16, 0.06, 0.135)), left_toes=(50, 40, 10), left_knee=(0.9, -1, 0.1),
                left_hand=("world", (0.46, 0.36, 0.12)), left_palm=(0, 0, -1), left_elbow=(0.6, 0.9, 0.3), left_curl=6,
                right_hand=("chest", (-0.46, -0.16, 1.36)), right_elbow=(-0.8, 0.5, -0.4), right_palm=(0, -0.3, -1), right_curl=12)
    return [
        (0.00, plain(hips=(0, 0, -0.16), turn=(-6, 6, 0), back=(10, 0, 0), head=(8, 0, 0), right_foot=("world", (-0.10, -0.42, 0.22)), right_toes=(-16, 0, 0),
                     left_foot=("world", (0.13, 0.22, 0.20)), left_toes=(34, 0, 6), **arms_out(1.24, 0.46))),
        (0.12, plain(hips=(0.03, 0.10, -0.70), turn=(-30, 16, -10), back=(18, -6, 6), head=(8, 0, 0), right_foot=("world", (-0.08, -0.72, 0.17)), right_toes=(-34, 0, 0), **down)),
        (0.28, plain(hips=(0.03, 0.12, -0.80), turn=(-38, 20, -14), back=(24, -8, 10), head=(6, 0, 0), right_foot=("world", (-0.06, -0.80, 0.16)), right_toes=(-30, 0, 0), **down)),
        (0.52, plain(hips=(0.03, 0.12, -0.80), turn=(-32, 18, -12), back=(26, -8, 10), head=(4, 0, 0), right_foot=("world", (-0.07, -0.76, 0.15)), right_toes=(-20, 0, 0), **down)),
        (0.72, plain(hips=(0.02, -0.06, -0.52), turn=(16, 8, -4), back=(28, -4, 4), head=(6, 0, 0), right_foot=("world", (-0.12, -0.38, 0.145)), left_foot=("world", (0.14, 0.26, 0.19)), left_toes=(48, 0, 6),
                     left_hand=("chest", (0.40, -0.16, 1.02)), right_hand=("chest", (-0.36, -0.24, 1.06)))),
        (0.95, standing_again()),
    ]


def tumbling():
    """Tripped: down over the front foot onto the hands, and up again."""
    return [
        (0.00, plain(hips=(0, -0.06, -0.10), turn=(22, 0, 0), back=(14, 0, 0), head=(10, 0, 0), right_foot=("world", (-0.11, 0.40, 0.30)), right_toes=(60, 0, 0),
                     left_foot=("world", (0.11, 0.10, 0.19)), left_toes=(30, 0, 0), **arms_out(1.40, 0.46, -0.24))),
        (0.16, plain(hips=(0, -0.20, -0.40), turn=(58, 4, 0), back=(10, 0, 0), head=(20, 0, 0), right_foot=("world", (-0.12, 0.60, 0.36)), right_toes=(84, 0, 0),
                     left_foot=("world", (0.12, 0.54, 0.24)), left_toes=(70, 0, 0), left_hand=("world", (0.30, -0.86, 0.30)), right_hand=("world", (-0.30, -0.86, 0.30)), left_palm=(0, -0.6, -1), right_palm=(0, -0.6, -1), left_curl=4, right_curl=4)),
        (0.32, plain(hips=(0, -0.24, -0.82), turn=(84, 6, 0), back=(-10, 0, 0), head=(44, 0, 0), right_foot=("world", (-0.14, 0.52, 0.46)), right_toes=(110, 0, 0),
                     left_foot=("world", (0.13, 0.60, 0.22)), left_toes=(90, 0, 0), left_hand=("world", (0.36, -0.72, 0.10)), right_hand=("world", (-0.36, -0.72, 0.10)), left_palm=(0, 0, -1), right_palm=(0, 0, -1), left_curl=4, right_curl=4)),
        (0.54, plain(hips=(0, -0.18, -0.78), turn=(76, 0, 0), back=(-4, 0, 0), head=(30, 0, 0), right_foot=("world", (-0.14, 0.62, 0.20)), right_toes=(84, 0, 0),
                     left_foot=("world", (0.13, 0.60, 0.20)), left_toes=(84, 0, 0), left_hand=("world", (0.32, -0.62, 0.10)), right_hand=("world", (-0.32, -0.62, 0.10)), left_palm=(0, 0, -1), right_palm=(0, 0, -1), left_curl=4, right_curl=4)),
        (0.74, plain(hips=(0, -0.10, -0.46), turn=(46, 0, 0), back=(22, 0, 0), head=(12, 0, 0), right_foot=("world", (-0.14, 0.24, 0.21)), right_toes=(48, 0, 0),
                     left_foot=("world", (0.14, -0.20, 0.145)), left_hand=("chest", (0.34, -0.20, 0.98)), right_hand=("chest", (-0.34, -0.20, 0.98)))),
        (0.95, standing_again()),
    ]


# --- the keeper -------------------------------------------------------------------------------

def set_(sink=0.0, sway=0.0, wide=0.27, spread=0.50, **more):
    """On their toes, knees bent and hands out."""
    return plain(**{**dict(
        hips=(sway, 0.075, -0.170 - sink), turn=(20, 0, 0), back=(14, 0, 0), head=(4, 0, 0),
        left_foot=("world", (wide, 0.03, 0.150)), right_foot=("world", (-wide, 0.03, 0.150)), left_toes=(3, 0, 14), right_toes=(3, 0, -14),
        left_knee=(0.45, -1, 0), right_knee=(-0.45, -1, 0),
        left_hand=("world", (spread + sway, -0.36, 0.90 - sink)), right_hand=("world", (-spread + sway, -0.36, 0.90 - sink)),
        left_elbow=(0.7, 0.7, -0.7), right_elbow=(-0.7, 0.7, -0.7), left_palm=(-0.35, -1, 0.1), right_palm=(0.35, -1, 0.1),
        left_curl=6, right_curl=6, left_wrist=24, right_wrist=24), **more})


def ready():
    return [(0.0, set_()), (0.3, set_(0.030, 0.012)), (0.6, set_()), (0.9, set_(0.030, -0.012)), (1.2, set_())]


def shuffling():
    """The feet apart, then together, never crossing."""
    lifted = lambda pose, **more: {**pose, **more}
    apart, close = set_(0.02, wide=0.32), set_(-0.015, wide=0.15)
    return [(0.0, apart),
            (0.2, lifted(set_(-0.01, wide=0.25), left_foot=("world", (0.25, 0.03, 0.195)), right_foot=("world", (-0.25, 0.03, 0.195)))),
            (0.4, close),
            (0.6, lifted(set_(-0.01, wide=0.24), left_foot=("world", (0.24, 0.03, 0.195)), right_foot=("world", (-0.24, 0.03, 0.195)))),
            (0.8, apart)]


def held(x=0.0, y=-HUGGED / SCALE, z=0.92 / SCALE, wide=0.150, low=0.055, back=0.045):
    """Both hands on a ball, a little under it and in front."""
    return dict(left_hand=("world", (x + wide, y + 0.075 - back, z - low)), right_hand=("world", (x - wide, y + 0.075 - back, z - low)),
                left_palm=(-1, 0.1, 0.35), right_palm=(1, 0.1, 0.35), left_elbow=(0.9, 0.6, -0.8), right_elbow=(-0.9, 0.6, -0.8),
                left_curl=16, right_curl=16, left_wrist=10, right_wrist=10)


def holding():
    """The ball against the chest, looking for someone to give it to."""
    def look(yaw, sink=0.0):
        return plain(hips=(0, 0.01, -0.035 - sink), turn=(0, 0, yaw * 0.15), back=(4, 0, yaw * 0.2), head=(2, 0, yaw),
                     left_foot=("world", (0.175, 0.03, 0.145)), right_foot=("world", (-0.175, 0.05, 0.145)), left_toes=(0, 0, 10), right_toes=(0, 0, -10),
                     **held(z=0.92 / SCALE - sink * 0.6))
    return [(0.0, look(0)), (0.5, look(16, 0.012)), (1.0, look(6)), (1.5, look(-16, 0.012)), (2.0, look(0))]


def catching():
    """Taken in front of the chest and hugged."""
    return [(0.00, plain(hips=(0, 0.02, -0.11), turn=(10, 0, 0), back=(8, 0, 0), head=(8, 0, 0), left_foot=("world", (0.20, 0.0, 0.145)), right_foot=("world", (-0.20, 0.05, 0.145)),
                         left_toes=(0, 0, 10), right_toes=(0, 0, -10), **held(y=-0.40, z=1.14))),
            (0.12, plain(hips=(0, 0.05, -0.13), turn=(12, 0, 0), back=(16, 0, 0), head=(14, 0, 0), left_foot=("world", (0.20, 0.0, 0.145)), right_foot=("world", (-0.20, 0.05, 0.145)),
                         left_toes=(0, 0, 10), right_toes=(0, 0, -10), **held(y=-0.40, z=1.12))),
            (0.40, holding()[0][1])]


def scooping():
    """Down behind a low ball, and up with it."""
    def down(share):
        z = 0.135 + (0.92 - 0.135) * share
        rise = eased(share)
        low = 1 - rise
        return plain(hips=(0, 0.01 + 0.17 * low, -0.035 - 0.31 * low), turn=(34 * low, 0, 0), back=(4 + 50 * low, 0, 0), head=(2 + 44 * low, 0, 0),
                     left_foot=("world", (0.175 + 0.03 * low, 0.03 - 0.05 * low, 0.145)), right_foot=("world", (-0.175 - 0.02 * low, 0.05 + 0.10 * low, 0.145 + 0.05 * low)),
                     left_toes=(0, 0, 10), right_toes=(20 * low, 0, -10), left_knee=(0.35, -1, 0), right_knee=(-0.35, -1, 0),
                     **held(y=-(0.34 + (HUGGED - 0.34) * share) / SCALE, z=z / SCALE, low=0.055 + 0.03 * low))
    return [(0.0, down(0.0)), (0.1, down(1 / 3)), (0.2, down(2 / 3)), (0.3, down(1.0)), (0.4, holding()[0][1])]


def throwing():
    """Rolled out low with the right hand, off a long step."""
    def ball(ahead, aside, high):
        """The right hand behind and under a ball where the game has it."""
        return Vector((-aside / SCALE, -ahead / SCALE, high / SCALE))

    def hand(at, behind, palm, elbow, give=0):
        return dict(right_hand=("world", tuple(at + Vector(behind))), right_palm=palm, right_elbow=elbow, right_curl=20, right_wrist=give)
    start = holding()[0][1]
    return [
        (0.00, start),
        (0.12, plain(hips=(-0.01, 0.03, -0.09), turn=(6, -4, -20), back=(8, -4, -24), head=(6, 0, 0), left_foot=("world", (0.14, -0.10, 0.22)), right_foot=("world", (-0.175, 0.08, 0.145)),
                     right_toes=(0, 0, -20), left_hand=("world", (0.22, -0.22, 1.10)), left_elbow=(0.9, 0.6, -0.5), left_palm=(-1, 0.2, 0), left_curl=10,
                     **hand(ball(-0.07, 0.10, 0.85), (-0.10, 0.06, -0.09), (0.6, -0.4, 0.8), (-0.8, 0.8, -0.4)))),
        (0.25, plain(hips=(-0.01, -0.06, -0.17), turn=(18, -5, -34), back=(18, -6, -30), head=(12, 0, 0), left_foot=("world", (0.13, -0.42, 0.17)), left_toes=(-10, 0, 0),
                     right_foot=("world", (-0.17, 0.14, 0.17)), right_toes=(14, 0, -24), left_hand=("world", (0.34, -0.52, 1.06)), left_elbow=(0.8, 0.5, -0.6), left_palm=(-0.4, -0.4, -1), left_curl=8,
                     **hand(ball(-0.40, 0.22, 0.76), (-0.02, 0.05, -0.15), (0.1, -0.7, 0.8), (-0.6, 0.9, 0.2)))),
        (0.34, plain(hips=(0, -0.20, -0.29), turn=(30, -4, -14), back=(34, -6, -12), head=(16, 0, 0), left_foot=("world", (0.13, -0.50, 0.145)),
                     right_foot=("world", (-0.17, 0.32, 0.22)), right_toes=(44, 0, -16), left_hand=("world", (0.44, -0.44, 0.92)), left_elbow=(0.8, 0.5, -0.4), left_palm=(-0.3, 0, -1), left_curl=8,
                     **hand(ball(0.02, 0.22, 0.47), (0.00, 0.13, -0.09), (0.1, -1, 0.5), (-0.6, 0.9, 0.2)))),
        (0.45, plain(hips=(0, -0.30, -0.40), turn=(38, -4, 14), back=(40, -6, 16), head=(10, 0, 0), left_foot=("world", (0.13, -0.50, 0.145)),
                     right_foot=("world", (-0.16, 0.42, 0.25)), right_toes=(60, 0, -10), right_knee=(-0.2, -1, -0.6), left_hand=("world", (0.52, -0.16, 0.96)), left_elbow=(0.6, 0.6, 0.2), left_palm=(-0.3, 0, -1), left_curl=8,
                     **hand(ball(0.44, 0.22, 0.18), (0.02, 0.16, -0.02), (0.05, -1, 0.3), (-0.5, 0.9, 0.3), 14))),
        (0.60, plain(hips=(0, -0.28, -0.29), turn=(26, -2, 24), back=(24, -4, 24), head=(2, 0, 0), left_foot=("world", (0.13, -0.50, 0.145)),
                     right_foot=("world", (-0.16, 0.34, 0.24)), right_toes=(50, 0, -10), left_hand=("world", (0.52, -0.02, 1.00)), left_elbow=(0.6, 0.6, 0), left_palm=(-0.3, 0, -1),
                     right_hand=("world", (-0.10, -0.92, 0.90)), right_palm=(0.2, 0, 1), right_elbow=(-0.8, 0.4, -0.7), right_curl=12)),
        (0.85, set_()),
    ]


def fetched(t):
    """Both hands on the ball as the game brings it in after the longest of dives (see `keeper_hands` in play.rs)."""
    share = (t - 0.62) / 0.55
    near = eased((t - 0.62) / 0.26)
    caught, hugged = Vector((0.744, -0.12, 0.24)), Vector((0, -0.2 - (HUGGED - 0.2) * share, 0.3 + 0.62 * share))
    at = caught.lerp(hugged, near) + Vector((0, -0.26 * sin(pi * near), 0))
    return held(at.x / SCALE, at.y / SCALE, at.z / SCALE)


def diving():
    """To their left. The hands lead, the whole body follows them through the air, and they land on their side."""
    reach = lambda x, y, z, wide=0.10: dict(
        left_hand=("chest", (0.06 + x + wide, y, z)), right_hand=("chest", (-0.06 + x - wide, y - 0.01, z)),
        left_palm=(-0.2, -1, 0), right_palm=(0.2, -1, 0), left_elbow=(1, 0.3, 0), right_elbow=(-1, -0.6, 0), left_curl=4, right_curl=4, left_wrist=14, right_wrist=14)
    # In the air every part is given against the body, so it all turns together.
    return [
        (0.00, set_()),
        (0.09, plain(hips=(0.10, 0.03, -0.24), turn=(16, 16, 4), back=(8, 14, 0), head=(4, 6, 6),
                     left_foot=("world", (0.36, 0.0, 0.150)), right_foot=("world", (-0.26, 0.03, 0.165)), left_toes=(0, 0, 40), right_toes=(16, 0, 0),
                     left_knee=(0.8, -1, 0), right_knee=(-0.2, -1, 0), left_hand=("world", (0.66, -0.40, 0.98)), right_hand=("world", (0.02, -0.46, 1.02)),
                     left_palm=(0.1, -1, 0), right_palm=(0.3, -1, 0), left_elbow=(0.6, 0.5, -0.8), right_elbow=(-0.8, 0.3, -0.7), left_curl=4, right_curl=4, left_wrist=20, right_wrist=20)),
        (0.20, plain(hips=(0.09, -0.01, -0.18), turn=(6, 48, 2), back=(0, 16, 0), head=(4, 26, 4),
                     left_foot=("world", (0.20, 0.0, 0.25)), right_foot=("world", (-0.40, 0.10, 0.17)), left_toes=(10, 30, 30), right_toes=(30, 10, 0),
                     left_knee=(0.9, -1, 0.3), right_knee=(0, -1, 0), left_palm=(0.0, -1, 0.1), right_palm=(0.2, -1, -0.1),
                     **{k: v for k, v in reach(0.02, -0.22, 1.72).items() if "palm" not in k})),
        (0.42, plain(hips=(-0.02, -0.02, -0.33), turn=(0, 82, 0), back=(-10, 6, 0), head=(4, 56, 6),
                     left_foot=("hips", (0.10, 0.14, 0.215)), right_foot=("hips", (-0.17, 0.26, 0.330)), left_toes=(40, 82, 0), right_toes=(46, 74, 0),
                     left_knee=(-0.3, -1, 0.4), right_knee=(-0.4, -1, 0.7), **reach(0.0, 0.0, 1.88))),
        (0.52, plain(hips=(0.00, -0.02, -0.46), turn=(0, 88, 0), back=(-4, 4, 0), head=(4, 62, 4),
                     left_foot=("hips", (0.12, 0.10, 0.225)), right_foot=("hips", (-0.14, 0.20, 0.300)), left_toes=(36, 88, 0), right_toes=(40, 80, 0),
                     left_knee=(-0.3, -1, 0.4), right_knee=(-0.4, -1, 0.7), **reach(0.0, -0.05, 1.84))),
        (0.62, plain(hips=(0.03, -0.02, -0.805), turn=(0, 91, 0), back=(8, -2, 0), head=(4, 66, 0),
                     left_foot=("hips", (0.13, -0.02, 0.260)), right_foot=("hips", (-0.10, 0.08, 0.300)), left_toes=(24, 91, 0), right_toes=(28, 84, 0),
                     left_knee=(0, -1, 0.3), right_knee=(0, -1, 0.6), **reach(0.0, -0.16, 1.74))),
        # The ball is brought in round the head, then up they come over the knees.
        (0.70, plain(hips=(0.03, 0.00, -0.785), turn=(10, 82, 0), back=(18, -4, 0), head=(6, 56, 0),
                     left_foot=("world", (-0.44, -0.04, 0.110)), right_foot=("world", (-0.60, 0.00, 0.190)), left_toes=(22, 84, 0), right_toes=(26, 66, 0),
                     left_knee=(0.2, -1, 0.2), right_knee=(0.1, -1, 0.7), **fetched(0.70))),
        (0.79, plain(hips=(0.02, 0.03, -0.715), turn=(20, 60, 0), back=(26, -6, 0), head=(10, 34, 0),
                     left_foot=("world", (-0.18, -0.02, 0.120)), right_foot=("world", (-0.42, 0.00, 0.150)), left_toes=(20, 66, 10), right_toes=(18, 26, 0),
                     left_knee=(0.5, -1, 0.1), right_knee=(0.2, -1, 0.7), **fetched(0.79))),
        (0.95, plain(hips=(-0.02, 0.10, -0.480), turn=(32, 18, 0), back=(26, -4, 0), head=(6, 8, 0),
                     left_foot=("world", (0.10, 0.16, 0.190)), right_foot=("world", (-0.24, -0.10, 0.145)), left_toes=(44, 10, 10), right_toes=(0, 0, -10),
                     left_knee=(0.4, -1, -0.2), right_knee=(-0.3, -1, 0.3), **fetched(0.95))),
        (1.17, plain(hips=(0, 0.04, -0.120), turn=(12, 0, 0), back=(10, 0, 0), head=(4, 0, 0),
                     left_foot=("world", (0.20, 0.02, 0.145)), right_foot=("world", (-0.20, 0.03, 0.145)), left_toes=(0, 0, 10), right_toes=(0, 0, -10), **held())),
    ]


# --- tricks -----------------------------------------------------------------------------------

def placing():
    """The ball put down in front of them, and pushed away with the inside of the foot."""
    def down(share):
        ahead, high = HUGGED + 0.23 * share, 0.92 + (0.135 - 0.92) * share
        return plain(hips=(0, 0.01 + 0.13 * share, -0.035 - 0.33 * share), turn=(40 * share, 0, 0), back=(4 + 52 * share, 0, 0), head=(2 + 40 * share, 0, 0),
                     left_foot=("world", (0.20, 0.03 - 0.20 * share, 0.145)), right_foot=("world", (-0.19, 0.05 + 0.20 * share, 0.145 + 0.06 * share)),
                     left_toes=(0, 0, 10), right_toes=(26 * share, 0, -10), left_knee=(0.35, -1, 0), right_knee=(-0.35, -1, 0),
                     **held(y=-ahead / SCALE, z=high / SCALE, low=0.055 + 0.03 * share))
    planted = dict(left_foot=("world", (0.125, -0.30, 0.145)), left_toes=(0, 0, 4))
    return [
        (0.00, holding()[0][1]), (0.10, down(0.26)), (0.20, down(0.74)), (0.30, down(1.0)),
        (0.41, plain(hips=(0.02, -0.08, -0.09), turn=(8, 3, -18), back=(14, -4, 22), head=(18, 0, 0), right_foot=("world", (-0.16, 0.40, 0.40)), right_toes=(48, 0, -34), right_knee=(-0.5, -1, 0),
                     **planted, **arms_out(1.18, 0.46))),
        (0.50, plain(hips=(0.03, -0.18, -0.085), turn=(4, 6, -2), back=(12, -8, 6), head=(20, 0, 0), right_foot=("world", (-0.10, -0.44, 0.185)), right_toes=(-6, 0, -66), right_knee=(-0.9, -1, 0),
                     **planted, **arms_out(1.22, 0.50))),
        (0.61, plain(hips=(0.03, -0.22, -0.065), turn=(-4, 7, 16), back=(6, -8, -14), head=(8, 0, 0), right_foot=("world", (-0.04, -0.72, 0.40)), right_toes=(-22, 0, -48), right_knee=(-0.6, -1, 0.2),
                     **planted, **arms_out(1.18, 0.46))),
        (0.85, set_()),
    ]


def punting():
    """Held out, let go, and met by the laces on the way down, the leg swinging up after it."""
    def out(ahead, high):
        return held(x=-0.05, y=-ahead / SCALE, z=high / SCALE)
    planted = dict(left_foot=("world", (0.13, -0.22, 0.145)), left_toes=(0, 0, 4))
    return [
        (0.00, holding()[0][1]),
        (0.14, plain(hips=(0, -0.02, -0.07), turn=(6, 0, -4), back=(8, 0, 2), head=(10, 0, 0), left_foot=("world", (0.15, 0.10, 0.17)), left_toes=(18, 0, 6), right_foot=("world", (-0.14, -0.20, 0.17)), **out(0.50, 0.96))),
        (0.27, plain(hips=(0.02, -0.08, -0.09), turn=(2, 3, -16), back=(6, -3, 12), head=(18, 0, 0), right_foot=("world", (-0.15, 0.30, 0.24)), right_toes=(40, 0, -10), **planted, **out(0.70, 0.98))),
        (0.39, plain(hips=(0.035, -0.12, -0.085), turn=(-6, 7, -28), back=(-4, -6, 34), head=(22, 0, 0), right_foot=("world", (-0.16, 0.50, 0.62)), right_toes=(90, 0, -12), right_knee=(-0.3, -1, -0.3),
                     **planted, **arms_out(1.30, 0.56, -0.10))),
        (0.50, plain(hips=(0.05, -0.17, -0.055), turn=(-10, 11, 10), back=(16, -10, -6), head=(18, 0, 0), right_foot=("world", (-0.10, -0.74, 0.42)), right_toes=(34, 0, -4), right_knee=(-0.1, -1, 0.5),
                     **planted, **arms_out(1.36, 0.58))),
        (0.60, plain(hips=(0.055, -0.20, 0.0), turn=(-20, 9, 30), back=(16, -8, -32), head=(-2, 0, 0), right_foot=("world", (0.04, -0.94, 1.12)), right_toes=(-20, 0, 6), right_knee=(0, -1, 0.9),
                     left_foot=("world", (0.13, -0.22, 0.215)), left_toes=(32, 0, 4), **arms_out(1.38, 0.56))),
        (0.76, plain(hips=(0.03, -0.14, -0.05), turn=(-2, 4, 18), back=(10, -2, -20), head=(-4, 0, 0), right_foot=("world", (-0.04, -0.58, 0.42)), right_toes=(-18, 0, 0),
                     left_foot=("world", (0.13, -0.16, 0.16)), left_toes=(8, 0, 4), **arms_out(1.20, 0.46))),
        (1.00, set_()),
    ]


def running_on():
    """Between one stride and the next, low and ready to go either way."""
    return plain(hips=(0, -0.03, -0.12), turn=(10, 0, 0), back=(10, 0, 0), head=(8, 0, 0), left_foot=("world", (0.13, -0.10, 0.145)), right_foot=("world", (-0.13, 0.12, 0.17)), right_toes=(20, 0, 0),
                 **arms_out(1.14, 0.42))


def scissoring():
    """The right foot round the front of the ball from the inside, then the left, the ball rolling on between."""
    def over(side, share):
        # In front of the ball in the middle of it, out beside it at the end.
        x = 0.10 * -side + share * 0.56 * side
        leg, other = ("left", "right") if side > 0 else ("right", "left")
        return plain(**{"hips": (-0.07 * side, -0.04, -0.17), "turn": (10, -7 * side, 10 * side * (0.5 - share)), "back": (12, 12 * side * (share - 0.3), -14 * side * (0.5 - share)), "head": (12, 0, 0),
                        leg + "_foot": ("world", (x, -0.80 + 0.22 * share, 0.36 - 0.10 * share)), leg + "_toes": (-4, 0, side * (4 + 30 * share)), leg + "_knee": (side * (0.2 + 0.7 * share), -1, 0.3),
                        other + "_foot": ("world", (-0.15 * side, 0.02, 0.145)), other + "_toes": (0, 0, -8 * side)}, **arms_out(1.30, 0.54))
    return [(0.00, running_on()), (0.08, over(-1, 0.0)), (0.17, over(-1, 1.0)),
            (0.24, plain(hips=(-0.05, -0.05, -0.16), turn=(10, -5, 0), back=(12, -6, 0), head=(12, 0, 0), right_foot=("world", (-0.34, -0.20, 0.145)), right_toes=(0, 0, -16),
                         left_foot=("world", (0.10, -0.22, 0.24)), left_toes=(16, 0, 0), **arms_out(1.26, 0.52))),
            (0.31, over(1, 0.0)), (0.40, over(1, 1.0)), (0.50, running_on())]


def feinting():
    """Everything thrown to their left, then off to the right."""
    return [(0.00, running_on()),
            (0.12, plain(hips=(0.20, -0.04, -0.22), turn=(8, 17, 14), back=(10, 16, 18), head=(8, 14, 16), left_foot=("world", (0.52, -0.14, 0.145)), left_toes=(0, 0, 18), left_knee=(0.5, -1, 0),
                         right_foot=("world", (-0.12, 0.14, 0.18)), right_toes=(26, 0, -4), left_hand=("chest", (0.52, 0.02, 1.02)), right_hand=("chest", (-0.60, -0.12, 1.42)),
                         left_elbow=(0.5, 0.8, -0.4), right_elbow=(-0.4, 0.8, -0.6))),
            (0.26, plain(hips=(-0.14, -0.06, -0.17), turn=(14, -16, -14), back=(12, -12, -16), head=(8, -8, -14), right_foot=("world", (-0.44, -0.26, 0.145)), right_toes=(0, 0, -20), right_knee=(-0.4, -1, 0),
                         left_foot=("world", (0.34, 0.20, 0.24)), left_toes=(44, 0, 8), left_hand=("chest", (0.56, -0.16, 1.32)), right_hand=("chest", (-0.40, 0.18, 1.08)),
                         left_elbow=(0.5, 0.8, -0.6), right_elbow=(-0.5, 0.8, -0.4))),
            (0.42, running_on())]


def cutting():
    """The sole on top of the ball, sat back on the other leg, and away low."""
    return [(0.00, running_on()),
            (0.10, plain(hips=(0.05, 0.16, -0.24), turn=(-16, 6, -6), back=(16, -4, 8), head=(16, 0, 0), right_foot=("world", (-0.12, -0.52, 0.34)), right_toes=(-14, 0, -4), right_knee=(-0.2, -1, 0.4),
                         left_foot=("world", (0.18, 0.00, 0.145)), left_toes=(0, 0, 14), **arms_out(1.36, 0.60))),
            (0.22, plain(hips=(-0.04, 0.02, -0.26), turn=(22, -10, -10), back=(18, -8, -12), head=(8, -4, -6), right_foot=("world", (-0.28, -0.14, 0.145)), right_toes=(0, 0, -14),
                         left_foot=("world", (0.20, 0.34, 0.22)), left_toes=(46, 0, 6), **arms_out(1.18, 0.50))),
            (0.38, running_on())]


def fooled():
    """Weight on the wrong foot, arms going, and a step to save themselves."""
    return [(0.00, running_on()),
            (0.12, plain(hips=(0.10, 0.06, -0.24), turn=(-6, 18, 10), back=(4, 12, 16), head=(4, -6, -24), left_foot=("world", (0.46, 0.02, 0.145)), left_toes=(0, 0, 20), left_knee=(0.6, -1, 0),
                         right_foot=("world", (-0.24, -0.06, 0.20)), right_toes=(8, 20, 0), left_hand=("chest", (0.56, 0.06, 1.12)), right_hand=("chest", (-0.52, -0.10, 1.66)),
                         left_elbow=(0.5, 0.8, -0.4), right_elbow=(-0.6, 0.6, -0.4), left_curl=4, right_curl=4)),
            (0.30, plain(hips=(0.05, 0.12, -0.30), turn=(-14, 9, -6), back=(18, 10, -10), head=(10, -4, -30), left_foot=("world", (0.36, -0.12, 0.145)), left_toes=(-6, 0, 12), left_knee=(0.5, -1, 0),
                         right_foot=("world", (-0.02, 0.32, 0.16)), right_toes=(30, 0, -10), left_hand=("chest", (0.54, -0.18, 1.56)), right_hand=("chest", (-0.58, 0.06, 1.28)),
                         left_elbow=(0.5, 0.8, -0.5), right_elbow=(-0.5, 0.8, -0.5), left_curl=4, right_curl=4)),
            (0.60, running_on())]


def cheering():
    """Both fists up, bouncing."""
    def up(jump, pump, lean=0.0):
        tip = max(jump, 0)
        return plain(hips=(0, 0.01, -0.07 + 0.12 * jump + 0.04 * (jump < 0)), turn=(0, lean, 0), back=(-6, lean, 0), head=(-14, lean * 0.6, 0),
                     left_foot=("world", (0.16, 0.05, 0.145 + 0.13 * tip)), right_foot=("world", (-0.16, 0.05, 0.145 + 0.13 * tip)), left_toes=(34 * tip, 0, 8), right_toes=(34 * tip, 0, -8),
                     left_hand=("chest", (0.40, -0.05, 1.70 + 0.10 * pump)), right_hand=("chest", (-0.40, -0.05, 1.70 + 0.10 * pump)),
                     left_elbow=(1, 0.3, -0.3), right_elbow=(-1, 0.3, -0.3), left_palm=(-0.7, -1, 0), right_palm=(0.7, -1, 0), left_curl=70, right_curl=70)
    return [(0.0, up(-0.5, -0.6)), (0.2, up(1.0, 1.0, 3)), (0.4, up(-0.5, -0.6)), (0.6, up(1.0, 1.0, -3)), (0.8, up(-0.5, -0.6))]


# --- showing off ------------------------------------------------------------------------------

def both(name, x, y, z=None):
    """The same for the left and the right."""
    if z is None:
        return {"left_" + name: x, "right_" + name: y}
    return {"left_" + name: (x, y, z), "right_" + name: (-x, y, z)}


def hands(x, y, z, where="chest"):
    return {"left_hand": (where, (x, y, z)), "right_hand": (where, (-x, y, z))}


def feet(x, y, z, where="world"):
    return {"left_foot": (where, (x, y, z)), "right_foot": (where, (-x, y, z))}


def kneeling(**more):
    """Down on both knees, the feet behind."""
    return plain(**{**dict(hips=(0, 0.02, -0.46), **feet(0.17, 0.42, 0.12), **both("toes", (84, 0, 0), (84, 0, 0)), **both("knee", 0.25, -1, -0.5)), **more})


def knee_slide():
    """Leaning back with the arms thrown wide, roaring at the sky."""
    def roar(up):
        return kneeling(turn=(-14 - 4 * up, 0, 0), back=(-20 - 6 * up, 0, 0), head=(-34 - 8 * up, 0, 0), **hands(0.60, -0.04, 1.34 + 0.14 * up),
                        **both("elbow", 0.4, 0.5, -0.8), **both("palm", -0.2, -1, 0.3), **both("curl", 70, 70))
    return [(0.0, roar(0)), (0.35, roar(1)), (0.7, roar(0))]


def robot():
    """One arm up and one down, both square at the elbow, stopping dead between moves."""
    def strike(yaw, up, dip):
        arm = lambda sign, raised: ("chest", (sign * 0.44, -0.10, 1.66 if raised else 1.12))
        return plain(hips=(0.03 * dip, 0, -0.05 - 0.05 * abs(dip)), turn=(0, 0, yaw * 0.4), back=(0, 0, yaw * 0.6), head=(0, 0, -yaw * 0.8),
                     **feet(0.17, 0.05, 0.145), left_hand=arm(1, up), right_hand=arm(-1, not up), left_elbow=(1, 0.1, -1.2 if up else 1.2), right_elbow=(-1, 0.1, 1.2 if up else -1.2),
                     left_palm=(-1, 0, 0), right_palm=(1, 0, 0), **both("curl", 2, 2))
    poses = [strike(-26, True, 1), strike(26, False, -1), strike(0, True, 0), strike(26, True, -1)]
    keys = []
    for n, pose in enumerate(poses):
        keys += [(n * 0.4, pose), (n * 0.4 + 0.28, pose)]
    return keys + [(1.6, poses[0])]


def chicken():
    """Fists in the armpits, wings going, pecking."""
    def flap(up, peck, lean):
        return plain(hips=(0.05 * lean, 0.06, -0.20 + 0.03 * up), turn=(18, 0, 0), back=(12 + 10 * peck, 0, 10 * lean), head=(-4 + 22 * peck, 0, 8 * lean),
                     left_foot=("world", (0.18, 0.02, 0.145 + 0.10 * max(lean, 0))), right_foot=("world", (-0.18, 0.02, 0.145 + 0.10 * max(-lean, 0))),
                     **both("toes", (0, 0, 24), (0, 0, -24)), **both("knee", 0.6, -1, 0), **hands(0.27, -0.13, 1.30),
                     **both("elbow", 1, 0.25, -0.9 + 1.7 * up), **both("palm", -0.6, 0.8, 0), **both("curl", 60, 60))
    return [(0.0, flap(0, 0, 1)), (0.15, flap(1, 1, 0.4)), (0.3, flap(0, 0, -1)), (0.45, flap(1, 1, -0.4)), (0.6, flap(0, 0, 1))]


def rowing():
    """Sat down in a boat that is not there."""
    def pull(share):
        return plain(hips=(0, 0.10, -0.82), turn=(14 - 40 * share, 0, 0), back=(30 - 40 * share, 0, 0), head=(6 - 10 * share, 0, 0),
                     **feet(0.13, -0.66 - 0.02 * share, 0.12), **both("toes", (-62, 0, 8), (-62, 0, -8)), **both("knee", 0.2, -0.3, 1),
                     **hands(0.12, -0.66 + 0.62 * share, 0.56 + 0.12 * share, "world"), **both("elbow", 0.8, 0.8, -0.2 + 0.4 * share),
                     **both("palm", 0, -0.2, -1), **both("curl", 78, 78))
    return [(0.0, pull(0)), (0.35, pull(1)), (0.55, pull(0.9)), (1.0, pull(0))]


def flipping():
    """A backflip on the spot, and the arms up for it. It ends where it began, a whole turn on."""
    def tucked(pitch, high, tuck, arms):
        return plain(hips=(0, 0.04, high), turn=(pitch, 0, 0), back=(18 * tuck, 0, 0), head=(pitch + 10 * tuck, 0, 0),
                     **feet(0.13, 0.05 - 0.30 * tuck, 0.145 + 0.44 * tuck, "hips"), **both("toes", (pitch + 20, 0, 0), (pitch + 20, 0, 0)),
                     left_knee=tuple(turned(pitch) @ Vector((0.2, -1, 0.4))), right_knee=tuple(turned(pitch) @ Vector((-0.2, -1, 0.4))),
                     **hands(0.30 + 0.06 * arms, -0.30 + 0.24 * arms, 1.05 + 0.75 * arms), **both("elbow", 0.8, 0.6, -0.3), **both("curl", 40, 40))
    low = dict(**feet(0.16, 0.04, 0.145))

    def grounded(pitch, sink, lean, hand):
        return plain(hips=(0, 0.02, -sink), turn=(pitch + lean, 0, 0), back=(lean, 0, 0), head=(pitch - 6, 0, 0), **low,
                     **both("toes", (pitch, 0, 0), (pitch, 0, 0)), **hand)
    ready = hands(0.34, 0.24, 1.00)
    proud = dict(**hands(0.46, -0.04, 1.80), **both("elbow", 1, 0.3, -0.3), **both("curl", 6, 6))
    return [(0.00, grounded(0, 0.05, 2, proud)), (0.18, grounded(0, 0.30, 18, ready)), (0.32, tucked(-24, 0.22, 0.1, 1.0)), (0.44, tucked(-115, 0.62, 0.9, 0.2)),
            (0.56, tucked(-225, 0.66, 1.0, 0.0)), (0.68, tucked(-318, 0.34, 0.4, 0.2)), (0.80, grounded(-360, 0.30, 16, ready)),
            (1.00, grounded(-360, 0.05, 2, proud)), (1.40, grounded(-360, 0.05, 2, proud))]


def cradling():
    """Rocking a baby from side to side."""
    def rock(side):
        return plain(hips=(0.05 * side, 0, -0.05 - 0.02 * abs(side)), turn=(0, 5 * side, 0), back=(2, 9 * side, 8 * side), head=(20, 8 * side, 14 * side),
                     **feet(0.17, 0.04, 0.145), left_hand=("chest", (-0.13, -0.29, 1.18 + 0.03 * side)), right_hand=("chest", (0.13, -0.34, 1.12 + 0.03 * side)),
                     **both("elbow", 1, 0.1, -0.7), left_palm=(0, 0.2, 1), right_palm=(0, 0.2, 1), **both("curl", 14, 14))
    return [(0.0, rock(-1)), (0.6, rock(1)), (1.2, rock(-1))]


def flossing():
    """Straight arms swung past the hips, which go the other way."""
    def swing(side, behind):
        y = 0.20 if behind else -0.26
        return plain(hips=(-0.10 * side, 0, -0.07), turn=(0, -7 * side, 0), back=(4, 7 * side, 0), head=(0, 0, 0), **feet(0.18, 0.04, 0.145),
                     left_hand=("chest", (0.10 + 0.42 * side, y, 0.92)), right_hand=("chest", (-0.10 + 0.42 * side, -y * 0.9, 0.92)),
                     **both("elbow", 0.6, 0.6, 0.2), **both("curl", 76, 76))
    return [(0.0, swing(1, False)), (0.2, swing(-1, False)), (0.4, swing(1, True)), (0.6, swing(-1, True)), (0.8, swing(1, False))]


def napping():
    """On their side with their hands for a pillow, breathing."""
    def breath(share):
        return plain(hips=(0, -0.02, -0.805 + 0.012 * share), turn=(0, 88, 0), back=(10 + 4 * share, -2, 0), head=(6, 76, 0),
                     left_foot=("hips", (0.13, 0.12, 0.38)), right_foot=("hips", (-0.06, 0.06, 0.32)), **both("toes", (20, 88, 0), (20, 88, 0)),
                     left_knee=(0, -1, 0.1), right_knee=(0, -1, 0.3), left_hand=("chest", (0.24, -0.10, 1.50)), right_hand=("chest", (0.20, -0.14, 1.45)),
                     left_elbow=(0, -1, -0.4), right_elbow=(0, -1, 0.3), left_palm=(0, 0, 1), right_palm=(0, 0, -1), **both("curl", 6, 6))
    return [(0.0, breath(0)), (0.9, breath(1)), (1.8, breath(0))]


def bowing():
    """Deep, one arm across and the other out behind."""
    def bow(down):
        return plain(hips=(0, 0.16 * down, -0.04 - 0.05 * down), turn=(34 * down, 0, 0), back=(38 * down - 4 * (1 - down), 0, 0), head=(50 * down - 6 * (1 - down), 0, 0),
                     left_foot=("world", (0.12, 0.02 + 0.16 * down, 0.145)), right_foot=("world", (-0.12, 0.04 - 0.14 * down, 0.145)),
                     right_hand=("chest", (-0.40 + 0.46 * down, -0.10 - 0.18 * down, 1.62 - 0.46 * down)), right_elbow=(-1, 0.1, -0.4), right_palm=(0.2, 1, 0),
                     left_hand=("chest", (0.52, -0.02 + 0.26 * down, 1.50 - 0.10 * down)), left_elbow=(0.6, 0.6, -0.6), left_palm=(0, -0.6, 1), **both("curl", 8, 8))
    return [(0.0, bow(0)), (0.5, bow(1)), (0.85, bow(1)), (1.3, bow(0)), (1.6, bow(0))]


def laughing():
    """Pointing, and holding their belly."""
    def ha(up):
        return plain(hips=(0, 0.03, -0.09 + 0.05 * up), turn=(-4 + 4 * up, 0, 0), back=(-12 + 16 * (1 - up), 0, 6), head=(-20 + 22 * (1 - up), 0, 0), **feet(0.18, 0.04, 0.145),
                     right_hand=("chest", (-0.22, -0.56, 1.36 + 0.04 * up)), right_elbow=(-0.7, 0.3, -0.8), right_palm=(0.6, 0, -0.8), right_curl=30,
                     left_hand=("chest", (0.06, -0.24, 1.04)), left_elbow=(1, 0.2, -0.3), left_palm=(0, 1, 0), left_curl=14)
    return [(0.0, ha(0)), (0.12, ha(1)), (0.24, ha(0)), (0.36, ha(1)), (0.48, ha(0))]


def beckoning():
    """Come and get it."""
    def come(near):
        return plain(hips=(0, 0.04, -0.12), turn=(-6, 0, 0), back=(-6 + 8 * near, 0, 0), head=(-10 + 8 * near, 0, 0), **feet(0.22, 0.03, 0.145), **both("toes", (0, 0, 14), (0, 0, -14)),
                     **hands(0.36 - 0.10 * near, -0.44 + 0.20 * near, 1.22 + 0.20 * near), **both("elbow", 0.8, 0.5, -0.8), **both("palm", -0.1, 0.5, 1), **both("curl", 6 + 60 * near, 6 + 60 * near))
    return [(0.0, come(0)), (0.2, come(1)), (0.42, come(0)), (0.62, come(1)), (0.84, come(0))]


def blowing_kiss():
    """From both hands, with everything behind it."""
    kiss = dict(**hands(0.05, -0.24, 1.60), **both("elbow", 1, 0, -0.6), left_palm=(-0.2, 1, 0), right_palm=(0.2, 1, 0), **both("curl", 14, 14))
    thrown = dict(**hands(0.44, -0.44, 1.46), **both("elbow", 0.7, 0.4, -0.8), **both("palm", 0, -0.3, 1), **both("curl", 4, 4))
    stood = dict(left_foot=("world", (0.13, 0.04, 0.145)), right_foot=("world", (-0.13, 0.04, 0.145)))
    return [(0.00, plain(hips=(0, 0, -0.05), **stood)),
            (0.25, plain(hips=(0, 0.05, -0.07), back=(-4, 0, 0), head=(8, 8, 0), **stood, **kiss)),
            (0.48, plain(hips=(0, 0.05, -0.07), back=(-8, 0, 0), head=(-6, 8, 0), **stood, **kiss)),
            (0.66, plain(hips=(0, -0.06, -0.05), turn=(8, 0, 0), back=(12, 0, 0), head=(-8, -6, 0), left_foot=("world", (0.13, -0.10, 0.145)), right_foot=("world", (-0.13, 0.24, 0.20)), right_toes=(40, 0, 0), **thrown)),
            (0.95, plain(hips=(0, -0.05, -0.05), turn=(6, 0, 0), back=(8, 0, 0), head=(-8, -8, 0), left_foot=("world", (0.13, -0.10, 0.145)), right_foot=("world", (-0.13, 0.24, 0.20)), right_toes=(40, 0, 0), **thrown)),
            (1.15, plain(hips=(0, 0, -0.05), **stood))]


def wiggling():
    """Bent forward, hands on the knees, the behind going from side to side."""
    def shake(side):
        return plain(hips=(0.13 * side, 0.20, -0.22), turn=(44, -12 * side, 14 * side), back=(6, 8 * side, -10 * side), head=(-6, 0, 34), **feet(0.21, 0.0, 0.145),
                     **both("toes", (0, 0, 12), (0, 0, -12)), **both("knee", 0.4, -1, 0), **hands(0.23, -0.24, 0.60, "world"), **both("elbow", 1, 0.3, 0),
                     **both("palm", -0.3, 0.6, -1), **both("curl", 20, 20))
    return [(0.0, shake(1)), (0.16, shake(-1)), (0.32, shake(1))]


def despairing():
    """Hands on their head."""
    def rock(side):
        return plain(hips=(0.03 * side, 0.02, -0.08), turn=(2, 2 * side, 0), back=(14, 5 * side, 4 * side), head=(20, 6 * side, 10 * side), **feet(0.15, 0.04, 0.145),
                     **hands(0.17, -0.10, 1.90), **both("elbow", 1, -0.1, 0.3), **both("palm", -0.8, 0.4, -0.6), **both("curl", 24, 24))
    return [(0.0, rock(-1)), (0.7, rock(1)), (1.4, rock(-1))]


def stomping():
    """A tantrum: one foot after the other, both fists down."""
    def stamp(side, up):
        left, right = max(side, 0) * up, max(-side, 0) * up
        return plain(hips=(-0.03 * side, 0, -0.08 + 0.02 * up), turn=(10, -3 * side, 6 * side), back=(14 - 10 * up, 0, 6 * side), head=(10 - 16 * up, 0, 0),
                     left_foot=("world", (0.16, 0.04 - 0.14 * left, 0.145 + 0.32 * left)), right_foot=("world", (-0.16, 0.04 - 0.14 * right, 0.145 + 0.32 * right)),
                     **hands(0.36, -0.12 - 0.12 * up, 0.96 + 0.34 * up), **both("elbow", 1, 0.5, 0), **both("curl", 80, 80))
    return [(0.0, stamp(1, 0)), (0.14, stamp(1, 1)), (0.3, stamp(-1, 0)), (0.44, stamp(-1, 1)), (0.6, stamp(1, 0))]


def pounding():
    """On their knees, beating the ground."""
    def beat(up):
        return kneeling(hips=(0, 0.20, -0.52), turn=(48 - 8 * up, 0, 0), back=(26 - 12 * up, 0, 0), head=(56 - 26 * up, 0, 0),
                        **hands(0.22, -0.52 + 0.04 * up, 0.13 + 0.42 * up, "world"), **both("elbow", 1, 0.4, 0.4), **both("palm", -1, 0, 0), **both("curl", 82, 82))
    return [(0.0, beat(0)), (0.22, beat(1)), (0.36, beat(0)), (0.58, beat(1)), (0.72, beat(0)), (1.1, beat(0))]


# --- the lot ----------------------------------------------------------------------------------

def sampled(rig, clip):
    """A captured clip, frame by frame: every bone's own turn, and where the hips are."""
    data = rig.animation_data
    action = bpy.data.actions[clip]
    data.action, data.action_slot = action, action.slots[0]
    first, last = (round(n) for n in action.frame_range)
    out = []
    for frame in range(first, last + 1):
        bpy.context.scene.frame_set(frame)
        out.append(({b.name.removeprefix("mixamorig:"): b.rotation_quaternion.copy() for b in rig.pose.bones},
                    rig.pose.bones["mixamorig:Hips"].location.copy()))
    data.action = None
    for bone in rig.pose.bones:
        bone.location, bone.rotation_quaternion, bone.scale = (0, 0, 0), (1, 0, 0, 0), (1, 1, 1)
    return out


def forget(rig, clip):
    for track in [t for t in rig.animation_data.nla_tracks if t.name == clip]:
        rig.animation_data.nla_tracks.remove(track)
    bpy.data.actions.remove(bpy.data.actions[clip])


def in_step(frames, late):
    """A captured stride begun `late` of the way through, so it keeps step with the run."""
    whole = len(frames) - 1

    def at(t):
        f = (t + late) % 1.0 * whole
        k = min(int(f), whole - 1)
        (one, here), (two, there) = frames[k], frames[k + 1]
        turns = {}
        for bone, turn in one.items():
            other = two[bone].copy()
            other.make_compatible(turn)
            turns[bone] = turn.slerp(other, f - k)
        return turns, here.lerp(there, f - k)
    return at


# The captured walk puts its right foot down this far through.
WALK_MEETS = 0.77


def moves(rig):
    """Gives `rig` every move of a match. It keeps its captured idle, and its walk put in step."""
    figure = Figure(rig)
    walk = sampled(rig, "walk")
    forget(rig, "walk")
    forget(rig, "run")
    bake(figure, "walk", 1.0, in_step(walk, WALK_MEETS - MEETS), loop=True)

    def running(how):
        def at(t):
            return posed(figure, [(0.0, how(t))])(0.0)
        return at
    bake(figure, "run", 1.0, running(stride), loop=True)
    bake(figure, "fly", 1.0, running(flying), loop=True)
    dive, feint = diving(), feinting()
    for name, keys, loop in (
            ("pass", passing(), False), ("shoot", shooting(), False),
            ("volley", volleying(), False), ("header", heading(), False), ("bicycle", overhead(), False), ("slide", sliding(), False), ("tumble", tumbling(), False), ("ready", ready(), True), ("shuffle", shuffling(), True),
            ("dive_left", dive, False), ("dive_right", [(t, mirrored(pose)) for t, pose in dive], False),
            ("catch", catching(), False), ("scoop", scooping(), False), ("hold", holding(), True), ("throw", throwing(), False),
            ("cheer", cheering(), True),
            ("knees", knee_slide(), True), ("robot", robot(), True), ("chicken", chicken(), True), ("row", rowing(), True), ("flip", flipping(), False),
            ("baby", cradling(), True), ("floss", flossing(), True), ("nap", napping(), True), ("bow", bowing(), True), ("laugh", laughing(), True),
            ("beckon", beckoning(), True), ("kiss", blowing_kiss(), False), ("wiggle", wiggling(), True),
            ("despair", despairing(), True), ("stomp", stomping(), True), ("pound", pounding(), True),
            ("scissors", scissoring(), False), ("feint_right", feint, False), ("feint_left", [(t, mirrored(pose)) for t, pose in feint], False),
            ("cut", cutting(), False), ("fooled", fooled(), False),
            ("place", placing(), False), ("punt", punting(), False)):
        bake(figure, name, keys[-1][0], posed(figure, keys, loop), loop)
