"""Build the modular people: the new farmer and the villagers.

Every part is lofted around the game's existing Mixamo skeleton, so all of its clips and tools
work unchanged. To add a costume or item, write a function, decorate it with @part("slot.name"),
and name it in assets/farm/people/cast.json. Parts are coloured by material name, and each
character in cast.json picks its own colours.

    blender -b --factory-startup --python-exit-code 1 -P scripts/model-people.py
    ... -- --preview DIR     also renders every character to DIR
"""
import json
import sys
from math import cos, pi, radians, sin
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets/farm"
OUT = ASSETS / "people"
CAST = json.loads((OUT / "cast.json").read_text())
VILLAGER_CLIPS = ("idle", "walk")
PARTS = {}


def part(name):
    def keep(build):
        PARTS[name] = build
        return build
    return keep


def smooth(f):
    f = min(max(f, 0.0), 1.0)
    return f * f * (3 - 2 * f)


def mix(a, b, f):
    return a + (b - a) * f


class Mesh:
    """Vertices with bone weights, and faces with a material name each."""

    def __init__(self):
        self.verts, self.weights, self.faces, self.paints = [], [], [], []

    def add(self, verts, faces, weights, paint):
        base = len(self.verts)
        for at in verts:
            self.verts.append(Vector(at))
            self.weights.append(weights(Vector(at)) if callable(weights) else weights)
        for face in faces:
            self.faces.append([base + i for i in face])
            self.paints.append(paint)

    def loft(self, rings, paint, closed=True):
        """`rings` is a list of (points, weights); neighbouring rings are stitched."""
        verts, weights, faces = [], [], []
        count = len(rings[0][0])
        for points, blend in rings:
            verts += points
            weights += [blend(p) if callable(blend) else blend for p in points]
        span = count if closed else count - 1
        for r in range(len(rings) - 1):
            for k in range(span):
                a, b = r * count + k, r * count + (k + 1) % count
                faces.append((a, b, b + count, a + count))
        base = len(self.verts)
        self.verts += [Vector(v) for v in verts]
        self.weights += weights
        self.faces += [[base + i for i in face] for face in faces]
        self.paints += [paint] * len(faces)

    def cap(self, points, blend, paint):
        self.add(points, [tuple(range(len(points)))], blend, paint)

    def tube(self, path, radii, weights, paint, sides=14, ends=(True, True)):
        """A round limb through `path`; each radius is one number or (across, deep)."""
        rings = []
        path = [Vector(p) for p in path]
        for i, at in enumerate(path):
            along = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
            u = Vector((1, 0, 0)) - along * along.x
            u = u.normalized() if u.length > 1e-4 else along.orthogonal().normalized()
            v = along.cross(u)
            rx, ry = radii[i] if isinstance(radii[i], tuple) else (radii[i], radii[i])
            ring = [at + u * (rx * cos(k / sides * 2 * pi)) + v * (ry * sin(k / sides * 2 * pi))
                    for k in range(sides)]
            blend = weights[i] if isinstance(weights, list) else weights
            rings.append((ring, blend))
        self.loft(rings, paint)
        for end, index in zip(ends, (0, -1)):
            if end:
                self.cap(rings[index][0], rings[index][1], paint)

    def ball(self, center, size, weights, paint, rotation=None, sides=12, rows=8):
        center, rotation = Vector(center), rotation or Matrix.Identity(3)
        rings = []
        for r in range(rows + 1):
            lat = -pi / 2 + pi * min(max(r / rows, 0.03), 0.97)
            ring = [center + rotation @ Vector((size[0] * cos(lat) * cos(k / sides * 2 * pi),
                                                size[1] * cos(lat) * sin(k / sides * 2 * pi),
                                                size[2] * sin(lat)))
                    for k in range(sides)]
            rings.append((ring, weights))
        self.loft(rings, paint)
        self.cap(rings[0][0], weights, paint)
        self.cap(rings[-1][0], weights, paint)


# --- the skeleton -----------------------------------------------------------------------------

BONES = {}


def at(name):
    return BONES[name].copy()


def only(bone):
    return {bone: 1.0}


def both(a, b, share=0.5):
    return {a: 1 - share, b: share}


# --- shared shapes ----------------------------------------------------------------------------

# height, half width, half depth, centre front-to-back
HEAD = [(1.490, .030, .028, -.028), (1.503, .072, .068, -.008), (1.528, .106, .103, .010),
        (1.565, .132, .127, .024), (1.615, .147, .139, .034), (1.675, .151, .144, .039),
        (1.740, .143, .141, .041), (1.793, .120, .121, .041), (1.828, .084, .085, .041),
        (1.848, .040, .040, .041)]
# height, half width, half depth, centre, bone weights
TORSO = [(0.950, .148, .108, .027, only("Hips")),
         (1.000, .136, .098, .029, both("Hips", "Spine", .4)),
         (1.080, .126, .091, .032, only("Spine")),
         (1.170, .137, .101, .036, only("Spine1")),
         (1.270, .157, .113, .041, both("Spine1", "Spine2", .6)),
         (1.340, .167, .108, .049, only("Spine2")),
         (1.392, .148, .092, .052, only("Spine2")),
         (1.428, .092, .072, .052, only("Spine2")),
         (1.446, .050, .050, .048, both("Spine2", "Neck"))]
SKIRT = [(0.690, .236, .192, .028), (0.820, .206, .168, .028), (0.950, .180, .140, .028),
         (1.040, .144, .108, .030)]


def table(rows, z):
    """The row of `rows` at height `z`, eased between neighbours."""
    if z <= rows[0][0]:
        return rows[0][1:4]
    for low, high in zip(rows, rows[1:]):
        if z <= high[0]:
            f = (z - low[0]) / (high[0] - low[0])
            return tuple(mix(low[i], high[i], f) for i in (1, 2, 3))
    return rows[-1][1:4]


def oval(rows, z, angle, grow=0.0, soft=2.25):
    """A point on a squared-off oval cross section; angle 0 is the front."""
    rx, ry, cy = table(rows, z)
    s, c = sin(angle), cos(angle)
    x = (abs(s) ** (2 / soft)) * (1 if s >= 0 else -1) * (rx + grow)
    y = cy - (abs(c) ** (2 / soft)) * (1 if c >= 0 else -1) * (ry + grow)
    return Vector((0.004 + x, y, z))


def face(x, z, lift=0.0):
    """A point on the front of the head, `lift` out from the skin."""
    rx, ry, cy = table(HEAD, z)
    t = min(abs(x) / rx, 0.98)
    return Vector((0.004 + x, cy - ry * (1 - t ** 2.25) ** (1 / 2.25) - lift, z))


def around(n=32, start=0.0, stop=2 * pi):
    closed = abs(stop - start - 2 * pi) < 1e-5
    return [start + (stop - start) * k / (n if closed else n - 1) for k in range(n)]


def torso_weights(point):
    z = point.z
    for low, high in zip(TORSO, TORSO[1:]):
        if z <= high[0]:
            f = max((z - low[0]) / (high[0] - low[0]), 0)
            bones = {*low[4], *high[4]}
            return {b: mix(low[4].get(b, 0), high[4].get(b, 0), f) for b in bones}
    return TORSO[-1][4]


def shell(mesh, paint, low, high, grow, angles=None, closed=True, steps=10):
    """A close-fitting piece of the torso between two heights."""
    angles = angles or around()
    rings = []
    for i in range(steps + 1):
        z = mix(low, high, i / steps)
        rings.append(([oval(TORSO, z, a, grow) for a in angles], torso_weights))
    mesh.loft(rings, paint, closed)


def dome(mesh, paint, rows, limit, grow, weights, top=1.848, steps=10, flare=0.0):
    """Hair and hats: a cover over the head from a hairline, `limit(angle)`, up to the crown."""
    angles = around(36)
    rings = []
    for i in range(steps + 1):
        f = i / steps
        ring = []
        for a in angles:
            z = mix(limit(a), top, sin(f * pi / 2))
            out = grow + flare * (1 - f) ** 3
            point = oval(rows, z, a, out)
            point.z = z + grow * f
            ring.append(point)
        rings.append((ring, weights))
    mesh.loft(rings, paint)
    mesh.cap(rings[-1][0], weights, paint)


def hairline(front, side, back):
    """Height of the hairline all the way round."""
    def limit(a):
        a = abs((a + pi) % (2 * pi) - pi)  # 0 front, pi back
        if a < pi / 2:
            return mix(front, side, smooth((a - 0.55) / (pi / 2 - 0.55)))
        return mix(side, back, smooth((a - pi / 2) / (pi / 2)))
    return limit


def locks(mesh, strands, weights, paint="hair"):
    """Tapered tufts, each a list of points from root to tip."""
    for points, thick in strands:
        n = len(points)
        radii = [(thick * (1 - 0.75 * (i / (n - 1)) ** 2),
                  thick * 0.55 * (1 - 0.7 * (i / (n - 1)) ** 2)) for i in range(n)]
        mesh.tube(points, radii, weights, paint, sides=8)


def lengths(points, count=8):
    """A smooth curve through control points (Catmull-Rom)."""
    p = [Vector(v) for v in points]
    p = [p[0] * 2 - p[1], *p, p[-1] * 2 - p[-2]]
    out = []
    for i in range(count + 1):
        t = i / count * (len(p) - 3)
        k = min(int(t), len(p) - 4)
        u = t - k
        a, b, c, d = p[k:k + 4]
        out.append(0.5 * (2 * b + (c - a) * u + (2 * a - 5 * b + 4 * c - d) * u * u
                          + (3 * b - a - 3 * c + d) * u ** 3))
    return out


def ring(mesh, center, rx, ry, thick, weights, paint, tilt=None, n=20):
    center, tilt = Vector(center), tilt or Matrix.Identity(3)
    rings = []
    for k in range(n + 1):
        a = k / n * 2 * pi
        out = tilt @ Vector((cos(a), sin(a), 0))
        mid = center + tilt @ Vector((rx * cos(a), ry * sin(a), 0))
        up = tilt @ Vector((0, 0, 1))
        rings.append(([mid + out * (thick * cos(j / 8 * 2 * pi)) + up * (thick * sin(j / 8 * 2 * pi))
                       for j in range(8)], weights))
    mesh.loft(rings, paint)


# --- body -------------------------------------------------------------------------------------

@part("body.head")
def head(m):
    skin, h = "skin", only("Head")
    angles = around(36)
    rings = [([oval(HEAD, row[0], a) for a in angles], h) for row in HEAD]
    m.loft(rings, skin)
    m.cap(rings[0][0], h, skin)
    m.cap(rings[-1][0], h, skin)
    m.tube([(0.004, 0.052, 1.385), (0.004, 0.048, 1.45), (0.004, 0.038, 1.53)],
           [0.052, 0.047, 0.050], [only("Spine2"), only("Neck"), both("Neck", "Head", .7)], skin)
    for side in (-1, 1):
        m.ball((0.004 + side * 0.149, 0.045, 1.628), (0.018, 0.026, 0.040), h, skin,
               Matrix.Rotation(side * radians(-14), 3, "Z"))
        x = side * 0.057
        m.ball(face(x, 1.642, -0.001), (0.024, 0.009, 0.031), h, "white")
        m.ball(face(x * 0.97, 1.640, 0.006), (0.019, 0.007, 0.027), h, "eyes")
        m.ball(face(x * 0.97, 1.636, 0.011), (0.010, 0.004, 0.015), h, "pupil")
        m.ball(face(x * 0.97 - 0.007, 1.652, 0.014), (0.0065, 0.003, 0.0075), h, "glint")
        lash = [face(x - 0.027, 1.660, 0.008), face(x - 0.01, 1.673, 0.012),
                face(x + 0.012, 1.672, 0.012), face(x + 0.028, 1.657, 0.008)]
        m.tube(lengths(lash), [0.0028] + [0.0045] * 7 + [0.0028], h, "lash", sides=6)
        brow = [face(side * 0.027, 1.697, 0.004), face(side * 0.055, 1.708, 0.006),
                face(side * 0.087, 1.699, 0.004)]
        m.tube(lengths(brow), [0.0058] * 6 + [0.0045, 0.0035, 0.0022], h, "hair", sides=6)
        m.ball(face(side * 0.092, 1.598, -0.003), (0.022, 0.006, 0.012), h, "blush",
               Matrix.Rotation(side * radians(36), 3, "Z"))
    m.ball(face(0, 1.607, 0.002), (0.013, 0.013, 0.017), h, "skin")
    smile = [face(-0.028, 1.573, 0.002), face(-0.012, 1.564, 0.004),
             face(0.012, 1.564, 0.004), face(0.028, 1.573, 0.002)]
    m.tube(lengths(smile), [0.002] + [0.0045] * 7 + [0.002], h, "lips", sides=6)


def limb(side):
    name = "Left" if side > 0 else "Right"
    s, e, w = at(name + "Arm"), at(name + "ForeArm"), at(name + "Hand")
    arm, fore = name + "Arm", name + "ForeArm"
    path = [s + Vector((-side * 0.040, 0, -0.012)), s + Vector((-side * 0.004, 0, -0.016)), s.lerp(e, 0.5),
            s.lerp(e, 0.86), e, e.lerp(w, 0.16), e.lerp(w, 0.55), e.lerp(w, 1.03)]
    radii = [0.034, 0.048, 0.041, 0.037, 0.036, 0.037, 0.033, 0.025]
    weights = [both("Spine2", name + "Shoulder"), both(name + "Shoulder", arm, .7), only(arm),
               both(arm, fore, .2), both(arm, fore), both(arm, fore, .8), only(fore),
               both(fore, name + "Hand", .4)]
    return name, path, radii, weights


def sleeve(m, side, upto, grow, paint, cuff=None):
    _, path, radii, weights = limb(side)
    radii = [r + grow for r in radii]
    m.tube(path[:upto], radii[:upto], weights[:upto], paint, ends=(True, False))
    if cuff:
        last = upto - 1
        along = (path[last] - path[last - 1]).normalized()
        m.tube([path[last] - along * 0.028, path[last] + along * 0.006],
               [radii[last] + 0.006] * 2, weights[last], cuff)


@part("body.arms")
def arms(m):
    for side in (-1, 1):
        name, path, radii, weights = limb(side)
        m.tube(path, radii, weights, "skin")
        wrist, knuckle = at(name + "Hand"), at(name + "HandMiddle1")
        hand = only(name + "Hand")
        m.tube([wrist.lerp(knuckle, -0.05), wrist.lerp(knuckle, 0.45), wrist.lerp(knuckle, 0.95),
                wrist.lerp(knuckle, 1.1)],
               [(0.022, 0.028), (0.022, 0.040), (0.017, 0.039), (0.008, 0.028)], hand, "skin")
        for finger in ("Index", "Middle", "Ring", "Pinky", "Thumb"):
            joints = [at(f"{name}Hand{finger}{i}") for i in (1, 2, 3, 4)]
            bones = [only(f"{name}Hand{finger}{i}") for i in (1, 2, 3, 3)]
            thick = {"Thumb": 0.017, "Pinky": 0.0105}.get(finger, 0.012)
            m.tube(joints, [thick, thick * 0.95, thick * 0.88, thick * 0.62], bones, "skin", sides=8)


def leg(side):
    name = "Left" if side > 0 else "Right"
    h, k, a = at(name + "UpLeg"), at(name + "Leg"), at(name + "Foot")
    up, low = name + "UpLeg", name + "Leg"
    path = [h + Vector((0, 0, 0.0)), h.lerp(k, 0.25), h.lerp(k, 0.62), h.lerp(k, 0.91), k,
            k.lerp(a, 0.1), k.lerp(a, 0.4), k.lerp(a, 0.76), k.lerp(a, 1.0)]
    radii = [0.066, 0.070, 0.059, 0.049, 0.048, 0.048, 0.050, 0.038, 0.035]
    weights = [both("Hips", up), only(up), only(up), both(up, low, .2), both(up, low),
               both(up, low, .8), only(low), only(low), both(low, name + "Foot")]
    return name, path, radii, weights


def legs(m, upto, grow, paint, hem=None):
    for side in (-1, 1):
        _, path, radii, weights = leg(side)
        radii = [r + grow for r in radii]
        m.tube(path[:upto], radii[:upto], weights[:upto], paint, ends=(True, False))
        if hem:
            last = upto - 1
            along = (path[last] - path[last - 1]).normalized()
            m.tube([path[last] - along * 0.03, path[last] + along * 0.006],
                   [radii[last] + 0.007] * 2, weights[last], hem)


def seat(m, paint, grow=0.012):
    """The hips of a pair of trousers."""
    rows = [(0.862, .070, .066, .028), (0.900, .140, .100, .028), (0.950, .156, .116, .028),
            (1.035, .140, .103, .030)]
    rings = [([oval(rows, z, a, grow) for a in around()], only("Hips")) for z, *_ in rows]
    m.loft(rings, paint)
    m.cap(rings[0][0], only("Hips"), paint)


# --- bottoms ----------------------------------------------------------------------------------

@part("bottom.trousers")
def trousers(m):
    seat(m, "bottom")
    legs(m, 8, 0.016, "bottom", hem="bottom")
    ring(m, (0.004, 0.030, 1.028), 0.150, 0.114, 0.011, both("Hips", "Spine", .3), "trim", n=32)


@part("bottom.shorts")
def shorts(m):
    seat(m, "bottom")
    legs(m, 3, 0.020, "bottom", hem="bottom")
    legs(m, 9, 0.0, "skin")
    ring(m, (0.004, 0.030, 1.028), 0.150, 0.114, 0.011, both("Hips", "Spine", .3), "trim", n=32)


def hang(point):
    """A skirt goes with the hips at the waist and more with each leg toward the hem."""
    loose = smooth((1.02 - point.z) / 0.36) * 0.78
    left = smooth(0.5 + point.x / 0.22)
    return {"Hips": 1 - loose, "LeftUpLeg": loose * left, "RightUpLeg": loose * (1 - left)}


def skirt_cloth(m, paint, hem):
    heights = [1.040, 0.995, 0.950, 0.885, 0.820, 0.755, 0.690]
    rings = [([oval(SKIRT, z, a) for a in around()], hang) for z in heights]
    m.loft(rings, paint)
    m.loft([([oval(SKIRT, z, a, 0.004) for a in around()], hang) for z in (0.722, 0.690)], hem)


@part("bottom.skirt")
def skirt(m):
    skirt_cloth(m, "bottom", "trim")
    legs(m, 9, 0.0, "skin")


# --- tops -------------------------------------------------------------------------------------

def bodice(m, paint, grow=0.010, low=0.985):
    shell(m, paint, low, 1.446, grow, steps=16)


@part("top.tee")
def tee(m):
    bodice(m, "top")
    for side in (-1, 1):
        sleeve(m, side, 4, 0.011, "top", cuff="trim")
    ring(m, (0.004, 0.048, 1.444), 0.062, 0.062, 0.008, only("Spine2"), "trim")


@part("top.shirt")
def shirt(m):
    bodice(m, "top")
    for side in (-1, 1):
        sleeve(m, side, 7, 0.010, "top", cuff="trim")
        m.tube([(0.004 + side * 0.062, 0.028, 1.446), (0.004 + side * 0.052, -0.020, 1.428),
                (0.004 + side * 0.014, -0.022, 1.398)],
               [(0.012, 0.008), (0.026, 0.008), (0.004, 0.004)], only("Spine2"), "trim", sides=8)
    for z in (1.33, 1.24, 1.15, 1.07):
        m.ball(oval(TORSO, z, 0, 0.013), (0.009, 0.005, 0.009), torso_weights, "trim")


@part("top.dress")
def dress(m):
    bodice(m, "top")
    skirt_cloth(m, "top", "trim")
    legs(m, 9, 0.0, "skin")
    for side in (-1, 1):
        sleeve(m, side, 3, 0.016, "top", cuff="trim")
    ring(m, (0.004, 0.030, 1.035), 0.146, 0.112, 0.014, both("Hips", "Spine", .3), "trim", n=32)
    ring(m, (0.004, 0.048, 1.444), 0.064, 0.064, 0.010, only("Spine2"), "trim")


@part("top.vest")
def vest(m):
    open_front = around(34, radians(24), radians(336))
    shell(m, "accent", 1.01, 1.415, 0.022, open_front, closed=False)
    for edge in (radians(24), radians(336)):
        points = [oval(TORSO, mix(1.01, 1.415, i / 8), edge, 0.024) for i in range(9)]
        m.tube(points, [0.007] * 9, [torso_weights] * 9, "trim", sides=6)
    for side in (-1, 1):
        m.tube([oval(TORSO, 1.12, side * radians(36), 0.026),
                oval(TORSO, 1.12, side * radians(66), 0.026)],
               [(0.008, 0.012)] * 2, only("Spine"), "trim", sides=6)


@part("top.coat")
def coat(m):
    open_front = around(34, radians(20), radians(340))
    shell(m, "accent", 0.985, 1.425, 0.024, open_front, closed=False, steps=14)
    tails = around(34, radians(24), radians(336))
    rings = [([oval(SKIRT, z, a, 0.022) for a in tails], hang) for z in (1.03, 0.94, 0.86, 0.79)]
    m.loft(rings, "accent", closed=False)
    for side in (-1, 1):
        sleeve(m, side, 7, 0.022, "accent", cuff="trim")
        m.tube([(0.004 + side * 0.070, 0.030, 1.452), (0.004 + side * 0.092, -0.052, 1.385),
                (0.004 + side * 0.046, -0.098, 1.270)],
               [(0.014, 0.008), (0.028, 0.008), (0.004, 0.004)],
               [only("Spine2"), only("Spine2"), only("Spine1")], "accent", sides=8)
    for z in (1.17, 1.08):
        m.ball(oval(TORSO, z, radians(26), 0.027), (0.011, 0.006, 0.011), torso_weights, "trim")


# --- shoes ------------------------------------------------------------------------------------

def shoe(m, name, paint, grow=0.0):
    a, toe, end = at(name + "Foot"), at(name + "ToeBase"), at(name + "Toe_End")
    foot, ball_of = only(name + "Foot"), only(name + "ToeBase")
    out = (end - a)
    out.z = 0
    out.normalize()
    path = [Vector((a.x, a.y, 0.062)) - out * 0.062, Vector((a.x, a.y, 0.068)) - out * 0.030,
            Vector((a.x, a.y, 0.072)) + out * 0.020, Vector((toe.x, toe.y, 0.056)),
            Vector((end.x, end.y, 0.048)) - out * 0.018, Vector((end.x, end.y, 0.042)) + out * 0.010]
    radii = [(0.038, 0.046), (0.058, 0.066), (0.062, 0.064), (0.064, 0.050), (0.056, 0.040),
             (0.026, 0.022)]
    radii = [(x + grow, y + grow) for x, y in radii]
    start = len(m.verts)
    m.tube(path, radii, [foot, foot, foot, both(name + "Foot", name + "ToeBase"), ball_of, ball_of],
           paint, sides=16)
    for i in range(start, len(m.verts)):
        m.verts[i].z = max(m.verts[i].z, 0.004)
    for i, face_ in enumerate(m.faces):
        if face_[0] >= start and all(m.verts[v].z < 0.026 for v in face_):
            m.paints[i] = "sole"
    # A raised welt that reads as the sole from the game's high camera.
    welt = [p.copy() for p in path]
    for p in welt:
        p.z = 0.016
    m.tube(welt, [(x * 1.01, 0.014) for x, _ in radii],
           [foot, foot, foot, ball_of, ball_of, ball_of], "sole", sides=12)


@part("shoes.boots")
def boots(m):
    for side in (-1, 1):
        name, path, radii, weights = leg(side)
        shoe(m, name, "shoes", 0.004)
        low = at(name + "Leg").lerp(at(name + "Foot"), 0.52)
        ankle = at(name + "Foot") + Vector((0, 0, -0.055))
        knee, foot = at(name + "Leg"), at(name + "Foot")
        m.tube([ankle, foot + Vector((0, 0, 0.02)), knee.lerp(foot, 0.76), low],
               [0.056, 0.064, 0.069, 0.074],
               [only(name + "Foot"), both(name + "Leg", name + "Foot"), only(name + "Leg"),
                only(name + "Leg")],
               "shoes", ends=(False, False))
        m.tube([low + Vector((0, 0, -0.022)), low + Vector((0, 0, 0.006))], [0.080, 0.080],
               only(name + "Leg"), "trim")


@part("shoes.sneakers")
def sneakers(m):
    for side in (-1, 1):
        name = "Left" if side > 0 else "Right"
        shoe(m, name, "shoes")
        a = at(name + "Foot")
        m.tube([a + Vector((0, 0.005, -0.045)), a + Vector((0, 0.003, 0.012))], [0.050, 0.049],
               only(name + "Foot"), "shoes", ends=(False, False))
        ring(m, a + Vector((0, 0.003, 0.012)), 0.049, 0.049, 0.008, only(name + "Foot"), "glint")


# --- hair -------------------------------------------------------------------------------------

H = only("Head")


def crown(x, y, z):
    return (0.004 + x, y, z)


@part("hair.short")
def short(m):
    dome(m, "hair", HEAD, hairline(1.765, 1.665, 1.575), 0.014, H)
    locks(m, [(lengths([crown(x, 0.02, 1.855), face(x * 1.1, 1.80, 0.030),
                        face(x * 1.3, 1.758, 0.018)]), 0.034)
              for x in (-0.075, -0.028, 0.022, 0.07)], H)


@part("hair.cropped")
def cropped(m):
    dome(m, "hair", HEAD, hairline(1.762, 1.650, 1.565), 0.016, H)


@part("hair.swept")
def swept(m):
    dome(m, "hair", HEAD, hairline(1.760, 1.650, 1.560), 0.022, H)
    front = [(0.085, -0.010, 1.740, 0.050), (0.060, -0.085, 1.728, 0.044),
             (0.030, -0.125, 1.722, 0.040)]
    strands = [(lengths([crown(0.07 - 0.02 * i, 0.03, 1.865), face(0.01 - 0.035 * i, 1.812, 0.060),
                         face(-x, z, 0.022)]), thick)
               for i, (x, _, z, thick) in enumerate(front)]
    strands.append((lengths([crown(0.06, 0.02, 1.86), face(0.09, 1.79, 0.035),
                             face(0.128, 1.69, 0.016)]), 0.036))
    for side in (-1, 1):
        strands.append((lengths([crown(side * 0.09, 0.06, 1.83), crown(side * 0.170, 0.02, 1.73),
                                 crown(side * 0.158, -0.005, 1.62)]), 0.033))
    for x in (-0.08, 0.0, 0.08):
        strands.append((lengths([crown(x * 0.6, 0.11, 1.85), crown(x, 0.205, 1.72),
                                 crown(x * 1.2, 0.185, 1.575)]), 0.046))
    locks(m, strands, H)


@part("hair.bob")
def bob(m):
    dome(m, "hair", HEAD, hairline(1.757, 1.515, 1.500), 0.028, H, steps=14, flare=0.030)
    strands = [(lengths([crown(0.075, 0.0, 1.868), face(x, 1.808, 0.055), face(x - 0.055, z, 0.024)]),
                0.044) for x, z in ((0.03, 1.730), (-0.015, 1.735), (-0.060, 1.720))]
    for side in (-1, 1):
        strands.append((lengths([crown(side * 0.10, -0.01, 1.82), crown(side * 0.168, -0.040, 1.66),
                                 crown(side * 0.160, -0.050, 1.53)]), 0.040))
    locks(m, strands, H)


@part("hair.bun")
def bun(m):
    dome(m, "hair", HEAD, hairline(1.762, 1.645, 1.565), 0.020, H)
    m.ball(crown(0, 0.135, 1.855), (0.078, 0.075, 0.068), H, "hair", sides=16, rows=10)
    ring(m, crown(0, 0.118, 1.832), 0.052, 0.052, 0.012, H, "band",
         Matrix.Rotation(radians(-48), 3, "X"))
    strands = [(lengths([crown(0.02, 0.0, 1.862), face(-0.04, 1.805, 0.045),
                         face(-0.115, 1.722, 0.018)]), 0.042),
               (lengths([crown(0.03, 0.0, 1.862), face(0.07, 1.805, 0.040),
                         face(0.128, 1.720, 0.016)]), 0.038)]
    for side in (-1, 1):
        strands.append((lengths([crown(side * 0.135, -0.04, 1.75), crown(side * 0.163, -0.052, 1.65),
                                 crown(side * 0.140, -0.075, 1.555)]), 0.015))
    locks(m, strands, H)


@part("hair.curly")
def curly(m):
    limit = hairline(1.766, 1.630, 1.540)
    dome(m, "hair", HEAD, limit, 0.028, H)
    golden = pi * (3 - 5 ** 0.5)
    for i in range(95):
        z = 1.90 - 0.36 * (i / 95)
        a = i * golden
        if z < limit(a) + 0.012:
            continue
        point = oval(HEAD, min(z, 1.83), a, 0.050)
        point.z = z
        if z > 1.83:
            point = Vector(crown(0, 0.04, z)).lerp(point, max(1 - (z - 1.83) / 0.09, 0.15))
        size = 0.040 + 0.008 * sin(i * 2.7)
        m.ball(point, (size, size, size), H, "hair", sides=10, rows=6)


# --- hats and faces ---------------------------------------------------------------------------

@part("hat.straw")
def straw(m):
    dome(m, "hat", HEAD, lambda a: 1.768, 0.040, H, top=1.855, steps=6)
    rows = [(1.77, 0.0), (1.79, 0.0)]
    rings = []
    for reach, z in ((0.040, 1.790), (0.125, 1.766), (0.140, 1.772), (0.125, 1.778), (0.040, 1.804)):
        rings.append(([oval(HEAD, 1.768, a, reach) + Vector((0, 0, z - 1.768)) for a in around(36)], H))
    m.loft(rings, "hat")
    m.loft([([oval(HEAD, 1.768, a, 0.046) + Vector((0, 0, dz)) for a in around(36)], H)
            for dz in (0.030, 0.064)], "band")


@part("hat.cap")
def cap(m):
    dome(m, "hat", HEAD, hairline(1.762, 1.725, 1.690), 0.036, H, top=1.850)
    rings = []
    for reach, z in ((0.0, 1.768), (0.055, 1.764), (0.095, 1.752)):
        ring_ = []
        for a in around(17, radians(-62), radians(62)):
            point = oval(HEAD, 1.765, a, 0.034)
            point.y -= reach * cos(a * 1.4)
            point.z = z
            ring_.append(point)
        rings.append((ring_, H))
    m.loft(rings, "band", closed=False)
    m.ball(crown(0, 0.04, 1.892), (0.014, 0.014, 0.010), H, "band")


@part("hat.beanie")
def beanie(m):
    limit = hairline(1.752, 1.700, 1.620)
    dome(m, "hat", HEAD, limit, 0.034, H, top=1.850)
    m.loft([([oval(HEAD, limit(a) + dz, a, 0.043) for a in around(36)], H) for dz in (-0.006, 0.040)],
           "band")
    m.ball(crown(0, 0.045, 1.915), (0.038, 0.038, 0.035), H, "band")


@part("face.glasses")
def glasses(m):
    stand = Matrix.Rotation(radians(90), 3, "X")
    for side in (-1, 1):
        center = face(side * 0.058, 1.645, 0.028)
        ring(m, center, 0.040, 0.037, 0.0055, H, "frame", stand)
        m.tube([center + Vector((side * 0.038, 0, 0.006)), crown(side * 0.160, 0.035, 1.652)],
               [0.004, 0.004], H, "frame", sides=6)
    m.tube([face(-0.019, 1.652, 0.034), face(0, 1.659, 0.040), face(0.019, 1.652, 0.034)],
           [0.004] * 3, H, "frame", sides=6)


@part("face.beard")
def beard(m):
    angles = around(25, radians(-92), radians(92))
    top = lambda a: mix(1.552, 1.645, smooth((abs((a + pi) % (2 * pi) - pi) - 0.25) / 1.1))
    rings = []
    for i in range(7):
        f = i / 6
        ring_ = []
        for a in angles:
            z = mix(1.488, top(a), f)
            point = oval(HEAD, z, a, 0.013 + 0.012 * sin(f * pi))
            point.z = z - 0.030 * (1 - f) * cos(a)
            ring_.append(point)
        rings.append((ring_, H))
    m.loft(rings, "hair", closed=False)
    for side in (-1, 1):
        m.tube(lengths([face(0, 1.589, 0.016), face(side * 0.030, 1.586, 0.018),
                        face(side * 0.062, 1.566, 0.010)]),
               [0.012, 0.013, 0.014, 0.013, 0.012, 0.011, 0.009, 0.006, 0.003], H, "hair", sides=8)


# --- extras -----------------------------------------------------------------------------------

@part("extra.apron")
def apron(m):
    bib = around(9, radians(-34), radians(34))
    shell(m, "accent", 1.04, 1.30, 0.027, bib, closed=False)
    rows = SKIRT
    lap = around(13, radians(-56), radians(56))
    m.loft([([oval(rows, z, a, 0.020) for a in lap], hang)
            for z in (1.045, 0.95, 0.885, 0.82, 0.73)], "accent", closed=False)
    ring(m, (0.004, 0.030, 1.038), 0.160, 0.124, 0.010, both("Hips", "Spine", .3), "trim", n=32)
    for side in (-1, 1):
        m.tube([oval(TORSO, 1.295, side * radians(30), 0.029),
                oval(TORSO, 1.39, side * radians(34), 0.026), crown(side * 0.045, 0.085, 1.465)],
               [(0.010, 0.006)] * 3, [only("Spine2")] * 3, "trim", sides=6)
    m.tube([oval(rows, 0.89, radians(-30), 0.026), oval(rows, 0.89, radians(30), 0.026)],
           [(0.008, 0.008)] * 2, [hang] * 2, "trim", sides=6)


@part("extra.scarf")
def scarf(m):
    tip = Matrix.Rotation(radians(12), 3, "X")
    ring(m, (0.004, 0.044, 1.448), 0.066, 0.068, 0.024, only("Spine2"), "band", tip)
    m.tube([(0.030, -0.028, 1.436), (0.045, -0.078, 1.370), (0.052, -0.092, 1.290)],
           [(0.026, 0.016), (0.034, 0.012), (0.018, 0.006)],
           [only("Spine2"), only("Spine2"), only("Spine1")], "band", sides=8)


@part("extra.satchel")
def satchel(m):
    hips = only("Hips")
    m.ball((0.196, 0.030, 0.945), (0.052, 0.100, 0.090), hips, "trim", sides=14)
    m.ball((0.214, 0.030, 0.975), (0.040, 0.104, 0.052), hips, "shoes", sides=14)
    for low, high in ((42, -6), (138, 186)):
        path = [(0.190, 0.030, 1.01), oval(TORSO, 1.14, radians(low), 0.032),
                oval(TORSO, 1.29, radians(high), 0.032), (-0.105, 0.048, 1.428)]
        m.tube(lengths(path, 10), [(0.015, 0.006)] * 11, [torso_weights] * 11, "trim", sides=6)


# --- assembly ---------------------------------------------------------------------------------

def rgb(code):
    return [int(code[i:i + 2], 16) / 255 for i in (1, 3, 5)]


def linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


FIXED = {"white": "#f6efe6", "pupil": "#171012", "glint": "#fffdf6", "frame": "#8a6a3a"}


def darker(code, by):
    return "#" + "".join(f"{round(int(code[i:i + 2], 16) * by):02x}" for i in (1, 3, 5))


def palette(colors):
    paints = {**FIXED, **CAST["colors"], **colors}
    paints["lash"] = darker(paints["hair"], 0.45)
    return paints


def material(name, code):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    made.use_backface_culling = False
    nodes, links = made.node_tree.nodes, made.node_tree.links
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = 0.35 if name in ("eyes", "pupil", "glint") else 0.82
    shader.inputs["Specular IOR Level"].default_value = 0.2
    color = (*[linear(c) for c in rgb(code)], 1)
    shader.inputs["Base Color"].default_value = color
    # Soft shading painted into the vertices, multiplied over the flat colour.
    paint = nodes.new("ShaderNodeVertexColor")
    paint.layer_name = "Color"
    blend = nodes.new("ShaderNodeMix")
    blend.data_type, blend.blend_type = "RGBA", "MULTIPLY"
    blend.inputs["Factor"].default_value = 1.0
    links.new(paint.outputs["Color"], blend.inputs["A"])
    blend.inputs["B"].default_value = color
    links.new(blend.outputs["Result"], shader.inputs["Base Color"])
    return made


def build(name, rig, materials):
    """Make the part `name` as a mesh skinned to `rig`."""
    mesh = Mesh()
    PARTS[name](mesh)
    data = bpy.data.meshes.new(name)
    into = rig.matrix_world.inverted()
    data.from_pydata([into @ v for v in mesh.verts], [], mesh.faces)
    used = sorted(set(mesh.paints))
    for paint in used:
        data.materials.append(materials[paint])
    for polygon, paint in zip(data.polygons, mesh.paints):
        polygon.material_index = used.index(paint)
        polygon.use_smooth = True
    shade = data.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    low = min(v.z for v in mesh.verts)
    span = max(max(v.z for v in mesh.verts) - low, 0.01)
    for i, v in enumerate(mesh.verts):
        tone = 0.86 + 0.14 * smooth((v.z - low) / span * 1.3)
        if name.startswith("body.head"):
            tone = 0.93 + 0.07 * smooth((v.z - 1.49) / 0.12)
        # Cooler in the shade, as painted light would be.
        shade.data[i].color = (tone, tone * (0.985 + 0.015 * tone), min(tone * 1.02, 1.0), 1.0)
    fix = bmesh.new()
    fix.from_mesh(data)
    bmesh.ops.recalc_face_normals(fix, faces=fix.faces)
    fix.to_mesh(data)
    fix.free()
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    groups = {}
    for i, blend in enumerate(mesh.weights):
        blend = blend(mesh.verts[i]) if callable(blend) else blend
        total = sum(blend.values())
        for bone, weight in blend.items():
            if weight <= 0.001:
                continue
            if bone not in groups:
                groups[bone] = obj.vertex_groups.new(name="mixamorig:" + bone)
            groups[bone].add([i], weight / total, "REPLACE")
    obj.parent = rig
    obj.modifiers.new("Armature", "ARMATURE").object = rig
    return obj


def skeleton():
    """The game rig with its old body taken off: the bones, clips and tools remain."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ASSETS / "supplier-rig.glb"))
    rig = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    for obj in list(bpy.data.objects):
        skinned = obj.type == "MESH" and any(m.type == "ARMATURE" for m in obj.modifiers)
        if skinned or obj.name.startswith("Icosphere"):
            bpy.data.objects.remove(obj, do_unlink=True)
    rig.data.pose_position = "REST"
    bpy.context.view_layer.update()
    BONES.clear()
    for bone in rig.data.bones:
        BONES[bone.name.removeprefix("mixamorig:")] = rig.matrix_world @ bone.head_local
    return rig


def outfit(look):
    return {"body.head", "body.arms", *look["parts"]}


def export(path, rig):
    rig.data.pose_position = "POSE"
    bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_extras=True,
                              export_yup=True, export_animations=True,
                              export_animation_mode="ACTIONS")


def make_player():
    rig = skeleton()
    paints = palette(CAST["player"]["colors"])
    materials = {name: material(name, code) for name, code in paints.items()}
    worn = outfit(CAST["player"])
    for name in PARTS:
        # The game shows the parts marked worn; the rest are its wardrobe.
        build(name, rig, materials)["worn"] = name in worn
    export(OUT / "player.glb", rig)


def make_villagers():
    """One wardrobe for every villager; the game picks each one's parts and colours."""
    rig = skeleton()
    for obj in list(bpy.data.objects):
        if obj.name.startswith(("Tool_", "Tip_", "Slot_")):
            bpy.data.objects.remove(obj, do_unlink=True)
    for track in list(rig.animation_data.nla_tracks):
        rig.animation_data.nla_tracks.remove(track)
    for action in list(bpy.data.actions):
        if action.name not in VILLAGER_CLIPS:
            bpy.data.actions.remove(action)
    materials = {name: material(name, code) for name, code in palette({}).items()}
    for name in PARTS:
        build(name, rig, materials)
    export(OUT / "villagers.glb", rig)


def preview(folder):
    """Render each character, standing in its idle pose, to `folder`."""
    folder.mkdir(parents=True, exist_ok=True)
    cast = [{"id": "farmer", **CAST["player"]}, *CAST["villagers"]]
    for look in cast:
        rig = skeleton()
        for obj in list(bpy.data.objects):
            if obj.name.startswith(("Tool_", "Tip_", "Slot_")):
                bpy.data.objects.remove(obj, do_unlink=True)
        materials = {n: material(n, c) for n, c in palette(look["colors"]).items()}
        for name in outfit(look):
            build(name, rig, materials)
        rig.data.pose_position = "POSE"
        data = rig.animation_data
        for track in list(data.nla_tracks):
            data.nla_tracks.remove(track)
        idle = bpy.data.actions["idle"]
        data.action, data.action_slot = idle, idle.slots[0]
        bpy.context.scene.frame_set(0)
        stage()
        for view, angle in (("front", 0), ("angle", 35), ("back", 180)):
            shoot(folder / f"{look['id']}-{view}.png", angle)


def stage():
    scene = bpy.context.scene
    # Cycles on the CPU needs no graphics context, so it renders where the window cannot open.
    scene.render.engine = "CYCLES"
    scene.cycles.device, scene.cycles.samples = "CPU", 24
    scene.render.resolution_x, scene.render.resolution_y = 500, 800
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    back = world.node_tree.nodes["Background"]
    back.inputs["Color"].default_value = (0.62, 0.70, 0.66, 1)
    back.inputs["Strength"].default_value = 0.75
    for name, energy, color, turn in (("sun", 2.6, (1.0, 0.93, 0.82), (52, 0, 32)),
                                      ("fill", 0.6, (0.75, 0.82, 1.0), (65, 0, -60))):
        light = bpy.data.lights.new(name, "SUN")
        light.energy, light.color, light.angle = energy, color, radians(20)
        lamp = bpy.data.objects.new(name, light)
        lamp.rotation_euler = [radians(v) for v in turn]
        scene.collection.objects.link(lamp)
    camera = bpy.data.cameras.new("eye")
    camera.type, camera.ortho_scale = "ORTHO", 2.15
    eye = bpy.data.objects.new("eye", camera)
    scene.collection.objects.link(eye)
    scene.camera = eye


def shoot(path, angle):
    eye = bpy.context.scene.camera
    turn = Matrix.Rotation(radians(angle), 4, "Z")
    eye.location = turn @ Vector((0, -5, 1.55))
    eye.rotation_euler = (radians(90 - 6.5), 0, radians(angle))
    eye.location.z = 0.98 + 5 * 0.114
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def main():
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for look in [CAST["player"], *CAST["villagers"]]:
        unknown = set(look["parts"]) - set(PARTS)
        if unknown:
            raise SystemExit(f"cast.json names unknown parts: {sorted(unknown)}")
    make_player()
    make_villagers()
    if "--preview" in args:
        preview(Path(args[args.index("--preview") + 1]))


main()
